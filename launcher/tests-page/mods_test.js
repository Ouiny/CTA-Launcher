// The Mods section of the settings: the rows from the host's list, a press asks the host to put a mod aside or back, not while the game runs.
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
  ok(sent.some(m=>m.cmd==="mods"||m.type==="mods"),lang+" asks for the mods at the start: "+JSON.stringify(sent.slice(0,3)));
  host({type:"engine",installed:true,source:"city-amd-cta",tag:"city-1.3.0-3",city:true,warm:true});
  host({type:"mods",items:[["Trainer.asi",true],["old.dll",false]]});
  const sec=()=>R(`sections().find(s=>s.id==="mods")`);
  ok(!!sec(),lang+" section there");
  const rows=R(`sections().find(s=>s.id==="mods").rows.map(r=>[r.id,typeof r.label==="function"?r.label():r.label,r.val()])`);
  ok(rows.length===4&&rows[1][0]==="mod:Trainer.asi"&&rows[2][0]==="mod:old.dll",lang+" rows "+JSON.stringify(rows));
  ok(rows.every(r=>r[1]&&!/^(secMods|mod|mods)[A-Z]/.test(r[1])&&!/^mods?[A-Z]/.test(r[2])),lang+" texts "+JSON.stringify(rows));
  ok(rows[1][2]!==rows[2][2],lang+" on and off read differently");
  ok(/1/.test(rows[3][2])&&/2/.test(rows[3][2]),lang+" count "+rows[3][2]);
  sent.length=0;R(`sections().find(s=>s.id==="mods").rows[1].act()`);
  ok(sent.some(m=>JSON.stringify(m).includes("mod_toggle")&&JSON.stringify(m).includes("Trainer.asi")),lang+" toggle sent "+JSON.stringify(sent));
  sent.length=0;R(`sections().find(s=>s.id==="mods").rows[3].act()`);ok(JSON.stringify(sent).includes('"mods"'),lang+" folder opened "+JSON.stringify(sent));
  R(`sections().find(s=>s.id==="mods").rows[0].set("off")`);ok(R(`S.display.larp_mods`)==="off",lang+" without mods kept");
  host({type:"running"});sent.length=0;R(`sections().find(s=>s.id==="mods").rows[1].act()`);
  ok(!JSON.stringify(sent).includes("mod_toggle"),lang+" nothing sent while the game runs");
  ok(ids["status"].textContent.length>5&&!/modsRun/.test(ids["status"].textContent),lang+" told why: "+ids["status"].textContent);
  host({type:"finished",code:0,seconds:100});
  host({type:"engine",installed:false});ok(!sec(),lang+" no section without an engine");}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
