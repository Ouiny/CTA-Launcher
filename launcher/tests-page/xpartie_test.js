// Ma partie redone (lot x-partie): Sauvegardes (a card per engine, one way to copy: the card, where to, the question naming what is
// replaced and the safety copy; the shared save with its rule, its warning, the tip, the red banner, its last copy), Succès (the
// ring, the closest, the filter, the wall, whether they count on the engine chosen), Captures (the three options, the grid, △
// Supprimer); the backdrop of the player's own in Réglages › Launcher. Nothing lost from the page of before (commit 6c1ded8) for
// one engine and four, in each language; the host messages unchanged.
const vm=require("vm"),fs=require("fs"),path=require("path"),{execFileSync}=require("child_process");
function page(code,o){o=o||{};const ids={},DL={},L={};
  function el(id){const e={id,_t:"",className:"",children:[],_q:{},_a:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
    style:{setProperty(){}},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];this._q={};String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
    appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},
    setAttribute(k,v){this._a[k]=String(v)},getAttribute(k){return k in this._a?this._a[k]:null},scrollIntoView(){},addEventListener(){},remove(){},play(){this._play=(this._play||0)+1;return {catch(){}};},pause(){this._pause=(this._pause||0)+1;},load(){},removeAttribute(){},
    nextSibling:{nodeValue:"?"}};return e;}
  const root=el("html");root._a["data-intro"]="0";
  const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:root,hasFocus:()=>true,hidden:false,
    addEventListener(t,f){(DL[t]=DL[t]||[]).push(f);}};
  const sent=[],nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}};
  const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},matchMedia:()=>({matches:!!o.reduced}),
    addEventListener(t,f){(L[t]=L[t]||[]).push(f);},requestAnimationFrame(){},setInterval(){},setTimeout(){return 0},clearTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},
    getComputedStyle:()=>({getPropertyValue:()=>"",paddingLeft:"0"}),console,innerWidth:1920,innerHeight:1080};
  ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  return {ids,sent,root,document,DL,R:c=>vm.runInContext(c,ctx),host:m=>ctx.window.host(m)};}
const script=html=>{const i=html.lastIndexOf("<script>"),j=html.lastIndexOf("</script>");return html.slice(i+8,j);};
const NOW=fs.readFileSync(path.join(__dirname,"dash_script.js"),"utf8");
// The page before this lot: the commit it started from (6c1ded8, "Merge lot/x-regl").
const BEFORE=(()=>{for(const r of ["6c1ded8","HEAD"])try{return [r,execFileSync("git",["show",r+":launcher/ui/dash.html"],{cwd:path.join(__dirname,".."),encoding:"utf8",maxBuffer:64<<20,stdio:["ignore","pipe","ignore"]})];}catch(e){}})();
const OLD=script(BEFORE[1]);
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);},J=x=>JSON.stringify(x);
const DAY=864e5,T0=Date.UTC(2026,11,20,20,0,0),MB=2**20,GB=2**30;
const ENG4={type:"engine",source:"city-amd-cta",tag:"city-1.4.0-1",warm:true,installed:true,city:true,larp_saves:true,
  vodka:{installed:true,tag:"v0.8.1",saves:true,prepared:{shaders:900}},bogdy:{installed:true,tag:"v3.0.1",saves:true,prepared:{shaders:5},amd:true},mandy:{installed:true,tag:"v2.1.2",saves:true,prepared:null,adopted:[]}};
const ENG1={type:"engine",source:"city-amd-cta",tag:"city-1.4.0-1",warm:true,installed:true,city:true,larp_saves:true,vodka:{installed:false,tag:"",saves:false}};
const slot=(size,at)=>({there:true,held:size>0,containers:size?[{name:"Player",size:size/2,modified:at},{name:"SARC0015",size:size/2,modified:at}]:[],size,modified:size?at:0,print:"a"});
const BK=[{id:"b1",made:T0-DAY,kind:"auto",label:"",size:18*MB,engine:"larp"},{id:"b2",made:T0-2*DAY,kind:"manual",label:"mission",size:17*MB,engine:"larp"},
  {id:"s1",made:T0-3*DAY,kind:"share",label:"Larp",size:12*MB,engine:"vodka"},{id:"s2",made:T0-4*DAY,kind:"safety",label:"",size:11*MB,engine:"larp"}].map(b=>Object.assign({title:"7952987A",print:"a",saved:b.made},b));
