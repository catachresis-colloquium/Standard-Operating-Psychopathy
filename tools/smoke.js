/* Headless smoke test: runs the real simulation (world + AI) without a DOM.
   Usage: node tools/smoke.js [ticks] */
global.window = global;
require('../sektor4/config.js');
require('../sektor4/world.js');
require('../sektor4/ai.js');

const world = SOP.World;
const ticks = Number.parseInt(process.argv[2] || '4000', 10);

world.generate();
const traits = ['Pyromane', 'Paranoid', 'Befehlsfixiert'];
const spots = [[7, 9], [10, 8], [13, 11]];
world.inmates = spots.map((s, i) => new SOP.InmateAI('SUBJEKT-' + (400 + i), traits[i], s[0], s[1]));

const events = {};
const count = t => { events[t] = (events[t] || 0) + 1; };
const smokeState = {};

const actHist = {};
let nextQuakeTick = 600;

/* a diligent Schichtleiter keeps 10 frontier dig marks in the Blackboard */
function refillMarks() {
  const marks = world.Blackboard.digMarks.length;
  const need = 10 - marks;
  if (need <= 0) return;
  const frontier = [];
  for (let y = SOP.DIG_TOP; y < world.H - 1; y++) for (let x = 1; x < world.W - 1; x++) {
    if (world.tiles[y][x].t !== 'dirt') continue;
    if ([[1,0],[-1,0],[0,1],[0,-1]].some(([dx, dy]) => world.tiles[y + dy][x + dx].t === 'empty' && !world.tiles[y + dy][x + dx].obj)) {
      frontier.push([x, y]);
    }
  }
  for (let added = 0; added < need && frontier.length; added++) {
    const i = Math.floor(Math.random() * frontier.length);
    const [x, y] = frontier.splice(i, 1)[0];
    world.orderDig(x, y);
  }
}
function quake(t) {
  const fragile = world.devices.filter(d => d.kind !== 'gas_vent' && !d.broken);
  const hits = 1 + (Math.random() < 0.4 ? 1 : 0);
  for (let i = 0; i < hits && fragile.length; i++) {
    const idx = Math.floor(Math.random() * fragile.length);
    const d = fragile.splice(idx, 1)[0];
    d.broken = true;
    console.log(`[t=${t}] QUAKE breaks ${d.kind} @ (${d.x},${d.y})`);
  }
  world.inmates.forEach(i => {
    if (i.dead) return;
    i.affective.stress = Math.min(100, i.affective.stress + 12);
    i.affective.paranoia = Math.min(100, i.affective.paranoia + (i.trait === 'Paranoid' ? 22 : 8));
    i.sleeping = false;
  });
}
for (let t = 0; t < ticks; t++) {
  if (t >= nextQuakeTick) { quake(t); nextQuakeTick = t + 380 + Math.floor(Math.random() * 260); }
  if (t % 1000 === 0) {
    const stale = world.Blackboard.digMarks.filter(m => {
      if (world.tiles[m.y][m.x].t !== 'dirt') return true;
      return ![[1,0],[-1,0],[0,1],[0,-1]].some(([dx,dy]) => world.walkable(m.x+dx, m.y+dy));
    }).length;
    const emptyNow = world.tiles.flat().filter(x => x.t === 'empty').length;
    console.log(`  [dig t=${t}] marks=${world.Blackboard.digMarks.length} stale=${stale} empty=${emptyNow}`);
    const alive = world.inmates.filter(i => !i.dead);
    const habGas = world.tiles[9][9].gas.toFixed(1), techGas = world.tiles[10][25].gas.toFixed(1);
    const vents = world.devices.filter(d => d.kind === 'gas_vent').map(v => `${v.x},${v.y}`).join(' ');
    console.log(`[t=${t}] marks=${world.Blackboard.digMarks.length} alive=${alive.length} ` +
      alive.map(i => `${i.name.split('-')[1]}:${i.currentAction.name}`).join(' ') +
      ` habGas=${habGas} techGas=${techGas} vents=[${vents}]`);
  }
  world.tick(e => { count('world:' + e.type); if (e.type === 'harvest') smokeState.harvests = (smokeState.harvests || 0) + 1; });
  for (const inm of world.inmates) {
    if (inm.dead) continue;
    if (t % 4 === 0) {
      inm.evaluateDrives(world);
      actHist[inm.currentAction.name] = (actHist[inm.currentAction.name] || 0) + 1;
    }
    const wasDead = inm.dead;
    inm.tick(world, e => {
      count(e.type);
      // bursts are transient; no countermove needed beyond avoiding the tile
      if (e.type === 'gasburst') console.log('[autopilot] gas burst @', t, e.x, e.y);
    });
    if (!wasDead && inm.dead) console.log(`[t=${t}] DEATH ${inm.name} (${inm.deadCause}) h=${inm.affective.hunger.toFixed(0)} xh=${inm.affective.exhaustion.toFixed(0)} o2=${inm.affective.o2.toFixed(0)} pos=${inm.tx},${inm.ty}`);
  }
  // player simulation: keep 10 frontier dig marks adjacent to open space
  if (t % 60 === 0) refillMarks();
  // redundancy: a second Ausgabe so one quake can't cut off all food
  if (t === 2000 && !smokeState.disp2) {
    for (const [x, y] of [[14, 8], [13, 8], [14, 9], [12, 10]]) {
      if (world.tryBuild('dispenser', x, y).ok) {
        const dp = world.devices.find(d => d.kind === 'dispenser' && d.x === x && d.y === y);
        const l1 = world.devices.find(d => d.kind === 'lamp' && d.x === 8);
        world.addLink(dp, l1);
        smokeState.disp2 = true;
        console.log('[autopilot] dispenser-2 built+wired @', t);
        break;
      }
    }
  }

  // ===== autopilot build order (a competent Schichtleiter) =====
  const linkAnchor = () => world.devices.find(d => d.kind === 'lamp' && d.x === 8); // HAB Lampe 1
  const buildAndWire = (kind, spots, tag) => {
    for (const [x, y] of spots) {
      if (world.tryBuild(kind, x, y).ok) {
        const dev = world.devices.find(d => d.kind === kind && d.x === x && d.y === y);
        world.addLink(dev, linkAnchor());
        console.log(`[autopilot] ${tag} @ (${x},${y}) t=${t}`);
        return true;
      }
    }
    return false;
  };

  // 1) food: farm one
  if (!smokeState.farm1 && t > 240 && t % 25 === 0) {
    if (buildAndWire('farm', [[9, 6], [12, 6], [14, 6], [10, 8], [9, 8], [7, 6]], 'FARM-1')) smokeState.farm1 = true;
  }
  // 2) baseload power: an ÖL generator inside HAB; retire the TECHNIK pair
  if (!smokeState.habGen && t > 400 && t % 25 === 0) {
    if (buildAndWire('generator', [[10, 6], [9, 9], [12, 8], [14, 8], [7, 8]], 'GENERATOR (HAB)')) {
      smokeState.habGen = true;
      for (const d of world.devices) {
        if (d.x > 20 && (d.kind === 'generator' || d.kind === 'scrubber')) d.enabled = false;
      }
      console.log('[autopilot] TECHNIK grid retired (spart Öl)');
    }
  }
  // 3) air: HAB washer
  if (smokeState.habGen && !smokeState.habScr && t % 25 === 0) {
    if (buildAndWire('scrubber', [[10, 9], [9, 10], [12, 10], [8, 10], [10, 10]], 'WÄSCHER (HAB)')) {
      smokeState.habScr = true;
      smokeState.wallsWanted = smokeState.wallsWanted || [[16, 9], [16, 10], [20, 9], [20, 10]];
    }
  }
  // 4) food scale: farm two
  if (smokeState.habScr && !smokeState.farm2 && t % 25 === 0) {
    if (buildAndWire('farm', [[12, 9], [13, 8], [14, 9], [13, 6], [7, 10]], 'FARM-2')) smokeState.farm2 = true;
  }
  // 5) buffer battery against quake knock-outs
  if (t > 300 && !smokeState.battery) {
    const dyn = world.devices.find(d => d.kind === 'dynamo');
    for (const [dx, dy] of [[1,0],[-1,0],[0,1],[0,-1],[1,1],[-1,1],[2,0],[0,2]]) {
      const r = world.tryBuild('battery', dyn.x + dx, dyn.y + dy);
      if (r.ok) {
        const bat = world.devices.find(d => d.kind === 'battery');
        world.addLink(bat, linkAnchor());
        smokeState.battery = true;
        console.log('[autopilot] AKKU built+wired @', t);
        break;
      }
    }
  }

  // retry corridor walls until sealed (subjects may stand in the way)
  if (smokeState.wallsWanted && smokeState.wallsWanted.length && t % 10 === 0) {
    smokeState.wallsWanted = smokeState.wallsWanted.filter(([x, y]) => {
      if (world.tiles[y][x].t === 'wall') return false;
      const r = world.tryBuildWall(x, y);
      if (r.ok) console.log('[autopilot] wall sealed', x, y, '@', t);
      return !r.ok;
    });
  }
}

