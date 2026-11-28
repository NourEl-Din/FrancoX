package io.github.noureldin.francox.keyboard

import android.content.Context
import android.content.SharedPreferences

/** User settings, in app-private storage. Shared by the keyboard and the app. */
object FrancoXPrefs {
    private const val FILE = "francox_settings"
    const val KEY_SUGGESTIONS = "suggestions_enabled"
    const val KEY_PHRASES = "phrase_suggestions_enabled"

    /** Fully qualified class name of the app's settings screen. */
    const val SETTINGS_ACTIVITY = "io.github.noureldin.francox.app.SettingsActivity"

    private fun prefs(context: Context): SharedPreferences =
        context.getSharedPreferences(FILE, Context.MODE_PRIVATE)

    fun suggestionsEnabled(context: Context): Boolean = prefs(context).getBoolean(KEY_SUGGESTIONS, true)

    fun setSuggestionsEnabled(context: Context, enabled: Boolean) =
        prefs(context).edit().putBoolean(KEY_SUGGESTIONS, enabled).apply()

    fun phrasesEnabled(context: Context): Boolean = prefs(context).getBoolean(KEY_PHRASES, true)

    fun setPhrasesEnabled(context: Context, enabled: Boolean) =
        prefs(context).edit().putBoolean(KEY_PHRASES, enabled).apply()
}
