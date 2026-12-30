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
// The player's own session above the Multijoueur page, in each of its states, and Mandy's own online.
const clear=()=>{sent.length=0;},J=x=>JSON.stringify(x),cmd=m=>m.cmd||m.type,E=i=>document.getElementById(i);
const kids=(e,o)=>{o=o||[];(e.children||[]).forEach(c=>{o.push(c);kids(c,o);});return o;};
const page=()=>kids(E("mu-s")),said=()=>page().map(e=>e.textContent).filter(Boolean),has=x=>said().some(t=>x instanceof RegExp?x.test(t):t===x);
const cls=c=>page().filter(e=>e.className.split(" ").includes(c)||e.classList._s.has(c)),blocks=()=>R("V.blocks.map(b=>b.k)");
const relay="203.0.113.10:27019",srv="203.0.113.10:27025";
const init=(lang,mandy)=>{host({type:"init",settings:{console:"series-s",display:{online_name:"Moi",lang,dash_intro:"0",engine_run:"vodka",save_share:"0",online_server:srv},overrides:{}},root:"C:\\g",running:false});
  host({type:"engine",source:"city-nv",tag:"v1.3.0",warm:false,installed:true,suggest:"city-nv",vodka:{installed:true,tag:"v0.8.1",saves:false},mandy});R("if(typeof introEnd==='function')introEnd(true);");
  host({type:"online_info",engines:["vodka"],mods:{vodka:0},shared:[]});};