/* ================= PHASE 2: FEATURE TESTS =================
   Expeditions, arrivals and save/load — driven through the real
   main.js orchestration with a stub DOM (no canvas needed). */

const assert = (cond, msg) => { if (!cond) { console.error('ASSERT FAIL:', msg); process.exit(1); } };
const fakeEl = () => ({
  innerHTML: '', textContent: '', style: {}, hidden: false, value: '', files: null,
  classList: { add() {}, remove() {}, toggle() {}, contains() { return false; } },
  addEventListener() {}, click() {}, appendChild() {}, remove() {},
  querySelectorAll: () => [], querySelector: () => null,
});
const fakeEls = new Map();
global.document = {
  getElementById: id => fakeEls.get(id) || fakeEls.set(id, fakeEl()).get(id),
  createElement: () => fakeEl(),
  querySelector: () => null,
  querySelectorAll: () => [],
  addEventListener() {},
  body: fakeEl(),
};
SOP.Render = { getView: () => 'PHYSICAL', shake() {}, draw() {}, toTile() {}, setView() {} };
SOP.Audio = SOP.Audio || { on: false, toggle() { return false; }, alarm() {} };
global.addEventListener = () => {};
require('../sektor4/ui.js');
require('../sektor4/main.js');

console.log('--- PHASE 2: airlock / expedition / arrivals / save-load ---');

