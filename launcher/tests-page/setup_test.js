// The first configuration: opened after the tour of the very first start, at a start with the game or the engine missing (once),
// and from Système; its three steps and where each stands, the host commands each uses (pick_game, engine_update, the engine's choice
// saved), the install followed by its steps, Terminer only once the game is found and the engine installed, Plus tard always.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8"),html=fs.readFileSync(__dirname+"/../ui/dash.html","utf8");
function el(id){const e={id,_t:"",className:"",children:[],_q:{},_a:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{setProperty(){}},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:100,top:100,right:400,bottom:200,width:300,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},
  contains(x){return x===this||this.children.some(c=>c.contains&&c.contains(x))},
  setAttribute(k,v){this._a[k]=String(v)},getAttribute(k){return k in this._a?this._a[k]:null},removeAttribute(k){delete this._a[k]},scrollIntoView(){},nextSibling:{nodeValue:"?"}};return e;}
function page(o){o=o||{};const ids={};const root=el("html");
  const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:root,hasFocus:()=>true,hidden:false};
  const sent=[],L={},timers=[];
  const ctx={document,navigator:{language:"fr-FR",getGamepads:()=>o.pads||[],keyboard:{getLayoutMap:()=>({then(){}})}},window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
    addEventListener(t,f,c){(L[t]=L[t]||[]).push({f,cap:c===true||!!(c&&c.capture)});},requestAnimationFrame(){},setInterval(){},
    setTimeout(f,ms){timers.push({f,ms});return timers.length;},clearTimeout(i){if(timers[i-1])timers[i-1].f=null;},performance:{now:()=>0},AudioContext:function(){throw 0},console};
  if(o.motion!==undefined)ctx.matchMedia=()=>({matches:!o.motion});
  document.addEventListener=ctx.addEventListener;ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  const R=c=>vm.runInContext(c,ctx),host=m=>ctx.window.host(m);
  return {R,ids,sent,L,host,
    // Every timer due so far, those they set included.
    run(){for(let n=0;n<20;n++){const due=timers.filter(t=>t.f);if(!due.length)break;due.forEach(t=>{const f=t.f;t.f=null;f();});}},
    start(d,eng,running){host({type:"init",settings:{console:"series-s",display:d||{},overrides:{}},root:"C:\\g",running:!!running,played:0});
      host(Object.assign({type:"engine",source:"",tag:"",warm:false,installed:false,suggest:"city-nv"},eng||{}));host({type:"game",exe:"C:\\g\\game_scarlett_master.exe",ok:true});},
    fire(t,e){e=Object.assign({stopped:false,preventDefault(){},stopPropagation(){this.stopped=true},stopImmediatePropagation(){this.stopped=true}},e||{});
      for(const l of (L[t]||[]).filter(l=>l.cap).concat((L[t]||[]).filter(l=>!l.cap))){if(e.stopped)break;l.f(e);}return e;}};}
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);},J=x=>JSON.stringify(x);
const open=p=>p.R(`SETUP&&$("setup").classList.contains("show")`),items=p=>p.R("SUI.map(x=>x.id).join()"),focus=p=>p.R("SUI[SUF].id");
// Every text of the window, its steps' states with them.
const all=e=>[e.textContent||"",e._h||""].concat((e.children||[]).map(all)).join(" "),text=p=>all(p.ids["su-list"])+" "+all(p.ids["su-foot"]);
const steps=p=>p.ids["su-list"].children.map(s=>s.className.replace("su-step ","")).join();
const cmds=p=>p.sent.map(m=>m.cmd);
// The host's answer to a look (lot m-detect): nothing found; an install asked, nothing found, then its download chosen.
const none=p=>p.host({type:"detected",finds:[],capped:false}),want=p=>{none(p);p.R("ASK&&askEnd(true)");};
const GPU={type:"sysinfo",info:{cpu:"x",gpus:[{name:"Intel(R) UHD Graphics 770",vram_mb:128},{name:"NVIDIA GeForce RTX 4070",vram_mb:12282}],ram_mb:32768}};

