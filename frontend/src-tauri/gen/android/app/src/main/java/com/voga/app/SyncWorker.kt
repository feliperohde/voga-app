package com.voga.app

import android.Manifest
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.ConnectivityManager
import android.os.Build
import androidx.core.app.NotificationChannelCompat
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import androidx.work.Constraints
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject

/**
 * Collects with the app closed: Android wakes it about every half hour (with a network and the
 * battery not low), the Rust core collects what is due (VogaNative.runOnce) and what changed in
 * the money followed is notified. On mobile data, big government files wait for Wi-Fi.
 */
class SyncWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {
  override suspend fun doWork(): Result {
    val metered = applicationContext.getSystemService(ConnectivityManager::class.java)?.isActiveNetworkMetered ?: true
    val json = withContext(Dispatchers.IO) { VogaNative.runOnce(applicationContext.dataDir.absolutePath, metered, BUDGET_SECONDS) }
    notify(JSONArray(json))
    return Result.success()
  }

  /** Up to [ONE_BY_ONE] alerts one by one, more in one summary. */
  private fun notify(alerts: JSONArray) {
    if (alerts.length() == 0) return
    val context = applicationContext
    if (Build.VERSION.SDK_INT >= 33 && ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) return
    val manager = NotificationManagerCompat.from(context)
    manager.createNotificationChannel(NotificationChannelCompat.Builder(CHANNEL, NotificationManagerCompat.IMPORTANCE_DEFAULT).setName("Novidades no dinheiro público").build())
    val open = PendingIntent.getActivity(
      context, 0, Intent(context, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
      PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
    )
    val list = (0 until alerts.length()).map { alerts.getJSONObject(it) }
    val base = { NotificationCompat.Builder(context, CHANNEL).setSmallIcon(R.drawable.ic_notification).setContentIntent(open).setAutoCancel(true) }
    if (list.size <= ONE_BY_ONE) {
      for (alert in list) {
        val notification = base()
          .setContentTitle("${alert.optString("investigation")}: ${alert.optString("title")}")
          .setContentText(alert.optString("body"))
          .setStyle(NotificationCompat.BigTextStyle().bigText(alert.optString("body")))
          .build()
        manager.notify(alert.optString("id").hashCode(), notification)
      }
    } else {
      val style = NotificationCompat.InboxStyle()
      list.take(6).forEach { alert: JSONObject -> style.addLine("${alert.optString("investigation")}: ${alert.optString("title")}") }
      val notification = base()
        .setContentTitle("${list.size} novidades no dinheiro público")
        .setContentText(list.map { it.optString("investigation") }.distinct().joinToString(", "))
        .setStyle(style)
        .build()
      manager.notify(SUMMARY_ID, notification)
    }
  }

  companion object {
    /** WorkManager stops a job at 10 minutes. */
    const val BUDGET_SECONDS = 7 * 60
    private const val CHANNEL = "alerts"
    private const val ONE_BY_ONE = 3
    private const val SUMMARY_ID = 1

    fun schedule(context: Context) {
      val constraints = Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).setRequiresBatteryNotLow(true).build()
      val request = PeriodicWorkRequestBuilder<SyncWorker>(30, TimeUnit.MINUTES).setConstraints(constraints).build()
      WorkManager.getInstance(context).enqueueUniquePeriodicWork("voga-sync", ExistingPeriodicWorkPolicy.KEEP, request)
    }
  }
}
