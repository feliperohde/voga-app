# Release builds shrink with R8 (build.gradle.kts): keep what is only reached by reflection or JNI.

# WorkManager builds its Room database by reflection (WorkDatabase_Impl's constructor)
-keep class * extends androidx.room.RoomDatabase { <init>(); }
# …and the workers by their class name, with (Context, WorkerParameters)
-keep class * extends androidx.work.ListenableWorker { <init>(android.content.Context, androidx.work.WorkerParameters); }

# The Rust core's JNI entry (src-tauri/src/android.rs: Java_com_voga_app_VogaNative_runOnce)
-keep class com.voga.app.VogaNative { *; }
-keepclasseswithmembernames class * { native <methods>; }
# The page's bridge to Android (MainActivity.Bridge): called by name from JavaScript
-keepclassmembers class com.voga.app.MainActivity$Bridge { @android.webkit.JavascriptInterface <methods>; }
