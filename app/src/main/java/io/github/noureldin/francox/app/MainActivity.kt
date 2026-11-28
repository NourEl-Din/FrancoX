package io.github.noureldin.francox.app

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.provider.Settings
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.TextView
import io.github.noureldin.francox.keyboard.engine.FrancoXEngine
import kotlin.concurrent.thread

/** Onboarding: enable and select the keyboard, try it, see versions. */
class MainActivity : Activity() {

    private lateinit var enableStatus: TextView
    private lateinit var selectStatus: TextView
    private lateinit var version: TextView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)
        enableStatus = findViewById(R.id.enable_status)
        selectStatus = findViewById(R.id.select_status)
        version = findViewById(R.id.version)

        findViewById<Button>(R.id.enable_button).setOnClickListener {
            startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS))
        }
        findViewById<Button>(R.id.select_button).setOnClickListener {
            getSystemService(InputMethodManager::class.java).showInputMethodPicker()
        }
        findViewById<Button>(R.id.settings_button).setOnClickListener {
            startActivity(Intent(this, SettingsActivity::class.java))
        }
        loadVersions()
    }

    override fun onResume() {
        super.onResume()
        refreshStatus()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        // The keyboard picker is a dialog; re-check once it closes.
        if (hasFocus) refreshStatus()
    }

    private fun refreshStatus() {
        val imm = getSystemService(InputMethodManager::class.java)
        val enabled = imm.enabledInputMethodList.any { it.packageName == packageName }
        val selected = runCatching {
            Settings.Secure.getString(contentResolver, Settings.Secure.DEFAULT_INPUT_METHOD)
                ?.startsWith("$packageName/") == true
        }.getOrDefault(false)
        enableStatus.setText(if (enabled) R.string.status_done else R.string.status_todo)
        selectStatus.setText(if (selected) R.string.status_done else R.string.status_todo)
    }

    private fun loadVersions() {
        val appVersion = packageManager.getPackageInfo(packageName, 0).versionName ?: "?"
        thread(name = "francox-version") {
            val engineVersion = FrancoXEngine.create()?.use { it.version }
            runOnUiThread {
                if (!isDestroyed) {
                    version.text = getString(
                        R.string.version_format,
                        appVersion,
                        engineVersion ?: getString(R.string.engine_unavailable),
                    )
                }
            }
        }
    }
}
