// The five pages drawn as pictures (Sauvegardes, Succès, Captures and Stockage as lot x-partie draws them), in each language: Sauvegardes (a card per engine, the "used last" mark, the transfer each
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
  // Sauvegardes (lot x-partie), both engines: a card each, Larp's marked used last; ✕ on a card: where to, what it replaces, then
  // the question, then the transfer sent; the copies listed newest first with when, what and size; their choices on ✕ and △.
  {const p=page(CODE);feed(p,lang);go(p,"saves");const E=p.ids["xp-cards"].children;
    ok(E.length===2&&E[0]._e==="larp"&&E[1]._e==="vodka",lang+" saves: a card per engine "+E.map(c=>c._e));
    ok(E[0].classList.contains("last")&&!E[1].classList.contains("last")&&E[0]._b.innerHTML.includes(T(p,"xpCardLast")),lang+" the engine used last marked");
    ok(E[0]._a.innerHTML.includes(p.R(`svWhen(${NOW-DAY})`))&&E[0]._b.innerHTML.includes(p.R(`fsize(${18*MB})`))&&E[0]._b.innerHTML.includes(T(p,"xpCardFiles",2)),lang+" Larp's card: when, files, size "+E[0]._b.innerHTML);
    ok(E[1]._b.innerHTML.includes(p.R(`fsize(${12*MB})`)),lang+" Vodka's card: its size");
    for(const [i,from,to] of [[0,"larp","vodka"],[1,"vodka","larp"]]){p.sent.length=0;E[i].onclick({});
      ok(p.R("XS.kind")==="acts"&&p.R("XS.items.map(x=>x.id).join()")==="xp_to:"+to&&p.R("XS.items[0].val()").includes(p.R(`svWhen(${i?NOW-DAY:NOW-4*DAY})`)),lang+" "+from+": where to, and what it replaces "+p.R("XS.items[0].val()"));
      p.R("nav('a')");ok(p.R("!!ASK")&&!p.sent.some(m=>m.cmd==="save_transfer"),lang+" "+from+"→"+to+" asked first");
      const q=p.R('$("a-text").textContent');ok(q.includes(T(p,"xpAskSafe",to==="larp"?"Larp":"Vodka"))&&(from==="vodka")===q.includes(T(p,"xpAskNewer","Larp","Vodka")),lang+" the question says the safety copy, and a newer game replaced: "+q);
      p.R("askNav('left');askNav('a')");
      ok(J(p.sent.filter(m=>m.cmd==="save_transfer").map(m=>[m.from,m.to,m.also]))===J([[from,to,[]]]),lang+" "+from+"→"+to+" sent "+J(p.sent.map(m=>m.cmd)));}
    // A third engine: the card offers each other one and all of them at once.
    {const q=page(CODE);feed(q,lang);q.R(`ENG.bogdy={installed:true,tag:"v3.0.0",saves:true}`);q.host(Object.assign(SAVES(true),{engines:{larp:slot(18*MB,NOW-DAY),vodka:slot(12*MB,NOW-4*DAY),bogdy:slot(0,0)}}));go(q,"saves");
      const G=q.ids["xp-cards"].children;ok(G.length===3&&G[2]._e==="bogdy"&&G[2].classList.contains("off"),lang+" three engines, Bogdy empty: "+G.length);
      G[0].onclick({});ok(q.R("XS.items.map(x=>x.id).join()")==="xp_to:vodka,xp_to:bogdy,xp_to:all"&&q.R("XS.items[1].val()")===T(q,"xpEmpty"),lang+" each other one, then all "+q.R("XS.items.map(x=>x.id).join()"));
      q.R("XS.cur=2;nav('a')");q.sent.length=0;q.R("askNav('left');askNav('a')");ok(J(q.sent.filter(m=>m.cmd==="save_transfer").map(m=>[m.from,m.to,m.also]))===J([["larp","vodka",["bogdy"]]]),lang+" to all: one message "+J(q.sent));
      G[2].onclick({});ok(q.R("!XS.kind"),lang+" an empty card has nothing to copy");}
    const C=p.ids["xp-cp"].children;ok(C.length===3&&C.every(c=>c.className==="xpcopy"),lang+" the copies listed: "+C.length);
    ok(C[0].children[0].textContent===p.R(`svWhen(${NOW-DAY})`)&&C[1].children[1].textContent.includes(p.R(`vCap(T("svK_manual"))`))&&C[2].children[C[2].children.length-1].textContent===p.R(`fsize(${15*MB})`),lang+" when, what, size: "+J(C.map(c=>c.children.map(x=>x.textContent))));
    ok(p.ids["xp-ch"].textContent===T(p,"xpCopies")&&p.ids["xp-cl"].textContent===T(p,"xpCpOn","5"),lang+" the copies' heading and how many are kept");
    // ✕ on a copy: restore asked; △: restore, export, the folder, delete.
    go(p,"saves");ok(id(p)==="svc_larp",lang+" focus on the first card: "+id(p));
    p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='svb:b2');draw()");p.sent.length=0;p.R("nav('a')");ok(p.R("!!ASK")&&!p.sent.some(m=>m.cmd==="save_restore"),lang+" ✕ on a copy: restore asked");p.R("askEnd(false)");
    p.R("nav('min')");ok(p.R("XS.items.map(x=>x&&x.id).join()").startsWith("xp_rs,xp_ex,xp_oc,xp_del"),lang+" △ on a copy "+p.R("XS.items.map(x=>x&&x.id).join()"));
    p.R("XS.cur=XS.items.findIndex(x=>x.id==='xp_del');nav('a')");p.sent.length=0;ok(p.R("!!ASK"),lang+" a deletion asked");p.R("askNav('left');askNav('a')");ok(J(p.sent.filter(m=>m.cmd==="save_delete").map(m=>m.id))===J(["b2"]),lang+" the copy deleted "+J(p.sent));
    p.R("SVBUSY='';xsClose(true);rcur=SECS[sec].rows.findIndex(r=>r.id==='svc_larp');draw()");p.R("nav('min')");
    const A=p.R("XS.items.map(x=>x.id).join()");ok(["xp_copy","sv_all","sv_backup","sv_auto","sv_keep","sv_import","sv_opensaves","sv_opencopies"].every(x=>A.includes(x)),lang+" △ on a card: copy, the files, the actions "+A);
    p.R("XS.cur=XS.items.findIndex(x=>x.id==='sv_opencopies')");p.sent.length=0;p.R("nav('a')");ok(p.sent.some(m=>m.cmd==="save_open"&&m.what==="backups"),lang+" the copies' folder opened");
    raw(p,p.ids.page,lang+" saves");raw(p,p.ids["xp-cards"],lang+" saves cards");raw(p,p.ids["xp-cp"],lang+" saves copies");}
  // Sauvegardes, Larp alone: one card that says it has nowhere to copy, no transfer; no copy yet, or nothing read yet: one sentence each.
  {const p=page(CODE);feed(p,lang,{two:false});go(p,"saves");const E=p.ids["xp-cards"].children;
    ok(E.length===1&&E[0]._e==="larp"&&!E[0].classList.contains("last")&&E[0]._f.innerHTML.includes(T(p,"xpCardOne")),lang+" one engine: one card, no mark");
    ok(!p.R("SECS[sec].rows.some(r=>/^trf/.test(r.id))"),lang+" one engine: no transfer");
    p.host(SAVES(false,[]));go(p,"saves");const C=p.ids["xp-cp"].children;ok(C.length===1&&C[0].className==="vempty"&&C[0].textContent===T(p,"xpNoCopies",T(p,"xpCopyNow")),lang+" no copy: "+(C[0]||{}).textContent);
    p.R("SAVES=null;SVASK=true;rebuild()");go(p,"saves");ok(p.ids["xp-cp"].children[0].textContent===T(p,"svScan"),lang+" the saves being read");}

  // Succès (lot x-partie): the ring, the closest, the tiles (unlocked, in progress with its bar, locked), the player's picture,
  // the filter, the moves.
  {const p=page(CODE);feed(p,lang);go(p,"ach");
    ok(p.ids["xp-ring"].innerHTML.includes("<b>2</b>")&&p.ids["xp-ring"].innerHTML.includes(T(p,"xpAchOf",55)),lang+" ach: 2 of 55");
    ok(p.ids["xp-near"].innerHTML.includes(p.R("achName('12')"))&&p.ids["xp-near"].innerHTML.includes("50 %"),lang+" the closest one: "+p.ids["xp-near"].innerHTML);
    const tl=p.ids["xp-tiles"].children;ok(tl.length===55,lang+" a tile per achievement: "+tl.length);
    ok(tl[0].className.includes("got")&&tl[11].className.includes("part")&&tl[11].children[1].children.some(c=>c.className==="xptb")&&tl[1].className.includes("lock"),lang+" got, part, lock: "+[tl[0],tl[11],tl[1]].map(t=>t.className));
    ok(tl[0].children[0].children[0]&&tl[0].children[0].children[0].src==="http://x/ach/1.png"&&!tl[6].children[0].children.length,lang+" the player's picture, loaded from its folder; else a mark");
    ok(tl[1].children[1].children[0].textContent===p.R("achName('2')")&&tl[1].children[1].children[1].textContent===T(p,"xpAchLockL"),lang+" a tile's name and state");
    ok(id(p)==="ach_1",lang+" focus on the first tile: "+id(p));p.R("nav('right')");ok(id(p)==="ach_2",lang+" ▶ in the grid");p.R("nav('down')");ok(id(p)==="ach_8",lang+" ▼ in the grid (six columns): "+id(p));
    p.R("nav('up');nav('up')");ok(id(p)==="xp_achf",lang+" up: the filter "+id(p));p.R("nav('right')");ok(p.R("XP.achF")==="got",lang+" ▶ on the filter: unlocked");
    ok(p.ids["xp-tiles"].children.length===2,lang+" two unlocked shown");p.R("nav('right')");ok(p.ids["xp-tiles"].children.length===1,lang+" one in progress");
    p.R("nav('right')");ok(p.ids["xp-tiles"].children.length===52,lang+" 52 locked");p.R("nav('right')");ok(p.R("XP.achF")==="lock",lang+" ▶ stops at the end");p.R("nav('a')");ok(p.R("XP.achF")==="all",lang+" ✕ goes round to all "+p.R("XP.achF"));
    p.R("nav('min')");ok(["ach_on","ach_sort","ach_pics","ach_reset"].every(x=>p.R("XS.items.map(x=>x.id).join()").includes(x)),lang+" △: the settings "+p.R("XS.items.map(x=>x.id).join()"));p.R("xsClose(true)");
    raw(p,p.ids.page,lang+" ach");raw(p,p.ids["xp-tiles"],lang+" ach tiles");}
  {const p=page(CODE);feed(p,lang,{empty:true});go(p,"ach");ok(p.ids["xp-ring"].innerHTML.includes("<b>0</b>")&&p.ids["xp-near"].innerHTML.includes(T(p,"xpAchNearNone")),lang+" no achievement yet");}

  // Captures (lot x-partie): the three options over the grid, the thumbnails with why and when, A opens one, △ offers its removal
  // first (lot x-struct; X before), which asks first, the folder.
  {const p=page(CODE);feed(p,lang);go(p,"shot");const th=p.ids["xp-shots"].children;
    ok(th.length===7&&th.every((t,i)=>t.className==="xpshot"&&t.children[0].src==="http://x/shot/cap"+i+"_key.jpg"),lang+" shots: a thumbnail each");
    ok(th[5].children[1].children[1].textContent===p.R("shotLabel(SHOTS[5])")&&th[5].children[1].children[0].textContent===p.R(`vCap(T("shotWhy_key"))`),lang+" why and when: "+th[5].children[1].children.map(c=>c.textContent));
    ok(id(p)==="shot:cap0_key.jpg",lang+" focus on the first picture");p.R("nav('right');nav('down')");ok(id(p)==="shot:cap5_key.jpg",lang+" moves in the grid (four columns): "+id(p));
    ok(p.ids["h-a"].textContent===T(p,"hOpen")&&p.ids["h-y"].textContent===T(p,"xsActs")&&p.ids["h-min"].style.display!=="none",lang+" the key line: open, actions");
    p.R("nav('a')");ok(p.R("SHOTV")===5,lang+" A opens it");p.R("shotClose()");
    p.sent.length=0;p.R("nav('min')");ok(p.R("XS.kind")==="acts"&&p.R("XS.items[0].id")==="xs_del",lang+" △: its removal first");p.R("nav('a')");ok(p.R("!!ASK")&&!p.sent.some(m=>m.cmd==="shot_delete"),lang+" asked first");p.R("askNav('left');askNav('a')");
    ok(J(p.sent.filter(m=>m.cmd==="shot_delete").map(m=>m.name))===J(["cap5_key.jpg"]),lang+" deletes the one in focus");
    p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='shot:cap1_key.jpg');draw();nav('up')");ok(id(p)==="shot_ach",lang+" ▲ from the grid: the options "+id(p));
    p.sent.length=0;p.R("nav('a')");ok(p.sent.some(m=>m.cmd==="save"),lang+" ✕ on an option turns it "+J(p.sent.map(m=>m.cmd)));
    p.R("nav('right');nav('right')");ok(id(p)==="shot_dir",lang+" ▶ to the folder");
    p.sent.length=0;p.R("nav('a')");ok(p.sent.some(m=>m.cmd==="shot_open"&&m.name===""),lang+" the folder opened");}
  {const p=page(CODE);feed(p,lang,{empty:true});go(p,"shot");const th=p.ids["xp-shots"].children;ok(th.length===1&&th[0].textContent===T(p,"vShotEmpty"),lang+" no capture: "+(th[0]||{}).textContent);
    p.R("SHOTS=null;SHOTASK=true;rebuild()");go(p,"shot");ok(p.ids["xp-shots"].children[0].textContent===T(p,"vShotScan"),lang+" the captures being read");}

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

  // Stockage (lot x-partie): what can go, in one figure and one button; the bar's parts adding up to everything; the lines that can
  // go with their size and « Supprimer », asked first; nothing offered while the game runs.
  {const p=page(CODE);feed(p,lang);go(p,"store");const U=p.R("J=JSON.stringify,J(xpStCats().map(c=>[c[0],c[2]]))"),cats=JSON.parse(U),sum=cats.reduce((a,c)=>a+c[1],0);
    const want=ITEMS.reduce((a,i)=>a+i.size,0)+240*MB+310*MB+(18+17+15)*MB;ok(sum===want,lang+" store: the parts add up to everything "+sum+" "+want);
    ok(J(cats)===J([["eng",550*MB],["cache",20*GB],["old",260*MB],["copies",50*MB],["shots",3*GB],["logs",38*MB]]),lang+" the parts: "+U);
    ok(p.ids["xp-stbig"].innerHTML.includes(p.R(`fsize(${260*MB})`))&&p.ids["xp-stbig"].innerHTML.includes(T(p,"xpStFree")),lang+" what can go: "+p.ids["xp-stbig"].innerHTML);
    ok(p.ids["xp-stleg"].innerHTML.split("<span>").length-1===cats.length,lang+" a legend for each part");
    const L=p.ids["xp-strows"].children.filter(c=>c.className==="xpst");ok(L.length===4&&L[0]._sz===p.R(`fsize(${256*MB})`),lang+" the lines that can go: "+L.length);
    ok(p.R("ROWEL.find(d=>d&&d._c&&d._sz===fsize(256*2**20))._c.textContent")===T(p,"xpStDel",p.R(`fsize(${256*MB})`)),lang+" size · Supprimer");
    ok(id(p)==="st_all",lang+" focus on « Libérer »: "+id(p));p.R("nav('down')");ok(id(p)==="st:larp\\bin_avant_maj",lang+" then the first line that can go: "+id(p));
    p.sent.length=0;p.R("nav('a')");ok(p.R("!!ASK"),lang+" deleting asked");p.R("askNav('left');askNav('a')");
    ok(p.sent.some(m=>m.cmd==="storage_delete"&&J(m.ids)===J(["larp\\bin_avant_maj"])),lang+" deleted "+J(p.sent));
    p.R("RUN=true;draw()");p.sent.length=0;p.R("nav('a')");ok(!p.R("!!ASK")&&!p.sent.some(m=>m.cmd==="storage_delete")&&p.ids["xp-strun"].innerHTML.includes(T(p,"xpStRun")),lang+" nothing offered while the game runs");p.R("RUN=false");
    raw(p,p.ids.page,lang+" store");raw(p,p.ids["xp-strows"],lang+" store rows");}
  {const p=page(CODE);feed(p,lang,{two:false});go(p,"store");ok(!p.R("xpStCats().some(c=>c[0]==='eng'&&c[2]>240*2**20)"),lang+" Larp alone: only its engine");
    p.R("STORE=null;STASK=true;rebuild()");go(p,"store");ok(p.ids["xp-strows"].children[0].textContent===T(p,"stScan"),lang+" the space being measured");}}
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");

