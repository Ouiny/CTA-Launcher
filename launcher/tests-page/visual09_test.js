// The five pages drawn as pictures, in each language: Sauvegardes (a card per engine, the "used last" mark, the transfer each
// way asked then sent, the copies in columns and their actions), Succès (the count, the tiles' states and pictures, the moves
// in the grid and to the settings), Captures (the grid, the large picture and what is known of it, open, delete and the folder),
// Mods (a switch per mod, a press sends the toggle), Stockage (the bar's parts proportional to the sizes and adding up to the
// total, the lines under their engine), and each page's sentence when it is empty or still being read.
const vm=require("vm"),fs=require("fs"),path=require("path");
function page(code){const ids={};
  function el(id){const e={id,_t:"",className:"",children:[],_q:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
    style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
    appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},
    nextSibling:{nodeValue:"?"}};return e;}
  const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>true};
  const sent=[],nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}};
  const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},addEventListener(){},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},
    AudioContext:function(){throw 0},getComputedStyle:()=>({getPropertyValue:()=>"",paddingLeft:"0"}),console};
  ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  return {ids,sent,R:c=>vm.runInContext(c,ctx),host:m=>ctx.window.host(m)};}
const CODE=fs.readFileSync(path.join(__dirname,"dash_script.js"),"utf8");
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);},J=x=>JSON.stringify(x);
const DAY=864e5,NOW=Date.UTC(2026,11,14,20,0,0),MB=2**20,GB=2**30;
const ENGINE=two=>({type:"engine",source:"city-amd-cta",tag:"city-1.4.0-1",warm:true,installed:true,city:true,suggest:"city-amd",before:true,before_tag:"x",
  xess:{engine:true,installed:true,ultrawide:true,size:1},vodka:two?{installed:true,tag:"v0.7.5",saves:true}:{installed:false,tag:"",saves:false},larp_saves:true});
const slot=(size,at)=>({there:true,held:size>0,containers:size?[{name:"Player",size:size/2,modified:at},{name:"SARC0015",size:size/2,modified:at}]:[],size,modified:size?at:0,print:"a"});
const BACKUPS=[{id:"b1",made:NOW-DAY,kind:"auto",label:"",size:18*MB},{id:"b2",made:NOW-2*DAY,kind:"manual",label:"mission",size:17*MB},{id:"b3",made:NOW-3*DAY,kind:"import",label:"",size:15*MB}]
  .map(b=>Object.assign({title:"7952987A",print:"a",saved:b.made},b));
const SAVES=(two,backups)=>({type:"saves",there:true,current:Object.assign({},slot(18*MB,NOW-DAY)),backups:backups||BACKUPS,
  engines:Object.assign({larp:slot(18*MB,NOW-DAY)},two?{vodka:slot(12*MB,NOW-4*DAY)}:{})});
const ITEMS=[{id:"larp\\cache\\shaders",kind:"shaders",state:"current",size:12*GB,engine:"larp"},{id:"larp\\bin_avant_maj",kind:"engine",state:"old",size:256*MB,engine:"larp"},
  {id:"vodka\\cache\\shaders",kind:"shaders",state:"current",size:8*GB,engine:"vodka"},{id:"vodka\\logs",kind:"logs",state:"other",size:38*MB,engine:"vodka"},
  {id:"captures",kind:"captures",state:"other",size:3*GB,engine:""},{id:"old.exe",kind:"launcher",state:"old",size:4*MB,engine:""}];
