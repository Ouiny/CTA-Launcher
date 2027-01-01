// Our test menu in the Mods page: listed before it is anywhere, named and explained in the three languages, turned on by its id.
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
const NAMES={fr:"Menu de test CTA",en:"CTA test menu",es:"Menú de prueba CTA"};
for(const lang of ["fr","en","es"]){
  host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});
  host({type:"engine",installed:true,source:"city",tag:"v1.4",city:true,warm:true,vodka:{installed:true,tag:"v0.8.1",saves:false}});
  const M=(state,engines)=>({type:"modsx_list",running:false,conflicts:[],mods:[{id:"cta-trainer",name:"Menu de test CTA",kind:"menu",known:true,switchable:true,state,keys:["F12","L3+R3"],engines,conflicts:[]}],achievements:{}});
  host(M("off",{}));
  ok(R('xmName("cta-trainer")')===NAMES[lang],lang+": its name");
  const fresh=R('xmSub(xmGet("cta-trainer"))[0]');
  ok(fresh===R('T("xmTrainerNew")')&&/F12/.test(fresh)&&/L3\+R3/.test(fresh),lang+": said not put yet, with its keys");
  sent.length=0;R('xmToggle("cta-trainer")');
  ok(sent.some(m=>m.cmd==="modsx_set"&&m.id==="cta-trainer"&&m.on===true),lang+": turned on by its id");
  host({type:"modsx_done",report:{id:"cta-trainer",on:true,failed:[]},error:null});
  host(M("on",{vodka:{on:true,files:[{path:"vodka\\mods\\cta-trainer.asi",on:true,size:1}]}}));
  const there=R('xmSub(xmGet("cta-trainer"))[0]');
  ok(there===R('T("xmTrainerL")')&&there!==fresh,lang+": said as it is once there");
  sent.length=0;R('xmToggle("cta-trainer")');
  ok(sent.some(m=>m.cmd==="modsx_set"&&m.id==="cta-trainer"&&m.on===false),lang+": turned off the same way");
  host({type:"modsx_done",report:{id:"cta-trainer",on:false,failed:[]},error:null});
}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