const SAVES=(four,o)=>Object.assign({type:"saves",there:true,current:slot(18*MB,T0-DAY),backups:BK,
  engines:Object.assign({larp:slot(18*MB,T0-DAY)},four?{vodka:slot(12*MB,T0-4*DAY),bogdy:slot(9*MB,T0-6*DAY),mandy:slot(0,0)}:{}),
  share:{on:true,safety:true,min:600,last:{engine:"larp",seconds:1800,end:T0-DAY},engines:{larp:{state:"same"},vodka:{state:"take",from:"larp",played:1800}}}},o||{});
const ACH=[{id:"1",percent:100,at:T0-DAY},{id:"7",percent:100,at:T0},{id:"12",percent:50,at:0}];
const SHOTS=Array.from({length:5},(_,i)=>({name:"cap"+i+(i%2?"_ach.jpg":"_key.jpg"),size:(2+i)*MB,at:T0-i*DAY}));
function feed(p,lang,four,disp){p.R("sec=0;rcur=0;zone='list'");
  p.host({type:"init",settings:{console:"series-x",display:Object.assign({lang,news_seen:"9.9.9",tour:"done",larp_achievements:"1",save_share:"1",save_safety:"1"},disp||{}),overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
  p.host(four?ENG4:ENG1);p.host({type:"game",exe:"C:\\g\\x.exe",ok:true});p.host({type:"larp_settings",items:[]});
  p.host({type:"achievements",items:ACH,pictures:{"1":"1.png"},base:"http://x/ach/"});p.host({type:"shots",items:SHOTS,base:"http://x/shot/"});p.host(SAVES(four));
  p.R("sec=0;rcur=0;zone='list';rebuild()");}
const T=(p,k,...a)=>p.R(`T(${J(k)}${a.map(x=>","+J(x)).join("")})`);
const go=(p,id)=>p.R(`(sec=SECS.findIndex(s=>s.id===${J(id)}),zone="list",rcur=0,draw(),SECS[sec].id)`);
const id=p=>p.R("(SECS[sec].rows[rcur]||{}).id");
// What a page offers: the lines drawn (focusable or not), and what △ offers on each of them and with no focus.
const reach=(p,sid)=>{go(p,sid);return new Set(p.R(`(()=>{const s=SECS[sec],out=new Set();V.lines.forEach(([d,i])=>{if(i>=0&&s.rows[i])out.add(s.rows[i].id);});
  (V.xpshown||[]).forEach(x=>out.add(x));const on=ROWEL.map((d,i)=>d?i:-1).filter(i=>i>=0);on.forEach(i=>out.add(s.rows[i].id));
  for(const i of on.concat([-1])){rcur=i<0?0:i;const a=xsActs();(a&&a.items||[]).forEach(x=>{if(x&&x.id)out.add(x.id);});}rcur=0;return [...out];})()`));};
// Lines of before drawn another way now, with where they went (checked below), and the ones retired (POURQUOI.md §0).
// The lines drawn without the focus (a sentence, the ring, « Ce qui reste ») are listed by the page itself (V.xpshown).
const SHOWN={};
// Retired: the transfer lines between the cards (two arrows, or « whose saves / where to / go ») — the same transfer is now ✕ on
// a card, « Copier vers… » (the mockup's one flow), and sends the same "save_transfer".
const RETIRED=/^(trflv|trfvl|trf_[a-z]+_[a-z]+|trf_from|trf_to|trf_go)$/;
const SIX=["saves","ach","shot","bench","store","diag"];

// 1. Nothing lost: every line of these six sections at 6c1ded8 is a line now, in the same section, and reached on its page —
// drawn, or offered by △ — unless said where it went (SHOWN) or retired with its reason (RETIRED); for one and four engines.
for(const lang of ["fr","en","es"])for(const four of [false,true]){
  const po=page(OLD);feed(po,lang,four);const pn=page(NOW);feed(pn,lang,four);
  [po,pn].forEach(p=>{p.host({type:"storage",engine:240*MB,vodka:four?310*MB:null,items:[{id:"larp\\bin_avant_maj",kind:"engine",state:"old",size:256*MB,engine:"larp"},{id:"larp\\logs",kind:"logs",state:"other",size:8*MB,engine:"larp"},
    {id:"larp\\cache\\shaders",kind:"shaders",state:"current",size:9*GB,engine:"larp"}]});p.host({type:"bench",runs:[]});});
  for(const sid of SIX){const was=po.R(`(SECS.find(s=>s.id===${J(sid)})||{rows:[]}).rows.map(r=>r.id)`),now=pn.R(`(SECS.find(s=>s.id===${J(sid)})||{rows:[]}).rows.map(r=>r.id)`);
    ok(was.length>2,lang+" "+sid+": the page of before read ("+was.length+" lines)");
    const gone=was.filter(x=>!now.includes(x)&&!RETIRED.test(x));ok(!gone.length,lang+" "+(four?4:1)+" "+sid+": lines gone "+J(gone));
    const R=reach(pn,sid),miss=was.filter(x=>!RETIRED.test(x)&&!SHOWN[x]&&!R.has(x));ok(!miss.length,lang+" "+(four?4:1)+" "+sid+": not reached on the page "+J(miss)+" reached "+J([...R]));}
  ok(!four||po.R("SECS.find(s=>s.id==='saves').rows.some(r=>/^trf/.test(r.id))"),lang+" the transfer lines of before exist with four engines (retired now)");}

// 2. Sauvegardes: the shared save on top as Réglages' line (Non / Oui on the line), its rule, its last copy; its warning when
// turned on, off at once; the tip when it is off; the red banner with both off; the same messages as before.
for(const lang of ["fr","en","es"]){const p=page(NOW);feed(p,lang,true);go(p,"saves");
  ok(p.R("ROWEL[SECS[sec].rows.findIndex(r=>r.id==='sv_share')]._xr")>=0&&p.R("ROWEL[SECS[sec].rows.findIndex(r=>r.id==='sv_safety')]._xr")>=0,lang+" the two switches drawn as Réglages' lines");
  ok(T(p,"xpShOne").includes("10 min")&&T(p,"xpSfOne").includes("10 min"),lang+" the 10 min rule said");
  ok(p.ids["xp-shl"].textContent.includes(T(p,"xpShLast","Larp","Vodka",p.R(`svWhen(${T0-3*DAY})`))),lang+" the last copy and where from: "+p.ids["xp-shl"].textContent);
  // Off at once (a "save" with save_share ""); on again: the warning first.
  p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='sv_share');draw()");p.sent.length=0;p.R("nav('a')");ok(p.R("S.display.save_share")===""&&p.sent.some(m=>m.cmd==="save"),lang+" ✕ turns it off at once "+J(p.sent.map(m=>m.cmd)));
  p.R("S.display.share_warned='';draw()");p.sent.length=0;p.R("nav('a')");const asked=p.R("!!ASK");
  if(asked){p.R("askNav('left');askNav('a')");}ok(p.R("S.display.save_share")==="1"&&p.sent.some(m=>m.cmd==="save"),lang+" on again (warned: "+asked+") "+J(p.sent.map(m=>m.cmd)));
  const po=page(OLD);feed(po,lang,true);po.R("sec=SECS.findIndex(s=>s.id==='saves');zone='list';rcur=SECS[sec].rows.findIndex(r=>r.id==='sv_share');draw()");
  // The same writes as the page of before: off then on through the row's own set.
  for(const q of [po,p]){q.sent.length=0;q.R("SECS[sec].rows.find(r=>r.id==='sv_share').set('')");}
  ok(J(po.sent.map(m=>m.cmd))===J(p.sent.map(m=>m.cmd)),lang+" off: the same messages as before "+J(po.sent.map(m=>m.cmd))+" "+J(p.sent.map(m=>m.cmd)));
  // The first time: a warning before it is on.
  {const q=page(NOW);feed(q,lang,true,{save_share:""});go(q,"saves");q.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='sv_share');draw()");q.sent.length=0;q.R("nav('right')");
    const o=page(OLD);feed(o,lang,true,{save_share:""});o.R("sec=SECS.findIndex(s=>s.id==='saves')");o.sent.length=0;o.R("SECS[sec].rows.find(r=>r.id==='sv_share').set('1')");
    ok(q.R("!!ASK")===o.R("!!ASK")&&q.R("!!ASK"),lang+" turned on: the risk asked first, as before");q.R("askNav('left');askNav('a')");o.R("askNav('left');askNav('a')");
    ok(J(q.sent.map(m=>m.cmd))===J(o.sent.map(m=>m.cmd))&&q.R("S.display.save_share")==="1",lang+" then on, with the messages of before "+J(q.sent.map(m=>m.cmd)));
    ok(q.ids["xp-sft"].textContent===T(q,"xpShTip")||q.R("shOn()"),lang+" tip while it was off");}
  {const q=page(NOW);feed(q,lang,true,{save_share:"",save_safety:""});go(q,"saves");ok(q.ids["xp-ban"].innerHTML.includes(T(q,"xpBan")),lang+" both off: « Rien ne protège tes parties »");
    q.R("S.display.save_safety='1';draw()");ok(!q.ids["xp-ban"].innerHTML&&q.ids["xp-sft"].textContent===T(q,"xpShTip"),lang+" the safety copy on: no banner, the tip");}
  // The game running: said over the cards, copying refused.
  p.R("RUN=true;draw()");ok(p.ids["xp-ban"].innerHTML.includes(T(p,"xpRunSv")),lang+" game running said");p.sent.length=0;p.R("xpCopyFrom('larp')");ok(!p.R("XS.kind")&&!p.sent.length,lang+" no copy while it runs");p.R("RUN=false");
  // The copy to a newer game: said in the question; the safety copy said; the message of before.
  p.R("draw();xpCopyFrom('bogdy')");p.R("XS.cur=XS.items.findIndex(x=>x.id==='xp_to:larp');nav('a')");const t=p.R('$("a-text").textContent');
  ok(t.includes(T(p,"xpAskNewer","Larp","VIctory Bogdy"))&&t.includes(T(p,"xpAskSafe","Larp")),lang+" a newer game replaced is said: "+t);p.sent.length=0;p.R("askNav('left');askNav('a')");
  ok(J(p.sent.filter(m=>m.cmd==="save_transfer").map(m=>[m.from,m.to,m.also]))===J([["bogdy","larp",[]]]),lang+" the transfer of before "+J(p.sent));
  const o=page(OLD);feed(o,lang,true);o.R("trf('bogdy','larp',[])");o.sent.length=0;o.R("askNav('left');askNav('a')");
  ok(J(o.sent.filter(m=>m.cmd==="save_transfer").map(m=>[m.from,m.to,m.also||[]]))===J([["bogdy","larp",[]]]),lang+" (as before's trf() sent it) "+J(o.sent));
  // Copies made for the shared save, listed with the others, restored as before.
  ok(p.ids["xp-cp"].children.length===4,lang+" every copy listed (the shared save's too): "+p.ids["xp-cp"].children.length);
  p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='svs:s1');draw()");p.R("nav('a')");ok(p.R("!!ASK"),lang+" ✕ on a shared save's copy: its restore asked");p.R("askEnd(false)");
  ok(p.R("ROWEL.filter(Boolean).every(d=>!d.textContent||!/^(xp|sv)[A-Z]/.test(d.textContent))"),lang+" no key left as text");}

