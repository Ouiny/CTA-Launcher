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
// Menyoo Online from the Multijoueur page: not there, turned off, the author's build, an unknown one, ours.
const clear=()=>{sent.length=0;},J=x=>JSON.stringify(x),cmd=m=>m.cmd||m.type,E=i=>document.getElementById(i);
const kids=(e,o)=>{o=o||[];(e.children||[]).forEach(c=>{o.push(c);kids(c,o);});return o;};
const page=()=>kids(E("mu-s")),said=()=>page().map(e=>e.textContent).filter(Boolean),has=x=>said().some(t=>x instanceof RegExp?x.test(t):t===x);
const dis=()=>page().filter(e=>e.classList._s.has("dis")).length,blocks=()=>R("V.blocks.map(b=>b.k)"),rows=()=>R("SECS[sec].rows.map(r=>r.id)");
const act=id=>R("SECS[sec].rows.find(r=>r.id==='"+id+"').act()"),tab=()=>R("SECS.some(s=>s.id==='multi')"),asked=c=>sent.filter(m=>cmd(m)===c);
const SIZES=[3737439],info=(engines,here,builds)=>host({type:"online_info",engines,mods:{},shared:[],menyoo:{here,builds,sizes:SIZES}});
const b=(build,o)=>Object.assign({build,on:true,own:true},o);
const init=(lang,run,srv)=>{host({type:"init",settings:{console:"series-s",display:{online_name:"Moi",lang,dash_intro:"0",engine_run:run,save_share:"0",online_server:srv===undefined?"203.0.113.10:27025":srv},overrides:{}},root:"C:\\g",running:false});
  host({type:"engine",source:"city-nv",tag:"v1.3.0",warm:false,installed:true,suggest:"city-nv",vodka:{installed:true,tag:"v0.8.1",saves:false},mandy:{installed:false,tag:""}});R("if(typeof introEnd==='function')introEnd(true);");};
