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
// The saves a session plays on: said in the Multijoueur tab, the first created session's choice, both started again from the solo save.
const clear=()=>{sent.length=0;},J=x=>JSON.stringify(x),E=i=>document.getElementById(i),cmd=c=>sent.find(m=>(m.cmd||m.type)===c);
host({type:"init",settings:{console:"series-s",display:{lang:"fr",dash_intro:"0",engine_run:"vodka",online_server:"203.0.113.10:27025"},overrides:{}},root:"C:\\g",running:false});
host({type:"engine",source:"city-nv",tag:"v1.3.0",warm:false,installed:true,suggest:"city-nv",vodka:{installed:true,tag:"v0.8.1",saves:true},mandy:{installed:true,tag:"v2.2.4"}});
R("if(typeof introEnd==='function')introEnd(true);");
const AT=Date.UTC(2026,11,30,17,0,0),info=(h,g,solo)=>host({type:"online_info",engines:["vodka"],mods:{vodka:0},shared:[],saves:{vodka:{host:{there:!!h,saved:h||0},guest:{there:!!g,saved:g||0},solo}}});
const rows=()=>R("SECS.find(s=>s.id==='multi').rows.map(r=>r.id)"),row=id=>"SECS.find(s=>s.id==='multi').rows.find(r=>r.id==='"+id+"')";
const open=()=>R("sec=SECS.findIndex(s=>s.id==='multi');zone='list';rcur=0;page(true);draw()"),blocks=()=>R("V.blocks.map(b=>b.k+':'+b.ids.length)");
// An older host says nothing of them: nothing shows, nothing is asked.
host({type:"online_info",engines:["vodka"],mods:{vodka:0},shared:[]});open();
ok(!rows().some(i=>/^mu_sv/.test(i))&&!blocks().some(b=>/^saves/.test(b)),"nothing without the host's word: "+J(rows()));
clear();R(row("mu_story2")+".act()");ok(!R("!!ASK")&&cmd("launch")&&!("save" in cmd("launch").online),"started at once: "+J(sent));host({type:"idle"});
// First time, with a solo save: both lines said, not to be chosen; a session created asks what it starts with.
info(0,0,true);open();
ok(rows().includes("mu_svh")&&rows().includes("mu_svg")&&R(row("mu_svh")+".info")===true&&/première session/.test(R(row("mu_svh")+".val()"))&&/Copie/.test(R(row("mu_svg")+".val()")),"the first time: "+R(row("mu_svh")+".val()")+" | "+R(row("mu_svg")+".val()"));
ok(!blocks().some(b=>/^saves/.test(b)),"nothing to choose there yet: "+J(blocks()));
clear();R(row("mu_story4")+".act()");
ok(R("!!ASK")&&E("a-title").textContent==="Première session"&&!cmd("launch"),"asked before the start");
R("askEnd(false)");ok(!cmd("launch"),"back: nothing started");
R(row("mu_story4")+".act()");R("askEnd(true)");let l=cmd("launch")||{};
ok(l.online&&l.online.do==="host"&&l.online.max===4&&l.online.save==="solo"&&l.online.relay==="203.0.113.10:27019"&&l.engine==="vodka","from the solo save: "+J(l));host({type:"idle"});
clear();R(row("mu_free")+".act()");R("askEnd(false,true)");l=cmd("launch")||{};ok(l.online&&l.online.story===false&&l.online.save==="new","a new story: "+J(l.online));host({type:"idle"});
// The home screen's action asks the same; joining asks nothing of it.
clear();R("sec=SECS.findIndex(s=>s.id==='home');zone='rows';");R("xsActs().items.find(i=>i.id==='on_host').act()");ok(R("!!ASK")&&!cmd("launch"),"asked from the home screen too");R("askEnd(false)");
clear();R('onGo("vodka",{do:"join",code:"UDR-4ZK"})');ok(!R("!!ASK")&&cmd("launch"),"a guest is not asked");host({type:"idle"});
// No solo save: nothing to choose from.
info(0,0,false);clear();R('onGo("vodka",{do:"host",story:true,max:2})');ok(!R("!!ASK")&&cmd("launch"),"no solo save, no question");host({type:"idle"});
// Later: it goes on without a question; the lines say from when and start again from the solo save, once confirmed.
info(AT,AT,true);open();
ok(/2026/.test(R(row("mu_svh")+".val()"))&&blocks().includes("saves:2"),"goes on: "+R(row("mu_svh")+".val()")+" "+J(blocks()));
ok(R("V.blocks.find(b=>b.k==='more').down")==="saves","reached from the line above");
clear();R(row("mu_story2")+".act()");ok(!R("!!ASK")&&cmd("launch")&&!("save" in cmd("launch").online),"no question the next times: "+J(sent));host({type:"idle"});
for(const [id,who] of [["mu_svh","host"],["mu_svg","guest"]]){clear();R(row(id)+".act()");ok(R("!!ASK")&&!cmd("session_reset"),who+" asked first");R("askEnd(false)");ok(!cmd("session_reset"),who+" kept");
  R(row(id)+".act()");R("askEnd(true)");ok(cmd("session_reset")&&cmd("session_reset").engine==="vodka"&&cmd("session_reset").who===who,who+" started again: "+J(sent));}
host({type:"session_reset",error:null});ok(/repart/.test(E("status").textContent),"said once done");
host({type:"session_reset",error:"Une session tourne encore avec sa propre sauvegarde : ferme le jeu d'abord."});ok(/ferme le jeu/.test(E("status").textContent),"its error said");
clear();host({type:"running",exe:"vodka.exe",variant:"Vodka"});R(row("mu_svh")+".act()");ok(!R("!!ASK")&&!cmd("session_reset"),"not while the game runs");host({type:"finished",code:0,seconds:10});
// A session's copy put back: told it goes over the solo save.
const cur={containers:[],size:3,modified:AT,print:"x"};
host({type:"saves",there:true,current:cur,backups:[{id:"2026-12-30_18-00-00_vodka_session",made:AT,kind:"session",label:"Vodka",engine:"vodka",size:3}],engines:{larp:{there:true,held:true,...cur},vodka:{there:true,held:true,...cur}}});
clear();R("sections().find(s=>s.id==='saves').rows.find(r=>r.id.endsWith('_session')).set('restore')");
ok(R("!!ASK")&&/remplace ta partie solo de Vodka/.test(E("a-text").textContent),"said before: "+E("a-text").textContent);R("askEnd(false)");ok(!cmd("save_restore"),"kept");
// Every text in the three languages, none left out.
for(const g of ["fr","en","es"]){R("S.display.lang='"+g+"';rebuild()");
  const t=R("['mu_svh','mu_svg'].map(i=>SECS.find(s=>s.id==='multi').rows.find(r=>r.id===i)).map(r=>r.label+r.about+r.val()).join(' ')+['seGrp','seSafe','seAskT','seAskText','seAskSolo','seAskNew','seResetT','seResetHost','seResetGuest','seResetYes','seResetDone','svK_session','seCopyAsk','seFirstNew'].map(k=>T(k,'x')).join(' ')");
  ok(!/\bse[A-Z]\w+|svK_|undefined|\{\d\}/.test(t),g+" texts: "+t);}
console.log(bad.length?bad.join("\n"):"NO PROBLEMS");
