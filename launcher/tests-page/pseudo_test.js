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
// The name the others see: the player's own before Discord's, asked before a first session when there is neither.
const clear=()=>{sent.length=0;},J=x=>JSON.stringify(x),E=i=>document.getElementById(i),cmd=c=>sent.find(m=>m.cmd===c);
const shown=()=>E("a-pw").textContent,type=t=>[...t].forEach(k=>key("",0,k));
const row=id=>"SECS.find(s=>s.id==='multi').rows.find(r=>r.id==='"+id+"')",act=id=>R(row(id)+".act()"),val=()=>R(row("mu_name")+".val()");
host({type:"init",settings:{console:"series-s",display:{lang:"fr",dash_intro:"0",engine_run:"vodka",save_share:"0",online_server:"203.0.113.10:27025"},overrides:{}},root:"C:\\g",running:false});
host({type:"engine",source:"city-nv",tag:"v1.3.0",warm:false,installed:true,suggest:"city-nv",vodka:{installed:true,tag:"v0.8.1",saves:false}});
R("if(typeof introEnd==='function')introEnd(true);");
host({type:"online_info",engines:["vodka"],mods:{vodka:0},shared:[]});host({type:"online_pw",set:false,done:false,error:null});
R("sec=SECS.findIndex(s=>s.id==='multi');zone='list';rcur=0;page(true);draw()");
ok(val()==="À choisir"&&R("onName()")==="","none: "+val());
// A session asked without a name: the name first, nothing started.
clear();act("mu_story2");ok(R("!!(ASK&&ASK.pw&&ASK.pw.plain)")&&E("a-title").textContent==="Ton pseudo"&&!cmd("launch"),"asked before the session");
type("Lou é");ok(shown()==="Lou é▏","typed as it is: "+shown());
type("x".repeat(30));ok(R("[...ASK.pw.v].length")===24,"24 characters at most: "+R("ASK.pw.v"));
for(let i=0;i<19;i++)key("Backspace",8,"Backspace");ok(R("ASK.pw.v")==="Lou é","erased: "+R("ASK.pw.v"));
R("askEnd(true)");const l=cmd("launch")||{};
ok(R("S.display.online_name")==="Lou é"&&!!cmd("save")&&l.online&&l.online.name==="Lou é"&&l.online.do==="host","kept, then the session with it: "+J(l.online));
host({type:"idle"});ok(val()==="Lou é","on its line: "+val());
// Before Discord's name; changed from its line; an empty one is not taken.
R("DSC={status:'on',user:'DiscordName'}");ok(R("onName()")==="Lou é","the player's own first");
clear();act("mu_name");ok(R("ASK.pw.v")==="Lou é","its line opens it with the name");for(let i=0;i<5;i++)key("Backspace",8,"Backspace");
R("askEnd(true)");ok(R("S.display.online_name")==="Lou é"&&!cmd("save"),"an empty name changes nothing");
R("if(ASK)askEnd(false)");R("S.display.online_name=''");ok(R("onName()")==="DiscordName","then Discord's");
clear();act("mu_story2");ok(!R("!!(ASK&&ASK.pw)"),"not asked with Discord's name");
console.log(bad.length?bad.join("\n"):"NO PROBLEMS");
