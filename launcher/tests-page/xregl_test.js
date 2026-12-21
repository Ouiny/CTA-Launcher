// Réglages redone (lot x-regl): the value changed on the line (segmented, slider, ‹ list ›, the panel only for long lists), the
// changed dot and the counts, "reset the group" asking first, the greyed line saying why, the mark of the engines that have an
// option, the six groups by task in each language with L2 R2 between them, the fold of fine settings kept for the session, the
// search, "another engine", the quick settings using the same lines; nothing lost from the page of before, the writes unchanged.
const vm=require("vm"),fs=require("fs"),path=require("path"),{execFileSync}=require("child_process");
function page(code){const ids={},DL={};
  function el(id){const e={id,_t:"",className:"",children:[],_q:{},_a:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
    style:{setProperty(){}},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];this._q={};String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
    appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},
    setAttribute(k,v){this._a[k]=String(v)},getAttribute(k){return k in this._a?this._a[k]:null},scrollIntoView(){},addEventListener(){},remove(){},nextSibling:{nodeValue:"?"}};return e;}
  const root=el("html");root._a["data-intro"]="0";
  const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:root,hasFocus:()=>true,
    addEventListener(t,f){(DL[t]=DL[t]||[]).push(f);}};
  const sent=[],L={},nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}};let NOWT=0;
  const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},matchMedia:()=>({matches:false}),
    addEventListener(t,f){(L[t]=L[t]||[]).push(f);},requestAnimationFrame(){},setInterval(){},setTimeout(){return 0},clearTimeout(){},performance:{now:()=>NOWT},AudioContext:function(){throw 0},
    getComputedStyle:()=>({getPropertyValue:()=>"",paddingLeft:"0"}),console};
  ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  const key=k=>{let stop=false;const e={key:k,keyCode:k.length===1?k.toUpperCase().charCodeAt(0):0,ctrlKey:false,altKey:false,metaKey:false,preventDefault(){},stopPropagation(){stop=true;},stopImmediatePropagation(){stop=true;}};
    (L.keydown||[]).forEach(f=>{if(!stop)f(e);});(DL.keydown||[]).forEach(f=>{if(!stop)f(e);});};
  return {ids,sent,root,key,at:t=>{NOWT=t;},R:c=>vm.runInContext(c,ctx),host:m=>ctx.window.host(m)};}
const script=html=>{const i=html.lastIndexOf("<script>"),j=html.lastIndexOf("</script>");return html.slice(i+8,j);};
const NOW=fs.readFileSync(path.join(__dirname,"dash_script.js"),"utf8");
// The page before this lot: the commit it started from (c4ed6f6, "Merge lot/x-pages").
const BEFORE=(()=>{for(const r of ["c4ed6f6","HEAD"])try{return [r,execFileSync("git",["show",r+":launcher/ui/dash.html"],{cwd:path.join(__dirname,".."),encoding:"utf8",maxBuffer:64<<20,stdio:["ignore","pipe","ignore"]})];}catch(e){}})();
const OLD=script(BEFORE[1]);
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);},J=x=>JSON.stringify(x);
const REAL=JSON.parse(fs.readFileSync(path.join(__dirname,"kb_real.json"),"utf8")).bindings;
const item=(key,section,value,values)=>({key,label:key,about:"",section,value,values});
const RES=["default","3840x2160","3440x1440","2560x1440","1920x1080","1600x900","1280x720","5120x1440","3840x1200","2560x1080","2048x1152","1920x1200","1680x1050","1440x900","1366x768","1360x768","1280x800","1024x768"];
const COMMON=[item("upscaler","picture","fsr",["default","off","dlss","fsr"]),item("upscaler_mode","picture","quality",["default","quality","balanced","performance","ultra_performance","native"]),
  item("resolution","picture","default",RES),item("frame_rate","perf","60",["default","30","45","60","90","120","144"]),item("frame_generation","perf","off",["default","off","2x"]),
  item("frame_generator","perf","default",["default","fsr","xess"]),item("hdr","picture","off",["default","off","on"]),item("hdr_paper_white","picture","default",["default","100","200","300","400"]),
  item("rt_directional_shadows","rt","default",["default","low","high"]),item("language","game","default",["default","fr","en"]),item("motion_blur","picture","default",["default","off","on"])];
