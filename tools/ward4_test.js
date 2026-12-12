/* Headless check for tools/ward4.html.

   The page is a rendering *demo*: it must boot, draw, switch spaces and seats
   without throwing, and — critically — it must never touch a rules engine.
   There is no Session to touch, but the test asserts the discipline directly:
   the page must not read a journal, a key, or another seat's private state. */
const { JSDOM } = require('jsdom');
const fs = require('fs');
const path = require('path');

const root = path.join(__dirname, '..');
let fills = 0, grads = 0;

/** Run page code inside jsdom without eval: append a <script> node and let
    jsdom execute it (the DOM is built with runScripts: 'dangerously'). */
function runScript(window, code, label) {
  const el = window.document.createElement('script');
  el.textContent = code;
  el.dataset.label = label;
  window.document.body.appendChild(el);
  el.remove();
}


const dom = new JSDOM(
  `<!DOCTYPE html><canvas id="c"></canvas>
   <div id="where"><b id="place"></b><span id="sub"></span></div>
   <div id="seat"><b id="seatname"></b><span id="seathint"></span></div>
   <div id="keys"></div><div id="know"></div></body></html>`,
  { runScripts: 'dangerously', pretendToBeVisual: true });
const { window } = dom;

const gradient = { addColorStop() {} };
const ctxStub = new Proxy({}, {
  get(_t, key) {
    if (key === 'createRadialGradient' || key === 'createLinearGradient') return () => { grads += 1; return gradient; };
    if (key === 'fill') return () => { fills += 1; };
    if (key === 'measureText') return () => ({ width: 10 });
    if (typeof key === 'symbol') return undefined;
    return () => {};
  },
  set() { return true; },
});
window.HTMLCanvasElement.prototype.getContext = () => ctxStub;
Object.defineProperty(window, 'innerWidth', { get() { return 1200; }, configurable: true });
Object.defineProperty(window, 'innerHeight', { get() { return 800; }, configurable: true });
window.requestAnimationFrame = (fn) => { window.__frame = fn; return 1; };

for (const f of ['config.js', 'world.js']) {
  runScript(window, fs.readFileSync(path.join(root, 'sektor4', f), 'utf8'), f);
}

const page = fs.readFileSync(path.join(root, 'tools/ward4.html'), 'utf8');
const scripts = [...page.matchAll(/<script(?![^>]*\bsrc=)[^>]*>([\s\S]*?)<\/script>/gi)].map(m => m[1]);
if (scripts.length !== 1) throw new Error(`expected one inline script, found ${scripts.length}`);

runScript(window, scripts[0], 'ward4.html');

const frames = () => { const f = window.__frame; if (!f) throw new Error('no animation frame scheduled'); f(0.5); };

frames(); frames();
if (fills < 300) throw new Error(`drew too little: ${fills} fills`);
if (grads < 2) throw new Error(`no gradient light: ${grads} gradients`);

// Switch spaces and seats: every combination must survive a frame.
// The page listens on `window`; KeyboardEvent does not bubble unless asked.
const key = (k) => window.dispatchEvent(new window.KeyboardEvent('keydown', { key: k }));
for (const space of ['1', '2', '3']) {
  key(space);
  for (let i = 0; i < 3; i++) { key('s'); frames(); }
}
key('1'); key('s'); key('s'); key('s');   // back to patient, space 1
frames();

// The demo must not smuggle rules in. Look for *code*, not prose: strip
// comments before searching, so the "no Session" disclaimer does not trip it.
const code = scripts[0].replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
for (const bad of ['Session', 'submit(', 'journal', 'Receipt', 'Request']) {
  if (code.includes(bad)) throw new Error(`page code contains rules machinery: ${bad}`);
}
// And it must keep saying it is a demo.
if (!/no game loop, no session, no rules/.test(page)) throw new Error('demo disclaimer missing');

// The HUD must switch with the seat, which is the point of the demo. The
// previous loop leaves the seat wherever it stopped, so cycle and collect
// every panel the ward interior can show rather than assuming a start.
key('1');                                    // ward interior
const panels = new Set();
for (let i = 0; i < 3; i++) {
  panels.add(window.document.getElementById('know').innerHTML);
  key('s');
}
if (![...panels].some(p => /Staff view/.test(p))) throw new Error('staff panel missing');
const author = [...panels].find(p => /Author view/.test(p));
if (!author) throw new Error('author panel missing');
if (!/may ship/.test(author) && !/may not ship/.test(author)) throw new Error('author warning missing');
if (![...panels].some(p => /What you know/.test(p))) throw new Error('patient panel missing');

console.log(`ward4.html: ${fills} fills, ${grads} gradients, 3 spaces × 3 seats, no rules machinery`);
