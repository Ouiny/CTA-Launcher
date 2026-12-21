// The six changes of the console page, run against a stubbed document (same stub as i18n_test.js).
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
function el(id){const e={id,_t:"",children:[],_q:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},
  nextSibling:{nodeValue:"?"}};return e;}
const ids={};let focus=true;const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>focus};
// `on`: the page's own keys, the last listener of each kind (lot x-regl's search listens in the capture, before them, and is left out).
const sent=[],on={};let pad=null;
const ctx={document,navigator:{language:"fr-FR",getGamepads:()=>[pad]},window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
  addEventListener(t,f,o){if(!o)on[t]=f;},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx),host=m=>ctx.window.host(m);
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const cmds=()=>sent.map(m=>m.cmd),last=()=>sent[sent.length-1]||{},clear=()=>{sent.length=0;};
const rows=()=>R("SECS[sec].rows.map(r=>r.id).join(',')"),home=()=>R(`sec=0;zone="list";draw();SECS[0].rows.map(r=>r.id).join(',')`);
host({type:"init",settings:{console:"series-s",display:{lang:"en"}},root:"C:\\g",running:false});
const RT=["rt_directional_shadows","rt_local_shadows","bvh_quality"],RB=["rt_lod_light_shadows","rt_dynamic_shadows"];
const items=[{key:"frame_rate",section:"picture",value:"default",values:["default","30","60"]},{key:"exposure",section:"picture",value:"default",values:["default","1"]},
  {key:"some_untested",label:"Something",section:"untested",value:"default",values:["default","on"]}]
  .concat(RT.map(k=>({key:k,label:"Raw "+k,section:"untested",value:"default",values:["default","low","medium","high","ultra"]})))
  .concat(RB.map(k=>({key:k,label:"Raw "+k,section:"untested",value:"default",values:["default","off","on"]})));
host({type:"larp_settings",items});host({type:"game",exe:"C:\\Games\\GTA\\game.exe",ok:true});

// 5. Ray tracing in Monde et détails (lot x-regl): its preset on the group's top, its details in the group's fold; nothing of it
// left elsewhere.
ok(R("SECS.map(s=>s.id).join()")==="home,perf,image,rt,game,kb,sys,xrfind,eng,saves,shot,mods,bench,store,diag,reco","sections order: "+R("SECS.map(s=>s.id).join()"));
const rti=R("SECS.findIndex(s=>s.id==='rt')");R(`sec=${rti};zone="list";rcur=0;draw();`);
ok(rows()==="rts,ovl,xrfold:rt,rton,rt_directional_shadows,rt_local_shadows,rt_lod_light_shadows,rt_dynamic_shadows,bvh_quality,some_untested","rt rows: "+rows());
ok(R("SECS[sec].rows.filter(r=>r.fine).map(r=>r.id).join()")==="rton,"+RT.slice(0,2).concat(RB,RT.slice(2)).join()+",some_untested","the details behind the fold");
ok(!R("SECS.find(s=>s.id==='perf').rows.some(r=>r.id==='rts')"),"rts still in perf");
ok(!R("SECS.some(s=>s.id==='adv')"),"Avancé's lines in Monde et détails' fold");
console.log("rt info:",R("SECS[sec].rows.find(r=>r.id==='rton').val()"),"|",ids["p-text"].textContent);
R(`rcur=SECS[sec].rows.findIndex(r=>r.id==="rts");enter();ocur=3;choose();`); // preset ultra
ok(RT.concat(RB).map(k=>R(`lget("${k}").value`)).join()==="ultra,ultra,ultra,on,on","preset not applied");
console.log("after Ultra:",R("SECS[sec].rows.map(r=>r.val()).join(' | ')"));
ok(sent.filter(m=>m.cmd==="larp_set").length===5,"larp_set count");
R(`rcur=SECS[sec].rows.findIndex(r=>r.id==="bvh_quality");enter();ocur=R2=2;choose();`); // bvh medium
ok(R("SECS[sec].rows.find(r=>r.id==='rts').val()")==="Custom","preset not custom after one change: "+R("SECS[sec].rows.find(r=>r.id==='rts').val()"));
R(`rcur=SECS[sec].rows.findIndex(r=>r.id==="bvh_quality");draw();`);console.log("bvh panel:",ids["p-title"].textContent,"|",ids["p-text"].textContent,"|",ids["p-cur"].textContent);

// 6. Engine: the fork refused, nothing sent, still choosing.
const sysi=R("SECS.findIndex(s=>s.id==='eng')");R(`sec=${sysi};zone="list";rcur=SECS[sec].rows.findIndex(r=>r.id==="engine");draw();enter();`);
console.log("engine opts:",JSON.stringify(R("SECS[sec].rows[rcur].opts()")),"| vals classes:",R("[...$('vals').children].map(d=>d.className).join('/')"));
// (The choice itself is in engine_test.js.)
R(`zone="list";draw();`);

