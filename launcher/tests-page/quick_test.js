// The quick menu over the running game: its three levels (the actions, the settings, one setting's values), what each action
// asks of the host, the engine's settings kept for the next start (changed with A or with left and right), the launcher's own
// ones applied at once, the run's figures from the host shown while recent, the foot's hints following the level, the lines
// kept from one move to the next on every level, and its texts in the three languages.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8"),html=fs.readFileSync(__dirname+"/../ui/dash.html","utf8");
function page(o){o=o||{};const ids={};
  const el=id=>{const e={id,_t:"",className:"",children:[],_q:{},_a:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(...c){c.forEach(x=>this._s.add(x))},remove(...c){c.forEach(x=>this._s.delete(x))},contains(c){return this._s.has(c)}},
    style:{setProperty(){}},offsetWidth:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
    appendChild(c){this.children.push(c);c.parentNode=this;return c},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},
    setAttribute(k,v){this._a[k]=String(v)},getAttribute(k){return k in this._a?this._a[k]:null},scrollIntoView(){},nextSibling:{nodeValue:"?"}};return e;};
  const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:el("html"),hasFocus:()=>true,hidden:false};
  const sent=[],timers=[],ctx={document,navigator:{language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}},window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
    addEventListener(){},requestAnimationFrame(){},setInterval(f,ms){timers.push([f,ms]);},setTimeout(){},clearTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
  ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  const R=c=>vm.runInContext(c,ctx),host=m=>ctx.window.host(m);
  host({type:"init",settings:{console:"series-x",display:Object.assign({news_seen:"x",tour:"done",setup:"done"},o.display||{}),overrides:{}},root:"C:\\g",running:false,played:3*3600+5*60});
  host({type:"game",exe:"C:\\g\\x.exe",ok:true});
  host({type:"engine",source:"city-amd-cta",tag:"city-1.3.1-1",warm:true,installed:true,city:true,suggest:"city-amd"});
  host({type:"larp_settings",items:[{key:"resolution",section:"picture",value:"default",values:["default","1920x1080","2560x1440"]},
    {key:"frame_rate",section:"picture",value:"30",values:["default","30","60"]},{key:"exposure",section:"picture",value:"default",values:["default","-0.5","0.5"]},
    {key:"first_person",section:"picture",value:"off",values:["default","off","on"]},{key:"taa",section:"picture",value:"default",values:["default","0","1","2"]}],queued:{}});
  host({type:"larp_bindings",data:JSON.parse(fs.readFileSync(__dirname+"/kb_real.json","utf8")).bindings});
  host({type:"running"});
  return {R,ids,sent,host,timers,document};}
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const ids=p=>p.R("gItems().map(x=>x.head?'#':x.id).join()"),foot=(p,id)=>p.ids[id].nextSibling.nodeValue;
for(const L of ["fr","en","es"]){
  const p=page({display:{lang:L}}),T=k=>p.R(`T(${JSON.stringify(k)})`);
  // Opened: the first level, the host asked for the run's figures, the foot as before.
  p.sent.length=0;p.host({type:"overlay",mode:"guide"});
  ok(p.sent.some(m=>m.cmd==="run_now"),L+" figures asked: "+JSON.stringify(p.sent));
  ok(ids(p)==="resume,home,set,keys,hold,restart,close",L+" first level: "+ids(p));
  ok(foot(p,"g-a")===T("hChoose")&&foot(p,"g-b")===T("hResume")&&!p.ids.guide.classList.contains("lv"),L+" foot of the first level");
  // The run's figures: shown while the host has recent ones, nothing otherwise; the time of this run and in all, the engine.
  p.host({type:"run_now",fps:58.4,ms:17.1,card:8427,budget:15408,age:3});const live=p.ids["g-live"].innerHTML;
  ok(/58 (fps|i\/s)/.test(live)&&/17[.,]1/.test(live)&&/8[.,]2/.test(live)&&/15[.,]0/.test(live)&&live.includes(T("gPaused"))&&live.includes(T("gLiveHeld")),L+" figures: "+live);
  ok(live.includes("CTA Larp fork")&&live.includes("Series X")&&live.includes(T("gTotal"))&&live.includes(T("gThisRun"))&&/3 h 5/.test(live),L+" head: "+live);
  p.host({type:"run_now"});ok(!/fps|i\/s/.test(p.ids["g-live"].innerHTML),L+" no stale figures: "+p.ids["g-live"].innerHTML);
  // The lines are kept from one move to the next.
  const b=p.ids["g-opts"],first=b.children.slice(0,7);p.R("nav('down')");
  ok(p.R("gcur")===1&&first.every((d,i)=>b.children[i]===d)&&first[1].className==="opt on",L+" kept after a move");
  // Let the game run behind (this run), then held again.
  p.R(`gcur=gItems().findIndex(x=>x.id==="hold");drawGuide();`);p.sent.length=0;p.R("nav('a')");
  ok(p.sent.some(m=>m.cmd==="menu_hold"&&m.on===false)&&p.sent.some(m=>m.cmd==="run_now")&&p.ids["g-sub"].textContent===T("inGame")&&p.ids["g-live"].innerHTML.includes(T("gBehind")),L+" runs behind: "+JSON.stringify(p.sent));
  ok(p.R("GUIDE.find(g=>g.id==='hold').name()")===T("gHoldOn"),L+" the line says it can pause again");
  p.timers.forEach(([f])=>f());ok(p.sent.filter(m=>m.cmd==="run_now").length>=2,L+" figures asked again while it runs behind");
  p.sent.length=0;p.R("nav('a')");ok(p.sent.some(m=>m.cmd==="menu_hold"&&m.on===true)&&p.ids["g-sub"].textContent===T("inGamePaused"),L+" held again");
  // Not offered when the game is not held by the player's choice.
  p.R(`S.display.menu_pause="0";drawGuide();`);ok(!ids(p).includes("hold"),L+" no hold line with the pause off");p.R(`S.display.menu_pause="";drawGuide();`);
  // Restart: asked twice; the game closed, its run's end starts it again.
  p.R(`gcur=gItems().findIndex(x=>x.id==="restart");drawGuide();`);p.sent.length=0;p.R("nav('a')");
  ok(!p.sent.some(m=>m.cmd==="stop_game")&&p.R("!!ASK")&&p.R(`$("a-title").textContent`)===T("gRestart"),L+" restart asked in a window");
  p.R("nav('b')");ok(p.R("!ASK")&&!p.sent.some(m=>m.cmd==="stop_game"),L+" B takes it back");
  p.R("nav('a');nav('left');nav('a')");ok(p.sent.some(m=>m.cmd==="stop_game"),L+" restart closes the game");
  p.sent.length=0;p.host({type:"finished",code:0,asked:true,seconds:300,played:4*3600});p.host({type:"idle"});
  ok(p.sent.some(m=>m.cmd==="launch"),L+" and starts it again: "+JSON.stringify(p.sent.map(m=>m.cmd)));
  p.host({type:"running"});p.host({type:"overlay",mode:"guide"});
  // Keys: the launcher at its keyboard section.
  p.R(`gcur=gItems().findIndex(x=>x.id==="keys");drawGuide();`);p.sent.length=0;p.R("nav('a')");
  ok(p.sent.some(m=>m.cmd==="overlay"&&m.mode==="home"),L+" keys asks for the launcher");p.host({type:"overlay",mode:"home"});
  ok(p.R("SECS[sec].id")==="kb",L+" at the keyboard section: "+p.R("SECS[sec].id"));
  p.host({type:"overlay",mode:"guide"});ok(p.R("GLV")==="main"&&p.R("gcur")===0,L+" opened again at its first line");
  // Settings: what applies now, then what waits for the next start; the foot and the note follow.
  p.R(`gcur=gItems().findIndex(x=>x.id==="set");drawGuide();`);p.R("nav('a')");
  ok(p.R("GLV")==="set"&&ids(p)==="#,snd,theme,#,frame_rate,console,ovl,exposure,taa,first_person",L+" settings: "+ids(p));
  ok(p.R("gItems()[gcur].id")==="snd"&&foot(p,"g-a")===T("hChange")&&foot(p,"g-b")===T("hBack")&&p.ids.guide.classList.contains("lv-set"),L+" its foot");
  ok(p.ids["g-crumb"].textContent===T("gSet")&&p.ids["g-note"].textContent===T("qF10")&&/F10/.test(T("qF10")),L+" its title and note");
  ok(b.children[0].className==="ghd"&&b.children[0].innerHTML.includes(T("qNowHead"))&&b.children[3].innerHTML.includes(T("qNextNote")),L+" its heads");
  // A move skips the heads and keeps the lines.
  const lines=b.children.slice();p.R("nav('down');nav('down')");ok(p.R("gItems()[gcur].id")==="frame_rate"&&lines.every((d,i)=>b.children[i]===d),L+" heads skipped, lines kept");
  // Right: the next value, kept by the host for the end of the run, shown as waiting.
  p.sent.length=0;p.R("nav('right')");ok(p.sent.some(m=>m.cmd==="larp_set"&&m.key==="frame_rate"&&m.value==="60"),L+" right asks for 60: "+JSON.stringify(p.sent));
  p.host({type:"larp_settings",items:p.R("LSET"),queued:{frame_rate:"60"}});
  const fr=b.children[p.R("gcur")];ok(/\bq\b/.test(fr.className)&&fr.innerHTML.includes(">60<")&&fr.innerHTML.includes(p.R(`T("qNow","30")`)),L+" waiting: "+fr.className+" "+fr.innerHTML);
  p.R("nav('right')");ok(p.sent.filter(m=>m.cmd==="larp_set").length===1,L+" no value past the last");
  p.R("nav('left')");ok(p.sent.some(m=>m.cmd==="larp_set"&&m.value==="30")&&!p.R("QQ.frame_rate"),L+" back to the file's value: nothing waits");
  p.host({type:"larp_settings",items:p.R("LSET"),queued:{frame_rate:"60"}});
  // The first level says it, and restarting is offered under the settings.
  ok(ids(p).endsWith("qrestart")&&p.R("GUIDE.find(g=>g.id==='set').sub()")===p.R(`T("gSetQ",1)`),L+" one waiting: "+ids(p));
  // A: the values, the one in use marked; a choice goes back to the line.
  p.R(`gcur=gItems().findIndex(x=>x.id==="exposure");drawGuide();`);p.R("nav('a')");
  ok(p.R("GLV")==="vals"&&ids(p)==="v:default,v:-0.5,v:0.5"&&p.R("gItems()[gcur].v")==="default"&&/\bcur\b/.test(b.children[p.R("gcur")].className),L+" values: "+ids(p));
  ok(p.ids["g-crumb"].textContent===p.R(`lrow(lget("exposure")).label`)&&p.ids["g-note"].textContent.includes(T("qF10"))&&!p.ids.guide.classList.contains("lv-set")&&p.ids.guide.classList.contains("lv"),L+" values' title and note");
  p.sent.length=0;p.R("nav('down');nav('down');nav('a')");
  ok(p.sent.some(m=>m.cmd==="larp_set"&&m.key==="exposure"&&m.value==="0.5")&&p.R("GLV")==="set"&&p.R("gItems()[gcur].id")==="exposure",L+" chosen, back on its line");
  // B: values, settings, first level (on Settings), then the game.
  p.R(`gcur=gItems().findIndex(x=>x.id==="taa");drawGuide();nav('a');nav('b')`);ok(p.R("GLV")==="set"&&p.R("gItems()[gcur].id")==="taa",L+" B from the values");
  p.R("nav('b')");ok(p.R("GLV")==="main"&&p.R("gItems()[gcur].id")==="set",L+" B from the settings");
  p.sent.length=0;p.R("nav('b')");ok(p.sent.some(m=>m.cmd==="overlay"&&m.mode==="none"),L+" B resumes");
  // The launcher's start options: written in its settings at once, counted as waiting until changed back.
  p.R(`GLV="set";gcur=gItems().findIndex(x=>x.id==="console");drawGuide();`);p.sent.length=0;const n0=p.R("qN()");p.R("nav('left')");
  ok(p.sent.some(m=>m.cmd==="save"&&m.settings.console==="series-s")&&p.R("qN()")===n0+1,L+" console for the next start");
  p.R("nav('right')");ok(p.R("qN()")===n0,L+" and back");
  // Applied now: the launcher's sounds.
  p.R(`gcur=gItems().findIndex(x=>x.id==="snd");drawGuide();`);p.sent.length=0;p.R("nav('right')");
  ok(p.R("MUTE")===true&&p.sent.some(m=>m.cmd==="save"&&m.settings.display.dash_mute==="1"),L+" sounds off at once");p.R("nav('left')");ok(p.R("MUTE")===false,L+" and on");
  // The game ended: the host wrote what waited and says so; the next run starts clean.
  p.host({type:"larp_queue_done",written:["frame_rate"],kept:["exposure"]});p.host({type:"finished",code:0,asked:true,seconds:10});
  ok(p.ids.status.textContent.includes(p.R(`lrow(lget("frame_rate")).label`))&&p.ids.status.textContent.includes(p.R(`lrow(lget("exposure")).label`)),L+" said: "+p.ids.status.textContent);
  p.host({type:"running"});ok(p.R("qN()")===0&&p.R("GLV")==="main",L+" clean next run");
  for(const k of ["gSet","gSetSub","gSetQ","gKeys","gKeysSub","gHoldOff","gHoldOffSub","gHoldOn","gHoldOnSub","gRestart","askYes","askNo","gRestartSub","gRestartSubQ","gPaused","gBehind",
    "gThisRun","gTotal","gLive","gCard","gLiveAgo","gLiveHeld","qNowHead","qNextHead","qNextNote","qF10","qNow","qF7","qF9","qRestart","qDone","qKept","hChange","hValue"])
    ok(p.R(`I18N.${L}.${k}`)&&(L==="fr"||p.R(`I18N.${L}.${k}!==I18N.fr.${k}`)||["gSet"].includes(k)&&L==="en"),L+" text "+k);}
