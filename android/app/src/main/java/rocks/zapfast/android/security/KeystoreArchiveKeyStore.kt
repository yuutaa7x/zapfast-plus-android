package rocks.zapfast.android.security

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.KeyStore
import java.security.MessageDigest
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Wraps one random 32-byte SQLCipher archive key per account with a
 * non-exportable Android Keystore AES-GCM key. Any Keystore or storage failure
 * throws: this class never falls back to a plaintext key.
 */
class KeystoreArchiveKeyStore(context: Context) {
    private val preferences =
        context.applicationContext.getSharedPreferences(PREFERENCES_NAME, Context.MODE_PRIVATE)
    private val keyStore = KeyStore.getInstance(ANDROID_KEYSTORE).apply { load(null) }
    private val random = SecureRandom()

    /**
     * Returns the raw 32-byte archive key for [accountId]. The key is generated
     * once and its Keystore-wrapped form is persisted. A missing or unreadable
     * wrapping key throws instead of creating a new key or returning plaintext.
     */
    fun keyForAccount(accountId: String): ByteArray {
        require(accountId.isNotBlank()) { "Account id must not be blank" }
        val alias = accountAlias(accountId)
        val preferenceKey = wrappedKeyPreferenceKey(alias)
        val stored = preferences.getString(preferenceKey, null)
        if (stored != null) {
            return unwrap(alias, stored)
        }
        if (keyStore.containsAlias(alias)) {
            throw IllegalStateException(
                "Keystore wrapping key exists without a wrapped archive key",
            )
        }

        val wrappingKey = createWrappingKey(alias)
        val archiveKey = ByteArray(ARCHIVE_KEY_BYTES).also(random::nextBytes)
        try {
            val wrapped = wrap(wrappingKey, archiveKey)
            if (!preferences.edit().putString(preferenceKey, wrapped).commit()) {
                throw IllegalStateException("Could not persist the wrapped archive key")
            }
            return archiveKey
        } catch (error: Exception) {
            archiveKey.fill(0)
            keyStore.deleteEntry(alias)
            throw error
        }
    }

    /**
     * Returns the 32-byte key that protects the encrypted account registry.
     * It uses its own Keystore alias and never falls back to plaintext.
     */
    fun keyForRegistry(): ByteArray = keyForAccount(REGISTRY_ID)

    /**
     * Deletes the wrapped archive key and its Keystore wrapping key for
     * [accountId]. Call only after the account archive and folders are gone.
     */
    fun deleteKeyForAccount(accountId: String) {
        require(accountId.isNotBlank()) { "Account id must not be blank" }
        val alias = accountAlias(accountId)
        val preferenceKey = wrappedKeyPreferenceKey(alias)
        if (preferences.contains(preferenceKey) &&
            !preferences.edit().remove(preferenceKey).commit()
        ) {
            throw IllegalStateException("Could not delete the wrapped archive key")
        }
        try {
            if (keyStore.containsAlias(alias)) {
                keyStore.deleteEntry(alias)
            }
        } catch (error: Exception) {
            throw IllegalStateException("Could not delete the Android Keystore wrapping key", error)
        }
    }

    private fun accountAlias(accountId: String): String {
        val digest = MessageDigest.getInstance("SHA-256")
            .digest(accountId.toByteArray(Charsets.UTF_8))
        val hex = digest.joinToString(separator = "") { byte -> "%02x".format(byte) }
        return KEY_ALIAS_PREFIX + hex
    }

    private fun wrappedKeyPreferenceKey(alias: String): String = "wrapped-$alias"

    private fun createWrappingKey(alias: String): SecretKey {
        val generator =
            KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, ANDROID_KEYSTORE)
        generator.init(
            KeyGenParameterSpec.Builder(
                alias,
                KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT,
            )
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(WRAPPING_KEY_BITS)
                .setRandomizedEncryptionRequired(true)
                .build(),
        )
        return generator.generateKey()
    }

    private fun wrappingKey(alias: String): SecretKey {
        val key = try {
            keyStore.getKey(alias, null)
        } catch (error: Exception) {
            throw IllegalStateException("Android Keystore wrapping key is unavailable", error)
        } ?: throw IllegalStateException("Android Keystore wrapping key is missing")
        return key as? SecretKey
            ?: throw IllegalStateException("Android Keystore wrapping key has the wrong type")
    }

    private fun wrap(wrappingKey: SecretKey, archiveKey: ByteArray): String {
        val cipher = Cipher.getInstance(TRANSFORMATION)
        cipher.init(Cipher.ENCRYPT_MODE, wrappingKey)
        val iv = cipher.iv
        if (iv.isEmpty() || iv.size > MAX_IV_BYTES) {
            throw IllegalStateException("Android Keystore returned an invalid GCM IV")
        }
        val ciphertext = cipher.doFinal(archiveKey)
        val blob = ByteArray(2 + iv.size + ciphertext.size)
        blob[0] = BLOB_VERSION
        blob[1] = iv.size.toByte()
        System.arraycopy(iv, 0, blob, 2, iv.size)
        System.arraycopy(ciphertext, 0, blob, 2 + iv.size, ciphertext.size)
        return Base64.encodeToString(blob, Base64.NO_WRAP)
    }

    private fun unwrap(alias: String, encoded: String): ByteArray {
        val blob = try {
            Base64.decode(encoded, Base64.NO_WRAP)
        } catch (error: IllegalArgumentException) {
            throw IllegalStateException("Wrapped archive key is not valid Base64", error)
        }
        if (blob.size < 2 || blob[0] != BLOB_VERSION) {
            throw IllegalStateException("Wrapped archive key has an unsupported format")
        }
        val ivSize = blob[1].toInt() and 0xFF
        if (ivSize == 0 || ivSize > MAX_IV_BYTES || blob.size <= 2 + ivSize) {
            throw IllegalStateException("Wrapped archive key is truncated")
        }
        val cipher = Cipher.getInstance(TRANSFORMATION)
        try {
            cipher.init(
                Cipher.DECRYPT_MODE,
                wrappingKey(alias),
                GCMParameterSpec(GCM_TAG_BITS, blob, 2, ivSize),
            )
            val archiveKey = cipher.doFinal(blob, 2 + ivSize, blob.size - 2 - ivSize)
            if (archiveKey.size != ARCHIVE_KEY_BYTES) {
                archiveKey.fill(0)
                throw IllegalStateException("Unwrapped archive key has the wrong length")
            }
            return archiveKey
        } catch (error: Exception) {
            if (error is IllegalStateException) {
                throw error
            }
            throw IllegalStateException("Could not unwrap the archive key with Android Keystore", error)
        }
    }

    private companion object {
        const val ANDROID_KEYSTORE = "AndroidKeyStore"
        const val PREFERENCES_NAME = "zapfast.archive_keys"
        const val REGISTRY_ID = "registry"
        const val KEY_ALIAS_PREFIX = "zapfast-archive-"
        const val TRANSFORMATION = "AES/GCM/NoPadding"
        const val WRAPPING_KEY_BITS = 256
        const val ARCHIVE_KEY_BYTES = 32
        const val GCM_TAG_BITS = 128
        const val MAX_IV_BYTES = 255
        const val BLOB_VERSION: Byte = 1
    }
}
