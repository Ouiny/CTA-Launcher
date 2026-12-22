// The guided tour: no longer started by itself (lot x-fin: the very first start opens the four screens of the first configuration
// instead, after the opening, once the engine and the game are known, never over a running game); from the launcher's menu, it steps through the sections on the page itself, waits on three steps for the player to do the thing,
// is skipped by its button, Escape or the pad's Start, noted as seen, and replayed from its line in Système.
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
const step=p=>p.R("TOUR&&TOUR.steps[TOUR.i].id"),secId=p=>p.R("SECS[sec].id"),shown=p=>p.R(`$("tour").classList.contains("show")`);
const saved=p=>p.sent.filter(m=>m.cmd==="save").map(m=>m.settings.display.tour);
// The first configuration that comes instead, closed; the tour started as its line does.
const fw=p=>p.R(`SETUP&&XW.first&&$("setup").classList.contains("show")`),own=p=>{p.run();p.R("if(SETUP)setupClose(true)");p.R("tourStart(false)");};

// The page's parts and their looks: the card and its buttons, the theme's colours, less motion.
ok(/<div class="tour" id="tour">/.test(html)&&/id="t-skip"/.test(html)&&/id="t-next"/.test(html)&&/id="t-back"/.test(html)&&/id="t-dots"/.test(html),"the tour's block");
ok(/\.tspot\{[^}]*rgba\(var\(--shade\)/.test(html)&&/\.tspot::after\{[^}]*var\(--flamingo\)/.test(html)&&/\.tcard\{[^}]*var\(--lift\)/.test(html),"the tour takes the theme's colours");
ok(/prefers-reduced-motion:reduce\)\{\.tspot,\.tcard\{transition:none\}\.tspot::after,\.tc-do,\.tc-body\.swap\{animation:none\}/.test(html),"less motion: no movement");

// The very first start: after the engine and the game are known, the first configuration, not the tour; the tour from its line,
// on the Play screen; the steps of a page with no engine.
{const p=page();p.start({});ok(!shown(p)&&!p.R("TOUR")&&!fw(p),"not at once");p.run();ok(fw(p)&&!p.R("TOUR"),"the first configuration, not the tour");
  own(p);ok(shown(p)&&step(p)==="hello"&&!p.R("TOUR.first"),"started from its line: "+step(p));
  const ids=p.R("TOUR.steps.map(s=>s.id).join()");ok(ids==="hello,tabs,play,rows,panel,perf,up,st,keys,end","steps without an engine: "+ids);
  ok(p.ids["t-n"].textContent==="Étape 1 sur 10"&&p.ids["t-title"].textContent==="Bienvenue"&&p.ids["t-back"].classList.contains("gone"),"first card "+p.ids["t-n"].textContent);
  ok(p.ids["t-dots"].children.length===10&&p.ids["t-dots"].children[0].className==="on","dots");
  // A goes on; the sections step points at their names and waits for LB / RB.
  p.R(`nav("a")`);ok(step(p)==="tabs"&&secId(p)==="home"&&!p.ids["t-spot"].classList.contains("none"),"step 2 on the names "+step(p));
  ok(/<kbd class="lr">A<\/kbd>.*<kbd class="lr">E<\/kbd>/.test(p.ids["t-do"].innerHTML),"keyboard signs in what to do: "+p.ids["t-do"].innerHTML);
  ok(p.ids["t-card"].style.left&&p.ids["t-spot"].style.width==="320px","card and hole placed "+p.ids["t-card"].style.left+" "+p.ids["t-spot"].style.width);
  p.R(`nav("down")`);ok(step(p)==="tabs"&&secId(p)==="home","other keys do nothing");
  p.R(`nav("rb")`);ok(secId(p)!=="home"&&p.R("TOUR.ok")&&p.ids["t-do"].classList.contains("ok"),"RB changes section and the step is done: "+secId(p));
  p.run();ok(step(p)==="play"&&secId(p)==="home","goes on by itself, back on Play");
  // The settings: a line with values chosen, → opens its list, B closes it; nothing is chosen on the way.
  p.R(`nav("a")`);ok(step(p)==="rows"&&p.R("!!SECS[sec].rows[rcur].opts")&&p.R("zone")==="list","rows step on a line with values: "+secId(p)+" "+p.R("SECS[sec].rows[rcur].id"));
  const sec=secId(p),before=J(p.R("S.display"));
  p.R(`nav("right")`);ok(p.R("zone")==="opts"&&p.R("TOUR.ok"),"→ opens the list");p.run();
  ok(step(p)==="panel"&&p.R("zone")==="opts"&&secId(p)===sec,"panel step with the list open");
  p.R(`nav("down")`);ok(step(p)==="panel"&&p.R("zone")==="opts"&&!p.R("TOUR.ok"),"down moves in the list only");
  p.R(`nav("b")`);ok(p.R("zone")==="list"&&p.R("TOUR.ok"),"B closes the list");p.run();ok(step(p)==="perf"&&secId(p)==="perf","then Performance");
  ok(J(p.R("S.display"))===before,"no value chosen on the way");
  // Back, then forward with a click on the card's button; a click elsewhere reaches nothing.
  p.R(`nav("b")`);ok(step(p)==="panel"&&p.R("zone")==="opts","B goes back (the list opened again)");p.R(`nav("b")`);p.run();
  const out=p.fire("click",{target:p.ids.page});ok(out.stopped,"a click outside the card is taken");
  const inn=p.fire("click",{target:p.ids["t-card"]});ok(!inn.stopped,"a click on the card reaches it");
  p.R(`nav("a")`);ok(step(p)==="up"&&secId(p)==="eng"&&p.R("SECS[sec].rows[rcur].id")==="engup","updates: Moteurs, its line");
  p.R(`nav("a")`);ok(step(p)==="st"&&/^st[_:]/.test(p.R("SECS[sec].rows[rcur].id")),"storage line");
  p.R(`nav("a")`);ok(step(p)==="keys"&&/F1/.test(p.ids["t-text"].innerHTML)&&/F2/.test(p.ids["t-text"].innerHTML)&&/Home/.test(p.ids["t-text"].innerHTML),"in-game keys");
  p.R(`nav("a")`);ok(step(p)==="end"&&/Terminer/.test(p.ids["t-next"].innerHTML),"last step: Terminer");
  p.sent.length=0;p.R(`nav("a")`);ok(!p.R("TOUR")&&!shown(p)&&secId(p)==="home"&&saved(p).includes("done"),"finished: saved as done "+J(saved(p)));
  p.R("S.display.tour='done'");p.start(p.R("S.display"));p.run();ok(!p.R("TOUR"),"not shown again");}

// Skipped by Escape (before the page's own keys), by the pad's Start, by its button; ended by the game starting.
{const p=page();p.start({});own(p);p.R(`nav("a")`);p.sent.length=0;
  const e=p.fire("keydown",{key:"Escape",keyCode:27});ok(e.stopped&&!p.R("TOUR")&&saved(p).includes("done")&&secId(p)==="home","Escape skips "+J(saved(p)));}
{const pad={id:"xbox",connected:true,axes:[0,0,0,0],buttons:Array.from({length:17},()=>({pressed:false}))},p=page({pads:[pad]});p.start({});own(p);
  p.R("tourPads()");ok(!!p.R("TOUR"),"a pad at rest");pad.buttons[9].pressed=true;p.R("tourPads()");ok(!p.R("TOUR"),"Start skips");
  ok(p.R(`(()=>{tourStart(false);return !!TOUR})()`)===true,"replayable");p.R("tourPads()");ok(!!p.R("TOUR"),"a Start held from before does not skip");}
{const p=page();p.start({});own(p);p.ids["t-skip"].onclick();ok(!p.R("TOUR"),"Passer");}
{const p=page();p.start({});own(p);p.sent.length=0;p.host({type:"running"});ok(!p.R("TOUR")&&!saved(p).length,"the game starting ends it, nothing saved");}

// The first configuration: not over the opening, the window of what's new, a running game; not for a player who has used the launcher before.
{const p=page({motion:true});p.start({});p.run();ok(fw(p)&&p.R("INTRO")===false,"after the opening");}
{const p=page();p.host({type:"init",version:"0.6.0",settings:{console:"series-s",display:{},overrides:{}},root:"C:\\g",running:false});
  p.host({type:"engine",installed:true,source:"city-nv-cta",tag:"t",suggest:"city-nv",city:true});p.host({type:"game",exe:"x",ok:true});p.run();
  ok(p.R("NEWS")&&!fw(p),"waits for the news to be closed");p.R(`nav("a")`);p.run();ok(fw(p)&&!p.R("TOUR"),"then starts");}
{const p=page();p.start({},null,true);p.run();ok(!p.R("TOUR")&&!fw(p),"not over a running game");}
{const p=page();p.start({news_seen:"0.5.0"});p.run();ok(fw(p)&&!p.R("TOUR"),"a player from an earlier version: once by itself too");}
{const p=page();p.start({tour:"done",news_seen:"0.5.0"},{installed:true,source:"city-nv-cta",tag:"t",city:true});p.run();ok(!p.R("TOUR")&&!fw(p),"a player who ended it: not by itself");
  const row=`SECS.find(s=>s.id==="sys").rows.find(r=>r.id==="tour")`;
  ok(p.R(row+".label")==="Voir la visite"&&p.R("SECS.find(s=>s.id==='sys').rows.findIndex(r=>r.id==='tour')")===p.R("SECS.find(s=>s.id==='sys').rows.findIndex(r=>r.id==='news')")+1,"its line in Système, after what's new");
  p.R(row+".act()");ok(!!p.R("TOUR")&&!p.R("TOUR.first"),"replayed from Système");p.R("tourEnd()");ok(!p.R("TOUR"),"ended");}
{const p=page();p.start({tour:"due",news_seen:"0.6.0"});p.run();ok(fw(p),"still due from a start where it did not show: the first configuration");}

// With an engine, its keys and mods: their steps too; a line with values chosen by the mouse only when it has values.
{const p=page();p.start({},{installed:true,source:"city-nv-cta",tag:"t",city:true});p.host({type:"mods",items:[["a.asi",true]]});
  p.host({type:"larp_settings",items:[{key:"exposure",section:"picture",value:"default",values:["default","1"],label:"Exposure"}]});
  p.host({type:"larp_bindings",data:{model:"larp",items:[{code:"KEY_W",keys:["W"],group:"move",note:""}],problem:null}});own(p);
  const ids=p.R("TOUR.steps.map(s=>s.id).join()");ok(/perf,kb,mods,up/.test(ids),"steps with an engine: "+ids);console.log("with an engine:",ids);
  ok(p.R("TOUR.steps.find(s=>s.id==='rows').sec")==="image","settings shown on Image");}
for(const l of ["en","es"]){const p=page();p.start({lang:l});own(p);ok(p.ids["t-title"].textContent===(l==="en"?"Welcome":"Te damos la bienvenida")&&!/undefined|\{\d\}/.test(p.ids["t-text"].innerHTML),l+" texts");
  for(let i=0;i<12&&p.R("TOUR");i++){ok(!/undefined|\{\d\}|^tr/.test(p.ids["t-title"].textContent+p.ids["t-text"].innerHTML+p.ids["t-do"].innerHTML),l+" step "+step(p));p.R("tourStep(1)");}}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
