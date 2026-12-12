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

const dom = new JSDOM('<!DOCTYPE html><canvas id="c"></canvas><aside id="legend"></aside>', {
  runScripts: 'outside-only',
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
const scripts = [...page.matchAll(/<script>([\s\S]*?)<\/script>/g)].map(m => m[1]);
if (scripts.length !== 1) throw new Error(`expected one inline script, found ${scripts.length}`);

// The browser build moved into sektor4/; read it from wherever it lives.
const src = (file) => fs.readFileSync(path.join(root, 'sektor4', file), 'utf8');

window.eval(src('config.js'));
window.eval(src('world.js'));

// The page generates its own world at boot, which is a deliberate write.
window.eval(scripts[0]);

if (fills < 200) throw new Error(`drew too little: ${fills} fills`);
if (strokes < 50) throw new Error(`grid lines missing: ${strokes} strokes`);

// From here on the renderer must be a pure view: redrawing an unchanged
// world draws again but changes no state.
const before = JSON.stringify(window.SOP.World.serialize());
const fillsOnce = fills;
window.eval('draw()');
const after = JSON.stringify(window.SOP.World.serialize());
if (before !== after) throw new Error('draw() mutated world state');
if (fills - fillsOnce < 200) throw new Error('second draw produced nothing');

// The legend must actually list the devices it drew.
const legend = window.document.getElementById('legend').innerHTML;
if (!/TRETBAR-DYNAMO/.test(legend)) throw new Error('legend missing devices');
if (!/Not a ward renderer/.test(legend)) throw new Error('legend lost its disclaimer');

console.log(`iso.html: ${fills} fills, ${strokes} strokes, world unchanged, legend ok`);
