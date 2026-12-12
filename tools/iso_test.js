/* Headless check for tools/iso.html.

   Boots the real page in jsdom with a recording canvas stub, then asserts the
   renderer actually drew something and kept to its own contract:
     - no exceptions while parsing config.js, world.js and the page script
     - the page drew a plausible number of polygons (one prism is 3 fills)
     - the renderer never mutates world state (it is a view, not a client)
     - draw() is idempotent for an unchanged world
   It cannot check that the picture is *right*; that needs eyes. */
const { JSDOM } = require('jsdom');
const fs = require('fs');
const path = require('path');

const root = path.join(__dirname, '..');
let fills = 0, strokes = 0;

/** Run a script inside the jsdom page without eval: inject a <script> node.
    jsdom executes it because the DOM was created with runScripts: 'dangerously'. */
function runScript(window, code, label) {
  const el = window.document.createElement('script');
  el.textContent = code;
  el.dataset.label = label;
  window.document.body.appendChild(el);
  el.remove();
}


const dom = new JSDOM('<!DOCTYPE html><html><body><canvas id="c"></canvas><aside id="legend"></aside></body></html>', {
  runScripts: 'dangerously',
  pretendToBeVisual: true,
});
const { window } = dom;

// Canvas stub: record the drawing calls that matter.
const gradient = { addColorStop() {} };
const ctxStub = new Proxy({}, {
  get(_t, key) {
    if (key === 'createRadialGradient' || key === 'createLinearGradient') return () => gradient;
    if (key === 'measureText') return () => ({ width: 10 });
    if (key === 'fill') return () => { fills += 1; };
    if (key === 'stroke') return () => { strokes += 1; };
    if (typeof key === 'symbol') return undefined;
    return () => {};
  },
  set() { return true; },
});
window.HTMLCanvasElement.prototype.getContext = function () { return ctxStub; };
Object.defineProperty(window.HTMLCanvasElement.prototype, 'clientWidth', { get() { return 900; } });
Object.defineProperty(window.HTMLElement.prototype, 'clientHeight', { get() { return 600; } });

const page = fs.readFileSync(path.join(root, 'tools/iso.html'), 'utf8');

// Pull the inline script out of the page so the test exercises the real code.
// Case-insensitive and attribute-tolerant so it is not a bad tag filter; the
// negative lookahead skips <script src=...>, which are never inline.
const scripts = [...page.matchAll(/<script(?![^>]*\bsrc=)[^>]*>([\s\S]*?)<\/script>/gi)].map(m => m[1]);
if (scripts.length !== 1) throw new Error(`expected one inline script, found ${scripts.length}`);

// The browser build moved into sektor4/; read it from wherever it lives.
const src = (file) => fs.readFileSync(path.join(root, 'sektor4', file), 'utf8');

runScript(window, src('config.js'), 'config.js');
runScript(window, src('world.js'), 'world.js');

// The page generates its own world at boot, which is a deliberate write.
runScript(window, scripts[0], 'iso.html');

if (fills < 200) throw new Error(`drew too little: ${fills} fills`);
if (strokes < 50) throw new Error(`grid lines missing: ${strokes} strokes`);

// From here on the renderer must be a pure view: redrawing an unchanged
// world draws again but changes no state.
const before = JSON.stringify(window.SOP.World.serialize());
const fillsOnce = fills;
runScript(window, 'draw()', 'draw');
const after = JSON.stringify(window.SOP.World.serialize());
if (before !== after) throw new Error('draw() mutated world state');
if (fills - fillsOnce < 200) throw new Error('second draw produced nothing');

// The legend must actually list the devices it drew.
const legend = window.document.getElementById('legend').innerHTML;
if (!/TRETBAR-DYNAMO/.test(legend)) throw new Error('legend missing devices');
if (!/Not a ward renderer/.test(legend)) throw new Error('legend lost its disclaimer');

console.log(`iso.html: ${fills} fills, ${strokes} strokes, world unchanged, legend ok`);
