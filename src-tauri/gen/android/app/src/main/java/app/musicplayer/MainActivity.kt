package app.musicplayer

import android.graphics.Color
import android.os.Bundle
import android.view.View
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  override val handleBackNavigation = false
  private lateinit var page: WebView

  override fun onCreate(savedInstanceState: Bundle?) {
    val lightIcons = SystemBarStyle.dark(Color.TRANSPARENT)
    enableEdgeToEdge(lightIcons, lightIcons)
    super.onCreate(savedInstanceState)
    keepClearOfSystemBars(findViewById(android.R.id.content))
  }

  override fun onWebViewCreate(webView: WebView) {
    page = webView
    onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
      override fun handleOnBackPressed() {
        // Closing the app here would stop the music.
        if (page.canGoBack()) page.goBack() else moveTaskToBack(true)
      }
    })
  }

  /** Tauri stops the page when the app is not visible, but the page plays the music. */
  override fun onPause() {
    super.onPause()
    if (PlaybackService.isRunning) page.onResume()
  }

  /** Older web views do not tell the page about the system bars or the keyboard. */
  private fun keepClearOfSystemBars(content: View) {
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val covered = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or
          WindowInsetsCompat.Type.displayCutout() or
          WindowInsetsCompat.Type.ime()
      )
      view.setPadding(covered.left, covered.top, covered.right, covered.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }
}
