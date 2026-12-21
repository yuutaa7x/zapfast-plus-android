package rocks.zapfast.android.data

import android.content.Context
import rocks.zapfast.android.rust.AccountSessionState
import rocks.zapfast.android.rust.AccountSummary
import rocks.zapfast.android.rust.accountAdd
import rocks.zapfast.android.rust.accountRemove
import rocks.zapfast.android.rust.accountSetSessionState
import rocks.zapfast.android.rust.accountSwitch
import rocks.zapfast.android.rust.accountsList
import rocks.zapfast.android.security.KeystoreArchiveKeyStore

/**
 * Calls the Rust account registry through the UniFFI bridge. The registry key
 * comes from Android Keystore for every call and is zeroed afterwards.
 */
class AccountRepository(context: Context) {
    private val appRoot = context.applicationContext.filesDir.absolutePath
    private val keyStore = KeystoreArchiveKeyStore(context.applicationContext)

    fun listAccounts(): List<AccountSummary> =
        withRegistryKey { key -> accountsList(appRoot, key) }

    fun addAccount(displayName: String): AccountSummary =
        withRegistryKey { key -> accountAdd(appRoot, key, displayName) }

    fun switchAccount(accountId: String): AccountSummary =
        withRegistryKey { key -> accountSwitch(appRoot, key, accountId) }

    fun setSessionState(accountId: String, state: AccountSessionState): AccountSummary =
        withRegistryKey { key -> accountSetSessionState(appRoot, key, accountId, state) }

    fun removeAccount(accountId: String) {
        withRegistryKey { key -> accountRemove(appRoot, key, accountId) }
        // Delete the Keystore key only after the Rust side removed the data.
        keyStore.deleteKeyForAccount(accountId)
    }

    private fun <T> withRegistryKey(block: (ByteArray) -> T): T {
        val key = keyStore.keyForRegistry()
        try {
            return block(key)
        } finally {
            key.fill(0)
        }
    }

    companion object {
        init {
            System.loadLibrary("zapfast_android")
        }
    }
}
