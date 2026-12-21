// The first configuration (lot x-fin: the mockup's four screens): by itself once, at the very first start or at a start with
// the game or an engine missing, never again once done or skipped; again from the launcher's menu and Diagnostic. Its screens
// and the host commands each uses as before: pick_game, detect (once), engine_import with the saves' choice, each engine's
// own install (its question first), larp_recommend; never over a running game.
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
const open=p=>p.R(`SETUP&&$("setup").classList.contains("show")`),items=p=>p.R("SUI.map(x=>x.id).join()"),focus=p=>p.R("SUI[SUF].id"),step=p=>p.R("XW.step");
// Every text of the window.
const all=e=>[e.textContent||"",e._h||""].concat((e.children||[]).map(all)).join(" "),text=p=>all(p.ids["su-list"])+" "+p.ids["su-title"].textContent+" "+p.ids["su-sub"].textContent;
const cmds=p=>p.sent.map(m=>m.cmd),go=(p,id)=>{p.R(`SUF=SUI.findIndex(x=>x.id===${J(id)})`);ok(p.R("SUF")>=0,"item "+id+" in "+items(p));p.R(`nav("a")`);};
const none=p=>p.host({type:"detected",finds:[],capped:false});
const GPU={type:"sysinfo",info:{cpu:"x",gpus:[{name:"Intel(R) UHD Graphics 770",vram_mb:128},{name:"NVIDIA GeForce RTX 4070",vram_mb:12282}],ram_mb:32768}};
const F=(engine,folder,version,saves,same)=>({engine,folder,short:folder,version,saves,settings:true,keys:false,cache:0,same:!!same,from:"theirs"});

ok(/<div class="setup" id="setup">/.test(html)&&/id="su-list"/.test(html)&&/id="su-foot"/.test(html),"the window's block");
ok(/\.setup\.xw\{[^}]*var\(--night\)/.test(html)&&/html\[data-motion="reduced"\] \.setup\.xw \*/.test(html)&&/prefers-reduced-motion:reduce\)\{\.setup\.xw \*/.test(html),"theme colours, less motion");

// The very first start, all there: the four screens, not the tour; the engines looked for once.
{const p=page();p.start({},{installed:true,source:"city-nv-cta",tag:"t",city:true});p.run();
  ok(!p.R("TOUR")&&open(p)&&step(p)===1&&p.R("XW.first")&&p.R("S.display.tour")==="done","the four screens, not the tour");
  ok(p.sent.filter(m=>m.cmd==="detect"&&!m.engine).length===1,"the engines looked for once");
  ok(focus(p)==="next"&&/Trouvé dans C:\\g/.test(text(p))&&p.ids["su-title"].textContent==="Le jeu","the game found: "+text(p).slice(0,200));
  p.R(`nav("a")`);ok(step(p)===2&&p.ids["su-title"].textContent==="Tes moteurs","then the engines");none(p);
  ok(/Déjà dans le launcher · t/.test(text(p))&&!items(p).includes("in:larp")&&items(p).includes("in:vodka")&&items(p).includes("dir:vodka"),"Larp there, Vodka to install or show "+items(p));
  ok(focus(p)==="next"&&/Continuer/.test(text(p)),"nothing chosen: continue");
  p.sent.length=0;p.R(`nav("a")`);ok(step(p)===3&&cmds(p).includes("larp_recommend"),"the settings asked of the engine "+J(cmds(p)));
  p.host({type:"larp_recommend",can:true,rec:{values:{console:"series-x"},changes:[]}});p.R(`nav("b")`);ok(step(p)===2,"B: a screen back");p.R(`nav("a")`);
  p.R(`SUF=SUI.findIndex(x=>x.id==="next"||x.id==="apply")`);p.R(`nav("a")`);ok(step(p)===4&&/Tout est prêt/.test(text(p))&&/Rien à installer/.test(text(p)),"the end "+text(p).slice(0,200));
  p.sent.length=0;p.R(`nav("a")`);ok(!open(p)&&p.R("S.display.setup")==="done"&&cmds(p).includes("save")&&p.R("SECS[sec].id")==="home","done: closed, saved, on Jouer");
  p.start(p.R("Object.assign({},S.display)"));p.run();ok(!open(p)&&!p.R("TOUR"),"never again by itself");}

