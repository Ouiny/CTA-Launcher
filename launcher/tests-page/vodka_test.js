// Vodka, the second engine: its row in the settings (installed and updated only after the question), and with both engines
// installed the engine asked before a start, the one fixed in the settings, and the saves carried from one to the other.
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
function fire(t,p){const e=Object.assign({stop:false,prevented:false,preventDefault(){this.prevented=true},stopPropagation(){this.stop=true}},p);
  for(const l of (L[t]||[]).filter(l=>l.cap).concat((L[t]||[]).filter(l=>!l.cap))){if(e.stop)break;l.f(e);}return e;}
const key=(code,keyCode,k)=>fire("keydown",{code,keyCode,key:k||""});
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const last=()=>sent[sent.length-1]||{},clear=()=>{sent.length=0;},J=x=>JSON.stringify(x);
const sec=()=>R(`sections().find(s=>s.rows.some(r=>r.id==="vodka")).id`),ids_=()=>R(`sections().find(s=>s.rows.some(r=>r.id==="vodka")).rows.map(r=>r.id)`);
const anyRow=id=>`sections().flatMap(s=>s.rows).find(r=>r.id==="${id}")`,allIds=()=>R(`sections().flatMap(s=>s.rows).map(r=>r.id)`);
const row=id=>`sections().find(s=>s.rows.some(r=>r.id==="vodka")).rows.find(r=>r.id==="${id}")`,val=id=>R(`${row(id)}.val()`);
const E=(vodka,more)=>Object.assign({type:"engine",source:"city-amd-cta",tag:"city-1.3.1-4",warm:true,installed:true,city:true,suggest:"city-amd",xess:{engine:false,installed:false,ultrawide:false,size:1},vodka,larp_saves:true},more||{});
const WANT={fr:["Non installé","Nouvelle version","Quel moteur ?","Demander à chaque fois"],en:["Not installed","New version","Which engine?","Ask every time"],es:["No instalado","Nueva versión","¿Qué motor?","Preguntar cada vez"]};
for(const lang of ["fr","en","es"]){
  host({type:"init",settings:{console:"series-x",display:{lang},overrides:{}},root:"C:\\g",running:false});
  // Not installed: the row says so, the other three are not there, and a start asks nothing.
  host(E({installed:false,tag:"",saves:false}));
  ok(ids_().includes("vodka")&&!["engrun","trflv","trfvl"].some(i=>allIds().includes(i)),lang+" rows without vodka "+J(ids_()));
  ok(val("vodka")===WANT[lang][0],lang+" not installed: "+val("vodka"));
  clear();R(`play()`);ok(!R(`!!ASK`)&&last().cmd==="launch"&&last().engine==="",lang+" one engine starts without a question "+J(last()));
  host({type:"idle"});R(`RUN=false`);
  // Its newest release known: installed only after the question, which names the version, the size and where it comes from.
  host({type:"vodka_latest",tag:"v0.7.5",size:20217387});
  // Where it already is asked first (lot m-detect): nothing found, then its download.
  clear();R(`${row("vodka")}.act()`);ok(last().cmd==="detect"&&last().engine==="vodka",lang+" looked for first "+J(last()));
  host({type:"detected",engine:"vodka",finds:[],capped:false});ok(R(`!!ASK`),lang+" nothing found: asked");R(`askEnd(true)`);
  ok(R(`!!ASK`)&&!sent.some(m=>m.cmd==="vodka_install"),lang+" asked first");
  const q=ids["a-text"].textContent;ok(q.includes("v0.7.5")&&q.includes("19")&&q.includes("skuza-oss/vodka"),lang+" question "+q);
  R(`askEnd(false)`);ok(!sent.some(m=>m.cmd==="vodka_install"),lang+" refused: nothing asked of the host");
  R(`${row("vodka")}.act()`);host({type:"detected",engine:"vodka",finds:[],capped:false});R(`askEnd(true)`);R(`askEnd(true,true)`);ok(last().cmd==="vodka_install",lang+" accepted "+J(last().cmd));
  host({type:"vodka_step",step:"runtime"});ok(val("vodka").includes("Direct3D"),lang+" step "+val("vodka"));
  clear();R(`${row("vodka")}.act()`);ok(!sent.length&&!R(`!!ASK`),lang+" not twice at once");
  host({type:"vodka_done",tag:"v0.7.5"});ok(ids["status"].textContent.includes("v0.7.5"),lang+" done "+ids["status"].textContent);
  host(E({installed:true,tag:"v0.7.5",saves:false}));host({type:"vodka_latest",tag:"v0.7.5",size:20217387});
  ok(val("vodka")===R(`T("engSame","v0.7.5")`),lang+" installed "+val("vodka"));
  // An older one than the newest: the row names both, and the home screen proposes the update, or later.
  host({type:"vodka_latest",tag:"v0.8.1",size:20217387});
  ok(val("vodka")===R(`T("vodUp","v0.7.5","v0.8.1")`)&&val("vodka").includes("v0.7.5")&&val("vodka").includes("v0.8.1"),lang+" update named "+val("vodka"));
  ok(R(`homeRows().some(r=>r.id==="vupnow")&&homeRows().some(r=>r.id==="vuplater")`),lang+" update on the home screen");
  R(`homeRows().find(r=>r.id==="vuplater").act()`);ok(!R(`homeRows().some(r=>r.id==="vupnow")`),lang+" later");R(`VUPLATER=false`);
  host({type:"vodka_latest",tag:"v0.7.5",size:20217387});ok(!R(`homeRows().some(r=>r.id==="vupnow")`),lang+" nothing proposed when up to date");
  clear();R(`${row("vodka")}.act()`);ok(!R(`!!ASK`)&&!sent.some(m=>m.cmd==="vodka_install"),lang+" nothing newer: nothing to install");
  host({type:"vodka_latest",tag:"v0.7.6",size:20217387});ok(val("vodka").includes("v0.7.6"),lang+" newer "+val("vodka"));
  // The vendor files for the card: one row each, downloaded only after a question that names the source, the size and a missing signature.
  host({type:"vodka_runtimes",items:[{id:"FSR",label:"AMD FidelityFX SDK 2.4.0",needed:true,state:"larp",source:"github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK",signed:true,size:null},
    {id:"SDL3",label:"SDL3 3.4.20",needed:false,state:"none",source:"github.com/libsdl-org/SDL",signed:false,size:1166032},{id:"XeSS",label:"Intel XeSS SDK 3.0.2",needed:false,state:"here",source:"github.com/intel/xess",signed:true,size:null}]});
  ok(["vrt_FSR","vrt_SDL3","vrt_XeSS"].every(i=>ids_().includes(i)),lang+" vendor rows "+J(ids_()));
  ok(val("vrt_FSR").includes("Larp")&&val("vrt_SDL3")!==val("vrt_XeSS"),lang+" states "+val("vrt_FSR")+" / "+val("vrt_SDL3")+" / "+val("vrt_XeSS"));
  clear();R(`${row("vrt_XeSS")}.act()`);ok(!R(`!!ASK`)&&!sent.length,lang+" already there: nothing to do");
  R(`${row("vrt_SDL3")}.act()`);const vq=ids["a-text"].textContent;ok(R(`!!ASK`)&&vq.includes("github.com/libsdl-org/SDL")&&vq.includes("1 M")&&vq.includes(R(`T("vrtUnsigned")`)),lang+" set question "+vq);
  R(`askEnd(false)`);ok(!sent.some(m=>m.cmd==="vodka_runtime_get"),lang+" set refused");
  R(`${row("vrt_FSR")}.act()`);ok(!ids["a-text"].textContent.includes(R(`T("vrtUnsigned")`))&&ids["a-text"].textContent.includes(R(`T("askVrtNoSize")`)),lang+" signed set, size unknown: "+ids["a-text"].textContent);
  R(`askEnd(true,true)`);ok(last().cmd==="vodka_runtime_get"&&last().id==="FSR",lang+" set asked "+J(last()));
  ok(val("vrt_FSR")===R(`T("vrtGetting")`),lang+" set busy "+val("vrt_FSR"));clear();R(`${row("vrt_SDL3")}.act()`);ok(!sent.length&&!R(`!!ASK`),lang+" one set at a time");
  host({type:"vodka_runtime_done",id:"FSR",error:null});ok(ids["status"].textContent.includes("AMD FidelityFX"),lang+" set done "+ids["status"].textContent);
  host({type:"vodka_runtime_done",id:"SDL3",error:"Fichier téléchargé différent de celui attendu, rien n'a été installé : SDL3 3.4.20"});ok((lang==="fr"||!ids["status"].textContent.startsWith("Fichier"))&&ids["status"].textContent.endsWith(": SDL3 3.4.20"),lang+" set error in the language "+ids["status"].textContent);
  {// The Discord activity: off by default, turned on by its line, the host's word on the link shown beside.
  const drow=`sections().flatMap(s=>s.rows).find(r=>r.id==="discord")`,dval=()=>R(`${drow}.val()`);
  ok(dval()===R(`T("dscOff")`),lang+" discord off by default "+dval());
  clear();R(`${drow}.set("1")`);ok(last().cmd==="discord_set"&&last().on===true&&last().settings.display.discord==="1",lang+" discord on "+J(last().cmd));
  host({type:"discord",status:"closed",user:null});ok(dval().includes(R(`T("dsc_closed")`)),lang+" discord closed "+dval());
  host({type:"discord",status:"on",user:"Kaylan"});ok(dval().endsWith("Kaylan"),lang+" discord linked "+dval());
  R(`${drow}.set("0")`);ok(last().cmd==="discord_set"&&last().on===false&&dval()===R(`T("dscOff")`),lang+" discord off again");}
  // Both engines: the three rows, and a start asks which one. B leaves the question without starting.
  // The engine at the start: in Réglages › Jeu since lot x-struct (Moteurs before).
  ok(R(`sections().find(s=>s.id==="game").rows.some(r=>r.id==="engrun")`)&&["trflv","trfvl"].every(i=>R(`sections().find(s=>s.id==="saves").rows.some(r=>r.id==="${i}")`)),lang+" rows with both "+J(ids_()));
  ok(R(`sections().flatMap(s=>s.rows).find(r=>r.id==="engrun").val()`)===WANT[lang][3],lang+" asks by default: "+R(`sections().flatMap(s=>s.rows).find(r=>r.id==="engrun").val()`));
  clear();R(`play()`);ok(R(`!!ASK`)&&ids["a-title"].textContent===WANT[lang][2]&&!sent.some(m=>m.cmd==="launch"),lang+" asked which engine "+ids["a-title"].textContent);
  ok(ids["a-yes"].textContent==="Vodka"&&ids["a-no"].textContent==="Larp",lang+" the two answers");
  R(`askNav("b")`);ok(!R(`!!ASK`)&&!sent.some(m=>m.cmd==="launch")&&!R(`RUN`),lang+" B starts nothing");
  R(`play()`);R(`askNav("a")`);ok(last().cmd==="launch"&&last().engine==="larp",lang+" the answer under the focus is Larp "+J(last().engine));
  host({type:"idle"});R(`RUN=false`);
  R(`play()`);R(`askNav("left")`);R(`askNav("a")`);ok(last().cmd==="launch"&&last().engine==="vodka",lang+" Vodka picked "+J(last().engine));
  // A restart asked during that run starts the same engine without asking again.
  R(`RESTART=true`);clear();R(`RUN=false`);host({type:"idle"});ok(!R(`!!ASK`)&&last().cmd==="launch"&&last().engine==="vodka",lang+" restart keeps the engine "+J(last()));
  host({type:"idle"});R(`RUN=false`);
  // The engine fixed in the settings: no question.
  R(`sections().flatMap(s=>s.rows).find(r=>r.id==="engrun").set("vodka")`);ok(R(`S.display.engine_run`)==="vodka"&&last().cmd==="save",lang+" fixed");
  clear();R(`play()`);ok(!R(`!!ASK`)&&last().cmd==="launch",lang+" fixed: no question");
  host({type:"idle"});R(`RUN=false`);R(`sections().flatMap(s=>s.rows).find(r=>r.id==="engrun").set("")`);
  // Saves: carried only from an engine that has some, after the question, never while the game runs.
  clear();R(`${anyRow("trfvl")}.act()`);ok(!R(`!!ASK`)&&!sent.length,lang+" vodka has no saves yet");
  R(`${anyRow("trflv")}.act()`);ok(R(`!!ASK`),lang+" larp to vodka asked");R(`askEnd(true,true)`);
  ok(last().cmd==="save_transfer"&&last().from==="larp"&&last().to==="vodka",lang+" transfer "+J(last()));
  host({type:"transfer_done",from:"larp",to:"vodka",undo:null});ok(ids["status"].textContent.includes("Larp")&&ids["status"].textContent.includes("Vodka"),lang+" told "+ids["status"].textContent);
  host({type:"transfer_done",from:"vodka",to:"larp",error:"Transfert non fait : x"});ok(lang==="fr"||!ids["status"].textContent.startsWith("Transfert"),lang+" error said in the language "+ids["status"].textContent);
  R(`RUN=true`);clear();R(`${anyRow("trflv")}.act()`);R(`${row("vodka")}.act()`);ok(!sent.some(m=>m.cmd==="save_transfer"||m.cmd==="vodka_install")&&!R(`!!ASK`),lang+" not while the game runs");R(`RUN=false`);
}
if(bad.length){console.log(bad.join("\n"));process.exit(1);}
console.log("NO PROBLEMS");
