package rocks.zapfast.android.service

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log
import rocks.zapfast.android.data.AccountRepository

/** Starts the foreground service after reboot when at least one account exists. */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != Intent.ACTION_BOOT_COMPLETED) return
        val pending = goAsync()
        Thread({
            try {
                val accounts = AccountRepository(context.applicationContext).listAccounts()
                if (accounts.isNotEmpty()) {
                    ServiceController.start(context.applicationContext)
                }
            } catch (_: Exception) {
                Log.w(TAG, "Boot autostart skipped")
            } finally {
                pending.finish()
            }
        }, "zapfast-boot").start()
    }

    private companion object {
        const val TAG = "ZapFastBootReceiver"
    }
}
