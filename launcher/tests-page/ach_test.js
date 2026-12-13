// The Achievements section: the option that asks our engine to keep them, greyed with another engine, the list as the host reads it
// (unlocked with their date, in progress with their percentage), and a new one told by a notification while a game runs.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
const REAL=JSON.parse(fs.readFileSync(__dirname+"/kb_real.json","utf8")).bindings;
function el(id){const e={id,_t:"",className:"",children:[],_q:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},
  nextSibling:{nodeValue:"?"}};return e;}
const ids={};const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>true};
const sent=[],L={};let layout=null;const nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(f){if(layout)f(layout);}})}};
const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
  addEventListener(t,f,o){(L[t]=L[t]||[]).push({f,cap:o===true||!!(o&&o.capture)});},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
ctx.window.document=document;ctx.getComputedStyle=()=>({getPropertyValue:()=>" #fff "});vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx),host=m=>ctx.window.host(m);
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const NOW=Date.UTC(2026,11,12,17,19,42);
const rows=()=>R(`sections().find(s=>s.id==="ach").rows.map(r=>[r.id,r.label,r.val(),r.about])`);
for(const [lang,word,got] of [["fr","Succès","Débloqué le"],["en","Achievements","Unlocked on"],["es","Logros","Desbloqueado el"]]){
  sent.length=0;R("ACH=null;ACHASK=false;");
  host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});
  host({type:"engine",installed:true,source:"city-amd-cta",tag:"city-1.3.1-1",city:true,warm:true});
  ok(R(`SECS.map(s=>s.id).join()`).includes("saves,ach,bench,shot,sys"),lang+" after the saves: "+R(`SECS.map(s=>s.id).join()`));
  ok(R(`SECS.find(s=>s.id==="ach").name`)===word,lang+" its name");
  ok(sent.some(m=>m.cmd==="achievements"),lang+" asks for the list");
  ok(rows().length===60&&rows()[0][0]==="ach_on"&&rows()[1][0]==="ach_count"&&rows()[2][0]==="ach_sort"&&rows()[3][0]==="ach_pics"&&rows()[4][0]==="ach_reset"&&rows()[5][1]==="Just Like Paradise"&&rows()[59][1]==="Vice Got a Price!",lang+" the option, the count, the pictures and the whole list: "+JSON.stringify(rows().map(r=>r[0])));
  // Off at first; turned on, saved for the host to pass to the engine.
  ok(R(`S.display.larp_achievements`)===undefined&&!R(`forkOff(SECS.find(s=>s.id==="ach").rows[0])`),lang+" off, not greyed with our engine");
  sent.length=0;R(`SECS.find(s=>s.id==="ach").rows[0].set("1")`);
  ok(R(`S.display.larp_achievements`)==="1"&&sent.some(m=>m.cmd==="save"&&m.settings.display.larp_achievements==="1"),lang+" turned on and saved");
  // The list: unlocked with its date, in progress with its percentage; the count is of the unlocked.
  sent.length=0;host({type:"achievements",items:[{id:"12",percent:50,at:NOW},{id:"7",percent:100,at:NOW-60000}],pictures:{"7":"7.png"},base:"http://x/ach/"});
  const r=rows(),st=R(`sections().find(s=>s.id==="ach").rows.slice(5).map(r=>r.ach.st+r.ach.percent+r.ach.pic).join()`).split(",");ok(r.length===60&&r[1][2].startsWith("1 ")&&r[1][2].includes("55")&&!r[1][2].includes("G")&&r[16][1]==="Snow Storm"&&r[16][2].includes("50")&&st[11]==="part50"&&r[11][1]==="Trust"&&r[11][3].includes("Breakfast Run")&&r[11][3].includes(got)&&st[6]==="got100http://x/ach/7.png"&&st[0]==="lock0"&&r[5][2]===""&&st.filter(x=>x.startsWith("lock")).length===53,lang+" the list: "+JSON.stringify(r.slice(0,16).map(x=>x.slice(0,3)))+st.slice(0,12));
  ok(!sent.some(m=>m.cmd==="toast"),lang+" nothing told for what was there at the first reading");
  // The order asked for: one kind first, the game's order within it; the nearest one under way on the Play screen.
  const names=()=>R(`sections().find(s=>s.id==="ach").rows.slice(5,8).map(r=>r.label).join()`);
  ok(names()==="Just Like Paradise,Paradise Lost,T**s Ass Drug Money",lang+" the game's order: "+names());
  R(`SECS.find(s=>s.id==="ach").rows[2].set("got")`);ok(names()==="Trust,Snow Storm,Just Like Paradise"&&sent.some(m=>m.cmd==="save"&&m.settings.display.ach_sort==="got"),lang+" unlocked first: "+names());
  R(`SECS.find(s=>s.id==="ach").rows[2].set("part")`);ok(names()==="Snow Storm,Just Like Paradise,Paradise Lost",lang+" under way first: "+names());
  R(`SECS.find(s=>s.id==="ach").rows[2].set("lock")`);ok(names().startsWith("Just Like Paradise,Paradise Lost")&&R(`sections().find(s=>s.id==="ach").rows.slice(-2).map(r=>r.label).join()`)==="Snow Storm,Trust",lang+" remaining first");
  R(`SECS.find(s=>s.id==="ach").rows[2].set("")`);
  const nx=R(`(r=>r&&[r.label(),r.sub()])(SECS[0].rows.find(r=>r.id==="achnext"))`);ok(nx&&nx[0]==="Snow Storm"&&nx[1].includes("50"),lang+" the nearest on the Play screen: "+JSON.stringify(nx));
  sent.length=0;
  // A new one while playing: told once.
  host({type:"achievements",items:[{id:"12",percent:100,at:NOW+5000},{id:"7",percent:100,at:NOW-60000}]});
  const told=sent.filter(m=>m.cmd==="toast").map(m=>m.card);ok(told.length===1&&told[0].name==="Snow Storm"&&told[0].count===2&&told[0].total===55&&told[0].left.includes("2")&&told[0].left.includes("55")&&told[0].head.length>5,lang+" the new one on a card: "+JSON.stringify(told));
  ok(R("ACHLIST.length")===55&&R(`achName("99")`).includes("99"),lang+" 55 achievements, a number outside shown as one");
  sent.length=0;host({type:"achievements",items:[{id:"12",percent:100,at:NOW+5000},{id:"7",percent:100,at:NOW-60000}]});
  ok(!sent.some(m=>m.cmd==="toast"),lang+" not told twice");
  // Another engine: the option greyed, the section still there.
  host({type:"engine",installed:true,source:"city-amd",tag:"v1.3.1",city:true,warm:false});
  ok(R(`forkOff(SECS.find(s=>s.id==="ach").rows[0])`),lang+" greyed with the original engine");
}
if(bad.length){console.log("FAILED:\n"+bad.join("\n"));process.exit(1);}console.log("NO PROBLEMS");
// With a mod loaded the achievements are off for the run, and the line says why.
{R(`S.display.larp_achievements="1";S.display.larp_mods="";MODS=[["a.dll",true]]`);
 const on=R(`(()=>{const r=sections().find(s=>s.id==="ach").rows[0];return [r.val(),typeof r.about==="function"?r.about():r.about];})()`);
 if(!(on[0]===R(`T("achMods")`)&&on[1].startsWith(R(`T("achModsAbout")`))))throw new Error("achievements with a mod loaded: "+on[0]);
 R(`MODS=[["a.dll",false]]`);if(R(`sections().find(s=>s.id==="ach").rows[0].val()`)!==R(`T("achOnV")`))throw new Error("achievements with no mod on");
 R(`MODS=[["a.dll",true]];S.display.larp_mods="off"`);if(R(`sections().find(s=>s.id==="ach").rows[0].val()`)!==R(`T("achOnV")`))throw new Error("achievements with the mods left alone");
 R(`MODS=[];S.display.larp_mods=""`);}
