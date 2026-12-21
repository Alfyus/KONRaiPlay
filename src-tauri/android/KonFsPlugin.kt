package __PACKAGE__

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.DocumentsContract
import android.provider.Settings
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@TauriPlugin
class KonFsPlugin(private val activity: Activity) : Plugin(activity) {
  private fun granted(): Boolean =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
      Environment.isExternalStorageManager()
    } else {
      activity.checkSelfPermission(Manifest.permission.WRITE_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED
    }

  private fun access(ok: Boolean): JSObject {
    val o = JSObject()
    o.put("granted", ok)
    return o
  }

  @Command
  fun hasAllFilesAccess(invoke: Invoke) {
    invoke.resolve(access(granted()))
  }

  @Command
  fun requestAllFilesAccess(invoke: Invoke) {
    if (granted()) {
      invoke.resolve(access(true))
      return
    }
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
      var intent = Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, Uri.parse("package:" + activity.packageName))
      if (intent.resolveActivity(activity.packageManager) == null) {
        intent = Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION)
      }
      startActivityForResult(invoke, intent, "accessResult")
    } else {
      activity.requestPermissions(
        arrayOf(Manifest.permission.WRITE_EXTERNAL_STORAGE, Manifest.permission.READ_EXTERNAL_STORAGE),
        4242,
      )
      invoke.resolve(access(false))
    }
  }

  @ActivityCallback
  fun accessResult(invoke: Invoke, result: ActivityResult) {
    invoke.resolve(access(granted()))
  }

  @Command
  fun pickFolder(invoke: Invoke) {
    val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE)
    startActivityForResult(invoke, intent, "folderResult")
  }

  @ActivityCallback
  fun folderResult(invoke: Invoke, result: ActivityResult) {
    val uri = result.data?.data
    val o = JSObject()
    if (result.resultCode != Activity.RESULT_OK || uri == null) {
      o.put("path", "")
      invoke.resolve(o)
      return
    }
    val path = treeToPath(uri)
    if (path == null) {
      invoke.reject("Non riesco a usare questa cartella: scegline una nella memoria del telefono.")
      return
    }
    o.put("path", path)
    invoke.resolve(o)
  }

  private fun treeToPath(uri: Uri): String? {
    val id = try {
      DocumentsContract.getTreeDocumentId(uri)
    } catch (e: Exception) {
      return null
    }
    if (id.startsWith("raw:")) return id.removePrefix("raw:")
    if (uri.authority == "com.android.providers.downloads.documents") {
      return Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS).absolutePath
    }
    if (uri.authority != "com.android.externalstorage.documents") return null
    val parts = id.split(":", limit = 2)
    val volume = parts[0]
    val rel = if (parts.size > 1) parts[1].trim('/') else ""
    val base = if (volume.equals("primary", ignoreCase = true)) {
      Environment.getExternalStorageDirectory().absolutePath
    } else {
      "/storage/$volume"
    }
    return if (rel.isEmpty()) base else "$base/$rel"
  }
}
