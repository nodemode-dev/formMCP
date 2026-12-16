package ai.nodemode.formmcp

import android.Manifest
import android.annotation.SuppressLint
import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.graphics.Color
import android.os.Bundle
import android.view.InputDevice
import android.view.View
import android.view.ViewGroup
import android.webkit.RenderProcessGoneDetail
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import android.widget.TextView
import androidx.activity.OnBackPressedCallback
import androidx.appcompat.app.AppCompatActivity
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.webkit.JavaScriptReplyProxy
import androidx.webkit.WebViewAssetLoader
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import org.json.JSONArray
import org.json.JSONObject
import org.json.JSONTokener
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit

class MainActivity : AppCompatActivity() {
    companion object {
        private const val HOST = "appassets.androidplatform.net"
        private const val ORIGIN = "https://$HOST"
        private const val PORTAL = "studio.formai.portal"
        private val EMPTY_ENTRY = JSONObject().put("outcome", "none").put("appimage", false).put("enabled", false).put("path", "")
    }

    private lateinit var root: FrameLayout
    private var web: WebView? = null
    private val io = Executors.newFixedThreadPool(2)
    private val app get() = application as FormmcpApp

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        root = FrameLayout(this).apply { setBackgroundColor(Color.rgb(17, 17, 17)) }
        setContentView(root)
        ViewCompat.setOnApplyWindowInsetsListener(root) { view, insets ->
            val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
            view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            WindowInsetsCompat.CONSUMED
        }
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                moveTaskToBack(true)
            }
        })
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT) || !WebViewFeature.isFeatureSupported(WebViewFeature.WEB_MESSAGE_LISTENER)) {
            say(getString(R.string.webview_old))
            return
        }
        open()
    }

    override fun onDestroy() {
        web?.let {
            root.removeView(it)
            it.destroy()
        }
        web = null
        super.onDestroy()
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        web?.evaluateJavascript("window.__FORM_PLATFORM__&&(window.__FORM_PLATFORM__.form=${JSONObject.quote(form())});document.documentElement.dataset.form=${JSONObject.quote(form())};", null)
    }

    private fun say(text: String) {
        root.removeAllViews()
        root.addView(TextView(this).apply {
            setTextColor(Color.rgb(247, 247, 247))
            textSize = 16f
            setPadding(48, 48, 48, 48)
            this.text = text
        })
    }

    private fun form(): String {
        val wide = resources.configuration.screenWidthDp
        val pointer = InputDevice.getDeviceIds().any { InputDevice.getDevice(it)?.supportsSource(InputDevice.SOURCE_MOUSE) == true }
        return when {
            wide >= 1024 && pointer -> "desktop"
            wide >= 600 -> "tablet"
            else -> "phone"
        }
    }

    private fun shim(): String {
        val platform = JSONObject().put("os", "android").put("form", form()).toString()
        return """
            window.__FORM_PLATFORM__=$platform;
            (function(){var n=0,w={};
            FormmcpAndroid.onmessage=function(e){var m=JSON.parse(e.data),p=w[m.t];if(!p)return;delete w[m.t];if(m.ok)p[0](m.v);else p[1](m.v);};
            var invoke=function(c,a){return new Promise(function(r,j){var t=String(++n);w[t]=[r,j];FormmcpAndroid.postMessage(JSON.stringify({t:t,c:c,a:a||{}}));});};
            window.__TAURI__={core:{invoke:invoke}};})();
        """.trimIndent()
    }

    @SuppressLint("SetJavaScriptEnabled")
    private fun open() {
        val assets = WebViewAssetLoader.AssetsPathHandler(this)
        val loader = WebViewAssetLoader.Builder().setDomain(HOST).addPathHandler("/") { path -> assets.handle("web/" + path.ifEmpty { "index.html" }) }.build()
        val view = WebView(this)
        web = view
        view.setBackgroundColor(Color.rgb(17, 17, 17))
        view.visibility = View.INVISIBLE
        view.settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = true
            allowFileAccess = false
            allowContentAccess = false
            setSupportMultipleWindows(false)
            setSupportZoom(false)
            builtInZoomControls = false
            displayZoomControls = false
            textZoom = 100
            userAgentString = "$userAgentString FormMCP-Android/${BuildConfig.VERSION_NAME}"
        }
        WebViewCompat.addWebMessageListener(view, "FormmcpAndroid", setOf(ORIGIN)) { _, message, origin, isMainFrame, reply ->
            if (origin.toString().trimEnd('/') == ORIGIN && isMainFrame) receive(message.data ?: "", reply)
        }
        WebViewCompat.addDocumentStartJavaScript(view, shim(), setOf(ORIGIN))
        view.webViewClient = object : WebViewClient() {
            override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? = loader.shouldInterceptRequest(request.url)

            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                if (request.url.host == HOST) return false
                runCatching { startActivity(Intent(Intent.ACTION_VIEW, request.url).addCategory(Intent.CATEGORY_BROWSABLE)) }
                return true
            }

            override fun onPageFinished(view: WebView, url: String?) {
                view.visibility = View.VISIBLE
            }

            override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
                root.removeView(view)
                view.destroy()
                web = null
                recreate()
                return true
            }
        }
        root.addView(view, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        view.loadUrl("$ORIGIN/index.html")
    }

    private fun receive(text: String, reply: JavaScriptReplyProxy) {
        val asked = runCatching { JSONObject(text) }.getOrNull() ?: return
        val token = asked.optString("t")
        val cmd = asked.optString("c")
        val args = asked.optJSONObject("a") ?: JSONObject()
        io.execute {
            val outcome = runCatching { answer(cmd, args) }
            val back = JSONObject().put("t", token)
            outcome.onSuccess { back.put("ok", true).put("v", it ?: JSONObject.NULL) }
                .onFailure { back.put("ok", false).put("v", it.message ?: it.javaClass.simpleName) }
            runOnUiThread { runCatching { reply.postMessage(back.toString()) } }
        }
    }

    private fun parsed(text: String): Any? = if (text.isBlank()) null else JSONTokener(text).nextValue()

    private fun engine(cmd: String, args: JSONObject, extra: Map<String, String> = emptyMap()): Any? = parsed(app.engine.call(cmd, args.toString(), extra).getOrThrow())

    private fun answer(cmd: String, args: JSONObject): Any? = when (cmd) {
        "engine" -> engineCommand(args.optString("cmd"), args.optJSONObject("args") ?: JSONObject())
        "snapshot" -> withEngines((engine("snapshot", args) as JSONObject).put("http", app.engine.httpState()))
        "http_switch" -> serve(args.optBoolean("on"))
        "log_tail", "http_token", "http_rotate", "set_for", "set_expose", "set_start", "set_tool", "tool_list", "safety" -> engine(cmd, args)
        "app_ready" -> null
        "notices" -> assets.open("notices/THIRD-PARTY-NOTICES.txt").bufferedReader().readText()
        "desktop_entry_status", "desktop_entry_set" -> EMPTY_ENTRY
        "ui_scale_get" -> 1.0
        "open_portal" -> openPortal()
        else -> error("Not available on Android: this part of FormMCP needs a computer")
    }

    private fun packageOf(row: JSONObject): String {
        val given = row.optJSONObject("suite")?.optJSONObject("android")?.optString("package").orEmpty()
        return given.ifBlank { "ai.nodemode.${row.optString("id")}" }
    }

    private fun withEngines(snapshot: JSONObject): JSONObject {
        val apps = snapshot.optJSONArray("apps") ?: return snapshot
        var installed = 0
        var answered = 0
        val otherKey = mutableListOf<String>()
        for (i in 0 until apps.length()) {
            val row = apps.getJSONObject(i)
            val pkg = packageOf(row)
            if (pkg == packageName || !EngineProvider.installed(this, pkg)) continue
            installed += 1
            row.put("installed", true)
            val found = EngineProvider.query(this, pkg)
            if (found == null) {
                if (!EngineProvider.sameSigner(this, pkg)) otherKey.add(row.optString("name", pkg))
                continue
            }
            answered += 1
            row.put("engine", found.address + found.mcp)
        }
        val signed = if (otherKey.isEmpty()) "" else "; signed with a different key than FormMCP, so they cannot answer: ${otherKey.joinToString(", ")}"
        val note = when {
            installed == 0 -> "no other Form app is installed on this device"
            answered == 0 && otherKey.isEmpty() -> "$installed Form apps installed, none answered: their engines are not running"
            answered == 0 -> "$installed Form apps installed, none answered$signed"
            else -> "$answered of $installed Form apps answer with their engine on this device$signed"
        }
        return snapshot.put("engines_note", note)
    }

    private fun serve(on: Boolean): JSONObject {
        if (on && checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
            runOnUiThread { requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 2) }
        }
        app.engine.serve(on)
        repeat(30) {
            if (app.engine.running() == on) return app.engine.httpState()
            Thread.sleep(100)
        }
        return app.engine.httpState()
    }

    private fun openPortal(): Any? {
        val launch = packageManager.getLaunchIntentForPackage(PORTAL) ?: error("FormPortal is not installed on this device")
        runOnUiThread { startActivity(launch) }
        return null
    }

    private fun withKeys(value: Any?): Any? {
        val list = (value as? JSONObject)?.optJSONArray("list") ?: return value
        for (i in 0 until list.length()) {
            val row = list.getJSONObject(i)
            if (!row.isNull("key")) row.put("key", app.files.has(row.getString("id")))
        }
        return value
    }

    private fun keyEnv(id: String): Map<String, String> {
        val key = app.files.key(id) ?: return emptyMap()
        return mapOf("FORMMCP_PROVIDER" to id, "FORMMCP_PROVIDER_KEY" to key)
    }

    private fun engineCommand(cmd: String, args: JSONObject): Any? = when (cmd) {
        "providers", "provider_save", "provider_use", "assistant_set" -> withKeys(engine(cmd, args))
        "provider_remove" -> {
            app.files.forget(args.optString("id"))
            withKeys(engine(cmd, args))
        }
        "provider_key" -> {
            val id = args.optString("id")
            if (args.isNull("value")) app.files.forget(id) else app.files.keep(id, args.optString("value"))
            withKeys(engine("providers", JSONObject()))
        }
        "provider_models" -> engine(cmd, args, keyEnv(args.optString("id")))
        "assistant_send" -> {
            val active = (engine("providers", JSONObject()) as JSONObject).optString("active")
            engine(cmd, args, keyEnv(active))
        }
        "dock" -> dock()
        "dock_start" -> dockStart(args.optString("id"))
        "titlebar_get" -> JSONObject().put("desktop", false)
        else -> engine(cmd, args)
    }

    private fun steps(): String = (if (Termux.installed(this)) "" else "Install Termux. ") + Termux.STEPS.joinToString(" ")

    private fun probe(): Termux.State {
        val waiting = CountDownLatch(1)
        var state = Termux.State(Termux.installed(this), Termux.permitted(this), false, emptyList(), "")
        Termux.probe(this) {
            state = it
            waiting.countDown()
        }
        waiting.await(10, TimeUnit.SECONDS)
        return state
    }

    private fun dock(): JSONArray {
        val rows = JSONArray()
        val state = probe()
        if (state.installed && !state.permitted) runOnUiThread { requestPermissions(arrayOf(Termux.PERMISSION), 7) }
        for (agent in state.found) {
            rows.put(JSONObject().put("id", agent.id).put("label", agent.label).put("found", true).put("how", "termux").put("hint", "").put("note", "In Termux"))
        }
        if (!state.ready()) {
            rows.put(JSONObject().put("id", "termux").put("label", "Agents in Termux").put("found", false).put("how", "termux").put("hint", listOf(state.note, steps()).filter { it.isNotBlank() }.joinToString(" ")))
        }
        val desktop = engine("dock", JSONObject()) as JSONArray
        for (i in 0 until desktop.length()) {
            val row = desktop.getJSONObject(i)
            if (row.optString("id") == "ollama" || row.optString("id") == "providers") {
                if (row.optString("id") == "ollama") row.put("hint", "Set Ollama's address in Settings, Provider: a computer on your network, or Ollama in Termux")
                rows.put(row)
            }
        }
        return rows
    }

    private fun dockStart(id: String): JSONObject {
        if (id == "ollama" || id == "providers") return JSONObject().put("id", id).put("done", "providers")
        if (id == "terminal") {
            val launch = packageManager.getLaunchIntentForPackage(Termux.PACKAGE) ?: error(steps())
            runOnUiThread { startActivity(launch) }
            return JSONObject().put("id", id).put("done", "terminal").put("note", "Termux opened.")
        }
        val agent = Termux.AGENTS.firstOrNull { it.id == id } ?: error("Not available on Android: $id runs only on a computer")
        if (!Termux.permitted(this)) {
            if (Termux.installed(this)) runOnUiThread { requestPermissions(arrayOf(Termux.PERMISSION), 7) }
            error(steps())
        }
        if (!Termux.start(this, agent.id)) error("Termux refused to start ${agent.label}. ${steps()}")
        return JSONObject().put("id", id).put("done", "terminal").put("note", "${agent.label} started in Termux.")
    }
}
