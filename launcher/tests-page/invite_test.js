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
// Discord friends and the online session: invited from the friends' window, asked to let the player in, and a session joined from Discord.
const J=x=>JSON.stringify(x),E=i=>document.getElementById(i),clear=()=>{sent.length=0;},got=t=>sent.filter(m=>(m.cmd||m.type)===t),st=()=>E("status").textContent;
const shown=()=>E("ask").classList._s.has("show"),launch=()=>(got("launch")[0]||{}).online;
let now=1e9;ctx.NOW=()=>now;R("Date.now=()=>NOW()");
host({type:"init",settings:{console:"series-s",display:{online_name:"Moi",lang:"fr",dash_intro:"0",engine_run:"vodka",save_share:"0",discord:"1",online_server:"203.0.113.10:27025"},overrides:{}},root:"C:\\g",running:false});
host({type:"engine",source:"city-nv",tag:"v1.3.0",warm:false,installed:true,suggest:"city-nv",vodka:{installed:true,tag:"v0.8.1",saves:false},mandy:{installed:true,tag:"v2.2.4"}});
R("if(typeof introEnd==='function')introEnd(true);");host({type:"online_info",engines:["vodka"],mods:{vodka:0},shared:["Kerosene"]});
const item=(id,name,o)=>Object.assign({id,name,avatar:null,online:true,playing:true,details:"En jeu",started:null,story:null,achievements:null,achievements_total:null,last_seen:null},o);
const friends=party=>host({type:"friends",state:"ok",items:[item("9","Lou <b>",party?{party}:{}),item("10","Max",{online:false,playing:false})]});
const inv=i=>R("invDo(FR.items["+i+"])"),run=o=>{host({type:"running",exe:"vodka.exe",variant:"Vodka"});host(Object.assign({type:"online",engine:"vodka",active:true,host:true,code:"UDR-4ZK",players:1,max:2,names:[]},o));},over_=m=>host({type:"overlay",mode:m});
const over=()=>host({type:"finished",code:0,seconds:10});
// Nothing to invite to: the friends' window is what it was.
friends();ok(inv(0)===""&&!/finv/.test(R("frBody()")),"no session, no action: "+R("frBody()"));
R("xsFriends()");clear();R("frAct()");ok(!got("friends_invite").length&&!got("friends_ask").length,"A sends nothing without a session");R("xsClose(true)");
// The session runs: A invites who is online, once a minute.
run();ok(inv(0)==="invite"&&inv(1)==="","only who is online can be invited");
ok(/<em class="finv" data-inv="0">Inviter<\/em><\/b>/.test(R("frBody()"))&&!/data-inv="1"/.test(R("frBody()"))&&!/Lou <b>/.test(R("frBody()")),"said on his line: "+R("frBody()"));
R("FRC=0;xsFriends()");ok(E("h-a").textContent==="Inviter","A's name: "+E("h-a").textContent);
clear();R("frAct()");ok(J(got("friends_invite").map(m=>m.id))==='["9"]',"the invitation asked by his id: "+J(sent));
ok(inv(0)===""&&/finv done">Invité/.test(R("frBody()")),"not twice in a row");
host({type:"friends_sent",what:"invite",id:"9",error:null});ok(st()==="Invitation envoyée à Lou <b>.","said sent: "+st());
now+=61000;ok(inv(0)==="invite","again a minute later");R("frAct()");host({type:"friends_sent",what:"invite",id:"9",error:"Discord n'a pas envoyé la demande."});
ok(inv(0)==="invite"&&/pas envoyé/.test(st()),"a refusal said, tried again at once: "+st());R("xsClose(true)");
// From the quick menu: its line opens the launcher on the friends.
over_("guide");ok(R("gItems().some(g=>g.id==='inv')"),"the quick menu's line");clear();R("gItems().find(g=>g.id==='inv').act()");
ok(got("overlay").length===1&&got("overlay")[0].mode==="home","the launcher asked: "+J(sent));over_("home");ok(R("XS.kind")==="friends","on the friends");over_("none");ok(!R("XS.kind"),"closed with it");over_("home");ok(!R("XS.kind"),"not by itself the next time");
// The other ways to it: the Multijoueur page's first line.
R("sec=SECS.findIndex(s=>s.id==='multi');zone='list';rcur=0;rebuild();page(true);draw()");
ok(R("SECS[sec].rows.some(r=>r.id==='mu_inv')")&&R("V.blocks[0].k")==="inv"&&R("V.start")==="inv"&&R("V.blocks[1].up")==="inv","the page's line: "+J(R("V.blocks.map(b=>b.k)")));
R("SECS[sec].rows.find(r=>r.id==='mu_inv').act()");ok(R("XS.kind")==="friends","it opens the friends");R("xsClose(true)");
R("xsChip()");ok(/Inviter un ami/.test(E("xsfchip").innerHTML),"the top bar's chip");
// A full session, a session of no code, the group's server.
host({type:"online",engine:"vodka",active:true,code:"UDR-4ZK",players:2,max:2,names:[]});ok(inv(0)==="","full: nobody invited");
host({type:"online",engine:"vodka",active:true,code:null,players:1,max:0,names:[]});ok(inv(0)===""&&!R("invLive()"),"nothing to join by");
host({type:"online",engine:"vodka",active:true,code:null,server:true,players:1,max:0,names:[]});ok(inv(0)==="invite","the group's server");
// A friend asks to come in: told outside the launcher too, asked, answered by its message.
over_("none");document.hasFocus=()=>false;R("WINFOCUS=false");clear();host({type:"discord_ask",id:"8",from:"9",name:"Lou",request:true});
ok(!shown()&&got("notice").length===1&&/F2/.test(got("notice")[0].text),"told over the game: "+J(sent));over_("guide");ok(shown(),"asked in the quick menu");over_("none");ok(!shown(),"back to the game");over_("home");
ok(shown()&&/Lou veut rejoindre/.test(E("a-text").textContent)&&got("notice").length===1&&!got("friends_answer").length,"asked first: "+J(sent));
R("askEnd(true)");ok(J(got("friends_answer").map(m=>m.id))==='["8"]',"let in: "+J(sent));host({type:"friends_sent",what:"answer",id:"9",error:null});ok(/Lou <b> peut entrer/.test(st()),"said: "+st());
clear();host({type:"discord_ask",id:"81",from:"9",name:"Lou",request:true});R("askEnd(false)");ok(!got("friends_answer").length,"no answers nothing");over_("guide");ok(!shown(),"and it is not put again");over_("none");document.hasFocus=()=>true;
// An invitation while the game runs waits for its end.
clear();host({type:"discord_ask",id:"7",from:"9",name:"Lou",request:false});ok(!shown()&&got("notice").length===1,"held while the game runs");
over();R("invNext()");ok(shown()&&/Lou t'invite/.test(E("a-text").textContent),"asked after it: "+E("a-text").textContent);
ok(!R("SECS.find(s=>s.id==='multi').rows.some(r=>r.id==='mu_inv')")&&inv(0)==="","the session over, nothing to invite to");
R("askEnd(true)");ok(J(got("friends_answer").map(m=>m.id))==='["7"]',"accepted: "+J(sent));
// Its secret: the relay's list is asked, and the session found goes by its card's rule on mods.
const list=(rows,relay)=>host({type:"online_list",relay:relay||"203.0.113.10:27019",ok:true,rows}),ded={dedicated:true,code:"",address:"203.0.113.10:27025",name:"CTA",host:"Dedicated",about:"",players:1,max:8,password:false},
  lou=n=>({dedicated:false,code:"UDR4ZK",address:"",name:"CTA story 2"+n,host:"Lou",about:"",players:1,max:2,password:false}),join=(k,c)=>{now+=20000;clear();host({type:"discord_join",kind:k,code:c||null,name:"Lou"});};
join("code","UDR-4ZK");ok(got("online_list").length===1&&!shown()&&!got("launch").length,"looked for first: "+J(sent));
list([ded,lou(" +1")],"198.51.100.1:27019");ok(!shown(),"another relay's answer is not it");
list([ded,lou(" +1")]);ok(shown()&&E("a-title").textContent==="Il te manque des mods"&&/Kerosene/.test(E("a-text").textContent),"the rule on mods: "+E("a-text").textContent);
R("askEnd(false)");ok(!got("launch").length,"nothing started");
join("code","UDR-4ZK");list([ded,lou("")]);ok(shown()&&!got("launch").length,"asked before joining");R("askEnd(true)");
ok(J(launch())===J({name:launch().name,do:"join",code:launch().code,relay:"203.0.113.10:27019"})&&/^UDR-?4ZK$/.test(launch().code),"joined: "+J(launch()));host({type:"idle"});
// Told twice (Discord's own window and the linked account): asked once.
join("code","UDR-4ZK");host({type:"discord_join",kind:"code",code:"UDR-4ZK"});list([lou("")]);R("askEnd(false)");R("invNext()");ok(!shown()&&!R("INVJ"),"the same one once");
// Not in the list, or no answer: the code alone, the mods said unchecked; No is the choice shown first.
join("code","ABC-DEF");list([ded,lou("")]);ok(shown()&&/ne peut pas vérifier/.test(E("a-text").textContent)&&R("ASK.cur")===0,"said unchecked: "+E("a-text").textContent);R("askEnd(true)");
ok(launch()&&launch().do==="join"&&launch().code==="ABC-DEF","by its code: "+J(launch()));host({type:"idle"});
join("code","ABC-DEF");R("invFound(true)");ok(shown()&&/ne peut pas vérifier/.test(E("a-text").textContent),"a silent relay");R("askEnd(false)");
// The group's server: the one kept, never an address from Discord.
join("server");list([ded]);R("askEnd(true)");ok(launch()&&launch().do==="server"&&launch().address==="203.0.113.10:27025","the server: "+J(launch()));host({type:"idle"});
R("delete S.display.online_server;MUL=null");join("server");ok(!shown()&&/enregistre d'abord son adresse/.test(st()),"none kept: "+st());
R("S.display.online_server='203.0.113.10:27025'");
// Accepted in Discord while the game runs: said, then asked once it is closed.
run();join("code","UDR-4ZK");ok(!shown()&&got("notice").length===1&&/ferme le jeu/.test(st()),"said while in the game: "+st());over();clear();R("invNext()");list([lou("")]);ok(shown(),"asked after it");R("askEnd(false)");
// No engine that has the mod.
host({type:"online_info",engines:[],mods:{},shared:[]});R("rebuild()");join("code","UDR-4ZK");ok(!shown()&&!got("launch").length&&st().length>10,"no engine: "+st());
host({type:"online_info",engines:["vodka"],mods:{vodka:0},shared:["Kerosene"]});
// Withdrawn, and too old.
now+=20000;host({type:"discord_ask",id:"70",from:"9",name:"Lou",request:false});ok(shown(),"asked");host({type:"discord_ask_gone",id:"70"});ok(!shown()&&/plus valable/.test(st()),"withdrawn: "+st());
run();host({type:"discord_ask",id:"71",from:"9",name:"Lou",request:false});now+=601000;over();R("invNext()");ok(!shown()&&!R("INVQ.length"),"ten minutes later it is dropped");
// A friend in a session: said on his line, asked to let the player in.
friends([1,2]);ok(R("frLine(FR.items[0])").endsWith("en session 1/2")&&inv(0)==="ask"&&/Demander à rejoindre/.test(R("frBody()")),"his session: "+R("frLine(FR.items[0])"));
R("FRC=0;xsFriends()");clear();R("frAct()");ok(J(got("friends_ask").map(m=>m.id))==='["9"]',"asked: "+J(sent));host({type:"friends_sent",what:"ask",id:"9",error:null});ok(/attends sa réponse/.test(st()),"said: "+st());
now+=61000;friends([2,2]);ok(inv(0)==="","full");friends(["<b>",2]);ok(!/en session/.test(R("frBody()")),"a size that is none");
console.log(bad.length?bad.join("\n"):"NO PROBLEMS");
