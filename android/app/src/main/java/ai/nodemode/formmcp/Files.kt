package ai.nodemode.formmcp

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import org.json.JSONObject
import java.io.File
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

class Files(private val context: Context) {
    private val alias = "formmcp-provider-keys"
    private val store = File(context.filesDir, "provider-keys.json")
    private val lock = Any()

    private fun secretKey(): SecretKey {
        val keys = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (keys.getEntry(alias, null) as? KeyStore.SecretKeyEntry)?.let { return it.secretKey }
        val maker = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        maker.init(
            KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build()
        )
        return maker.generateKey()
    }

    private fun read(): JSONObject = runCatching { JSONObject(store.readText()) }.getOrDefault(JSONObject())

    private fun write(all: JSONObject) {
        val part = File(store.path + ".part")
        part.writeText(all.toString())
        part.renameTo(store)
    }

    fun has(id: String): Boolean = synchronized(lock) { read().has(id) }

    fun keep(id: String, value: String) = synchronized(lock) {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, secretKey())
        val sealed = cipher.doFinal(value.trim().toByteArray(Charsets.UTF_8))
        val all = read()
        all.put(id, Base64.encodeToString(cipher.iv, Base64.NO_WRAP) + ":" + Base64.encodeToString(sealed, Base64.NO_WRAP))
        write(all)
    }

    fun forget(id: String) = synchronized(lock) {
        val all = read()
        all.remove(id)
        write(all)
    }

    fun key(id: String): String? = synchronized(lock) {
        val kept = read().optString(id, "").takeIf { it.contains(':') } ?: return null
        runCatching {
            val (iv, sealed) = kept.split(':', limit = 2).map { Base64.decode(it, Base64.NO_WRAP) }
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.DECRYPT_MODE, secretKey(), GCMParameterSpec(128, iv))
            String(cipher.doFinal(sealed), Charsets.UTF_8)
        }.getOrNull()
    }
}