// the Schichtleiter requisitions material for the airlock + the growing roster
world.res.metall = Math.max(world.res.metall, 60);
world.res.beton = Math.max(world.res.beton, 40);
world.res.oel = Math.max(world.res.oel, 100);
world.res.rationen = Math.max(world.res.rationen, 150);

// 1) Prepare a free approach above HAB rather than relying on a random
// dig reaching row 5. The first legal build site can be unreachable.
const landing = SOP.DIG_TOP;
const airRow = landing - 1;
let expSubject;
for (let x = 3; x <= 15; x++) {
  if (!world.walkable(x, landing + 1)) continue;
  if (world.inmates.some(i => !i.dead && !i.away && i.tx === x && i.ty === landing)) continue;
  const candidate = world.inmates.find(i => !i.dead && !i.away &&
    world.findPath(i.tx, i.ty, x, landing + 1) !== null);
  if (!candidate) continue;
  if (world.orderDig(x, landing)) world.completeDig(x, landing, candidate);
  if (!world.tryBuild('airlock', x, airRow).ok) continue;
  expSubject = candidate;
  console.log(`[phase2] LUFTSCHLEUSE @ (${x},${airRow})`);
  break;
}
assert(expSubject, 'no accessible airlock and expedition candidate');
assert(!world.tryBuild('airlock', 5, airRow).ok, 'second airlock must be rejected');

