// The drawn Clavier section of the console page (keyboard and mouse), run against a stubbed document (stub as in kb_test.js),
// fed with the host's real answer for a copy of the installed bindings.ini (kb_real.json).
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
const REAL=JSON.parse(fs.readFileSync(__dirname+"/kb_real.json","utf8")).bindings;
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
function fire(t,p){const e=Object.assign({stop:false,prevented:false,preventDefault(){this.prevented=true},stopPropagation(){this.stop=true}},p);
  for(const l of (L[t]||[]).filter(l=>l.cap).concat((L[t]||[]).filter(l=>!l.cap))){if(e.stop)break;l.f(e);}return e;}
const key=(code,keyCode,k)=>fire("keydown",{code,keyCode,key:k||""});
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const last=()=>sent[sent.length-1]||{},clear=()=>{sent.length=0;},J=x=>JSON.stringify(x);
const K=c=>R(`KEYS.findIndex(k=>k.code==="${c}")`),kk=c=>R(`(k=>({leg:k.leg,small:k.small,name:k.name,acts:k.acts}))(KEYS[${K(c)}])`);
const at=c=>R(`KCH=-1;KC=${K(c)};zone="list";draw();`),N=k=>R(`nav("${k}")`),info=()=>[ids["ki-t"].textContent,ids["ki-x"].textContent];
const popAt=v=>R(`POP.rows.forEach((r,ri)=>r.items.forEach((o,ci)=>{if(o.v==="${v}"){POP.r=ri;POP.c=ci;}}));draw();`);