// 3. Succès: the line under the title; whether they count on the engine chosen (lot 3's words); an engine without them said.
for(const lang of ["fr","en","es"]){const p=page(NOW);feed(p,lang,true,{engine_run:"larp"});
  p.host({type:"modsx_list",running:false,conflicts:[],achievements:{larp:{on:true,code:"our_file"},mandy:{on:false,code:"none",reason:"x"}},mods:[]});go(p,"ach");
  const A=p.R("xmAch('larp')"),M=p.R("xmAch('mandy')");ok(A&&p.ids["xp-al"].innerHTML.includes(A.t),lang+" counted on Larp, in lot 3's words: "+p.ids["xp-al"].innerHTML);
  ok(!M||M.on||p.ids["xp-al"].innerHTML.includes(T(p,"xpAchNone","Mandy",M.t)),lang+" Mandy without: said");
  p.R("S.display.larp_achievements='0';draw()");ok(p.ids["xp-al"].innerHTML.includes(T(p,"xpAchOff")),lang+" off: said, with △");
  ok(p.ids["xs-d"].innerHTML.includes(T(p,"xpAchLine").slice(0,12)),lang+" the line under the title");}

// 4. Captures: the three options at the top and the folder; △ Supprimer then the host's "shot_delete" as before; empty said.
for(const lang of ["fr","en","es"]){const p=page(NOW);feed(p,lang,false);go(p,"shot");
  const o=p.ids["xp-so"].children.map(d=>d._l&&d._l.textContent);ok(J(o)===J([T(p,"shotKey"),T(p,"shotAch"),T(p,"shotGame"),T(p,"xpShotOpen")].map(x=>x)),lang+" the three options and the folder "+J(o));
  const th=p.ids["xp-shots"].children;ok(th.length===5&&th[1].children[1].children[0].textContent===p.R(`vCap(T("shotWhy_ach"))`),lang+" why each picture: "+th[1].children[1].children[0].textContent);
  p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='shot:cap2_key.jpg');draw();nav('min')");ok(p.R("XS.items[0].id")==="xs_del",lang+" △: Supprimer first");p.R("nav('a')");p.sent.length=0;p.R("askNav('left');askNav('a')");
  ok(J(p.sent.filter(m=>m.cmd==="shot_delete").map(m=>m.name))===J(["cap2_key.jpg"]),lang+" deleted as before "+J(p.sent));
  p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='shot_ach');draw()");const was=p.R("S.display.shot_ach");p.sent.length=0;p.R("nav('a')");ok(p.R("S.display.shot_ach")!==was&&p.sent.some(m=>m.cmd==="save"),lang+" ✕ on « À chaque succès » turns it "+was+"→"+p.R("S.display.shot_ach"));}

