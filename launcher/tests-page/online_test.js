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
// Playing together: the home screen's actions on an engine that has Menyoo Online, and what a start then carries.
const last=()=>sent[sent.length-1]||{},clear=()=>{sent.length=0;},J=x=>JSON.stringify(x);
const E=i=>document.getElementById(i);
host({type:"init",settings:{console:"series-s",display:{online_name:"Moi",lang:"fr",dash_intro:"0",engine_run:"vodka",save_share:"0"},overrides:{}},root:"C:\\g",running:false});
host({type:"engine",source:"city-nv",tag:"v1.3.0",warm:false,installed:true,suggest:"city-nv",vodka:{installed:true,tag:"v0.8.1",saves:false},mandy:{installed:true,tag:"v2.2.4"}});
R("if(typeof introEnd==='function')introEnd(true);");
ok(sent.some(m=>(m.cmd||m.type)==="online_info"),"asked at the start which engines have the mod: "+J(sent.map(m=>m.cmd||m.type)));
const acts=()=>{R("sec=SECS.findIndex(s=>s.id==='home');zone='rows';");const a=R("xsActs()");return a?a.items.map(i=>i.id):[];};
ok(!acts().some(i=>i.startsWith("on_")),"no mod, no action: "+J(acts()));
host({type:"online_info",engines:["vodka"]});
ok(["on_host","on_host4","on_free","on_join"].every(i=>acts().includes(i))&&!acts().includes("on_server"),"the actions: "+J(acts()));
R('S.display.engine_run="mandy"');ok(!acts().some(i=>i.startsWith("on_")),"none on Mandy");R('S.display.engine_run="vodka"');
const act=id=>{R("sec=SECS.findIndex(s=>s.id==='home');zone='rows';");R("xsActs().items.find(i=>i.id==='"+id+"').act()");};
clear();act("on_host");
let l=sent.find(m=>m.cmd==="launch"||m.type==="launch")||{};
ok(l.online&&l.online.do==="host"&&l.online.story===true&&l.online.max===2&&l.engine==="vodka","host asked: "+J(sent));
host({type:"idle"});
// The Play button afterwards asks nothing online.
clear();R('play("vodka")');l=sent.find(m=>m.cmd==="launch"||m.type==="launch")||{};
ok(l.engine==="vodka"&&!("online" in l),"a plain start: "+J(l));host({type:"idle"});
// Joining: the clipboard is asked, a code is confirmed, the start carries it.
clear();act("on_join");ok(sent.some(m=>(m.cmd||m.type)==="online_clip"&&m.for==="vodka"),"the clipboard asked: "+J(sent));
host({type:"online_clip",for:"vodka",kind:null,value:null});ok(/Copie d'abord/.test(E("status").textContent),"nothing copied: "+E("status").textContent);
clear();host({type:"online_clip",for:"vodka",kind:"code",value:"UDR-4ZK"});ok(E("ask").classList._s.has("show")&&/UDR-4ZK/.test(E("a-text").textContent),"asked before joining");
R("askEnd(true)");l=sent.find(m=>m.cmd==="launch"||m.type==="launch")||{};
ok(l.online&&l.online.do==="join"&&l.online.code==="UDR-4ZK","join asked: "+J(sent));host({type:"idle"});
// A server's address copied: kept, then offered as the first action.
clear();host({type:"online_clip",for:"vodka",kind:"server",value:"203.0.113.10:27025"});R("askEnd(true)");
l=sent.find(m=>m.cmd==="launch"||m.type==="launch")||{};
ok(l.online&&l.online.do==="server"&&l.online.address==="203.0.113.10:27025"&&R("S.display.online_server")==="203.0.113.10:27025"&&sent.some(m=>(m.cmd||m.type)==="save"),"server kept and joined: "+J(sent));
host({type:"idle"});ok(acts().includes("on_server"),"the server's action");
// With a group's server kept, hosting and joining by code go through its relay; joining the server itself does not.
clear();act("on_host");l=sent.find(m=>m.cmd==="launch"||m.type==="launch")||{};
ok(l.online&&l.online.relay==="203.0.113.10:27019","hosting through the relay: "+J(l.online));host({type:"idle"});
clear();act("on_server");l=sent.find(m=>m.cmd==="launch"||m.type==="launch")||{};
ok(l.online&&l.online.do==="server"&&!("relay" in l.online),"the server, no relay: "+J(l.online));host({type:"idle"});
// In the game: what the session says.
host({type:"running",exe:"vodka.exe",variant:"Vodka"});
host({type:"online",engine:"vodka",active:true,host:true,code:"UDR-4ZK",players:2,names:["Lou"]});
ok(/UDR-4ZK/.test(E("status").textContent)&&/Lou/.test(E("status").textContent)&&/2/.test(E("status").textContent),"the session said: "+E("status").textContent);
host({type:"online",engine:"vodka",active:false,error:"Room not found"});ok(/n'existe plus/.test(E("status").textContent),"its error said plainly: "+E("status").textContent);
// The Multijoueur tab: the group's sessions as its relay lists them.
host({type:"finished",code:0,seconds:10});
ok(R("TABS").includes("multi")&&R("SECS.some(s=>s.id==='multi'&&s.tab==='multi')"),"the tab is there");
const mu=()=>R("SECS.find(s=>s.id==='multi').rows.map(r=>r.id)");
clear();R("sec=SECS.findIndex(s=>s.id==='multi');zone='list';rcur=0;MUAT=0;draw()");
ok(sent.some(m=>(m.cmd||m.type)==="online_list"&&m.relay==="203.0.113.10:27019"),"the list asked on opening: "+J(sent));
ok(["mu_story2","mu_story4","mu_free","mu_none","mu_code"].every(i=>mu().includes(i)),"its lines before an answer: "+J(mu()));
host({type:"online_list",relay:"203.0.113.10:27019",ok:true,rows:[{dedicated:true,code:"",address:"203.0.113.10:27025",name:"CTA",host:"Dedicated",about:"le groupe",players:1,max:8,password:false},
  {dedicated:false,code:"UDR-4ZK",address:"",name:"CTA story 2",host:"Lou",about:"",players:1,max:2,password:false}]});
ok(mu().includes("mu_s0")&&mu().includes("mu_s1")&&!mu().includes("mu_none"),"two sessions listed: "+J(mu()));
const row=id=>"SECS.find(s=>s.id==='multi').rows.find(r=>r.id==='"+id+"')";
ok(/Serveur permanent · 1\/8/.test(R(row("mu_s0")+".val()"))&&/Histoire à 2 · 1\/2/.test(R(row("mu_s1")+".val()"))&&/Lou/.test(R(row("mu_s1")+".label")),"what they say: "+R(row("mu_s1")+".val()"));
// The page drawn: three cards to create, one card per session, the players as pips.
R("page(true);draw()");
ok(R("VISTABS").includes("multi")&&R("V.id")==="multi"&&J(R("V.blocks.map(b=>[b.k,b.ids.length])"))===J([["create",3],["list",2],["more",3],["mandy",1]]),"the page's blocks: "+J(R("V.blocks.map(b=>[b.k,b.ids.length])")));
ok(R("ROWEL.filter(d=>d&&d._mu).length")===6&&R("V.start")==="list","five cards and Mandy's, the sessions first");
clear();R(row("mu_s1")+".act()");ok(E("ask").classList._s.has("show"),"asked before joining a session");R("askEnd(true)");
l=sent.find(m=>m.cmd==="launch"||m.type==="launch")||{};
ok(l.online&&l.online.do==="join"&&l.online.code==="UDR-4ZK"&&l.online.relay==="203.0.113.10:27019","the session joined through the relay: "+J(l.online));host({type:"idle"});
clear();R(row("mu_s0")+".act()");R("askEnd(true)");l=sent.find(m=>m.cmd==="launch"||m.type==="launch")||{};
ok(l.online&&l.online.do==="server"&&l.online.address==="203.0.113.10:27025","the permanent server joined: "+J(l.online));host({type:"idle"});
clear();R(row("mu_story4")+".act()");l=sent.find(m=>m.cmd==="launch"||m.type==="launch")||{};
ok(l.online&&l.online.do==="host"&&l.online.max===4&&l.online.relay,"a session created from the tab: "+J(l.online));host({type:"idle"});
host({type:"online_list",relay:"203.0.113.10:27019",ok:false,error:"x",rows:[]});
ok(mu().includes("mu_none")&&/ne répond pas/.test(R(row("mu_none")+".label")),"a relay that does not answer is said");
host({type:"online_list",relay:"198.51.100.1:27019",ok:true,rows:[{dedicated:true,address:"198.51.100.1:27025",name:"x",players:0,max:8}]});
ok(mu().includes("mu_none"),"another relay's answer is not shown");
// While a game runs the list is still asked: a session just hosted shows when the player comes back to the launcher.
host({type:"running",exe:"vodka.exe",variant:"Vodka"});clear();R("MUAT=0;draw()");
ok(sent.some(m=>(m.cmd||m.type)==="online_list"),"asked while a game runs: "+J(sent));host({type:"finished",code:0,seconds:10});
// Without a group's server: how to keep one, and keeping it starts nothing.
R("delete S.display.online_server;MUL=null;rebuild()");ok(J(mu())===J(["mu_nosrv","mu_set","mu_mandy"]),"no server kept: "+J(mu()));
clear();R(row("mu_set")+".act()");host({type:"online_clip",for:"vodka",kind:"server",value:"203.0.113.10:27025"});
ok(R("S.display.online_server")==="203.0.113.10:27025"&&!sent.some(m=>(m.cmd||m.type)==="launch")&&sent.some(m=>(m.cmd||m.type)==="online_list"),"kept from the tab, nothing started: "+J(sent));
// The mods of a session's creator: a guest must have those that change the game (the owner's rule).
const NAMES=["Kerosene","Palmline","VISE Menu","BogdyMenu","Homestead","Modmee Character Editor","No Honor","Vicky Love","Mandy Love","Vicky Love / Mandy Love"];
host({type:"online_info",engines:["vodka"],mods:{vodka:0},shared:NAMES});
host({type:"online_list",relay:"203.0.113.10:27019",ok:true,rows:[{dedicated:true,code:"",address:"203.0.113.10:27025",name:"CTA",host:"Dedicated",about:"",players:1,max:8,password:false},
  {dedicated:false,code:"UDR4ZK",address:"",name:"CTA story 2 +8011",host:"Lou",about:"",players:1,max:2,password:false}]});
ok(/Histoire à 2 · 1\/2/.test(R(row("mu_s1")+".val()")),"the title read with its mods: "+R(row("mu_s1")+".val()"));
ok(J(R('muNeed(MUL.rows[1],"vodka")'))===J({need:["Kerosene","Homestead"],miss:["Kerosene","Homestead"],others:true}),"what it asks: "+J(R('muNeed(MUL.rows[1],"vodka")')));
ok(J(R('muNeed(MUL.rows[0],"vodka")'))===J({need:[],miss:[],others:false}),"the permanent server asks nothing");
clear();R(row("mu_s1")+".act()");ok(E("ask").classList._s.has("show")&&E("a-title").textContent==="Il te manque des mods"&&/Kerosene, Homestead/.test(E("a-text").textContent),"told what is missing: "+E("a-text").textContent);
R("askEnd(true)");ok(!sent.some(m=>(m.cmd||m.type)==="launch")&&R("SECS[sec].tab")==="mods","nothing starts, the Mods tab opens: "+J(sent)+" "+R("SECS[sec].tab"));
// Its code copied goes by the same rule.
R("sec=SECS.findIndex(s=>s.id==='multi')");clear();host({type:"online_clip",for:"vodka",kind:"code",value:"UDR-4ZK"});
ok(E("a-title").textContent==="Il te manque des mods","the same from its code");R("askEnd(false)");ok(!sent.some(m=>(m.cmd||m.type)==="launch"),"nothing started");
// With them, the guest goes in; the mods nobody knows are only told.
host({type:"online_info",engines:["vodka"],mods:{vodka:0x13},shared:NAMES});
clear();R(row("mu_s1")+".act()");ok(E("a-title").textContent!=="Il te manque des mods"&&/Avec : Kerosene, Homestead/.test(E("a-text").textContent)&&/ne connaît pas/.test(E("a-text").textContent),"asked with what it has: "+E("a-text").textContent);
R("askEnd(true)");l=sent.find(m=>m.cmd==="launch"||m.type==="launch")||{};ok(l.online&&l.online.do==="join"&&l.online.code==="UDR4ZK","joined: "+J(l.online));
host({type:"finished",code:0,seconds:10});
console.log(bad.length?bad.join("\n"):"NO PROBLEMS");
