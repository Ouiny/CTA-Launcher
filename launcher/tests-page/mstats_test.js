// The VIrage benchmark's statistics (lot m-stats): the option that shows the engine's panel (on unless turned off, sent with the
// run, refused while a run is under way), the live line with the launcher's samples ("—" for what is not read), a card lost named,
// a window closed by the player told as his stop, Larp's Safe Mode marker told, and the system line of each engine in the
// comparison, flagged when the machine was at its limit. In the three languages. Nothing is started.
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
function feed(p,lang,display){p.host({type:"init",settings:{console:"series-x",display:Object.assign({lang,news_seen:"9.9.9",tour:"done"},display||{}),overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
  p.host({type:"engine",source:"city-amd-cta",tag:"v1.4",warm:true,installed:true,vodka:{installed:true,tag:"v0.8.1",saves:true,prepared:{shaders:900}},
    bogdy:{installed:true,tag:"v1.0",saves:false,prepared:{shaders:5},amd:true},mandy:{installed:true,tag:"2.1.2",saves:true,prepared:{shaders:9}}});
  p.host({type:"game",exe:"C:\\g\\x.exe",ok:true});p.host({type:"bench",runs:[]});}
const TABLE={larp:{confidence:"named"},vodka:{confidence:"named"},bogdy:{confidence:"named"},mandy:{confidence:"mandy"}};
const tool=runs=>({type:"virage_tool",state:"present",version:"0.7.3",source:"ours",newest:true,offer:{version:"0.7.3"},tracks:["virage-reference"],table:TABLE,runs:runs||[],running:false,getting:false});
const SET={console:"series-x",output:"2560x1440",upscaler:"fsr",mode:"balanced",fg:"off"};
const SYS={samples:440,passes_only:true,cpu_avg:41.2,cpu_peak:77,gpu_avg:96.4,gpu_peak:100,ram_avg_mb:20000,ram_peak_mb:21504,ram_total_mb:32768,commit_peak_mb:30720,commit_limit_mb:65536,
  vram_avg_mb:10000,vram_peak_mb:11264,vram_total_mb:16384,gpu_temp_avg:66,gpu_temp_max:71,ram_full:false,vram_full:false,paging:false};
const rec=(engine,at,o)=>Object.assign({id:engine+"-"+at.replace(/\D/g,""),engine,engine_version:"x",at,virage:"1.1.2",track:"portwatch-short",track_sha256:"2bac",status:"complete",diagnostic:false,
  setup:Object.assign({},SET),card:"card",fps:53.25,fps_passes:55.3,p50:18,p95:24,p99:27,low1:41.2,low01:33.1,samples:23917,seconds:449,wall:640,passes:[{index:1,part:"a",name:"b",status:"complete",fps:50,p95:20,p99:22}],dir:""},o||{});
// Lot x-partie: the comparison of before is the page's « Détails et mesure libre » view (△), opened here.
const open=p=>p.R("sec=SECS.findIndex(s=>s.id==='bench');zone='list';rcur=0;if(typeof XP!=='undefined')XP.bview='more';draw()");
const T=(p,k,...a)=>p.R("T("+[k,...a].map(J).join(",")+")");
const R=(p,id)=>`SECS[sec].rows.find(r=>r.id==='${id}')`;
const yes=p=>p.R("askEnd(true)");

for(const lang of ["fr","en","es"]){
  // 1. The option: on by default, sent with the run; turned off, saved and sent off; refused during a run.
  {const p=page();feed(p,lang);p.host(tool());open(p);p.R("SECS[sec].rows.find(r=>r.id==='bn_eng').set('vodka')");
    ok(p.R(`${R(p,"vr_stats")}.val()`)===T(p,"vsYes"),lang+" on by default");
    ok(/panneau|panel/i.test(p.R(`${R(p,"vr_stats")}.about()`))&&/—/.test(p.R(`${R(p,"vr_stats")}.about()`)),lang+" its cost and the CPU temperature told");
    p.R(`${R(p,"vr_go")}.act()`);yes(p);let s=p.sent.find(m=>m.cmd==="virage_run");
    ok(s&&s.stats===true,lang+" sent on: "+J(s));
    p.host({type:"virage_step",kind:"sys",engine:"larp",sample:{t:3,cpu:40.2,gpu:97.6,ram_mb:20480,ram_total_mb:32768,vram_mb:10240,gpu_temp:65}});
    const live=p.R(`${R(p,"vr_go")}.val()`);ok(live.includes(T(p,"vsLive","40 %","98 %",T(p,"vsGB",p.R("num(20)"))+" / "+T(p,"vsGB",p.R("num(32)")),T(p,"vsGB",p.R("num(10)")),"65 °C","—")),lang+" the live line: "+live);
    p.R(`${R(p,"vr_stats")}.set("0")`);ok(p.R("S.display.virage_stats")===undefined,lang+" not changed during a run");
    p.host({type:"virage_done",run:rec("larp","2026-12-21T10:00:00+01:00"),n:1,of:1,next:null});p.host({type:"idle"});
    p.sent.length=0;p.R(`${R(p,"vr_stats")}.set("0")`);ok(p.R("S.display.virage_stats")==="0"&&p.sent.some(m=>m.cmd==="save"),lang+" turned off and saved");
    ok(p.R(`${R(p,"vr_stats")}.val()`)===T(p,"vsNo"),lang+" shown off");
    p.R(`${R(p,"vr_go")}.act()`);yes(p);s=p.sent.find(m=>m.cmd==="virage_run");ok(s&&s.stats===false,lang+" sent off: "+J(s));}
  // 2. A card lost, a window closed by the player, Larp's marker.
  {const p=page();feed(p,lang);p.host(tool());open(p);
    p.host({type:"virage_done",run:rec("larp","2026-12-21T10:00:00+01:00",{status:"failed",failure:"gpu_lost",fps:null,safe_mode:"cleared"}),n:1,of:1,next:null});
    const st=p.ids.status.textContent;ok(st.includes(T(p,"vrX_gpu_lost"))&&st.includes(T(p,"vsMarkCleared")),lang+" card lost and marker cleared: "+st);
    ok(/carte graphique a décroché|graphics card dropped out|tarjeta gráfica dejó de responder/.test(st),lang+" in plain words");
    p.host({type:"virage_done",run:rec("larp","2026-12-21T11:00:00+01:00",{status:"failed",failure:"game_exited",safe_mode:"kept"}),n:1,of:1,next:null});
    ok(p.ids.status.textContent.includes(T(p,"vsMarkKept")),lang+" his marker kept, told");
    p.host({type:"virage_done",run:rec("vodka","2026-12-21T12:00:00+01:00",{status:"stopped",closed:true}),n:1,of:1,next:null});
    ok(p.ids.status.textContent.includes(T(p,"vsClosed"))&&!p.ids.status.textContent.includes(T(p,"vrX_game_exited")),lang+" stopped by him: "+p.ids.status.textContent);
    p.host({type:"virage_done",run:rec("bogdy","2026-12-21T12:30:00+01:00",{status:"stopped"}),n:1,of:1,next:null});
    ok(p.ids.status.textContent.includes(T(p,"vrX_stopped"))&&!p.ids.status.textContent.includes(T(p,"vsClosed")),lang+" the stop button's stop as before");}
  // 3. The comparison: the system line under each engine's name, the one at its limit flagged and named in the note.
  {const p=page();feed(p,lang);open(p);
    p.host(tool([rec("larp","2026-12-21T10:00:00+01:00",{system:SYS,panel:true}),rec("vodka","2026-12-21T11:00:00+01:00",{system:Object.assign({},SYS,{vram_peak_mb:16000,vram_full:true,paging:true,gpu_temp_max:null})})]));
    p.R("draw()");const box=p.ids["v-vcmp"],rows=box.children.filter(c=>c.engine);
    const sys=e=>{const r=rows.find(x=>x.engine===e);return r?r.children[0].children.filter(c=>/vssys/.test(c.className)):[];};
    ok(sys("larp").length===1&&!/lim/.test(sys("larp")[0].className)&&sys("larp")[0].textContent.includes(T(p,"vsSumTemp","71 °C")),lang+" Larp's line "+(sys("larp")[0]||{}).textContent);
    ok(sys("vodka").length===1&&/lim/.test(sys("vodka")[0].className)&&sys("vodka")[0].textContent.includes(T(p,"vsVramFull"))&&sys("vodka")[0].textContent.includes(T(p,"vsSumNoTemp")),lang+" Vodka flagged");
    ok(p.ids["v-vnote"].textContent.includes(T(p,"vsFlagNote","Vodka ("+T(p,"vsVramFull")+", "+T(p,"vsPaging")+")")),lang+" the note: "+p.ids["v-vnote"].textContent);
    p.R("draw()");ok(sys("larp").length===1,lang+" drawn again: not twice");
    ok(sys("bogdy").length===0,lang+" an engine not measured: nothing");}
}
{const p=page();const k=l=>p.R(`Object.keys(I18N.${l}).filter(k=>/^vs[A-Z]/.test(k)).sort().join()`);ok(k("fr")===k("en")&&k("fr")===k("es")&&k("fr").split(",").length>25,"the same words in fr, en, es");
  const same=p.R("Object.keys(I18N.fr).filter(k=>/^vs[A-Z]/.test(k)).filter(k=>I18N.fr[k]===I18N.en[k]&&I18N.fr[k].length>8).join()");ok(same==="","fr and en differ: "+same);}
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
