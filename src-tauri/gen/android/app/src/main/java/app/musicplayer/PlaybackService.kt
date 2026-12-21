package app.musicplayer

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.wifi.WifiManager
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat

private const val CHANNEL = "playback"
private const val NOTIFICATION_ID = 1

/** Android freezes apps that nobody sees. This keeps the next song coming while music plays. */
class PlaybackService : Service() {
  private lateinit var wakeLock: PowerManager.WakeLock
  private lateinit var wifiLock: WifiManager.WifiLock

  override fun onCreate() {
    super.onCreate()
    isRunning = true
    val power = getSystemService(PowerManager::class.java)
    wakeLock = power.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "musicplayer:playback")
    val wifi = applicationContext.getSystemService(WifiManager::class.java)
    @Suppress("DEPRECATION") // The replacement only works while the screen is on.
    wifiLock = wifi.createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, "musicplayer:playback")
    wakeLock.acquire()
    wifiLock.acquire()
  }

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    val type =
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK
      else 0
    ServiceCompat.startForeground(this, NOTIFICATION_ID, notification(), type)
    return START_NOT_STICKY
  }

  override fun onTaskRemoved(rootIntent: Intent?) = stopSelf()

  override fun onDestroy() {
    isRunning = false
    wakeLock.release()
    wifiLock.release()
    super.onDestroy()
  }

  override fun onBind(intent: Intent?): IBinder? = null

  private fun notification(): Notification {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      val channel =
        NotificationChannel(CHANNEL, getString(R.string.playback), NotificationManager.IMPORTANCE_LOW)
      getSystemService(NotificationManager::class.java).createNotificationChannel(channel)
    }
    val openApp = PendingIntent.getActivity(
      this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE
    )
    return NotificationCompat.Builder(this, CHANNEL)
      .setSmallIcon(R.drawable.ic_playing)
      .setContentTitle(getString(R.string.playing))
      .setContentIntent(openApp)
      .setCategory(NotificationCompat.CATEGORY_TRANSPORT)
      .setOngoing(true)
      .build()
  }

  companion object {
    var isRunning = false
      private set
  }
}