const SHOTS=Array.from({length:7},(_,i)=>({name:"cap"+i+"_key.jpg",size:(2+i)*MB,at:NOW-i*DAY}));
function feed(p,lang,o){o=o||{};p.R("sec=0;rcur=0;zone='list'");
  p.host({type:"init",settings:{console:"series-x",display:{lang,news_seen:"9.9.9",tour:"done",larp_achievements:"1"},overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
  p.host(ENGINE(o.two!==false));p.host({type:"game",exe:"C:\\g\\x.exe",ok:true});p.host({type:"larp_settings",items:[]});
  if(!o.noread){p.host({type:"mods",items:o.empty?[]:[["A.asi",true],["B.dll",false],["C.asi",true]]});
    p.host({type:"achievements",items:o.empty?[]:[{id:"1",percent:100,at:NOW-DAY},{id:"7",percent:100,at:NOW},{id:"12",percent:50,at:0}],pictures:o.empty?{}:{"1":"1.png"},base:"http://x/ach/"});
    p.host({type:"shots",items:o.empty?[]:SHOTS,base:"http://x/shot/"});p.host(SAVES(o.two!==false,o.empty?[]:undefined));
    p.host({type:"storage",engine:240*MB,vodka:o.two!==false?310*MB:null,items:o.empty?[]:ITEMS.filter(i=>o.two!==false||i.engine!=="vodka")});}}
const go=(p,tab)=>p.R(`sec=SECS.findIndex(s=>s.id===${J(tab)});zone='list';rcur=0;draw();SECS[sec].id`);
const id=p=>p.R("(SECS[sec].rows[rcur]||{}).id"),T=(p,k,...a)=>p.R(`T(${J(k)}${a.map(x=>","+J(x)).join("")})`);
const texts=e=>e?[e.textContent||"",...(e.children||[]).flatMap(texts)]:[];
// No text left as a key: every word shown comes from the language's strings.
const raw=(p,e,what)=>{const t=texts(e).filter(x=>/^(v[A-Z]\w*|sv[A-Z]\w*|st[A-Z]\w*|ach[A-Z]\w*|shot[A-Z]\w*|mods?[A-Z]\w*)$/.test(x));ok(!t.length,what+" raw keys: "+J(t));};

for(const lang of ["fr","en","es"]){
  // Sauvegardes, both engines: two cards and the transfer between them; Larp saved last, so it carries the mark.
  {const p=page(CODE);feed(p,lang);go(p,"saves");const E=p.ids["v-engs"].children;
    ok(E.length===3&&E[0].engine==="larp"&&E[1].className==="vswap"&&E[2].engine==="vodka",lang+" saves: card, transfer, card");
    const chip=c=>c.children[0].children.filter(x=>x.className==="vchip go").map(x=>x.textContent);
    ok(J(chip(E[0]))===J([T(p,"vSvLast")])&&!chip(E[2]).length,lang+" the engine used last marked: "+J(chip(E[0]))+" "+J(chip(E[2])));
    ok(texts(E[0]).includes(T(p,"vSvAt",p.R(`svWhen(${NOW-DAY})`)))&&texts(E[0]).includes("2")&&texts(E[0]).includes(p.R(`fsize(${18*MB})`)),lang+" Larp's card: when, files, size "+J(texts(E[0])));
    ok(texts(E[2]).includes(p.R(`fsize(${12*MB})`)),lang+" Vodka's card: its size");
    // The transfer: an arrow each way; a press asks, the answer sends it the way it points.
    // A third engine: three cards, then one line under them: whose saves, where to, go.
    {const q=page(CODE);feed(q,lang);q.R(`ENG.bogdy={installed:true,tag:"v3.0.0",saves:true}`);q.R("rebuild()");go(q,"saves");q.R("shown=\"\";draw()");const G=q.ids["v-engs"].children,bt=G[3]?G[3].children.find(x=>x.className==="vbtns"):null;
      ok(G.length===4&&G[2].engine==="bogdy"&&G[3].className==="vswap"&&bt&&bt.children.length===3,lang+" three engines: "+G.length+" "+(bt&&bt.children.length));
      ok(texts(bt).includes("Larp")&&texts(bt).includes(T(q,"trfGo")),lang+" the pick says its engines "+J(texts(bt)));}
    const arrows=E[1].children.filter(x=>x.className==="vtrf");ok(arrows.length===2&&arrows[0].trf==="trflv"&&arrows[1].trf==="trfvl",lang+" one arrow each way");
    ok(arrows[0].children[1].textContent===T(p,"vSvTo","Vodka")&&arrows[1].children[1].textContent===T(p,"vSvTo","Larp"),lang+" the arrows say where to");
    for(const [i,from,to] of [[0,"larp","vodka"],[1,"vodka","larp"]]){p.sent.length=0;arrows[i].onclick({});
      ok(p.R("!!ASK")&&!p.sent.some(m=>m.cmd==="save_transfer"),lang+" "+from+"→"+to+" asked first");p.R("askNav('left');askNav('a')");
      ok(J(p.sent.filter(m=>m.cmd==="save_transfer").map(m=>[m.from,m.to]))===J([[from,to]]),lang+" "+from+"→"+to+" sent "+J(p.sent.map(m=>m.cmd)));}
    // The copies in three columns, newest first; the actions in a strip over them.
    const C=p.ids["v-copies"].children;ok(C.length===3&&C.every(c=>c.className==="vline vcopy"&&c.children.length===3),lang+" the copies in columns: "+C.length);
    ok(C[0].children[0].textContent===p.R(`svWhen(${NOW-DAY})`)&&C[1].children[1].textContent.includes(T(p,"svL_mission"))&&C[2].children[2].textContent===p.R(`fsize(${15*MB})`),lang+" when, what, size: "+J(C.map(c=>c.children.map(x=>x.textContent))));
    ok(C[1].children[1].textContent.toLowerCase().startsWith(T(p,"svK_manual").toLowerCase()),lang+" what kind of copy: "+C[1].children[1].textContent);
    const A=p.ids["v-acts"].children.map(c=>c._l.textContent);ok(J(A)===J(["svBackup","svAuto","svKeep","svImport","svOpenSaves","svOpenCopies"].map(k=>T(p,k))),lang+" the actions: "+J(A));
    // The focus starts on the newest copy; A opens its choices; deleting it is asked, then sent.
    go(p,"saves");ok(id(p)==="svb:b1",lang+" focus on the first copy: "+id(p));p.R("nav('down')");ok(id(p)==="svb:b2",lang+" down the copies");
    p.R("nav('a')");ok(p.R("zone")==="opts"&&p.R("SECS[sec].rows[rcur].opts().map(o=>o[0]).join()")==="restore,export,delete"&&p.ids.panel.classList.contains("open"),lang+" a copy's choices over the page");
    p.R("ocur=2;nav('a')");p.sent.length=0;ok(p.R("!!ASK"),lang+" a deletion asked");p.R("askNav('left');askNav('a')");ok(J(p.sent.filter(m=>m.cmd==="save_delete").map(m=>m.id))===J(["b2"]),lang+" the copy deleted "+J(p.sent));
    p.R("SVBUSY=''");p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='sv_opencopies');draw()");p.sent.length=0;p.R("nav('a')");ok(p.sent.some(m=>m.cmd==="save_open"&&m.what==="backups"),lang+" the copies' folder opened");
    raw(p,p.ids.page,lang+" saves");raw(p,p.ids["v-engs"],lang+" saves cards");raw(p,p.ids["v-copies"],lang+" saves copies");}
  // Sauvegardes, Larp alone: one card, no mark, no transfer; no copy yet, or nothing read yet: one sentence each.
  {const p=page(CODE);feed(p,lang,{two:false});go(p,"saves");const E=p.ids["v-engs"].children;
    ok(E.length===1&&E[0].engine==="larp"&&!E[0].children[0].children.length&&p.ids["v-engs"].classList.contains("one"),lang+" one engine: one card, no mark");
    ok(!p.R("SECS[sec].rows.some(r=>/^trf/.test(r.id))"),lang+" one engine: no transfer");
    p.host(SAVES(false,[]));go(p,"saves");const C=p.ids["v-copies"].children;ok(C.length===1&&C[0].className==="vempty"&&C[0].textContent===T(p,"svNoCopyAbout"),lang+" no copy: "+(C[0]||{}).textContent);
    ok(id(p)==="sv_backup",lang+" with no copy the focus starts on the actions: "+id(p));
    p.R("SAVES=null;SVASK=true;rebuild()");go(p,"saves");ok(p.ids["v-copies"].children[0].textContent===T(p,"svScan"),lang+" the saves being read");}

  // Succès: the count, the tiles (unlocked, in progress with its bar, locked), the player's picture, the moves.
  {const p=page(CODE);feed(p,lang);go(p,"ach");
    ok(p.ids["v-big"].textContent==="2/55"&&p.ids["v-pct"].textContent===T(p,"vAchPct",4),lang+" ach: 2/55 "+p.ids["v-big"].textContent+" "+p.ids["v-pct"].textContent);
    ok(p.ids["v-last"].textContent===T(p,"vAchLast",p.R("achName('7')"),p.R(`svWhen(${NOW})`)),lang+" the last one unlocked: "+p.ids["v-last"].textContent);
    const tl=p.ids["v-tiles"].children;ok(tl.length===55,lang+" a tile per achievement: "+tl.length);
    ok(tl[0].ach==="got"&&tl[0].className.includes("got")&&tl[11].ach==="part"&&tl[11].children.some(c=>c.className==="vbar")&&tl[1].ach==="lock"&&tl[1].className.includes("lock"),lang+" got, part, lock: "+[tl[0],tl[11],tl[1]].map(t=>t.className));
    ok(tl[0].children[0].children[0]&&tl[0].children[0].children[0].src==="http://x/ach/1.png"&&!tl[6].children[0].children.length,lang+" the player's picture, else a mark");
    ok(tl[1].children[1].children[0].textContent===p.R("achName('2')")&&tl[1].children[1].children[1].textContent===p.R("ACHLIST[1][1]"),lang+" a tile's name and what it asks");
    // The grid: three columns; ◀ from the first column to the settings and ▶ back to the same tile; the detail follows.
    ok(id(p)==="ach_1",lang+" focus on the first tile: "+id(p));p.R("nav('right')");ok(id(p)==="ach_2",lang+" ▶ in the grid");p.R("nav('down')");ok(id(p)==="ach_5",lang+" ▼ in the grid: "+id(p));
    ok(p.ids["v-dn"].textContent===p.R("achName('5')"),lang+" the detail follows the tile: "+p.ids["v-dn"].textContent);
    p.R("nav('left')");ok(id(p)==="ach_4",lang+" ◀ in the grid");p.R("nav('left')");ok(id(p)==="ach_on",lang+" ◀ from the first column: the settings "+id(p));
    p.R("nav('down')");ok(id(p)==="ach_sort",lang+" down the settings");p.R("nav('right')");ok(id(p)==="ach_4",lang+" ▶ back to the tile left: "+id(p));
    p.R("nav('up');nav('up')");ok(p.R("zone")==="tabs",lang+" up from the top row: the tabs");
    ["v-lab","v-big","v-pct","v-last","v-dn","v-dd","v-ds","v-set","v-tiles"].forEach(k=>raw(p,p.ids[k],lang+" ach "+k));}
  {const p=page(CODE);feed(p,lang,{empty:true});go(p,"ach");ok(p.ids["v-big"].textContent==="0/55"&&p.ids["v-last"].textContent===T(p,"achNone"),lang+" no achievement yet: "+p.ids["v-last"].textContent);}

  // Captures: the thumbnails, the one in focus large with its date and size, A opens it, △ offers its removal (lot x-struct; X
  // before), which asks first, the folder.
  {const p=page(CODE);feed(p,lang);go(p,"shot");const th=p.ids["v-thumbs"].children;
    ok(th.length===7&&th.every((t,i)=>t.className==="vthumb"&&t.children[0].src==="http://x/shot/cap"+i+"_key.jpg"),lang+" shots: a thumbnail each");
    ok(id(p)==="shot:cap0_key.jpg",lang+" focus on the first picture");p.R("nav('right');nav('down')");ok(id(p)==="shot:cap5_key.jpg",lang+" moves in the grid: "+id(p));
    ok(p.ids["v-sd"].textContent.toLowerCase()===p.R("shotLabel(SHOTS[5])").toLowerCase()&&p.ids["v-sz"].textContent.includes(p.R(`fsize(${7*MB})`)),lang+" the large one: "+p.ids["v-sd"].textContent+" / "+p.ids["v-sz"].textContent);
    ok(p.ids["h-a"].textContent===T(p,"hOpen")&&p.ids["h-y"].textContent===T(p,"xsActs")&&p.ids["h-min"].style.display!=="none",lang+" the key line: open, actions");
    p.R("nav('a')");ok(p.R("SHOTV")===5,lang+" A opens it");p.R("shotClose()");
    p.sent.length=0;p.R("nav('min')");ok(p.R("XS.kind")==="acts"&&p.R("XS.items.map(x=>x.id).join()")==="xs_del",lang+" △: its removal");p.R("nav('a')");ok(p.R("!!ASK")&&!p.sent.some(m=>m.cmd==="shot_delete"),lang+" asked first");p.R("askNav('left');askNav('a')");
    ok(J(p.sent.filter(m=>m.cmd==="shot_delete").map(m=>m.name))===J(["cap5_key.jpg"]),lang+" deletes the one in focus");
    p.R("nav('right');nav('right');nav('right')");ok(id(p)==="shot_ach",lang+" ▶ past the last column: the settings "+id(p));p.R("nav('down');nav('down')");ok(id(p)==="shot_dir",lang+" down to the folder");
    p.sent.length=0;p.R("nav('a')");ok(p.sent.some(m=>m.cmd==="shot_open"&&m.name===""),lang+" the folder opened");}
  {const p=page(CODE);feed(p,lang,{empty:true});go(p,"shot");const th=p.ids["v-thumbs"].children;ok(th.length===1&&th[0].textContent===T(p,"vShotEmpty"),lang+" no capture: "+(th[0]||{}).textContent);
    p.R("SHOTS=null;SHOTASK=true;rebuild()");go(p,"shot");ok(p.ids["v-thumbs"].children[0].textContent===T(p,"vShotScan"),lang+" the captures being read");}

  // Mods (lot x-pages, on the launcher's one view): a line per mod with its engines as tags and one switch Coupé / Actif, the count,
  // ◀ ▶ and A set it; mixed, a conflict, a loader said; △ keeps Larp's « load the mods » and the folders; the empty state its folders.
  const MXL={type:"modsx_list",running:false,conflicts:[{kind:"key",engine:"larp",ids:["a","c"],key:"F5",file:""}],achievements:{larp:{on:false,code:"menu",reason:"x",by:["a"],without:{on:true,code:"our_file_off"}}},mods:[
    {id:"a",name:"A",kind:"menu",known:true,switchable:true,state:"on",keys:["F5"],engines:{larp:{on:true,files:[{path:"larp\\mods\\A.asi",on:true,size:1}]}},conflicts:[{kind:"key",engine:"larp",ids:["a","c"],key:"F5",file:""}]},
    {id:"b",name:"B",kind:"experience",known:true,switchable:true,state:"mixed",keys:[],engines:{larp:{on:true,files:[]},vodka:{on:false,files:[]}},conflicts:[]},
    {id:"c",name:"C",kind:"menu",known:true,switchable:true,state:"off",keys:["F5"],engines:{larp:{on:false,files:[]}},conflicts:[{kind:"key",engine:"larp",ids:["a","c"],key:"F5",file:""}]},
    {id:"vh",name:"ViceHook",kind:"loader",known:true,switchable:false,state:"on",keys:[],engines:{larp:{on:true,files:[]}},conflicts:[]}]};
  {const p=page(CODE);feed(p,lang);p.host(MXL);go(p,"mods");const M=p.ids["xm-l"].children.filter(c=>c._mx);
    ok(J(M.map(m=>[m._mx,m._on.classList.contains("cur"),m._off.classList.contains("cur")]))===J([["a",true,false],["b",false,false],["c",false,true]]),lang+" mods: a switch each "+J(M.map(m=>m._mx)));
    ok(p.ids["xm-h"].textContent===T(p,"xmCount",3,2),lang+" how many, how many on: "+p.ids["xm-h"].textContent);
    ok(M[1]._s.textContent===T(p,"xmMixedL","Larp","Vodka")&&M[1]._on.classList.contains("mix"),lang+" on for one engine only: said "+M[1]._s.textContent);
    ok(M[0]._s.textContent.includes("F5")&&M[0]._s.className==="warn",lang+" the conflict in words: "+M[0]._s.textContent);
    ok(p.ids["xm-ld"].textContent.includes("ViceHook")&&!M.some(m=>m._mx==="vh"),lang+" the loader a quiet line");
    ok(id(p)==="mx:a",lang+" focus on the first mod "+id(p));p.R("nav('down');nav('down')");p.sent.length=0;p.R("nav('right')");
    ok(p.R("!!ASK")&&!p.sent.some(m=>m.cmd==="modsx_set"),lang+" a clash asked first");p.R("askEnd(true)");
    ok(J(p.sent.filter(m=>m.cmd==="modsx_set").map(m=>[m.id,m.on]))===J([["c",true],["a",false]]),lang+" on, the other off "+J(p.sent));
    p.host({type:"modsx_done",report:{id:"a",on:false,renamed:[],failed:[],kept:[]},error:null});p.sent.length=0;p.R("ASK=null;nav('up');nav('up');nav('left')");ok(J(p.sent.filter(m=>m.cmd==="modsx_set").map(m=>[m.id,m.on]))===J([["a",false]]),lang+" ◀ turns off "+J(p.sent));
    p.R("nav('min')");ok(p.R("XS.kind")==="acts"&&p.R("XS.items.map(x=>x.id)").includes("modsall")&&p.R("XS.items.map(x=>x.id)").includes("modsdir"),lang+" △: the folders and « load the mods » "+p.R("XS.items.map(x=>x.id).join()"));p.R("xsClose()");}
  {const p=page(CODE);feed(p,lang,{empty:true});p.host({type:"modsx_list",running:false,conflicts:[],achievements:{},mods:[]});go(p,"mods");
    ok(p.ids["xm-e"].classList.contains("show")&&p.ids["xm-et"].textContent.startsWith(T(p,"xmNone"))&&id(p)==="modsdir",lang+" no mod: "+p.ids["xm-et"].textContent+" "+id(p));}

  // Stockage: one bar whose parts add up to the total and follow the sizes, a legend, the lines under their engine.
  {const p=page(CODE);feed(p,lang);go(p,"store");const U=p.ids["v-bar"].children,sum=U.reduce((a,u)=>a+u.size,0);
    const want=ITEMS.reduce((a,i)=>a+i.size,0)+240*MB+310*MB+(18+17+15)*MB;ok(sum===want,lang+" store: the parts add up to everything "+sum+" "+want);
    ok(Math.abs(U.reduce((a,u)=>a+parseFloat(u.style.width),0)-100)<.01,lang+" the widths fill the bar");
    ok(U.every(u=>Math.abs(parseFloat(u.style.width)/100-u.size/sum)<1e-4),lang+" each part as wide as its size");
    ok(J(U.map(u=>[u.cat,u.size]))===J([["larp",12*GB],["vodka",8*GB],["shots",3*GB],["copies",50*MB],["rest",want-23*GB-50*MB]]),lang+" the parts: "+J(U.map(u=>u.cat)));
    ok(p.ids["v-tot"].textContent===T(p,"vStTotal",p.R(`fsize(${want})`)),lang+" the total said: "+p.ids["v-tot"].textContent);
    ok(p.ids["v-leg"].children.length===U.length,lang+" a legend for each part");
    const L=p.ids["v-rows"].children,heads=L.filter(c=>c.className==="vgrp").map(c=>c.textContent);ok(J(heads)===J(["grpLarp","grpVodka","stShared"].map(k=>T(p,k))),lang+" grouped by engine: "+J(heads));
    const lines=L.filter(c=>/vst/.test(c.className));ok(lines.every(c=>c.children.length===3),lang+" three columns");
    const old=lines.find(c=>c.children[0].textContent===p.R("stName(STORE.items[1])"));ok(old&&old.children[1].textContent===T(p,"vStC_engine")&&old.children[2].textContent===p.R(`fsize(${256*MB})`),lang+" what deleting it does, its size");
    ok(id(p)==="st:larp\\bin_avant_maj",lang+" focus on the first line that can be deleted: "+id(p));p.sent.length=0;p.R("nav('a')");ok(p.R("!!ASK"),lang+" deleting asked");p.R("askNav('left');askNav('a')");
    ok(p.sent.some(m=>m.cmd==="storage_delete"&&J(m.ids)===J(["larp\\bin_avant_maj"])),lang+" deleted "+J(p.sent));
    raw(p,p.ids.page,lang+" store");}
  {const p=page(CODE);feed(p,lang,{two:false});go(p,"store");const heads=p.ids["v-rows"].children.filter(c=>c.className==="vgrp").map(c=>c.textContent);
    ok(!heads.includes(T(p,"grpVodka"))&&!p.ids["v-bar"].children.some(u=>u.cat==="vodka"),lang+" Larp alone: no Vodka part or heading "+J(heads));
    p.R("STORE=null;STASK=true;rebuild()");go(p,"store");ok(p.ids["v-rows"].children[0].textContent===T(p,"stScan"),lang+" the space being measured");}}
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");

