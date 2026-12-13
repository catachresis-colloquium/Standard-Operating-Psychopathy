/* Headless contract test for the still ward recording. This proves that the
   real seat fixtures reach a two-room renderer and text alternative. It is
   not a real-browser pixel or accessibility audit; that is F3. */
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const mountWardRecording = require('./ward_recording.js');
const { JSDOM } = require('jsdom');

const root = path.join(__dirname, '..');
const page = fs.readFileSync(path.join(__dirname, 'ward_recording.html'), 'utf8');
const fixture = fs.readFileSync(path.join(root, 'crates/sop-ward/examples/dennis-recording.frames.jsonl'), 'utf8');
const dom = new JSDOM(page, { pretendToBeVisual: true });
const { window } = dom;
const scripts = window.document.scripts;
assert.equal(scripts.length, 1, 'expected one recording viewer script');
assert.equal(scripts[0].getAttribute('src'), 'ward_recording.js');
assert.equal(scripts[0].textContent.trim(), '');
let fills = 0;
const ctx = new Proxy({}, {
  get(_target, key) {
    if (key === 'fillRect') return () => { fills++; };
    if (typeof key === 'symbol') return undefined;
    return () => {};
  },
  set() { return true; },
});
window.HTMLCanvasElement.prototype.getContext = () => ctx;
window.HTMLCanvasElement.prototype.getBoundingClientRect = () => ({ width: 760, height: 500 });
mountWardRecording(window);

const recording = window.WardRecording;
// Existing recordings start with the schema field and use the original field order.
const legacyOpening = '{"schema":"sop-seat-frame/1","response":null,"view":{"seat":"dennis","next":1,"ready":false,"shared":{"phase":0,"open":false,"cups":false,"tea":false},"cognition":{"room":"dayroom","pocket":false,"recall":null,"last_search":null,"board_occupied":false,"last_read":null,"voices":null,"len_answer":null},"actions":["walk","listen","ready"],"affect":"expectant"}}';
assert.deepEqual(recording.parseRecording(legacyOpening)[0], JSON.parse(fixture.split('\n')[0]));
recording.loadRecording(fixture);
const frameCount = recording.frames.length;
assert.equal(frameCount, 11);
assert.equal(window.document.getElementById('seat-heading').textContent, 'Dennis · Morning');
assert.match(window.document.getElementById('facts').textContent, /PantryLocked/);
assert.doesNotMatch(window.document.getElementById('facts').textContent, /key was behind/,
  'the initial page has no hiding-place knowledge');
assert.ok(fills > 10, `the two-room plan should draw, got ${fills} fills`);

// A paper trail is memory, not a live inventory or another resident.
for (const frame of recording.frames) {
  const scene = recording.sceneModel(frame.view);
  assert.equal(Array.from(scene.residents).join(','), 'dennis');
  assert.ok(!scene.furniture.some(name => /key|margaret|len|jean/i.test(name)));
}
const facts = window.document.getElementById('facts');
window.document.getElementById('position').value = '2';
window.document.getElementById('position').dispatchEvent(new window.Event('input'));
assert.match(facts.textContent, /You remember reading/);
assert.match(facts.textContent, /behind the biscuit tin/);
window.document.getElementById('position').value = '6';
window.document.getElementById('position').dispatchEvent(new window.Event('input'));
assert.match(facts.textContent, /On your last search: No key behind the biscuit tin/);
assert.doesNotMatch(facts.textContent, /Tea served/); // tea has not been served yet
window.document.getElementById('position').value = '9';
window.document.getElementById('position').dispatchEvent(new window.Event('input'));
assert.match(facts.textContent, /Tea served/);
window.dispatchEvent(new window.KeyboardEvent('keydown', { key: 'ArrowRight' }));
assert.match(window.document.getElementById('count').textContent, /Frame 11 of 11/);
window.dispatchEvent(new window.KeyboardEvent('keydown', { key: 'ArrowLeft' }));
assert.match(window.document.getElementById('count').textContent, /Frame 10 of 11/);

// The recording viewer refuses unknown private metadata and mixed seats.
const extra = JSON.parse(fixture.split('\n')[0]); extra.host_tick = 900;
recording.loadRecording(JSON.stringify(extra));
assert.match(window.document.getElementById('error').textContent, /not a complete/);
const mixed = JSON.parse(fixture.split('\n')[0]); mixed.view.seat = 'margaret';
recording.loadRecording(`${JSON.stringify(JSON.parse(fixture.split('\n')[0]))}\n${JSON.stringify(mixed)}`);
assert.match(window.document.getElementById('error').textContent, /exactly one seat/);

if (!/Author\/review recording, not a player screen/.test(page)) throw new Error('review-only warning missing');
const code = fs.readFileSync(path.join(__dirname, 'ward_recording.js'), 'utf8');
for (const bad of ['Session', 'journal', 'sighting_count', 'host_tick', 'innerHTML', 'ev' + 'al(']) {
  if (code.includes(bad)) throw new Error(`renderer contains forbidden source/metadata: ${bad}`);
}
console.log(`ward_recording.html: ${frameCount} real frames, ${fills} canvas fills, memory and single-seat checks pass`);
dom.window.close();
