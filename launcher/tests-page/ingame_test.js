// The launcher's keys over the game (F1, F2) and the game held still while a menu is open: the hints, the setting, what the host tells.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
function el(id){const e={id,_t:"",className:"",children:[],_q:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},
  nextSibling:{nodeValue:"?"}};return e;}
const ids={};const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>true};
const sent=[],L={};let layout=null;const nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(f){if(layout)f(layout);}})}};
const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
  addEventListener(t,f,o){(L[t]=L[t]||[]).push({f,cap:o===true||!!(o&&o.capture)});},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx),host=m=>ctx.window.host(m);
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
for(const lang of ["fr","en","es"]){
  host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});
  const B=c=>document.body.classList.contains(c),txt=id=>ids[id].nextSibling.nodeValue,row=()=>`sections().find(s=>s.id==="game").rows.find(r=>r.id==="mpause")`; // lot x-regl: in Réglages › Jeu
  // The four hints carry a text of the language, and the two of the launcher's bar only show while a game runs.
  for(const id of ["h-f1","h-f2","g-f1","g-f2"])ok(txt(id)&&txt(id)!=="?"&&!/^hKey/.test(txt(id)),lang+" hint "+id+": "+txt(id));
  R("draw()");ok(!B("ingame"),lang+" no key hint without a game");
  host({type:"running"});ok(B("ingame")&&!B("nof1")&&!B("nof2"),lang+" both keys hinted in game");
  // The setting: on unless turned off, saved for the host, and what the quick menu says follows it.
  const r=R(`(r=>[r.label,r.about,r.val(),r.get(),r.isSet(),r.opts().map(o=>o[1])])(${row()})`);
  ok(r[0]&&r[1].length>40&&r[3]===""&&r[4]===false&&r[5].length===2&&r[5][0]!==r[5][1]&&![r[0],r[1],r[2],...r[5]].some(t=>/^mPause/.test(t)),lang+" row "+JSON.stringify(r));
  host({type:"overlay",mode:"guide"});const on=[R("GUIDE[1].sub()"),ids["g-sub"].textContent];
  sent.length=0;R(`${row()}.set("0")`);ok(sent.some(m=>m.cmd==="save"&&m.settings.display.menu_pause==="0"),lang+" turned off, saved: "+JSON.stringify(sent));
  ok(R(`${row()}.isSet()`)&&R(`${row()}.val()`)===r[5][1],lang+" shown off");
  R("drawGuide()");const off=[R("GUIDE[1].sub()"),ids["g-sub"].textContent];ok(on[0]!==off[0]&&on[1]!==off[1]&&off[1]===R("T('inGame')"),lang+" the quick menu says whether the game is held: "+JSON.stringify([on,off]));
  R(`${row()}.set("")`);R("drawGuide()");ok(R("GUIDE[1].sub()")===on[0],lang+" on again");
  // The host could not hold the game: said, and the quick menu stops saying it is paused.
  host({type:"ingame",pause:false});ok(ids["status"].textContent.length>10&&!/pauseFailed/.test(ids["status"].textContent)&&ids["g-sub"].textContent===off[1]&&R("GUIDE[1].sub()")===off[0],lang+" pause refused: "+ids["status"].textContent);
  // A key another program holds: named in the status line, its hint gone, the other one kept.
  host({type:"ingame",taken:["F2"]});ok(/F2/.test(ids["status"].textContent)&&!/keysTaken|\{0\}/.test(ids["status"].textContent)&&B("nof2")&&!B("nof1"),lang+" F2 taken: "+ids["status"].textContent);
  // The quick menu's own keys still close it (Escape is B), and the next run starts clean.
  sent.length=0;R(`nav("b")`);ok(sent.some(m=>m.cmd==="overlay"&&m.mode==="none"),lang+" B resumes: "+JSON.stringify(sent));
  host({type:"finished",code:0,seconds:100});ok(!B("ingame"),lang+" hints gone with the game");
  host({type:"running"});ok(!B("nof2")&&R("heldStill()"),lang+" a new run asks again");host({type:"finished",code:0,seconds:100});
  // F1 and F2 are no keys for the game, for either engine, and say whose they are.
  for(const city of [false,true]){host({type:"engine",installed:true,source:city?"city-amd-cta":"amd",tag:"t",city,warm:true});
    ok(R(`kres("0x70")&&kres("0x71")&&!kres("0x7A")`),lang+" reserved, city "+city);
    const say=R(`T(...kresSay("0x70"))`);ok(/F1/.test(say)&&/F2/.test(say)&&!/kbLauncher/.test(say),lang+" says why, city "+city+": "+say);
    ok(R(`T(klock("0x70"))`)!==R(`T(klock("0x71"))`)&&!/^kLk/.test(R(`T(klock("0x71"))`)),lang+" faces, city "+city);}}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
