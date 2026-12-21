// The pages of 0.9, regrouped by lot x-struct into the mockup's six (Jouer, Moteurs, Mods, Réglages, Ma partie, Outils); every line the page had before still reachable (the page as committed run
// side by side with this one, fed the same messages); Réglages' three columns and their moves; Sauvegardes with one and two
// engines and the transfer; Stockage's lines under their engine; the warm-up following the engine that will start the game
// (Vodka's modes, full recommended and remembered); Vodka's removal; quitting from the home screen's B.
const vm=require("vm"),fs=require("fs"),path=require("path"),{execFileSync}=require("child_process");
function page(code){const ids={};
  function el(id){const e={id,_t:"",className:"",children:[],_q:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
    style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
    appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},
    nextSibling:{nodeValue:"?"}};return e;}
  const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>true};
  const sent=[],L={},nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}};
  const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
    addEventListener(t,f,o){(L[t]=L[t]||[]).push({f,cap:o===true||!!(o&&o.capture)});},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},getComputedStyle:()=>({getPropertyValue:()=>"",paddingLeft:"0"}),console};
  ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  return {ids,sent,R:c=>vm.runInContext(c,ctx),host:m=>ctx.window.host(m)};}
const script=html=>{const i=html.lastIndexOf("<script>"),j=html.lastIndexOf("</script>");return html.slice(i+8,j);};
const NOW=fs.readFileSync(path.join(__dirname,"dash_script.js"),"utf8");
const OLD=script(execFileSync("git",["show","HEAD:launcher/ui/dash.html"],{cwd:path.join(__dirname,".."),encoding:"utf8",maxBuffer:64<<20}));
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);},J=x=>JSON.stringify(x);
const REAL=JSON.parse(fs.readFileSync(path.join(__dirname,"kb_real.json"),"utf8")).bindings;
const item=(key,section,value,values)=>({key,label:key,about:"",section,value,values});
const SET=[item("upscaler","picture","default",["default","dlss","fsr","xess"]),item("upscaler_mode","picture","balanced",["default","quality","balanced"]),
  item("frame_rate","perf","default",["default","60"]),item("frame_generation","perf","2x",["default","off","2x"]),item("rt_directional_shadows","rt","default",["default","low","high"]),
  item("language","game","default",["default","fr"]),item("some_untested","untested","default",["default","on"])];
const VOD={installed:true,tag:"v0.7.5",saves:true};
const ENGINE=(vodka,more)=>Object.assign({type:"engine",source:"city-amd-cta",tag:"city-1.3.1-4",warm:true,installed:true,city:true,suggest:"city-amd",before:true,before_tag:"city-1.3.1-1",
  xess:{engine:true,installed:true,ultrawide:true,size:1},vodka,larp_saves:true},more||{});
const MOD=Date.UTC(2026,11,1);
const SAVES=(two)=>({type:"saves",there:true,current:{containers:[{name:"SARC0015",size:300000,modified:MOD}],size:300000,modified:MOD,print:"ab"},
  backups:[{id:"20261201-1200",made:MOD,kind:"manual",label:"keep",title:"",print:"ab",saved:MOD,size:300000}],
  engines:{larp:{there:true,held:true,containers:[],size:300000,modified:MOD,print:"ab"},...(two?{vodka:{there:true,held:false,containers:[],size:0,modified:0,print:""}}:{})}});
const STORE={type:"storage",engine:249050175,vodka:52428800,items:[{id:"larp\\cache\\shaders",kind:"shaders",state:"current",size:4237706747,engine:"larp"},
  {id:"larp\\bin_avant_maj",kind:"engine",state:"old",size:265697074,engine:"larp"},{id:"vodka\\cache\\shaders",kind:"shaders",state:"current",size:1048576,engine:"vodka"},
  {id:"vodka\\logs",kind:"logs",state:"other",size:2048,engine:"vodka"},{id:"vodka\\bin_avant_maj",kind:"engine",state:"old",size:1048576,engine:"vodka"},
  {id:"Claude Theft Auto Launcher (avant mods).exe",kind:"launcher",state:"old",size:3943936,engine:""}]};
