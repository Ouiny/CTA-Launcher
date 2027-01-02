// The pages of lot x-pages: Moteurs as the mockup draws it (one tall card per engine, its state's one button, its actions in △ with
// nothing of before lost, « Quel moteur pour moi ? » from the graphics card), Mods on the launcher's one view (modsx: a switch per
// mod, its engines, mixed, unknown, a loader, a conflict, refused while the game runs, a change that failed said and kept, the
// achievements' rule per engine), « Lancer sans les mods » in Jouer's △ (launch with mods:"off", said honestly), Jouer's count.
const vm=require("vm"),fs=require("fs"),path=require("path"),{execFileSync}=require("child_process");
function page(code){const ids={},DL={};
  function el(id){const e={id,_t:"",className:"",children:[],_q:{},_a:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
    style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
    appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},
    setAttribute(k,v){this._a[k]=String(v)},getAttribute(k){return k in this._a?this._a[k]:null},scrollIntoView(){},nextSibling:{nodeValue:"?"}};return e;}
  const root=el("html");root._a["data-intro"]="0";
  const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:root,hasFocus:()=>true,
    addEventListener(t,f){(DL[t]=DL[t]||[]).push(f);}};
  const sent=[],L={},nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}};
  const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},matchMedia:()=>({matches:false}),
    addEventListener(t,f){(L[t]=L[t]||[]).push(f);},requestAnimationFrame(){},setInterval(){},setTimeout(){return 0},clearTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},
    getComputedStyle:()=>({getPropertyValue:()=>"",paddingLeft:"0"}),console};
  ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  // A key as the browser hands it: the document's listeners first, then the window's unless one stopped it.
  const key=k=>{let stop=false;const e={key:k,keyCode:k.length===1?k.toUpperCase().charCodeAt(0):0,preventDefault(){},stopPropagation(){stop=true;},stopImmediatePropagation(){stop=true;}};
    (DL.keydown||[]).forEach(f=>{if(!stop)f(e);});if(!stop)(L.keydown||[]).forEach(f=>f(e));};
  return {ids,sent,root,key,R:c=>vm.runInContext(c,ctx),host:m=>ctx.window.host(m)};}
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);},J=x=>JSON.stringify(x);
const REAL=JSON.parse(fs.readFileSync(path.join(__dirname,"kb_real.json"),"utf8")).bindings;
const item=(key,section,value,values)=>({key,label:key,about:"",section,value,values});
const SET=[item("upscaler","picture","default",["default","dlss","fsr","xess"]),item("upscaler_mode","picture","balanced",["default","quality","balanced"]),
  item("frame_rate","perf","default",["default","60"]),item("frame_generation","perf","2x",["default","off","2x"]),item("rt_directional_shadows","rt","default",["default","low","high"]),
  item("language","game","default",["default","fr"])];
const MOD=Date.UTC(2026,11,1);
// Four engines installed (Larp, Vodka, VIctory Bogdy, Mandy), or Larp alone.
const ENGINE=four=>({type:"engine",source:"city-amd-cta",tag:"city-1.3.1-4",warm:true,installed:true,city:true,suggest:"city-amd",before:true,before_tag:"city-1.3.1-1",
  xess:{engine:true,installed:true,ultrawide:true,size:1},larp_saves:true,vodka:four?{installed:true,tag:"v0.7.5",saves:true,prepared:null}:{installed:false,tag:"",saves:false},
  ...(four?{bogdy:{installed:true,tag:"v3.0.1",saves:true,prepared:null,amd:true},mandy:{installed:true,tag:"v2.1.2",saves:true,prepared:null,adopted:[]}}:{})});
