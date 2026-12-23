package app.plectra

import android.app.Activity
import android.graphics.Color
import android.os.Build
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

/** Android 12 and later take an accent color from the wallpaper. Older versions have none. */
@TauriPlugin
class AccentPlugin(private val activity: Activity) : Plugin(activity) {
  @Command
  fun accent(invoke: Invoke) {
    val reply = JSObject()
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
      val accent = activity.getColor(android.R.color.system_accent1_500)
      val color = JSObject()
      color.put("red", Color.red(accent))
      color.put("green", Color.green(accent))
      color.put("blue", Color.blue(accent))
      reply.put("color", color)
    }
    invoke.resolve(reply)
  }
}
