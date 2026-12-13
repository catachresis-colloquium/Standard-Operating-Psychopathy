/* Local single-seat player. No recording loads, polling or seat selector. */
function mountKitchen(window) {
  'use strict';
  const { document, MutationObserver } = window;
  const id = name => document.getElementById(name);
  const token = window.location.hash.slice(1);
  window.history.replaceState(null, '', '/');
  if (!/^[a-f0-9]{48}$/.test(token)) {
    id('status').textContent = 'Open the private link handed off by the local rehearsal.';
    return;
  }

  const controls = ['search', 'take', 'unlock'].map(id);
  // The native chooser can return focus to the body or to a now-disabled
  // pre-switch control. Restore an available action in the same document.
  new MutationObserver(() => {
    if (!controls.includes(document.activeElement) || document.activeElement.disabled) {
      (controls.find(control => !control.disabled) || id('status')).focus();
    }
  }).observe(document.querySelector('style[data-gossamer-tui]'), {
    attributes: true, attributeFilter: ['media'],
  });
  let busy = false;
  async function send(action) {
    if (busy) return;
    busy = true;
    const prior = document.activeElement;
    // Keep native button focus; ignore further input until this reply returns.
    try {
      const reply = await window.fetch(action ? '/' + action : '/state', {
        method: action ? 'POST' : 'GET',
        headers: { Authorization: 'Bearer ' + token },
        redirect: 'error',
        cache: 'no-store',
        mode: 'same-origin',
      });
      if (!reply.ok) throw new Error('local request refused');
      const { schema, response, view } = await reply.json();
      if (schema !== 'sop-seat-frame/1' || view.seat !== 'dennis' ||
          view.cognition.room !== 'kitchen') throw new Error('unexpected player view');
      const open = view.shared.open;
      id('door').setAttribute('fill', open ? '#286747' : '#765b3c');
      id('door-label').textContent = open ? 'Pantry unlocked' : 'Pantry locked';
      id('text-door').textContent = id('door-label').textContent;
      id('scene-title').textContent = 'Kitchen. ' + id('door-label').textContent + '.';
      const mind = view.cognition;
      id('memory').textContent = mind.pocket ? 'You took the pantry key.' : !mind.last_search
        ? 'You haven’t looked in the tin.'
        : mind.last_search.result === 'found' ? 'On your last search, the key was behind the tin.'
        : 'On your last search, there was no key behind the tin.';
      id('status').textContent = response === 'rejected' ? 'That action was refused.'
        : open ? 'The pantry is open.' : 'Choose a kitchen action.';
      id('search').disabled = !view.actions.some(a => a && a.look === 'tin');
      id('take').disabled = !view.actions.includes('take');
      id('unlock').disabled = !view.actions.includes('unlock');
      if (controls.includes(prior) && prior.disabled) {
        (controls.find(control => !control.disabled) || id('status')).focus();
      }
    } catch (_) {
      for (const control of controls) control.disabled = true;
      id('status').textContent = 'The local rehearsal is unavailable. Reopen the private link to retry.';
    } finally {
      busy = false;
    }
  }
  for (const control of controls) control.addEventListener('click', () => send(control.id));
  void send(null);
}

if (typeof module !== 'undefined' && module.exports) {
  module.exports = mountKitchen;
} else {
  mountKitchen(window);
}
