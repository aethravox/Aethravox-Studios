package org.aethravox.studio

import android.app.NativeActivity
import android.content.Context
import android.graphics.Rect
import android.os.Bundle
import android.text.InputType
import android.view.KeyEvent
import android.view.View
import android.view.ViewGroup
import android.view.ViewTreeObserver
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import android.view.inputmethod.InputMethodManager

class MainActivity : NativeActivity() {
    companion object {
        init {
            System.loadLibrary("aethravox_desktop")
        }
    }

    private var imeBridge: ImeBridgeView? = null
    private var imeVisible = false
    private var layoutListener: ViewTreeObserver.OnGlobalLayoutListener? = null

    private external fun nativeOnText(text: String)
    private external fun nativeOnBackspaces(count: Int)
    private external fun nativeOnEnter()
    private external fun nativeOnKeyboardHidden()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val bridge = ImeBridgeView(this).apply {
            alpha = 0f
            isFocusable = true
            isFocusableInTouchMode = true
            isClickable = false
            isLongClickable = false
        }
        addContentView(bridge, ViewGroup.LayoutParams(1, 1))
        imeBridge = bridge

        val rootView = window.decorView
        val listener = ViewTreeObserver.OnGlobalLayoutListener {
            val rect = Rect()
            rootView.getWindowVisibleDisplayFrame(rect)
            val screenHeight = rootView.rootView.height
            if (screenHeight <= 0) return@OnGlobalLayoutListener
            val keypadHeight = screenHeight - rect.bottom
            val nowVisible = keypadHeight > screenHeight * 0.15
            if (imeVisible && !nowVisible) {
                imeVisible = false
                bridge.resetComposing()
                nativeOnKeyboardHidden()
            } else if (nowVisible) {
                imeVisible = true
            }
        }
        rootView.viewTreeObserver.addOnGlobalLayoutListener(listener)
        layoutListener = listener
    }

    override fun onDestroy() {
        layoutListener?.let { l ->
            window.decorView.viewTreeObserver.removeOnGlobalLayoutListener(l)
        }
        layoutListener = null
        super.onDestroy()
    }

    @Suppress("unused")
    fun showSystemKeyboard() {
        runOnUiThread {
            val bridge = imeBridge ?: return@runOnUiThread
            bridge.resetComposing()
            bridge.requestFocus()
            val imm = getSystemService(Context.INPUT_METHOD_SERVICE) as? InputMethodManager
            val shown = imm?.showSoftInput(bridge, InputMethodManager.SHOW_IMPLICIT) ?: false
            if (!shown) {
                bridge.postDelayed({
                    bridge.requestFocus()
                    imm?.showSoftInput(bridge, InputMethodManager.SHOW_IMPLICIT)
                }, 80)
            }
        }
    }

    @Suppress("unused")
    fun hideSystemKeyboard() {
        runOnUiThread {
            val bridge = imeBridge ?: return@runOnUiThread
            bridge.resetComposing()
            val imm = getSystemService(Context.INPUT_METHOD_SERVICE) as? InputMethodManager
            imm?.hideSoftInputFromWindow(bridge.windowToken, 0)
            bridge.clearFocus()
        }
    }

    private inner class ImeBridgeView(context: Context) : View(context) {
        private var composingLen = 0

        fun resetComposing() {
            composingLen = 0
        }

        override fun onCheckIsTextEditor(): Boolean = true

        override fun onCreateInputConnection(outAttrs: EditorInfo): InputConnection {
            outAttrs.inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
            outAttrs.imeOptions = EditorInfo.IME_FLAG_NO_EXTRACT_UI or EditorInfo.IME_ACTION_DONE
            return BridgeInputConnection(this)
        }

        private inner class BridgeInputConnection(targetView: View) :
            BaseInputConnection(targetView, false) {

            override fun commitText(text: CharSequence?, newCursorPosition: Int): Boolean {
                if (composingLen > 0) {
                    nativeOnBackspaces(composingLen)
                    composingLen = 0
                }
                val str = text?.toString().orEmpty()
                if (str.isNotEmpty()) {
                    nativeOnText(str)
                }
                return true
            }

            override fun setComposingText(text: CharSequence?, newCursorPosition: Int): Boolean {
                if (composingLen > 0) {
                    nativeOnBackspaces(composingLen)
                }
                val str = text?.toString().orEmpty()
                composingLen = str.length
                if (str.isNotEmpty()) {
                    nativeOnText(str)
                }
                return true
            }

            override fun setComposingRegion(start: Int, end: Int): Boolean = true

            override fun finishComposingText(): Boolean {
                composingLen = 0
                return true
            }

            override fun deleteSurroundingText(beforeLength: Int, afterLength: Int): Boolean {
                if (beforeLength > 0) {
                    composingLen = maxOf(0, composingLen - beforeLength)
                    nativeOnBackspaces(beforeLength)
                }
                return true
            }

            override fun sendKeyEvent(event: KeyEvent): Boolean {
                if (event.action == KeyEvent.ACTION_DOWN) {
                    when (event.keyCode) {
                        KeyEvent.KEYCODE_DEL -> {
                            if (composingLen > 0) composingLen -= 1
                            nativeOnBackspaces(1)
                            return true
                        }
                        KeyEvent.KEYCODE_ENTER, KeyEvent.KEYCODE_NUMPAD_ENTER -> {
                            composingLen = 0
                            nativeOnEnter()
                            return true
                        }
                        else -> {
                            val ch = event.unicodeChar
                            if (ch > 0 && !Character.isISOControl(ch)) {
                                nativeOnText(String(Character.toChars(ch)))
                                return true
                            }
                        }
                    }
                }
                return super.sendKeyEvent(event)
            }

            override fun performEditorAction(editorAction: Int): Boolean {
                composingLen = 0
                nativeOnEnter()
                return true
            }
        }
    }
}
