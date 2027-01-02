// EngineHook's benchmark runs in its card: counted with the last average, listed the newest first with the gap to the run before.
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
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
for(const lang of ["fr","en","es"]){
  host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});
  const E=runs=>({type:"engine",installed:true,source:"city",tag:"v1.4",city:true,warm:true,enginehook:{installed:true,tag:"3.3",variant:"amd",runs}});
  const row='sections().find(s=>s.id==="eng").rows.find(r=>r.id==="ehruns")',txt=c=>R(`(v=>typeof v==="function"?v():v)(${c})`);
  host(E([]));
  ok(R("!!"+row)&&txt(row+".val")===R('T("hRunsNone")')&&R('T("hRunsNone")')!=="hRunsNone",lang+": none said "+txt(row+".val"));
  R(row+".act()");ok(!R("!!ASK"),lang+": nothing opened without a run");
  host(E([{file:"b.txt",at:1798885254000,mean:80,low1:60.5,low01:55,worst_ms:18,drawn:"1280x720",shown:"1920x1080",text:"WHOLE TEXT B"},
    {file:"a.txt",at:1798880000000,mean:71.7,low1:54.5,low01:51.9,worst_ms:19.4,drawn:"960x540",shown:"1920x1080",text:"WHOLE TEXT A"},
    {file:"c.txt",at:1798870000000,mean:null,low1:null,low01:null,worst_ms:null,drawn:"",shown:"",text:"odd"}]));
  ok(/^3 /.test(txt(row+".val"))&&txt(row+".val").includes("80"),lang+": counted with the last average "+txt(row+".val"));
  R(row+".act()");const said=R('ASK&&ASK.text')||R('$("a-text").textContent');
  ok(R("!!ASK")&&/80 (fps|images\/s)/.test(said)&&said.indexOf("80 ")<said.indexOf("71.7 "),lang+": listed the newest first "+said);
  ok(said.includes("1280x720")&&said.includes("+8.3")&&said.includes("WHOLE TEXT B")&&!said.includes("WHOLE TEXT A")&&/\? (fps|images\/s)/.test(said),lang+": sizes, the gap, the last one whole, an unread one said as unknown "+said);
  R('askNav("a")');
}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
