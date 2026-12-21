// The last lot (x-fin): the first configuration in each state, Jouer with no engine, the words (one glossary in three languages,
// the engines spelled one way, none in brackets), the Spanish of the engines' own options, the motion (the engine's wipe taking
// the page as it was, the focus frame still on a redraw that changes nothing, less motion honoured), the dead styles gone, the lot's
// notes (a conflict naming the other mod once, the former engines' runs put away, frame generation as a segment), and nothing lost
// since the page this lot started from (90834b9).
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
// The page before this lot: the commit it started from (90834b9).
const BEFORE=(()=>{for(const r of ["90834b9","HEAD"])try{return [r,execFileSync("git",["show",r+":launcher/ui/dash.html"],{cwd:path.join(__dirname,".."),encoding:"utf8",maxBuffer:64<<20,stdio:["ignore","pipe","ignore"]})];}catch(e){}})();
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
const open=p=>p.R(`!!SETUP&&$("setup").classList.contains("show")`),items=p=>p.R("SUI.map(x=>x.id).join()"),step=p=>p.R("XW.step");
const F=(engine,folder,version,saves)=>({engine,folder,short:folder,version,saves,settings:true,keys:false,cache:0,same:false,from:"theirs"});
const go=(p,id)=>{p.R(`SUF=SUI.findIndex(x=>x.id===${J(id)})`);ok(p.R("SUF")>=0,"item "+id+" in "+items(p));p.R(`nav("a")`);};
const all=e=>[e.textContent||"",e._h||""].concat((e.children||[]).map(all)).join(" ");