host({type:"init",settings:{console:"series-s",display:{lang:"fr"},overrides:{}},root:"C:\\g",running:false});
host({type:"larp_settings",items:[{key:"frame_rate",section:"picture",value:"60",values:["default","30","60"]}]});
layout=new Map([["KeyW","z"],["KeyA","q"],["KeyQ","a"],["KeyZ","w"],["KeyS","s"],["KeyD","d"],["KeyR","r"],["KeyF","f"],["KeyG","g"],["KeyM",","],["Semicolon","m"],["Digit1","&"],["Digit2","é"],["Minus",")"],["BracketLeft","^"],["Quote","ù"]]);
host({type:"larp_bindings",data:REAL});R("kmap()");
R(`sec=SECS.findIndex(s=>s.id==='kb');zone="list";draw();`);
ok(ids.page.className==="page kbp g3","board not the main view: "+ids.page.className);
ok(R("kbChips().map(r=>r.id).join()")==="kbdarner,kbonly,kbreset,kbview,kbpadgo","chips: "+R("kbChips().map(r=>r.id).join()"));
ok(R("KEYS.length")===R("KPHYS.length")+3,"keys count");
console.log("keys:",R("KEYS.length"),"| AZERTY:",["KeyW","KeyQ","KeyA","KeyM","Semicolon","Digit1","Minus","BracketLeft","BracketRight","ShiftRight","Enter","Space","Backspace","F6","MetaLeft"].map(c=>c+"="+J(kk(c))).join(" "));
ok(J(kk("KeyW"))==J({leg:"Z",small:"",name:"W",acts:["MoveUp"]}),"W place");
ok(J(kk("KeyQ"))==J({leg:"A",small:"",name:"Q",acts:["RB"]}),"Q place");
ok(kk("Semicolon").name==="M"&&kk("KeyM").name==="0xBC"&&kk("KeyM").leg===",","AZERTY M and comma");
ok(kk("Digit1").leg==="&"&&kk("Digit1").small==="1"&&kk("Digit1").name==="1","AZERTY digit");
ok(R(`kres(KEYS[${K("Minus")}].name)`)&&R(`kres(KEYS[${K("BracketLeft")}].name)`)&&!R(`kres(KEYS[${K("BracketRight")}].name)`),"AZERTY reserved ) and ^");
ok(J(kk("ShiftLeft").acts)==='["A"]'&&J(kk("ShiftRight").acts)==='["A"]'&&J(kk("Enter").acts)==='["A"]',"A's keys");
ok(kk("MetaLeft").name===""&&R(`kres(KEYS[${K("F6")}].name)`),"Win, F6");
const svg=ids.kboard.innerHTML;ok(/viewBox="0 0 902 292"/.test(svg)&&(svg.match(/class="kb-k/g)||[]).length===R("KEYS.length"),"svg keys");
ok(/kb-lock/.test(svg)&&/Sensib\./.test(svg)&&/>Avancer</.test(svg)&&/>Tirer</.test(svg),"svg labels");
// Every key reaches every other one with the four directions.
const seen=new Set([0]),todo=[0];while(todo.length){const i=todo.pop();for(const d of ["up","down","left","right"]){const j=R(`kbStep(${i},"${d}")`);if(j>=0&&!seen.has(j)){seen.add(j);todo.push(j);}}}
ok(seen.size===R("KEYS.length"),"reachable "+seen.size+"/"+R("KEYS.length"));
at("KeyA");N("up");ok(R("KEYS[KC].code")==="KeyQ","up from A: "+R("KEYS[KC].code"));N("right");ok(R("KEYS[KC].code")==="KeyW","right");
at("Escape");N("up");ok(R("KCH")===0,"up to the chips");N("right");N("right");ok(R("KCH")===2,"chips right");N("down");ok(R("KCH")===-1&&R("KEYS[KC].code")==="Escape","down back to the key");
N("up");N("up");ok(R("zone")==="tabs","chips up to tabs");N("down");ok(R("zone")==="groups","tabs down to the groups");N("right");ok(R("zone")==="list","groups right to the drawing");
console.log("nav sample:",["Space","Enter","PageUp","ArrowUp"].map(c=>{const r={};for(const d of ["up","down","left","right"])r[d]=R(`(j=>j<0?"-":KEYS[j].code)(kbStep(${K(c)},"${d}"))`);return c+J(r);}).join(" "));

// A free key: the choice opens on "none"; picking Jump adds the key to X's.
at("KeyG");console.log("G info:",info().join(" | "));clear();N("a");ok(R("!!POP")&&R("POP.rows.length")===6,"popup");ok(R("POP.rows[POP.r].items[POP.c].v")==="","cursor on none");
ok(/kp-o cur/.test(ids.kpop.innerHTML)&&/Pencher en avant/.test(ids.kpop.innerHTML),"popup markup");
N("up");N("up");N("up");N("up");N("up");ok(R("POP.r")===0,"popup up");N("right");N("right");N("right");N("right");N("right");N("right");ok(R("POP.rows[0].items[POP.c].v")==="LS"&&sent.length===0,"popup right");
N("left");N("left");N("left");N("left");N("left");N("left");N("left");ok(R("POP.c")===0,"popup left edge");popAt("X");console.log("popup info:",info().join(" | "));
ok(/kb-hl/.test(ids.kboard.innerHTML)&&/kb-dim/.test(ids.kboard.innerHTML),"keys of the control under the choice's cursor");
N("a");ok(J(last().changes)==='[{"control":"X","keys":["Space","G"]}]',"G to X: "+J(last().changes));ok(!R("POP"),"popup closed");
// A bound key moved: D from MoveRight to Y; Space cleared; the same action again writes nothing.
at("KeyD");clear();N("a");ok(R("POP.rows[POP.r].items[POP.c].v")==="MoveRight","cursor on the current");popAt("Y");N("a");
ok(J(last().changes)==='[{"control":"Y","keys":["F","D"]},{"control":"MoveRight","keys":[]}]',"D to Y: "+J(last().changes));
at("Space");clear();N("a");popAt("");N("a");ok(J(last().changes)==='[{"control":"X","keys":[]}]',"Space cleared: "+J(last().changes));
at("Space");clear();N("a");N("a");ok(sent.length===0,"same action wrote");
at("ShiftRight");clear();N("a");popAt("LS");N("a");ok(J(last().changes)==='[{"control":"LS","keys":["Ctrl","Shift"]},{"control":"A","keys":["Enter"]}]',"Shift to LS: "+J(last().changes));
at("KeyM");clear();N("a");popAt("View");N("a");ok(J(last().changes)==='[{"control":"View","keys":["V","0xBC"]}]',"comma key: "+J(last().changes));
// Keys that cannot be chosen: reserved, Windows, the mouse; B closes, B again goes back; LB with the choice open.
for(const c of ["F6","Minus","MetaLeft"]){at(c);clear();N("a");ok(!R("POP")&&sent.length===0,c+" opened");console.log(c,"info:",info().join(" | "));}
R(`KCH=-1;KC=KEYS.length-3;zone="list";draw();`);N("a");ok(!R("POP"),"mouse opened");console.log("mouse info:",info().join(" | "));
at("KeyG");N("a");N("b");ok(!R("POP")&&R("SECS[sec].id")==="kb","B closes");N("a");N("lb");ok(!R("POP")&&R("SECS[sec].id")!=="kb","LB with the choice");
R(`sec=SECS.findIndex(s=>s.id==='kb');zone="list";draw();`);at("KeyG");N("b");ok(R("zone")==="groups"&&R("SECS[sec].id")==="kb","B to the groups");N("b");ok(R("sec")===0,"B back");R(`sec=SECS.findIndex(s=>s.id==='kb');zone="list";draw();`);
// The keyboard drives it too: arrows, Enter, Escape; the place's virtual key learned.
at("KeyG");key("ArrowRight",39,"ArrowRight");ok(R("KEYS[KC].code")==="KeyH","arrow key");key("Enter",13,"Enter");ok(R("!!POP"),"Enter opens");key("Escape",27,"Escape");ok(!R("POP"),"Escape closes");
key("Period",191,":");R("draw()");ok(R("CODEVK.Period")===191&&kk("Period").name==="0xBF","learned virtual key: "+kk("Period").name);
// The switches: file only through its choice, restore in two presses, the list and back.
R(`KCH=1;zone="list";draw();`);clear();N("a");ok(R("POP&&POP.chip")===1&&R("POP.rows.length")===2,"switch choice");N("down");N("a");
ok(R("S.overrides.LARP_BINDINGS_ONLY")==="1"&&last().cmd==="save","file only on");
R(`KCH=2;zone="list";draw();`);clear();N("a");ok(sent.length===0&&R("!!ASK"),"reset asked");N("left");N("a");ok(last().cmd==="larp_bind_reset","reset");
R(`KCH=3;zone="list";draw();`);N("a");ok(R("KBVIEW")==="list"&&ids.page.className==="page set g3","to the list");N("b");ok(R("KBVIEW")==="board"&&ids.page.className==="page kbp g3","back to the drawing");
// A refused file, a key not drawn, and changes refused while the game runs.
const items=JSON.parse(JSON.stringify(REAL.items));items.find(b=>b.control==="MoveUp").keys.push("0x68","WheelUp");
host({type:"larp_bindings",data:{items,file:true,problem:"14 : B = Pause"}});
ok(R("kbChips().map(r=>r.id).join()")==="kbdarner,kbonly,kbbad,kbreset,kbview,kbpadgo"&&/kchip bad/.test(ids.kbar.innerHTML),"problem chip");
console.log("legend:",ids.klegend.innerHTML.replace(/<[^>]+>/g," ").replace(/\s+/g," "));ok(/Pavé 8 → Avancer/.test(ids.klegend.innerHTML),"other keys");
host({type:"running"});host({type:"overlay",mode:"home"});R(`sec=SECS.findIndex(s=>s.id==='kb');zone="list";`);at("KeyG");clear();N("a");
ok(!R("POP")&&sent.length===0&&ids.status.textContent==="Ferme le jeu avant de changer les touches.","while running: "+ids.status.textContent);console.log("running info:",info().join(" | "));
host({type:"finished"});
// US keyboard without a layout map: [ and ] reserved, - free.
layout=null;R("LAYOUT=null");nav.language="en-US";R(`sec=SECS.findIndex(s=>s.id==='kb');zone="list";KBSIG="";draw();`);
ok(R(`kres(KEYS[${K("BracketLeft")}].name)`)&&!R(`kres(KEYS[${K("Minus")}].name)`)&&kk("KeyQ").leg==="Q"&&kk("Digit1").small==="!","US fallback: "+J(kk("Digit1")));
// Every key, switch and choice in the three languages: no hole, no {0}; the three key sets the same.
for(const lg of ["fr","en","es"]){R(`S.display.lang="${lg}";relang();sec=SECS.findIndex(s=>s.id==='kb');zone="list";draw();`);
  const n=R("KEYS.length");for(let i=0;i<n;i++){R(`KCH=-1;KC=${i};draw();`);const t=info().join(" ");if(/undefined|\{\d\}/.test(t)||!info()[0])bad.push(lg+" key "+i+" "+t);}
  for(let i=0;i<R("kbChips().length");i++){R(`KCH=${i};draw();`);const t=info().join(" ");if(/undefined|\{\d\}/.test(t)||!info()[0])bad.push(lg+" chip "+i+" "+t);}
  R(`KCH=-1;KC=${K("KeyG")};draw();`);N("a");R("POP.rows.forEach((r,ri)=>r.items.forEach((o,ci)=>{POP.r=ri;POP.c=ci;draw();if(/undefined|\\{\\d\\}/.test($('ki-t').textContent+$('ki-x').textContent+$('kpop').innerHTML))throw new Error('hole '+o.v);}))");N("b");
  if(/undefined|\{\d\}/.test(ids.kboard.innerHTML+ids.kbar.innerHTML+ids.klegend.innerHTML))bad.push(lg+" drawing hole");
  console.log(lg,"|",R("SECS[sec].name"),"|",ids.kbar.innerHTML.replace(/<[^>]+>/g," ").replace(/\s+/g," "));}
const ks=lg=>R(`Object.keys(I18N.${lg}).sort().join()`);ok(ks("fr")===ks("en")&&ks("fr")===ks("es"),"key sets differ");
console.log("I18N keys:",["fr","en","es"].map(lg=>lg+"="+R(`Object.keys(I18N.${lg}).length`)).join(" "));
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
