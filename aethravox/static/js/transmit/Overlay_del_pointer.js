import { S } from './state.js';
import { bitrateForQuality } from './Bitrate.js';

// ====== Overlay del pointer del receptor con control ======

export function hidePointerOverlay() {
    const ov = document.getElementById('pointer-overlay');
    if (ov) ov.hidden = true;
}

export function showPointer(x, y, display) {
    const ov = document.getElementById('pointer-overlay');
    if (!ov) return;
    ov.hidden = false;
    // x, y están en normalized (0-1) → convertir a % del preview-wrap.
    ov.style.left = (x * 100) + '%';
    ov.style.top = (y * 100) + '%';
    if (display) {
        document.getElementById('pointer-name').textContent = display;
    }
    // Auto-ocultar tras 2s sin moverse (evita pointer colgado).
    clearTimeout(S.pointerHideTimer);
    S.pointerHideTimer = setTimeout(hidePointerOverlay, 2000);
}

export function showClickRipple(x, y) {
    const container = document.getElementById('ripple-container');
    if (!container) return;
    const ripple = document.createElement('div');
    ripple.className = 'transmit-click-ripple';
    ripple.style.left = (x * 100) + '%';
    ripple.style.top = (y * 100) + '%';
    container.appendChild(ripple);
    setTimeout(() => ripple.remove(), 800);
}

export function handleControlInput(d) {
    const x = parseFloat(d.x || 0);
    const y = parseFloat(d.y || 0);
    const display = S.peerDisplayMap.get(d.from) || 'Receptor';
    if (d.input_type === 'move') {
        showPointer(x, y, display);
    } else if (d.input_type === 'click') {
        showClickRipple(x, y);
        showPointer(x, y, display);
        tryInjectClick(x, y);
    }
}

export function tryInjectClick(nx, ny) {
    const video = document.getElementById('sender-preview');
    if (!video || video.hidden) return;
    const rect = video.getBoundingClientRect();
    const realX = rect.left + nx * rect.width;
    const realY = rect.top + ny * rect.height;
    try {
        const el = document.elementFromPoint(realX, realY);
        if (el && el !== video) {
            el.click();
        }
    } catch (e) {
        // Silencioso — solo un intento de bonus.
    }
}

export async function renegotiatePeer(peerId, pc) {
    if (!pc || !S.ws || S.ws.readyState !== 1) return;
    try {
        const offer = await pc.createOffer({ offerToReceiveVideo: false, offerToReceiveAudio: false });
        await pc.setLocalDescription(offer);
        S.ws.send(JSON.stringify({
            type: 'offer',
            to: peerId,
            sdp: offer.sdp,
        }));
    } catch (e) {
        console.error(`[peer ${peerId}] createOffer:`, e);
    }
}

// ====== Crear PeerConnection para un receptor nuevo ======
export async function createPeerForReceiver(peerId, _peerDisplay) {
    const iceServers = (typeof window !== 'undefined' && Array.isArray(window.ICE_SERVERS))
        ? window.ICE_SERVERS
        : (typeof ICE_SERVERS !== 'undefined' ? ICE_SERVERS : []);
    const pc = new RTCPeerConnection({ iceServers });
    S.peerConnections.set(peerId, pc);
    S.pendingIce.set(peerId, []);

    // Añadir tracks locales (video + micrófono si está activo)
    if (S.localStream) {
        S.localStream.getTracks().forEach(track => {
            const sender = pc.addTrack(track, S.localStream);
            if (track.kind === 'video') {
                const maxBitrate = bitrateForQuality(S.chosenQuality);
                if (maxBitrate > 0) {
                    const params = sender.getParameters();
                    if (!params.encodings || params.encodings.length === 0) {
                        params.encodings = [{}];
                    }
                    params.encodings[0].maxBitrate = maxBitrate;
                    sender.setParameters(params).catch(e => console.warn('setParameters:', e));
                }
            }
        });
        if (S.micEnabled && S.micTrack) {
            const audioSender = pc.addTrack(S.micTrack, S.localStream);
            S.audioSenders.set(peerId, audioSender);
        }
    }

    // Enviar ICE candidates al receptor
    pc.onicecandidate = (e) => {
        if (e.candidate && S.ws && S.ws.readyState === 1) {
            S.ws.send(JSON.stringify({
                type: 'ice_candidate',
                to: peerId,
                candidate: e.candidate.toJSON(),
            }));
        }
    };

    // Telemetría de estado P2P en la UI del emisor
    pc.onconnectionstatechange = () => {
        console.log(`[peer ${peerId}] ${pc.connectionState}`);
        const item = document.querySelector('.transmit-receiver-item[data-peer-id="' + peerId + '"]');
        if (item) {
            const statusEl = item.querySelector('.transmit-receiver-status');
            if (statusEl) {
                statusEl.textContent = pc.connectionState;
                statusEl.style.color = pc.connectionState === 'connected' ? '#10b981' :
                    pc.connectionState === 'failed' ? '#ef4444' : '#888';
            }
        }
    };

    // Crear offer inicial y enviarlo al receptor via WS
    await renegotiatePeer(peerId, pc);
}
