import { S } from './state.js';
import { createPeerForReceiver, handleControlInput, hidePointerOverlay } from './Overlay_del_pointer.js';
import { stopSharing } from './Detener_transmisi_n.js';
import { escapeHtml, showToast } from './Utilidades.js';
import { addControlRequest, renderControlPanel, updateControllerDisplay } from './Gesti_n_del_panel_de_control.js';

// ====== Recibir WS ======
export async function handleWs(d) {
    if (d.type === 'room_created') {
        S.currentRoomName = d.name;
        showToast('Sala creada. Comparte el nombre + contraseña con quien quieras que vea.', 'success', 5000);
    } else if (d.type === 'peer_joined') {
        // Un receptor se conectó → mostrarlo en la lista, crear PeerConnection y enviarle offer.
        S.peerDisplayMap.set(d.peer_id, d.peer_display);
        const list = document.getElementById('receivers-list');
        if (list) {
            if (list.querySelector('.muted')) list.innerHTML = '';
            const existing = list.querySelector('.transmit-receiver-item[data-peer-id="' + d.peer_id + '"]');
            if (existing) existing.remove();
            const item = document.createElement('div');
            item.className = 'transmit-receiver-item';
            item.dataset.peerId = d.peer_id;
            item.innerHTML = '<span class="transmit-receiver-avatar">👤</span>' +
                '<span class="transmit-receiver-name">' + escapeHtml(d.peer_display || 'Receptor') + '</span>' +
                '<span class="transmit-receiver-status">negociando…</span>';
            list.appendChild(item);
        }
        await createPeerForReceiver(d.peer_id, d.peer_display);
        const countEl = document.getElementById('receiver-count');
        if (countEl) countEl.textContent = String(S.peerConnections.size);
    } else if (d.type === 'peer_left') {
        // El receptor se fue → cerrar su PeerConnection.
        const pc = S.peerConnections.get(d.peer_id);
        if (pc) {
            pc.close();
            S.peerConnections.delete(d.peer_id);
        }
        S.audioSenders.delete(d.peer_id);
        S.pendingIce.delete(d.peer_id);
        S.peerDisplayMap.delete(d.peer_id);
        S.pendingRequests.delete(d.peer_id);
        if (S.currentControllerId === d.peer_id) {
            S.currentControllerId = null;
            hidePointerOverlay();
        }
        renderControlPanel();
        const countEl = document.getElementById('receiver-count');
        if (countEl) countEl.textContent = String(S.peerConnections.size);
        const item = document.querySelector('.transmit-receiver-item[data-peer-id="' + d.peer_id + '"]');
        if (item) {
            const st = item.querySelector('.transmit-receiver-status');
            if (st) st.textContent = 'desconectado';
            item.style.opacity = '0.5';
            setTimeout(() => item.remove(), 2000);
        }
    } else if (d.type === 'answer') {
        // El receptor respondió al offer → setRemoteDescription + drenar ICE en cola
        const pc = S.peerConnections.get(d.from);
        if (pc && pc.signalingState !== 'stable') {
            try {
                await pc.setRemoteDescription(new RTCSessionDescription({ type: 'answer', sdp: d.sdp }));
                const queued = S.pendingIce.get(d.from) || [];
                S.pendingIce.set(d.from, []);
                for (const c of queued) {
                    try { await pc.addIceCandidate(new RTCIceCandidate(c)); }
                    catch (err) { console.error('queued addIce:', err); }
                }
            } catch (e) {
                console.error('setRemote answer:', e);
            }
        }
    } else if (d.type === 'ice_candidate') {
        const pc = S.peerConnections.get(d.from);
        if (pc && d.candidate) {
            if (!pc.remoteDescription) {
                const q = S.pendingIce.get(d.from) || [];
                q.push(d.candidate);
                S.pendingIce.set(d.from, q);
            } else {
                try { await pc.addIceCandidate(new RTCIceCandidate(d.candidate)); }
                catch (e) { console.error('addIce:', e); }
            }
        }
    } else if (d.type === 'error') {
        showToast(d.message || 'Error', 'error');
        if (S.localStream) {
            stopSharing();
        }
    } else if (d.type === 'control_requested') {
        addControlRequest(d.peer_id, d.peer_display);
    } else if (d.type === 'controller_changed') {
        updateControllerDisplay(d.controller_id, d.controller_display);
    } else if (d.type === 'control_input') {
        handleControlInput(d);
    }
}
