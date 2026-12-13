// SPDX-License-Identifier: MPL-2.0
const assert = require('node:assert/strict');
const {readFileSync} = require('node:fs');
const {join} = require('node:path');
const {createHash} = require('node:crypto');
const {JSDOM} = require('jsdom');
const html = readFileSync(join(__dirname, 'st-gabriels.html'), 'utf8');
// Only the checked-in, self-contained fixture is executable. No external resources.
const fixture = new JSDOM(html);
const source = fixture.window.document;
assert.equal(source.scripts.length, 1);
assert.equal(source.scripts[0].hasAttribute('src'), false);
const policy = source.querySelector('meta[http-equiv="Content-Security-Policy"]').content;
for (const tag of ['script','style']) {
  const digest = createHash('sha256').update(source.querySelector(tag).textContent).digest('base64');
  assert.ok(policy.includes(tag + "-src 'sha256-" + digest + "'"), 'Update the hub CSP for '+tag);
}
assert.equal(createHash('sha256').update(html).digest('base64'), 'kwdXZ8YVT0QHIHuk2ZwXRrebscamr7RBYYH14+NLbUA=');
fixture.window.close();

function prepareWindow(w) {
  w.scrollTo = () => {};
  w.matchMedia = () => ({matches: true});
  const ctx = new Proxy({}, {get: (_, k) => k === 'createLinearGradient' || k === 'createRadialGradient'
    ? () => ({addColorStop(){}}) : () => {}});
  w.HTMLCanvasElement.prototype.getContext = () => ctx;
}
for (const native of [true, false]) {
  const page = native ? html.replace('<title>', '<meta name="sop-host" content="local"><title>') : html;
  const dom = new JSDOM(page, {runScripts: 'dangerously', pretendToBeVisual: true, beforeParse: prepareWindow});
  const {window: w} = dom;
  const doc = w.document;
  let requested = false;
  doc.addEventListener('sop-launch', event => {
    event.preventDefault();
    assert.equal(event.detail, 'sop:first-shift');
    requested = true;
  });
  const click = id => doc.querySelector('[data-go="'+id+'"]').click();
  const key = key => doc.dispatchEvent(new w.KeyboardEvent('keydown', {key}));
  assert.equal(Boolean(doc.querySelector('[data-go="launch"]')), native);
  key('s');
  assert.equal(Boolean(requested), native);
  if (native) { requested = false; click('launch'); assert.ok(requested); }
  key('Escape');
  requested = false;
  key('c');
  click('person1'); click('coat2'); click('extra2');
  assert.match(doc.querySelector('main').textContent, /Ward dossier · Margaret/);
  click('inventory'); click('gear0');
  assert.match(doc.getElementById('message').textContent, /full/);
  click('gear1'); click('gear0'); click('begin'); click('act'); click('use0'); click('finish');
  assert.match(doc.querySelector('main').textContent, /Signed by Margaret/);
  assert.equal(requested, false);
  w.close();
}
console.log('Native menu and standalone story passed.');
