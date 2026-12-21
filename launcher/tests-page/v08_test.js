// 0.8 of the console page: the engine put back, a run's summary and why it stopped, the report, what a mod says of itself, the pictures of the game.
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
const st=()=>ids["status"].textContent,row=(sec,id)=>`SECS.find(s=>s.id==="${sec}").rows.find(r=>r.id==="${id}")`,txt=x=>R(`(v=>typeof v==="function"?v():v)(${x})`);
const ask=()=>R(`ASK?[$("a-title").textContent,$("a-text").textContent,$("a-yes").textContent,$("a-no").textContent,!!ASK.one]:null`);
for(const lang of ["fr","en","es"]){
  sent.length=0;R("ACH=null;ACHASK=false;SHOTS=null;SHOTASK=false;SUM=null;if(ASK)askEnd(false);");
  host({type:"init",settings:{console:"series-s",display:{lang,larp_source:"city-amd-cta"},overrides:{}},root:"C:\\g",running:false});
  host({type:"engine",installed:true,source:"city-amd-cta",tag:"city-1.3.1-2",city:true,warm:true,suggest:"city-amd"});
  // --- the engine before: no line without one kept; with one, asked, then told ---
  ok(R(`!${row("eng","engback")}`),lang+" no way back without a kept engine");
  host({type:"engine",installed:true,source:"city-amd-cta",tag:"city-1.3.1-2",city:true,warm:true,suggest:"city-amd",before:true,before_tag:"city-1.3.1-1"});
  ok(txt(row("eng","engback")+".val")==="city-1.3.1-1",lang+" the kept engine's tag");
  sent.length=0;R(row("eng","engback")+".act()");ok(ask()&&ask()[1].includes("city-1.3.1-1")&&!sent.some(m=>m.cmd==="engine_back"),lang+" asked first: "+JSON.stringify(ask()));
  R("nav('a')");ok(!sent.some(m=>m.cmd==="engine_back")&&!ask(),lang+" cancel is where the focus starts");
  R(row("eng","engback")+".act()");R("nav('left');nav('a')");ok(sent.some(m=>m.cmd==="engine_back"),lang+" confirmed: "+JSON.stringify(sent));
  host({type:"engine_done",tag:"city-1.3.1-1",back:true});ok(st().includes("city-1.3.1-1")&&st()!==R(`T("engDone","city-1.3.1-1")`),lang+" told: "+st());
  host({type:"engine_done",error:"Aucun moteur précédent n'est gardé.",back:true});ok(lang==="fr"||!/moteur/.test(st()),lang+" its refusal in the language: "+st());
  // --- the run's summary ---
  const sum={world:600,fps:48.3,low:31.5,shown:92.4,card:10659,budget:15408};
  host({type:"running"});host({type:"finished",code:0,asked:true,seconds:1500,summary:sum,log:"play.log"});
  let a=ask();ok(a&&a[4]&&a[1].includes("48")&&a[1].includes("31")&&a[1].includes("92")&&a[1].includes("25 min")&&a[1].split("\n").length===4,lang+" the summary: "+JSON.stringify(a));
  R("nav('left')");ok(ask(),lang+" one answer only");R("nav('a')");ok(!ask()&&R(`$("a-yes").style.display`)==="",lang+" closed, the two answers back");
  // Too short a run, or the option off (its line in Réglages › Jeu since lot x-regl): nothing shown.
  host({type:"running"});host({type:"finished",code:0,asked:true,seconds:40,summary:sum});ok(!ask(),lang+" not for a run under a minute");
  R(row("game","sum")+'.set("0")');ok(sent.some(m=>m.cmd==="save"&&m.settings.display.run_summary==="0"),lang+" the option saved");
  host({type:"running"});host({type:"finished",code:0,asked:true,seconds:1500,summary:sum});ok(!ask(),lang+" not when turned off");
  // --- a run that stopped by itself: why, and the report offered (also with the summary off) ---
  host({type:"mods",items:[["palmline.dll",true]]});
  host({type:"running"});sent.length=0;host({type:"finished",code:1,asked:false,seconds:95,summary:{world:0},why:{kind:"gpu_lost",detail:"host GPU failure: device removed",code:1},log:"play.log"});
  a=ask();ok(a&&!a[4]&&a[1].includes("device removed")&&a[1].includes(R(`T("why_gpu_lost")`))&&a[1].includes(R(`T("whyMods")`))&&a[2]===R(`T("whyReport")`)&&a[3]===R(`T("whyClose")`),lang+" why: "+JSON.stringify(a));
  R("nav('left');nav('a')");ok(sent.some(m=>m.cmd==="report"),lang+" the report asked");
  host({type:"report",path:"C:\\g\\logs\\reports\\CTA rapport.zip"});ok(st().includes("CTA rapport.zip"),lang+" told where: "+st());
  host({type:"report",error:"Aucun journal à mettre dans le rapport."});ok(st().length>5&&(lang==="fr"||!/journal/.test(st())),lang+" its refusal: "+st());
  sent.length=0;R(row("diag","report")+".act()");ok(sent.some(m=>m.cmd==="report"),lang+" the report from Outils › Diagnostic (lot x-struct; Système before)");
  R(row("game","sum")+'.set("")');
  // With the achievements on, the summary waits for the list read again and counts those earned.
  R(`S.display.larp_achievements="1"`);host({type:"achievements",items:[{id:"7",percent:100,at:5}]});
  host({type:"running"});host({type:"finished",code:0,asked:true,seconds:600,summary:sum});ok(!ask(),lang+" waits for the achievements");
  host({type:"achievements",items:[{id:"7",percent:100,at:5},{id:"12",percent:100,at:9}]});a=ask();ok(a&&a[1].split("\n").length===5&&/1$/.test(a[1]),lang+" one earned: "+JSON.stringify(a));R("nav('a')");
  R(`S.display.larp_achievements=""`);
  // --- what a mod says of itself ---
  host({type:"mods_about",about:{"palmline.dll":{name:"palmline.dll",about:"Palm line tweaks",version:"1.2.0",maker:"",size:2097152,at:"2026-12-01"}}});
  // Lot x-pages: the mod's line (on the launcher's one view) carries what its own file says.
  host({type:"modsx_list",running:false,conflicts:[],achievements:{},mods:[{id:"file:palmline.dll",name:"palmline.dll",kind:"experience",known:true,switchable:true,state:"on",keys:[],
    engines:{larp:{on:true,files:[{path:"larp\\mods\\palmline.dll",on:true,size:1}]}},conflicts:[]}]});
  const ma=txt(`SECS.find(s=>s.id==="mods").rows.find(r=>r.id==="mx:file:palmline.dll").about`);ok(ma.includes("Palm line tweaks")&&ma.includes("1.2.0")&&ma.includes("2026-12-01")&&R(`xmSub(xmGet("file:palmline.dll"))[0]`)==="Palm line tweaks",lang+" mod: "+ma);
  // --- the pictures ---
  ok(sent.some(m=>m.cmd==="shots")||R("SHOTASK"),lang+" the pictures asked");
  host({type:"shots",items:[{name:"2026-12-13_08-00-00_ach.jpg",size:1500000,at:Date.UTC(2026,11,13,8)},{name:"2026-12-12_23-00-01_key.jpg",size:900000,at:Date.UTC(2026,11,12,23)}],base:"http://x/shot/"});
  const sr=()=>R(`SECS.find(s=>s.id==="shot").rows.map(r=>[r.id,typeof r.val==="function"?r.val():"",r.shot||""])`);
  ok(sr().length===6&&sr()[0][1]==="F4"&&sr()[4][0]==="shot:2026-12-13_08-00-00_ach.jpg"&&sr()[4][2]==="http://x/shot/2026-12-13_08-00-00_ach.jpg"&&sr()[4][1].includes(R(`T("shotWhy_ach")`))&&sr()[5][1].includes(R(`T("shotWhy_key")`)),lang+" listed: "+JSON.stringify(sr()));
  // Off for the achievements and on for the game's own until the player says otherwise.
  ok(txt(row("shot","shot_ach")+".get")==="0"&&txt(row("shot","shot_game")+".get")==="1",lang+" the two options as they start");
  sent.length=0;R(row("shot","shot_ach")+'.set("1")');ok(sent.some(m=>m.cmd==="save"&&m.settings.display.shot_ach==="1"),lang+" saved");
  // One shown whole: another, its folder, removed after the question, closed.
  R(row("shot","shot:2026-12-13_08-00-00_ach.jpg")+".act()");ok(R("SHOTV")===0&&ids["sv-img"].src==="http://x/shot/2026-12-13_08-00-00_ach.jpg"&&ids["sv-bar"].textContent.includes("1")&&ids["sv-bar"].textContent.includes("2"),lang+" shown: "+ids["sv-bar"].textContent);
  R("nav('right')");ok(R("SHOTV")===1&&ids["sv-img"].src.endsWith("_key.jpg"),lang+" the next one");R("nav('right')");ok(R("SHOTV")===1,lang+" no further");
  sent.length=0;R("nav('a')");ok(sent.some(m=>m.cmd==="shot_open"&&m.name==="2026-12-12_23-00-01_key.jpg"),lang+" shown in its folder");
  sent.length=0;R("nav('lb')");ok(ask()&&!sent.some(m=>m.cmd==="shot_delete"),lang+" removal asked first");R("nav('left');nav('a')");ok(sent.some(m=>m.cmd==="shot_delete"&&m.name==="2026-12-12_23-00-01_key.jpg"),lang+" removed");
  host({type:"shots",items:[{name:"2026-12-13_08-00-00_ach.jpg",size:1500000,at:1}],base:"http://x/shot/"});ok(R("SHOTV")===0,lang+" the one left is shown");
  R("nav('b')");ok(R("SHOTV")===-1&&ids["sv-img"].src==="",lang+" closed");
  // A picture just taken: told, on a card over the game, the list asked again.
  sent.length=0;host({type:"shot",name:"2026-12-13_09-00-00_key.jpg",why:"key"});ok(sent.some(m=>m.cmd==="toast"&&m.card.head===R(`T("shotHead")`)&&m.card.shot==="2026-12-13_09-00-00_key.jpg")&&sent.some(m=>m.cmd==="shots")&&st().length>5,lang+" a new one told: "+JSON.stringify(sent));
  sent.length=0;host({type:"shot",error:"Capture non faite : écran introuvable",why:"key"});ok(!sent.some(m=>m.cmd==="toast")&&st().length>5,lang+" one that failed: "+st());
}
if(bad.length){console.log("FAILED:\n"+bad.join("\n"));process.exit(1);}console.log("NO PROBLEMS");