// The styles: theme colours only (no colour of its own), and nothing moves but transform and opacity.
{const css=html.slice(html.indexOf("/* The quick menu's levels"),html.indexOf("</style>"));
  ok(css.length>200&&!/#[0-9a-f]{3,6}\b|rgb\(/i.test(css.slice(0,css.indexOf("/* Motion:")>0?css.indexOf("/* Motion:"):css.length)),"quick menu styles use the theme's colours");
  ok(/id="guide"[\s\S]*id="g-live"[\s\S]*id="g-opts"[\s\S]*id="g-note"[\s\S]*class="foot"[^\n]*id="g-lr"[^\n]*<span class="sig gsig">/.test(html),"the strip's parts");}
// An engine that reads its settings file again during play: what it can change then moves up under "right away", is asked of
// the host without being kept as waiting, and shows its new value at once; what needs a start still waits.
{const p=page({display:{lang:"fr"}}),T=k=>p.R(`T(${JSON.stringify(k)})`),when={resolution:"start",frame_rate:"now",exposure:"now",first_person:"now",taa:"reset"};
  const items=()=>p.R("LSET").map(s=>Object.assign({},s,{when:when[s.key]}));
  p.host({type:"overlay",mode:"guide"});ok(p.sent.some(m=>m.cmd==="larp_settings"),"live: settings asked again when the menu opens");
  p.host({type:"larp_settings",items:items(),queued:{},live:true});
  p.R(`gcur=gItems().findIndex(x=>x.id==="set");drawGuide();`);p.R("nav('a')");
  ok(ids(p)==="#,snd,theme,frame_rate,exposure,taa,first_person,#,console,ovl","live: order "+ids(p));
  ok(p.ids["g-note"].textContent===T("qLiveSet"),"live: note of the settings");
  p.R(`gcur=gItems().findIndex(x=>x.id==="frame_rate");drawGuide();`);p.sent.length=0;p.R("nav('right')");
  ok(p.sent.some(m=>m.cmd==="larp_set"&&m.key==="frame_rate"&&m.value==="60")&&!p.R("QQ.frame_rate"),"live: asked, nothing waits");
  const b=p.ids["g-opts"],row=b.children[p.R("gcur")];ok(row.innerHTML.includes(">60<")&&!/\bq\b/.test(row.className),"live: new value shown: "+row.className+" "+row.innerHTML);
  ok(!ids(p).endsWith("qrestart"),"live: no restart offered: "+ids(p));
  const taa=b.children[p.R(`gItems().findIndex(x=>x.id==="taa")`)];ok(taa.innerHTML.includes(T("qReset")),"live: the picture made again is said: "+taa.innerHTML);
  // A new run starts as not live until the host says so.
  p.host({type:"running"});ok(p.R("QLIVE")===false,"live: forgotten at the next run");}
// The advanced level: the options outside the picture section, those changed during play first; a value chosen there comes
// back there, B goes back to the settings on its line. Past 2x with FSR's generator, the engine's own one is taken.
{const p=page({display:{lang:"fr"}}),T=k=>p.R(`T(${JSON.stringify(k)})`);
  const items=[{key:"frame_generation",section:"picture",value:"2x",values:["default","off","2x","3x","4x"],when:"now"},{key:"frame_generator",section:"picture",value:"fsr",values:["default","dlss","fsr","mvfg"],when:"now"},
    {key:"water_quality",section:"untested",value:"default",values:["default","low","high"],when:"now"},{key:"mirror_quality",section:"untested",value:"default",values:["default","low","high"],when:"reset"},
    {key:"odd",section:"untested",value:"default",values:["default","1"],when:""}];
  p.host({type:"larp_settings",items,queued:{},live:true});p.host({type:"overlay",mode:"guide"});p.host({type:"larp_settings",items,queued:{},live:true});
  p.R(`gcur=gItems().findIndex(x=>x.id==="set");drawGuide();`);p.R("nav('a')");ok(ids(p).includes("qadv"),"adv: offered "+ids(p));
  p.R(`gcur=gItems().findIndex(x=>x.id==="qadv");drawGuide();`);p.R("nav('a')");
  ok(p.R("GLV")==="adv"&&ids(p)==="#,water_quality,mirror_quality,#,odd","adv: lines "+ids(p));
  ok(p.ids["g-crumb"].textContent===T("qAdv")&&p.ids.guide.classList.contains("lv-set"),"adv: its title");
  p.sent.length=0;p.R("nav('right')");ok(p.sent.some(m=>m.cmd==="larp_set"&&m.key==="water_quality"&&m.value==="low"),"adv: right changes the value");
  p.R("nav('a')");ok(p.R("GLV")==="vals","adv: A opens the values");p.R("nav('b')");ok(p.R("GLV")==="adv"&&p.R("gItems()[gcur].id")==="water_quality","adv: B comes back to it");
  p.R("nav('b')");ok(p.R("GLV")==="set"&&p.R("gItems()[gcur].id")==="qadv","adv: B again goes to the settings");
  p.R(`gcur=gItems().findIndex(x=>x.id==="frame_generation");drawGuide();`);p.R("nav('a')");
  ok(p.R("gItems().find(x=>x.v==='3x').sub")===T("fgMvfg")&&p.R("gItems().find(x=>x.v==='3x').off")===true&&!p.R("gItems().find(x=>x.v==='2x').off"),"fg: 3x greyed with FSR");
  p.sent.length=0;p.R(`gcur=gItems().findIndex(x=>x.v==="4x");drawGuide();`);p.R("nav('a')");
  ok(!p.sent.some(m=>m.cmd==="larp_set")&&p.R("GLV")==="vals","fg: 4x refused with FSR: "+JSON.stringify(p.sent));
  // With the engine's own generator, 3x and 4x are offered, and both options are still changed at once.
  p.R("nav('b')");p.R("lget('frame_generator').value='mvfg';drawGuide()");
  ok(ids(p).indexOf("frame_generation")<ids(p).lastIndexOf("#"),"fg: at once with MVFG too: "+ids(p));
  p.R(`gcur=gItems().findIndex(x=>x.id==="frame_generation");drawGuide();`);p.R("nav('a')");ok(!p.R("gItems().find(x=>x.v==='4x').off"),"fg: 4x offered with MVFG");}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