// The same messages to a page: everything installed and read, then states that bring the home screen's other lines.
function feed(p,lang,vodka){p.R("sec=0;rcur=0;zone='list'");p.host({type:"init",settings:{console:"series-x",display:{lang,news_seen:"9.9.9",tour:"done"},overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
  p.host(ENGINE(vodka?VOD:{installed:false,tag:"",saves:false}));p.host({type:"game",exe:"C:\\g\\x.exe",ok:true});p.host({type:"larp_settings",items:SET});
  p.host({type:"larp_bindings",data:REAL});p.host({type:"mods",items:[["Trainer.asi",true],["old.dll",false]]});p.host({type:"modsx_list",running:false,conflicts:[],achievements:{},mods:[["Trainer.asi",true],["old.dll",false]].map(([n,on])=>({id:"file:"+n,name:n,kind:"unknown",known:false,switchable:true,state:on?"on":"off",keys:[],engines:{larp:{on,files:[{path:"larp\\mods\\"+n,on,size:1}]}},conflicts:[]}))});
  p.host({type:"achievements",items:[{id:"12",percent:50,at:MOD},{id:"7",percent:100,at:MOD}],pictures:{},base:""});
  p.host({type:"shots",items:[{name:"a_key.jpg",size:1,at:1}],base:"http://x/shot/"});p.host(SAVES(vodka));p.host(STORE);
  if(vodka){p.host({type:"vodka_latest",tag:"v0.7.6",size:20217387});p.host({type:"vodka_runtimes",items:[{id:"FSR",label:"AMD FidelityFX SDK",needed:true,state:"larp",source:"github.com/x",signed:true,size:null}]});}}
const STATES=["","WARMING=true;WM=[1,2];","PROPOSE=[9000,20000];LATER=false;","GAME={exe:'C:\\\\g\\\\x.exe',ok:false};","ENG.installed=false;","SELF={newer:true,tag:'v9',version:'9.9.9'};",
  "KBVIEW='list';","KBVIEW='board';"];
const reach=(p,lang,vodka)=>{const seen=new Set();for(const st of STATES){feed(p,lang,vodka);p.R("sec=0;rcur=0;zone='list';"+st+"rebuild()");
  p.R("sections()").forEach(s=>{seen.add("section "+s.id);s.rows.forEach(r=>seen.add(r.id));});}return seen;};

// 1. Every line the page had before (both engine setups, every language) is still a line now; quit alone became the home screen's B,
// and with Vodka there Larp's install is on its card in Moteurs (elinst), no more on the home screen; Vodka's PS5 Pro profile is
// among Vodka's settings only (settings_engine_test); the folder of an engine already there is shown from the search for them (edetect).
// Lot x-struct retired the home screen's engine selector (engsel): the mockup (POURQUOI.md §4, « Sélecteur Moteur … → ◀ ▶ sur JOUER »)
// puts the engine on L2 R2 on Jouer and on Moteurs, and « Demander à chaque fois » in Réglages › Jeu (engrun, still a line).
// Lot x-pages retires the line per mod file (mod:<file>): POURQUOI.md §4, « Mods › Installés : un interrupteur par mod »; its mod's line (mx:file:<file>) stands for it.
// Lot x-regl regroups Réglages by task: Avancé's lines go into Monde et détails' fold (POURQUOI.md §4, « Avancé (80 lignes) → Monde
// et détails › Réglages fins du moteur »), so no section adv; Affichage is shown when it has lines (in these messages none: the
// upscaler is in Image et fluidité). Their lines are all counted here.
// Lot x-fin: Jouer with no engine says AUCUN MOTEUR and has one button, « Choisir un moteur » (xwchoose: POURQUOI.md §3, « Un mot
// géant dit l'état : … AUCUN MOTEUR »; the mockup's hd_home_noengine), which opens the engines' screen of the first configuration:
// install there, or show its folder. So Larp's and Vodka's install lines and « Montrer son dossier » (einst, vinst, eatt) leave
// Jouer; they stay on Moteurs (elinst on each card, edetect) and in that screen.
for(const lang of ["fr","en","es"])for(const vodka of [false,true]){
  const before=reach(page(OLD),lang,vodka),now=reach(page(NOW),lang,vodka),lost=[...before].filter(x=>!now.has(x)&&x!=="quit"&&x!=="vpro"&&!(vodka&&x==="einst"&&now.has("elinst"))&&!(x==="engatt"&&now.has("edetect"))&&x!=="vr_all"&&!(["einst","vinst","eatt"].includes(x)&&now.has("xwchoose")&&now.has("edetect"))&&x!=="engsel"&&x!=="section adv"&&x!=="section image"&&!(/^mod:/.test(x)&&now.has("mx:file:"+x.slice(4).split("/").pop())));
  ok(before.size>60&&!lost.length,lang+(vodka?" with Vodka":"")+" lines lost: "+J(lost)+" of "+before.size);}

// 2. The six pages, in their order and in each language; LB/RB and the tab bar step through them (lot x-struct: the nine tabs of
// before became sections of these pages, reached by L2 R2).
const TABS={fr:["Jouer","Moteurs","Mods","Réglages","Ma partie","Outils"],en:["Play","Engines","Mods","Settings","My game","Tools"],
  es:["Jugar","Motores","Mods","Ajustes","Mi partida","Herramientas"]};
for(const lang of ["fr","en","es"]){const p=page(NOW);feed(p,lang,true);p.R("sec=0;zone='list';rcur=0;draw()");
  const tabs=p.ids.tabs.children.filter(c=>c.className==="tab").map(c=>c.textContent);ok(J(tabs)===J(TABS[lang]),lang+" tabs: "+J(tabs));
  const walk=[];for(let i=0;i<6;i++){walk.push(p.R("SECS[sec].tab"));p.R("nav('rb')");}ok(walk.join()==="home,eng,mods,set,part,tools",lang+" RB walks the pages: "+walk);
  ok(p.R("SECS[sec].tab")==="tools",lang+" RB stops at the last");
  p.R("zone='tabs';draw()");p.R("nav('left')");ok(p.R("SECS[sec].tab")==="part"&&p.R("zone")==="tabs",lang+" the tab bar's ◀");
  ok(p.ids.tabs.children.filter(c=>c.className==="tab"&&c.classList.contains("cur")).map(c=>c.textContent).join()===TABS[lang][4],lang+" the current tab marked");
  // Réglages: its groups in their order, Launcher last (Moteurs is its own tab), the search after them (lot x-regl: the six groups
  // by task; Affichage, with none of its options in these messages, not shown).
  const groups=p.R("SECS.filter(s=>s.tab==='set').map(s=>s.id).join()");ok(groups==="perf,rt,game,kb,sys,xrfind",lang+" groups: "+groups);
  ok(p.R("SECS.find(s=>s.id==='eng').name")===({fr:"Moteurs",en:"Engines",es:"Motores"})[lang]&&p.R("SECS.find(s=>s.id==='kb').name")===({fr:"Commandes",en:"Controls",es:"Controles"})[lang],lang+" group names");}

// 3. Réglages' columns: down from the tab bar to the groups, up/down between groups, right into the lines, left back, the panel
// following the line in focus, its values on the right, B back to the groups then home.
{const p=page(NOW);feed(p,"fr",true);p.R("sec=0;zone='tabs';draw()");p.R("nav('right');nav('right');nav('right')");
  ok(p.R("SECS[sec].id")==="perf"&&p.R("zone")==="tabs",p.R("SECS[sec].id")+" Réglages opens on its first group");p.R("nav('down')");ok(p.R("zone")==="groups","down: the groups");
  ok(p.ids.page.className==="page set g3"&&p.ids.groups.children.length===6,"three columns: "+p.ids.page.className+" "+p.ids.groups.children.length);
  ok(p.ids.groups.children[0].classList.contains("on"),"the group in focus marked");
  p.R("nav('down')");ok(p.R("SECS[sec].id")==="rt"&&p.R("zone")==="groups","down: the next group");p.R("nav('up');nav('up')");ok(p.R("zone")==="tabs","up from the first group: the tabs");
  p.R("nav('down');nav('down');nav('down');nav('down');nav('down')");ok(p.R("SECS[sec].id")==="sys","to Launcher: "+p.R("SECS[sec].id"));
  p.R("nav('right')");ok(p.R("zone")==="list"&&p.R("rcur")===0,"right: its lines");
  const title=()=>p.ids["p-title"].textContent,text=()=>p.ids["p-text"].textContent;
  const r0=p.R("txt(SECS[sec].rows[0].label)");ok(title()===r0,"the panel says the line in focus: "+title());
  p.R("nav('down')");const r1=p.R("txt(SECS[sec].rows[1].label)");ok(title()===r1&&text()===p.R("txt(SECS[sec].rows[1].about)")+p.R("costLine(SECS[sec].rows[1])+recLine(SECS[sec].rows[1])"),"the panel follows: "+title());
  // lot x-regl: ◀ ▶ change a segmented line's value on the line; a list opens in the panel with ✕.
  p.R("rcur=SECS[sec].rows.findIndex(r=>xrKind(r)==='list');draw()");p.R("nav('a')");ok(p.R("zone")==="opts"&&p.ids.vals.children.length===p.R("SECS[sec].rows[rcur].opts().length"),"A on a list: its values in the panel");
  p.R("nav('b')");ok(p.R("zone")==="list","B closes the values");p.R("rcur=SECS[sec].rows.findIndex(r=>!r.opts);draw()");p.R("nav('left')"); // ◀ on a line without values (on one with values it changes it)ok(p.R("zone")==="groups"&&p.R("SECS[sec].id")==="sys","left: back to the groups");
  p.R("nav('right');nav('b')");ok(p.R("zone")==="groups","B in the lines: the groups");p.R("nav('b')");ok(p.R("sec")===0,"B in the groups: home");
  p.R("nav('rb');nav('rb');nav('rb')");ok(p.R("SECS[sec].id")==="sys"&&p.R("zone")==="groups","Réglages opens again on the group seen last");
  // The key line says what A does there.
  ok(p.ids["h-a"].textContent==="Ouvrir","A on a group: "+p.ids["h-a"].textContent);p.R("nav('right')");p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='win');draw()");
  ok(p.ids["h-a"].textContent==="Changer","A on a line with values: "+p.ids["h-a"].textContent);
  p.R("sec=SECS.findIndex(s=>s.id==='mods');zone='list';rcur=SECS[sec].rows.findIndex(r=>/^mx:/.test(r.id));draw()");ok(p.ids["h-a"].textContent==="Couper","A on a mod that is on (lot x-pages: its one switch): "+p.ids["h-a"].textContent);
  // Mods: Larp's list, and Vodka's own folder said with Vodka installed only.
  ok(p.R("SECS.find(s=>s.id==='mods').rows.map(r=>r.id).join()")==="mx:file:Trainer.asi,mx:file:old.dll,modsall,modsdir,vmods","mods with Vodka "+p.R("SECS.find(s=>s.id==='mods').rows.map(r=>r.id).join()"));
  p.R("clear=0");p.sent.length=0;p.R("SECS.find(s=>s.id==='mods').rows.find(r=>r.id==='vmods').act()");ok(J(p.sent).includes("vodka\\\\mods"),"Vodka's mods folder opened "+J(p.sent));
  const q=page(NOW);feed(q,"fr",false);ok(!q.R("SECS.find(s=>s.id==='mods').rows.some(r=>r.id==='vmods')"),"no Vodka folder without Vodka");}

// 4. Sauvegardes: one card with Larp alone; with both the two cards and the transfer between them (one arrow each way); the
// focus starting on the copies, up to the actions' strip then the transfer; a transfer asked.
for(const lang of ["fr","en","es"]){const p=page(NOW);feed(p,lang,false);const ids_=()=>p.R("SECS.find(s=>s.id==='saves').rows.map(r=>r.id)");
  ok(ids_()[0]==="svc_larp"&&!ids_().some(i=>/^svc_vodka|^trf/.test(i)),lang+" one engine, one card: "+J(ids_().slice(0,3)));
  p.R("sec=SECS.findIndex(s=>s.id==='saves');zone='list';rcur=0;draw()");ok(p.ids.page.classList.contains("vsaves")&&p.ids["xp-cards"].children.length===1&&p.ids["xp-cards"].children[0]._e==="larp",lang+" the card over the list (lot x-partie)");
  const p2=page(NOW);feed(p2,lang,true);const i2=p2.R("SECS.find(s=>s.id==='saves').rows.map(r=>r.id)");
  p2.R("sec=SECS.findIndex(s=>s.id==='saves');zone='list';rcur=0;draw()");const E=p2.ids["xp-cards"].children;
  ok(E.length===2&&E[0]._e==="larp"&&E[1]._e==="vodka",lang+" a card each (lot x-partie: the transfer is on the card, ✕ Copier vers…)");
  const larpVal=p2.R("SECS[sec].rows[0].val()"),vodVal=p2.R("SECS[sec].rows[3].val()");ok(/293/.test(larpVal)&&vodVal===p2.R("T('svNone')"),lang+" what each holds: "+larpVal+" / "+vodVal);
  const id=()=>p2.R("SECS[sec].rows[rcur].id");ok(id()==="svc_larp",lang+" the focus starts on the first card: "+id());
  p2.R("nav('right')");ok(id()==="svc_vodka",lang+" ▶ along the cards");p2.R("nav('up')");ok(id()==="sv_share"||id()==="svc_vodka",lang+" up: the shared save if there "+id());
  p2.R("zone='list';rcur=SECS[sec].rows.findIndex(r=>r.id==='svc_larp');draw();nav('down')");ok(id()==="sv_backup",lang+" down: « Copier maintenant » "+id());p2.R("nav('down')");ok(/^svb:/.test(id()),lang+" down into the copies "+id());
  p2.R("zone='list';rcur=0;draw()");p2.sent.length=0;p2.R("nav('a')");ok(p2.R("XS.items.map(x=>x.id).join()")==="xp_to:vodka",lang+" ✕ on Larp's card: where to");p2.R("nav('a')");
  ok(p2.R("!!ASK")&&!p2.sent.some(m=>m.cmd==="save_transfer"),lang+" a transfer is asked first");p2.R("askNav('left');askNav('a')");
  ok(p2.sent.some(m=>m.cmd==="save_transfer"&&m.from==="larp"&&m.to==="vodka"),lang+" transfer sent "+J(p2.sent));
  p2.sent.length=0;p2.host({type:"transfer_done",from:"larp",to:"vodka",undo:null});ok(p2.sent.some(m=>m.cmd==="saves"),lang+" the cards read again after it");}

// 5. Stockage: each line under its engine's name, Vodka's engine and logs included, then what is shared; deleting all the old
// and the launcher's folder in the strip over the list.
for(const lang of ["fr","en","es"]){const p=page(NOW);feed(p,lang,true);const rows=p.R("SECS.find(s=>s.id==='store').rows.map(r=>[r.id,r.grp||'',r.whose==null?null:r.whose,txt(r.label),r.val()])");
  const ids_=rows.map(r=>r[0]);ok(J(ids_)===J(["st_engine","st:larp\\cache\\shaders","st:larp\\bin_avant_maj","st_vodka","st:vodka\\cache\\shaders","st:vodka\\logs","st:vodka\\bin_avant_maj","st:Claude Theft Auto Launcher (avant mods).exe","st_all","root"]),lang+" order "+J(ids_));
  const heads=rows.filter(r=>r[1]).map(r=>r[0]+">"+r[1]).join();ok(heads==="st_engine>grpLarp,st_vodka>grpVodka,st:Claude Theft Auto Launcher (avant mods).exe>stShared,st_all>stOldHead",lang+" heads "+heads);
  ok(rows.slice(0,3).every(r=>r[2]==="larp")&&rows.slice(3,7).every(r=>r[2]==="vodka")&&rows[7][2]==="",lang+" whose each line is");
  p.R("sec=SECS.findIndex(s=>s.id==='store');zone='list';rcur=0;draw()");const go=p.R("SECS[sec].rows[rcur].id"),dl=p.ids["xp-strows"].children.filter(c=>c.className==="xpst").length;
  ok(go==="st_all"&&dl===4,lang+" (lot x-partie) « Libérer » first, then the lines that can go, Vodka's logs and old engine among them: "+go+" "+dl);
  p.R("nav('min')");ok(p.R("XS.items.map(x=>x.id).join()").includes("root"),lang+" △: the launcher's folder");p.R("xsClose(true)");
  ok(!p.R("T('stA_logs')").includes("main")&&p.R("SECS[sec].rows[5].about").startsWith(p.R("T('stA_logs')")),lang+" logs told as logs");}

// 6. The warm-up follows the engine that will start the game.
const MODES={fr:[["full","Complet","Recommandé"],["balanced","Équilibré",""],["fast","Rapide",""]],en:[["full","Full","Recommended"],["balanced","Balanced",""],["fast","Fast",""]],
  es:[["full","Completo","Recomendado"],["balanced","Equilibrado",""],["fast","Rápido",""]]};
const warmRow=p=>p.R("SECS.find(s=>s.id==='eng').rows.find(r=>r.id==='warm')");
const startVodka=(p,mode)=>{p.R("rebuild();sec=SECS.findIndex(s=>s.id==='eng');zone='list';rcur=SECS[sec].rows.findIndex(r=>r.id==='warm');draw();enter()");
  if(mode){const o=p.R("SECS[sec].rows[rcur].opts().map(o=>o[0])");p.R("ocur="+o.indexOf(mode));}p.R("choose()");p.R("askNav('left');askNav('a')");};
for(const lang of ["fr","en","es"]){
  // Vodka fixed in the settings: its three modes, full first, recommended and preselected; the one started is Vodka's, remembered.
  {const p=page(NOW);feed(p,lang,true);p.R("S.display.engine_run='vodka';rebuild()");const r=warmRow(p);
    const o=p.R("SECS.find(s=>s.id==='eng').rows.find(r=>r.id==='warm').opts().map(o=>[o[0],o[1],o[4]||''])");ok(J(o)===J(MODES[lang]),lang+" the three modes: "+J(o));
    const subs=p.R("SECS.find(s=>s.id==='eng').rows.find(r=>r.id==='warm').opts().map(o=>o[2])");ok(subs.every(s=>s&&s.length>30)&&new Set(subs).size===3,lang+" each mode explained");
    ok(p.R("SECS.find(s=>s.id==='eng').rows.find(r=>r.id==='warm').get()")==="full",lang+" never chosen: full preselected");
    ok(p.R("txt(SECS.find(s=>s.id==='eng').rows.find(r=>r.id==='warm').about)")===p.R("T('vwAbout')")&&p.R("T('vwAbout')").includes(MODES[lang][1][1]),lang+" the panel explains the modes");
    p.R("rebuild();sec=SECS.findIndex(s=>s.id==='eng');zone='list';rcur=SECS[sec].rows.findIndex(r=>r.id==='warm');draw();enter()");
    ok(p.ids.vals.children.length===3&&p.ids.vals.children[0].className.includes("cur")&&p.ids.vals.children[0].querySelector(".tag").textContent===MODES[lang][0][2],lang+" the values shown, full marked and tagged");
    p.R("back(true)");p.sent.length=0;startVodka(p,"balanced");
    ok(p.sent.some(m=>m.cmd==="vodka_warm"&&m.mode==="balanced")&&!p.sent.some(m=>m.cmd==="larp_warm"),lang+" Vodka's warm-up in the mode chosen: "+J(p.sent.map(m=>m.cmd+(m.mode||""))));
    ok(p.R("S.display.vodka_prep")==="balanced"&&p.sent.some(m=>m.cmd==="save"&&m.settings.display.vodka_prep==="balanced"),lang+" the mode remembered");
    ok(p.R("WARMING&&VWARM==='balanced'"),lang+" held as a warm-up");p.R("sec=0;rcur=0;draw()");ok(p.R("SECS[0].rows.map(r=>r.id).slice(0,2).join()")==="min,wstop",lang+" home follows");
    p.host({type:"vodka_warm_line",line:"  translated 120/900  "});ok(p.R("SECS[0].rows[0].head()[1]")==="translated 120/900"&&p.R("SECS[0].rows[0].bar()")===0,lang+" its line told, no count invented");
    p.sent.length=0;p.R("sec=0;rcur=SECS[0].rows.findIndex(r=>r.id==='wstop');draw();nav('a')");ok(p.sent.some(m=>m.cmd==="vodka_warm_stop")&&!p.sent.some(m=>m.cmd==="larp_warm_stop"),lang+" stopped as Vodka's "+J(p.sent));
    p.sent.length=0;p.R("play()");ok(!p.sent.some(m=>m.cmd==="launch"),lang+" no start while it runs");
    p.host({type:"vodka_warm_done",mode:"balanced",code:null,error:null,stopped:true});ok(!p.R("WARMING")&&p.ids.status.textContent===p.R("T('vwStopped')"),lang+" stopped: "+p.ids.status.textContent);
    ok(p.R("SECS.find(s=>s.id==='eng').rows.find(r=>r.id==='warm').get()")==="balanced",lang+" the remembered mode preselected");
    startVodka(p,null);p.host({type:"vodka_warm_done",mode:"balanced",code:0,error:null,stopped:false});ok(p.ids.status.textContent===p.R("T('vwDone')"),lang+" done");
    startVodka(p,null);p.host({type:"vodka_warm_done",mode:"balanced",code:3,error:null,stopped:false});ok(p.ids.status.textContent.includes("3"),lang+" an exit code told");
    startVodka(p,null);p.host({type:"vodka_warm_done",mode:"x",code:null,error:"Mode de préparation inconnu : x",stopped:false});
    ok(lang==="fr"?p.ids.status.textContent==="Mode de préparation inconnu : x":p.ids.status.textContent===({en:"Unknown preparation mode: x",es:"Modo de preparación desconocido: x"})[lang],lang+" error in the language: "+p.ids.status.textContent);
    startVodka(p,null);p.host({type:"vodka_warm_done",mode:"full",code:null,error:"Préparation des shaders impossible : boom",stopped:false});ok(lang==="fr"||!p.ids.status.textContent.startsWith("Préparation"),lang+" "+p.ids.status.textContent);
    startVodka(p,null);p.host({type:"error",message:"Le jeu tourne déjà."});ok(!p.R("WARMING")&&!p.R("VWARM"),lang+" refused before it started: nothing held");
    // Larp's count is not shown as Vodka's.
    p.host({type:"larp_warm_check",missing:12345,of:20000});p.R("sec=0;draw()");ok(p.ids["hs-t"].textContent!==p.R("T('hsShaders',num(12345))")&&!p.R("SECS[0].rows.some(r=>r.id==='wnow'&&r.head()[0].includes(num(12345)))"),lang+" Larp's count not offered for Vodka");
    // Vodka's own state: never prepared by the installed version, it is proposed on home with no invented count; its count shows while it works, and what it did once done.
    ok(p.R("vNeed()")&&p.R("SECS[0].rows.find(r=>r.id==='wnow').head()[0]")===p.R("T('vwNeed')")&&p.ids["hs-t"].textContent===p.R("T('vwNeed')"),lang+" Vodka to prepare proposed: "+p.ids["hs-t"].textContent);
    p.R("SECS[0].rows.find(r=>r.id==='wlater').act()");ok(!p.R("SECS[0].rows.some(r=>r.id==='wnow')"),lang+" later hides it");p.R("LATER=false;rebuild()");
    startVodka(p,null);p.host({type:"vodka_warm_progress",done:1200,of:4812});ok(p.R("vCount()")===p.R("num(1200)+' / '+num(4812)")&&p.R("SECS.find(s=>s.id==='eng').rows.find(r=>r.id==='warm').val()")===p.R("vCount()"),lang+" count while it works "+p.R("vCount()"));
    p.host({type:"vodka_warm_done",mode:"full",code:0,error:null,stopped:false});p.R("ENG.vodka.prepared={mode:'full',shaders:4800,total:4812,pipelines:9120};rebuild();sec=0;draw()");
    ok(!p.R("vNeed()")&&!p.R("SECS[0].rows.some(r=>r.id==='wnow')")&&p.ids["hs-t"].textContent!==p.R("T('vwNeed')"),lang+" prepared: nothing proposed");
    ok(p.R("SECS.find(s=>s.id==='eng').rows.find(r=>r.id==='warm').val()").includes(p.R("T('vwOk',num(4800))")),lang+" what it did on its line");p.R("delete ENG.vodka.prepared");}
  // Vodka the only engine.
  {const p=page(NOW);feed(p,lang,true);p.host(ENGINE(VOD,{installed:false,source:"",tag:""}));p.R("rebuild()");ok(p.R("warmEng()")==="vodka",lang+" Vodka alone");
    p.sent.length=0;startVodka(p,"fast");ok(p.sent.some(m=>m.cmd==="vodka_warm"&&m.mode==="fast")&&!p.sent.some(m=>m.cmd==="larp_warm"),lang+" Vodka alone: its warm-up "+J(p.sent.map(m=>m.cmd)));}
  // Asked at each start: Larp's proposal names Larp, the engine is asked first; Vodka's answer goes to its modes.
  {const p=page(NOW);feed(p,lang,true);p.R("S.display.engine_run='';rebuild()");ok(p.R("warmEng()")==="",lang+" asked at each start");
    p.host({type:"larp_warm_check",missing:12345,of:20000});p.R("sec=0;draw()");const w=p.R("SECS[0].rows.findIndex(r=>r.id==='wnow')");ok(w>=0&&p.R(`SECS[0].rows[${w}].head()[0]`).endsWith("· Larp"),lang+" the proposal names Larp");
    p.sent.length=0;p.R(`rcur=${w};draw();nav('a')`);ok(p.R("!!ASK")&&!p.sent.some(m=>/warm/.test(m.cmd)),lang+" the engine asked first");p.R("askNav('left');askNav('a')");
    ok(p.R("SECS[sec].id")==="eng"&&p.R("zone")==="opts"&&p.R("SECS[sec].rows[rcur].id")==="warm",lang+" Vodka: its modes open");p.R("choose()");p.R("askNav('left');askNav('a')");
    ok(p.sent.some(m=>m.cmd==="vodka_warm"&&m.mode==="full")&&!p.sent.some(m=>m.cmd==="larp_warm"),lang+" the engine question's Vodka "+J(p.sent.map(m=>m.cmd)));
    p.host({type:"vodka_warm_done",mode:"full",code:0,error:null,stopped:false});
    // The launch question answers it too: Vodka picked for a start, the warm-up after that run is Vodka's.
    const q=page(NOW);feed(q,lang,true);q.R("play()");q.R("askNav('left');askNav('a')");q.host({type:"finished",code:0,seconds:5});q.R("RUN=false;rebuild()");
    ok(q.R("warmEng()")==="vodka",lang+" the start's answer");q.sent.length=0;startVodka(q,null);ok(q.sent.some(m=>m.cmd==="vodka_warm")&&!q.sent.some(m=>m.cmd==="larp_warm"),lang+" after a Vodka start");
    // Larp answered: Larp's warm-up as before.
    const l=page(NOW);feed(l,lang,true);l.host({type:"larp_warm_check",missing:12345,of:20000});l.R("sec=0;rcur=SECS[0].rows.findIndex(r=>r.id==='wnow');draw()");l.sent.length=0;l.R("nav('a')");l.R("askNav('a')");
    ok(l.sent.some(m=>m.cmd==="larp_warm")&&!l.sent.some(m=>m.cmd==="vodka_warm"),lang+" the question's Larp "+J(l.sent.map(m=>m.cmd)));}
  // Larp fixed: Larp's warm-up, from the line and from the proposal, unchanged.
  {const p=page(NOW);feed(p,lang,true);p.R("S.display.engine_run='larp';rebuild()");ok(!p.R("SECS.find(s=>s.id==='eng').rows.find(r=>r.id==='warm').opts"),lang+" Larp's line has no modes");
    p.sent.length=0;p.R("sec=SECS.findIndex(s=>s.id==='eng');zone='list';rcur=SECS[sec].rows.findIndex(r=>r.id==='warm');draw();enter()");
    ok(p.sent.some(m=>m.cmd==="larp_warm")&&!p.sent.some(m=>m.cmd==="vodka_warm"),lang+" Larp fixed: larp_warm "+J(p.sent.map(m=>m.cmd)));
    p.host({type:"larp_warm_done",made:1,of:1});const q=page(NOW);feed(q,lang,false);q.sent.length=0;q.R("sec=SECS.findIndex(s=>s.id==='eng');zone='list';rcur=SECS[sec].rows.findIndex(r=>r.id==='warm');draw();enter()");
    ok(q.sent.some(m=>m.cmd==="larp_warm"),lang+" Larp alone: larp_warm");}}

// 7. Vodka's removal: asked, then the copy of its saves (kept by default); B cancels; both answers; done and refused.
for(const lang of ["fr","en","es"]){const p=page(NOW);feed(p,lang,true);const rm=()=>p.R("SECS.find(s=>s.id==='eng').rows.find(r=>r.id==='vodkarm').act()");
  p.sent.length=0;rm();const t=p.ids["a-text"].textContent;ok(p.R("!!ASK")&&!p.sent.some(m=>m.cmd==="vodka_remove"),lang+" asked first");
  ok(/Larp/.test(t)&&t.length>60,lang+" what goes and that Larp stays: "+t);p.R("askNav('a')");ok(!p.R("!!ASK")&&!p.sent.some(m=>m.cmd==="vodka_remove"),lang+" the default answer cancels");
  rm();p.R("askNav('left');askNav('a')");ok(p.R("!!ASK")&&p.R("ASK.cur")===0,lang+" then the copy, keeping it by default");p.R("askNav('b')");ok(!p.R("!!ASK")&&!p.sent.some(m=>m.cmd==="vodka_remove"),lang+" B cancels both");
  rm();p.R("askNav('left');askNav('a')");p.R("askNav('a')");ok(p.sent.some(m=>m.cmd==="vodka_remove"&&m.keep_saves===true),lang+" kept: "+J(p.sent.filter(m=>m.cmd==="vodka_remove")));
  p.sent.length=0;rm();ok(!p.R("!!ASK")&&!p.sent.length,lang+" not twice at once");
  p.host({type:"vodka_removed",error:null,kept:"20261215-1200"});ok(p.ids.status.textContent===p.R("T('vrmDoneKept')")&&p.sent.some(m=>m.cmd==="saves"),lang+" done, the copy said: "+p.ids.status.textContent);
  p.sent.length=0;rm();p.R("askNav('left');askNav('a')");p.R("askNav('right');askNav('a')");ok(p.sent.some(m=>m.cmd==="vodka_remove"&&m.keep_saves===false),lang+" not kept: "+J(p.sent));
  p.host({type:"vodka_removed",error:"Vodka non retiré, ferme ce qui utilise ses fichiers : accès refusé",kept:null});
  ok(lang==="fr"||p.ids.status.textContent.endsWith(": accès refusé")&&!p.ids.status.textContent.startsWith("Vodka non"),lang+" error in the language: "+p.ids.status.textContent);
  p.host({type:"vodka_removed",error:"Suppression refusée : C:\\g\\vodka",kept:null});ok(lang==="fr"||!p.ids.status.textContent.startsWith("Suppression"),lang+" "+p.ids.status.textContent);
  p.host(ENGINE({installed:false,tag:"",saves:false}));ok(!p.R("sections().some(s=>s.rows.some(r=>r.id==='vodkarm'))"),lang+" gone with Vodka");
  p.R("RUN=true");p.host(ENGINE(VOD));p.sent.length=0;rm();ok(!p.R("!!ASK")&&!p.sent.length,lang+" not while the game runs");}

// 8. Every new text in the three languages.
{const p=page(NOW),I=p.R("I18N");const keys=Object.keys(I.fr).filter(k=>/^(tab|grp|gKb|modsLarp|modsVodka|vmods|stVodka|stShared|stOldHead|stK_logs|stA_logs|svCard|hOpen|hToggle|hChange|quitAsk|warmAboutAsk|vw|vrm)/.test(k));
  ok(keys.length>50,"new keys "+keys.length);for(const k of keys)for(const l of ["en","es"])ok(typeof I[l][k]==="string"&&I[l][k].length&&(I[l][k]!==I.fr[k]||/^(tabMods|tabShot|grpLarp|grpVodka|grpLauncher|grpTex|modsLarp|modsVodka)$/.test(k)),l+" "+k);}
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
