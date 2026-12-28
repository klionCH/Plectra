package app.plectra

import android.app.Activity
import android.content.Intent
import androidx.core.content.ContextCompat
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Channel
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
class NowPlayingArgs {
  lateinit var title: String
  lateinit var artist: String
  lateinit var album: String
  var seconds = 0.0
  lateinit var cover: String
}

@InvokeArg
class TimelineArgs {
  var seconds = 0.0
  var isMoving = false
}

@InvokeArg
class ButtonsArgs {
  lateinit var buttons: Channel
}

/** Only Rust calls this; the web page has no permission to. */
@TauriPlugin
class PlaybackPlugin(private val activity: Activity) : Plugin(activity) {
  private val service = Intent(activity, PlaybackService::class.java)

  init {
    activity.runOnUiThread { MediaControls.start(activity) }
  }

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

  @Command
  fun showNowPlaying(invoke: Invoke) {
    val args = invoke.parseArgs(NowPlayingArgs::class.java)
    val song = Song(args.title, args.artist, args.album, args.seconds, args.cover)
    onMainThread(invoke) { MediaControls.showNowPlaying(song) }
  }

  @Command
  fun clearNowPlaying(invoke: Invoke) = onMainThread(invoke) { MediaControls.clearNowPlaying() }

  @Command
  fun showTimeline(invoke: Invoke) {
    val args = invoke.parseArgs(TimelineArgs::class.java)
    onMainThread(invoke) { MediaControls.showTimeline(args.seconds, args.isMoving) }
  }

  @Command
  fun followButtons(invoke: Invoke) {
    val channel = invoke.parseArgs(ButtonsArgs::class.java).buttons
    onMainThread(invoke) { MediaControls.followButtons(channel) }
  }

  private fun onMainThread(invoke: Invoke, change: () -> Unit) {
    activity.runOnUiThread {
      change()
      invoke.resolve(JSObject())
    }
  }
}