// 4. Game folder: the row, the picker, not found on the home screen.
R(`sec=SECS.findIndex(s=>s.id==="game");rcur=SECS[sec].rows.findIndex(r=>r.id==="gdir");draw();`);console.log("gdir row:",R("SECS[sec].rows[rcur].val()"),"|",ids["p-cur"].textContent);
clear();R("enter()");ok(cmds().join()==="pick_game","pick_game not posted");console.log("picking status:",ids.status.textContent);
host({type:"game",exe:"C:\\Gone\\game.exe",ok:false});ok(ids.status.textContent==="","picking status not cleared");
ok(R("SECS[sec].id")==="game","section lost on rebuild");console.log("gdir missing:",R("SECS[sec].rows[rcur].val()"),R("SECS[sec].rows[rcur].isSet()"));
ok(home()==="pick,news","home without game: "+home());
console.log("home no game:",R("ROWEL[0].note.querySelector('b').textContent"),"|",R("ROWEL[0].note.querySelector('span').textContent"),"|",R("ROWEL[0].querySelector('.l').textContent"));
host({type:"game",exe:null,ok:false});R("draw()");console.log("home no exe:",R("ROWEL[0].note.querySelector('span').textContent"));
clear();R("rcur=0;nav('a')");ok(cmds().join()==="pick_game","home pick");
host({type:"game",exe:"C:\\Games\\GTA\\game.exe",ok:true});ok(home()==="play,news","home with game: "+home());

// 3. The proposal: only from PROPOSE_MIN, play kept first, later hides it.
host({type:"larp_warm_check",missing:120,of:9000});ok(home()==="play,news","proposal below the minimum");
host({type:"larp_warm_check",missing:12345,of:20000});ok(home()==="play,wnow,wlater,news","proposal: "+home());
console.log("proposal:",R("ROWEL[1].note.querySelector('b').textContent"),"|",R("ROWEL[1].note.querySelector('span').textContent"));
R("rcur=2;nav('a')");ok(home()==="play,news"&&R("LATER"),"later");host({type:"larp_warm_check",missing:12345,of:20000});ok(home()==="play,news","later did not stick");
R("LATER=false");host({type:"larp_warm_check",missing:12345,of:20000});

// 2. Warm-up from the proposal: bar, count, play refused and faded, Système row in step.
clear();R("rcur=1;nav('a')");ok(cmds().join()==="larp_warm","warm not posted: "+cmds());
ok(home()==="min,wstop,play,news"&&R("rcur")===0,"warming home: "+home()+" rcur "+R("rcur"));
console.log("start:",R("ROWEL[0].note.querySelector('span').textContent"),R("ROWEL[0].note.querySelector('i').style.width"),"| play off:",R("ROWEL[2].classList.contains('off')"),R("ROWEL[2].querySelector('small').textContent"));
host({type:"larp_warm",made:0,of:0});ok(R("ROWEL[0].note.querySelector('i').style.width")==="0.0%","of=0 width");
host({type:"larp_warm",made:2500,of:10000});
console.log("count:",R("ROWEL[0].note.querySelector('b').textContent"),"|",R("ROWEL[0].note.querySelector('span').textContent"),"|",R("ROWEL[0].note.querySelector('i').style.width"));
ok(R("ROWEL[0].note.querySelector('i').style.width")==="25.0%","bar width");
ok(R("SECS.find(s=>s.id==='eng').rows.find(r=>r.id==='warm').val()")==="2,500 / 10,000","sys warm row");
clear();R("rcur=2;nav('a')");ok(sent.length===0&&ids.status.textContent==="Shaders being prepared: stop it before you play.","play during warm: "+JSON.stringify(sent)+ids.status.textContent);
host({type:"larp_warm_check",missing:5000,of:9000});ok(home()==="min,wstop,play,news","proposal during warm");
// 1. Minimise: the row, and the launcher's menu (lot x-struct: Y / R open the actions of the focus, no more minimise); nothing
// while unfocused or while the game runs.
clear();R("rcur=0;nav('a')");ok(cmds().join()==="minimize","min row");
clear();on.keydown({key:"r",preventDefault(){}});ok(!cmds().length&&R("XS.kind")==="acts","R key: the actions "+cmds()+" "+R("XS.kind"));on.keydown({key:"R",preventDefault(){}});ok(!R("XS.kind"),"R again closes them");
clear();R("xsMenu();XS.cur=XS.items.findIndex(x=>x.id==='xs_min');nav('a')");ok(cmds().join()==="minimize","the menu's minimise: "+cmds());
const btn=i=>({id:"Xbox 360 Controller (XInput STANDARD GAMEPAD)",connected:true,axes:[0,0,0,0],buttons:Array.from({length:17},(_,j)=>({pressed:j===i}))});
clear();pad=btn(3);focus=false;R("pads()");ok(!cmds().includes("minimize"),"pad drove the page unfocused");
focus=true;R("pads()");ok(!cmds().includes("minimize")&&R("XS.kind")==="acts","pad Y: the actions "+cmds());R("pads()");ok(R("XS.kind")==="acts","Y held: not again");
pad=btn(-1);R("pads()");pad=null;R("xsClose()");
console.log("hint:",ids["k-y"].textContent,ids["h-min"].style.display===""?"shown":"hidden");
R("hints('ps')");console.log("ps hint:",ids["k-y"].textContent);R("hints('key')");console.log("key hint:",ids["k-y"].textContent);
clear();R("rcur=1;nav('a')");ok(cmds().join()==="larp_warm_stop","stop from home");
host({type:"larp_warm_done",made:2600,of:10000,stopped:true});ok(home()==="play,news"&&R("rcur")===0,"after done: "+home());console.log("done status:",ids.status.textContent);
R("RUN=true;draw()");ok(ids["h-min"].style.display==="none","hint shown while running");clear();R("mini()");ok(sent.length===0,"minimize while running");R("RUN=false;draw()");
// Warm from Système keeps the section and the line, home follows.
R(`sec=${sysi};zone="list";rcur=SECS[sec].rows.findIndex(r=>r.id==="warm");draw();`);const wr=R("rcur");clear();R("enter()");
ok(cmds().join()==="larp_warm"&&R("SECS[sec].id")==="eng"&&R("rcur")===wr&&R("SECS[0].rows.map(r=>r.id).join()")==="min,wstop,play,news","warm from sys");
console.log("sys row:",R("SECS[sec].rows[rcur].label()"),R("SECS[sec].rows[rcur].val()"));
host({type:"larp_warm_done",error:"boom"});ok(R("!WARMING")&&R("SECS[sec].id")==="eng","done from Moteurs");

