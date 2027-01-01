// EngineHook's own mods in the Mods page: its two folders under its name, a data mod said as one and switched by its id, the unreadable list said.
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
  host({type:"engine",installed:true,source:"city",tag:"v1.4",city:true,warm:true,enginehook:{installed:true,tag:"3.3",variant:"amd"}});
  host({type:"mods",items:[],others:{enginehook:[]}});
  const rows=R('sections().find(s=>s.id==="mods").rows.map(r=>r.id)');
  ok(rows.includes("hmods")&&rows.includes("hdata")&&!rows.includes("bmods"),lang+": its two folders, not another engine's "+JSON.stringify(rows));
  ok(["modsHook","hmods","hmodsAbout","hdata","hdataAbout","xmDataL"].every(k=>R('T("'+k+'")')!==k),lang+": its words");
  sent.length=0;R('sections().find(s=>s.id==="mods").rows.find(r=>r.id==="hdata").act()');
  ok(sent.some(m=>m.cmd==="open"&&/enginehook\\data\\mods$/.test(m.path)),lang+": the data mods folder opened "+JSON.stringify(sent));
  host({type:"modsx_list",running:false,conflicts:[],achievements:{},mods:[{id:"data:my-pack",name:"My Pack",kind:"unknown",known:false,switchable:true,state:"off",keys:[],
    engines:{enginehook:{on:false,files:[{path:"enginehook\\data\\mods\\My Pack",on:false,size:4}]}},conflicts:[]}]});
  ok(R('xmSub(xmGet("data:my-pack"))[0]')===R('T("xmDataL")'),lang+": said as a data mod");
  sent.length=0;R('xmToggle("data:my-pack")');
  ok(sent.some(m=>m.cmd==="modsx_set"&&m.id==="data:my-pack"&&m.on===true),lang+": switched by its id");
  host({type:"modsx_done",report:{id:"data:my-pack",on:true,failed:[]},error:null});
  const said=R('said("load_order.json illisible : rien n\'a été changé.")');
  ok(lang==="fr"||!/illisible/.test(said),lang+": the unreadable list said in its language: "+said);
}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