// 2) launch an expedition through main.js and wait for board + return
SOP.Main.headlessStart();
SOP.Main.startExpedition(expSubject.name);
assert(expSubject.boarding && expSubject.goal && expSubject.goal.act === 'expedition', 'startExpedition did not board');

// the roster is growing — a competent Schichtleiter expands food/power/air
const p2 = {};
function buildAndWire2(kind, spots, tag, s) {
  for (const [x, y] of spots) {
    if (world.tryBuild(kind, x, y).ok) {
      const dev = world.devices.find(d => d.kind === kind && d.x === x && d.y === y);
      const anchor = world.devices.find(d => d.id !== dev.id && d.links.length && !d.broken);
      if (anchor) world.addLink(dev, anchor);
      console.log(`[phase2] ${tag} @ (${x},${y}) s=${s}`);
      return true;
    }
  }
  return false;
}

let boarded = false, returned = false;
for (let s = 0; s < 7000; s++) {
  if (s % 60 === 0) refillMarks(); // digging must go on (ÖL!)
  if (s % 25 === 0) {
    if (!p2.farm3 && buildAndWire2('farm', [[13, 10], [14, 10], [7, 10], [11, 10], [9, 8]], 'FARM-3', s)) p2.farm3 = true;
    if (!p2.gen2 && buildAndWire2('generator', [[12, 10], [13, 6], [7, 6], [11, 8]], 'GEN-2', s)) p2.gen2 = true;
    if (!p2.scr2 && buildAndWire2('scrubber', [[12, 8], [8, 8], [14, 6], [10, 10]], 'SCRUB-2', s)) p2.scr2 = true;
    if (!p2.radio && buildAndWire2('radio', [[14, 8], [12, 6], [8, 6], [11, 6]], 'FUNKTURM', s)) p2.radio = true;
  }
  SOP.Main.step();
  if (expSubject.away) boarded = true;
  else if (boarded) returned = true;
}
assert(boarded, 'subject never boarded (away)');
assert(returned, 'subject never returned');
assert(SOP.Main.stats.expeditions === 1, 'expedition stat not counted');
console.log(`[phase2] EXPEDITION OK — zurück @ t=${SOP.Main.ticks}, res=${JSON.stringify(world.res)}`);

// 3) arrivals happened during those 7000 steps (first one due by tick ~2200-3800)
//    — unless the colony died before the first arrival window could open
const survivorsNow = world.inmates.filter(i => !i.dead).length;
assert(SOP.Main.stats.arrivals >= 1 || survivorsNow === 0,
  'no newcomer arrived although colony alive');
assert(world.inmates.filter(i => !i.dead).length <= SOP.MAX_INMATES, 'colony exceeds MAX_INMATES');
if (SOP.Main.stats.arrivals === 0) {
  console.log('[phase2] ARRIVALS NOT OBSERVED — colony died');
} else {
  console.log(`[phase2] ARRIVALS OK — n=${SOP.Main.stats.arrivals}, roster=${world.inmates.filter(i => !i.dead).map(i => i.name).join(',')}`);
}

