// The Clavier section of the console page, run against a stubbed document (stub as in six_test.js),
// fed with the host's real answer for a copy of the installed bindings.ini (kb_real.json).
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
const REAL=JSON.parse(fs.readFileSync(__dirname+"/kb_real.json","utf8")).bindings;
function el(id){const e={id,_t:"",className:"",children:[],_q:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},
  nextSibling:{nodeValue:"?"}};return e;}
const ids={};const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>true};
const sent=[],L={};let layout=null;
const ctx={document,navigator:{language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(f){if(layout)f(layout);}})}},window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
  addEventListener(t,f,o){(L[t]=L[t]||[]).push({f,cap:o===true||!!(o&&o.capture)});},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx),host=m=>ctx.window.host(m);
// An event through the window's listeners, capture ones first, stopped by stopPropagation.
function fire(t,p){const e=Object.assign({stop:false,prevented:false,preventDefault(){this.prevented=true},stopPropagation(){this.stop=true}},p);
  for(const l of (L[t]||[]).filter(l=>l.cap).concat((L[t]||[]).filter(l=>!l.cap))){if(e.stop)break;l.f(e);}return e;}
const key=(code,keyCode,k)=>fire("keydown",{code,keyCode,key:k||""});
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const last=()=>sent[sent.length-1]||{},clear=()=>{sent.length=0;},pcur=()=>ids["p-cur"].textContent;
const rows=()=>R("SECS[sec].rows.map(r=>r.id).join(',')"),go=id=>R(`zone="list";rcur=SECS[sec].rows.findIndex(r=>r.id==="${id}");draw();`);

host({type:"init",settings:{console:"series-s",display:{lang:"fr"},overrides:{}},root:"C:\\g",running:false});
ok(sent.some(m=>m.cmd==="larp_bindings"),"larp_bindings not asked at init");
host({type:"larp_settings",items:[{key:"frame_rate",section:"picture",value:"60",values:["default","30","60"]}]});
ok(R("SECS.find(s=>s.id==='kb').rows.map(r=>r.id).join()")==="padtest,pad_buzz","before the keys came, only the controller part: "+R("SECS.find(s=>s.id==='kb').rows.map(r=>r.id).join()"));
// An AZERTY keyboard: the places of W, A, Q and Z print Z, Q, A and W.
layout=new Map([["KeyW","z"],["KeyA","q"],["KeyQ","a"],["KeyZ","w"],["KeyS","s"],["KeyD","d"],["KeyR","r"],["KeyF","f"]]);
host({type:"larp_bindings",data:REAL});R("kmap()");R('KBVIEW="list"');
const secs=R("SECS.map(s=>s.id).join()");ok(secs==="home,perf,rt,game,kb,sys,xrfind,eng,saves,shot,mods,bench,store,diag,reco","sections (lot x-struct: Outils › Diagnostic and Mods › Recommandés added; lot x-regl: Réglages' six groups together, then the search): "+secs);
R(`sec=SECS.findIndex(s=>s.id==='kb');zone="list";rcur=0;draw();`);
console.log("rows:",rows());
const heads=ids.rows.children.filter(c=>c.className==="grp").map(c=>c.textContent);
console.log("groups:",heads.join(" | "));ok(heads.length===7,"group heads "+heads.length);
const val=id=>R(`SECS[sec].rows.find(r=>r.id==="${id}").val()`);
console.log("values:",["kb_MoveUp","kb_MoveLeft","kb_RB","kb_A","kb_B","kb_RT","kb_LookUp","kb_Menu","kb_DpadUp"].map(id=>id.slice(3)+"="+val(id)).join("  "));
ok(val("kb_MoveUp")==="Z"&&val("kb_MoveLeft")==="Q"&&val("kb_RB")==="A"&&val("kb_A")==="Maj · Entrée"&&val("kb_RT")==="Clic gauche"&&val("kb_LookUp")==="Aucune touche","AZERTY legends");
ok(val("kbdarner")==="Désactivé","darner switch row: "+val("kbdarner"));

