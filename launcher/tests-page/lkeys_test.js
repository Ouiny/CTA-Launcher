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
// The launcher's keys over the game: F1 and F4 everywhere but over Mandy (its own menu and trainer), where they are F9 and F11.
const E=i=>document.getElementById(i);
host({type:"init",settings:{console:"series-s",display:{lang:"fr",dash_intro:"0",engine_run:"vodka"},overrides:{}},root:"C:\\g",running:false});
host({type:"engine",source:"city-nv",tag:"v1.3.0",warm:false,installed:true,suggest:"city-nv",vodka:{installed:true,tag:"v0.8.1",saves:false},mandy:{installed:true,tag:"v2.2.4"}});
R("if(typeof introEnd==='function')introEnd(true);");
ok(/\(F1, F2,/.test(R('T("mPauseAbout")'))&&/F4/.test(R('T("shotKeyAbout")'))&&R("LK().m")==="F1","Vodka chosen: F1 and F4");
// Mandy chosen: the texts say F9 and F11; Mandy's own texts keep its F1 and F4.
R('S.display.engine_run="mandy"');
ok(R("LK().m")==="F9"&&R("LK().s")==="F11","Mandy chosen: "+R("LK().m"));
ok(/\(F9, F2,/.test(R('T("mPauseAbout")'))&&/F11/.test(R('T("shotKeyAbout")'))&&!/F4/.test(R('T("shotKeyAbout")')),"its texts: "+R('T("mPauseAbout")'));
ok(/F9/.test(R('T("trKeysX")'))&&/F2/.test(R('T("trKeysX")'))&&/F11/.test(R('T("vShotEmpty")')),"the tour and the captures");
ok(/\(F1\)/.test(R('T("mandyAbout")')),"Mandy's own menu stays F1");
// A game that runs says its keys: they win over the engine chosen.
host({type:"running",exe:"leonida.exe",variant:"Mandy",keys:["F9","F2","F11"]});
R('S.display.engine_run="vodka"');R("draw()");
ok(R("LK().m")==="F9"&&E("h-f1").textContent==="F9","a Mandy game runs: "+E("h-f1").textContent);
host({type:"ingame",taken:["F9"]});ok(document.body.classList._s.has("nof1"),"F9 held by another program");
host({type:"finished",code:0,seconds:100});
host({type:"running",exe:"vodka.exe",variant:"Vodka"});R("draw()");
ok(R("LK().m")==="F1"&&E("h-f1").textContent==="F1"&&!document.body.classList._s.has("nof1"),"a Vodka game runs: F1");
// An online session: the game is not held, said once, and held again when the session is over.
ok(R("heldStill()"),"held by default");
host({type:"ingame",online:true});
ok(!R("heldStill()")&&/Session en ligne/.test(E("status").textContent),"online: "+E("status").textContent);
host({type:"ingame",online:false});ok(R("heldStill()"),"held again after the session");
host({type:"ingame",online:true});host({type:"finished",code:0,seconds:100});host({type:"running",exe:"vodka.exe",variant:"Vodka"});
ok(R("heldStill()"),"a new game starts held");
// DriveHUD on Mandy: the Mods page says it keeps Mandy from online sessions.
{const m={id:"drivehud",name:"Evail's DriveHUD",kind:"experience",engines:{mandy:{on:true}},conflicts:[{kind:"online",engine:"mandy",ids:["drivehud"]}]};
 const sub=R("xmSub("+J(m)+")");ok(/sessions en ligne de Mandy/.test(sub[0])&&sub[1]==="warn","DriveHUD: "+J(sub));}
console.log(bad.length?bad.join("\n"):"NO PROBLEMS");
