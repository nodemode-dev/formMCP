package ai.nodemode.formmcp

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.IBinder
import org.json.JSONObject
import java.io.File
import java.util.concurrent.TimeUnit

class Engine(private val context: Context) {
    val cli = File(context.applicationInfo.nativeLibraryDir, "libformmcp_cli.so")
    val formslot = File(context.applicationInfo.nativeLibraryDir, "libformslot.so")
    val port = 5625
    val address get() = "http://127.0.0.1:$port/mcp"

    fun environment(extra: Map<String, String> = emptyMap()): Map<String, String> {
        val home = File(context.filesDir, "home").apply { mkdirs() }
        val env = mutableMapOf(
            "HOME" to home.path,
            "FORMMCP_HOME" to File(context.filesDir, "formmcp").apply { mkdirs() }.path,
            "XDG_DATA_HOME" to File(home, ".local/share").path,
            "XDG_CONFIG_HOME" to File(home, ".config").path,
            "TMPDIR" to context.cacheDir.path,
            "FORMMCP_NO_SHELL_PATH" to "1",
            "FORMMCP_HTTP_PORT" to port.toString(),
        )
        if (formslot.canExecute()) env["FORMMCP_FORMSLOT_BIN"] = formslot.path
        env.putAll(extra)
        return env
    }

    fun process(args: List<String>, extra: Map<String, String> = emptyMap()): ProcessBuilder {
        val builder = ProcessBuilder(listOf(cli.path) + args).directory(context.filesDir)
        builder.environment().putAll(environment(extra))
        return builder
    }

    fun call(cmd: String, args: String, extra: Map<String, String> = emptyMap()): Result<String> = runCatching {
        require(cli.canExecute()) { context.getString(R.string.engine_missing) }
        val started = process(listOf("engine", cmd, args), extra).start()
        started.outputStream.close()
        val out = started.inputStream.bufferedReader().readText()
        val err = started.errorStream.bufferedReader().readText()
        if (!started.waitFor(300, TimeUnit.SECONDS)) {
            started.destroyForcibly()
            error("FormMCP's engine took too long")
        }
        if (started.exitValue() != 0) error(err.trim().ifEmpty { "FormMCP's engine stopped" })
        out.trim()
    }

    fun running(): Boolean = EngineService.server?.isAlive == true

    fun httpState(): JSONObject = JSONObject().put("running", running()).put("port", port).put("address", address)

    fun serve(on: Boolean) {
        val intent = Intent(context, EngineService::class.java)
        if (on) context.startForegroundService(intent) else context.stopService(intent)
    }
}

class EngineService : Service() {
    companion object {
        @Volatile
        var server: Process? = null
        private const val CHANNEL = "serving"
        private const val STOP = "ai.nodemode.formmcp.STOP"
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == STOP) {
            stopSelf()
            return START_NOT_STICKY
        }
        val engine = (application as FormmcpApp).engine
        val manager = getSystemService(NotificationManager::class.java)
        manager.createNotificationChannel(NotificationChannel(CHANNEL, getString(R.string.serving_channel), NotificationManager.IMPORTANCE_LOW))
        val open = PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE)
        val stop = PendingIntent.getService(this, 1, Intent(this, EngineService::class.java).setAction(STOP), PendingIntent.FLAG_IMMUTABLE)
        val note = Notification.Builder(this, CHANNEL)
            .setSmallIcon(R.mipmap.ic_launcher)
            .setContentTitle(getString(R.string.serving_title))
            .setContentText(getString(R.string.serving_text, engine.address))
            .setContentIntent(open)
            .setOngoing(true)
            .addAction(Notification.Action.Builder(null, getString(R.string.serving_stop), stop).build())
            .build()
        startForeground(1, note, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
        if (server?.isAlive == true) return START_STICKY
        val started = runCatching {
            engine.process(listOf("serve", "--port", engine.port.toString())).redirectErrorStream(true).redirectOutput(ProcessBuilder.Redirect.to(File("/dev/null"))).start()
        }.getOrNull()
        server = started
        if (started == null) {
            EngineProvider.clear()
            stopSelf()
            return START_NOT_STICKY
        }
        Thread {
            val token = engine.call("http_token", "{}").getOrNull()
            if (token != null && started.isAlive && server === started) {
                EngineProvider.publish("http://127.0.0.1:${engine.port}", org.json.JSONTokener(token).nextValue().toString(), "/mcp")
            }
            started.waitFor()
            if (server === started) {
                EngineProvider.clear()
                server = null
                stopSelf()
            }
        }.start()
        return START_STICKY
    }

    override fun onDestroy() {
        EngineProvider.clear()
        server?.destroy()
        server = null
        super.onDestroy()
    }
}
