package org.aethravox.studio

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.media.AudioAttributes
import android.media.RingtoneManager
import android.net.ConnectivityManager
import android.net.Network
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import androidx.core.app.NotificationCompat
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import org.json.JSONArray
import org.json.JSONObject
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean

class AethraPushService : Service() {
    companion object {
        private const val CHANNEL_STATUS = "aethra_push_status"
        private const val CHANNEL_MESSAGES = "aethra_messages"
        private const val CHANNEL_CALLS = "aethra_calls"
        private const val SERVICE_NOTIF_ID = 1001
        private const val CALL_NOTIF_BASE_ID = 50000

        fun start(context: Context) {
            if (!AethraPushPrefs.hasSession(context)) return
            val intent = Intent(context, AethraPushService::class.java)
            try {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                    context.startForegroundService(intent)
                } else {
                    context.startService(intent)
                }
            } catch (_: Exception) {
            }
        }

        fun stop(context: Context) {
            try {
                context.stopService(Intent(context, AethraPushService::class.java))
            } catch (_: Exception) {
            }
        }
    }

    private val handler = Handler(Looper.getMainLooper())
    private val running = AtomicBoolean(false)
    private var client: OkHttpClient? = null
    private var ws: WebSocket? = null
    private var reconnectDelayMs = 2000L
    private var networkCallback: ConnectivityManager.NetworkCallback? = null
    private val lastUnreadSnapshot = ConcurrentHashMap<Long, Int>()
    private var fallbackPollActive = false

    private val reconnectRunnable = Runnable {
        if (running.get()) {
            connectSocket()
        }
    }

    private val pingRunnable = object : Runnable {
        override fun run() {
            if (!running.get()) return
            ws?.send("{\"type\":\"ping\"}")
            handler.postDelayed(this, 25_000L)
        }
    }

    private val fallbackPollRunnable = object : Runnable {
        override fun run() {
            if (!running.get() || !fallbackPollActive) return
            Thread { pollConversationsOnce() }.start()
            handler.postDelayed(this, 15_000L)
        }
    }

    override fun onCreate() {
        super.onCreate()
        createChannels()
        client = OkHttpClient.Builder()
            .pingInterval(25, TimeUnit.SECONDS)
            .connectTimeout(15, TimeUnit.SECONDS)
            .readTimeout(0, TimeUnit.MILLISECONDS)
            .build()
        registerNetworkMonitor()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (!AethraPushPrefs.hasSession(this)) {
            stopSelf()
            return START_NOT_STICKY
        }
        val statusNotif = buildStatusNotification()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startForeground(
                SERVICE_NOTIF_ID,
                statusNotif,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_REMOTE_MESSAGING
            )
        } else {
            startForeground(SERVICE_NOTIF_ID, statusNotif)
        }

        if (running.compareAndSet(false, true)) {
            connectSocket()
        } else if (ws == null && !fallbackPollActive) {
            reconnectDelayMs = 1500L
            connectSocket()
        }
        return START_STICKY
    }

    override fun onDestroy() {
        running.set(false)
        fallbackPollActive = false
        handler.removeCallbacksAndMessages(null)
        unregisterNetworkMonitor()
        try {
            ws?.close(1000, "Service stopped")
        } catch (_: Exception) {
        }
        ws = null
        super.onDestroy()
    }

    override fun onBind(intent: Intent?): IBinder? = null

    private fun createChannels() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
        val nm = getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager ?: return

        val status = NotificationChannel(
            CHANNEL_STATUS,
            "Servicio en segundo plano",
            NotificationManager.IMPORTANCE_MIN
        ).apply {
            description = "Mantiene la conexión activa para recibir mensajes y llamadas."
            setShowBadge(false)
        }
        nm.createNotificationChannel(status)

        val messages = NotificationChannel(
            CHANNEL_MESSAGES,
            "Mensajes y avisos",
            NotificationManager.IMPORTANCE_HIGH
        ).apply {
            description = "Notificaciones de mensajes nuevos y actividad en Aethravox."
            enableVibration(true)
            enableLights(true)
        }
        nm.createNotificationChannel(messages)

        val ringtoneUri = RingtoneManager.getDefaultUri(RingtoneManager.TYPE_RINGTONE)
        val audioAttrs = AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_NOTIFICATION_RINGTONE)
            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
            .build()
        val calls = NotificationChannel(
            CHANNEL_CALLS,
            "Llamadas entrantes",
            NotificationManager.IMPORTANCE_HIGH
        ).apply {
            description = "Alertas urgentes para llamadas entrantes."
            enableVibration(true)
            vibrationPattern = longArrayOf(0, 600, 350, 600, 350, 600)
            setSound(ringtoneUri, audioAttrs)
        }
        nm.createNotificationChannel(calls)
    }

    private fun buildStatusNotification(): Notification {
        val pi = PendingIntent.getActivity(
            this,
            0,
            Intent(this, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
            },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        return NotificationCompat.Builder(this, CHANNEL_STATUS)
            .setSmallIcon(android.R.drawable.stat_notify_chat)
            .setContentTitle("Aethravox Studios")
            .setContentText("Conectado para mensajes y llamadas")
            .setPriority(NotificationCompat.PRIORITY_MIN)
            .setOngoing(true)
            .setSilent(true)
            .setContentIntent(pi)
            .build()
    }

    private fun registerNetworkMonitor() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.N) return
        val cm = getSystemService(Context.CONNECTIVITY_SERVICE) as? ConnectivityManager ?: return
        val cb = object : ConnectivityManager.NetworkCallback() {
            override fun onAvailable(network: Network) {
                if (!running.get()) return
                handler.post {
                    reconnectDelayMs = 1500L
                    if (ws == null) {
                        handler.removeCallbacks(reconnectRunnable)
                        connectSocket()
                    }
                }
            }
        }
        try {
            cm.registerDefaultNetworkCallback(cb)
            networkCallback = cb
        } catch (_: Exception) {
        }
    }

    private fun unregisterNetworkMonitor() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.N) return
        val cm = getSystemService(Context.CONNECTIVITY_SERVICE) as? ConnectivityManager ?: return
        networkCallback?.let { cb ->
            try {
                cm.unregisterNetworkCallback(cb)
            } catch (_: Exception) {
            }
        }
        networkCallback = null
    }

    private fun buildWsUrl(serverUrl: String): String {
        val base = serverUrl.trim().trimEnd('/')
        val wsBase = when {
            base.startsWith("https://") -> "wss://" + base.removePrefix("https://")
            base.startsWith("http://") -> "ws://" + base.removePrefix("http://")
            else -> "wss://$base"
        }
        return "$wsBase/api/v1/chat/ws"
    }

    private fun connectSocket() {
        if (!running.get()) return
        val serverUrl = AethraPushPrefs.getServerUrl(this)
        val token = AethraPushPrefs.getToken(this)
        if (serverUrl.isEmpty() || token.isEmpty()) {
            stopSelf()
            return
        }

        try {
            ws?.cancel()
        } catch (_: Exception) {
        }
        ws = null

        val req = Request.Builder()
            .url(buildWsUrl(serverUrl))
            .header("Authorization", "Bearer $token")
            .build()

        ws = client?.newWebSocket(req, object : WebSocketListener() {
            override fun onOpen(webSocket: WebSocket, response: Response) {
                reconnectDelayMs = 2000L
                fallbackPollActive = false
                handler.removeCallbacks(fallbackPollRunnable)
                handler.removeCallbacks(pingRunnable)
                handler.postDelayed(pingRunnable, 25_000L)
            }

            override fun onMessage(webSocket: WebSocket, text: String) {
                handleServerEvent(text)
            }

            override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
                ws = null
                handler.removeCallbacks(pingRunnable)
                val code = response?.code ?: 0
                if (code == 401 || code == 403) {
                    AethraPushPrefs.clear(this@AethraPushService)
                    stopSelf()
                    return
                }
                if (code == 404) {
                    // Servidor sin actualizar aún: polling ligero de conversaciones
                    if (!fallbackPollActive) {
                        fallbackPollActive = true
                        handler.post(fallbackPollRunnable)
                    }
                    return
                }
                scheduleReconnect()
            }

            override fun onClosed(webSocket: WebSocket, code: Int, reason: String) {
                ws = null
                handler.removeCallbacks(pingRunnable)
                if (code == 1000) return
                scheduleReconnect()
            }
        })
    }

    private fun scheduleReconnect() {
        if (!running.get()) return
        handler.removeCallbacks(reconnectRunnable)
        val delay = reconnectDelayMs
        reconnectDelayMs = (reconnectDelayMs * 2).coerceAtMost(30_000L)
        handler.postDelayed(reconnectRunnable, delay)
    }

    private fun pollConversationsOnce() {
        val serverUrl = AethraPushPrefs.getServerUrl(this)
        val token = AethraPushPrefs.getToken(this)
        if (serverUrl.isEmpty() || token.isEmpty()) return
        val req = Request.Builder()
            .url("$serverUrl/api/v1/chat/conversations")
            .header("Authorization", "Bearer $token")
            .build()
        try {
            client?.newCall(req)?.execute()?.use { resp ->
                if (resp.code == 401 || resp.code == 403) {
                    AethraPushPrefs.clear(this)
                    stopSelf()
                    return
                }
                if (!resp.isSuccessful) return
                val raw = resp.body?.string() ?: return
                val arr = JSONArray(raw)
                for (i in 0 until arr.length()) {
                    val obj = arr.getJSONObject(i)
                    val convId = obj.optLong("id", 0L)
                    val unread = obj.optInt("unread_count", 0)
                    val prev = lastUnreadSnapshot.put(convId, unread)
                    if (prev != null && unread > prev && !MainActivity.isForeground) {
                        val name = obj.optString("name", "Nuevo mensaje")
                        val preview = obj.optString("last_message", "Tienes un mensaje sin leer")
                        showMessageNotification(convId, name, preview)
                    }
                }
            }
        } catch (_: Exception) {
        }
    }

    private fun handleServerEvent(raw: String) {
        val obj = try {
            JSONObject(raw)
        } catch (_: Exception) {
            return
        }
        when (obj.optString("type")) {
            "message" -> {
                if (obj.optBoolean("is_self", false)) return
                val senderId = obj.optLong("sender_id", 0L)
                val myId = AethraPushPrefs.getUserId(this)
                if (myId > 0L && senderId == myId) return

                val convId = obj.optLong("conversation_id", 0L)
                val sender = obj.optString("sender_name", "Nuevo mensaje").ifBlank { "Nuevo mensaje" }
                val rawBody = obj.optString("body", "")
                val preview = when {
                    rawBody.startsWith("[IMAGE]") -> "📷 Imagen"
                    rawBody.startsWith("[VOICE]") -> "🎙️ Nota de voz"
                    rawBody.startsWith("[FILE]") -> "📎 Archivo"
                    rawBody.length > 140 -> rawBody.take(140) + "…"
                    else -> rawBody
                }
                if (!MainActivity.isForeground) {
                    showMessageNotification(convId, sender, preview)
                }
            }
            "call_incoming" -> {
                val convId = obj.optLong("conversation_id", 0L)
                val callId = obj.optString("call_id", "")
                val fromName = obj.optString("from_name", "Llamada entrante").ifBlank { "Llamada entrante" }
                val callType = obj.optString("call_type", "voice")
                showIncomingCallNotification(convId, callId, fromName, callType)
            }
            "call_end", "call_rejected", "call_accepted" -> {
                val callId = obj.optString("call_id", "")
                cancelCallNotification(callId)
            }
        }
    }

    private fun openChatPendingIntent(convId: Long, reqCode: Int): PendingIntent {
        val intent = Intent(this, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
            putExtra("extra_conv_id", convId)
        }
        return PendingIntent.getActivity(
            this,
            reqCode,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
    }

    private fun showMessageNotification(convId: Long, title: String, body: String) {
        val nm = getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager ?: return
        val notifId = if (convId > 0L) (10_000 + (convId % 30_000)).toInt() else 10_000
        val notif = NotificationCompat.Builder(this, CHANNEL_MESSAGES)
            .setSmallIcon(android.R.drawable.stat_notify_chat)
            .setContentTitle(title)
            .setContentText(body)
            .setStyle(NotificationCompat.BigTextStyle().bigText(body))
            .setPriority(NotificationCompat.PRIORITY_HIGH)
            .setCategory(NotificationCompat.CATEGORY_MESSAGE)
            .setAutoCancel(true)
            .setContentIntent(openChatPendingIntent(convId, notifId))
            .build()
        try {
            nm.notify(notifId, notif)
        } catch (_: SecurityException) {
        }
    }

    private fun showIncomingCallNotification(
        convId: Long,
        callId: String,
        fromName: String,
        callType: String
    ) {
        val nm = getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager ?: return
        val notifId = CALL_NOTIF_BASE_ID + (callId.hashCode() and 0x0FFF)
        val label = if (callType == "video") "Videollamada entrante" else "Llamada de voz entrante"
        val pi = openChatPendingIntent(convId, notifId)
        val notif = NotificationCompat.Builder(this, CHANNEL_CALLS)
            .setSmallIcon(android.R.drawable.sym_call_incoming)
            .setContentTitle(fromName)
            .setContentText("📞 $label — Toca para abrir")
            .setPriority(NotificationCompat.PRIORITY_MAX)
            .setCategory(NotificationCompat.CATEGORY_CALL)
            .setAutoCancel(true)
            .setTimeoutAfter(45_000L)
            .setFullScreenIntent(pi, true)
            .setContentIntent(pi)
            .build()
        try {
            nm.notify(notifId, notif)
        } catch (_: SecurityException) {
        }
    }

    private fun cancelCallNotification(callId: String) {
        if (callId.isEmpty()) return
        val nm = getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager ?: return
        val notifId = CALL_NOTIF_BASE_ID + (callId.hashCode() and 0x0FFF)
        nm.cancel(notifId)
    }
}