// Starting over is asked before anything is sent, and not while the game runs.
{host({type:"achievements",items:[{id:"1",percent:100,at:5}],pictures:{},base:""});const before=sent.length;
 R(`SECS.find(s=>s.id==="ach").rows[4].act()`);if(sent.slice(before).some(m=>m.cmd==="achievements_reset")||!R(`!!ASK`))throw new Error("reset not asked first");
 R(`ASK.go()`);if(!sent.slice(before).some(m=>m.cmd==="achievements_reset"))throw new Error("reset not sent once agreed");}
// An achievement's picture has its card asked for; any other picture has not. The big picture's arrows move through the list.
{const before=sent.length;host({type:"shot",name:"a_key.jpg",why:"key"});host({type:"shot",name:"b_ach.jpg",why:"ach",ach:"1"});
 const cards=sent.slice(before).filter(m=>m.cmd==="shot_card");
 if(!(cards.length===1&&cards[0].name==="b_ach.jpg"&&cards[0].id==="1"&&cards[0].title===R(`achName("1")`)&&cards[0].head&&cards[0].when))throw new Error("achievement card: "+JSON.stringify(cards));
 host({type:"shots",items:[{name:"b_ach.jpg",size:1,at:2},{name:"a_key.jpg",size:1,at:1}],base:"http://x/shot/"});
 R(`shotOpen(0)`);R(`$("sv-r").onclick({stopPropagation(){}})`);if(R(`SHOTV`)!==1)throw new Error("right arrow");
 R(`$("sv-l").onclick({stopPropagation(){}})`);if(R(`SHOTV`)!==0)throw new Error("left arrow");R(`shotClose()`);}