ok(/<div class="setup" id="setup">/.test(html)&&/id="su-list"/.test(html)&&/id="su-foot"/.test(html),"the window's block");
ok(/\.setup\{[^}]*rgba\(var\(--shade\)/.test(html)&&/\.setup \.box\{[^}]*var\(--lift\)/.test(html)&&/prefers-reduced-motion:reduce\)\{\.setup\.show \.box,\.su-bar i\{animation:none\}/.test(html),"theme colours, less motion");

// The very first start: after the tour (skipped here), even with all done.
{const p=page();p.start({},{installed:true,source:"city-nv-cta",tag:"t",city:true});p.run();ok(!!p.R("TOUR")&&!open(p),"the tour first");
  p.R("tourEnd()");ok(open(p)&&steps(p)==="done,done,done"&&focus(p)==="end","then the window, all done, Terminer focused: "+steps(p)+" "+focus(p));
  ok(/Tout est prêt pour jouer/.test(text(p)),"says it is ready");
  p.R(`nav("a")`);ok(!open(p),"Terminer closes it");}

// A start with no engine (a player who has used the launcher): by itself, once; Plus tard closes it; next start again.
{const p=page();p.host(GPU);p.start({tour:"done",news_seen:"0.6.0"});p.run();ok(!p.R("TOUR")&&open(p),"no engine: opened by itself");
  ok(p.sent.filter(m=>m.cmd==="detect"&&!m.engine).length===1,"the four engines looked for once");none(p);ok(open(p)&&!p.R("DET.show"),"nothing found: the window as it was");
  ok(steps(p)==="done,todo,pick"&&focus(p)==="install","steps "+steps(p)+", focus "+focus(p));
  const t=text(p);ok(/Carte graphique détectée : NVIDIA GeForce RTX 4070/.test(t)&&/Version préparée pour elle : LarpCity NVIDIA/.test(t),"the card with the most memory and its build: "+t.slice(0,400));
  ok(/Installer CTA Larp fork/.test(t)&&/Conseillé pour ta carte/.test(t)&&/LarpCity d'origine/.test(t)&&/game_scarlett_master/.test(t),"the install and the choice");
  ok(/Dossier : C:\\g/.test(t),"the game's folder shown");
  ok(items(p)==="game,install,vinstall,detect,attach,src:city-nv,src:city-nv-cta,later,end","items "+items(p));
  // Terminer before it is ready: refused, the focus on what is to do.
  p.R(`SUF=SUI.findIndex(x=>x.id==="end")`);p.R(`nav("a")`);ok(open(p)&&focus(p)==="install","Terminer refused while the engine is missing");
  // The choice: the original, saved as the engine line of Système does, then installed by step 2.
  p.R(`SUF=SUI.findIndex(x=>x.id==="src:city-nv")`);p.sent.length=0;p.R(`nav("a")`);
  ok(p.R("S.display.larp_source")==="city-nv"&&cmds(p).includes("save")&&p.sent.some(m=>m.cmd==="engine_check"&&m.source==="city-nv"),"original chosen and saved "+J(cmds(p)));
  ok(/Installer LarpCity d.origine/.test(text(p))&&focus(p)==="src:city-nv","install line follows the choice "+focus(p)+" "+text(p).slice(0,900));
  p.R(`SUF=SUI.findIndex(x=>x.id==="install")`);p.sent.length=0;p.R(`nav("a")`);ok(p.sent.some(m=>m.cmd==="detect"&&m.engine==="larp"),"where it already is asked first");want(p);
  ok(p.sent.some(m=>m.cmd==="engine_update"&&m.source==="city-nv"),"install asks the host "+J(p.sent.map(m=>m.cmd+":"+(m.source||""))));
  ok(steps(p)==="done,busy,busy"&&/Téléchargement/.test(text(p))&&!items(p).includes("install"),"progress shown "+steps(p));
  p.sent.length=0;p.R(`nav("a")`);ok(!p.sent.some(m=>m.cmd==="engine_update"),"no second install meanwhile");
  p.host({type:"engine_step",step:"unpack"});ok(/su-prog/.test(J(p.ids["su-list"].children.map(s=>s.children[1].children.map(c=>c.className)))),"steps row");
  ok(p.R(`SUI.length`)>0&&/Décompression/.test(text(p)),"live step: unpack");
  p.host({type:"engine_done",error:"Téléchargement interrompu (connexion coupée ou trop lente)."});ok(/Téléchargement interrompu/.test(text(p))&&steps(p)==="done,todo,pick","a refusal said in the window");
  p.R(`SUF=SUI.findIndex(x=>x.id==="install")`);p.R(`nav("a")`);want(p);p.host({type:"engine_step",step:"install"});
  p.host({type:"engine_done",tag:"v1.3.0"});p.host({type:"engine",installed:true,source:"city-nv",tag:"v1.3.0",city:true,suggest:"city-nv"});
  ok(steps(p)==="done,done,done"&&/Installé : LarpCity d'origine v1.3.0/.test(text(p))&&focus(p)==="end","installed: all done "+steps(p)+" "+focus(p));
  // Chosen again: our fork, not the one installed: step 3 to do, with its own install.
  p.R(`SUF=SUI.findIndex(x=>x.id==="src:city-nv-cta")`);p.R(`nav("a")`);ok(steps(p)==="done,done,todo"&&items(p).includes("switch"),"the other engine chosen: to install "+items(p));
  p.sent.length=0;p.R(`SUI.find(x=>x.id==="switch").el.onclick()`);ok(p.sent.some(m=>m.cmd==="engine_update"&&m.source==="city-nv-cta"),"a click installs it");
  p.host({type:"engine_done",tag:"x"});p.host({type:"engine",installed:true,source:"city-nv-cta",tag:"x",city:true,suggest:"city-nv"});
  p.R(`nav("b")`);ok(!open(p),"B: later");p.host({type:"engine",installed:false,source:"",tag:"",suggest:"city-nv"});p.host({type:"game",exe:null,ok:false});p.run();ok(!open(p),"not again in the same start");
  p.start({tour:"done",news_seen:"0.6.0"});p.run();ok(open(p),"again at the next start while something is missing");
  p.fire("keydown",{key:"Escape",keyCode:27});ok(!open(p),"Escape: later");}

// The game missing: step 1 to do, the host's file dialog, the window updated when the host tells.
{const p=page();p.host({type:"init",settings:{console:"series-s",display:{tour:"done",news_seen:"0.6.0"},overrides:{}},root:"C:\\g",running:false});
  p.host({type:"engine",installed:true,source:"city-amd-cta",tag:"t",city:true,suggest:"city-amd"});p.host({type:"game",exe:"D:\\Old\\game_scarlett_master.exe",ok:false});p.run();
  ok(open(p)&&steps(p)==="todo,done,done"&&focus(p)==="game","game missing "+steps(p));ok(/n'existe plus : D:\\Old/.test(text(p)),"the exe that is gone");
  p.sent.length=0;p.R(`nav("a")`);ok(J(cmds(p))===J(["pick_game"])&&/Choisis l'exe du jeu dans la fenêtre/.test(text(p)),"the host's dialog "+J(cmds(p)));
  p.host({type:"game",exe:"E:\\GTA\\game_scarlett_master.exe",ok:true});ok(steps(p)==="done,done,done"&&/Dossier : E:\\GTA/.test(text(p))&&focus(p)==="game","found");}

// Not when all is there (not the first start); never over a running game, closed when one starts; from Système.
{const p=page();p.start({tour:"done",news_seen:"0.6.0"},{installed:true,source:"city-nv-cta",tag:"t",city:true});p.run();ok(!open(p),"all there: not by itself");
  const row=`SECS.find(s=>s.id==="sys").rows.find(r=>r.id==="setup")`;ok(p.R(row+".val()")==="Tout est prêt"&&p.R("SECS.find(s=>s.id==='sys').rows.findIndex(r=>r.id==='setup')")===p.R("SECS.find(s=>s.id==='sys').rows.findIndex(r=>r.id==='tour')")+1,"its line in Système");
  p.R(row+".act()");ok(open(p),"opened from Système");p.host({type:"running"});ok(!open(p),"closed when the game starts");
  p.R(row+".act()");ok(!open(p),"not over a running game");}
{const p=page();p.start({tour:"done",news_seen:"0.6.0"},null,true);p.run();ok(!open(p),"not at a start with the game running");}

// Intel Arc: the fork proposed with its warning.
{const p=page();p.start({tour:"done",news_seen:"0.6.0"},{suggest:"city-arc"});p.run();const t=text(p);
  ok(/Jamais essayé sur Intel Arc/.test(t)&&/Carte Intel Arc : cette version n'a jamais été essayée/.test(t)&&/LarpCity Intel Arc/.test(t)&&!/Conseillé pour ta carte/.test(t),"Arc warning");}

for(const l of ["en","es"]){const p=page();p.host(GPU);p.start({lang:l,tour:"done",news_seen:"0.6.0"});p.run();const t=text(p);
  ok(open(p)&&!/undefined|\{\d\}|\bsu[A-Z0-9]/.test(t+p.ids["su-title"].textContent+p.ids["su-sub"].textContent),l+" texts: "+t.slice(0,300));
  ok(p.ids["su-title"].textContent===(l==="en"?"First setup":"Primera configuración"),l+" title");}
// Our Larp build not offered for download: Vodka or an engine already there, no choice of a source, no update line.
{const p=page();p.start({tour:"done",news_seen:"0.6.0"},{offer:false});p.run();none(p);
  ok(open(p)&&items(p)==="game,vinstall,detect,attach,later,end"&&focus(p)==="vinstall","not offered: items "+items(p)+" focus "+focus(p));
  ok(/Installer Vodka/.test(text(p))&&!/LarpCity d'origine/.test(text(p)),"not offered: texts");
  p.R(`nav("b")`);const home=p.R("SECS[0].rows.map(r=>r.id).join()");ok(/vinst/.test(home)&&/eatt/.test(home)&&!/einst/.test(home),"not offered: home "+home);
  const sys=','+p.R("SECS.flatMap(s=>s.rows.map(r=>r.id)).join()")+',';ok(/edetect/.test(sys)&&!/engup|engbeta|,engine,/.test(sys)&&/vodka/.test(sys),"not offered: system "+sys);
  p.sent.length=0;p.R("SECS[0].rows.find(r=>r.id==='vinst').act()");p.R("ASK&&ASK.yes&&ASK.yes()");
  // With Vodka there, nothing more to install.
  p.host({type:"engine",installed:false,offer:false,source:"",tag:"",suggest:"city-nv",vodka:{installed:true,tag:"v0.7",saves:false}});
  const h2=p.R("SECS[0].rows.map(r=>r.id).join()");ok(!/vinst|eatt|einst/.test(h2),"Vodka there: home "+h2);}
// At the first start, the engines already on this PC listed in the window, ticked (not the one the launcher already has),
// imported one after the other, then the window as it was; Plus tard leaves them; the search from the window finding none.
{const p=page();p.start({tour:"done",news_seen:"0.6.0"});p.run();ok(open(p),"opened");
  const F=(engine,folder,version,saves,same)=>({engine,folder,short:folder,version,saves,settings:true,keys:false,cache:0,same:!!same,from:"theirs"});
  p.host({type:"detected",capped:true,finds:[F("vodka","~\\AppData\\Local\\VODKA","v0.8.1",true),F("mandy","C:\\Mandy","v2.1.2",false),F("vodka","D:\\VODKA","v0.5.5",false),F("bogdy","E:\\b","v3.0.0",true,true)]});
  ok(p.R("DET.show")&&items(p)==="f:0,f:1,f:2,pick,later,go"&&focus(p)==="go","the finds listed, the same one left out "+items(p));
  ok(J(p.R("DET.tick"))===J([true,true,false]),"ticked: the first of each engine "+J(p.R("DET.tick")));
  ok(/v0\.8\.1/.test(text(p))&&/C:\\Mandy/.test(text(p))&&/pas de sauvegardes/.test(text(p))&&/s'est arrêtée avant la fin/.test(text(p)),"names, places, saves, the search cut short "+text(p).slice(0,500));
  p.R(`SUF=SUI.findIndex(x=>x.id==="f:1")`);p.R(`nav("a")`);ok(J(p.R("DET.tick"))===J([true,false,false])&&focus(p)==="f:1","unticked");
  p.R(`SUF=SUI.findIndex(x=>x.id==="f:2")`);p.R(`nav("a")`);p.sent.length=0;p.R(`SUF=SUI.findIndex(x=>x.id==="go")`);p.R(`nav("a")`);
  const imp=()=>p.sent.filter(m=>m.cmd==="engine_import");
  ok(imp().length===1&&imp()[0].engine==="vodka"&&imp()[0].from==="~\\AppData\\Local\\VODKA"&&imp()[0].saves===""&&open(p)&&!p.R("DET.show"),"the first imported, the window back "+J(imp()));
  p.host({type:"engine_imported",engine:"vodka",tag:"v0.8.1",brought:["saves"]});ok(imp().length===2&&imp()[1].from==="D:\\VODKA","then the next "+J(imp()));
  p.host({type:"engine_imported",engine:"vodka",tag:"v0.5.5",brought:[]});ok(imp().length===2&&!p.R("DET.queue.length")&&open(p)&&steps(p)==="done,todo,pick","all done, the first run goes on "+steps(p));
  // Plus tard: nothing taken, the window as it was; the search again from it, finding nothing.
  p.R(`SUF=SUI.findIndex(x=>x.id==="detect")`);p.sent.length=0;p.R(`nav("a")`);ok(p.sent.some(m=>m.cmd==="detect"&&!m.engine),"the search from the window");
  p.host({type:"detected",capped:false,finds:[F("mandy","C:\\Mandy","v2.1.2",false)]});ok(p.R("DET.show")&&items(p)==="f:0,pick,later,go","found again");
  p.sent.length=0;p.R(`nav("b")`);ok(open(p)&&!p.R("DET.show")&&!cmds(p).includes("engine_import"),"B: later, the window back");
  p.R(`SUF=SUI.findIndex(x=>x.id==="detect")`);p.R(`nav("a")`);none(p);ok(/Aucun autre moteur/.test(p.ids.status.textContent)&&open(p),"none found: said "+p.ids.status.textContent);
  // A folder shown by hand.
  p.sent.length=0;p.R(`SUF=SUI.findIndex(x=>x.id==="attach")`);p.R(`nav("a")`);ok(J(p.sent.filter(m=>m.cmd==="engine_import").map(m=>[m.engine,m.from,m.saves]))===J([[null,"pick",""]])&&p.R("ATT"),"the file dialog "+J(p.sent));
  p.host({type:"engine_imported",engine:null,cancelled:true});ok(!p.R("ATT"),"dialog closed");}
// Not again once looked at this start, and not when engines are installed (not the first start).
{const p=page();p.start({tour:"done",news_seen:"0.6.0"},{installed:true,source:"city-nv",tag:"t",city:true});p.host({type:"game",exe:null,ok:false});p.run();
  ok(open(p)&&!p.sent.some(m=>m.cmd==="detect"),"an engine there: no look by itself");}
// Our build not published, LarpCity's is: the home screen and the window install the official engine for the card, with no choice of a build.
{const p=page();p.start({tour:"done",news_seen:"0.6.0"},{fork:false});p.run();none(p);
  ok(items(p)==="game,install,vinstall,detect,attach,later,end"&&!/src:/.test(items(p)),"official only: items "+items(p));
  ok(p.R("esrc()")==="city-nv"&&/LarpCity/.test(text(p)),"official only: source "+p.R("esrc()")+" "+text(p).slice(0,200));
  p.R(`nav("b")`);const home=p.R("SECS[0].rows.map(r=>r.id).join()");ok(/einst/.test(home)&&/eatt/.test(home)&&!/vinst/.test(home),"official only: home "+home);
  p.sent.length=0;p.R("SECS[0].rows.find(r=>r.id==='einst').act()");want(p);const m=p.sent.find(m=>m.cmd==="engine_update")||{};ok(m.source==="city-nv","official only: installs "+m.source);
  const o=p.R("SECS.flatMap(s=>s.rows).find(r=>r.id==='engine').opts().map(o=>o[0]).join()");ok(o==="city-nv","official only: choices "+o);
  // The player who has our build keeps it shown.
  p.R("S.display.larp_source=''");p.host({type:"engine",installed:true,fork:false,source:"city-nv-cta",tag:"city-1.4-1",suggest:"city-nv"});
  const o2=p.R("SECS.flatMap(s=>s.rows).find(r=>r.id==='engine').opts().map(o=>o[0]).join()");ok(o2==="city-nv-cta,city-nv"&&p.R("esrc()")==="city-nv-cta","ours installed: choices "+o2);}
// An engine warmed by its own preload run: a notice at the start, then the count without a total.
{const p=page();p.start({tour:"done",news_seen:"0.6.0"},{installed:true,warm:true,preload:true,fork:false,source:"city-nv",tag:"v1.4-rc.2"});p.run();p.R(`nav("b")`);p.sent.length=0;
  p.R("warmGo()");ok(p.sent.some(m=>m.cmd==="larp_warm")&&/se ferme tout seul/.test(p.ids["status"].textContent),"preload: notice "+p.ids["status"].textContent);
  p.host({type:"larp_warm",made:1234,of:0});const h=p.R("SECS[0].rows.find(r=>r.id==='min').head()[1]");ok(/1.234 préparés/.test(h),"preload: count "+h);}
// Vodka 0.8's new settings have a French name and a group each.
{const p=page();p.start({tour:"done",news_seen:"0.6.0"},{installed:true});p.run();
  const keys=["hdr_peak_brightness","hdr_brightness","hdr_black_level","perf_alerts","left_stick_sensitivity","left_stick_curve","right_stick_sensitivity","right_stick_curve"];
  const lost=keys.filter(k=>!p.R(`!!(LFR[${JSON.stringify(k)}]&&[...GIMG,...GPERF,...GADV].some(g=>g[1].includes(${JSON.stringify(k)})))`));ok(!lost.length,"vodka 0.8 settings: "+lost.join(","));
  ok(p.R(`T("grpStick")`)==="Sticks de la manette","group name "+p.R(`T("grpStick")`));}
// Vodka's PS5 Pro profile: a row when Vodka is installed, asked before it is turned on, and the way back once on.
{const p=page();p.start({tour:"done",news_seen:"0.6.0"},{installed:true,vodka:{installed:true,pro:[false,false]}});p.run();
  p.host({type:"larp_settings",engine:"vodka",items:[],queued:{},live:false});
  const row=()=>p.R("SECS.flatMap(s=>s.rows).find(r=>r.id==='vpro')");ok(!!row(),"ps5 pro: row");
  ok(p.R("SECS.flatMap(s=>s.rows).find(r=>r.id==='vpro').val()")==="Désactivé","ps5 pro: off");
  p.sent.length=0;p.R("proGo()");ok(!p.sent.some(m=>m.cmd==="vodka_profile"),"ps5 pro: asked first");p.R("ASK.go()");
  ok(p.sent.some(m=>m.cmd==="vodka_profile"&&m.id==="ps5-pro"),"ps5 pro: sent "+JSON.stringify(p.sent.map(m=>m.cmd)));
  p.host({type:"vodka_profile",id:"ps5-pro",changed:44});ok(/44 réglages/.test(p.ids["status"].textContent),"ps5 pro: said "+p.ids["status"].textContent);
  p.R("ENG.vodka.pro=[true,true]");ok(/revenir/.test(p.R("SECS.flatMap(s=>s.rows).find(r=>r.id==='vpro').val()")),"ps5 pro: on");
  p.sent.length=0;p.R("proGo()");p.R("ASK.go()");ok(p.sent.some(m=>m.cmd==="vodka_profile"&&m.id==="back"),"ps5 pro: back");}
{const p=page();p.start({tour:"done",news_seen:"0.6.0"},{installed:true});p.run();ok(!p.R("SECS.flatMap(s=>s.rows).find(r=>r.id==='vpro')"),"ps5 pro: no row without Vodka");}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
