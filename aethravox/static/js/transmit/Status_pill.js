import { S } from './state.js';

// ====== Status pill ======
export function updateStatus(text, color) {
    const pill = document.getElementById('sender-status');
    const dot = pill.querySelector('.transmit-status-dot');
    const t = pill.querySelector('.transmit-status-text');
    if (dot) dot.style.background = color;
    if (t) t.textContent = text;
}

// ====== Salir limpio al cerrar pestaña ======
window.addEventListener('beforeunload', () => {
    if (S.localStream) {
        if (S.ws && S.ws.readyState === 1) {
            S.ws.send(JSON.stringify({ type: 'stop_room' }));
        }
        S.localStream.getTracks().forEach(t => t.stop());
    }
    if (S.micStream) {
        S.micStream.getTracks().forEach(t => t.stop());
    }
});
