package app.musicplayer

import android.app.Activity
import android.content.Intent
import androidx.core.content.ContextCompat
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@TauriPlugin
class PlaybackPlugin(private val activity: Activity) : Plugin(activity) {
  private val service = Intent(activity, PlaybackService::class.java)

  @Command
  fun start(invoke: Invoke) {
    try {
      ContextCompat.startForegroundService(activity, service)
      invoke.resolve(JSObject())
    } catch (error: IllegalStateException) {
      // Android only allows this while the app is visible.
      invoke.reject("Playback in the background was not allowed", error)
    }
  }

  @Command
  fun stop(invoke: Invoke) {
    activity.stopService(service)
    invoke.resolve(JSObject())
  }
}
