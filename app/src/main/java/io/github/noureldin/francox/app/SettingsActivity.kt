package io.github.noureldin.francox.app

import android.app.Activity
import android.os.Bundle
import android.widget.Switch
import io.github.noureldin.francox.keyboard.FrancoXPrefs

/** Suggestion settings and privacy information (specs.md §5.5). */
@Suppress("UseSwitchCompatOrMaterialCode") // Framework widgets only; no AndroidX.
class SettingsActivity : Activity() {

    private lateinit var suggestions: Switch
    private lateinit var phrases: Switch

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_settings)
        suggestions = findViewById(R.id.suggestions_switch)
        phrases = findViewById(R.id.phrases_switch)

        suggestions.setOnCheckedChangeListener { _, checked ->
            FrancoXPrefs.setSuggestionsEnabled(this, checked)
            phrases.isEnabled = checked
        }
        phrases.setOnCheckedChangeListener { _, checked ->
            FrancoXPrefs.setPhrasesEnabled(this, checked)
        }
    }

    override fun onResume() {
        super.onResume()
        // The keyboard's own toggle may have changed this meanwhile.
        suggestions.isChecked = FrancoXPrefs.suggestionsEnabled(this)
        phrases.isChecked = FrancoXPrefs.phrasesEnabled(this)
        phrases.isEnabled = suggestions.isChecked
    }
}