// Capture with no conflict: RB to the key at the US E place.
go("kb_RB");clear();R("nav('a')");ok(R("!!CAP&&CAP.c")==="RB","capture not started");
console.log("waiting:",pcur(),"| row:",val("kb_RB"),"| wait class:",R("ROWEL[rcur].classList.contains('wait')"),"| panel cap:",ids.panel.classList.contains("cap"));
ok(pcur()==="Appuie sur une touche… Échap ou B pour annuler.","wait text");
R("nav('down')");ok(R("SECS[sec].rows[rcur].id")==="kb_RB","pad moved while waiting");
R("nav('a')");ok(pcur()==="Appuie sur la touche au clavier, ou B pour annuler.","pad A text: "+pcur());
let e=fire("mousedown",{button:0});ok(e.stop&&e.prevented&&/souris/.test(pcur()),"mouse not refused: "+pcur());
e=fire("click",{});ok(e.stop,"click reached the page while waiting");
key("Enter",13,"Enter");fire("keydown",{code:"KeyE",keyCode:69,key:"e",repeat:true});ok(R("!!CAP")&&!sent.some(m=>m.cmd==="larp_bind"),"repeat taken");
key("F7",118,"F7");ok(/réservée/.test(pcur()),"F7 not reserved: "+pcur());
key("MetaLeft",91,"Meta");ok(/ne lit pas/.test(pcur()),"Windows key: "+pcur());
clear();e=key("KeyE",69,"e");ok(e.prevented&&!R("CAP"),"capture still open");
ok(JSON.stringify(last().changes)==='[{"control":"RB","keys":["E"]}]',"RB change: "+JSON.stringify(last()));

// The host's answer: saved, the file as it is now.
const items=JSON.parse(JSON.stringify(REAL.items));items.find(b=>b.control==="RB").keys=["E"];
host({type:"larp_bindings",data:{items,file:true,problem:null},done:true,reset:false});
ok(ids.status.textContent==="Touche enregistrée. Elle compte au prochain lancement du jeu.","saved status: "+ids.status.textContent);
ok(R("SECS[sec].id")==="kb"&&R("SECS[sec].rows[rcur].id")==="kb_RB","place lost on rebuild");

// A conflict: X onto D (MoveRight's): said, then moved on the same key again; Escape and pad B cancel.
go("kb_X");R("nav('a')");clear();key("KeyD",68,"d");
console.log("conflict:",pcur());ok(sent.length===0&&/Aller à droite/.test(pcur()),"conflict not said");
key("KeyD",68,"d");ok(JSON.stringify(last().changes)==='[{"control":"X","keys":["D"]},{"control":"MoveRight","keys":[]}]',"move: "+JSON.stringify(last().changes));
go("kb_X");R("nav('a')");clear();e=key("Escape",27,"Escape");ok(!R("CAP")&&e.prevented&&sent.length===0,"Escape cancel");
R("nav('a')");ok(R("!!CAP"),"restart");R("nav('b')");ok(!R("CAP")&&R("SECS[sec].id")==="kb","pad B cancel left the section");
// The same key again: nothing written.
go("kb_Y");R("nav('a')");clear();key("KeyF",70,"f");ok(sent.length===0&&!R("CAP"),"same key wrote");
// RT keeps its mouse name; AZERTY's M (US ; place) by its virtual key; AZERTY's comma key (US M place) as 0xBC and its legend.
go("kb_RT");R("nav('a')");clear();key("KeyG",71,"g");ok(JSON.stringify(last().changes)==='[{"control":"RT","keys":["Mouse1","G"]}]',"RT: "+JSON.stringify(last().changes));
go("kb_View");R("nav('a')");clear();key("Semicolon",77,"m");ok(last().changes[0].keys[0]==="M","AZERTY M: "+JSON.stringify(last().changes));
go("kb_View");R("nav('a')");clear();key("KeyM",188,",");ok(last().changes[0].keys[0]==="0xBC","AZERTY comma: "+JSON.stringify(last().changes));
console.log("legends:",R(`["0xBC","0x70","0x61","0x6B","0x2E","0xA5","0xDE","Space","Backspace","Mouse3","WheelUp"].map(kleg).join(" | ")`));
ok(R("kleg('0xBC')")===",","learned legend");
// Escape when nothing is awaited is the page's back again.
clear();R(`sec=SECS.findIndex(s=>s.id==='kb');rcur=3;zone="list";draw();`);key("Escape",27,"Escape");ok(R("KBVIEW")==="board"&&R("sec")!==0,"Escape in the list: not back to the drawing");key("Escape",27,"Escape");ok(R("zone")==="groups"&&R("SECS[sec].id")==="kb","Escape on the drawing: to the groups");key("Escape",27,"Escape");ok(R("sec")===0,"Escape no longer goes back");R('KBVIEW="list"');

