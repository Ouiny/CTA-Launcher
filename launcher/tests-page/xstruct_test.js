// The structure of the mockup (lot x-struct): six pages in their order in each language, the sections of each reached by L2 R2,
// every line of before still a line now (the page as committed run beside this one, the two lines the mockup retires apart),
// L1 R1 the pages, L2 R2 the engine on Jouer and nothing on Moteurs, PageUp PageDown on the keyboard, the quick settings (□)
// writing what Réglages writes, the actions (△) of what has the focus, the friends (Create / View / P) from any page, the top
// bar's nodes kept, the key bar of each page, ✕ on an engine's card making it the engine that starts, "ask each time" kept.
const vm=require("vm"),fs=require("fs"),path=require("path"),{execFileSync}=require("child_process");
function page(code){const ids={},DL={};
  function el(id){const e={id,_t:"",className:"",children:[],_q:{},_a:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
    style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
    appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},
    setAttribute(k,v){this._a[k]=String(v)},getAttribute(k){return k in this._a?this._a[k]:null},scrollIntoView(){},nextSibling:{nodeValue:"?"}};return e;}
  const root=el("html");root._a["data-intro"]="0";
  const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:root,hasFocus:()=>true,
    addEventListener(t,f){(DL[t]=DL[t]||[]).push(f);}};
  const sent=[],L={},nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}};
  const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},matchMedia:()=>({matches:false}),
    addEventListener(t,f){(L[t]=L[t]||[]).push(f);},requestAnimationFrame(){},setInterval(){},setTimeout(){return 0},clearTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},
    getComputedStyle:()=>({getPropertyValue:()=>"",paddingLeft:"0"}),console};
  ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  // A key as the browser hands it: the document's listeners first, then the window's unless one stopped it.
  const key=k=>{let stop=false;const e={key:k,keyCode:k.length===1?k.toUpperCase().charCodeAt(0):0,preventDefault(){},stopPropagation(){stop=true;},stopImmediatePropagation(){stop=true;}};
    (DL.keydown||[]).forEach(f=>{if(!stop)f(e);});if(!stop)(L.keydown||[]).forEach(f=>f(e));};
  return {ids,sent,root,key,R:c=>vm.runInContext(c,ctx),host:m=>ctx.window.host(m)};}
const script=html=>{const i=html.lastIndexOf("<script>"),j=html.lastIndexOf("</script>");return html.slice(i+8,j);};
const NOW=fs.readFileSync(path.join(__dirname,"dash_script.js"),"utf8");
// The page before this lot: the commit the lot started from (603e844), so the comparison still means something once the lot is committed.
const BEFORE=(()=>{for(const r of ["603e844","HEAD"])try{return [r,execFileSync("git",["show",r+":launcher/ui/dash.html"],{cwd:path.join(__dirname,".."),encoding:"utf8",maxBuffer:64<<20,stdio:["ignore","pipe","ignore"]})];}catch(e){}})();
const OLD=script(BEFORE[1]),PINNED=BEFORE[0]!=="HEAD";
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);},J=x=>JSON.stringify(x);
const REAL=JSON.parse(fs.readFileSync(path.join(__dirname,"kb_real.json"),"utf8")).bindings;
const item=(key,section,value,values)=>({key,label:key,about:"",section,value,values});
const SET=[item("upscaler","picture","default",["default","dlss","fsr","xess"]),item("upscaler_mode","picture","balanced",["default","quality","balanced"]),
  item("frame_rate","perf","default",["default","60"]),item("frame_generation","perf","2x",["default","off","2x"]),item("rt_directional_shadows","rt","default",["default","low","high"]),
  item("language","game","default",["default","fr"])];
