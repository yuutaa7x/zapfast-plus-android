package rocks.zapfast.android.data

import android.content.Context
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.asSharedFlow
import rocks.zapfast.android.rust.SessionCommand
import rocks.zapfast.android.rust.SessionController
import rocks.zapfast.android.rust.SessionEvent
import rocks.zapfast.android.rust.archiveKeyRegister
import rocks.zapfast.android.rust.SessionEventListener
import rocks.zapfast.android.security.KeystoreArchiveKeyStore

/**
 * Owns the Rust multi-account session controller. Backend events arrive on a
 * Rust callback thread and are exposed to Compose/service collectors as a Flow.
 * Archive keys are unwrapped only for the connect call and zeroed afterwards.
 */
class SessionRepository(context: Context) : AutoCloseable {
    private val appRoot = context.applicationContext.filesDir.absolutePath
    private val keyStore = KeystoreArchiveKeyStore(context.applicationContext)
    private val eventsBuffer = MutableSharedFlow<SessionEvent>(
        extraBufferCapacity = EVENT_BUFFER_CAPACITY,
        onBufferOverflow = BufferOverflow.DROP_OLDEST,
    )
    val events: SharedFlow<SessionEvent> = eventsBuffer.asSharedFlow()

    private val controller = withRegistryKey { key ->
        SessionController(
            appRoot,
            key,
            object : SessionEventListener {
                override fun onEvent(event: SessionEvent) {
                    eventsBuffer.tryEmit(event)
                }
            },
        )
    }

    fun connect(accountId: String) {
        val archiveKey = keyStore.keyForAccount(accountId)
        val archivePath = "${appRoot}/state/accounts/${accountId}/archive.db"
        try {
            archiveKeyRegister(archivePath, archiveKey)
            controller.connect(accountId, archiveKey)
        } finally {
            archiveKey.fill(0)
        }
    }

    fun disconnect(accountId: String) {
        controller.disconnect(accountId)
    }

    fun sendCommand(accountId: String, command: SessionCommand) {
        controller.sendCommand(accountId, command)
    }

    fun removeAccount(accountId: String) {
        controller.removeAccount(accountId)
        // Delete the Keystore key only after Rust removed the account data.
        keyStore.deleteKeyForAccount(accountId)
    }

    fun drainEvents(): List<SessionEvent> = controller.eventsDrain()

    override fun close() {
        controller.shutdown()
        controller.close()
    }

    private fun <T> withRegistryKey(block: (ByteArray) -> T): T {
        val key = keyStore.keyForRegistry()
        try {
            return block(key)
        } finally {
            key.fill(0)
        }
    }

    private companion object {
        const val EVENT_BUFFER_CAPACITY = 64

        init {
            System.loadLibrary("zapfast_android")
        }
    }
}