// What each engine has of its own: Vodka the ray reconstruction, VIctory Bogdy a CPU profile, Mandy NVIDIA's ray reconstruction.
const OWN={larp:[],vodka:[item("ray_reconstruction","picture","default",["default","off","on"])],bogdy:[item("cpu_profile","perf","default",["default","safe","aggressive"])],mandy:[item("dlss_rr","picture","default",["default","off","on"])]};
const ENGS=["larp","vodka","bogdy","mandy"];
const ENGINE={type:"engine",source:"city-amd-cta",tag:"city-1.3.1-4",warm:true,installed:true,city:true,suggest:"city-amd",before:true,before_tag:"city-1.3.1-1",
  xess:{engine:true,installed:true,ultrawide:true,size:1},larp_saves:true,vodka:{installed:true,tag:"v0.7.5",saves:true,prepared:null},
  bogdy:{installed:true,tag:"v3.0.1",saves:true,prepared:null,amd:true},mandy:{installed:true,tag:"v2.1.2",saves:true,prepared:null,adopted:[]}};
const itemsOf=e=>COMMON.concat(OWN[e]).map(x=>({...x,values:[...x.values]}));
// Which engines have each option: the common ones all four but the paper white (Larp and Vodka), each one's own only it.
const SHARED=(()=>{const o={};COMMON.forEach(x=>{o[x.key]=x.key==="hdr_paper_white"?["larp","vodka"]:ENGS;});ENGS.forEach(e=>OWN[e].forEach(x=>{o[x.key]=[e];}));return o;})();
function feed(p,lang,eng,old){p.R("sec=0;rcur=0;zone='list'");p.host({type:"init",settings:{console:"series-x",display:{lang,news_seen:"9.9.9",tour:"done",discord:"1",engine_run:eng},overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
  p.host(ENGINE);p.host({type:"game",exe:"C:\\g\\x.exe",ok:true});
  p.host({type:"larp_settings",engine:eng,items:itemsOf(eng),...(old?{}:{sharing:ENGS,shared:SHARED}),queued:{},live:false});
  p.host({type:"larp_bindings",data:REAL});p.R("sec=0;rcur=0;zone='list';rebuild()");}
const T=(p,k,...a)=>p.R(`T(${J(k)}${a.map(x=>","+J(x)).join("")})`);
const go=(p,id)=>p.R(`(sec=SECS.findIndex(s=>s.id===${J(id)}),zone="list",rcur=0,draw(),SECS[sec].id)`);
const at=(p,id)=>p.R(`(()=>{for(let i=0;i<SECS.length;i++){const j=SECS[i].rows.findIndex(r=>r.id===${J(id)});if(j>=0&&SECS[i].tab==="set"&&SECS[i].id!=="xrfind"){sec=i;zone="list";rcur=j;draw();return SECS[i].id;}}return ""})()`);
const val=(p,id)=>p.R(`(lget(${J(id)})||{}).value`);
const last=p=>p.sent[p.sent.length-1]||{};

// 1. Nothing lost: every line of the page of before is a line now, for each engine and language; each in exactly one group
// (a line shown in two places before, as "news" on Accueil and Launcher, keeps both).
// Retired: the section "adv" (Avancé), its lines now behind Monde et détails' fold, and "image" / "perf" as sections of before
// whose names now are groups (POURQUOI.md §3, « six groupes par tâche »: a group shows when it has lines).
for(const lang of ["fr","en","es"])for(const eng of ENGS){
  const po=page(OLD);feed(po,lang,eng,true);const pn=page(NOW);feed(pn,lang,eng);
  const before=new Set(),was=new Map(),now=new Map();po.R("sections()").forEach(s=>s.rows.forEach(r=>{before.add(r.id);was.set(r.id,(was.get(r.id)||0)+1);}));
  pn.R("sections()").forEach(s=>{if(s.id==="xrfind")return;s.rows.forEach(r=>now.set(r.id,(now.get(r.id)||[]).concat(s.id)));});
  const lost=[...before].filter(x=>!now.has(x));ok(before.size>40&&!lost.length,lang+" "+eng+" lines lost: "+J(lost));
  const twice=[...now].filter(([id,a])=>a.length>1&&was.get(id)===1);ok(!twice.length,lang+" "+eng+" lines in more than one group: "+J(twice));
  const setIds=[...before].filter(x=>COMMON.concat(OWN[eng]).some(i=>i.key===x));ok(setIds.length===COMMON.length+OWN[eng].length,lang+" "+eng+" every engine option was a line before");
  setIds.forEach(x=>ok(["perf","image","rt","game"].includes(now.get(x)[0]),lang+" "+eng+" "+x+" in a task group: "+now.get(x)));
  // The engine-only lines stay on Moteurs.
  ["wk","hold","xess","cc","engine"].forEach(x=>{if(before.has(x))ok(pn.R(`SECS.some(s=>s.tab!=="set"&&s.rows.some(r=>r.id===${J(x)}))`),lang+" "+eng+" "+x+" stays off Réglages");});}

// 2. The six groups in their order, in each language; L2 R2 between them; engrun in Jeu.
const NAMES={fr:["Image et fluidité","Affichage","Monde et détails","Jeu","Commandes","Launcher"],en:["Picture and smoothness","Display","World and detail","Game","Controls","Launcher"],
  es:["Imagen y fluidez","Pantalla","Mundo y detalles","Juego","Controles","Launcher"]};
for(const lang of ["fr","en","es"]){const p=page(NOW);feed(p,lang,"larp");
  ok(J(p.R(`XRGROUPS.map(g=>T(g[1]))`))===J(NAMES[lang]),lang+" the six names: "+p.R(`XRGROUPS.map(g=>T(g[1])).join(" | ")`));
  ok(p.R(`SECS.filter(s=>s.tab==="set").map(s=>s.id).join()`)==="perf,image,rt,game,kb,sys,xrfind",lang+" groups in order: "+p.R(`SECS.filter(s=>s.tab==="set").map(s=>s.id).join()`));
  ok(J(p.R(`SECS.filter(s=>s.tab==="set"&&s.id!=="xrfind").map(s=>s.name)`))===J(NAMES[lang]),lang+" the groups' names on the page");
  go(p,"perf");const ids=[];for(let i=0;i<6;i++){ids.push(p.R("SECS[sec].id"));p.R("xsStep(1)");}
  ok(J(ids)===J(["perf","image","rt","game","kb","sys"]),lang+" R2 through the groups, not the search: "+J(ids));
  ok(p.R("SECS[sec].id")==="sys",lang+" R2 stops at the last group");p.R("xsStep(-1)");ok(p.R("SECS[sec].id")==="kb",lang+" L2 back");
  ok(p.R(`SECS.find(s=>s.id==="game").rows.some(r=>r.id==="engrun")`),lang+" engrun in Jeu");
  ok(p.R(`SECS.find(s=>s.id==="perf").rows[0].id`)==="recapply"||!p.R(`SECS.some(s=>s.rows.some(r=>r.id==="recapply"))`),lang+" the recommendation first in Image et fluidité");
  ok(!p.R(`SECS.some(s=>s.id==="adv")`),lang+" no Avancé section");}

// 3. The control of each kind of line.
{const p=page(NOW);feed(p,"fr","larp");const k=id=>p.R(`xrKind(SECS.flatMap(s=>s.rows).find(r=>r.id===${J(id)}))`);
  ok(k("upscaler")==="seg","upscaler (4 short values) segmented: "+k("upscaler"));ok(k("frame_rate")==="slider","frame rate (numbers) slider: "+k("frame_rate"));
  ok(k("hdr_paper_white")==="slider","paper white slider");ok(k("upscaler_mode")==="list","upscaler mode (6 values) a list: "+k("upscaler_mode"));
  ok(k("resolution")==="panel","resolution (18 values) the panel: "+k("resolution"));ok(k("xrfold:rt")==="fold","the fold");
  ok(k("frame_generation")==="seg","frame generation (lot x-fin: its default shortened to « Par défaut » in the choices) segmented: "+k("frame_generation"));
  ok(p.R(`xrOpts(SECS.flatMap(s=>s.rows).find(r=>r.id==="frame_generation"))[0][1]`)==="Par défaut","the short default in the segment");
  ok(k("hdr")==="seg","HDR (3 short values) segmented: "+k("hdr"));}

// 4. ◀ ▶ step (not past the ends), ✕ cycles a segmented control, ✕ on a list opens the panel, held ▶ goes faster on a slider; the writes.
for(const eng of ENGS){const p=page(NOW);feed(p,"fr",eng);
  at(p,"upscaler");p.R("nav('right')");ok((last(p).cmd==="larp_set"&&last(p).key==="upscaler"&&last(p).value==="fsr")||val(p,"upscaler")==="fsr",eng+" ▶ at the end of a segmented control stays");
  p.sent.length=0;p.R("nav('left')");ok(val(p,"upscaler")==="dlss"&&last(p).cmd==="larp_set"&&last(p).key==="upscaler"&&last(p).value==="dlss",eng+" ◀ on a segmented control writes larp_set: "+J(last(p)));
  p.R("nav('a')");ok(val(p,"upscaler")==="fsr",eng+" ✕ cycles: "+val(p,"upscaler"));p.R("nav('a')");ok(val(p,"upscaler")==="default",eng+" ✕ wraps round: "+val(p,"upscaler"));
  at(p,"upscaler_mode");p.sent.length=0;p.R("nav('right')");ok(val(p,"upscaler_mode")==="balanced"&&last(p).key==="upscaler_mode"&&last(p).value==="balanced",eng+" ▶ on a list: "+J(last(p)));
  p.R("nav('a')");ok(p.R("zone")==="opts",eng+" ✕ on a list opens its values");p.R("zone='list';draw()");
  at(p,"resolution");p.R("nav('a')");ok(p.R("zone")==="opts",eng+" ✕ on a panel line opens the panel");p.R("ocur=3;nav('a')");ok(val(p,"resolution")===RES[3]&&last(p).key==="resolution",eng+" the panel writes: "+J(last(p)));p.R("zone='list';draw()");
  at(p,"frame_rate");p.sent.length=0;p.R("nav('right')");ok(val(p,"frame_rate")==="90"&&(last(p).cmd==="larp_set"&&last(p).key==="frame_rate"&&last(p).value==="90"),eng+" ▶ on a slider writes: "+J(last(p)));
  // Held: repeats under 220 ms count; from the 6th, two steps a press.
  p.R("lget('frame_rate').value='default'");let t=1000;for(let i=0;i<6;i++){p.at(t+=100);p.R("nav('right')");}const a=val(p,"frame_rate");p.at(t+=100);p.R("nav('right')");
  ok(a==="144"&&val(p,"frame_rate")==="144","held ▶ reaches the end and stays: "+a);
  p.R("lget('frame_rate').value='default'");p.at(t+=1000);for(let i=0;i<7;i++){p.at(t+=100);p.R("nav('right')");}
  ok(p.R("XRH.n")>=6,eng+" the hold is counted: "+p.R("XRH.n"));
  p.R("lget('frame_rate').value='default'");p.at(t+=5000);p.R("XRH={k:'right',t:"+(t)+",n:6,row:rcur}");p.at(t+=50);p.R("nav('right')");
  ok(val(p,"frame_rate")==="45",eng+" held ▶ moves two steps at once: "+val(p,"frame_rate"));
  // A line of the engine's own, written the same way.
  const own=OWN[eng][0];if(own){at(p,own.key);p.sent.length=0;p.R("nav('right')");ok(last(p).cmd==="larp_set"&&last(p).key===own.key,eng+" its own option writes: "+J(last(p)));}}

// 5. Changed dot, counts, reset of a group asking first and writing the defaults; a line's reset.
{const p=page(NOW);feed(p,"fr","larp");
  const ch=id=>p.R(`xrChanged(SECS.flatMap(s=>s.rows).find(r=>r.id===${J(id)}))`);
  ok(ch("upscaler")&&ch("frame_rate")&&!ch("resolution"),"changed: upscaler and frame rate, not the resolution");
  ok(p.R(`xrInfo(SECS.flatMap(s=>s.rows).find(r=>r.id==="upscaler")).def`)!=null,"the default known for the help");
  go(p,"perf");p.R("draw()");const n=p.R(`xrGroupRows(SECS[sec]).filter(xrChanged).length`);ok(n>=3,"perf counts its changed lines: "+n);
  p.sent.length=0;p.R("xrResetAsk(SECS[sec])");ok(p.R("!!ASK")&&!p.sent.some(m=>m.cmd==="larp_set"),"reset asks first, writes nothing yet");
  ok(/«/.test(p.ids["a-title"].textContent),"the question names the group: "+p.ids["a-title"].textContent);
  p.R("ASK.go();ASK=null");const w=p.sent.filter(m=>m.cmd==="larp_set");
  ok(w.length===n&&w.every(m=>m.value==="default"),"reset writes each changed line's default: "+J(w));
  ok(p.R(`xrGroupRows(SECS[sec]).filter(xrChanged).length`)===0,"nothing changed left in the group");
  ok(ch("rt_directional_shadows")===false,"other groups untouched");
  p.R("lget('motion_blur').value='off'");at(p,"motion_blur");p.sent.length=0;p.R("xrRowReset(SECS[sec].rows[rcur])");ok((last(p).cmd==="larp_set"&&last(p).key==="motion_blur"&&last(p).value==="default"),"a line's reset: "+J(last(p)));}

// 6. Greyed with its reason; the engines' mark; no engine name in brackets; an option the engine lacks not shown.
for(const eng of ENGS){const p=page(NOW);feed(p,"fr",eng);const why=id=>p.R(`xrWhy(SECS.flatMap(s=>s.rows).find(r=>r.id===${J(id)}))`);
  ok(why("frame_generator")===T(p,"xrNeedFg"),eng+" generator greyed without frame generation: "+why("frame_generator"));
  ok(why("hdr_paper_white")===T(p,"xrNeedHdr"),eng+" paper white greyed without HDR");ok(why("upscaler")==="",eng+" upscaler not greyed");
  const sc=id=>p.R(`xrScope(SECS.flatMap(s=>s.rows).find(r=>r.id===${J(id)}))`);
  ok(sc("upscaler")==="",eng+" an option all four have: no mark");ok(sc("hdr_paper_white")===T(p,"xrSome",2,4),eng+" paper white: 2 of 4: "+sc("hdr_paper_white"));
  if(OWN[eng][0])ok(sc(OWN[eng][0].key)===T(p,"xrOnly"),eng+" its own option: this engine only");
  const labels=p.R(`SECS.filter(s=>s.tab==="set").flatMap(s=>s.rows).map(r=>txt(r.label)).join("|")`);
  ok(!/\((Larp|Vodka|VIctory Bogdy|Bogdy|Mandy)\)/.test(labels),eng+" no engine name in brackets on the labels");
  ENGS.filter(e=>e!==eng).forEach(e=>OWN[e].forEach(x=>ok(!p.R(`SECS.some(s=>s.rows.some(r=>r.id===${J(x.key)}))`),eng+" hides "+e+"'s "+x.key)));
  ok(p.R(`SECS.some(s=>s.rows.some(r=>r.id==="vpro"))`)===(eng==="vodka"),eng+" Vodka's PS5 Pro profile only on Vodka, in Image et fluidité");
  if(eng==="vodka")ok(p.R(`SECS.find(s=>s.id==="perf").rows.some(r=>r.id==="vpro")`),"vpro in the first group");}

// 7. The fold: closed at first, its lines hidden from up/down, opened by ✕, kept across groups and a rebuild; the search.
{const p=page(NOW);feed(p,"fr","larp");go(p,"rt");
  const vis=()=>p.R("xrVis().map(i=>SECS[sec].rows[i].id).join()");ok(!/rt_directional/.test(vis()),"fine lines hidden while the fold is closed: "+vis());
  p.R(`rcur=SECS[sec].rows.findIndex(r=>r.id==="xrfold:rt");nav('a')`);ok(p.R("XRFOLD.rt")&&/rt_directional/.test(vis()),"✕ opens the fold");
  p.R("xsStep(1);xsStep(-1);rebuild();draw()");ok(p.R("XRFOLD.rt")&&/rt_directional/.test(vis()),"the fold stays open across groups and a rebuild");
  ok(p.R(`SECS.find(s=>s.id==="perf").rows.some(r=>r.id==="xrother")`),"« another engine » at the bottom of the first group");
  p.R(`go=0;sec=SECS.findIndex(s=>s.id==="perf");rcur=SECS[sec].rows.findIndex(r=>r.id==="xrother");zone="list";draw();nav('a')`);
  ok(p.R("XS.kind")!==""&&p.R("XS.items.length")>=3,"it offers the other engines");p.R("xsClose&&xsClose()");
  p.sent.length=0;p.R("xrOtherGo('vodka')");ok((last(p).cmd==="settings_engine"&&last(p).engine==="vodka"),"picking one asks for its settings: "+J(last(p)));
  p.sent.length=0;p.R("xrOtherEnd()");ok((last(p).cmd==="settings_engine"&&last(p).engine==="larp"),"leaving goes back to the engine that starts");
  // The search: typing, then a frequent word.
  go(p,"xrfind");"hdr".split("").forEach(c=>p.key(c));ok(p.R("XRQ")==="hdr","typing fills the search: "+p.R("XRQ"));
  const found=p.R(`SECS.find(s=>s.id==="xrfind").rows.map(r=>r.id).filter(x=>!/^xrfind/.test(x)).join()`);ok(/^hdr/.test(found)&&/hdr_paper_white/.test(found),"HDR finds its lines: "+found);
  p.key("Backspace");p.key("Backspace");p.key("Backspace");p.R("xrFindSet('')");
  p.R(`rcur=SECS[sec].rows.findIndex(r=>r.id==="xrfindw");zone="list";draw()`);p.R("nav('right')");ok(p.R("XRQ")!=="",'◀ ▶ on the frequent words picks one: '+p.R("XRQ"));
  const f2=p.R(`SECS.find(s=>s.id==="xrfind").rows.filter(r=>!/^xrfind/.test(r.id)).length`);ok(f2>=1,"a frequent word finds lines: "+f2);
  p.R("xrFindSet('ombres')");ok(p.R(`SECS.find(s=>s.id==="xrfind").rows.some(r=>r.id==="rt_directional_shadows")`),"« ombres » finds the sun's shadows (fine settings too)");
  p.R(`rcur=SECS[sec].rows.findIndex(r=>r.id==="rt_directional_shadows");zone="list";draw()`);p.sent.length=0;p.R("nav('right')");
  ok(last(p).cmd==="larp_set"&&last(p).key==="rt_directional_shadows","a line found is changed in place and written: "+J(last(p)));}

// 8. Quick settings: the same lines (same markup and control), the same writes.
for(const eng of ENGS){const p=page(NOW);feed(p,"fr",eng);p.R("xsQuick()");
  ok(p.R("XS.kind")==="quick",eng+" quick settings open");const it=p.R(`XS.items.map(i=>i.row&&i.row.id).filter(Boolean).join()`);
  ok(/upscaler/.test(it),eng+" quick has the upscaler: "+it);ok(/xrl/.test(p.ids["xs-l"].innerHTML||"")||p.R("!!$('xs-l')._xq"),eng+" quick lines are Réglages' lines");
  const i=p.R(`XS.items.findIndex(i=>i.row&&i.row.id==="upscaler")`);p.R(`XS.cur=${i}`);p.sent.length=0;p.R("xsQStep(XS.items[XS.cur],-1)");
  ok(last(p).cmd==="larp_set"&&last(p).key==="upscaler"&&last(p).value==="dlss",eng+" quick ◀ writes like Réglages: "+J(last(p)));}

console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