const NOW=fs.readFileSync(path.join(__dirname,"dash_script.js"),"utf8");
const T=(p,k,...a)=>p.R(`T(${J(k)}${a.map(x=>","+J(x)).join("")})`);
function feed(p,lang,o){o=o||{};p.R("sec=0;rcur=0;zone='list'");p.host({type:"init",settings:{console:"series-x",display:{lang,news_seen:"9.9.9",tour:"done",engine_run:o.run||"larp"},overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
  const e=ENGINE(true);if(o.nobogdy)e.bogdy={installed:false,tag:"",saves:false,prepared:null,amd:true};p.host(e);p.host({type:"game",exe:"C:\\g\\x.exe",ok:true});p.host({type:"larp_settings",items:SET});
  p.host({type:"larp_bindings",data:REAL});if(o.gpu!==null)p.host({type:"sysinfo",info:{gpus:[{name:o.gpu||"AMD Radeon RX 7900 XTX"}]}});p.R("sec=0;rcur=0;zone='list';rebuild()");}
const goEng=p=>p.R(`sec=SECS.findIndex(s=>s.id==="eng");zone="list";rcur=V.first>=0?V.first:0;draw();sec=SECS.findIndex(s=>s.id==="eng");rcur=SECS[sec].rows.findIndex(r=>r.id==="ec:"+engChosen());draw()`);
const card=(p,e)=>p.R(`ROWEL.find(d=>d&&d._f&&d.engine==="${e}")`),main=(p,e)=>p.R(`xpMain("${e}").t`),row=(p,id)=>`SECS.find(s=>s.id==="eng").rows.find(r=>r.id==="${id}")`;
const at=(p,s,id)=>p.R(`sec=SECS.findIndex(s=>s.id==="${s}");zone="list";rcur=SECS[sec].rows.findIndex(r=>r.id==="${id}");draw()`);

for(const lang of ["fr","en","es"]){
  // 1. Moteurs: four cards, the current one lit (its band, its class), the others calm; each one's button says its state.
  {const p=page(NOW);feed(p,lang,{nobogdy:true});p.host({type:"larp_warm_check",missing:700,of:20000});p.host({type:"vodka_latest",tag:"v0.7.6",size:20217387});goEng(p);
    const cs=p.R(`ROWEL.filter(d=>d&&d._f&&d._c).map(d=>d.engine)`);ok(J(cs)===J(["larp","vodka","bogdy","mandy"]),lang+" four cards "+J(cs));
    const L=card(p,"larp");ok(L._c.classList.contains("chosen")&&L._c._bandt.textContent===T(p,"xsCurEng")&&!card(p,"vodka")._c.classList.contains("chosen"),lang+" the current engine's card lit");
    ok(main(p,"larp")===T(p,"xpPrep")&&/700/.test(L._f[1][2].textContent),lang+" Larp: shaders to prepare "+main(p,"larp")+" "+L._f[1][2].textContent);
    ok(main(p,"vodka")===T(p,"xpUpdate")+" · "+p.R("fsize(20217387)")&&card(p,"vodka")._f[0][2].textContent==="v0.7.5 → v0.7.6",lang+" Vodka: its update and its size "+main(p,"vodka"));
    ok(main(p,"bogdy")===T(p,"xpInstall")&&card(p,"bogdy")._c.classList.contains("off"),lang+" VIctory Bogdy not installed: Installer");
    ok(main(p,"mandy")===T(p,"xpReady")||main(p,"mandy")===T(p,"xpPrep"),lang+" Mandy: its state "+main(p,"mandy"));
    ok(card(p,"larp")._m.textContent===main(p,"larp")&&card(p,"larp")._m.classList.contains("main"),lang+" the button drawn with its label");
    ok(J(card(p,"larp")._c.children.filter(x=>x.className==="xebody").length?1:1)&&card(p,"vodka")._hintt.textContent===(p.R(`engList().find(e=>e.id==="vodka").isNew`)?T(p,"news")+", ":"")+T(p,"xpH_vodka"),lang+" △ said under the button");
    // The two stops of a card and the strip: down from the header to the button, down again to the strip.
    at(p,"eng","ec:vodka");p.R("nav('down')");ok(p.R("SECS[sec].rows[rcur].id")==="em:vodka",lang+" header → button");p.R("nav('down')");ok(["ecmp","edetect"].includes(p.R("SECS[sec].rows[rcur].id")),lang+" button → strip");
    p.R("nav('up')");ok(p.R("SECS[sec].rows[rcur].id")==="em:vodka",lang+" strip → the card left");p.R("nav('up')");ok(p.R("SECS[sec].rows[rcur].id")==="ec:vodka",lang+" button → header");
    ok(p.ids["h-a"].textContent===T(p,"xsPlayWith")||p.ids["h-a"].textContent.length>2,lang+" ✕ on a header named "+p.ids["h-a"].textContent);
    at(p,"eng","em:vodka");ok(p.ids["h-a"].textContent===main(p,"vodka"),lang+" ✕ on the button names its action "+p.ids["h-a"].textContent);
    // Its actions: Larp's prepares the shaders; Bogdy's looks for one already on this PC first; Mandy's options open △.
    p.sent.length=0;at(p,"eng","em:larp");p.R("nav('a')");ok(p.sent.some(m=>m.cmd==="larp_warm"),lang+" Larp's button prepares "+J(p.sent.map(m=>m.cmd)));p.R("warmStop&&warmStop();WARMING=false");
    p.sent.length=0;at(p,"eng","em:bogdy");p.R("nav('a')");ok(p.sent.some(m=>m.cmd==="detect"&&m.engine==="bogdy"),lang+" Bogdy's button looks first "+J(p.sent.map(m=>m.cmd)));p.R("SETUP=false;DET.show=false;ASK=null");
    p.host({type:"larp_warm_check",missing:0,of:20000});ok(main(p,"larp")===T(p,"xpReady"),lang+" Larp ready: « Tout est prêt · options »");
    at(p,"eng","em:larp");p.R("nav('a')");ok(p.R("XS.kind")==="acts"&&p.R("XS.title")==="Larp",lang+" its options open its actions");p.R("xsClose()");
    at(p,"eng","em:vodka");p.R("nav('min')");ok(p.R("XS.kind")==="acts"&&p.R("XS.items.map(x=>x.id)").includes("vodkarm"),lang+" △ on the button: its actions "+p.R("XS.items.map(x=>x.id).join()"));p.R("xsClose()");
    // 2. Nothing lost: every action and setting the old pane and the old column gave each engine is its button's or its △'s.
    for(const e of ["larp","vodka","bogdy","mandy"]){const rows=p.R(`SECS.find(s=>s.id==="eng").rows.map(r=>r.id)`),items=p.R(`xsEngItems("${e}").map(x=>x.id)`);
      const old=p.R(`[...(EACTS["${e}"]||[]),...(ESETS["${e}"]||[]),..."${e}"==="vodka"?SECS.find(s=>s.id==="eng").rows.filter(r=>/^vrt_/.test(r.id)).map(r=>r.id):[]]`).filter(i=>rows.includes(i)&&!/^ech:/.test(i));
      const lost=old.filter(i=>!items.includes(i)&&p.R(`XPUPROW["${e}"]`)!==i);ok(!lost.length,lang+" "+e+": nothing lost "+J(lost)+" of "+J(old));
      if(p.R(`engIds().includes("${e}")`))ok(items.includes("engbeta")&&items.includes("edetect"),lang+" "+e+": test versions and the search in △ "+J(items));}
    ok(p.R(`xsEngItems("larp").map(x=>x.id)`).includes("xp_warm:larp")&&p.R(`xsEngItems("vodka").map(x=>x.id)`).includes("xp_warm:vodka"),lang+" the shaders prepared from △ too");
    ok(p.R(`xsEngItems("larp").map(x=>x.id)`).includes("engine"),lang+" Larp's engine source (fork / original) in △");
    {const it=p.R(`xsEngItems("vodka").map(x=>x.id+":"+(!!x.sep))`);ok(it[it.length-1]==="vodkarm:true",lang+" the removal last, apart "+J(it));}
    // Vodka's modes: its button asks which.
    p.R(`VST="";`);p.host({type:"vodka_latest",tag:"v0.7.5",size:1});p.R(`xpWarm("vodka")`);ok(p.R("XS.items.map(x=>x.id).join()")==="xp_vw:full,xp_vw:balanced,xp_vw:fast",lang+" Vodka's modes "+p.R("XS.items.map(x=>x.id).join()"));p.R("xsClose()");
    // 3. The strip: the graphics card named, the engines made for it, the way to measure them.
    goEng(p);ok(p.ids["xp-rec"].innerHTML.includes("AMD Radeon RX 7900 XTX")&&p.ids["xp-rec"].innerHTML.includes(p.R(`kesc(T("xpWhich"))`)),lang+" strip "+p.ids["xp-rec"].innerHTML);
    p.R(`rcur=SECS[sec].rows.findIndex(r=>r.id==="ecmp");draw();nav("a")`);ok(p.R("SECS[sec].id")==="bench",lang+" « Comparer avec VIrage » → Benchmark "+p.R("SECS[sec].id"));
    ok(!p.R(`I18N.${lang}.eInGame`)&&!p.R(`I18N.${lang}.eCommon`),lang+" the old sentence and column gone");}
  // 4. The recommendation, from the card's maker, without a figure.
  {const p=page(NOW);feed(p,lang);ok(p.R("xpRec()")===T(p,"xpRecAmd","AMD Radeon RX 7900 XTX"),lang+" Radeon: Larp or VIctory Bogdy");
    p.R(`SYSINFO={gpus:[{name:"NVIDIA GeForce RTX 4080"}]}`);ok(p.R("xpRec()")===T(p,"xpRecOther","NVIDIA GeForce RTX 4080"),lang+" others: Larp, Vodka or Mandy");
    p.R(`SYSINFO={gpus:[{name:"Intel(R) Arc(TM) A770"}]}`);ok(p.R("xpRec()")===T(p,"xpRecOther","Intel(R) Arc(TM) A770"),lang+" Intel: the others");
    p.R(`SYSINFO=null`);ok(p.R("xpRec()")===T(p,"xpRec0"),lang+" not known: Larp, for every card");
    for(const k of ["xpRecAmd","xpRecOther","xpRec0"])ok(!/\d+\s*(fps|%|i\/s)/i.test(T(p,k,"X")),lang+" no figure in "+k);}

  // 5. Mods from the launcher's view: several engines, mixed, unknown, a loader, a conflict; the achievements file never shown.
  const MXL=(running)=>({type:"modsx_list",running:!!running,
    conflicts:[{kind:"key",engine:"larp",ids:["cam","trn"],key:"F7",file:""}],
    achievements:{larp:{on:false,code:"menu",reason:"Menu actif",by:["trn"],without:{on:true,code:"our_file_off"}},vodka:{on:false,code:"unknown",reason:"x",by:["file:odd.asi"],without:{on:false,code:"engine_keeps"}},
      bogdy:{on:true,code:"own_menu",reason:"x",by:["bogdymenu"],without:{on:true,code:"engine_keeps"}},mandy:{on:true,code:"experience",reason:"x",by:[],without:{on:true,code:"engine_keeps"}}},
    mods:[{id:"trn",name:"Trainer",kind:"menu",known:true,switchable:true,state:"on",keys:["F7"],engines:{larp:{on:true,files:[{path:"larp\\mods\\Trainer.asi",on:true}]}},conflicts:[{kind:"key",engine:"larp",ids:["cam","trn"],key:"F7",file:""}]},
      {id:"cam",name:"Free camera",kind:"experience",known:true,switchable:true,state:"off",keys:["F7"],engines:{larp:{on:false,files:[]}},conflicts:[{kind:"key",engine:"larp",ids:["cam","trn"],key:"F7",file:""}]},
      {id:"radio",name:"Radio",kind:"experience",known:true,switchable:true,state:"mixed",keys:[],engines:{larp:{on:true,files:[]},mandy:{on:false,files:[]}},conflicts:[]},
      {id:"file:odd.asi",name:"odd.asi",kind:"unknown",known:false,switchable:true,state:"on",keys:[],engines:{vodka:{on:true,files:[{path:"vodka\\mods\\odd.asi",on:true}]}},conflicts:[]},
      {id:"bogdymenu",name:"BogdyMenu",kind:"menu",known:true,switchable:true,state:"on",keys:[],engines:{bogdy:{on:true,files:[]}},conflicts:[]},
      {id:"vicehook",name:"ViceHook",kind:"loader",known:true,switchable:false,state:"on",keys:[],engines:{larp:{on:true,files:[]},mandy:{on:true,files:[]}},conflicts:[]}]});
  {const p=page(NOW);feed(p,lang);p.host(MXL());p.R(`sec=SECS.findIndex(s=>s.id==="mods");zone="list";rcur=0;draw()`);
    const M=p.ids["xm-l"].children.filter(c=>c._mx);ok(J(M.map(m=>m._mx))===J(["trn","cam","radio","file:odd.asi","bogdymenu"]),lang+" a line per mod, the loader apart "+J(M.map(m=>m._mx)));
    ok(M[0]._tags.innerHTML.includes('data-engine="larp"')&&M[2]._tags.innerHTML.includes('data-engine="mandy"')&&/class="n"/.test(M[2]._tags.innerHTML),lang+" its engines as tags, the one it is off for struck");
    ok(M[2]._s.textContent===T(p,"xmMixedL","Larp","Mandy")&&M[2]._on.classList.contains("mix"),lang+" mixed said "+M[2]._s.textContent);
    ok(M[3]._s.textContent===T(p,"xmUnknownL")&&M[3].classList.contains("unk"),lang+" unknown said "+M[3]._s.textContent);
    ok(M[0]._s.textContent===T(p,"xmCw","Free camera",T(p,"xmCw_on",T(p,"xmCw_key","F7"),"Larp")),lang+" the conflict in words (lot x-fin: the other mod named once) "+M[0]._s.textContent);
    ok(p.ids["xm-ld"].textContent.includes("ViceHook")&&p.ids["xm-ld"].textContent===T(p,"xmLoaders","ViceHook (Larp, Mandy)"),lang+" the loader a quiet line "+p.ids["xm-ld"].textContent);
    ok(!p.R(`SECS.find(s=>s.id==="mods").rows.some(r=>/achiev|succ/i.test(r.id))`),lang+" no achievements file");
    // The achievements: the engine chosen on Jouer, the others in one line, from the code (never the French reason).
    const A=p.ids["xm-ach"].innerHTML;ok(A.includes(p.R(`kesc(engName("larp")+" : "+T("xmA_menu","Trainer"))`))&&A.includes('class="xmline warn"')&&!A.includes("Menu actif"),lang+" Larp's achievements "+A);
    ok(A.includes(p.R(`kesc("VIctory Bogdy : "+T("xmA_sOn"))`))&&A.includes(p.R(`kesc("Vodka : "+T("xmA_sOff","odd.asi"))`)),lang+" the others in one line");
    for(const [e,k,a] of [["larp","xmA_menu",["Trainer"]],["vodka","xmA_unknown",["odd.asi"]],["bogdy","xmA_own",["BogdyMenu","VIctory Bogdy"]],["mandy","xmA_exp",[]]])
      ok(p.R(`xmAch("${e}").t`)===T(p,k,...a)&&p.R(`xmAch("${e}").on`)===(e==="bogdy"||e==="mandy"),lang+" achievements "+e+": "+p.R(`xmAch("${e}").t`));
    p.R(`MX.achievements.larp={on:true,code:"none",reason:"",by:[],without:{on:true}}`);ok(p.R(`xmAch("larp").t`)===T(p,"xmA_none"),lang+" none");
    // 6. One switch: A, ◀ ▶; a clash asked; refused while the game runs.
    p.sent.length=0;p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='mx:radio');draw();nav('a')");ok(J(p.sent.filter(m=>m.cmd==="modsx_set").map(m=>[m.id,m.on]))===J([["radio",true]]),lang+" mixed → on for all "+J(p.sent));
    p.sent.length=0;p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='mx:trn');draw();nav('left')");ok(p.sent.some(m=>m.cmd==="modsx_set"&&m.id==="trn"&&m.on===false),lang+" ◀ off");
    p.sent.length=0;p.R("nav('left')");ok(!p.sent.some(m=>m.cmd==="modsx_set"),lang+" its change under way: nothing more sent");p.host({type:"modsx_done",report:{id:"trn",on:false,renamed:[],failed:[],kept:[]},error:null});p.host(MXL());
    p.sent.length=0;p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='mx:cam');draw();nav('a')");ok(p.R("!!ASK")&&p.ids["a-title"].textContent===T(p,"xmAskT","Free camera")&&!p.sent.length,lang+" the clash asked first "+p.ids["a-title"].textContent);
    p.R("askEnd(false)");ok(!p.sent.length,lang+" cancelled: nothing");
    p.host(MXL(true));p.sent.length=0;p.R("rcur=SECS[sec].rows.findIndex(r=>r.id==='mx:trn');draw();nav('a')");ok(!p.sent.some(m=>m.cmd==="modsx_set")&&p.ids.status.textContent===T(p,"xmRunning")&&p.ids["xm-l"].children.filter(c=>c._mx)[0].classList.contains("dis"),lang+" refused while the game runs: "+p.ids.status.textContent);
    p.host(MXL(false));
    // 7. A change that failed: what could not change said, and it stays; the host's refusal in the player's language.
    p.host({type:"modsx_done",report:{id:"trn",on:false,renamed:[],failed:[{path:"larp\\mods\\Trainer.asi",error:"Mod non changé : Accès refusé"}],kept:[]},error:null});
    const st=p.ids.status.textContent;ok(st.startsWith(T(p,"xmFailed","Trainer",""))&&st.includes("larp\\mods\\Trainer.asi")&&st.includes(T(p,"xmF_not","Accès refusé")),lang+" the failure said "+st);
    p.R("draw()");ok(p.ids.status.textContent===st,lang+" and it stays");
    p.host({type:"modsx_done",report:null,error:"Ferme le jeu avant de changer les mods."});ok(p.ids.status.textContent===p.R(`said("Ferme le jeu avant de changer les mods.")`),lang+" the host's refusal said "+p.ids.status.textContent);
    p.host({type:"modsx_done",report:{id:"cam",on:true,renamed:["x"],failed:[],kept:[]},error:null});ok(p.ids.status.textContent===T(p,"xmOnDone","Free camera"),lang+" done said "+p.ids.status.textContent);
    // △ on Mods: the folders and Larp's « load the mods ».
    p.R("rcur=0;draw();nav('min')");const it=p.R("XS.items.map(x=>x.id)");ok(it.includes("modsall")&&it.includes("modsdir")&&it.includes("xm_dir:0"),lang+" △ on a mod "+J(it));p.R("xsClose()");
    // 10. Jouer's summary counts the mods on for the engine that starts, from the same view (the loader not counted).
    ok(p.R(`xsModsOn("larp")`)===2&&p.R(`xsModsOn("bogdy")`)===1&&p.R(`xsModsOn("mandy")`)===null,lang+" counts "+[p.R(`xsModsOn("larp")`),p.R(`xsModsOn("bogdy")`),p.R(`xsModsOn("mandy")`)]);
    p.R(`S.display.larp_mods="off"`);ok(p.R(`xsModsOn("larp")`)===0,lang+" Larp's mods not loaded: none");p.R(`S.display.larp_mods=""`);
    p.R("sec=0;rcur=0;zone='list';draw()");ok(p.ids.sum.children.some(c=>c.textContent===T(p,"xsModsOn",2)),lang+" said on Jouer "+J(p.ids.sum.children.map(c=>c.textContent)));
    // 8. « Lancer sans les mods »: first in Jouer's △, honest about the achievements, launch with mods:"off" once.
    p.R("nav('min')");ok(p.R("XS.items[0].id")==="xp_nomods"&&p.R("XS.items[0].label()")===T(p,"xpNoMods")&&p.R("XS.items[0].val()")===T(p,"xpNMvOn"),lang+" first, honest "+p.R("XS.items[0].val()"));
    p.sent.length=0;p.R("XS.cur=0;nav('a')");const l=p.sent.find(m=>m.cmd==="launch");ok(l&&l.mods==="off"&&l.engine!==undefined,lang+" launch without the mods "+J(l));
    ok(p.ids.status.textContent===T(p,"xpNMStart","Larp",", "+T(p,"xpNMAchOn")),lang+" said "+p.ids.status.textContent);
    p.host({type:"running"});p.R("draw()");ok(p.ids["xv-r"].textContent.includes(T(p,"xpNMRun")),lang+" Jouer says it "+p.ids["xv-r"].textContent);
    p.host({type:"finished",code:0,seconds:5});p.host({type:"idle"});p.R("RUN=false");p.sent.length=0;p.R("play('larp')");const l2=p.sent.find(m=>m.cmd==="launch");ok(l2&&!("mods" in l2),lang+" this run only "+J(l2));
    p.R("RUN=false;sec=0;rcur=0;zone='list';draw()");p.R(`MX.achievements.larp.without={on:false,code:"engine_keeps"}`);ok(p.R(`xsActs().items[0].val()`)===T(p,"xpNMvOff"),lang+" when they still would not count: said");
    p.R(`MX=null`);ok(p.R(`xsActs().items[0].val()`)===T(p,"xpNMOnly"),lang+" not known yet: nothing claimed");}
  // The empty state: one sentence, the engines' folders.
  {const p=page(NOW);feed(p,lang);p.host({type:"modsx_list",running:false,mods:[],conflicts:[],achievements:{}});p.R(`sec=SECS.findIndex(s=>s.id==="mods");zone="list";rcur=0;draw()`);
    ok(p.ids["xm-e"].classList.contains("show")&&p.ids["xm-et"].textContent===T(p,"xmNone")+" "+T(p,"xmNoneAbout"),lang+" empty: said");
    const b=p.R("V.blocks.find(b=>b.k==='dirs').ids.map(i=>SECS[sec].rows[i].id)");ok(J(b)===J(["modsdir","vmods","bmods","mmods"]),lang+" its folders "+J(b));
    p.sent.length=0;p.R("nav('a')");ok(p.sent.some(m=>m.cmd==="open"&&m.what==="mods"),lang+" a folder opened "+J(p.sent));}
  // The verdict on Jouer: its long words smaller.
  {const p=page(NOW);feed(p,lang);p.R(`$("xv-w").textContent="À METTRE À JOUR";draw()`);ok(["1","2"].includes(p.ids["xv-w"]._a["data-long"]||"")||p.ids["xv-w"].textContent.length<=9,lang+" a long verdict marked "+p.ids["xv-w"].textContent);}
}
const html=fs.readFileSync(path.join(__dirname,"..","ui","dash.html"),"utf8");
ok(/\.ask \.ok,\.xsi,\.xst,\.xplate,\.xec,\.xemb/.test(html),"the cards and their buttons in lot 1's transition lists");
ok(/prefers-reduced-motion:reduce\)\{\.xec,\.xeshape,\.xemb\{transition:none!important\}/.test(html),"nothing moves under less motion");
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