// 1. The first configuration, from its engines' screen, in each state the search can end in.
for(const [what,finds,want] of [
  ["all found",[F("larp","D:\\Larp","city-1.4-1",true),F("vodka","D:\\VODKA","v0.8.1",true),F("bogdy","E:\\b","v3.0.1",true),F("mandy","C:\\Mandy","v2.1.2",false)],/^tk:0,sv:0,tk:1,sv:1,tk:2,sv:2,tk:3,sv:3,again,pick/],
  ["some found",[F("vodka","D:\\VODKA","v0.8.1",true)],/^tk:0,sv:0,again,pick,in:larp,dir:larp,in:bogdy|^tk:0,sv:0,again,pick,in:larp,dir:larp/],
  ["none found",[],/^again,pick,in:larp,dir:larp,in:vodka,dir:vodka/]]){
  const p=page(NOW);p.host({type:"init",settings:{console:"series-x",display:{lang:"fr",news_seen:"9.9.9",tour:"done"},overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
  p.host({type:"engine",source:"",tag:"",installed:false,suggest:"city-nv",vodka:{installed:false,tag:""}});p.host({type:"game",exe:"C:\\g\\x.exe",ok:true});
  p.R("xwOpen(2,true)");p.host({type:"detected",capped:false,finds});
  ok(open(p)&&step(p)===2,what+": the engines' screen");ok(want.test(items(p)),what+": "+items(p));
  // Nothing found and nothing downloaded for an engine found: no install line for it.
  finds.forEach(f=>ok(!items(p).split(",").includes("in:"+f.engine),what+": no download for "+f.engine));
  if(finds.length){p.R(`SUF=SUI.findIndex(x=>x.id==="sv:0")`);p.R(`nav("left")`);ok(!p.R("XW.pick[0].saves"),what+": saves switched off");
    p.sent.length=0;go(p,"next");const m=p.sent.find(m=>m.cmd==="engine_import")||{};ok(m.saves==="leave"&&m.engine===finds[0].engine,what+": imported, saves left "+J(m));}
  else{p.sent.length=0;go(p,"pick");ok(p.sent.some(m=>m.cmd==="engine_import"&&m.from==="pick"),"none found: a folder chosen by hand "+J(p.sent));}}
// Skipped once, done once: never again by itself; reachable again from the launcher's menu (Aide et premiers pas) and Diagnostic.
{const p=page(NOW);feed(p,"fr",true);p.R("S.display.setup='';xwOpen(1,true)");ok(open(p),"opened");p.R("xwSkipAsk()");p.R("askEnd(true)");
  ok(!open(p)&&p.R("S.display.setup")==="done","skipped: marked done");p.R("layersNext&&layersNext()");ok(!open(p),"skipped: not again");
  p.R("xwHelp()");ok(p.R("!!ASK"),"Aide et premiers pas: its question");p.R("askEnd(true)");ok(open(p)&&step(p)===1,"Refaire la configuration: opened again");
  p.R("setupClose(true)");ok(p.R("SECS.find(s=>s.id==='diag').rows.some(r=>r.id==='xw_redo')"),"Diagnostic: Refaire la configuration");}
// 2. Jouer with no engine: the mockup's state and its one button.
{const p=page(NOW);p.host({type:"init",settings:{console:"series-x",display:{lang:"fr",news_seen:"9.9.9",tour:"done",setup:"done"},overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
  p.host({type:"engine",source:"",tag:"",installed:false,suggest:"city-nv",offer:false,vodka:{installed:false,tag:""}});p.host({type:"game",exe:"C:\\g\\x.exe",ok:true});p.R("sec=0;rebuild();draw()");
  ok(p.R("homeState()[0]")==="hsNoEngine"&&p.R("SECS[0].rows[0].id")==="xwchoose","no engine: "+p.R("SECS[0].rows.map(r=>r.id).join()"));
  ok(T(p,"xwVNone")&&/CHOISIR UN MOTEUR|Choisir un moteur/i.test(p.R("txt(SECS[0].rows[0].label)")),"its button "+p.R("txt(SECS[0].rows[0].label)"));
  p.R("SECS[0].rows[0].act()");ok(open(p)&&step(p)===2,"the engines' screen");}

// 3. The words. Every text of the three languages (the news card and the versions' texts apart, which tell the past as it was).
const KEEP=new Set(["newsText"]);
const texts=(p,l)=>{const o=[];for(const n of ["I18N","LTXT","LVAL"]){const d=p.R(n)[l];for(const k in d)if(!KEEP.has(k))[].concat(d[k]).forEach(v=>{if(typeof v==="string")o.push([n+"."+k,v]);});}return o;};
{const p=page(NOW);feed(p,"fr",true);
  const FORBID={fr:[/\bSystème\b/,/\bAccueil\b/,/\baccueil\b/,/\bContrôles\b/,/réchauff/i,/\bupscaler\b/i,/frame generation/i,/\bfps\b/,/tutoriel/i],
    en:[/\bSystem\b/,/\bHome\b(?! button)/,/[Ww]arm-?up/,/\bWarm\b/,/\bupscaler\b/i,/tutorial/i],
    es:[/\bSistema\b/,/\bInicio\b(?! (no probado|de \{0\}))/,/recalent/i,/\bupscaler\b/i,/fotogramas/i,/tutorial/i]};
  const ALLOW=new Set(["I18N.kHome","I18N.mPauseAbout","I18N.trKeysX","I18N.xpCkUntested","I18N.vrAskUntested"]);   // the pad's Home button; a game that starts.
  for(const l of ["fr","en","es"]){const hit=texts(p,l).filter(([k,v])=>!ALLOW.has(k)&&FORBID[l].some(r=>r.test(v)));ok(!hit.length,l+" forbidden words: "+J(hit.slice(0,5)));
    const br=texts(p,l).filter(([k,v])=>/\((CTA )?(Larp|Vodka|Mandy|VIctory Bogdy|Bogdy|LarpCity)\)/.test(v));ok(!br.length,l+" an engine in brackets: "+J(br.slice(0,5)));
    const sp=texts(p,l).filter(([k,v])=>/Victory Bogdy|VICTORY BOGDY(?!")|\bVirage\b|\bVIRAGE\b|\bLARP\b|\bMANDY\b/.test(v));ok(!sp.length,l+" engines spelled: "+J(sp.slice(0,5)));}
  // The page's names in their order, as the mockup writes them.
  ok(J(["xsPlay","xsEng","xsMods","xsSet","xsPart","xsTools"].map(k=>T(p,k)))===J(["Jouer","Moteurs","Mods","Réglages","Ma partie","Outils"]),"the six pages");
  ok(T(p,"warm")==="Préparer les shaders"&&T(p,"secSys")==="Launcher"&&T(p,"gLive","58","17")==="58 i/s · 17 ms par image","the glossary in French");
  p.R("S.display.lang='en';relang()");ok(p.R("LTXT.en.upscaler[0]")==="Upscaling"&&T(p,"warm")==="Prepare the shaders","the glossary in English");
  p.R("S.display.lang='es';relang()");ok(p.R("LTXT.es.upscaler[0]")==="Escalado"&&p.R("LTXT.es.frame_generation[0]")==="Generación de imágenes"&&T(p,"warm")==="Preparar los shaders","the glossary in Spanish");}
// The engines' own options in Spanish: every label French had, its values too (no English left where Spanish was asked).
{const p=page(NOW);const LFR=p.R("LFR"),LES=p.R("LES"),LVES=p.R("LVES"),LVFR=p.R("LVFR");
  const miss=Object.keys(LFR).filter(k=>!p.R("LTXT.es")[k]&&!(LES[k]&&LES[k][0]&&LES[k][1]));ok(!miss.length,"Spanish for the engines' options: missing "+miss.slice(0,8));
  const vm=Object.keys(LVFR).filter(k=>!p.R("LVAL.es")[k]&&!LVES[k]);ok(!vm.length,"Spanish values: missing "+vm.slice(0,8));
  const k=Object.keys(LES).find(x=>!p.R("LTXT.es")[x]);feed(p,"es",false);
  p.host({type:"larp_settings",items:[item(k,"other","default",["default",Object.keys(LVES)[0]])]});p.R("rebuild()");
  const r=p.R(`(()=>{const r=SECS.flatMap(s=>s.rows).find(r=>r.id===${J(k)});return r?[r.label,r.opts()[1][1]]:null;})()`);
  ok(r&&r[0]===LES[k][0]&&r[1]===LVES[Object.keys(LVES)[0]],"an option in Spanish on its line: "+J(r));}

// 4. The motion. The engine's change made inside the wipe: the picture taken before it still names the old engine.
{const p=page(NOW);feed(p,"fr",true);p.R("S.display.engine_run='larp';rebuild();draw()");
  p.R(`S.display.dash_motion="";SHOWN=true;INTRO=false;globalThis.__vt=[];document.startViewTransition=cb=>{const seen=$("echip-t").textContent;__vt.push({seen,cb});return {finished:new Promise(()=>{}),skipTransition(){}};};`);
  p.R("xsEngStep(1)");const v=p.R("__vt.map(x=>x.seen)");ok(v.length===1&&v[0]==="Larp","the wipe starts on the old page: "+J(v));
  ok(p.R("S.display.engine_run")==="larp","not changed before the picture");p.R("__vt[0].cb()");
  ok(p.R("S.display.engine_run")==="vodka"&&p.R("document.documentElement.classList.contains('ewipe')"),"changed inside it, the wipe on");
  p.R("EW=null;document.documentElement.classList.remove('ewipe');__vt.length=0;S.display.dash_motion='reduced'");p.R("xsEngStep(1)");
  ok(!p.R("__vt.length")&&p.R("S.display.engine_run")==="bogdy","less motion: at once, no wipe");}
// The styles: during the wipe nothing fades its colours on its own; less motion turns the movements off; the dead styles gone.
{const css=fs.readFileSync(path.join(__dirname,"../ui/dash.html"),"utf8");
  ok(/html\.ewipe \*,html\.ewipe \*::before,html\.ewipe \*::after\{transition:none!important\}/.test(css),"no colour fade inside the wipe");
  ok(/html\[data-motion="reduced"\],html\[data-motion="none"\]\{--t-hov:0ms;--t-focus:0ms;--t-value:0ms;--t-page:0ms;--t-card:0ms\}/.test(css)&&/prefers-reduced-motion:reduce\)\{:root\{--t-hov:0ms/.test(css),"less motion: the durations at zero");
  // The cards and panes of the Moteurs page of before: no element wears these classes any more (the script names none), so
  // their styles went with them.
  for(const c of ["ecard","ecards","epane","erest","eside","echp","eword","efacts","ename","ewho"]){
    ok(!new RegExp("[\"'` ]"+c+"[\"'` ]|class=\"[^\"]*\\b"+c+"\\b").test(NOW),c+": named by the script");ok(!new RegExp("\\."+c+"\\b").test(css.slice(0,css.lastIndexOf("<script>"))),c+": its styles still there");}}
// The focus frame: a redraw that changes nothing does not move it (less than half a pixel is no move); a real move does.
{const p=page(NOW);feed(p,"fr",true);p.R("sec=SECS.findIndex(s=>s.id==='perf');zone='list';rcur=0;draw()");
  p.R(`(()=>{const h=$("xfr");h.children.length=0;for(let i=0;i<8;i++)h.appendChild(document.createElement("i"));})()`);
  const tr=()=>p.R("[...$('xfr').children].map(e=>e.style.transform).join('|')");p.R("xfPlace()");const t0=tr();ok(/translate/.test(t0),"the frame placed "+t0.slice(0,60));
  const nudge=d=>p.R(`[...$("xfr").children].forEach(e=>e.style.transform=e.style.transform.replace(/translate\\(([-\\d.]+)px/,(m,x)=>"translate("+(+x+${d}).toFixed(1)+"px"))`);
  nudge(.2);const t1=tr();p.R("xfPlace()");ok(tr()===t1,"a redraw that changes nothing: kept where it was");
  nudge(5);p.R("xfPlace()");ok(tr()===t0,"a real move: placed again");}
// 5. The lot's notes. A conflict names the other mod once, with what clashes on which engines.
{const p=page(NOW);feed(p,"fr",true);const m={id:"a",name:"A",conflicts:[{kind:"key",key:"F7",engine:"larp",ids:["a","file:Free camera"]},{kind:"key",key:"F7",engine:"vodka",ids:["a","file:Free camera"]}]};
const s=p.R(`xmSub(${J(m)})`);
  ok(s[0]==="Conflit avec Free camera : même touche (F7) sur Larp et Vodka"&&s[1]==="warn","the conflict: "+J(s));}
// The former engines' runs: put away from the comparison, shown by « Voir les anciens moteurs ».
{const p=page(NOW);feed(p,"fr",false);p.R(`VR.runs=[{engine:"larp",status:"complete",fps:60,track:VR.track,track_sha256:"x",at:"2026-12-01",passes:[]},{engine:"vodka",status:"complete",fps:70,track:VR.track,track_sha256:"x",at:"2026-12-02",passes:[]}];`);
  ok(J(p.R("xbOld()"))===J(["vodka"]),"Vodka uninstalled: a former engine");const h=p.R("xpCmpHtml()");
  ok(!/Vodka<\/b>/.test(h)&&/xpold/.test(h)&&/Voir les anciens moteurs/.test(h),"put away "+h.slice(0,0));
  p.R("XBOLD=true");ok(/Vodka<\/b>/.test(p.R("xpCmpHtml()")),"shown on asking");
  p.R("sec=SECS.findIndex(s=>s.id==='bench');rcur=0;zone='list'");ok(p.R("(xpActs()||{items:[]}).items.some(x=>x.id==='xb_old')"),"△: its line");}
// Génération d'images as a segment where it fits, its default shortened; the four engines in the shaders' question.
{const p=page(NOW);feed(p,"fr",true);const r="SECS.flatMap(s=>s.rows).find(r=>r.id==='frame_generation')";
  ok(p.R(`xrKind(${r})`)==="seg"&&p.R(`xrOpts(${r})[0][1]`)==="Par défaut","frame generation: "+p.R(`xrKind(${r})`));
  p.R("PLAYENG='';WPICK='';S.display.engine_run='';WARMING=false;RUN=false;xsClose&&XS.kind&&xsClose(true)");p.R("startWarm()");
  ok(p.R("XS.kind")==="acts"&&J(p.R("XS.items.map(x=>x.id)"))===J(["xw_w:larp","xw_w:vodka","xw_w:bogdy","xw_w:mandy"]),"four engines to prepare: "+J(p.R("XS.items&&XS.items.map(x=>x.id)")));}

// 6. Nothing lost since the page this lot started from: every line of before is a line now, one engine and four, each language;
// what this lot retires is said here and in POURQUOI.md.
const RETIRED=new Set(["einst","vinst","eatt"]);   // Jouer with no engine: one « Choisir un moteur » (xwchoose), as the mockup.
for(const four of [false,true])for(const lang of ["fr","en","es"]){const a=page(OLD),b=page(NOW);feed(a,lang,four);feed(b,lang,four);
  const ids=p=>new Set(p.R("SECS.flatMap(s=>s.rows.map(r=>r.id))"));const A=ids(a),B=ids(b);
  const lost=[...A].filter(x=>!B.has(x)&&!RETIRED.has(x));ok(!lost.length,lang+(four?" four":" one")+": lines lost "+lost.join());}
ok(PINNED,"the page of 90834b9 read from git");

if(bad.length){console.log("PROBLEMS:");bad.forEach(b=>console.log(b));process.exit(1);}else console.log("NO PROBLEMS");
