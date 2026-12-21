package rocks.zapfast.android.service

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.ConnectivityManager
import android.net.Network
import android.os.Build
import android.os.IBinder
import android.util.Log
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import rocks.zapfast.android.MainActivity
import rocks.zapfast.android.R
import rocks.zapfast.android.data.AccountRepository
import rocks.zapfast.android.data.AppSession
import rocks.zapfast.android.data.ChatRepository
import rocks.zapfast.android.rust.archiveChats
import rocks.zapfast.android.rust.AccountSessionState
import rocks.zapfast.android.rust.SessionEvent
import rocks.zapfast.android.rust.SessionEventKind
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.delay

/**
 * Owns the session controller and every account backend while the app is in the
 * background. One worker thread serves the service on RAM-limited devices.
 */
class ZapFastService : Service() {
    private val executor = Executors.newSingleThreadExecutor()
    private val scope = CoroutineScope(SupervisorJob() + executor.asCoroutineDispatcher())
    private val destroyed = AtomicBoolean(false)
    private val startedAccounts = ConcurrentHashMap.newKeySet<String>()
    private var bootstrapJob: Job? = null
    private var eventJob: Job? = null
    private var networkCallback: ConnectivityManager.NetworkCallback? = null
    private var accountsRepository: AccountRepository? = null
    private var refreshJob: Job? = null

