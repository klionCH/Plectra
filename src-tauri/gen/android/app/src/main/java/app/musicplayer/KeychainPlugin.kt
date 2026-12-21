package app.musicplayer

import android.app.Activity
import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

private const val KEYSTORE = "AndroidKeyStore"
private const val KEY_NAME = "app-password"
private const val CIPHER = "AES/GCM/NoPadding"
private const val TAG_BITS = 128
private const val NONCE_BYTES = 12

@InvokeArg
class AccountArgs {
  lateinit var account: String
}

@InvokeArg
class PasswordArgs {
  lateinit var account: String
  lateinit var password: String
}

/**
 * Keeps the app password encrypted. The key stays in the Android Keystore and cannot be read,
 * not even by this app. Only Rust calls this; the web page has no permission to.
 */
@TauriPlugin
class KeychainPlugin(activity: Activity) : Plugin(activity) {
  private val saved = activity.getSharedPreferences("keychain", Context.MODE_PRIVATE)

  @Command
  fun load(invoke: Invoke) = answer(invoke) {
    val account = invoke.parseArgs(AccountArgs::class.java).account
    val key = existingKey()
    val encrypted = saved.getString(account, null)
    val password = if (key == null || encrypted == null) null else decrypt(key, encrypted)
    JSObject().apply { put("password", password) }
  }

  @Command
  fun save(invoke: Invoke) = answer(invoke) {
    val args = invoke.parseArgs(PasswordArgs::class.java)
    val encrypted = encrypt(existingKey() ?: createKey(), args.password)
    check(saved.edit().putString(args.account, encrypted).commit()) { "could not be written" }
    JSObject()
  }

  @Command
  fun delete(invoke: Invoke) = answer(invoke) {
    val account = invoke.parseArgs(AccountArgs::class.java).account
    check(saved.edit().remove(account).commit()) { "could not be deleted" }
    JSObject()
  }

  private fun answer(invoke: Invoke, action: () -> JSObject) {
    try {
      invoke.resolve(action())
    } catch (error: Exception) {
      invoke.reject("Android Keystore: ${error.javaClass.simpleName}", error)
    }
  }

  private fun existingKey(): SecretKey? =
    KeyStore.getInstance(KEYSTORE).apply { load(null) }.getKey(KEY_NAME, null) as SecretKey?

  private fun createKey(): SecretKey {
    val purposes = KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
    val key = KeyGenParameterSpec.Builder(KEY_NAME, purposes)
      .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
      .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
      .setKeySize(256)
      .build()
    return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, KEYSTORE)
      .apply { init(key) }
      .generateKey()
  }

  /** The keystore picks a new random nonce every time. It is stored in front of the password. */
  private fun encrypt(key: SecretKey, password: String): String {
    val cipher = Cipher.getInstance(CIPHER).apply { init(Cipher.ENCRYPT_MODE, key) }
    val encrypted = cipher.iv + cipher.doFinal(password.toByteArray())
    return Base64.encodeToString(encrypted, Base64.NO_WRAP)
  }

  private fun decrypt(key: SecretKey, encrypted: String): String {
    val bytes = Base64.decode(encrypted, Base64.NO_WRAP)
    val nonce = GCMParameterSpec(TAG_BITS, bytes, 0, NONCE_BYTES)
    val cipher = Cipher.getInstance(CIPHER).apply { init(Cipher.DECRYPT_MODE, key, nonce) }
    return String(cipher.doFinal(bytes, NONCE_BYTES, bytes.size - NONCE_BYTES))
  }
}