// 4) save → corrupt → load → continue
const snap = SOP.Main.saveData();
const wire = JSON.stringify(snap); // full JSON roundtrip
world.res.metall = 0; world.res.oel = 0;
world.tiles[8][8].o2 = 0; world.tiles[8][8].gas = 90;
const deadBefore = world.inmates.filter(i => i.dead).length;
assert(SOP.Main.loadData(JSON.parse(wire)), 'loadGame rejected the save');
assert(world.res.oel === snap.world.res.oel, 'res not restored');
assert(world.tiles[8][8].gas === snap.world.tiles[8][8].gas, 'tile gas not restored');
assert(world.inmates.length === snap.inmates.length, 'roster size changed on load');
assert(world.devices.some(d => d.kind === 'airlock'), 'airlock lost on load');
for (let s = 0; s < 800; s++) SOP.Main.step(); // sim continues after load
assert(world.inmates.filter(i => i.dead).length >= deadBefore, 'sanity');
console.log(`[phase2] SAVE/LOAD OK — weitergespielt bis t=${SOP.Main.ticks}`);
// Adversarial saves: corrupt/oversize/proto payloads must not partially commit or pollute.
const resBeforeBadLoad = world.res.oel;
const rosterBeforeBadLoad = world.inmates.length;
const badWorld = JSON.parse(wire); badWorld.world.devices = [{ kind: '__proto__', x: 1, y: 1 }];
assert(!SOP.Main.loadData(badWorld), 'invalid device kind accepted');
assert(world.res.oel === resBeforeBadLoad && world.inmates.length === rosterBeforeBadLoad, 'failed load partially committed');
const protoSave = JSON.parse(wire);
protoSave.world.res = JSON.parse('{"__proto__":{"polluted":true},"oel":7}');
protoSave.inmates[0].affective = JSON.parse('{"__proto__":{"polluted":true},"hunger":42}');
assert(SOP.Main.loadData(protoSave), 'sanitised proto-key save rejected');
assert({}.polluted === undefined && world.res.polluted === undefined, 'prototype pollution via save');
assert(SOP.Main.loadData(JSON.parse(wire)), 'restore after proto save failed');
const oversize = JSON.parse(wire); oversize.inmates = Array.from({ length: 513 }, () => oversize.inmates[0]);
assert(!SOP.Main.loadData(oversize), 'oversize roster accepted');
const xssSave = JSON.parse(wire); xssSave.inmates[0].name = '<img src=x onerror=alert(1)>';
assert(SOP.Main.loadData(xssSave), 'xss-name save rejected');
SOP.UI.log(world.inmates[0].name, 'alert"><svg onload=alert(1)>');
const logHtml = document.getElementById('event-log').innerHTML;
assert(!logHtml.includes('<img') && !logHtml.includes('<svg') && logHtml.includes('&lt;img'), 'save-derived name reached log as markup');
assert(SOP.Main.loadData(JSON.parse(wire)), 'restore after xss save failed');
console.log('[phase2] ADVERSARIAL SAVE OK');

console.log('=== PHASE 2 OK ===');

// report
const empty = world.tiles.flat().filter(t => t.t === 'empty').length;
const avgO2 = world.tiles.flat().filter(t => t.t === 'empty').reduce((a, t) => a + t.o2, 0) / Math.max(1, empty);
const avgGas = world.tiles.flat().filter(t => t.t === 'empty').reduce((a, t) => a + t.gas, 0) / Math.max(1, empty);

console.log('=== SMOKE REPORT ===');
console.log('ticks:', ticks);
console.log('inmates:', world.inmates.map(i => `${i.name} ${i.dead ? 'DEAD(' + i.deadCause + ')' : 'alive'} hunger=${i.affective.hunger.toFixed(0)} stress=${i.affective.stress.toFixed(0)} o2need=${i.affective.o2.toFixed(0)} act=${i.currentAction.name}`).join('\n  '));
console.log('power:', JSON.stringify(world.power));
console.log('res:', JSON.stringify(world.res));
console.log('empty tiles:', empty, '| avg O2:', avgO2.toFixed(1), '| avg gas:', avgGas.toFixed(2));
console.log('dig marks left:', world.Blackboard.digMarks.length);
console.log('devices:', world.devices.length, '| links:', world.linksPairs().length);
console.log('events:', JSON.stringify(events));
console.log('action histogram:', JSON.stringify(actHist));
console.log('actions seen:', [...new Set(world.inmates.map(i => i.currentAction.name))].join(', '));
console.log('=== SMOKE OK (no exceptions) ===');
