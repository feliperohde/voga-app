package com.voga.app

import android.Manifest
import android.content.Intent
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.app.NotificationManagerCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  private val askNotifications = registerForActivityResult(ActivityResultContracts.RequestPermission()) {}
  private var webView: WebView? = null
  // Where the status bar and the navigation bar cover the page, in CSS pixels
  @Volatile private var insetTop = 0f
  @Volatile private var insetBottom = 0f

  override fun onCreate(savedInstanceState: Bundle?) {
    bars(dark = false)
    super.onCreate(savedInstanceState)
    // Edge to edge: the page draws under the status bar and the navigation bar and keeps its
    // content clear of them with --inset-top / --inset-bottom (globals.css), so the top bar's
    // color runs under the clock. The sides (a notch in landscape) and the keyboard are kept
    // clear here, so no page has to know about them.
    val content = findViewById<View>(android.R.id.content)
    // AppCompat's layout around the page fits the system bars (fitsSystemWindows) and would pad
    // the page itself before this listener sees the insets
    var parent = content.parent
    while (parent is View && parent !== window.decorView) {
      parent.fitsSystemWindows = false
      parent = parent.parent
    }
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
      val ime = insets.getInsets(WindowInsetsCompat.Type.ime())
      view.setPadding(bars.left, 0, bars.right, ime.bottom)
      val density = resources.displayMetrics.density
      insetTop = bars.top / density
      insetBottom = if (ime.bottom > 0) 0f else bars.bottom / density
      pushInsets()
      WindowInsetsCompat.CONSUMED
    }
    // Collection with the app closed, and its alerts
    SyncWorker.schedule(this)
  }

  override fun onWebViewCreate(webView: WebView) {
    this.webView = webView
    webView.addJavascriptInterface(Bridge(), "VogaAndroid")
    // Back closes what is open over the page (a menu, the drawer, a dialog: lib/android.ts) before
    // going back a page; added after WryActivity's own callback, so it runs first
    onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
      override fun handleOnBackPressed() {
        webView.evaluateJavascript("window.__vogaBack ? window.__vogaBack() : false") { handled ->
          if (handled == "true") return@evaluateJavascript
          if (webView.canGoBack()) {
            webView.goBack()
          } else {
            isEnabled = false
            onBackPressedDispatcher.onBackPressed()
            isEnabled = true
          }
        }
      }
    })
    // Debug builds can be inspected from chrome://inspect
    if (applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0) WebView.setWebContentsDebuggingEnabled(true)
  }

  /** Transparent bars whose icons contrast with the app's theme (not the phone's). */
  private fun bars(dark: Boolean) {
    val style = if (dark) SystemBarStyle.dark(Color.TRANSPARENT) else SystemBarStyle.light(Color.TRANSPARENT, Color.TRANSPARENT)
    enableEdgeToEdge(statusBarStyle = style, navigationBarStyle = style)
    // What shows for a moment before the page paints, and around it in the keyboard's gap
    window.setBackgroundDrawable(ColorDrawable(if (dark) Color.parseColor("#0E1013") else Color.WHITE))
  }

  private fun pushInsets() {
    val view = webView ?: return
    val js = "(function(){var s=document.documentElement.style;s.setProperty('--inset-top','${insetTop}px');s.setProperty('--inset-bottom','${insetBottom}px')})()"
    view.post { view.evaluateJavascript(js, null) }
  }

  private fun notificationsAllowed(): Boolean =
    NotificationManagerCompat.from(this).areNotificationsEnabled() &&
      (Build.VERSION.SDK_INT < 33 || checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED)

  /** What the page can ask of Android (frontend/src/lib/android.ts). Runs on a WebView thread. */
  inner class Bridge {
    @JavascriptInterface
    fun insets(): String = "$insetTop,$insetBottom"

    @JavascriptInterface
    fun setDarkBars(dark: Boolean) {
      runOnUiThread { bars(dark) }
    }

    @JavascriptInterface
    fun notificationsAllowed(): Boolean = this@MainActivity.notificationsAllowed()

    /**
     * Asks for notifications when they mean something (a city was just followed): Android's
     * dialog the first times, the app's notification settings once Android stops showing it.
     */
    @JavascriptInterface
    fun askNotifications() {
      runOnUiThread {
        if (notificationsAllowed()) return@runOnUiThread
        val prefs = getSharedPreferences("voga", MODE_PRIVATE)
        val asked = prefs.getBoolean("notifications_asked", false)
        if (Build.VERSION.SDK_INT >= 33 && (!asked || shouldShowRequestPermissionRationale(Manifest.permission.POST_NOTIFICATIONS))) {
          prefs.edit().putBoolean("notifications_asked", true).apply()
          askNotifications.launch(Manifest.permission.POST_NOTIFICATIONS)
        } else {
          startActivity(Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, packageName))
        }
      }
    }
  }
}
