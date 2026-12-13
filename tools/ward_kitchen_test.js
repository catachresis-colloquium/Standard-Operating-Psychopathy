// Run after cargo build --locked --offline. No browser dependency.
'use strict';
const assert = require('node:assert/strict');
const { spawn } = require('node:child_process');
const { join } = require('node:path');
const { mkdtempSync, readFileSync, writeFileSync } = require('node:fs');
const { tmpdir } = require('node:os');
const mountKitchen = require('../crates/sop-ward/src/kitchen.js');

async function start(args, children) {
  // Private launch file (0600 in a fresh temp dir): the bearer link must
  // travel here, never on stdout. The binary requires it to pre-exist.
  const launchFile = join(mkdtempSync(join(tmpdir(), 'sop-kitchen-')), 'launch');
  writeFileSync(launchFile, '', { mode: 0o600 });
  const child = spawn(join(__dirname, '../target/debug/sop-ward'),
    ['--live-kitchen', '--launch-link-file', launchFile, ...args],
    { stdio: ['ignore', 'pipe', 'inherit'] });
  children.push(child);
  let stdout = '';
  child.stdout.setEncoding('utf8');
  child.stdout.on('data', chunk => { stdout += chunk; });
  const line = await new Promise((resolve, reject) => {
    const deadline = Date.now() + 3000;
    const poll = () => {
      const value = readFileSync(launchFile, 'utf8').trim();
      if (value) resolve(value);
      else if (Date.now() > deadline) reject(Error('local rehearsal start timed out'));
      else setTimeout(poll, 25);
    };
    poll();
    child.once('error', error => { reject(error); });
    child.once('exit', code => { reject(Error('rehearsal exited: ' + code)); });
  });
  const link = new URL(line.match(/http:\/\/127\.0\.0\.1:\d+\/#[a-f0-9]{48}$/)[0]);
  await new Promise(resolve => setTimeout(resolve, 25));
  assert.doesNotMatch(stdout, /#[a-f0-9]{48}/, 'bearer secret must not reach stdout/logs');
  const headers = { Authorization: 'Bearer ' + link.hash.slice(1) };
  const call = (path, action = false, token = true, origin = action ? link.origin : null) =>
    fetch(link.origin + path, {
      headers: { ...(token ? headers : {}), ...(origin === null ? {} : { Origin: origin }) },
      method: action ? 'POST' : 'GET',
      signal: AbortSignal.timeout(3000),
    });
  call.token = link.hash;
  return call;
}

async function domProbe(call) {
  // Intentionally a DOM stub, not browser pixels or assistive technology.
  const elements = Object.fromEntries(['search', 'take', 'unlock', 'door', 'door-label',
    'scene-title', 'text-door', 'memory', 'status'].map(id => [id, { id }]));
  const stylesheet = {};
  let onModeChange;
  const document = {
    activeElement: null,
    querySelector: selector => selector === 'style[data-gossamer-tui]' ? stylesheet : null,
    getElementById: id => elements[id],
  };
  for (const e of Object.values(elements)) {
    e.addEventListener = (event, handler) => { e[event] = handler; };
    e.setAttribute = (name, value) => { e[name] = value; };
    e.focus = () => { document.activeElement = e; };
  }
  const requests = [];
  const window = { location: { hash: call.token }, history: { replaceState() {} } };
  let pending;
  const served = await call('/kitchen.js');
  assert.equal(served.status, 200);
  assert.equal(await served.text(), readFileSync(join(__dirname, '../crates/sop-ward/src/kitchen.js'), 'utf8'));
  mountKitchen({
    ...window, document,
    MutationObserver: class {
      constructor(callback) { this.callback = callback; }
      observe(node, options) {
        assert.equal(node, stylesheet);
        assert.deepEqual(Array.from(options.attributeFilter), ['media']);
        onModeChange = this.callback;
      }
    },
    fetch: (path, options) => {
      requests.push([path, options.method]);
      pending = call(path, options.method === 'POST');
      return pending;
    },
  });
  async function settle() {
    await pending;
    // Fetch resolves first at headers, while app readiness waits for JSON.
    for (let i = 0; i < 40 && !elements.status.textContent; i++) {
      await new Promise(resolve => setTimeout(resolve, 10));
    }
    assert.ok(elements.status.textContent);
  }
  await settle();
  function snapshot() {
    return {
      door: elements.door.fill, textDoor: elements['text-door'].textContent, name: elements['scene-title'].textContent,
      memory: elements.memory.textContent, status: elements.status.textContent,
      buttons: ['search', 'take', 'unlock'].map(id => elements[id].disabled),
    };
  }
  async function click(id) {
    assert.equal(elements[id].disabled, false);
    elements[id].focus();
    elements.status.textContent = '';
    await elements[id].click();
    await settle();
  }
  function simulateModeFocusLoss() {
    document.activeElement = null;
    onModeChange();
  }
  return { click, snapshot, requests, simulateModeFocusLoss, focused: () => document.activeElement?.id };
}

async function main() {
  const children = [];
  try {
    const a = await start([], children);
    const b = await start(['--drawer'], children);
    assert.equal((await a('/state', false, false)).status, 403);
    assert.equal((await a('/unlock', true, false)).status, 403);
    assert.equal((await a('/search', true, true, 'null')).status, 403);
    assert.equal((await a('/search', true, true, 'http://127.0.0.1:1')).status, 403);
    assert.equal((await a('/crates/sop-ward/examples/dennis-recording.frames.jsonl')).status, 404);
    assert.equal((await a('/margaret')).status, 404);
    const html = await (await a('/')).text();
    assert.match(html, /Dennis in the kitchen/);
    assert.doesNotMatch(html, /recording|file input|Margaret/i);
    assert.equal((await a('/kitchen.js')).status, 200);

    const first = await (await a('/state')).text();
    assert.equal(first, await (await b('/state')).text());
    const initial = JSON.parse(first);
    assert.equal(initial.schema, 'sop-seat-frame/1');
    assert.equal(initial.view.seat, 'dennis');
    assert.equal(initial.view.cognition.room, 'kitchen');
    assert.equal(initial.view.shared.open, false);
    assert.equal(initial.view.cognition.last_search, null);
    assert.equal((await (await a('/unlock', true)).json()).response, 'rejected');
    assert.equal(await (await a('/state')).text(), first);

    const found = await (await a('/search', true)).json();
    const empty = await (await b('/search', true)).json();
    assert.deepEqual(found.view.cognition.last_search, { result: 'found', spot: 'tin' });
    assert.deepEqual(empty.view.cognition.last_search, { result: 'empty', spot: 'tin' });
    assert.equal((await (await a('/take', true)).json()).view.cognition.pocket, true);
    assert.equal((await (await b('/take', true)).json()).response, 'rejected');
    const final = await (await a('/unlock', true)).json();
    assert.equal(final.response, 'applied');
    assert.equal(final.view.shared.open, true);
    assert.equal((await (await b('/state')).json()).view.shared.open, false);
    const paintedA = await domProbe(await start([], children));
    const paintedB = await domProbe(await start(['--drawer'], children));
    assert.deepEqual(paintedA.snapshot(), paintedB.snapshot());
    const initialDoor = paintedA.snapshot().door;
    assert.equal(initialDoor, '#765b3c');
    assert.deepEqual(paintedA.requests, [['/state', 'GET']]);
    assert.deepEqual(paintedB.requests, [['/state', 'GET']]);
    await paintedA.click('search');
    await paintedB.click('search');
    assert.notEqual(paintedA.snapshot().memory, paintedB.snapshot().memory);
    assert.equal(paintedA.snapshot().door, initialDoor);
    assert.equal(paintedA.focused(), 'search');
    paintedA.simulateModeFocusLoss();
    assert.equal(paintedA.focused(), 'search');
    await paintedA.click('take');
    paintedA.simulateModeFocusLoss();
    assert.equal(paintedA.focused(), 'unlock');
    await paintedA.click('unlock');
    assert.notEqual(paintedA.snapshot().door, initialDoor);
    assert.match(paintedA.snapshot().name, /unlocked/);
    assert.equal(paintedA.snapshot().textDoor, 'Pantry unlocked');
    assert.equal(paintedA.focused(), 'status');
    assert.deepEqual(paintedA.requests, [
      ['/state', 'GET'], ['/search', 'POST'], ['/take', 'POST'], ['/unlock', 'POST'],
    ]);
    console.log('Live kitchen HTTP and DOM-stub checks passed: guarded state, paired views, own action, paint attributes, accessible name and focus.');
  } finally {
    children.forEach(child => child.kill());
  }
}
main().catch(error => { console.error(error); process.exitCode = 1; });
