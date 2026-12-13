function mountWardRecording(window) {
  'use strict';
  const { document } = window;
  const $ = (id) => document.getElementById(id);
  const canvas = $('scene'), ctx = canvas.getContext('2d');
  const file = $('file'), drop = $('drop'), error = $('error'), facts = $('facts');
  const position = $('position'), previous = $('previous'), next = $('next'), count = $('count');
  const PHASES = ['Morning', 'Afternoon', 'Night', 'Lights out'];
  const SPOTS = { tin: 'behind the biscuit tin', drawer: 'in the cutlery drawer' };
  const SEATS = { margaret: 'Margaret', dennis: 'Dennis' };
  let frames = [], index = 0;

  function exactKeys(value, names) {
    return value && typeof value === 'object' && !Array.isArray(value) &&
      Object.keys(value).length === names.length && names.every(name => Object.hasOwn(value, name));
  }
  function validFinding(x) {
    return x === null || (exactKeys(x, ['result','spot']) &&
      ['found','empty'].includes(x.result) && Object.hasOwn(SPOTS, x.spot));
  }
  function validFrame(f) {
    if (!exactKeys(f, ['schema','response','view']) || f.schema !== 'sop-seat-frame/1') return false;
    if (![null,'applied','already_applied','rejected'].includes(f.response)) return false;
    const v=f.view;
    if (!exactKeys(v, ['seat','next','ready','shared','cognition','actions','affect'])) return false;
    if (!Object.hasOwn(SEATS,v.seat) || !Number.isSafeInteger(v.next) || v.next < 1 || typeof v.ready !== 'boolean') return false;
    if (!exactKeys(v.shared,['phase','open','cups','tea']) || !Number.isInteger(v.shared.phase) || v.shared.phase<0 || v.shared.phase>3 ||
        !['open','cups','tea'].every(k=>typeof v.shared[k]==='boolean')) return false;
    const c=v.cognition;
    if (!exactKeys(c,['room','pocket','recall','last_search','board_occupied','last_read','voices','len_answer']) ||
        !['dayroom','kitchen'].includes(c.room) || typeof c.pocket!=='boolean' ||
        !(c.recall===null || Object.hasOwn(SPOTS,c.recall)) || !validFinding(c.last_search) || !validFinding(c.last_read) ||
        !(c.board_occupied===null || typeof c.board_occupied==='boolean') ||
        !(c.len_answer===null || typeof c.len_answer==='boolean') ||
        !(c.voices===null || (Array.isArray(c.voices) && c.voices.length===2 && c.voices.every(validFinding)))) return false;
    const actionsOK = a => typeof a==='string' ? ['walk','take','pin','read','remove','listen','ask_len','unlock','cups','brew','ready'].includes(a) :
      exactKeys(a,['look']) && Object.hasOwn(SPOTS,a.look);
    return Array.isArray(v.actions) && v.actions.every(actionsOK) && ['expectant','uneasy','relieved'].includes(v.affect);
  }
  function parseRecording(text) {
    if (text.length > 2_000_000) throw new Error('Recording exceeds the 2 MB review limit.');
    const rows=text.split(/\r?\n/).filter(line=>line.trim());
    if (!rows.length || rows.length>1000) throw new Error('Choose a recording with 1 to 1,000 frames.');
    let parsed;
    try { parsed=rows.map(line=>JSON.parse(line)); }
    catch (_) { throw new Error('Could not parse every line as JSON. Export one frame per line.'); }
    if (!parsed.every(validFrame)) throw new Error('The file is not a complete sop-seat-frame/1 recording.');
    const seat=parsed[0].view.seat;
    if (!parsed.every(f=>f.view.seat===seat)) throw new Error('A recording must contain exactly one seat.');
    return parsed;
  }
  function loadRecording(text) {
    try {
      frames=parseRecording(text); index=0; error.textContent='';
      position.disabled=false; position.max=String(frames.length-1); position.value='0';
      previous.disabled=true; next.disabled=frames.length<2;
      show();
    } catch (e) { error.textContent=e.message; frames=[]; index=0; clear(); }
  }
  function fact(title, text, cls='') {
    const dt=document.createElement('dt'), dd=document.createElement('dd');
    dt.textContent=title; dd.textContent=text; if(cls) dd.className=cls;
    facts.append(dt,dd);
  }
  function phrase(f) {
    if (!f) return '';
    return (f.result==='found' ? 'The key was ' : 'No key ') + SPOTS[f.spot] + '.';
  }
  function readableActions(xs) {
    const names={walk:'Walk',take:'Try to take the key',pin:'Pin the scrap',read:'Read the scrap',remove:'Remove the scrap',listen:'Listen to Jean and Len',ask_len:'Ask Len',unlock:'Unlock the pantry',cups:'Lay out cups',brew:'Brew tea',ready:'Ready'};
    return xs.map(x=>typeof x==='string'?names[x]:`Search ${SPOTS[x.look]}`).join(' · ') || 'No actions offered.';
  }
  function showText(frame) {
    const v=frame.view, c=v.cognition, s=v.shared;
    $('seat-heading').textContent=`${SEATS[v.seat]} · ${PHASES[s.phase]}`;
    $('facts').replaceChildren();
    fact('Your room', c.room==='dayroom'?'Dayroom':'Kitchen');
    fact('Pantry', s.open?'Unlocked':'Locked');
    fact('Serving hatch', s.tea?'Tea served':s.cups?'Cups laid out':'Empty tray');
    fact('What you remember', c.recall?`Staff left the key ${SPOTS[c.recall]}.`:'No remembered hiding place.', 'memory');
    fact('Last search', c.last_search?`On your last search: ${phrase(c.last_search)}`:'You have not searched in this recording.', 'memory');
    if(c.pocket) fact('Your pocket','You remember taking the pantry key.','memory');
    if(c.board_occupied!==null) fact('Noticeboard',c.board_occupied?'A scrap is pinned up.':'The board is bare.');
    if(c.last_read) fact('Last reading',`You remember reading: ${phrase(c.last_read)}`,'memory');
    if(c.voices) fact('Heard',`Jean: “${phrase(c.voices[0])}” Len: “${phrase(c.voices[1])}”`,'memory');
    if(c.len_answer!==null) fact('Len’s answer',c.len_answer?'“I looked myself.”':'“I read it on the board.”','memory');
    $('actions').textContent=`Offered to you then: ${readableActions(v.actions)}`;
    $('scene-title').textContent=`${SEATS[v.seat]}’s page · ${PHASES[s.phase]}`;
    $('scene-desc').textContent=` ${c.room==='dayroom'?'You are in the dayroom.':'You are in the kitchen.'} The scene contains no other resident and no live key inventory.`;
    count.textContent=`Frame ${index+1} of ${frames.length} · ${frame.response===null?'page available':frame.response==='applied'?'your request was accepted':frame.response==='already_applied'?'your latest request was already accepted':'your request was refused'}`;
    previous.disabled=index===0; next.disabled=index===frames.length-1;
    position.value=String(index);
  }
  function sceneModel(v) {
    const c=v.cognition, s=v.shared;
    // Only public furnishings/readout and the player's own room enter the drawing.
    // The physical key and every other resident are intentionally absent.
    return { room:c.room, door:s.open?'open':'locked', hatch:s.tea?'tea':s.cups?'cups':'empty', board:c.board_occupied===true,
      furniture:['noticeboard','radiator','trolley','serving_hatch','biscuit_tin','cutlery_drawer'], residents:[v.seat] };
  }
  function draw(v) {
    const W=760,H=500, m=sceneModel(v), ratio=Math.min(window.devicePixelRatio||1,2);
    const box=canvas.getBoundingClientRect();
    canvas.width=Math.max(1,Math.round((box.width||760)*ratio)); canvas.height=Math.round((box.width||760)*500/760*ratio);
    ctx.setTransform(canvas.width/W,0,0,canvas.height/H,0,0);
    ctx.fillStyle='#151a1b'; ctx.fillRect(0,0,W,H);
    ctx.fillStyle='#202728'; ctx.fillRect(22,62,716,390);
    const room=(x,y,w,h,color)=>{ctx.fillStyle=color;ctx.fillRect(x,y,w,h);ctx.strokeStyle='#c1b99d';ctx.lineWidth=7;ctx.strokeRect(x,y,w,h);};
    room(48,104,292,300,'#46524f'); room(367,104,344,300,'#5a5042');
    ctx.fillStyle='#e9dbb8'; ctx.font='bold 18px system-ui'; ctx.fillText('DAYROOM',66,137);ctx.fillText('KITCHEN',385,137);
    ctx.strokeStyle='#778078';ctx.lineWidth=1;
    for(let x=68;x<330;x+=32){ctx.beginPath();ctx.moveTo(x,150);ctx.lineTo(x,390);ctx.stroke();}
    for(let y=160;y<400;y+=32){ctx.beginPath();ctx.moveTo(58,y);ctx.lineTo(330,y);ctx.stroke();}
    for(let x=388;x<700;x+=32){ctx.beginPath();ctx.moveTo(x,150);ctx.lineTo(x,390);ctx.stroke();}
    for(let y=160;y<400;y+=32){ctx.beginPath();ctx.moveTo(378,y);ctx.lineTo(700,y);ctx.stroke();}
    // Serving hatch is a public opening; the pantry door is a separate public lock.
    ctx.clearRect(337,241,34,56);ctx.fillStyle='#9b8663';ctx.fillRect(340,247,27,43);
    ctx.fillStyle=m.door==='open'?'#455348':'#765b3c';ctx.fillRect(680,204,25,74);ctx.strokeStyle='#ead7a7';ctx.strokeRect(680,204,25,74);
    ctx.fillStyle='#f2dfac';ctx.font='13px system-ui';ctx.fillText(`PANTRY ${m.door.toUpperCase()}`,590,190);
    ctx.fillStyle='#958a72';ctx.fillRect(83,177,94,54);ctx.fillStyle='#e3d3aa';ctx.fillRect(90,183,80,39);
    ctx.fillStyle='#4c4131';ctx.fillRect(95,190,67,25);ctx.fillStyle='#f0dca7';ctx.font='12px system-ui';ctx.fillText('NOTICEBOARD',91,249);
    if(m.board){ctx.fillStyle='#e8d8b6';ctx.fillRect(116,195,25,13);ctx.fillStyle='#5e4c30';ctx.fillRect(120,200,16,2);}
    ctx.fillStyle='#b5b3a3';ctx.fillRect(215,338,92,20);ctx.fillRect(224,358,8,18);ctx.fillRect(291,358,8,18);ctx.fillStyle='#e8e1d1';ctx.font='12px system-ui';ctx.fillText('TROLLEY',232,333);
    ctx.fillStyle='#9d9379';ctx.fillRect(425,306,42,33);ctx.fillRect(432,300,28,9);ctx.fillStyle='#ddd0aa';ctx.font='12px system-ui';ctx.fillText('BISCUIT TIN',414,360);
    ctx.fillStyle='#8b7454';ctx.fillRect(530,317,74,18);ctx.fillRect(535,335,7,20);ctx.fillRect(591,335,7,20);ctx.fillStyle='#eee1c4';ctx.fillText('CUTLERY DRAWER',510,374);
    ctx.fillStyle=m.hatch==='tea'?'#d8ae63':m.hatch==='cups'?'#c3c4ad':'#756c5a';ctx.fillRect(337,270,34,15);ctx.fillStyle='#f5e8c7';ctx.fillText(m.hatch==='tea'?'TEA':m.hatch==='cups'?'CUPS':'HATCH',320,318);
    const px=m.room==='dayroom'?266:481,py=m.room==='dayroom'?282:249;
    ctx.fillStyle='#241f1a';ctx.beginPath();ctx.arc(px,py,19,0,Math.PI*2);ctx.fill();ctx.fillStyle='#e6bd73';ctx.beginPath();ctx.arc(px,py,14,0,Math.PI*2);ctx.fill();
    ctx.fillStyle='#30291e';ctx.font='bold 11px system-ui';ctx.textAlign='center';ctx.fillText('YOU',px,py+4);ctx.textAlign='start';
    ctx.fillStyle='#d8d0bc';ctx.font='14px system-ui';ctx.fillText('A remembered search is text, not a key drawn in the room.',48,444);
  }
  function show() { if(!frames.length)return; showText(frames[index]); draw(frames[index].view); }
  function clear() { facts.replaceChildren(); $('seat-heading').textContent='Resident’s page';$('actions').textContent=''; count.textContent='No recording loaded';position.disabled=true;previous.disabled=true;next.disabled=true;ctx.clearRect(0,0,canvas.width,canvas.height); }
  function move(by) { if(!frames.length)return; index=Math.max(0,Math.min(frames.length-1,index+by));show(); }
  file.addEventListener('change', async () => { const f=file.files&&file.files[0]; if(f) loadRecording(await f.text()); });
  drop.addEventListener('dragover',e=>{e.preventDefault();drop.classList.add('drag');});
  drop.addEventListener('dragleave',()=>drop.classList.remove('drag'));
  drop.addEventListener('drop',async e=>{e.preventDefault();drop.classList.remove('drag');const f=e.dataTransfer.files[0];if(f)loadRecording(await f.text());});
  drop.addEventListener('keydown',e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();file.click();}});
  previous.addEventListener('click',()=>move(-1)); next.addEventListener('click',()=>move(1));
  position.addEventListener('input',()=>{index=Number(position.value);show();});
  window.addEventListener('keydown',e=>{if(e.target===position||e.target===file)return;if(e.key==='ArrowLeft')move(-1);if(e.key==='ArrowRight')move(1);});
  window.WardRecording={loadRecording,parseRecording,sceneModel,get frames(){return frames;}};
  clear();
  // Under a local HTTP preview, load the checked-in author recording. Opening
  // this file from disk remains private and uses the explicit file picker.
  if (['http:','https:'].includes(window.location.protocol)) {
    window.fetch('../crates/sop-ward/examples/dennis-recording.frames.jsonl')
      .then(r=>{if(!r.ok)throw new Error('Sample recording not available; choose a JSON-lines file.');return r.text();})
      .then(loadRecording).catch(e=>{error.textContent=e.message;});
  }
}

if (typeof module !== 'undefined' && module.exports) {
  module.exports = mountWardRecording;
} else {
  mountWardRecording(window);
}