const open=()=>{R("sec=SECS.findIndex(s=>s.id==='multi');zone='list';rcur=0;page(true);rcur=vStart();draw()");};
const list=rows=>host({type:"online_list",relay,ok:true,rows});
const DED={dedicated:true,code:"",address:srv,name:"CTA",host:"Dedicated",about:"",players:1,max:8,password:false},LOU={dedicated:false,code:"UDR-4ZK",address:"",name:"CTA story 4",host:"Lou",about:"",players:2,max:4,password:false};
const on=o=>host(Object.assign({type:"online",engine:"vodka",live:true,active:false,connecting:false,host:false,code:null,players:0,max:0,story:true,names:[],error:null},o));
const act=id=>R("SECS[sec].rows.find(r=>r.id==='"+id+"').act()"),launched=()=>sent.find(m=>cmd(m)==="launch")||{};
const over=()=>host({type:"finished",code:0,seconds:5});
init("fr",{installed:true,tag:"v2.2.4"});open();list([DED,LOU]);
// No session: nothing of it, everything can be asked.
ok(!has("Ta session")&&!cls("now").length&&!blocks().includes("mine")&&has("Créer la session")&&has("Rejoindre")&&!cls("dis").length,"no session, no card: "+J(said()));
// Created from here: the game starts, then the mod connects, then the session is there.
clear();act("mu_story4");ok(launched().online&&launched().online.do==="host","asked: "+J(sent));
host({type:"running",exe:"vodka.exe",variant:"Vodka"});
ok(has("Ta session")&&has("Le jeu démarre")&&has("Histoire à 4")&&has(/une fois ton personnage en jeu/),"waiting for the game: "+J(said()));
ok(cls("dis").length>=5&&!has("Créer la session")&&has("Connexion en cours")&&!blocks().includes("mine"),"nothing else offered: "+J(blocks()));
on({live:false});ok(has("Le jeu démarre"),"the mod is there, not in the world yet");
on({connecting:true});ok(has("Connexion…")&&has(/la raison s'affiche ici/),"connecting: "+J(said()));
on({active:true,host:true,code:"K7M-9P2",players:1,max:4});
ok(has("En ligne")&&has("Histoire à 4")&&has("Tu l'as créée.")&&has("K7M-9P2")&&has("Toi")&&has("1/4")&&has(/Tu es seul/)&&has("Copier le code"),"created, alone: "+J(said()));
ok(R("V.start")==="mine"&&blocks().includes("mine")&&R("V.blocks.find(b=>b.k==='create').up")==="mine","the page opens on it: "+J(blocks()));
on({active:true,host:true,code:"K7M-9P2",players:2,max:4,names:["Lou"]});ok(has("Lou")&&has("2/4")&&!has(/Tu es seul/),"a friend came: "+J(said()));
// A player whose name is not known yet counts still.
on({active:true,host:true,code:"K7M-9P2",players:3,max:4,names:["Lou"]});ok(has("3/4"),"counted without a name");
// The rest says why it cannot be used, and does nothing.
ok(has(/Tu es déjà dans une session : quitte-la en jeu/)&&has("Déjà en session")&&!has("Rejoindre"),"the reason: "+J(said()));
clear();["mu_story2","mu_free","mu_s1","mu_code"].forEach(act);ok(!sent.length&&/déjà dans une session/.test(E("status").textContent)&&!E("ask").classList._s.has("show"),"nothing sent: "+J(sent));
// The code copied by the launcher.
clear();act("mu_copy");ok(sent.length===1&&cmd(sent[0])==="online_copy"&&sent[0].text==="K7M-9P2","copy asked: "+J(sent));
host({type:"online_copied",ok:true,text:"K7M-9P2"});ok(has("Copié")&&/K7M-9P2 est copié/.test(E("status").textContent),"copied: "+E("status").textContent);
host({type:"online_copied",ok:false,text:"K7M-9P2"});ok(/n'a pas laissé copier/.test(E("status").textContent)&&/K7M-9P2/.test(E("status").textContent),"not copied, the code said");
// The focus stays on its line when the list grows.
R("rcur=SECS[sec].rows.findIndex(r=>r.id==='mu_copy');draw()");on({active:true,host:true,code:"K7M-9P2",players:3,max:4,names:["Lou","Max"]});ok(R("SECS[sec].rows[rcur].id")==="mu_copy","the focus kept");
// What changed while another tab was shown (F1 over the game opens on Jouer) is there on coming back.
R("goTab('home')");on({active:true,host:true,code:"UDR-4ZK",players:1,max:4});R("goTab('multi')");ok(has("UDR-4ZK")&&has("Copier le code")&&R("SECS[sec].rows[rcur].id")==="mu_copy","back on the tab: "+J(said()));
// The mod no longer says anything: the card goes, the game still runs.
host({type:"online",ended:true});ok(!has("Ta session")&&has("Ferme d'abord le jeu"),"forgotten: "+J(said()));
over();ok(has("Créer la session")&&!has("Ferme d'abord le jeu"),"the game over, all back");
// A guest: what it is comes from the relay's title, never from the mod's own `story`.
clear();act("mu_s1");R("askEnd(true)");ok(launched().online&&launched().online.do==="join","joined: "+J(sent));host({type:"running",exe:"vodka.exe",variant:"Vodka"});
ok(has("Code UDR-4ZK")&&has(/Tu entres dans la session/),"waiting to join: "+J(said()));
on({active:true,code:"UDR-4ZK",players:2,max:4,names:["Lou"]});
ok(has("Histoire à 4")&&has("Créée par Lou.")&&has("Tu y es"),"a guest: "+J(said()));
list([DED]);ok(has("Session en ligne")&&!has("Créée par Lou."),"not listed: nothing guessed: "+J(said()));list([DED,LOU]);
// The creator leaves, or removes the guest.
on({error:"Host left or room closed — disconnected cleanly."});
ok(has("Tu n'es plus dans la session")&&has(/Son créateur est parti/)&&has(/Pour réessayer/)&&has("Pas connecté")&&has("Ferme d'abord le jeu"),"left: "+J(said()));over();
// On the group's server: no code, its address to give.
act("mu_s0");R("askEnd(true)");host({type:"running",exe:"vodka.exe",variant:"Vodka"});ok(has("Serveur du groupe"),"the server asked: "+J(said()));
on({active:true,players:3,max:8,names:["Lou","Max"]});ok(has("CTA")&&has("3/8")&&has("Copier l'adresse")&&has(srv)&&has("Tu y es"),"on the server: "+J(said()));
clear();act("mu_copy");ok(sent[0]&&sent[0].text===srv,"its address: "+J(sent));over();
// Every refusal of the mod in plain words, the unknown ones quoted.
[["Room not found / expired — check 6-char code & host",/n'existe plus/],["Room is full",/pleine/],["You were kicked from this lobby by the host.",/exclu/],["You are banned from this room",/banni/],["Incorrect lobby password — check password in Join by Password",/mot de passe/],
  ["UDP port 27019 timed out on 203.0.113.10:27019 (check firewall/N",/Pas de réponse du relais/],["Dedicated server 203.0.113.10:27025 did not respond (UDP timeout)",/serveur du groupe ne répond pas/],["No relay set — paste your friend's IP:Port CODE",/Aucun relais/],
  ["UDP IPv4 bind failed: x",/connexion réseau/],["Something new",/Message de Menyoo Online : Something new/]].forEach(([e,w])=>{
  act("mu_story2");host({type:"running",exe:"vodka.exe",variant:"Vodka"});on({error:e});ok(has("La session n'a pas pu être créée")&&has(w),"error "+e+": "+J(said()));over();});
// A session made from the game's own menu, that the launcher asked nothing of.
R('play("vodka")');host({type:"running",exe:"vodka.exe",variant:"Vodka"});ok(!has("Ta session")&&has("Ferme d'abord le jeu"),"a plain game: no card");
on({active:true,host:true,code:"K7M-9P2",players:1,max:8,story:true});ok(has("Monde libre")&&has("K7M-9P2"),"created in the game: "+J(said()));over();
// Mandy: started from here, its sessions are its own.
ok(has("Jouer en ligne avec Mandy")&&has(/F1/)&&has(/v2\.2\.4/)&&has("Lancer Mandy"),"Mandy's card: "+J(said()));
clear();act("mu_mandy");ok(launched().engine==="mandy"&&!("online" in launched()),"started, nothing asked online: "+J(sent));
host({type:"running",exe:"leonida.exe",variant:"Mandy"});ok(has("En jeu : F1, puis Online")&&!has("Ta session"),"running: "+J(said()));over();
init("fr",{installed:true,tag:"v2.1.2"});open();ok(has(/ne l'a pas encore/)&&has("Mettre Mandy à jour"),"too old: "+J(said()));clear();act("mu_mandy");ok(!sent.some(m=>cmd(m)==="launch")&&R("SECS[sec].tab")==="eng","to the engines");
init("fr",{installed:true,tag:""});open();ok(has(/Il faut Mandy 2\.2\.0/)&&has("Lancer Mandy"),"its version unknown: said");
init("fr",{installed:false,tag:""});open();ok(!has("Jouer en ligne avec Mandy"),"no Mandy, no card");
// Mandy alone, no engine with the mod: the tab is there for it, unless its version has no online.
const tab=()=>R("SECS.some(s=>s.id==='multi')");
init("fr",{installed:true,tag:"v2.2.4"});host({type:"online_info",engines:[]});ok(tab(),"the tab for Mandy alone");open();ok(has("Jouer en ligne avec Mandy")&&J(blocks())===J(["mandy"]),"its card alone: "+J(blocks()));
init("fr",{installed:true,tag:"v2.1.2"});host({type:"online_info",engines:[]});ok(!tab(),"no tab for an older one");
// The other languages have every text.
["en","es"].forEach(l=>{init(l,{installed:true,tag:"v2.2.4"});R("Object.keys(I18N.fr).filter(k=>/^ms[A-Z]/.test(k)&&!I18N."+l+"[k])").forEach(k=>bad.push(l+" lacks "+k));});
console.log(bad.length?bad.join("\n"):"NO PROBLEMS");