// The file-only switch, a refused line, the darner row from the engine's settings.
R(`sec=SECS.findIndex(s=>s.id==='kb');zone="list";`);go("kbonly");clear();R("enter();ocur=1;choose();");
ok(R("S.overrides.LARP_BINDINGS_ONLY")==="1"&&last().cmd==="save"&&val("kbonly")==="Activé","file-only on");
R("enter();ocur=0;choose();");ok(R("S.overrides.LARP_BINDINGS_ONLY")===undefined,"file-only off");
host({type:"larp_bindings",data:{items,file:true,problem:"14 : B = Pause"}});ok(rows().includes("kbbad"),"problem row");
go("kbbad");console.log("problem:",val("kbbad"),"|",ids["p-text"].textContent);
host({type:"larp_settings",items:[{key:"darner_mouse",section:"picture",value:"on",values:["default","off","on"]}]});R("rebuild()");
go("darner_mouse");ok(val("darner_mouse")==="Activé"&&/F10/.test(ids["p-text"].textContent),"darner row");

// Restore: two presses, another key disarms; refused while the game runs; the host's refusal said.
go("kbreset");clear();R("nav('a')");ok(sent.length===0&&R("!!ASK")&&R(`$("a-title").textContent`)==="Remettre les touches par défaut","ask");
R("nav('a')");ok(R("!ASK")&&sent.length===0,"cancel is the first answer");R("nav('a');nav('left');nav('a')");ok(last().cmd==="larp_bind_reset","reset not posted");
host({type:"larp_bindings",data:REAL,done:true,reset:true});ok(/bindings.ini.bak/.test(ids.status.textContent),"reset status");
host({type:"running"});host({type:"overlay",mode:"home"});R(`sec=SECS.findIndex(s=>s.id==="kb")`);clear();go("kb_A");R("nav('a')");ok(!R("CAP")&&ids.status.textContent==="Ferme le jeu avant de changer les touches.","capture while running");
host({type:"larp_bindings",data:REAL,error:"Ferme le jeu avant de changer les touches."});ok(R("RUN"),"host refusal stopped the game");
host({type:"finished"});

// Every line of the section in the three languages: no hole, no {0}.
for(const lg of ["fr","en","es"]){R(`S.display.lang="${lg}";relang();sec=SECS.findIndex(s=>s.id==='kb');`);
  R("SECS[sec].rows").forEach(r=>{for(const [w,v] of [["label",typeof r.label==="function"?r.label():r.label],["about",typeof r.about==="function"?r.about():r.about],["val",r.id==="kbview"?"-":r.val&&r.val()]])
    if(v==null||/undefined|\{\d\}/.test(String(v))||v==="")bad.push(lg+" "+r.id+" "+w+" => "+v);});
  R("SECS[sec].rows.forEach((r,i)=>{if(r.id.startsWith('kb_')){rcur=i;}})");R("draw();CAP={c:'LookRight',msg:'kbTaken',args:['Z','X']};draw();");
  console.log(lg,"|",R("SECS[sec].name"),"|",R("SECS[sec].rows.find(r=>r.id==='kb_A').label()"),"=",val("kb_A"),"|",pcur());R("CAP=null");}
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
