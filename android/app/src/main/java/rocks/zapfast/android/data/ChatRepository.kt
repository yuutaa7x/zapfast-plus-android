package rocks.zapfast.android.data

import android.content.Context
import java.io.File
import rocks.zapfast.android.rust.ChatSummary
import rocks.zapfast.android.rust.MessageView
import rocks.zapfast.android.rust.archiveChats
import rocks.zapfast.android.rust.archiveKeyRegister
import rocks.zapfast.android.rust.archiveMessages
import rocks.zapfast.android.security.KeystoreArchiveKeyStore

class ChatRepository(context: Context) {
    private val appContext = context.applicationContext
    private val appRoot = appContext.filesDir.absolutePath
    private val keyStore = KeystoreArchiveKeyStore(appContext)

    fun chats(accountId: String): List<ChatSummary> {
        val key = keyStore.keyForAccount(accountId)
        val path = archivePath(accountId).absolutePath
        try {
            archiveKeyRegister(path, key)
            return archiveChats(path)
        } finally {
            key.fill(0)
        }
    }

    fun messages(accountId: String, chatId: String, limit: UInt = 100u): List<MessageView> {
        val key = keyStore.keyForAccount(accountId)
        val path = archivePath(accountId).absolutePath
        try {
            archiveKeyRegister(path, key)
            return archiveMessages(path, chatId, limit)
        } finally {
            key.fill(0)
        }
    }

    private fun archivePath(accountId: String): File =
        File(appRoot, "state/accounts/$accountId/archive.db")

    companion object {
        init {
            System.loadLibrary("zapfast_android")
        }
    }
}