const open=()=>R("sec=SECS.findIndex(s=>s.id==='multi');zone='list';rcur=0;page(true);rcur=vStart();draw()");
const yes=()=>R("askEnd(true)"),shown=()=>E("ask").classList._s.has("show"),HERE=["larp","vodka"];
const step=(s,done,total,o)=>host(Object.assign({type:"reco_step",id:"menyoo-online",step:s,what:"Menyoo Online",done,total,engine:null},o));
const done=(op,E,error)=>host({type:"reco_done",id:"menyoo-online",op,report:error?null:{version:"v",engines:E},error:error||null});
// No engine that takes it: no tab. One: the tab, though none has the mod.
init("fr","vodka");info([],[],{});ok(!tab(),"no engine, no tab");
info([],HERE,{});ok(tab(),"the tab without the mod");open();
ok(has("Installer Menyoo Online sur Vodka")&&has(/joeplenty · licence MIT/)&&has(/sa propre version du mod \(4 Mo\)/)&&has(/succès ne comptent pas/)&&has("Installer"),"the card: "+J(said()));
ok(J(rows())===J(["my_go"])&&J(blocks())===J(["my"])&&R("V.start")==="my"&&!has("Créer la session"),"nothing else: "+J([rows(),blocks()]));
// Asked, then under way, on its own button.
clear();act("my_go");ok(shown()&&/Vodka/.test(E("a-title").textContent)&&!asked("reco_install").length,"asked first");yes();
ok(J(asked("reco_install").map(m=>[m.id,m.engines,m.adopt]))===J([["menyoo-online",["vodka"],null]]),"install sent: "+J(sent));
step("download",3000000,11610619);ok(has("Menyoo Online : téléchargement 25 %"),"progress: "+J(said()));step("copy",0,1,{engine:"vodka"});ok(has("Copie sur Vodka…"),"copy: "+J(said()));
R('play("vodka")');ok(!asked("launch").length,"no start meanwhile");
clear();act("my_go");ok(asked("reco_stop").length===1,"given up: "+J(sent));
done("install",{},"Téléchargement annulé : rien n'a été installé.");ok(has(/Téléchargement annulé/)&&has("Installer"),"the reason on the card: "+J(said()));
clear();act("my_go");yes();ok(!has(/annulé/),"forgotten at the next try");clear();done("install",{vodka:{ok:false,code:"twice",error:"Menyoo est déjà là sous un autre nom, retire-le d'abord : vodka\\bin\\dxgi.dll",cut:[],kept:[]}});
ok(has(/Vodka : Menyoo est déjà là sous un autre nom.*dxgi/)&&asked("online_info").length===1,"refused for that engine: "+J(said()));
// Installed: everything as before.
clear();act("my_go");yes();done("install",{vodka:{ok:true,cut:[],kept:[]}});ok(/Menyoo Online/.test(E("status").textContent),"done said: "+E("status").textContent);
info(["vodka"],HERE,{vodka:b("ours")});ok(!rows().includes("my_go")&&has("Créer la session")&&!has(/^Installer Menyoo/)&&dis()===0,"ours: as before: "+J(said()));
clear();act("mu_story2");ok(asked("launch").length===1&&asked("launch")[0].online.do==="host","creating works: "+J(sent));host({type:"idle"});
// Another engine chosen: its card, and where the mod already is.
R('goTab("home");S.display.engine_run="larp";goTab("multi")');ok(has("Installer Menyoo Online sur "+R('engName("larp")'))&&has(/déjà là sur Vodka/)&&J(rows())===J(["my_go"]),"Larp chosen: "+J(said()));
clear();act("my_go");yes();ok(J(asked("reco_install")[0].engines)===J(["larp"]),"on Larp");done("install",{},"x");
// While a game runs on the engine that has it, its page stays.
host({type:"running",exe:"vodka.exe",variant:"Vodka"});open();ok(!rows().includes("my_go"),"the running game's page: "+J(rows()));host({type:"finished",code:0,seconds:5});open();
R('S.display.engine_run="vodka"');
// Turned off in Mods: turned on again from here.
info([],HERE,{vodka:b("ours",{on:false})});open();ok(has("Menyoo Online est coupé sur Vodka")&&has("Activer"),"off: "+J(said()));clear();act("my_go");
ok(asked("modsx_set").length===1&&asked("modsx_set")[0].id==="menyoo-online"&&asked("modsx_set")[0].on===true&&!shown(),"on again: "+J(sent));clear();host({type:"modsx_done",report:{id:"menyoo-online",on:true,failed:[]}});ok(asked("online_info").length===1,"asked again after");
// The author's build: joining stays, creating says why and brings the update.
info(["vodka"],HERE,{vodka:b("official",{own:false})});open();host({type:"online_list",relay:"203.0.113.10:27019",ok:true,rows:[{dedicated:false,code:"UDR-4ZK",address:"",name:"CTA story 4",host:"Lou",about:"",players:2,max:4,password:false}]});
ok(has("Tu as la version de l'auteur")&&has(/Tu peux déjà rejoindre/)&&has("Mettre à jour")&&!has("Créer la session")&&has("Version du launcher requise")&&has("Rejoindre")&&dis()===3,"official: "+J([said(),dis()]));
ok(J(blocks().slice(0,3))===J(["my","create","list"])&&R("V.blocks[0].down")==="create"&&R("V.blocks[1].up")==="my","the moves: "+J(blocks()));
R("draw()");ok(dis()===3,"still after a redraw");
clear();act("mu_free");ok(shown()&&!asked("launch").length&&/Mettre à jour/.test(E("a-title").textContent),"creating asks the update");yes();ok(J(asked("reco_install").map(m=>[m.engines,m.adopt]))===J([[["vodka"],null]]),"update sent: "+J(sent));done("install",{},"x");
clear();act("mu_s0");yes();ok(asked("launch").length===1&&asked("launch")[0].online.do==="join","joining works: "+J(sent));host({type:"idle"});
const home=()=>{R("sec=SECS.findIndex(s=>s.id==='home');zone='rows';");const a=R("xsActs()");return a.items.map(i=>i.id).filter(i=>i.startsWith("on_"));};
ok(J(home())===J(["on_server","on_join"]),"Jouer's actions: "+J(home()));clear();R('onGo("vodka",{do:"host",story:true,max:2})');ok(!asked("launch").length&&/version du launcher/.test(E("status").textContent),"never started for nothing");
// A build nobody knows: the player hands it over knowingly.
info(["vodka"],HERE,{vodka:b("other",{own:false})});open();ok(has("Version de Menyoo Online inconnue du launcher"),"other: "+J(said()));clear();act("my_go");ok(/before/.test(E("a-text").textContent),"kept beside, said");yes();ok(asked("reco_install")[0].adopt===true,"handed over");done("install",{},"x");
// No group's server yet: the card and the update are there all the same.
init("fr","vodka","");info(["vodka"],HERE,{vodka:b("official")});open();ok(rows().includes("mu_set")&&rows().includes("my_go")&&J(blocks())===J(["my","more"]),"no server: "+J([rows(),blocks()]));
info([],HERE,{});open();ok(J(rows())===J(["my_go"]),"no server, no mod: "+J(rows()));
// Taken off from Mods, only what the launcher put.
const mx=own=>{info(["vodka"],HERE,{vodka:b("ours",{own})});host({type:"modsx_list",running:false,conflicts:[],achievements:{},mods:[{id:"menyoo-online",name:"Menyoo Online",kind:"menu",keys:["F7"],version:"v",state:"on",switchable:true,conflicts:[],engines:{vodka:{on:true,missing:[],files:[{path:"vodka\\mods\\MenyooDX12.dll"}]}}}]});
  R("sec=SECS.findIndex(s=>s.id==='mods');zone='list';rcur=SECS[sec].rows.findIndex(r=>r.mx==='menyoo-online')");return R("xmActs().items.map(i=>i.id)");};
ok(!mx(false).includes("my_out"),"the player's own is not ours to remove");ok(mx(true).includes("my_out"),"removable");
clear();R("xmActs().items.find(i=>i.id==='my_out').act()");ok(shown(),"asked");yes();ok(J(asked("reco_remove").map(m=>[m.id,m.engines]))===J([["menyoo-online",["vodka"]]]),"remove sent: "+J(sent));
done("remove",{vodka:{ok:true,cut:[],kept:[]}});ok(/Menyoo Online/.test(E("status").textContent),"removed said: "+E("status").textContent);
// The other languages have every text, and the host's sentences.
["en","es"].forEach(l=>{init(l,"vodka");info([],HERE,{});open();ok(!has(/Installer/),l+" card: "+J(said()));R("Object.keys(I18N.fr).filter(k=>/^my[A-Z]/.test(k)&&!I18N."+l+"[k])").forEach(k=>bad.push(l+" lacks "+k));
  ok(!/Menyoo est là/.test(R("said(\"Menyoo est là deux fois sur ce moteur, retire d'abord : x\")")),l+" the host's sentence");});
console.log(bad.length?bad.join("\n"):"NO PROBLEMS");