// Every new text in the three languages, in every state shown.
const chk=(w,v)=>{if(v==null||v===""||/undefined|NaN|\{\d\}/.test(String(v)))bad.push(w+" => "+v);};
for(const L of ["fr","en","es"]){R(`S.display.lang="${L}";relang();`);
  for(const st of ["PROPOSE=[12345,20000];WARMING=false;GAME={exe:'C:\\\\a\\\\b.exe',ok:true}","WARMING=true;WM=[0,0]","WARMING=true;WM=[5,7]","WARMING=false;GAME={exe:'C:\\\\a\\\\b.exe',ok:false}","GAME={exe:null,ok:false}"]){
    R(st+";rebuild();");R("SECS").forEach(s=>s.rows.forEach(r=>{const tx=x=>typeof x==="function"?x():x;chk(L+" "+r.id+" label",tx(r.label));
      if(s.id!=="home"){chk(L+" "+r.id+" about",tx(r.about));if(r.val&&!["quit2","covr"].includes(r.id))chk(L+" "+r.id+" val",r.val());if(r.now)chk(L+" "+r.id+" now",r.now());
        if(r.opts)r.opts().forEach(o=>chk(L+" "+r.id+" opt",o[1]));}
      else{chk(L+" "+r.id+" sub",tx(r.sub));if(r.head)r.head().forEach(x=>chk(L+" "+r.id+" head",x));}}));}
  R("GAME={exe:'C:\\\\a\\\\b.exe',ok:true};PROPOSE=null;WARMING=false;rebuild()");
  console.log(L,"| rt:",R("SECS.find(s=>s.id==='rt').rows.map(r=>r.label).join(' / ')"),"\n   ",R("SECS.find(s=>s.id==='rt').rows.slice(2).map(r=>r.about).join('\\n    ')"),
    "\n   hint:",ids["k-y"].nextSibling.nodeValue,"| engine:",R("SECS.find(s=>s.id==='eng').rows.find(r=>r.id==='engine').opts().map(o=>o[1]+(o[2]?' ('+o[2]+')':'')).join(', ')"),
    "| count:",R("WM=[1234,5678];T('warmCount',num(WM[0]),num(WM[1]),Math.floor(WM[0]*100/WM[1]))"));}
const I=R("I18N"),LT=R("LTXT"),LV=R("LVAL");
for(const [n,o] of [["I18N",I],["LTXT",LT],["LVAL",LV]]){const fr=Object.keys(o.fr).sort().join();for(const l of ["en","es"])if(Object.keys(o[l]).sort().join()!==fr)bad.push(n+" keys differ in "+l);
  console.log(n,Object.fromEntries(["fr","en","es"].map(l=>[l,Object.keys(o[l]).length])));}
// Keys the page asks for that no table has, and keys no code asks for.
const used=new Set([...code.matchAll(/T\("([A-Za-z0-9]+)"/g)].map(m=>m[1]).concat([...code.matchAll(/T\(([a-zA-Z]+)\?"([A-Za-z0-9]+)":"([A-Za-z0-9]+)"\)/g)].flatMap(m=>[m[2],m[3]])));
console.log("missing:",[...used].filter(k=>!(k in I.fr)).join(",")||"none");
const unused=Object.keys(I.fr).filter(k=>!new RegExp(`["']${k}["']`).test(code.slice(code.indexOf("// The language:"))));console.log("unused keys:",unused.join(",")||"none");
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
