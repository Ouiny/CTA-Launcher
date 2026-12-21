// Intel XeSS and the ultrawide interface in the settings: offered only by an engine that names them, downloaded only after
// the question, the option set once the files are in place. Stubbed document as in engine_test.js.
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
const T=x=>R(`(v=>typeof v==="function"?v():v)(${x})`);
const S_=(k,values,value)=>({key:k,section:"picture",label:k,about:"",values,value:value||"default",when:"start"});
const items=x=>[S_("resolution",["default","3440x1440"]),S_("upscaler",["default","off","dlss","fsr"].concat(x?["xess"]:[])),
  S_("frame_generator",["default","dlss","fsr","mvfg"].concat(x?["xess"]:[]),"fsr"),S_("frame_generation",["default","off","2x","3x","4x"])].concat(x?[S_("ultrawide_interface",["default","off","on"])]:[]);
const img=()=>R(`sections().filter(s=>s.tab==="set").flatMap(s=>s.rows).map(r=>r.id)`),engIds=()=>R(`sections().find(s=>s.id==="eng").rows.map(r=>r.id)`),row=(sec,id)=>`sections().find(s=>s.id==="${sec}").rows.find(r=>r.id==="${id}")`;
const XS={engine:true,installed:false,ultrawide:true,size:76839749,url:"https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip"};
const WANT={fr:["Non installé","Téléchargement : 50 %","Interface ultra large"],en:["Not installed","Downloading: 50%","Ultrawide interface"],es:["No instalado","Descargando: 50 %","Interfaz ultrapanorámica"]};
for(const lang of ["fr","en","es"]){
  host({type:"init",settings:{console:"series-x",display:{lang},overrides:{}},root:"C:\\g",running:false});
  // An engine from before: no line, no value, nothing to download.
  host({type:"engine",source:"city-amd-cta",tag:"city-1.3.1-1",warm:true,installed:true,suggest:"city-amd",xess:{engine:false,installed:false,ultrawide:false,size:76839749}});
  host({type:"larp_settings",items:items(false),queued:{},live:false});
  ok(!img().includes("xess")&&!engIds().includes("xess")&&!img().includes("ultrawide_interface"),lang+" old engine rows "+J(img()));
  // The AMD engine of 0.8.1: the XeSS line under the upscaler's, and the ultrawide interface.
  host({type:"engine",source:"city-amd-cta",tag:"city-1.3.1-9",warm:true,installed:true,suggest:"city-amd",xess:XS});
  host({type:"larp_settings",items:items(true),queued:{},live:false});
  const ids_=engIds();ok(ids_.includes("xess")&&!img().includes("xess")&&img().includes("upscaler"),lang+" xess in Moteurs, the upscaler in Image "+J(ids_));
  ok(T(`${row("eng","xess")}.val`)===WANT[lang][0],lang+" not installed "+T(`${row("eng","xess")}.val`));
  ok(R(`${row("image","ultrawide_interface")}.label`)===WANT[lang][2],lang+" ultrawide label");
  ok(/3440x1440/.test(R(`${row("image","ultrawide_interface")}.about`)),lang+" ultrawide about");
  const xo=R(`${row("perf","upscaler")}.opts().find(o=>o[0]==="xess")`);
  ok(xo&&xo[1]==="XeSS (Intel)"&&/77/.test(xo[2]),lang+" xess option "+J(xo));
  // In the quick menu (in game) XeSS is not offered while its files are missing.
  ok(!R(`qrow(lget("upscaler")).opts().some(o=>o[0]==="xess")`),lang+" quick menu hides xess");
  // Choosing it asks first: nothing is written and nothing downloaded until the answer.
  clear();R(`${row("perf","upscaler")}.set("xess")`);
  ok(!sent.some(m=>m.cmd==="larp_set"||m.cmd==="xess_get"),lang+" nothing before the answer "+J(sent));
  ok(ids["ask"].classList.contains("show")&&/77/.test(ids["a-yes"].textContent)&&/github\.com\/intel\/xess/.test(ids["a-text"].textContent)&&/LICENSE\.txt/.test(ids["a-text"].textContent),lang+" question names size, source, licence");
  R(`askEnd(false)`);ok(!sent.some(m=>m.cmd==="xess_get"),lang+" no is no download");
  R(`${row("perf","upscaler")}.set("xess")`);R(`askEnd(true)`);
  ok(last().cmd==="xess_get",lang+" yes downloads "+J(last()));
  host({type:"xess_step",step:"download",done:76839749/2,total:76839749});
  ok(T(`${row("eng","xess")}.val`)===WANT[lang][1],lang+" progress "+T(`${row("eng","xess")}.val`));
  // A refused archive: said in the page's language, and the option left as it was.
  clear();host({type:"xess_done",error:"Fichier téléchargé différent de celui publié (empreinte SHA-256) : rien n'a été installé."});
  ok(!sent.some(m=>m.cmd==="larp_set"),lang+" refused archive writes nothing");
  ok(lang==="fr"?/SHA-256/.test(ids["status"].textContent):!/Fichier/.test(ids["status"].textContent),lang+" error said "+ids["status"].textContent);
  // Installed: the option asked for is written.
  R(`${row("perf","upscaler")}.set("xess")`);R(`askEnd(true)`);clear();host({type:"xess_done"});
  ok(J(last())===J(Object.assign({},last(),{cmd:"larp_set",key:"upscaler",value:"xess"})),lang+" set after install "+J(last()));
  host({type:"engine",source:"city-amd-cta",tag:"city-1.3.1-9",warm:true,installed:true,suggest:"city-amd",xess:Object.assign({},XS,{installed:true})});
  clear();R(`${row("perf","frame_generator")}.set("xess")`);ok(last().cmd==="larp_set"&&last().value==="xess",lang+" installed: set at once");
  ok(R(`qrow(lget("upscaler")).opts().some(o=>o[0]==="xess")`),lang+" quick menu offers it once installed");
  // Removing asks too.
  clear();R(`${row("eng","xess")}.act()`);ok(!sent.length&&ids["ask"].classList.contains("show"),lang+" remove asks");R(`askEnd(true)`);ok(last().cmd==="xess_remove",lang+" remove sent");
  // While the game runs, nothing.
  host({type:"engine",source:"city-amd-cta",tag:"city-1.3.1-9",warm:true,installed:true,suggest:"city-amd",xess:XS});
  R(`RUN=true`);clear();R(`${row("eng","xess")}.act()`);ok(!sent.length&&!R(`!!ASK`),lang+" not while the game runs");R(`RUN=false`);
}
if(bad.length){console.log(bad.join("\n"));process.exit(1);}
console.log("NO PROBLEMS");
