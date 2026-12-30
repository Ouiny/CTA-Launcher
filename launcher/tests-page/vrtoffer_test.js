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
// Vodka's files for the card: offered in one question after an import, then taken one after the other; once before a game.
const item=(id,label,needed,state,size)=>({id,label,needed,state,source:"github.com/NVIDIA/DLSS",signed:true,size});
const lack=()=>[item("DLSS","NVIDIA DLSS",true,"none",58956912),item("Streamline","NVIDIA Streamline",true,"none",276016170),item("XeSS","Intel XeSS",false,"none",1000),item("SDL3","SDL3",false,"here",null)];
const asked=()=>R("!!ASK"),E=i=>document.getElementById(i),gets=()=>sent.filter(m=>m.cmd==="vodka_runtime_get").map(m=>m.id).join();
host({type:"init",settings:{console:"series-s",display:{lang:"fr",dash_intro:"0",engine_run:"vodka"},overrides:{}},root:"C:\\g",running:false});
ok(sent.some(m=>m.cmd==="vodka_runtimes"),"the files are asked for at the start");
host({type:"engine",source:"city-nv",tag:"v1.3.0",warm:false,installed:true,suggest:"city-nv",vodka:{installed:true,tag:"v0.8.1",saves:false}});
R("if(typeof introEnd==='function')introEnd(true);");
// At the start nothing is asked by itself.
host({type:"vodka_runtimes",items:lack()});
ok(!asked(),"no question at the start");
// After an import of Vodka: one question naming what the card needs, its size, and Download first.
clear();host({type:"engine_imported",engine:"vodka",tag:"v0.8.1",brought:[]});
ok(sent.some(m=>m.cmd==="vodka_runtimes"),"the files are looked at again after an import");
R("if(ASK)askEnd(false);");host({type:"vodka_runtimes",items:lack()});
ok(asked(),"asked after the import");
{const t=E("a-text").textContent;ok(/NVIDIA DLSS, NVIDIA Streamline/.test(t)&&!/XeSS/.test(t)&&/319 Mo/.test(t),"what is asked: "+t);ok(E("a-yes").textContent==="Télécharger"&&R("ASK.cur")===0,"Download, chosen first");}
// Yes: the first is taken, the second once the first is done, nothing after.
clear();R("askEnd(true)");ok(gets()==="DLSS"&&R("VRTBUSY")==="DLSS","first: "+gets());
{const l=lack();l[0].state="here";host({type:"vodka_runtime_done",id:"DLSS"});host({type:"vodka_runtimes",items:l});ok(gets()==="DLSS,Streamline","then: "+gets());
 l[1].state="here";host({type:"vodka_runtime_done",id:"Streamline"});host({type:"vodka_runtimes",items:l});ok(gets()==="DLSS,Streamline"&&!asked()&&R("VRTBUSY")==="","done: "+gets());}
// A download that fails stops the rest.
R("VRTSAID=false;VRTWANT=true;");host({type:"vodka_runtimes",items:lack()});clear();R("askEnd(true)");
host({type:"vodka_runtime_done",id:"DLSS",error:"Fichier téléchargé différent"});host({type:"vodka_runtimes",items:lack()});ok(gets()==="DLSS"&&R("VRTQ.length")===0,"a failure stops: "+gets());
// Before a game on Vodka: asked once; "play without" starts the game; not asked again.
R("VRTSAID=false;");clear();R("play()");ok(asked()&&!sent.some(m=>m.cmd==="launch"),"asked before the game");
ok(E("a-no").textContent==="Jouer sans","play without: "+E("a-no").textContent);
R("askEnd(false,true)");ok(sent.some(m=>m.cmd==="launch"),"the game starts without them");
R("RUN=false;");clear();R("play()");ok(!asked()&&sent.some(m=>m.cmd==="launch"),"not asked twice");
// Nothing lacking, or another engine: no question.
R("RUN=false;VRTSAID=false;");host({type:"vodka_runtimes",items:lack().map(x=>Object.assign(x,{state:"here"}))});clear();R("play()");ok(!asked()&&sent.some(m=>m.cmd==="launch"),"nothing lacking");
R("RUN=false;VRTSAID=false;S.display.engine_run='larp';");host({type:"vodka_runtimes",items:lack()});clear();R("play()");ok(!asked(),"Larp chosen");
console.log(bad.length?bad.join("\n"):"NO PROBLEMS");
