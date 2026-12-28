package app.plectra

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.graphics.drawable.Icon
import android.net.wifi.WifiManager
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import androidx.core.app.ServiceCompat

private const val CHANNEL = "playback"
private const val NOTIFICATION_ID = 1

/** `press` is the name the page knows it by. */
private enum class Button(val press: String, val icon: Int, val label: Int) {
  PREVIOUS("previous", R.drawable.ic_previous, R.string.previous),
  PLAY("play", R.drawable.ic_playing, R.string.play),
  PAUSE("pause", R.drawable.ic_pause, R.string.pause),
  NEXT("next", R.drawable.ic_next, R.string.next),
}

/**
 * Android freezes apps that nobody sees. This keeps the next song coming while music plays,
 * and shows the media notification, which is also the one on the lock screen.
 */
class PlaybackService : Service() {
  private lateinit var wakeLock: PowerManager.WakeLock
  private lateinit var wifiLock: WifiManager.WifiLock

  override fun onCreate() {
    super.onCreate()
    isRunning = true
    val power = getSystemService(PowerManager::class.java)
    wakeLock = power.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "plectra:playback")
    val wifi = applicationContext.getSystemService(WifiManager::class.java)
    @Suppress("DEPRECATION") // The replacement only works while the screen is on.
    wifiLock = wifi.createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, "plectra:playback")
    wakeLock.acquire()
    wifiLock.acquire()
    createChannel()
    MediaControls.onChange = ::showNotification
  }

  /** Also receives the buttons of the notification. */
  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    intent?.action?.let(MediaControls::press)
    val type =
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK
      else 0
    ServiceCompat.startForeground(this, NOTIFICATION_ID, notification(), type)
    return START_NOT_STICKY
  }

  override fun onTaskRemoved(rootIntent: Intent?) = stopSelf()

  override fun onDestroy() {
    isRunning = false
    MediaControls.onChange = {}
    wakeLock.release()
    wifiLock.release()
    super.onDestroy()
  }

  override fun onBind(intent: Intent?): IBinder? = null

  private fun createChannel() {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
    val channel =
      NotificationChannel(CHANNEL, getString(R.string.playback), NotificationManager.IMPORTANCE_LOW)
    getSystemService(NotificationManager::class.java).createNotificationChannel(channel)
  }

  private fun showNotification() {
    getSystemService(NotificationManager::class.java).notify(NOTIFICATION_ID, notification())
  }

  /** Android 13 and later draw it from the media session; older versions use its own text and buttons. */
  private fun notification(): Notification {
    val song = MediaControls.song
    val playOrPause = if (MediaControls.isMoving) Button.PAUSE else Button.PLAY
    val openApp = PendingIntent.getActivity(
      this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE
    )
    return builder()
      .setSmallIcon(R.drawable.ic_playing)
      .setContentTitle(song?.title ?: getString(R.string.playing))
      .setContentText(song?.artist)
      .setLargeIcon(MediaControls.cover)
      .setContentIntent(openApp)
      .setCategory(Notification.CATEGORY_TRANSPORT)
      .setVisibility(Notification.VISIBILITY_PUBLIC)
      .setOngoing(true)
      .addAction(action(Button.PREVIOUS))
      .addAction(action(playOrPause))
      .addAction(action(Button.NEXT))
      .setStyle(
        Notification.MediaStyle()
          .setMediaSession(MediaControls.token)
          .setShowActionsInCompactView(0, 1, 2)
      )
      .build()
  }

  private fun builder(): Notification.Builder =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) Notification.Builder(this, CHANNEL)
    else @Suppress("DEPRECATION") Notification.Builder(this)

  private fun action(button: Button): Notification.Action {
    val press = Intent(this, PlaybackService::class.java).setAction(button.press)
    val intent = PendingIntent.getService(this, button.ordinal, press, PendingIntent.FLAG_IMMUTABLE)
    val icon = Icon.createWithResource(this, button.icon)
    return Notification.Action.Builder(icon, getString(button.label), intent).build()
  }

  companion object {
    var isRunning = false
      private set
  }
}