// 0.9, the benchmark: a section with our AMD engine only; the game started for it says so to the host; the quick menu's two lines
// ask the engine and give the game back; the runs listed newest first, each against the one before.
{if(R(`sections().some(s=>s.id==="bench")`))throw new Error("benchmark shown with the original engine");
 host({type:"engine",installed:true,source:"city-amd-cta",tag:"city-1.3.1-3",city:true,warm:false});
 host({type:"bench",routes:1,runs:[{when:"2026-12-13 17:00:00",seconds:60.1,frames:3600,average:59.9,low1:45.5,low01:33.2},{when:"2026-12-13 16:00:00",seconds:60,frames:3000,average:50,low1:40,low01:30}]});
 const rows=R(`sections().find(s=>s.id==="bench").rows.map(r=>[r.id,r.val(),typeof r.about==="function"?r.about():r.about])`);
 if(!(rows.length===3&&rows[1][1].includes("59.9")&&rows[1][1].includes("45.5")&&rows[1][2].includes("+19.8")&&!rows[2][2].includes("%)")))throw new Error("benchmark rows: "+JSON.stringify(rows));
 if(R(`gMain().some(g=>g.id==="bench_run")`))throw new Error("benchmark lines in the quick menu of a usual game");
 R(`RUN=false;WARMING=false`);let before=sent.length;R(`sections().find(s=>s.id==="bench").rows[0].act()`);
 const l=sent.slice(before).filter(m=>m.cmd==="launch");if(!(l.length===1&&l[0].bench===true&&R(`BENCHRUN`)))throw new Error("benchmark start: "+JSON.stringify(l));
 if(!R(`gMain().some(g=>g.id==="bench_run")&&gMain().some(g=>g.id==="bench_rec")`))throw new Error("no benchmark lines in the quick menu");
 before=sent.length;R(`gMain().find(g=>g.id==="bench_run").act()`);let s=sent.slice(before).map(m=>m.cmd);
 if(!(s[0]==="bench_run"&&s[1]==="overlay"))throw new Error("benchmark run asked: "+s);
 before=sent.length;R(`gMain().find(g=>g.id==="bench_rec").act()`);s=sent.slice(before).map(m=>m.cmd);if(s[0]!=="bench_record")throw new Error("recording asked: "+s);
 host({type:"bench",routes:0,runs:[]});before=sent.length;R(`gMain().find(g=>g.id==="bench_run").act()`);
 if(sent.slice(before).some(m=>m.cmd==="bench_run"))throw new Error("a run asked with no route");
 host({type:"idle"});if(R(`BENCHRUN`))throw new Error("benchmark mode kept after the game");
 before=sent.length;R(`RUN=false;play()`);if(sent.slice(before).find(m=>m.cmd==="launch").bench)throw new Error("a usual start said benchmark");R(`RUN=false`);}
