import { S } from './state.js';
import { escapeHtml, showToast } from './Utilidades.js';
import { hidePointerOverlay } from './Overlay_del_pointer.js';

// ====== Gestión del panel de control remoto ======

export function addControlRequest(peerId, display) {
    S.pendingRequests.add(peerId);
    S.peerDisplayMap.set(peerId, display);
    renderControlPanel();
    showToast('✋ ' + (display || 'Receptor') + ' pide control', 'info', 4000);
}

export function renderControlPanel() {
    const reqContainer = document.getElementById('control-requests');
    if (reqContainer) {
        if (S.pendingRequests.size === 0) {
            reqContainer.innerHTML = '';
        } else {
            reqContainer.innerHTML = Array.from(S.pendingRequests).map(pid => {
                const name = S.peerDisplayMap.get(pid) || 'Receptor';
                return `<div class="transmit-control-request" data-peer-id="${pid}">
                    <span class="transmit-control-request-name">✋ ${escapeHtml(name)}</span>
                    <button class="btn btn-primary btn-sm" onclick="approveControl(${pid})">Permitir</button>
                    <button class="btn btn-secondary btn-sm" onclick="denyControl(${pid})">Rechazar</button>
                </div>`;
            }).join('');
        }
    }
    // Estado del controller actual
    const curEl = document.getElementById('control-current');
    if (curEl) {
        if (S.currentControllerId !== null && S.currentControllerId !== undefined) {
            const name = S.peerDisplayMap.get(S.currentControllerId) || 'Receptor';
            curEl.innerHTML = `<div class="transmit-control-active">
                <span class="transmit-control-active-name">🎮 Controlando: ${escapeHtml(name)}</span>
                <button class="btn btn-danger btn-sm" onclick="revokeControl()">Quitar control</button>
            </div>`;
        } else {
            curEl.innerHTML = '<span class="muted small">Nadie tiene control. Cuando alguien lo pida, verás su solicitud aquí.</span>';
        }
    }
}

export function updateControllerDisplay(controllerId, controllerDisplay) {
    S.currentControllerId = controllerId;
    if (controllerId !== null && controllerId !== undefined) {
        S.peerDisplayMap.set(controllerId, controllerDisplay);
        S.pendingRequests.delete(controllerId);
    }
    renderControlPanel();
    if (S.currentControllerId === null || S.currentControllerId === undefined) {
        hidePointerOverlay();
    }
}

window.approveControl = function(peerId) {
    if (!S.ws || S.ws.readyState !== 1) return;
    S.ws.send(JSON.stringify({ type: 'control_grant', peer_id: peerId }));
};
window.denyControl = function(peerId) {
    if (!S.ws || S.ws.readyState !== 1) return;
    S.ws.send(JSON.stringify({ type: 'control_deny', peer_id: peerId }));
    S.pendingRequests.delete(peerId);
    renderControlPanel();
};
window.revokeControl = function() {
    if (!S.ws || S.ws.readyState !== 1) return;
    S.ws.send(JSON.stringify({ type: 'control_revoke' }));
};
