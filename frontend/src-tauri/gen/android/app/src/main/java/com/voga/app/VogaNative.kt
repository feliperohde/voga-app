package com.voga.app

/** Voga's Rust core (libapp_lib.so) for the background job: src-tauri/src/android.rs. */
object VogaNative {
  init {
    System.loadLibrary("app_lib")
  }

  /** Collects until nothing is due or [budgetSeconds] pass; returns the alerts to notify, as a JSON array. */
  @JvmStatic external fun runOnce(dataDir: String, metered: Boolean, budgetSeconds: Int): String
}
