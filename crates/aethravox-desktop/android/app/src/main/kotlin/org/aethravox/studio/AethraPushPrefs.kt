package org.aethravox.studio

import android.content.Context

object AethraPushPrefs {
    private const val PREFS_NAME = "aethra_push_prefs"
    private const val KEY_SERVER_URL = "server_url"
    private const val KEY_TOKEN = "session_token"
    private const val KEY_USER_ID = "user_id"

    fun save(context: Context, serverUrl: String, token: String, userId: Long) {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .edit()
            .putString(KEY_SERVER_URL, serverUrl.trim().trimEnd('/'))
            .putString(KEY_TOKEN, token.trim())
            .putLong(KEY_USER_ID, userId)
            .apply()
    }

    fun clear(context: Context) {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .edit()
            .remove(KEY_TOKEN)
            .remove(KEY_USER_ID)
            .apply()
    }

    fun getServerUrl(context: Context): String {
        return context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .getString(KEY_SERVER_URL, "") ?: ""
    }

    fun getToken(context: Context): String {
        return context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .getString(KEY_TOKEN, "") ?: ""
    }

    fun getUserId(context: Context): Long {
        return context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .getLong(KEY_USER_ID, 0L)
    }

    fun hasSession(context: Context): Boolean {
        val url = getServerUrl(context)
        val tok = getToken(context)
        return url.isNotEmpty() && tok.isNotEmpty()
    }
}
