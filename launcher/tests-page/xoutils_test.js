// Outils redone (lot x-partie): Benchmark is VIrage (its panel and one button with the engine and the minutes, « Comparer les N
// moteurs », Larp left out and said, the conditions, the run live with the PC's readings, the comparison with the best marked and
// the passes hatched when not measured, honest with no run, the latest measures; the free measure and the history under △), the
// comparison of before mended (vrCompare on a real HTMLCollection, empty, partial and malformed history), Stockage (what can go in
// one figure and one button, asked first, never while the game runs), Diagnostic (the checks from what the page knows, each with
// its verdict and its action, then the report, the PC, the pad, the logs). The host messages unchanged.
const vm=require("vm"),fs=require("fs"),path=require("path"),{execFileSync}=require("child_process");
function page(code){const ids={},DL={},L={};
  function el(id){const e={id,_t:"",className:"",children:[],_q:{},_a:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
    style:{setProperty(){}},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];this._q={};String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
    appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},
    setAttribute(k,v){this._a[k]=String(v)},getAttribute(k){return k in this._a?this._a[k]:null},scrollIntoView(){},addEventListener(){},remove(){},nextSibling:{nodeValue:"?"}};return e;}
  const root=el("html");root._a["data-intro"]="0";
  const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:root,hasFocus:()=>true,addEventListener(t,f){(DL[t]=DL[t]||[]).push(f);}};
  const sent=[],nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}};
  const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},matchMedia:()=>({matches:false}),
    addEventListener(t,f){(L[t]=L[t]||[]).push(f);},requestAnimationFrame(){},setInterval(){},setTimeout(){return 0},clearTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},
    getComputedStyle:()=>({getPropertyValue:()=>"",paddingLeft:"0"}),console,innerWidth:1920,innerHeight:1080};
  ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  return {ids,sent,root,R:c=>vm.runInContext(c,ctx),host:m=>ctx.window.host(m)};}
const script=html=>{const i=html.lastIndexOf("<script>"),j=html.lastIndexOf("</script>");return html.slice(i+8,j);};
const NOW=fs.readFileSync(path.join(__dirname,"dash_script.js"),"utf8");
const BEFORE=(()=>{for(const r of ["6c1ded8","HEAD"])try{return [r,execFileSync("git",["show",r+":launcher/ui/dash.html"],{cwd:path.join(__dirname,".."),encoding:"utf8",maxBuffer:64<<20,stdio:["ignore","pipe","ignore"]})];}catch(e){}})();
const OLD=script(BEFORE[1]);
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);},J=x=>JSON.stringify(x),MB=2**20,GB=2**30;
const ENG4={type:"engine",source:"city-amd-cta",tag:"v1.4",warm:true,installed:true,larp_saves:true,vodka:{installed:true,tag:"v0.8.1",saves:true,prepared:{shaders:900}},
  bogdy:{installed:true,tag:"v1.0",saves:false,prepared:{shaders:5},amd:true},mandy:{installed:true,tag:"2.1.2",saves:false,prepared:null}};
const ENG1={type:"engine",source:"city-amd-cta",tag:"v1.4",warm:true,installed:true,larp_saves:true,vodka:{installed:false,tag:"",saves:false}};
const TABLE={larp:{confidence:"named"},vodka:{confidence:"named",needs:"0.7.3"},bogdy:{confidence:"untested"},mandy:{confidence:"mandy"}};
const tool=(o,runs)=>Object.assign({type:"virage_tool",state:"present",version:"0.7.3",source:"ours",newest:true,offer:{version:"0.7.3"},tracks:["virage-reference"],table:TABLE,runs:runs||[],running:false,getting:false},o||{});
const SET={console:"series-x",output:"2560x1440",upscaler:"fsr",mode:"balanced",fg:"off"};
const PASSES=[65.79,52.18,55.47,56.15,55.28,47.07].map((fps,i)=>({index:i+1,part:"p"+i,name:"day",status:"complete",fps,p95:20,p99:22}));
const rec=(engine,at,o)=>Object.assign({id:engine+"-"+at.replace(/\D/g,""),engine,engine_version:"x",at,virage:"1.1.2",track:"portwatch-short",track_sha256:"2bac",status:"complete",diagnostic:false,
  setup:Object.assign({},SET),card:"Some GPU",fps:53.25,fps_passes:55.32,p50:18.35,p95:24.37,p99:27.51,low1:41.2,low01:33.1,samples:23917,seconds:449,wall:640,passes:PASSES,dir:""},o||{});
