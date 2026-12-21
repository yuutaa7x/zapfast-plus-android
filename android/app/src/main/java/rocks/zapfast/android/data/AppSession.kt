package rocks.zapfast.android.data

import android.content.Context
import android.util.Log
import rocks.zapfast.android.rust.SessionCommand
import rocks.zapfast.android.rust.SessionCommandKind

/**
 * Process-wide owner of the session controller while the foreground service is
 * running. UI mutations that must stop a backend go through the same instance.
 */
object AppSession {
    private const val TAG = "ZapFastAppSession"
    private var repository: SessionRepository? = null

    @Synchronized
    fun start(context: Context): SessionRepository {
        repository?.let { return it }
        val created = SessionRepository(context.applicationContext)
        repository = created
        return created
    }

    @Synchronized
    fun stop() {
        val current = repository ?: return
        repository = null
        try {
            current.close()
        } catch (_: Exception) {
            Log.w(TAG, "Could not close the session controller")
        }
    }

    @Synchronized
    fun removeAccount(context: Context, accountId: String) {
        val current = repository
        if (current != null) {
            current.removeAccount(accountId)
        } else {
            AccountRepository(context.applicationContext).removeAccount(accountId)
        }
    }

    @Synchronized
    fun reconnectAll(accountIds: Collection<String>) {
        val current = repository ?: return
        val command = SessionCommand(SessionCommandKind.RECONNECT, null)
        for (accountId in accountIds) {
            try {
                current.sendCommand(accountId, command)
            } catch (_: Exception) {
                Log.w(TAG, "Could not send reconnect to a session")
            }
        }
    }
}