    override fun onCreate() {
        super.onCreate()
        createNotificationChannel()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val status = ServiceController.status.value
        startForegroundNotification(status.accountCount, status.connectedCount, status.unreadCount, starting = true)
        if (bootstrapJob?.isActive != true) {
            bootstrapJob = scope.launch { bootstrap() }
        }
        return START_STICKY
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onDestroy() {
        destroyed.set(true)
        eventJob?.cancel()
        bootstrapJob?.cancel()
        refreshJob?.cancel()
        unregisterNetworkCallback()
        scope.cancel()
        executor.shutdown()
        stopForeground(STOP_FOREGROUND_REMOVE)
        if (ServiceController.status.value.state != ServiceState.ERROR) {
            ServiceController.publishStatus(ServiceStatus())
        }
        Thread({ AppSession.stop() }, "zapfast-session-stop").start()
        super.onDestroy()
    }

    private suspend fun bootstrap() {
        try {
            val repository = AppSession.start(applicationContext)
            val accountsRepo = AccountRepository(applicationContext)
            accountsRepository = accountsRepo
            val accounts = accountsRepo.listAccounts()
            if (accounts.isEmpty()) {
                if (!destroyed.get()) {
                    ServiceController.publishStatus(ServiceStatus())
                    stopSelf()
                }
                return
            }
            eventJob = scope.launch(start = CoroutineStart.UNDISPATCHED) {
                repository.events.collect { event -> handleSessionEvent(event) }
            }
            for (account in accounts) {
                if (!shouldConnect(account.sessionState)) continue
                try {
                    repository.connect(account.id)
                    startedAccounts.add(account.id)
                } catch (_: Exception) {
                    Log.w(TAG, "Could not start an account session")
                }
            }
            registerNetworkCallback()
            refreshStatus(accountsRepo)
        } catch (_: Exception) {
            Log.w(TAG, "Could not start the foreground service")
            if (!destroyed.get()) {
                ServiceController.publishStatus(ServiceStatus(state = ServiceState.ERROR))
                stopSelf()
            }
        }
    }

    private suspend fun handleSessionEvent(event: SessionEvent) {
        if (event.kind == SessionEventKind.ACCOUNT_REMOVED) {
            startedAccounts.remove(event.accountId)
        }
        ServiceController.publishEvent(event)
        val accountsRepo = accountsRepository ?: return
        refreshJob?.cancel()
        refreshJob = scope.launch {
            delay(400)
            try {
                refreshStatus(accountsRepo)
            } catch (_: Exception) {
                Log.w(TAG, "Could not refresh service status")
            }
        }
    }

    private suspend fun refreshStatus(accountsRepo: AccountRepository) {
        val accounts = accountsRepo.listAccounts()
        if (accounts.isEmpty()) {
            ServiceController.publishStatus(ServiceStatus())
            stopSelf()
            return
        }
        val connected = accounts.count { it.sessionState == AccountSessionState.CONNECTED }
        val chatRepository = ChatRepository(applicationContext)
        val unread = accounts.sumOf { account ->
            try {
                chatRepository.chats(account.id).sumOf { it.unread.toInt() }
            } catch (_: Exception) {
                0
            }
        }
        ServiceController.publishStatus(
            ServiceStatus(
                state = ServiceState.RUNNING,
                accountCount = accounts.size,
                connectedCount = connected,
                unreadCount = unread,
            ),
        )
        updateNotification(accounts.size, connected, unread)
    }

    private fun shouldConnect(state: AccountSessionState): Boolean = when (state) {
        AccountSessionState.LINKED,
        AccountSessionState.CONNECTING,
        AccountSessionState.CONNECTED,
        AccountSessionState.DISCONNECTED,
        AccountSessionState.FAILED,
        -> true
        AccountSessionState.UNPAIRED,
        AccountSessionState.PAIRING,
        AccountSessionState.LOGGED_OUT,
        -> false
    }

    private fun registerNetworkCallback() {
        if (networkCallback != null) return
        val connectivityManager = getSystemService(ConnectivityManager::class.java) ?: return
        val callback = object : ConnectivityManager.NetworkCallback() {
            override fun onAvailable(network: Network) {
                if (destroyed.get()) return
                scope.launch {
                    AppSession.reconnectAll(startedAccounts.toList())
                }
            }
        }
        try {
            connectivityManager.registerDefaultNetworkCallback(callback)
            networkCallback = callback
        } catch (_: Exception) {
            Log.w(TAG, "Could not register the network callback")
        }
    }

    private fun unregisterNetworkCallback() {
        val callback = networkCallback ?: return
        networkCallback = null
        try {
            getSystemService(ConnectivityManager::class.java)?.unregisterNetworkCallback(callback)
        } catch (_: Exception) {
            // Callback was already released by the system.
        }
    }

    private fun createNotificationChannel() {
        val channel = NotificationChannel(
            CHANNEL_ID,
            getString(R.string.service_channel_name),
            NotificationManager.IMPORTANCE_LOW,
        ).apply {
            description = getString(R.string.service_channel_description)
            setShowBadge(false)
        }
        getSystemService(NotificationManager::class.java)?.createNotificationChannel(channel)
    }

    private fun startForegroundNotification(
        accountCount: Int,
        connectedCount: Int,
        unreadCount: Int,
        starting: Boolean,
    ) {
        val notification = buildNotification(accountCount, connectedCount, unreadCount, starting)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startForeground(
                NOTIFICATION_ID,
                notification,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE,
            )
        } else {
            startForeground(NOTIFICATION_ID, notification)
        }
    }

    private fun updateNotification(accountCount: Int, connectedCount: Int, unreadCount: Int) {
        try {
            getSystemService(NotificationManager::class.java)?.notify(
                NOTIFICATION_ID,
                buildNotification(accountCount, connectedCount, unreadCount, starting = false),
            )
        } catch (_: Exception) {
            Log.w(TAG, "Could not update the service notification")
        }
    }

    private fun buildNotification(
        accountCount: Int,
        connectedCount: Int,
        unreadCount: Int,
        starting: Boolean,
    ): Notification {
        val contentIntent = PendingIntent.getActivity(
            this,
            0,
            Intent(this, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
            },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val text = if (starting) {
            getString(R.string.service_notification_starting)
        } else {
            getString(
                R.string.service_notification_accounts,
                accountCount,
                connectedCount,
                unreadCount,
            )
        }
        return Notification.Builder(this, CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_notification)
            .setContentTitle(getString(R.string.service_notification_title))
            .setContentText(text)
            .setContentIntent(contentIntent)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setCategory(Notification.CATEGORY_SERVICE)
            .build()
    }

    private companion object {
        const val TAG = "ZapFastService"
        const val CHANNEL_ID = "zapfast_service"
        const val NOTIFICATION_ID = 1001
    }
}