// A start with no engine (a player who has used the launcher): by itself; an engine to install chosen, its question, its install
// followed on the last screen; the window can close meanwhile.
{const p=page();p.host(GPU);p.start({tour:"done",news_seen:"0.6.0"});p.run();ok(open(p)&&step(p)===1,"no engine: opened by itself");
  p.R(`nav("a")`);none(p);const it=items(p);
  ok(/in:larp,dir:larp,in:vodka,dir:vodka/.test(it)&&/again,pick/.test(it)&&/next,back$/.test(it),"not found: install or show "+it);
  ok(/Aucun moteur trouvé sur ce PC/.test(text(p))&&/Continuer sans moteur/.test(text(p)),"says none found, continue without");
  go(p,"in:vodka");ok(p.R("XW.inst.vodka")&&focus(p)==="in:vodka"&&/Installer Vodka · continuer/.test(text(p)),"Vodka chosen: "+text(p).slice(-200));
  p.sent.length=0;go(p,"next");ok(step(p)===3&&p.R("!!ASK")&&!cmds(p).includes("vodka_install"),"its question first");
  p.R("askEnd(true)");ok(cmds(p).includes("vodka_install")&&p.R("XW.res[0].st")==="busy","then its install "+J(cmds(p)));
  go(p,"next");ok(step(p)===4&&/Installer Vodka/.test(text(p))&&/Presque prêt/.test(text(p)),"followed at the end");
  p.host({type:"vodka_done",tag:"v0.8.1"});ok(p.R("XW.res[0].st")==="done"&&/Fait/.test(text(p))&&/Tout est prêt/.test(text(p)),"done "+text(p).slice(0,200));}
// Larp chosen: the build for the card, as Moteurs installs it; a refusal said on its line.
{const p=page();p.host(GPU);p.start({tour:"done",news_seen:"0.6.0"});p.run();p.R(`nav("a")`);none(p);go(p,"in:larp");go(p,"next");
  const m=p.sent.find(m=>m.cmd==="engine_update")||{};ok(m.source===p.R("esrc()")&&m.source==="city-nv-cta","Larp: "+J(m));
  p.host({type:"engine_done",error:"Téléchargement interrompu (connexion coupée ou trop lente)."});ok(p.R("XW.res[0].st")==="err"&&/Téléchargement interrompu/.test(p.R("XW.res[0].msg")),"refused: said");}
// A question answered no: left aside.
{const p=page();p.start({tour:"done",news_seen:"0.6.0"});p.run();p.R(`nav("a")`);none(p);go(p,"in:vodka");go(p,"next");p.R("askEnd(false)");
  ok(p.R("XW.res[0].st")==="skip"&&!cmds(p).includes("vodka_install"),"no: left aside");}
// Skipped: asked, then never again; B on the first screen asks the same.
{const p=page();p.start({tour:"done",news_seen:"0.6.0"});p.run();p.R(`nav("b")`);ok(p.R("!!ASK")&&open(p),"B: asked");p.R("askEnd(false)");ok(open(p),"stay");
  p.R(`nav("min")`);ok(p.R("!!ASK"),"△ too");p.R("askEnd(true)");ok(!open(p)&&p.R("S.display.setup")==="done","skipped: done");
  p.start(p.R("Object.assign({},S.display)"));p.run();ok(!open(p),"not again");}

