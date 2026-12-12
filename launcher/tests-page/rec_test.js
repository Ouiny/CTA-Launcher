// What the engine recommends (`larp recommend`): the "recommended" badge on its values, the proposal once on the home screen, the row that applies later,
// nothing while the game runs and nothing at all with an engine that cannot say. And the performance panel asked at launch (Off / FPS only / Full).
const vm=require("vm"),fs=require("fs"),path=require("path");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
function el(id){const e={id,_t:"",className:"",children:[],_q:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},
  nextSibling:{nodeValue:"?"}};return e;}
const ids={};const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>true};
const sent=[],L={};const nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}};
const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
  addEventListener(t,f,o){(L[t]=L[t]||[]).push({f,cap:o===true||!!(o&&o.capture)});},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx),host=m=>ctx.window.host(m);
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const item=(key,value,values)=>({key,label:key,about:"",section:"picture",value,values});
const items=()=>[item("upscaler_mode","balanced",["default","quality","balanced","performance"]),item("frame_generation","2x",["default","off","2x","3x"]),item("texture_detail","default",["default","full","1 level down"])];
// As the host sends it: the engine would change the upscaler's mode and a budget the launcher has no row for; on a new install it also recommends 2x, already set here.
const rec={pc:"A card, 16 GB",changes:[["upscaler_mode","quality"],["stream_budget","default"]],values:{upscaler_mode:"quality",frame_generation:"2x",stream_budget:"default",console:"series-x"}};
const row=(s,id)=>`SECS.find(s=>s.id==="${s}").rows.find(r=>r.id==="${id}")`,has=(s,id)=>R(`!!${row(s,id)}`);
const tags=(s,id)=>R(`${row(s,id)}.opts().filter(o=>o[4]).map(o=>o[0]).join()`);
for(const lang of ["fr","en","es"]){
  sent.length=0;R("REC=null;RECASK=false;LSET=[];");
  host({type:"init",settings:{console:"series-s",display:{lang,news_seen:"9.9.9"},overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
  ok(sent.some(m=>m.cmd==="larp_recommend"),lang+" asks the host at the start");
  host({type:"engine",installed:true,source:"city-amd-cta",tag:"city-1.3.1-1",city:true,warm:true});
  host({type:"larp_settings",items:items()});
  // Nothing known yet: no row, no badge, no proposal.
  ok(!has("perf","recapply")&&!has("home","recnow")&&tags("image","upscaler_mode")==="",lang+" nothing before the engine answered");
  sent.length=0;host({type:"larp_recommend",can:true,rec});
  ok(has("home","recnow")&&has("home","reclater"),lang+" proposed on the home screen");
  ok(R("S.display.larp_rec_offered")==="1"&&sent.some(m=>m.cmd==="save"&&m.settings.display.larp_rec_offered==="1"),lang+" the proposal is noted in the launcher's settings");
  const head=R(`${row("home","recnow")}.head()`);
  ok(head[0].length>10&&/Series X/.test(head[1])&&!/stream_budget|undefined|\{\d\}|rec[A-Z]/.test(head.join()),lang+" what it proposes is named: "+head.join(" | "));
  // The badge: on the recommended value only, an option already on it included, and beside the console's.
  ok(tags("image","upscaler_mode")==="quality",lang+" badge on the upscaler's mode: "+tags("image","upscaler_mode"));
  ok(tags("perf","frame_generation")==="2x"&&tags("perf","texture_detail")===""&&tags("perf","console")==="series-x",lang+" badges elsewhere");
  R(`sec=SECS.findIndex(s=>s.id==="image");rcur=SECS[sec].rows.findIndex(r=>r.id==="upscaler_mode");zone="list";shown="";draw();enter();`);
  const drawn=ids["vals"].children.map(d=>/class="tag"/.test(d._h)?d._q[".tag"].textContent:"");
  ok(drawn.length===4&&drawn.filter(Boolean).length===1&&drawn[1]===R(`T("recTag")`)&&drawn[1].length>5&&drawn[1]!=="recTag",lang+" badge drawn "+JSON.stringify(drawn));
  ok(ids["p-text"].textContent.includes(R(`T("recLine",lv("quality"))`)),lang+" the row's text names the recommended value");
  R(`back(true)`);
  // The row in Performance says how many would change (the console and the mode), and applies through the launcher's own writes.
  ok(/2/.test(R(`${row("perf","recapply")}.val()`))&&/A card, 16 GB/.test(R(`${row("perf","recapply")}.about()`)),lang+" row: "+R(`${row("perf","recapply")}.val()`));
  // Not now: the proposal goes, the row stays, and nothing was written.
  sent.length=0;R(`${row("home","reclater")}.act()`);
  ok(!has("home","recnow")&&has("perf","recapply")&&!sent.some(m=>m.cmd==="larp_set"),lang+" not now");
  // Never while the game runs.
  host({type:"running"});sent.length=0;R(`${row("perf","recapply")}.act()`);
  ok(!sent.some(m=>m.cmd==="larp_set"||m.cmd==="save")&&R("S.console")==="series-s"&&ids["status"].textContent.length>5,lang+" nothing applied while the game runs: "+JSON.stringify(sent));
  host({type:"finished",code:0,seconds:100});
  ok(sent.some(m=>m.cmd==="larp_recommend"),lang+" asked again after the game");
  sent.length=0;R(`${row("perf","recapply")}.act()`);
  const sets=sent.filter(m=>m.cmd==="larp_set").map(m=>m.key+"="+m.value).join();
  ok(sets==="upscaler_mode=quality"&&R("S.console")==="series-x"&&sent.some(m=>m.cmd==="save"&&m.settings.console==="series-x"),lang+" applied: "+sets+" "+R("S.console"));
  ok(/2/.test(ids["status"].textContent)&&!/recDone|\{0\}/.test(ids["status"].textContent),lang+" said: "+ids["status"].textContent);
  // The host's answers after it: the file with the new value, nothing left to change. The badges stay.
  host({type:"larp_settings",items:items().map(s=>s.key==="upscaler_mode"?Object.assign(s,{value:"quality"}):s)});
  host({type:"larp_recommend",can:true,rec:Object.assign({},rec,{changes:[]})});
  ok(!R(`${row("perf","recapply")}.isSet()`)&&tags("image","upscaler_mode")==="quality"&&!has("home","recnow"),lang+" nothing left, badges kept");
  // Already offered at an earlier start: no proposal, the row only.
  R("REC=null;RECASK=false;LSET=[];");
  host({type:"init",settings:{console:"series-s",display:{lang,news_seen:"9.9.9",larp_rec_offered:"1"},overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
  host({type:"larp_settings",items:items()});host({type:"larp_recommend",can:true,rec});
  ok(!has("home","recnow")&&has("perf","recapply")&&R(`${row("perf","recapply")}.isSet()`),lang+" proposed once only");
  // An engine without the command: nothing of it shows.
  host({type:"larp_recommend",can:false,rec:{pc:"",changes:[],values:{}}});
  ok(!has("perf","recapply")&&!has("home","recnow")&&tags("image","upscaler_mode")===""&&tags("perf","console")==="",lang+" hidden with an engine that cannot recommend");
  // The performance panel at launch: off unless chosen, three choices with LarpCity, kept in the launcher's settings.
  const ovl=row("perf","ovl");
  ok(R(`${ovl}.get()`)===""&&!R(`${ovl}.isSet()`)&&R(`${ovl}.opts().map(o=>o[0]).join()`)===",mini,full",lang+" panel off by default, three choices");
  ok(/F9/.test(R(`${ovl}.about`))&&R(`${ovl}.opts()`).every(o=>o[1]&&!/^ovl/.test(o[1])),lang+" the text names F9");
  sent.length=0;R(`${ovl}.set("mini")`);
  ok(R("S.display.larp_overlay")==="mini"&&sent.some(m=>m.cmd==="save"&&m.settings.display.larp_overlay==="mini")&&R(`${ovl}.val()`)===R(`T("ovlMini")`),lang+" FPS only kept");
  R(`${ovl}.set("full")`);ok(R(`${ovl}.val()`)===R(`T("ovlFull")`),lang+" full kept");
  // Another engine has one panel: two choices, and an earlier "FPS only" reads as the panel it gets.
  R(`${ovl}.set("mini")`);host({type:"engine",installed:true,source:"cta",tag:"x",city:false,warm:true});
  ok(R(`${ovl}.opts().map(o=>o[0]).join()`)===",full"&&R(`${ovl}.get()`)==="full",lang+" one panel without LarpCity");
  R(`${ovl}.set("")`);ok(!R(`${ovl}.isSet()`)&&R(`${ovl}.val()`)===R(`T("ovlOff")`),lang+" off again");}
// The host's side, when the sources are given: the command answered, and the two sizes passed to the engine.
const src=process.argv[2];
if(src){const main=fs.readFileSync(path.join(src,"main.rs"),"utf8"),be=fs.readFileSync(path.join(src,"backend.rs"),"utf8");
  ok(/"larp_recommend" => \{/.test(main)&&/"type": "larp_recommend", "can"/.test(main),"host answers larp_recommend");
  ok(/"mini" => Some\("mini"\)/.test(be)&&/"full" => Some\("medium"\)/.test(be)&&/cmd\.env\("LARP_PERF_OVERLAY", size\)/.test(be),"host passes LARP_PERF_OVERLAY");
  ok(!/"recommend"\)[^;]*"--apply"|arg\("--apply"\)/.test(be),"the host never runs recommend --apply");}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
