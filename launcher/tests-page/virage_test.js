// The VIrage benchmark on the Benchmark page: the tool's state (looked for, to download after a question naming its size, source
// and licence, downloading, present, Mandy's copy), a run asked with what it takes and what is turned off, its passes followed,
// stopped, its end told, the queue of every engine, the comparison (finished runs on one route revision only, the best marked when
// the settings match), the latest run's passes, the credit, and the same in the three languages. Nothing is started.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
function page(){const ids={};
  function el(id){const e={id,_t:"",className:"",children:[],_q:{},_a:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
    style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
    appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},
    setAttribute(k,v){this._a[k]=v;},scrollIntoView(){},nextSibling:{nodeValue:"?"}};return e;}
  const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>true};
  const sent=[],nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}};
  const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},addEventListener(){},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},
    AudioContext:function(){throw 0},getComputedStyle:()=>({getPropertyValue:()=>"#123456",paddingLeft:"0"}),console};
  ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  return {ids,sent,R:c=>vm.runInContext(c,ctx),host:m=>ctx.window.host(m)};}
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);},J=x=>JSON.stringify(x);
// Larp, Vodka, VIctory Bogdy and Mandy installed (Mandy's shaders not prepared).
function feed(p,lang){p.host({type:"init",settings:{console:"series-x",display:{lang,news_seen:"9.9.9",tour:"done"},overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
  p.host({type:"engine",source:"city-amd-cta",tag:"v1.4",warm:true,installed:true,vodka:{installed:true,tag:"v0.8.1",saves:true,prepared:{shaders:900}},
    bogdy:{installed:true,tag:"v1.0",saves:false,prepared:{shaders:5},amd:true},mandy:{installed:true,tag:"2.1.2",saves:false,prepared:null}});
  p.host({type:"game",exe:"C:\\g\\x.exe",ok:true});p.host({type:"bench",runs:[]});}
const TABLE={larp:{confidence:"named"},vodka:{confidence:"named",needs:"0.7.3"},bogdy:{confidence:"untested"},mandy:{confidence:"mandy"}};
const tool=(o,runs)=>Object.assign({type:"virage_tool",state:"present",version:"0.7.3",source:"ours",newest:true,offer:{version:"0.7.3"},tracks:["virage-reference"],table:TABLE,runs:runs||[],running:false,getting:false},o||{});
const SET={console:"series-x",output:"2560x1440",upscaler:"fsr",mode:"balanced",fg:"off"};
const PASSES=[["abismo-key-road",65.79,16.55,17.36],["vice-city-downtown-1",52.18,20.99,22.58],["atlantic-coast",55.47,19.82,21.26],["port-gellhorn-road",56.15,19.28,20.59],["jason-house",55.28,20.48,22.77],["fast-drive",47.07,26.43,29.77]]
  .map(([part,fps,p95,p99],i)=>({index:i+1,part,name:"day-night",status:"complete",fps,p95,p99}));
const rec=(engine,at,o)=>Object.assign({id:engine+"-"+at.replace(/\D/g,""),engine,engine_version:"x",at,virage:"1.1.2",track:"portwatch-short",track_sha256:"2bac",status:"complete",diagnostic:false,
  setup:Object.assign({},SET),card:"AMD Radeon RX 7800 XT",fps:53.25,fps_passes:55.32,p50:18.35,p95:24.37,p99:27.51,low1:41.2,low01:33.1,samples:23917,seconds:449,wall:640,passes:PASSES,dir:""},o||{});
// Lot x-partie: the comparison of before is the page's « Détails et mesure libre » view (△), opened here.
const open=p=>p.R("sec=SECS.findIndex(s=>s.id==='bench');zone='list';rcur=0;if(typeof XP!=='undefined')XP.bview='more';draw()");
const T=(p,k,...a)=>p.R("T("+[k,...a].map(J).join(",")+")");
const row=(p,id)=>p.R(`SECS[sec].rows.find(r=>r.id==='${id}').val()`),act=(p,id)=>p.R(`SECS[sec].rows.find(r=>r.id==='${id}').act()`);
const asked=p=>p.R("ASK?{title:$('a-title').textContent,text:$('a-text').textContent,yes:$('a-yes').textContent}:null"),yes=p=>p.R("askEnd(true)");
const vrows=p=>p.ids["v-vcmp"].children.filter(c=>/\bbnrow\b/.test(c.className)&&!/bnhd/.test(c.className));
const cells=r=>r.children.filter(c=>/^bncell/.test(c.className));

for(const lang of ["fr","en","es"]){
  // 1. Asked once at the page's opening; looked for meanwhile; its lines first, the timed benchmark after.
  {const p=page();feed(p,lang);p.sent.length=0;open(p);
    ok(p.sent.filter(m=>m.cmd==="virage_check").length===1,lang+" asked once "+J(p.sent.map(m=>m.cmd)));p.R("draw()");ok(p.sent.filter(m=>m.cmd==="virage_check").length===1,lang+" not again");
    ok(p.R("SECS[sec].rows.map(r=>r.id).join()")==="bn_eng,vr_tool,vr_go,vr_stats,vr_all,vr_track,bn_dur,bn_go",lang+" the lines "+p.R("SECS[sec].rows.map(r=>r.id).join()"));
    ok(row(p,"vr_tool")===T(p,"vrToolLook"),lang+" looking");ok(p.ids["v-vcmp"].children[0].textContent===T(p,"bnLoad"),lang+" reading");
    ok(p.ids["v-vhead"].textContent===T(p,"vrHead")&&p.ids["v-bhead"].textContent===T(p,"vrSessions"),lang+" VIrage first, the games after");
    p.R("SECS[sec].rows.find(r=>r.id==='bn_eng').set('vodka')");
    ok(p.R("SECS[sec].rows.find(r=>r.id==='vr_go').about()").includes("4")&&row(p,"vr_go")===T(p,"vrMin",4),lang+" its length said: "+row(p,"vr_go"));}
  // 2. The tool missing: a run asks for it first; the download asked with its size, source and licence, followed, then present.
  {const p=page();feed(p,lang);open(p);p.R("SECS[sec].rows.find(r=>r.id==='bn_eng').set('vodka')");p.host(tool({state:"missing",version:undefined}));
    ok(row(p,"vr_tool")===T(p,"vrToolMissing",12),lang+" to download "+row(p,"vr_tool"));ok(p.ids["v-vcmp"].children[0].textContent===T(p,"vrNone"),lang+" no run yet");
    p.sent.length=0;act(p,"vr_go");ok(p.ids.status.textContent===T(p,"vrNoTool")&&!p.sent.some(m=>m.cmd==="virage_run"),lang+" no run without the tool");
    const a=asked(p);ok(a&&a.title===T(p,"vrGetT","0.7.3")&&/github\.com\/VIrage-bench\/VIrage/.test(a.text)&&/GPL-3\.0/.test(a.text)&&a.text.includes("12")&&a.yes===T(p,"vrGetGo"),lang+" the question "+J(a));
    yes(p);ok(p.sent.filter(m=>m.cmd==="virage_get").length===1,lang+" downloaded once asked");
    p.host({type:"virage_step",kind:"get",step:"download",got:5*1048576});ok(row(p,"vr_tool")===T(p,"vrToolGet",p.R("num(5)")),lang+" the bytes got "+row(p,"vr_tool"));
    p.host({type:"virage_step",kind:"get",step:"check",got:0});ok(row(p,"vr_tool")===T(p,"vrToolCheck"),lang+" checked");
    p.sent.length=0;act(p,"vr_tool");ok(asked(p).title===T(p,"vrGetStopT"),lang+" asked again: stop");yes(p);ok(p.sent.some(m=>m.cmd==="virage_stop"),lang+" stopped");
    p.host(tool());ok(row(p,"vr_tool")===T(p,"vrToolOurs","0.7.3")&&p.R("VR.get")===null,lang+" present "+row(p,"vr_tool"));
    p.host(tool({source:"mandy",version:"0.7.2",newest:false}));ok(row(p,"vr_tool")===T(p,"vrToolMandy","0.7.2"),lang+" Mandy's copy");
    ok(p.R("SECS[sec].rows.find(r=>r.id==='vr_tool').about()").includes(T(p,"vrNewer","0.7.3")),lang+" the newer one offered");}
  // 3. A run: asked with its length, what is off, the shaders not prepared; sent; its passes followed; stopped when asked.
  {const p=page();feed(p,lang);open(p);p.host(tool());p.R("SECS[sec].rows.find(r=>r.id==='bn_eng').set('mandy')");p.sent.length=0;
    act(p,"vr_go");const a=asked(p);ok(a&&a.title===T(p,"vrAskT")&&a.text.includes(T(p,"vrAskTxt","Mandy",4))&&a.text.includes(T(p,"vrAskPrep","Mandy"))&&!a.text.includes(T(p,"vrAskUntested","Mandy")),lang+" asked "+J(a));
    ok(!p.sent.some(m=>m.cmd==="virage_run"),lang+" nothing before the answer");yes(p);
    const r=p.sent.find(m=>m.cmd==="virage_run");ok(r&&r.engine==="mandy"&&r.track==="portwatch-short"&&r.all===false,lang+" sent "+J(r));ok(row(p,"vr_go")===T(p,"vrLvAsked"),lang+" starting");
    p.host({type:"running",exe:"virage.exe",variant:"VIrage",virage:"mandy"});p.host({type:"virage_step",kind:"begin",engine:"mandy",n:1,of:1});ok(row(p,"vr_go")===T(p,"vrLvLoad","Mandy"),lang+" loading "+row(p,"vr_go"));
    p.host({type:"virage_step",kind:"listed",engine:"mandy",pass:6,of:6,name:"fast-drive/day-night"});p.host({type:"virage_step",kind:"pass",engine:"mandy",pass:3,of:6,what:"checkpoint",name:"quarter"});
    ok(row(p,"vr_go")===T(p,"vrLvPass","Mandy",3,6,T(p,"vrW_checkpoint")),lang+" pass 3 of 6 "+row(p,"vr_go"));
    p.sent.length=0;act(p,"vr_go");ok(asked(p).title===T(p,"vrStopT"),lang+" asked again: stop");yes(p);ok(p.sent.some(m=>m.cmd==="virage_stop")&&!p.sent.some(m=>m.cmd==="virage_run"),lang+" stop sent");
    // Its end: told, kept, shown with its passes.
    p.host({type:"virage_done",run:rec("mandy","2026-12-21T12:08:43+01:00"),n:1,of:1,next:null});p.host({type:"idle"});
    ok(p.R("VR.live")===null&&p.ids.status.textContent===T(p,"vrDone","Mandy",p.R("num(53.25)")),lang+" done told "+p.ids.status.textContent);
    const R=vrows(p);ok(R.length===4+6&&R[3].engine==="mandy",lang+" the engines then the passes "+R.length);
    ok(cells(R[3])[0].children[0].textContent===T(p,"vrFps",p.R("num(53.25)"))&&cells(R[3])[1].children[0].textContent===T(p,"vrFps",p.R("num(41.2)"))&&cells(R[3])[2].children[0].textContent===T(p,"vrFps",p.R("num(33.1)")),lang+" mean, 1 % low, 0.1 % low");
    ok(R[4].pass===1&&R[4].children[0].children[0].textContent==="abismo-key-road"&&cells(R[9])[0].children[0].textContent===T(p,"vrFps",p.R("num(47.07)")),lang+" each pass");
    ok(R[0].children[1].textContent===T(p,"vrNoRun")&&R[2].children[0].children[1].textContent===T(p,"vrUntested"),lang+" not measured, untested said");
    ok(p.ids["v-vnote"].textContent===T(p,"vrOne"),lang+" one engine measured");
    ok(row(p,"vr_go")===T(p,"vrFps",p.R("num(53.25)")),lang+" its result on its line");}
  // 4. The comparison: the same settings and route revision, the best marked; another revision not compared; a failure said.
  {const p=page();feed(p,lang);open(p);
    p.host(tool({},[rec("larp","2026-12-21T10:00:00Z",{fps:48,p95:26,p99:30}),rec("vodka","2026-12-21T11:00:00Z",{fps:51,p95:23,p99:29}),rec("mandy","2026-12-21T12:00:00Z",{fps:50,p95:25,p99:27}),
      rec("bogdy","2026-12-21T13:00:00Z",{status:"failed",failure:"scenario_error",event:"camera_not_on_route",fps:null,passes:[]})]));
    p.R("SECS[sec].rows.find(r=>r.id==='bn_eng').set('larp')");const R=vrows(p).slice(0,4);
    ok(J(R.map(r=>r.engine))===J(["larp","vodka","bogdy","mandy"]),lang+" in order");
    ok(cells(R[1])[0].className.includes("best")&&cells(R[3])[2].className.includes("best")&&cells(R[1])[1].className.includes("best")&&!cells(R[0])[0].className.includes("best"),lang+" the best of each marked");
    ok(cells(R[1])[0].children[1].children[0].style.width==="100.0%",lang+" the bar to the best");
    ok(R[2].children[1].textContent.includes(T(p,"vrX_route")),lang+" the failure said "+R[2].children[1].textContent);
    ok(p.ids["v-vnote"].textContent===T(p,"vrSame"),lang+" the same: "+p.ids["v-vnote"].textContent);
    p.host(tool({},[rec("larp","2026-12-21T10:00:00Z",{track_sha256:"old"}),rec("vodka","2026-12-21T11:00:00Z",{setup:Object.assign({},SET,{mode:"quality"})}),rec("mandy","2026-12-21T12:00:00Z",{diagnostic:true}),rec("mandy","2026-12-21T09:00:00Z",{status:"contaminated"})]));
    const n=p.ids["v-vnote"].textContent;ok(n.includes(T(p,"vrRev","Larp"))&&vrows(p)[0].children[1].className==="bnno",lang+" another revision not compared: "+n);
    ok(vrows(p)[3].children[1].className==="bnno",lang+" a diagnostic or spoiled run not compared");
    p.host(tool({},[rec("larp","2026-12-21T10:00:00Z"),rec("vodka","2026-12-21T11:00:00Z",{setup:Object.assign({},SET,{mode:"quality"})})]));
    ok(p.ids["v-vnote"].textContent.includes(T(p,"vrF_mode")+" (balanced / quality)")&&!vrows(p).some(r=>cells(r).some(c=>c.className.includes("best"))),lang+" what differs, no winner: "+p.ids["v-vnote"].textContent);}
  // 5. Every engine in turn: Vodka needs 0.7.3; the queue sent, its next engine told, stopped at the first failure.
  {const p=page();feed(p,lang);open(p);p.host(tool({version:"0.7.2",source:"mandy",newest:false}));
    {const q=page();feed(q,lang);q.host(tool({},[rec("vodka","2026-12-21T11:00:00Z",{virage:"0.7.3"}),rec("mandy","2026-12-21T12:00:00Z")]));open(q);
      q.host({type:"virage_done",run:rec("bogdy","2026-12-21T13:00:00Z",{warnings:["cold","settings","unknown"]}),n:1,of:1,next:null});
      ok(q.ids.status.textContent.includes(T(q,"vrWn_cold")+", "+T(q,"vrWn_settings"))&&q.ids["v-vnote"].textContent.includes(T(q,"vrWnNote")),lang+" VIrage's own warnings told: "+q.ids.status.textContent);
      ok(q.R("vrPicked('vodka')")===null&&q.R("!!vrPicked('mandy')")&&q.ids["v-vnote"].textContent.includes(T(q,"vrOldRuns")),lang+" a 0.7 result is left aside and said: "+q.ids["v-vnote"].textContent);}
    ok(row(p,"vr_all")===T(p,"vrAllVal",3,12),lang+" three engines (Larp off for now), their length "+row(p,"vr_all"));
    p.sent.length=0;act(p,"vr_all");ok(!p.R("ASK")&&p.ids.status.textContent===T(p,"vrOld","0.7.2","0.7.3"),lang+" Vodka needs 0.7.3: "+p.ids.status.textContent);
    p.host(tool());act(p,"vr_all");const a=asked(p);ok(a.title===T(p,"vrAskAll",3)&&a.text.includes(T(p,"vrAskUntested","VIctory Bogdy")),lang+" the queue asked "+J(a));yes(p);
    const r=p.sent.find(m=>m.cmd==="virage_run");ok(r&&r.all===true&&r.engine==="vodka",lang+" queue sent "+J(r));
    p.host({type:"running",exe:"virage.exe"});p.host({type:"virage_step",kind:"begin",engine:"vodka",n:1,of:3});ok(row(p,"vr_all")===T(p,"vrLvQueue",T(p,"vrLvLoad","Vodka"),1,3),lang+" first of three "+row(p,"vr_all"));
    p.host({type:"virage_done",run:rec("vodka","2026-12-21T10:00:00Z"),n:1,of:3,next:"bogdy"});ok(p.ids.status.textContent.endsWith(T(p,"vrDoneNext","VIctory Bogdy"))&&p.R("VR.live.engine")==="bogdy",lang+" next told");
    p.host({type:"virage_done",run:rec("bogdy","2026-12-21T10:20:00Z",{status:"failed",failure:"hook_not_loaded",fps:null,passes:[]}),n:2,of:3,next:null});p.host({type:"idle"});
    ok(p.R("VR.live")===null&&p.ids.status.textContent===T(p,"vrFail","VIctory Bogdy",T(p,"vrX_hook_not_loaded")),lang+" stopped at the failure "+p.ids.status.textContent);
    ok(p.R("vrPicked('vodka').id")==="vodka-20261221100000",lang+" what was done kept");}
  // Larp: not offered for now (the card is lost at the start of the run); said on its line and when asked, nothing sent; its runs stay in the table.
  {const p=page();feed(p,lang);open(p);p.host(tool({},[rec("larp","2026-12-21T09:00:00Z")]));p.R("SECS[sec].rows.find(r=>r.id==='bn_eng').set('larp')");p.sent.length=0;
    ok(row(p,"vr_go")===T(p,"vrOffVal","Larp"),lang+" off said on the line "+row(p,"vr_go"));act(p,"vr_go");const a=asked(p);
    ok(a&&a.title===T(p,"vrOffT","Larp")&&a.text===T(p,"vrOffTxt","Larp"),lang+" why, when asked "+J(a));yes(p);ok(!p.sent.some(m=>m.cmd==="virage_run")&&p.R("VR.live")==null,lang+" nothing sent for Larp");
    ok(vrows(p).some(r=>r.engine==="larp"),lang+" Larp's earlier run still in the table");}
  // 6. Not while the game or a warm-up runs; a start the host refused leaves nothing waiting; untested said on its line.
  {const p=page();feed(p,lang);open(p);p.R("SECS[sec].rows.find(r=>r.id==='bn_eng').set('vodka')");p.host(tool());p.R("RUN=true");p.sent.length=0;act(p,"vr_go");ok(!p.R("ASK")&&p.ids.status.textContent===T(p,"vrBusy"),lang+" not while the game runs");
    p.R("RUN=false;WARMING=true");act(p,"vr_go");ok(!p.R("ASK"),lang+" not during a warm-up");p.R("WARMING=false");
    p.R("SECS[sec].rows.find(r=>r.id==='bn_eng').set('bogdy')");ok(row(p,"vr_go").endsWith(T(p,"vrUntested")),lang+" untested on its line");
    act(p,"vr_go");yes(p);p.host({type:"error",message:"Le jeu tourne déjà."});p.host({type:"idle"});ok(p.R("VR.live")===null,lang+" a refused start leaves nothing");}
  // 7. The credit in Système, with its licence.
  {const p=page();feed(p,lang);const c=p.R("(s=>{const i=s.rows.findIndex(r=>r.id==='about_virage');return i>0&&s.rows[i-1].id==='about'?[s.rows[i].val(),s.rows[i].about()]:null})(SECS.find(s=>s.id==='sys'))");
    ok(c&&c[0]==="GPL-3.0-or-later"&&/VIrage-bench/.test(c[1]),lang+" credited "+J(c));}}
// Every word in the three languages.
{const p=page();const k=l=>p.R(`Object.keys(I18N.${l}).filter(k=>/^vr[A-Z_]/.test(k)).sort().join()`);ok(k("fr")===k("en")&&k("fr")===k("es")&&k("fr").split(",").length>80,"the same words in fr, en, es");
  const same=p.R("Object.keys(I18N.fr).filter(k=>/^vr[A-Z_]/.test(k)).filter(k=>I18N.fr[k]===I18N.en[k]&&!/^vr(ToolOurs|LvQueue|Ms|Fps|F_upscaler|Credit|HSet|Head)$/.test(k)&&I18N.fr[k].length>12).join()");ok(same==="","fr and en differ: "+same);}
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
