// SPDX-License-Identifier: MPL-2.0
const assert = require('node:assert/strict');
const {readFileSync} = require('node:fs');
const {join} = require('node:path');
const {Script} = require('node:vm');
const {JSDOM} = require('jsdom');
const html = readFileSync(join(__dirname, 'st-gabriels.html'), 'utf8');
for (const native of [true, false]) {
  const dom = new JSDOM(html, {runScripts: 'outside-only', pretendToBeVisual: true});
  const {window: w} = dom;
  const doc = w.document;
  if (native) {
    const marker = doc.createElement('meta');
    marker.name = 'sop-host';
    doc.head.appendChild(marker);
  }
  w.scrollTo = () => {};
  w.matchMedia = () => ({matches: true});
  const ctx = new Proxy({}, {get: (_, k) => k === 'createLinearGradient' || k === 'createRadialGradient'
    ? () => ({addColorStop(){}}) : () => {}});
  w.HTMLCanvasElement.prototype.getContext = () => ctx;
  assert.equal(doc.scripts.length, 1);
  const code = doc.scripts[0].textContent;
  assert.ok(code.includes("window.location.assign('sop:first-shift')"));
  new Script(code.replace("window.location.assign('sop:first-shift')", "window.requested = true"))
    .runInContext(dom.getInternalVMContext());
  const click = id => doc.querySelector('[data-go="'+id+'"]').click();
  const key = key => doc.dispatchEvent(new w.KeyboardEvent('keydown', {key}));
  assert.equal(Boolean(doc.querySelector('[data-go="launch"]')), native);
  key('s');
  assert.equal(Boolean(w.requested), native);
  if (native) { w.requested = false; click('launch'); assert.ok(w.requested); }
  key('Escape');
  w.requested = false;
  key('c');
  click('person1'); click('coat2'); click('extra2');
  assert.match(doc.querySelector('main').textContent, /Ward dossier · Margaret/);
  click('inventory'); click('gear0');
  assert.match(doc.getElementById('message').textContent, /full/);
  click('gear1'); click('gear0'); click('begin'); click('act'); click('use0'); click('finish');
  assert.match(doc.querySelector('main').textContent, /Signed by Margaret/);
  assert.equal(w.requested, false);
  w.close();
}
console.log('Native menu and standalone story passed.');