// The game missing: its screen first, the host's file dialog, the screen updated when the host tells.
{const p=page();p.host({type:"init",settings:{console:"series-s",display:{tour:"done",news_seen:"0.6.0"},overrides:{}},root:"C:\\g",running:false});
  p.host({type:"engine",installed:true,source:"city-amd-cta",tag:"t",city:true,suggest:"city-amd"});p.host({type:"game",exe:"D:\\Old\\game_scarlett_master.exe",ok:false});p.run();
  ok(open(p)&&step(p)===1&&focus(p)==="game","game missing");ok(/n'existe plus : D:\\Old/.test(text(p)),"the exe that is gone");
  p.sent.length=0;p.R(`nav("a")`);ok(J(cmds(p).filter(c=>c!=="detect"))===J(["pick_game"]),"the host's dialog "+J(cmds(p)));
  p.host({type:"game",exe:"E:\\GTA\\game_scarlett_master.exe",ok:true});ok(/Trouvé dans E:\\GTA/.test(text(p))&&focus(p)==="game","found");}

// Not when all is there (not the first start); never over a running game, closed when one starts; again from Réglages and Diagnostic.
{const p=page();p.start({tour:"done",news_seen:"0.6.0"},{installed:true,source:"city-nv-cta",tag:"t",city:true});p.run();ok(!open(p)&&p.R("S.display.setup")==="done","all there: not by itself");
  const row=`SECS.flatMap(s=>s.rows).find(r=>r.id==="setup")`;ok(p.R(row+".label")==="Refaire la configuration","its line");
  p.R(row+".act()");ok(open(p)&&!p.R("XW.first"),"opened from its line");p.host({type:"running"});ok(!open(p),"closed when the game starts");
  p.R(row+".act()");ok(!open(p),"not over a running game");p.host({type:"finished"});
  p.R(`SECS.find(s=>s.id==="diag").rows.find(r=>r.id==="xw_redo").act()`);ok(open(p),"from Diagnostic");}
{const p=page();p.start({tour:"done",news_seen:"0.6.0"},null,true);p.run();ok(!open(p),"not at a start with the game running");}

// Intel Arc: its warning on Larp's line.
{const p=page();p.start({tour:"done",news_seen:"0.6.0"},{suggest:"city-arc"});p.run();p.R(`nav("a")`);none(p);ok(/Jamais essayé sur Intel Arc/.test(text(p)),"Arc warning");}

for(const l of ["en","es"]){const p=page();p.host(GPU);p.start({lang:l,tour:"done",news_seen:"0.6.0"});p.run();const t=()=>text(p)+all(p.ids["xw-keys"]);
  ok(open(p)&&!/undefined|\{\d\}|\bxw[A-Z0-9]/.test(t()),l+" texts: "+t().slice(0,300));p.R(`nav("a")`);none(p);ok(!/undefined|\{\d\}|\bxw[A-Z0-9]/.test(t()),l+" texts 2");
  ok(p.ids["xw-k"].textContent===(l==="en"?"First setup":"Primera configuración"),l+" title");}
// Our Larp build not offered for download: Larp only shown by its folder; Jouer with no engine: one button that opens the engines' screen.
{const p=page();p.start({tour:"done",news_seen:"0.6.0",setup:"done"},{offer:false});p.run();ok(!open(p),"done: not opened");
  const home=p.R("SECS[0].rows.map(r=>r.id).join()");ok(/^xwchoose/.test(home)&&!/vinst|eatt|einst/.test(home),"no engine: home "+home);
  ok(p.R("homeState()[0]")==="hsNoEngine","no engine: its state "+p.R("homeState()"));
  p.R("SECS[0].rows.find(r=>r.id==='xwchoose').act()");ok(open(p)&&step(p)===2,"choose: the engines' screen");none(p);
  ok(!items(p).includes("in:larp")&&items(p).includes("dir:larp")&&items(p).includes("in:vodka"),"not offered: "+items(p));
  const sys=','+p.R("SECS.flatMap(s=>s.rows.map(r=>r.id)).join()")+',';ok(/edetect/.test(sys)&&!/engup|engbeta|,engine,/.test(sys)&&/vodka/.test(sys),"not offered: system "+sys);
  p.R("setupClose(true)");p.host({type:"engine",installed:false,offer:false,source:"",tag:"",suggest:"city-nv",vodka:{installed:true,tag:"v0.7",saves:false}});
  const h2=p.R("SECS[0].rows.map(r=>r.id).join()");ok(!/vinst|eatt|einst|xwchoose/.test(h2),"Vodka there: home "+h2);}
// The engines already on this PC: each with its two switches (the first of each engine taken, not the one the launcher already has),
// taken one after the other, its saves brought or left; the switches by ◀ ▶ too; the search again; a folder shown by hand.
{const p=page();p.start({tour:"done",news_seen:"0.6.0"});p.run();p.R(`nav("a")`);
  p.host({type:"detected",capped:true,finds:[F("vodka","~\\AppData\\Local\\VODKA","v0.8.1",true),F("mandy","C:\\Mandy","v2.1.2",false),F("vodka","D:\\VODKA","v0.5.5",true),F("bogdy","E:\\b","v3.0.0",true,true)]});
  ok(/^tk:0,sv:0,tk:1,sv:1,tk:2,sv:2,again,pick,in:larp,dir:larp/.test(items(p))&&!/in:vodka|in:mandy/.test(items(p)),"the finds, the same one left out, nothing downloaded for one found "+items(p));
  ok(J(p.R("XW.pick.map(x=>x.take)"))===J([true,true,false])&&J(p.R("XW.pick.map(x=>x.saves)"))===J([true,false,true]),"taken: the first of each engine");
  ok(/v0\.8\.1/.test(text(p))&&/C:\\Mandy/.test(text(p))&&/Pas de sauvegardes avec ce moteur/.test(text(p))&&/s'est arrêtée avant la fin/.test(text(p)),"names, places, saves, the search cut short");
  ok(p.R(`(SUI.find(x=>x.id==="sv:1")||{el:{className:""}}).el.className`).includes("off"),"no saves: its switch off "+items(p));
  go(p,"tk:2");ok(J(p.R("XW.pick.map(x=>x.take)"))===J([false,true,true]),"one Vodka at a time");
  p.R(`SUF=SUI.findIndex(x=>x.id==="sv:2")`);p.R(`nav("left")`);ok(!p.R("XW.pick[2].saves")&&focus(p)==="sv:2","◀ turns its saves off");
  ok(/Reprendre Mandy et Vodka · continuer/.test(text(p)),"the button says it "+text(p).slice(-120));
  p.sent.length=0;go(p,"next");const imp=()=>p.sent.filter(m=>m.cmd==="engine_import");
  ok(imp().length===1&&imp()[0].engine==="mandy"&&imp()[0].from==="C:\\Mandy"&&imp()[0].saves==="leave","Mandy first, no saves to bring "+J(imp()));
  p.host({type:"engine_imported",engine:"mandy",tag:"v2.1.2",brought:["settings"]});p.run();
  ok(imp().length===2&&imp()[1].from==="D:\\VODKA"&&imp()[1].saves==="leave","then Vodka, its saves left "+J(imp()));
  p.host({type:"engine_imported",engine:"vodka",tag:"v0.5.5",brought:[]});p.run();ok(J(p.R("XW.res.map(r=>r.st)"))===J(["done","done"]),"both done");
  p.R(`nav("b")`);p.sent.length=0;go(p,"again");ok(p.sent.some(m=>m.cmd==="detect"&&!m.engine),"the search again");
  p.sent.length=0;go(p,"pick");ok(J(p.sent.filter(m=>m.cmd==="engine_import").map(m=>[m.engine,m.from,m.saves]))===J([[null,"pick",""]])&&p.R("ATT"),"the file dialog "+J(p.sent));
  p.host({type:"engine_imported",engine:null,cancelled:true});ok(!p.R("ATT"),"dialog closed");}
// Its saves on: brought as before (the launcher's own asked about first when it holds some).
{const p=page();p.start({tour:"done",news_seen:"0.6.0"});p.run();p.R(`nav("a")`);p.host({type:"detected",capped:false,finds:[F("vodka","D:\\VODKA","v0.8.1",true)]});
  p.sent.length=0;go(p,"next");const m=p.sent.find(m=>m.cmd==="engine_import")||{};ok(m.saves===""&&m.from==="D:\\VODKA","saves brought: as before "+J(m));}
// Not a second look in the same start.
{const p=page();p.start({tour:"done",news_seen:"0.6.0"},{installed:true,source:"city-nv",tag:"t",city:true});p.host({type:"game",exe:null,ok:false});p.run();
  ok(open(p)&&p.sent.filter(m=>m.cmd==="detect").length===1,"one look");p.R("setupClose(true)");p.R("xwOpen(1)");ok(p.sent.filter(m=>m.cmd==="detect").length===1,"not again");}
// Our build not published, LarpCity's is: the official engine for the card, with no choice of a build.
{const p=page();p.start({tour:"done",news_seen:"0.6.0"},{fork:false});p.run();p.R(`nav("a")`);none(p);
  ok(p.R("esrc()")==="city-nv","official only: source "+p.R("esrc()"));p.sent.length=0;go(p,"in:larp");go(p,"next");
  const m=p.sent.find(m=>m.cmd==="engine_update")||{};ok(m.source==="city-nv","official only: installs "+m.source);
  const o=p.R("SECS.flatMap(s=>s.rows).find(r=>r.id==='engine').opts().map(o=>o[0]).join()");ok(o==="city-nv","official only: choices "+o);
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