const MOD=Date.UTC(2026,11,1);
// Four engines installed (Larp, Vodka, VIctory Bogdy, Mandy), or Larp alone.
const ENGINE=four=>({type:"engine",source:"city-amd-cta",tag:"city-1.3.1-4",warm:true,installed:true,city:true,suggest:"city-amd",before:true,before_tag:"city-1.3.1-1",
  xess:{engine:true,installed:true,ultrawide:true,size:1},larp_saves:true,vodka:four?{installed:true,tag:"v0.7.5",saves:true,prepared:null}:{installed:false,tag:"",saves:false},
  ...(four?{bogdy:{installed:true,tag:"v3.0.1",saves:true,prepared:null,amd:true},mandy:{installed:true,tag:"v2.1.2",saves:true,prepared:null,adopted:[]}}:{})});
const FRIENDS={type:"friends",state:"ok",items:[{id:"1",name:"Mathis",avatar:null,online:true,playing:true,since:1,details:"En jeu",achievements:null,achievements_total:null,last_seen:null}]};
function feed(p,lang,four){p.R("sec=0;rcur=0;zone='list'");p.host({type:"init",settings:{console:"series-x",display:{lang,news_seen:"9.9.9",tour:"done",discord:"1"},overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
  p.host(ENGINE(four));p.host({type:"game",exe:"C:\\g\\x.exe",ok:true});p.host({type:"larp_settings",items:SET});
  p.host({type:"larp_bindings",data:REAL});p.host({type:"mods",items:[["Trainer.asi",true],["old.dll",false]]});p.host({type:"modsx_list",running:false,conflicts:[],achievements:{},mods:[["Trainer.asi",true],["old.dll",false]].map(([n,on])=>({id:"file:"+n,name:n,kind:"unknown",known:false,switchable:true,state:on?"on":"off",keys:[],engines:{larp:{on,files:[{path:"larp\\mods\\"+n,on,size:1}]}},conflicts:[]}))});
  p.host({type:"achievements",items:[{id:"12",percent:50,at:MOD},{id:"7",percent:100,at:MOD}],pictures:{},base:""});
  p.host({type:"shots",items:[{name:"a_key.jpg",size:1,at:1},{name:"b_key.jpg",size:1,at:2}],base:"http://x/shot/"});p.host(FRIENDS);p.R("sec=0;rcur=0;zone='list';rebuild()");}
const T=(p,k,...a)=>p.R(`T(${J(k)}${a.map(x=>","+J(x)).join("")})`);
const where=p=>p.R("SECS[sec].id"),tab=p=>p.R("SECS[sec].tab");

// 1. Nothing lost: every line of the committed page (one engine and four, every language, the friends told) is a line now, but
// the two the mockup retires (POURQUOI.md §4): the home screen's engine selector, « Sélecteur Moteur … → ◀ ▶ sur JOUER » (now L2 R2
// on Jouer, and Moteurs; "ask each time" in Réglages › Jeu), and the home screen's friends column, « Amis (Accueil) → Pastille en
// haut à droite, puis volet Amis » (now the pill, the chip and the window).
const STATES=["","WARMING=true;WM=[1,2];","PROPOSE=[9000,20000];LATER=false;","SELF={newer:true,tag:'v9',version:'9.9.9'};","KBVIEW='board';"];
// Lot x-pages retires the Mods page's line per file and per engine (mod:<file>, mod:<engine>/<file>): POURQUOI.md §4, « Charger les
// mods, mods par moteur, dossiers des mods → Mods › Installés : un interrupteur par mod, appliqué à chaque moteur qui le prend »; each
// one's mod is a line of its own now (mx:<id>), checked below.
// Lot x-regl regroups Réglages by task (POURQUOI.md §3, « six groupes par tâche »): a group is shown when it has lines, and with these
// messages Affichage has none (the upscaler is in Image et fluidité), so the section image is not shown; its lines are all checked.
const RETIRED=["engsel","friends","mod:Trainer.asi","mod:old.dll","section image"];
const reach=(code,lang,four)=>{const seen=new Set();for(const st of STATES){const p=page(code);feed(p,lang,four);p.R(st+"rebuild()");
  p.R("sections()").forEach(s=>{seen.add("section "+s.id);s.rows.forEach(r=>seen.add(r.id));});}return seen;};
for(const lang of ["fr","en","es"])for(const four of [false,true]){const before=reach(OLD,lang,four),now=reach(NOW,lang,four);
  const lost=[...before].filter(x=>!now.has(x)&&!RETIRED.includes(x));ok(before.size>60&&!lost.length,lang+(four?" four engines":" Larp alone")+" lines lost: "+J(lost)+" of "+before.size);
  ok(["mx:file:Trainer.asi","mx:file:old.dll"].every(x=>now.has(x)),lang+" each retired mod line has its mod's line");
  if(PINNED&&four&&lang==="fr")ok(before.has("engsel")&&before.has("friends")&&!now.has("engsel")&&!now.has("friends"),"the two retired lines were there and are gone");}

// 2. The six pages in their order, their sections in theirs.
const PAGES={fr:["Jouer","Moteurs","Mods","Réglages","Ma partie","Outils"],en:["Play","Engines","Mods","Settings","My game","Tools"],es:["Jugar","Motores","Mods","Ajustes","Mi partida","Herramientas"]};
const SUBS={fr:{mods:["Installés","Recommandés"],part:["Sauvegardes","Succès","Captures"],tools:["Benchmark","Stockage","Diagnostic"]},
  en:{mods:["Installed","Recommended"],part:["Saves","Achievements","Captures"],tools:["Benchmark","Storage","Diagnostics"]},
  es:{mods:["Instalados","Recomendados"],part:["Partidas guardadas","Logros","Capturas"],tools:["Benchmark","Almacenamiento","Diagnóstico"]}};
for(const lang of ["fr","en","es"]){const p=page(NOW);feed(p,lang,true);
  const tabs=p.ids.tabs.children.filter(c=>c.className==="tab").map(c=>c.textContent);ok(J(tabs)===J(PAGES[lang]),lang+" pages: "+J(tabs));
  for(const t of ["mods","part","tools"]){const s=p.R(`xsSubs.call(null)`)&&p.R(`(sec=tabSec(${J(t)}),zone="list",rcur=0,draw(),xsSubs().map(i=>XSUBN[SECS[i].id]?T(XSUBN[SECS[i].id]):txt(SECS[i].name)))`);
    ok(J(s)===J(SUBS[lang][t]),lang+" "+t+" sections: "+J(s));
    const pills=p.ids["xs-st"].children.filter(c=>/xst/.test(c.className)).map(c=>c.textContent);ok(J(pills)===J(SUBS[lang][t]),lang+" "+t+" strip under the title: "+J(pills));}
  ok(p.R(`SECS.find(s=>s.id==="diag").rows.map(r=>r.id).filter(i=>!/^dg[:_]/.test(i)).join()`)==="report,sysinfo,padinfo,xw_redo",lang+" Diagnostic: the report, the PC, the pads (lot x-partie adds its checks and the logs; lot x-fin « Refaire la configuration »)");
  ok(p.R(`SECS.find(s=>s.id==="reco").rows.length`)>=1&&p.R(`SECS.find(s=>s.id==="reco").rows.every(r=>r.info)`),lang+" Recommandés: said empty for now");
  ok(p.R(`SECS.filter(s=>s.tab==="set").map(s=>s.id).join()`)==="perf,rt,game,kb,sys,xrfind",lang+" Réglages: its groups (lot x-regl: the six by task, those with lines, then the search) "+p.R(`SECS.filter(s=>s.tab==="set").map(s=>s.id).join()`));
  ok(p.R(`SECS.filter(s=>s.tab==="eng").length`)===1,lang+" Moteurs: no sections");
  for(const k of Object.keys(p.R("I18N.fr")).filter(k=>/^xs/.test(k)))ok(p.R(`I18N.${lang}[${J(k)}]`)&&(lang==="fr"||p.R(`I18N.${lang}[${J(k)}]!==I18N.fr[${J(k)}]`)||/^xs(Mods|Bench|Acts|Menu|Section)$/.test(k)),lang+" text "+k);}

// 3. L1 R1 the pages, from any section; L2 R2 the sections, the engine on Jouer, nothing on Moteurs; PageUp PageDown the same.
{const p=page(NOW);feed(p,"fr",true);const walk=[];for(let i=0;i<6;i++){walk.push(tab(p));p.R("nav('rb')");}ok(walk.join()==="home,eng,mods,set,part,tools","R1 walks the pages: "+walk);
  p.R("nav('lb')");ok(tab(p)==="part","L1 back");
  // Ma partie: Sauvegardes → Succès → Captures, stopping at the end; back.
  p.R("sec=tabSec('part');zone='list';rcur=0;draw()");const w2=[where(p)];p.R("nav('r2')");w2.push(where(p));p.R("nav('r2')");w2.push(where(p));p.R("nav('r2')");w2.push(where(p));
  ok(w2.join()==="saves,ach,shot,shot","R2 through Ma partie: "+w2);p.R("nav('l2')");ok(where(p)==="ach","L2 back: "+where(p));
  p.R("nav('rb');nav('lb')");ok(where(p)==="ach","a page left and come back to: its section seen last "+where(p));
  // Outils and Mods; Réglages by its groups.
  p.R("sec=tabSec('tools');draw();nav('r2');nav('r2')");ok(where(p)==="diag","Outils to Diagnostic: "+where(p));
  p.R("sec=tabSec('mods');draw();nav('r2')");ok(where(p)==="reco","Mods to Recommandés: "+where(p));
  p.R("sec=tabSec('set');zone='groups';draw();nav('r2')");ok(where(p)==="rt"&&p.R("zone")==="groups","Réglages: R2 the next group "+where(p));
  // Moteurs: nothing.
  p.R("sec=tabSec('eng');zone='list';rcur=0;draw()");const e0=p.R("S.display.engine_run||''"),s0=where(p);p.R("nav('r2');nav('l2')");ok(where(p)===s0&&p.R("S.display.engine_run||''")===e0,"Moteurs: L2 R2 change nothing");
  // Jouer: the next engine installed each time, round, the wipe told its way; L2 the other way.
  p.R("sec=0;zone='list';rcur=0;draw()");p.R("S.display.engine_run='larp';rebuild()");const seen=[];for(let i=0;i<4;i++){p.R("nav('r2')");seen.push(p.R("S.display.engine_run"));}
  ok(seen.join()==="vodka,bogdy,mandy,larp","Jouer: R2 the engines installed in turn: "+seen);ok(p.R("EDIR[0]")===1,"the wipe goes right");
  p.R("nav('l2')");ok(p.R("S.display.engine_run")==="mandy"&&p.R("EDIR[0]")===-1,"L2 back, the wipe left");
  ok(p.ids["xp-n"].textContent==="Mandy"&&p.ids["xp-c"].textContent===T(p,"xsOneOf",4,4),"the plate: "+p.ids["xp-n"].textContent+" "+p.ids["xp-c"].textContent);
  // The keyboard: PageUp PageDown are L2 R2 (and no more a page), P the friends.
  p.R("sec=SECS.findIndex(s=>s.id==='saves');zone='list';rcur=0;draw()");p.key("PageDown");ok(where(p)==="ach"&&tab(p)==="part","PageDown: the next section, same page "+where(p));
  p.key("PageUp");ok(where(p)==="saves","PageUp: back "+where(p));p.R("sec=0;draw()");p.key("PageDown");ok(p.R("S.display.engine_run")==="larp","PageDown on Jouer: the engine");
  p.key("e");ok(tab(p)==="eng","E still the next page");p.key("p");ok(p.R("XS.kind")==="friends","P: the friends");p.key("P");ok(!p.R("XS.kind"),"P again closes them");
  // The top bar's nodes stay through a section's change and an engine's.
  p.R("sec=tabSec('part');zone='list';draw()");const k0=p.ids.tabs.children.slice();p.R("nav('r2')");const k1=p.ids.tabs.children.slice();
  p.R("sec=0;draw();nav('r2')");const k2=p.ids.tabs.children.slice();ok(k0.length>5&&k1.every((c,i)=>c===k0[i])&&k2.every((c,i)=>c===k0[i]),"the top bar's nodes kept");
  const t0=p.ids["xs-st"];p.R("sec=tabSec('tools');draw();nav('r2')");ok(p.ids["xs-st"]===t0,"the strip under the title kept too");}

// 4. □ the quick settings: the lines of Réglages, written the same way; ○ or □ closes them.
{const p=page(NOW);feed(p,"fr",true);p.R("sec=tabSec('part');zone='list';rcur=0;draw();nav('mute')");ok(p.R("XS.kind")==="quick","□ on Ma partie: the quick settings");
  const ids_=p.R("XS.items.map(x=>x.id)");ok(["xq:console","xq:upscaler","xq:upscaler_mode","xq:frame_generation","xq:frame_rate","xq:snd","xs_all"].every(i=>ids_.includes(i)),"its lines: "+J(ids_));
  p.R("XS.cur=XS.items.findIndex(x=>x.id==='xq:upscaler')");p.sent.length=0;p.R("nav('right')");const a=p.sent.find(m=>m.cmd==="larp_set");
  ok(a&&a.key==="upscaler"&&a.value==="dlss","▶ writes the value as Réglages does: "+J(p.sent));
  const q=page(NOW);feed(q,"fr",true);q.sent.length=0;q.R(`SECS.find(s=>s.id==="perf").rows.find(r=>r.id==="upscaler").set("dlss")`);const b=q.sent.find(m=>m.cmd==="larp_set");
  ok(b&&J(b)===J(a),"the same message from Réglages: "+J(b));
  ok(p.R(`SECS.find(s=>s.id==="perf").rows.find(r=>r.id==="upscaler").get()`)==="dlss","Réglages shows it");
  p.R("XS.cur=XS.items.findIndex(x=>x.id==='xq:console')");const c0=p.R("S.console");p.R("nav('left')");ok(p.R("S.console")!==c0,"the preset changed: "+p.R("S.console")); // lot x-regl: ◀ ▶ stop at the ends (Series X is the last)
  p.R("XS.cur=XS.items.findIndex(x=>x.id==='xq:snd')");const m0=p.R("MUTE");p.R("nav('right')");ok(p.R("MUTE")!==m0,"the launcher's sounds");
  p.R("nav('b')");ok(!p.R("XS.kind")&&where(p)==="saves","○ closes them where the page was");
  p.R("nav('mute');XS.cur=XS.items.findIndex(x=>x.id==='xs_all');nav('a')");ok(tab(p)==="set"&&!p.R("XS.kind"),"All the settings: Réglages");}

// 5. △ the actions of what has the focus.
{const p=page(NOW);feed(p,"fr",true);p.R("S.display.engine_run='vodka';sec=0;zone='list';rcur=0;rebuild()");
  p.R("nav('min')");ok(p.R("XS.kind")==="acts"&&p.R("XS.items[0].id")==="xp_nomods"&&p.R("XS.items[1].id")==="xs_other"&&p.R("XS.title")==="Vodka","△ on Jouer (lot x-pages): without the mods first, another engine, Vodka's actions "+p.R("XS.items.map(x=>x.id).join()"));
  ok(p.R("XS.items.some(x=>x.id==='vodkarm')")&&p.R("XS.items.some(x=>x.id==='engbeta')"),"Vodka's own lines among them");
  ok(p.R("XS.items[0].label()")===T(p,"xpNoMods"),"a start without the mods (lot x-pages), said");
  p.R("XS.cur=1;nav('a')");ok(p.R("XS.items.map(x=>x.id).join()")==="xs_p:larp,xs_p:vodka,xs_p:bogdy,xs_p:mandy","another engine: the four "+p.R("XS.items.map(x=>x.id).join()"));
  p.R("XS.cur=2");p.sent.length=0;p.R("nav('a')");const l=p.sent.find(m=>m.cmd==="launch");ok(l&&l.engine==="bogdy"&&p.R("S.display.engine_run")==="vodka","starts Bogdy this once, the choice kept: "+J(l));
  p.host({type:'finished',code:0,seconds:1});p.host({type:'idle'});p.R("RUN=false;xsClose(true)");
  p.R("sec=tabSec('eng');zone='list';rcur=SECS[sec].rows.findIndex(r=>r.ecard==='mandy');draw();nav('min')");
  ok(p.R("XS.title")==="Mandy"&&p.R("XS.items.some(x=>x.id==='mgrm')")&&p.R("XS.items.some(x=>x.id==='mgwarm')"),"△ on Mandy's card: its actions "+p.R("XS.items.map(x=>x.id).join()"));p.R("nav('min')");ok(!p.R("XS.kind"),"△ again closes");
  p.R("sec=tabSec('part');draw();nav('r2');nav('r2');zone='list';rcur=SECS[sec].rows.findIndex(r=>/^shot:/.test(r.id));draw();nav('min')");
  ok(p.R("XS.items[0].id")==="xs_del","△ on a capture: Supprimer, first");p.R("nav('a')");ok(p.R("!!ASK"),"asked first");p.R("askEnd(false)");
  p.R("sec=tabSec('set');zone='groups';draw();nav('min')");ok(!p.R("XS.kind"),"△ on Réglages: nothing");
  // ○ on Jouer: the launcher's menu, the logo opens it too.
  p.R("sec=0;zone='list';rcur=0;draw();nav('b')");ok(p.R("XS.kind")==="menu"&&p.R("XS.items.map(x=>x.id).join()")==="xs_min,xs_snd,xs_news,xs_help,xs_quit","○ on Jouer: the menu "+p.R("XS.items.map(x=>x.id).join()"));p.R("nav('b')");
  ok(/br\.onclick=\(\)=>\{if\(!xsBusy\(\)&&!XS\.kind\)xsMenu\(\);\}/.test(NOW),"the logo opens the menu (in the browser; the test page has no logo)");}

// 6. The friends from every page, by Create / View (pad 8) and P; the chip at the top.
{const p=page(NOW);feed(p,"fr",true);for(const t of ["home","eng","mods","set","part","tools"]){p.R(`sec=tabSec(${J(t)});zone="list";rcur=0;draw();nav("share")`);
    ok(p.R("XS.kind")==="friends"&&/Mathis/.test(p.ids["xs-l"].innerHTML),"the friends from "+t);p.R("nav('b')");ok(!p.R("XS.kind")&&tab(p)===t,"○ back on "+t);}
  ok(/c\.id="xsfchip"/.test(NOW)&&/c\.onclick=\(\)=>\{if\(!xsBusy\(\)\)\{POP=null;xsFriends\(\);\}\}/.test(NOW),'the chip "who plays" at the top opens them (drawn in the browser only)');
  p.R("padLook&&0");}

// 7. The key bar of each page.
{const p=page(NOW);feed(p,"fr",true);const bar=()=>p.R("xfBar()").map(([b,w])=>b+":"+w).join(" | ");
  const W={home:"a:Jouer | b:Menu | y:Actions | x:Réglages rapides | lr:Pages | l2:Moteur",eng:"a:"+T(p,"hChoose")+" | b:Retour | y:Actions | x:Réglages rapides | lr:Pages",
    part:"a:"+T(p,"hChoose")+" | b:Retour | x:Réglages rapides | lr:Pages | l2:Section",set:"a:Ouvrir | b:Retour | x:Réglages rapides | lr:Pages | l2:Groupe"};
  p.R("S.display.engine_run='larp';sec=0;zone='list';rcur=0;rebuild()");ok(bar()===W.home,"Jouer: "+bar());
  p.R("sec=tabSec('eng');zone='list';rcur=SECS[sec].rows.findIndex(r=>r.ecard==='vodka');draw()");const be=bar();ok(/^a:[^|]+ \| b:Retour \| y:Actions \| x:Réglages rapides \| lr:Pages$/.test(be)&&!/l2:/.test(be),"Moteurs, no L2 R2: "+be);
  p.R("sec=tabSec('part');zone='list';rcur=0;draw()");const bp=bar();ok(/ \| lr:Pages \| l2:Section$/.test(bp),"Ma partie: "+bp);
  p.R("sec=tabSec('set');zone='groups';draw()");ok(bar()===W.set,"Réglages: "+bar());
  p.R("sec=tabSec('tools');zone='list';rcur=0;draw()");ok(/l2:Section$/.test(bar()),"Outils: "+bar());
  const one=page(NOW);feed(one,"fr",false);one.R("sec=0;zone='list';rcur=0;draw()");ok(!/l2:/.test(one.R("xfBar()").map(([b,w])=>b+":"+w).join()),"Jouer with one engine: no L2 R2");}

// 8. ✕ on an engine's card: the engine that starts (engine_run written, the wipe, a notice); on the current one, back to Jouer.
for(const lang of ["fr","en","es"]){const p=page(NOW);feed(p,lang,true);p.R("S.display.engine_run='larp';sec=tabSec('eng');zone='list';rcur=SECS[sec].rows.findIndex(r=>r.ecard==='bogdy');rebuild();draw()");
  p.sent.length=0;p.R("nav('a')");ok(p.R("S.display.engine_run")==="bogdy"&&p.sent.some(m=>m.cmd==="save"&&m.settings.display.engine_run==="bogdy"),lang+" ✕ on Bogdy's card: Bogdy starts, saved");
  ok(p.ids.status.textContent===T(p,"xsNowEng","VIctory Bogdy"),lang+" told: "+p.ids.status.textContent);
  ok(p.R("ROWEL.find(d=>d&&d.engine==='bogdy')").classList.contains("chosen"),lang+" its card the current one");
  p.R("rcur=SECS[sec].rows.findIndex(r=>r.ecard==='bogdy');draw();nav('a')");ok(tab(p)==="home",lang+" ✕ on the current engine's card: Jouer");
  // Ask each time: still a value, in Réglages › Jeu, and a start then asks.
  const r=`SECS.find(s=>s.id==="game").rows.find(r=>r.id==="engrun")`;ok(p.R(`${r}.opts().map(o=>o[0]).join()`).startsWith(","),lang+" ask each time among its values: "+p.R(`${r}.opts().map(o=>o[0]).join()`));
  p.R(`${r}.set("")`);ok(p.R("S.display.engine_run")==="",lang+" set");p.R("sec=0;rcur=0;zone='list';rebuild()");ok(p.ids["xp-n"].textContent===T(p,"engRunAsk"),lang+" the plate says it");
  p.sent.length=0;p.R("play()");ok(!p.sent.some(m=>m.cmd==="launch"),lang+" a start then asks first");}

// 9. The first start, the tour and the game over the launcher keep their way: the tour still finds its sections; over the game
// B still goes back to it and no window opens.
{const p=page(NOW);feed(p,"fr",true);p.R("tourStart(false)");ok(!!p.R("TOUR"),"the tour starts");for(let i=0;i<30&&p.R("TOUR");i++)p.R("nav('a')");ok(!p.R("TOUR"),"and ends");
  p.host({type:"running"});p.host({type:"overlay",mode:"home"});p.R("sec=0;zone='list';draw()");p.sent.length=0;p.R("nav('b')");ok(!p.R("XS.kind")&&p.sent.some(m=>m.cmd==="overlay"),"over the game B goes back to it");
  p.R("nav('min')");ok(!p.R("XS.kind"),"over the game: no actions on Jouer");}

if(bad.length){console.log(bad.join("\n"));process.exit(1);}
console.log("NO PROBLEMS");
