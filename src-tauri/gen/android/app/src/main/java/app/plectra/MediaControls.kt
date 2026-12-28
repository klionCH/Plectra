package app.plectra

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.media.MediaMetadata
import android.media.session.MediaSession
import android.media.session.PlaybackState
import android.os.Handler
import android.os.Looper
import android.util.Log
import app.tauri.plugin.Channel
import app.tauri.plugin.JSObject
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.Executors

private const val TAG = "MediaControls"
private const val COVER_CONNECT_TIMEOUT_MS = 5_000
private const val COVER_READ_TIMEOUT_MS = 10_000
private const val MILLISECONDS_PER_SECOND = 1000.0
private const val BUTTONS =
  PlaybackState.ACTION_PLAY or PlaybackState.ACTION_PAUSE or PlaybackState.ACTION_PLAY_PAUSE or
    PlaybackState.ACTION_SKIP_TO_NEXT or PlaybackState.ACTION_SKIP_TO_PREVIOUS or
    PlaybackState.ACTION_SEEK_TO

/** What the page tells about the playing song. */
class Song(val title: String, val artist: String, val album: String, val seconds: Double, val cover: String)

/**
 * The media session of the app. The lock screen, the notification and cars over Bluetooth read from
 * it what plays, and send their buttons back through it. The web view has none of its own.
 *
 * Only touch it on the main thread.
 */
object MediaControls {
  private lateinit var session: MediaSession
  private val main = Handler(Looper.getMainLooper())
  private val coverLoader = Executors.newSingleThreadExecutor()
  private var buttons: Channel? = null

  var song: Song? = null
    private set
  var cover: Bitmap? = null
    private set
  var isMoving = false
    private set

  /** Runs after every change, so the notification can follow. */
  var onChange: () -> Unit = {}

  val token: MediaSession.Token
    get() = session.sessionToken

  fun start(context: Context) {
    if (::session.isInitialized) return
    session = MediaSession(context.applicationContext, TAG)
    session.setCallback(Buttons(), main)
    showTimeline(0.0, false)
  }

  fun followButtons(channel: Channel) {
    buttons = channel
  }

  fun showNowPlaying(playing: Song) {
    val isNewCover = playing.cover != song?.cover
    song = playing
    if (isNewCover) {
      cover = null
      loadCover(playing.cover)
    }
    describe()
    session.isActive = true
  }

  fun clearNowPlaying() {
    song = null
    cover = null
    session.setMetadata(null)
    session.isActive = false
    onChange()
  }

  /** While the song moves, the system moves the position on by itself. */
  fun showTimeline(seconds: Double, moving: Boolean) {
    isMoving = moving
    val state = if (moving) PlaybackState.STATE_PLAYING else PlaybackState.STATE_PAUSED
    val speed = if (moving) 1f else 0f
    session.setPlaybackState(
      PlaybackState.Builder()
        .setActions(BUTTONS)
        .setState(state, toMilliseconds(seconds), speed)
        .build()
    )
    onChange()
  }

  /** For the buttons of the notification, which older Android versions do not take from the session. */
  fun press(button: String) {
    buttons?.send(JSObject().apply { put("button", button) })
  }

  private fun describe() {
    val playing = song ?: return
    session.setMetadata(
      MediaMetadata.Builder()
        .putString(MediaMetadata.METADATA_KEY_TITLE, playing.title)
        .putString(MediaMetadata.METADATA_KEY_ARTIST, playing.artist)
        .putString(MediaMetadata.METADATA_KEY_ALBUM, playing.album)
        .putLong(MediaMetadata.METADATA_KEY_DURATION, toMilliseconds(playing.seconds))
        .putBitmap(MediaMetadata.METADATA_KEY_ALBUM_ART, cover)
        .build()
    )
    onChange()
  }

  /** A song without a cover is still shown, just without one. */
  private fun loadCover(address: String) {
    coverLoader.execute {
      val loaded = try {
        download(address)
      } catch (error: IOException) {
        Log.w(TAG, "The cover could not be loaded", error)
        null
      }
      main.post {
        if (song?.cover != address) return@post
        cover = loaded
        describe()
      }
    }
  }

  /** The address leads to the stream server of this app, which never leaves the device. */
  private fun download(address: String): Bitmap? {
    val connection = URL(address).openConnection() as HttpURLConnection
    connection.connectTimeout = COVER_CONNECT_TIMEOUT_MS
    connection.readTimeout = COVER_READ_TIMEOUT_MS
    try {
      if (connection.responseCode != HttpURLConnection.HTTP_OK) return null
      return connection.inputStream.use { BitmapFactory.decodeStream(it) }
    } finally {
      connection.disconnect()
    }
  }

  private fun toMilliseconds(seconds: Double) = (seconds * MILLISECONDS_PER_SECOND).toLong()

  private class Buttons : MediaSession.Callback() {
    override fun onPlay() = press("play")
    override fun onPause() = press("pause")
    override fun onStop() = press("pause")
    override fun onSkipToNext() = press("next")
    override fun onSkipToPrevious() = press("previous")
    override fun onSeekTo(position: Long) {
      buttons?.send(JSObject().apply {
        put("button", "seek")
        put("seconds", position / MILLISECONDS_PER_SECOND)
      })
    }
  }
}