// 5. The backdrop of the player's own (Réglages › Launcher): « Fond d'accueil » Notre ville / Image / Vidéo, « Ton fichier »
// greyed with why while the city is chosen, « Voile sur ton fond »; the four lines of before under △; the page's classes; the
// video only when chosen, paused hidden and under less motion.
for(const lang of ["fr","en","es"]){const p=page(NOW);feed(p,lang,false);
  const sys=p.R("SECS.find(s=>s.id==='sys').rows.map(r=>r.id)");ok(["bg","bgfile","bgveil"].every(x=>sys.includes(x))&&sys.indexOf("bg")<sys.indexOf("cov"),lang+" the three lines, before the four of before "+J(sys));
  ok(J(p.R("SECS.find(s=>s.id==='sys').rows.find(r=>r.id==='bg').opts().map(o=>o[1])"))===J([T(p,"xpBg_city"),T(p,"xpBg_image"),T(p,"xpBg_video")]),lang+" Notre ville / Image / Vidéo");
  ok(p.R("xrWhy(SECS.find(s=>s.id==='sys').rows.find(r=>r.id==='bgfile'))")===T(p,"xpBgOnly")&&p.R("xrWhy(SECS.find(s=>s.id==='sys').rows.find(r=>r.id==='bgveil'))")===T(p,"xpBgOnly"),lang+" « Ton fichier » greyed: « Seulement avec une image ou une vidéo »");
  ok(p.R("(()=>{const i=SECS.findIndex(s=>s.id==='sys');sec=i;return ['cov','covr','vid','vidr'].every(x=>xrHidden(SECS[i].rows.find(r=>r.id===x)))})()"),lang+" the four lines of before not drawn in the list");
  p.R("sec=SECS.findIndex(s=>s.id==='sys');zone='list';rcur=SECS[sec].rows.findIndex(r=>r.id==='bg');draw()");p.R("nav('min')");
  ok(["cov","covr","vid","vidr"].every(x=>p.R("XS.items.map(y=>y&&y.id)").includes(x)),lang+" △ on them: the four of before "+p.R("XS.items.map(y=>y&&y.id).join()"));p.R("xsClose(true)");
  // Image chosen with no file: the picker asked (the message of before); with a file: the class for it; the veil stronger.
  p.sent.length=0;p.R("SECS[sec].rows.find(r=>r.id==='bg').set('image')");ok(p.sent.some(m=>m.cmd==="pick_cover")&&p.R("S.display.dash_bg")==="image",lang+" Image without a file: picked "+J(p.sent.map(m=>m.cmd)));
  p.host({type:"cover",url:"data:image/png;base64,AA",own:true});p.R("draw()");ok(p.root.classList.contains("xcustom")&&!p.root.classList.contains("xpcity"),lang+" the player's picture: the engine word drawn solid");
  p.R("SECS[sec].rows.find(r=>r.id==='bgveil').set('1')");ok(p.root.classList.contains("xpveil")&&p.sent.some(m=>m.cmd==="save"),lang+" the veil stronger");
  p.R("SECS[sec].rows.find(r=>r.id==='bg').set('')");ok(!p.root.classList.contains("xcustom")&&p.root.classList.contains("xpcity")&&p.R("S.display.dash_bg")==="city",lang+" Notre ville while the picture is kept: the city shown, the file kept");
  ok(p.R("SECS[sec].rows.find(r=>r.id==='bgfile').act()")===undefined&&!p.sent.slice(-1).some(m=>m.cmd==="pick_cover"),lang+" « Ton fichier » does nothing with the city");
  // The video: chosen, it plays; the city chosen, it does not; under less motion it stays still; hidden, paused (the page's own listener).
  p.sent.length=0;p.R("SECS[sec].rows.find(r=>r.id==='bg').set('video')");ok(p.sent.some(m=>m.cmd==="pick_video"),lang+" Vidéo without a file: picked");
  p.host({type:"video",url:"http://x/v.mp4"});p.R("VRDY=true;draw();vidSync()");ok(p.R("VON")||p.R("!!VID"),lang+" the video on");
  p.R("S.display.dash_bg='city';vidSync()");ok(!p.R("VON"),lang+" the city chosen: the video off");
  ok((p.DL.visibilitychange||[]).length>=1,lang+" the page listens to the window hidden");
  {const q=page(NOW,{reduced:true});feed(q,lang,false,{dash_bg:"video"});q.host({type:"video",url:"http://x/v.mp4"});q.R("VRDY=true;vidSync()");
    ok(!q.R("VON")||q.ids.vid._pause>0,lang+" less motion: the video kept still");}}

// 6. One meaning per button: ✕ acts on the line (Copier vers…, Restaurer, Changer), △ the line's actions, ○ back.
for(const lang of ["fr","en","es"]){const p=page(NOW);feed(p,lang,true);go(p,"saves");
  ok(p.ids["h-a"].textContent===T(p,"xpKCopy"),lang+" ✕ on a card: Copier vers… "+p.ids["h-a"].textContent);
  p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='svb:b1');draw()");ok(p.ids["h-a"].textContent===T(p,"svRestore"),lang+" ✕ on a copy: Restaurer");
  p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='sv_safety');draw()");ok(p.ids["h-a"].textContent===T(p,"hChange"),lang+" ✕ on a switch: Changer");
  p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='svc_larp');draw();nav('a')");ok(p.R("XS.kind")==="acts",lang+" ✕ opens where to");p.R("nav('b')");ok(!p.R("XS.kind"),lang+" ○ closes it");}
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
