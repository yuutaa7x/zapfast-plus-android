package rocks.zapfast.android.service

import android.content.Context
import android.content.Intent
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import rocks.zapfast.android.rust.SessionEvent

enum class ServiceState {
    STOPPED,
    STARTING,
    RUNNING,
    ERROR,
}

data class ServiceStatus(
    val state: ServiceState = ServiceState.STOPPED,
    val accountCount: Int = 0,
    val connectedCount: Int = 0,
    val unreadCount: Int = 0,
) {
    val isActive: Boolean
        get() = state == ServiceState.STARTING || state == ServiceState.RUNNING
}

/**
 * Starts and stops the single foreground service for all accounts and exposes
 * its public status and session events to the UI.
 */
object ServiceController {
    private const val EVENT_BUFFER_CAPACITY = 64

    private val _status = MutableStateFlow(ServiceStatus())
    val status: StateFlow<ServiceStatus> = _status.asStateFlow()

    private val _events = MutableSharedFlow<SessionEvent>(
        extraBufferCapacity = EVENT_BUFFER_CAPACITY,
        onBufferOverflow = BufferOverflow.DROP_OLDEST,
    )
    val events: SharedFlow<SessionEvent> = _events.asSharedFlow()

    fun start(context: Context) {
        val app = context.applicationContext
        if (_status.value.isActive) return
        _status.value = ServiceStatus(state = ServiceState.STARTING)
        try {
            app.startForegroundService(Intent(app, ZapFastService::class.java))
        } catch (_: Exception) {
            _status.value = ServiceStatus(state = ServiceState.ERROR)
        }
    }

    fun stop(context: Context) {
        val app = context.applicationContext
        if (_status.value.isActive) {
            _status.value = ServiceStatus()
        }
        try {
            app.stopService(Intent(app, ZapFastService::class.java))
        } catch (_: Exception) {
            _status.value = ServiceStatus()
        }
    }

    internal fun publishStatus(status: ServiceStatus) {
        _status.value = status
    }

    internal fun publishEvent(event: SessionEvent) {
        _events.tryEmit(event)
    }
}
