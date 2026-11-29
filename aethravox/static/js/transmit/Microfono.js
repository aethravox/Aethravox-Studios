import { S } from './state.js';
import { renegotiatePeer } from './Overlay_del_pointer.js';
import { showToast } from './Utilidades.js';

export function syncMicButton() {
    const btn = document.getElementById('toggle-mic-btn');
    if (!btn) return;
    if (S.micBusy) {
        btn.disabled = true;
        btn.textContent = '⏳ Cambiando micrófono…';
        return;
    }
    btn.disabled = false;
    if (S.micEnabled) {
        btn.classList.add('mic-active');
        btn.textContent = '🎙️ Micrófono: Activo (silenciar)';
    } else {
        btn.classList.remove('mic-active');
        btn.textContent = '🔇 Micrófono: Apagado (activar)';
    }
}

export async function enableMic(opts = {}) {
    if (S.micBusy || S.micEnabled) return true;
    if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
        showToast('Tu navegador no permite capturar micrófono.', 'warning');
        return false;
    }
    S.micBusy = true;
    syncMicButton();
    try {
        const micStream = await navigator.mediaDevices.getUserMedia({
            audio: {
                echoCancellation: true,
                noiseSuppression: true,
                autoGainControl: true,
            },
            video: false,
        });
        const track = micStream.getAudioTracks()[0];
        if (!track) {
            micStream.getTracks().forEach(t => t.stop());
            showToast('No se encontró ningún micrófono disponible.', 'warning');
            return false;
        }
        S.micStream = micStream;
        S.micTrack = track;
        S.micEnabled = true;

        track.addEventListener('ended', () => {
            if (S.micEnabled) {
                disableMic({ silent: true });
                showToast('El micrófono se desconectó.', 'info');
            }
        });

        // Adjuntar o reemplazar pista de audio en cada receptor conectado
        for (const [peerId, pc] of S.peerConnections.entries()) {
            const existingSender = S.audioSenders.get(peerId);
            if (existingSender) {
                try {
                    await existingSender.replaceTrack(track);
                } catch (err) {
                    console.warn(`[peer ${peerId}] replaceTrack mic:`, err);
                }
            } else if (S.localStream) {
                const sender = pc.addTrack(track, S.localStream);
                S.audioSenders.set(peerId, sender);
                await renegotiatePeer(peerId, pc);
            }
        }

        if (!opts.silent) {
            showToast('🎙️ Micrófono activado', 'success', 2200);
        }
        return true;
    } catch (err) {
        console.warn('No se pudo activar el micrófono:', err);
        showToast('No se pudo acceder al micrófono. Revisa los permisos.', 'warning');
        S.micEnabled = false;
        S.micStream = null;
        S.micTrack = null;
        return false;
    } finally {
        S.micBusy = false;
        syncMicButton();
    }
}

export async function disableMic(opts = {}) {
    if (S.micBusy) return;
    S.micBusy = true;
    syncMicButton();
    try {
        S.micEnabled = false;
        for (const [peerId, sender] of S.audioSenders.entries()) {
            try {
                await sender.replaceTrack(null);
            } catch (err) {
                console.warn(`[peer ${peerId}] replaceTrack(null) mic:`, err);
            }
        }
        if (S.micStream) {
            S.micStream.getTracks().forEach(t => t.stop());
            S.micStream = null;
        }
        S.micTrack = null;
        if (!opts.silent) {
            showToast('🔇 Micrófono silenciado', 'info', 2000);
        }
    } finally {
        S.micBusy = false;
        syncMicButton();
    }
}

export function cleanupMic() {
    S.micEnabled = false;
    S.micBusy = false;
    if (S.micStream) {
        S.micStream.getTracks().forEach(t => t.stop());
        S.micStream = null;
    }
    S.micTrack = null;
    S.audioSenders.clear();
    syncMicButton();
}

export async function toggleMic() {
    if (S.micEnabled) {
        await disableMic();
    } else {
        await enableMic();
    }
}

const micBtn = document.getElementById('toggle-mic-btn');
if (micBtn) {
    micBtn.addEventListener('click', toggleMic);
}
syncMicButton();