function feed(p,lang,four){p.R("sec=0;rcur=0;zone='list'");
  p.host({type:"init",settings:{console:"series-x",display:{lang,news_seen:"9.9.9",tour:"done"},overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
  p.host(four===false?ENG1:ENG4);p.host({type:"game",exe:"C:\\g\\x.exe",ok:true});p.host({type:"bench",runs:[]});p.R("rebuild()");}
const T=(p,k,...a)=>p.R(`T(${J(k)}${a.map(x=>","+J(x)).join("")})`);
const go=(p,id)=>p.R(`(sec=SECS.findIndex(s=>s.id===${J(id)}),zone="list",rcur=0,draw(),SECS[sec].id)`);
const id=p=>p.R("(SECS[sec].rows[rcur]||{}).id");
const runCmds=p=>p.sent.filter(m=>/^virage_(run|stop)$/.test(m.cmd)).map(m=>[m.cmd,m.engine,m.all]);

for(const lang of ["fr","en","es"]){
  // 1. Benchmark: VIrage's panel, its button named with the engine and the minutes, Larp left out and said; the same "virage_run" as before.
  {const p=page(NOW);feed(p,lang);p.host(tool());go(p,"bench");
    ok(p.R("SECS[sec].tab")==="tools"&&p.ids.page.classList.contains("xpbn"),lang+" Benchmark in Outils, as VIrage");
    ok(id(p)==="vr_go"&&p.R("ROWEL[rcur]._t.textContent")===T(p,"xpVrGo","Vodka",4),lang+" one main button: "+p.R("ROWEL[rcur]._t.textContent"));
    ok(p.R("ROWEL[SECS[sec].rows.findIndex(r=>r.id==='vr_all')]._t.textContent")===T(p,"xpVrAll",3,12),lang+" « Comparer les 3 moteurs » (Larp left out)");
    ok(p.ids["xp-vck"].innerHTML.includes(T(p,"xpVrLarpOff"))&&p.ids["xp-vck"].innerHTML.includes(T(p,"xpCkTool","0.7.3")),lang+" the conditions: the tool, Larp said "+p.ids["xp-vck"].innerHTML.slice(0,200));
    ok(p.ids["xp-vck"].innerHTML.includes(T(p,"xpCkShNo","Mandy").slice(0,10))||p.ids["xp-vck"].innerHTML.includes("Mandy"),lang+" Mandy's shaders not prepared said");
    ok(p.ids["xp-vr"].innerHTML.includes(T(p,"xpCmpNone")),lang+" no run: said honestly");
    for(const all of [false,true]){const o=page(OLD);feed(o,lang);o.host(tool());o.R(`sec=SECS.findIndex(s=>s.id==='bench');BN.eng='vodka';vrGo(${all})`);o.sent.length=0;o.R("askNav('left');askNav('a')");
      const q=page(NOW);feed(q,lang);q.host(tool());go(q,"bench");q.R(`rcur=SECS[sec].rows.findIndex(r=>r.id===${J(all?"vr_all":"vr_go")});draw();nav('a')`);ok(q.R("!!ASK"),lang+" asked first "+all);q.sent.length=0;q.R("askNav('left');askNav('a')");
      ok(J(runCmds(q))===J(runCmds(o))&&runCmds(q).length===1&&runCmds(q)[0][2]===all,lang+" the start of before, all="+all+": "+J(runCmds(q))+" "+J(runCmds(o)));}
    // △: the history and the free measure; the controls of before.
    p.R("nav('min')");const xi=p.R("XS.items.map(x=>x&&x.id)");ok(["xp_more","bn_eng","vr_track","vr_tool","vr_stats","bn_dur","bn_go"].every(x=>xi.includes(x)),lang+" △: "+J(xi));
    p.R("XS.cur=0;nav('a')");ok(p.R("XP.bview")==="more"&&p.ids["xp-more"].classList.contains("show"),lang+" the history and the free measure opened");p.R("XP.bview='';draw()");}
  // Larp alone: the button says VIrage is off for it, and asks nothing.
  {const p=page(NOW);feed(p,lang,false);p.host(tool());go(p,"bench");ok(p.R("ROWEL[rcur]._t.textContent")===T(p,"vrOffVal","Larp")&&p.ids["xp-vck"].innerHTML.includes(T(p,"xpVrLarpOff")),lang+" Larp alone: off, said "+p.R("ROWEL[rcur]._t.textContent"));
    ok(!p.R("SECS[sec].rows.some(r=>r.id==='vr_all')"),lang+" Larp alone: nothing to compare");}
  // No tool yet: the button downloads it.
  {const p=page(NOW);feed(p,lang);p.host(tool({state:"missing",version:""}));go(p,"bench");ok(p.R("ROWEL[rcur]._t.textContent")===T(p,"xpVrGet",12),lang+" to download: "+p.R("ROWEL[rcur]._t.textContent"));}

  // 2. A run live: the passes, the PC's readings with their sparklines, the CPU temperature said unreadable, the frames per second left
  // to the game's own panel (the launcher has no live number for them); « Arrêter la mesure » asks, then the stop of before.
  {const p=page(NOW);feed(p,lang);p.host(tool());go(p,"bench");
    p.host({type:"virage_step",kind:"begin",engine:"vodka",n:1,of:1});p.host({type:"virage_step",kind:"expected",engine:"vodka",minutes:11});p.host({type:"virage_step",kind:"pass",engine:"vodka",pass:3,of:6,name:"downtown"});
    for(let k=0;k<5;k++)p.host({type:"virage_step",kind:"sys",engine:"vodka",sample:{cpu:40+k,cpu_game:30,ram_mb:14000,ram_total_mb:32768,commit_mb:20000,commit_limit_mb:40000,pagefile_pct:12,gpu:95,gpu_game:94,vram_mb:12000,gpu_temp:70+k}});
    const h=p.ids["xp-vr"].innerHTML;ok(h.includes(T(p,"xpLiveH"))&&h.includes(T(p,"xpLivePass","Vodka",3,6))&&h.includes(T(p,"xpLNoRead"))&&h.includes("<svg"),lang+" live: the pass, the readings, CPU temperature unreadable");
    ok(h.includes(">44<")&&h.includes(">74<")&&h.includes(">5<"),lang+" the latest CPU %, GPU temperature, the number of readings");
    ok(p.ids["xp-vlive"].innerHTML.includes("now"),lang+" the passes' progress on the left");
    ok(p.R("ROWEL[rcur]._t.textContent")===T(p,"xpLStop")&&p.ids["h-a"].textContent===T(p,"xpLStop"),lang+" « Arrêter la mesure » on the button and on ✕");
    p.R("nav('a')");p.sent.length=0;p.R("askNav('left');askNav('a')");ok(J(p.sent.map(m=>m.cmd))===J(["virage_stop"]),lang+" the stop of before "+J(p.sent.map(m=>m.cmd)));}

  // 3. The comparison: the best marked when the settings match; a partial run's missing passes hatched; Larp said off; dates.
  {const p=page(NOW);feed(p,lang);const R=[rec("vodka","2026-12-20T18:00:00Z",{fps:60}),rec("bogdy","2026-12-20T19:00:00Z",{fps:50,passes:PASSES.slice(0,4)}),rec("larp","2026-12-19T19:00:00Z",{status:"stopped",fps:null,passes:[]})];
    p.host(tool({},R));go(p,"bench");const h=p.ids["xp-vr"].innerHTML;
    ok(h.includes(T(p,"xpCmpBest","Vodka",p.R("num(60)"),20,"VIctory Bogdy").slice(0,8)),lang+" the headline names the best "+h.slice(0,160));
    ok((h.match(/class="xpcr best"/g)||[]).length===1&&h.includes(T(p,"xpCmpBestTag")),lang+" one best marked");
    ok((h.match(/class="no"/g)||[]).length===2&&h.includes(T(p,"xpCmpParts",4,6)),lang+" Bogdy's two missing passes hatched, « 4 passages sur 6 »");
    ok(h.includes(T(p,"xpCmpOff")),lang+" Larp: VIrage off for it, said");
    ok(h.includes(p.R("bnDate('2026-12-20T18:00:00Z')")),lang+" the date of each run");
    ok(p.ids["xp-vlast"].innerHTML.split('class="xpvlr"').length-1===3,lang+" the latest measures listed");}

  // 4. The comparison of before mended: vrCompare on children that are an HTMLCollection (no forEach) used to throw in the
  // m-stats wrapper; with an empty, partial and malformed history it draws without an exception.
  for(const code of [OLD,NOW]){const p=page(code);feed(p,lang);
    const H=[[],[rec("vodka","2026-12-20T18:00:00Z")],[rec("vodka","2026-12-20T18:00:00Z",{passes:PASSES.slice(0,2),system:{cpu:{avg:40}}}),rec("bogdy","2026-12-20T19:00:00Z",{status:"failed",fps:null})],
      [rec("vodka","2026-12-20T18:00:00Z",{passes:"x",fps:undefined,setup:null,system:"?"}),rec("bogdy","2026-12-20T19:00:00Z",{passes:[null,{index:1,fps:null,status:"complete"},7],p95:null}),{engine:"mandy"},rec("vodka","2026-12-21T18:00:00Z",{passes:{a:1}})]];
    const res=H.map(runs=>{p.host(tool({},runs));return p.R(`(()=>{const kids=[],box=document.createElement("div"),note=document.createElement("div");
      box.appendChild=c=>{kids.push(c);return c;};Object.defineProperty(box,"children",{get(){const o={length:kids.length};kids.forEach((k,i)=>{o[i]=k;});o[Symbol.iterator]=Array.prototype[Symbol.iterator];return o;},set(v){kids.length=0;}});
      Object.defineProperty(box,"innerHTML",{set(v){kids.length=0;},get(){return "";}});BN.eng="vodka";
      try{vrCompare(box,note);return "ok "+kids.length;}catch(e){return "threw "+e.message;}})()`);});
    if(code===NOW)ok(res.every(r=>r.startsWith("ok")),lang+" now: empty, one, partial, malformed drawn "+J(res));
    else ok(res.some(r=>r.startsWith("threw")),lang+" before: it threw (the fault mended) "+J(res));}
  {const p=page(NOW);feed(p,lang);p.host(tool({},[rec("vodka","2026-12-20T18:00:00Z",{passes:"x",fps:"bad"}),{engine:"bogdy",status:"complete",fps:40,passes:null,track:"portwatch-short",track_sha256:"2bac"}]));
    let e="";try{go(p,"bench");}catch(x){e=x.message;}ok(!e&&p.ids["xp-vr"].innerHTML.length>0,lang+" the page with a malformed history: drawn "+e);}

  // 5. Stockage: « X à libérer sans risque », « Libérer X » asked then the deletion of before; the lines that can go; refused while the game runs.
  {const items=[{id:"larp\\bin_avant_maj",kind:"engine",state:"old",size:256*MB,engine:"larp"},{id:"vodka\\bin_old",kind:"engine",state:"old",size:744*MB,engine:"vodka"},
      {id:"larp\\logs",kind:"logs",state:"other",size:8*MB,engine:"larp"},{id:"larp\\cache\\shaders",kind:"shaders",state:"current",size:9*GB,engine:"larp"}];
    const st={type:"storage",engine:240*MB,vodka:310*MB,items,free:80*GB};
    const p=page(NOW);feed(p,lang);p.host(st);go(p,"store");
    ok(p.ids["xp-stbig"].innerHTML.includes(p.R(`fsize(${1000*MB})`))&&p.R("ROWEL[rcur]._t.textContent")===T(p,"xpStGo",p.R(`fsize(${1000*MB})`)),lang+" what can go and the button "+p.ids["xp-stbig"].innerHTML);
    p.sent.length=0;p.R("nav('a')");ok(p.R("!!ASK")&&!p.sent.some(m=>m.cmd==="storage_delete"),lang+" « Libérer » asked first");p.R("askNav('left');askNav('a')");
    const o=page(OLD);feed(o,lang);o.host(st);o.R("SECS.find(s=>s.id==='store').rows.find(r=>r.id==='st_all').act()");o.sent.length=0;o.R("askNav('left');askNav('a')");
    const del=q=>q.sent.filter(m=>m.cmd==="storage_delete").map(m=>{const c=Object.assign({},m);delete c.settings;return c;});
    ok(del(p).length===1&&J(del(p))===J(del(o)),lang+" the deletion of before "+J(del(p))+" "+J(del(o)));
    const q=page(NOW);feed(q,lang);q.host(st);go(q,"store");q.R("RUN=true;draw()");q.sent.length=0;q.R("nav('a')");
    ok(!q.R("!!ASK")&&!q.sent.some(m=>m.cmd==="storage_delete")&&q.R("ROWEL[rcur].classList.contains('off')"),lang+" nothing while the game runs");
    q.R("nav('down')");ok(q.R("ROWEL[rcur]._c.textContent")===T(q,"xpStAfter",q.R(`fsize(${256*MB})`)),lang+" a line says « after the game »");}

  // 6. Diagnostic: the checks of what the page knows, counted; a crash's check with « Rapport » sending the report of before; low
  // space with « Faire de la place »; then the report, the PC, the pad and the logs (the messages of before).
  {const p=page(NOW);feed(p,lang);p.host({type:"sysinfo",info:{cpu:"Some CPU",cores:8,threads:16,gpus:[{name:"Some GPU",vram_mb:16384}],ram_mb:32768,os:"Windows",build:"26100",screen:"2560x1440"}});
    p.host({type:"storage",engine:240*MB,items:[],free:12*GB});go(p,"diag");
    const n=p.R("ROWEL.filter(d=>d&&d._dg).length"),good=p.R("ROWEL.filter(d=>d&&d._dg&&d._dg()[0]==='ok').length");
    ok(n===7&&p.ids["xp-dn"].textContent===T(p,"xpDgN",good,n),lang+" « "+good+" contrôles sur "+n+" sont bons »: "+p.ids["xp-dn"].textContent);
    ok(p.R("SECS[sec].rows.find(r=>r.id==='dg:gpu').val()").includes("Some GPU"),lang+" the graphics card from the PC");
    ok(p.R("SECS[sec].rows.find(r=>r.id==='dg:disk').xdg()[0]")==="warn"&&p.R("SECS[sec].rows.find(r=>r.id==='dg:disk').xdg()[2]")==="xpDgClean",lang+" 12 Go free: little, « Faire de la place »");
    ok(p.R("SECS[sec].rows.find(r=>r.id==='dg:sh').xdg()[1]").includes("Mandy"),lang+" Mandy's shaders to prepare");
    p.host({type:"finished",code:-1073741819,seconds:30});p.R("draw()");const rr=p.R("SECS[sec].rows.find(r=>r.id==='dg:run').xdg()");ok(rr[0]==="bad"&&rr[2]==="xpDgReport",lang+" a crash: said, with « Rapport » "+J(rr));
    p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='dg:run');draw()");p.sent.length=0;p.R("nav('a')");ok(J(p.sent.map(m=>m.cmd))===J(["report"]),lang+" the report of before "+J(p.sent.map(m=>m.cmd)));
    p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='report');draw()");p.sent.length=0;p.R("nav('a')");ok(J(p.sent.map(m=>m.cmd))===J(["report"]),lang+" « Préparer un rapport »");
    p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='sysinfo');draw();nav('a')");ok(p.R("!!ASK")&&p.R('$("a-text").textContent').includes("Some CPU"),lang+" ✕ on the PC: its facts");p.R("askEnd(false)");
    p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='dg_logs');draw()");p.sent.length=0;p.R("nav('a')");const o=page(OLD);feed(o,lang);o.sent.length=0;o.R("SECS.find(s=>s.id==='eng').rows.find(r=>r.id==='logs').act()");
    const strip=q=>q.sent.map(m=>{const c=Object.assign({},m);delete c.settings;return c;});ok(J(strip(p))===J(strip(o))&&strip(p).length===1,lang+" the logs as before "+J(strip(p)));
    ok(p.ids["xs-d"].innerHTML===p.R("kesc(T('xpDgSub'))"),lang+" the line under the title");}}
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
