// Moteurs: one card per engine from the host's message (Larp, Vodka, VIctory Bogdy when the host names it, any other in
// `others`), the update named "vA → vB", the chosen engine put on the page's root (data-engine) and its change played once,
// rapid changes ending on the last one, an unknown engine in the neutral identity, VIctory Bogdy's actions, the pad's moves.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
function el(id){const e={id,_t:"",className:"",children:[],_q:{},_a:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},
  setAttribute(k,v){this._a[k]=String(v)},getAttribute(k){return k in this._a?this._a[k]:null},scrollIntoView(){},nextSibling:{nodeValue:"?"}};return e;}
const ids={},root=el("html");root.lang="";root._a["data-intro"]="0";
const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:root,hasFocus:()=>true};
const sent=[],L={};const nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}};
const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},matchMedia:()=>({matches:false}),
  addEventListener(t,f){(L[t]=L[t]||[]).push(f);},requestAnimationFrame(){},setInterval(){},setTimeout(){return 0},clearTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx),host=m=>ctx.window.host(m);
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);},J=x=>JSON.stringify(x),clear=()=>{sent.length=0;},last=()=>sent[sent.length-1]||{};
const eng=()=>root._a["data-engine"],E=(more)=>Object.assign({type:"engine",source:"city-amd-cta",tag:"city-1.3.1-4",warm:true,installed:true,city:true,suggest:"city-amd",
  xess:{engine:false,installed:false,ultrawide:false,size:1},vodka:{installed:true,tag:"v0.7.5",saves:false,prepared:null},larp_saves:true},more||{});
const BOG=(b)=>Object.assign({installed:false,tag:"",saves:false,prepared:null,amd:true},b||{});
const cards=()=>R(`SECS.find(s=>s.id==="eng").rows.filter(r=>r.ecard).map(r=>r.ecard)`),goEng=()=>R(`sec=SECS.findIndex(s=>s.id==="eng");zone="list";rcur=0;shown="";draw()`);
const cardEl=id=>R(`ROWEL.find(d=>d&&d.engine==="${id}")`);
for(const lang of ["fr","en","es"]){
  host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});root.classList.remove("ewipe");R('ETHEME=""');
  // Larp alone: one card, chosen, the theme its own at once (no movement at the start).
  host(E({vodka:{installed:false,tag:"",saves:false}}));R("draw()");
  ok(J(cards())===J(["larp","vodka"]),lang+" cards without VIctory Bogdy: "+J(cards()));
  ok(eng()==="larp"&&!root.classList.contains("ewipe"),lang+" Larp alone: its identity at once "+eng());
  ok(ids["echip-t"].textContent==="Larp"&&ids.echip.classList.contains("on"),lang+" the engine named at the top");
  ok(R(`SECS.find(s=>s.tab==="eng").id`)==="eng"&&R(`tabsShown()[1]`)==="eng",lang+" Moteurs is the second tab");
  // Both installed, asked at each start: no engine chosen, the neutral identity; choosing one on its card changes it, played.
  host(E());R("draw()");ok(eng()==="none",lang+" asked at each start: none "+eng());
  goEng();
  const cl=cardEl("vodka");ok(cl&&cl._a["data-engine"]==="vodka",lang+" the card wears its engine's identity");
  clear();R(`rcur=SECS[sec].rows.findIndex(r=>r.id==="ec:vodka");draw();nav("a")`);
  ok(R("S.display.engine_run")==="vodka"&&sent.some(m=>m.cmd==="save")&&sent.some(m=>m.cmd==="settings_engine"&&m.engine==="vodka"),lang+" A on a card chooses it "+J(sent.map(m=>m.cmd)));
  ok(eng()==="vodka"&&!root.classList.contains("ewipe")&&!R("EW"),lang+" the change, without the browser's transitions: at once "+eng());
  ok(cardEl("vodka").classList.contains("chosen")&&!cardEl("larp").classList.contains("chosen"),lang+" the chosen card marked");
  ok(ids["ew-now"].textContent==="VODKA"&&ids["ew-was"].textContent==="",lang+" the name behind the page");
  // Two rapid changes: the root ends on the last one.
  R(`engChoose("larp");engChoose("vodka");engChoose("larp")`);ok(eng()==="larp"&&ids["ew-now"].textContent==="LARP"&&ids["ew-was"].textContent==="VODKA",lang+" rapid changes end on the last: "+eng());
  R(`engChoose("vodka")`);R(`engChoose("larp")`);ok(eng()==="larp",lang+" two rapid switches end on Larp "+eng());
  // The update named on the card, vA → vB.
  host({type:"vodka_latest",tag:"v0.7.6",size:20217387});goEng();
  const f=cardEl("vodka")._f.map(x=>[x[1].textContent,x[2].textContent]);ok(f[0][1]==="v0.7.5 → v0.7.6"&&cardEl("vodka").classList.contains("up")&&cardEl("vodka")._m.textContent.startsWith(R(`T("xpUpdate")`)),lang+" update named "+J(f));
  host({type:"engine_latest",source:"city-amd-cta",tag:"city-1.3.1-4"});R("draw()");ok(!/→/.test(cardEl("larp")._f[0][2].textContent)&&!cardEl("larp").classList.contains("up")&&!cardEl("larp")._m.textContent.startsWith(R(`T("xpUpdate")`)),lang+" Larp up to date");
  host({type:"larp_warm_check",missing:0,of:20000});ok(cardEl("larp")._f[1][2].textContent===R(`T("xpShOk")`)&&cardEl("larp")._m.textContent===R(`T("xpReady")`),lang+" Larp's shaders ready");
  host({type:"larp_warm_check",missing:700,of:20000});ok(/700/.test(cardEl("larp")._f[1][2].textContent)&&cardEl("larp")._m.textContent===R(`T("xpPrep")`),lang+" Larp's shaders to prepare "+cardEl("larp")._f[1][2].textContent);
  // The pad (lot x-pages): from a card's header down to its one button, down again to what is common (the strip); up back to the cards.
  R(`rcur=SECS[sec].rows.findIndex(r=>r.id==="ec:vodka");zone="list";draw();nav("down")`);ok(R("SECS[sec].rows[rcur].id")==="em:vodka",lang+" down from Vodka's card: its button "+R("SECS[sec].rows[rcur].id"));
  R(`nav("down")`);ok(["ecmp","edetect"].includes(R("SECS[sec].rows[rcur].id")),lang+" down again: what is common "+R("SECS[sec].rows[rcur].id"));
  R(`nav("up")`);ok(R("SECS[sec].rows[rcur].id")==="em:vodka",lang+" up from the strip: back to the card left "+R("SECS[sec].rows[rcur].id"));
  R(`nav("up");nav("up");nav("up");nav("up");nav("up")`);ok(R("zone")==="tabs"||!!R("SECS[sec].rows[rcur].ecard"),lang+" up: the cards then the tabs");
  // VIctory Bogdy named by the host: a third card; before its install, where it already is asked first (lot m-detect).
  host(E({bogdy:BOG()}));ok(J(cards())===J(["larp","vodka","bogdy"])&&R("BCHK"),lang+" a third card "+J(cards()));
  host({type:"bogdy_latest",tag:"v3.0.1",size:104857600});goEng();
  ok(cardEl("bogdy")._a["data-engine"]==="bogdy"&&cardEl("bogdy").classList.contains("off"),lang+" Bogdy's card, not installed");
  // Already on this PC: the card looks for it, then offers it with the download and the file dialog; taken by the one import.
  clear();R(`rcur=SECS[sec].rows.findIndex(r=>r.id==="ec:bogdy");draw();nav("a")`);ok(last().cmd==="detect"&&last().engine==="bogdy"&&!sent.some(m=>/^bogdy_/.test(m.cmd)),lang+" the card looks first "+J(last()));
  host({type:"detected",engine:"bogdy",capped:false,finds:[{engine:"bogdy",folder:"D:\\x\\v3.0.0",short:"D:\\x\\v3.0.0",version:"v3.0.0",saves:true,settings:true,keys:false,cache:0,same:false,from:"theirs"}]});
  ok(R("SETUP&&DET.show")&&R("SUI.map(x=>x.id).join()")==="imp:0,dl,pick,later"&&/VIctory Bogdy/.test(ids["su-title"].textContent),lang+" its place offered "+R("SUI.map(x=>x.id).join()")+" "+ids["su-title"].textContent);
  clear();R(`nav("a")`);ok(last().cmd==="engine_import"&&last().engine==="bogdy"&&last().from==="D:\\x\\v3.0.0"&&last().saves===""&&!R("SETUP"),lang+" taken "+J(last()));
  host({type:"engine_import_step",engine:"bogdy",step:"saves"});ok(ids.status.textContent===R(`T("dtSt_saves")`),lang+" its steps told");
  host({type:"engine_imported",engine:"bogdy",tag:"v3.0.0",brought:["saves","settings"],kept:null});
  ok(ids.status.textContent.includes("v3.0.0")&&!R("ATT")&&sent.some(m=>m.cmd==="saves")&&sent.some(m=>m.cmd==="bogdy_check"),lang+" in place "+ids.status.textContent);
  // Nothing found: its download, asked first then sent (its release told again after the check the import asked).
  host({type:"bogdy_latest",tag:"v3.0.1",size:104857600});
  clear();R(`SECS.find(s=>s.id==="eng").rows.find(r=>r.id==="bginst").act()`);ok(last().cmd==="detect"&&last().engine==="bogdy",lang+" its line looks first");
  host({type:"detected",engine:"bogdy",capped:false,finds:[]});ok(R("!!ASK")&&!R("DET.show"),lang+" nothing found: asked");R(`askEnd(true)`);
  ok(R("!!ASK")&&/v3\.0\.1/.test(ids["a-text"].textContent)&&!sent.some(m=>m.cmd==="bogdy_install"),lang+" install asked first "+ids["a-text"].textContent);
  R(`askNav("left");askNav("a")`);ok(last().cmd==="bogdy_install",lang+" install sent "+J(last()));
  host({type:"bogdy_step",step:"download",percent:0});ok(cardEl("bogdy")._m.textContent===R(`T("engDl")`),lang+" its step on the card");
  host({type:"bogdy_step",step:"download",percent:42});ok(cardEl("bogdy")._m.textContent===R(`T("engDl")`)+" 42 %",lang+" how far its download is "+cardEl("bogdy")._m.textContent);
  host({type:"bogdy_step",step:"unpack",percent:0});ok(cardEl("bogdy")._m.textContent===R(`T("engUnpack")`),lang+" no figure past the download");
  host({type:"bogdy_done",tag:"v3.0.1"});
  ok(!R(`SECS.find(s=>s.id==="eng").rows.some(r=>r.id==="bgimp")`),lang+" no import line of its own");
  host({type:"bogdy_done",tag:"v3.0.0"});
  // Its options go to the six groups by task (lot x-regl: the picture preset and the frame rate in Image et fluidité, the FPS mode and
  // the host's ray tracing in Monde et détails, the intro in Jeu, the pad in Commandes); its own ones have French text; a change is sent.
  {const it=(key,section,values)=>({key,section,label:"L "+key,about:"A",values:["default",...values],value:"default",when:"now",only:""});
    host({type:"larp_settings",engine:"bogdy",items:[it("picture_mode","picture",["series-x"]),it("fps_mode","perf",["on"]),it("skip_intro","game",["on"]),it("host_ray_tracing","rt",["off"]),it("pad_a","controller",["B"]),it("frame_rate","perf",["60"])]});
    const where=k=>R(`sections().filter(s=>s.rows.some(r=>r.id==="${k}")).map(s=>s.id).join()`);
    ok(where("picture_mode")==="perf"&&where("fps_mode")==="rt"&&where("frame_rate")==="perf"&&where("skip_intro")==="game"&&where("host_ray_tracing")==="rt"&&where("pad_a")==="kb",lang+" its options ranged "+["picture_mode","fps_mode","skip_intro","host_ray_tracing","pad_a"].map(where));
    const lab=R(`sections().find(s=>s.id==="rt").rows.find(r=>r.id==="fps_mode").label`);ok(lang==="fr"?lab==="Mode FPS":lang==="es"?lab===R("LES.fps_mode[0]"):lab==="L fps_mode",lang+" label "+lab);  // lot x-fin: Spanish for the engines' own options
    clear();R(`sections().find(s=>s.id==="rt").rows.find(r=>r.id==="fps_mode").set("on")`);ok(last().cmd==="larp_set"&&last().key==="fps_mode"&&last().value==="on",lang+" change sent "+J(last()));
    host({type:"larp_settings",engine:"larp",items:[]});}
  // Installed beside the others: the Saves page has its card and every way between the three, asked first.
  host(E({bogdy:BOG({installed:true,tag:"v3.0.0",saves:true})}));{const rows=R(`sections().find(s=>s.id==="saves").rows.map(r=>r.id)`),sv=i=>`sections().find(s=>s.id==="saves").rows.find(r=>r.id==="${i}")`;
    if(R("svEngs().length")===3){ok(["trf_from","trf_to","trf_go"].every(i=>rows.includes(i))&&!rows.some(i=>/^trf(lv|vl|_larp_)/.test(i)),lang+" three engines: a transfer picked "+J(rows));
      R(`${sv("trf_from")}.set("bogdy");${sv("trf_to")}.set("larp")`);clear();R(`${sv("trf_go")}.act();askNav("left");askNav("a")`);ok(last().cmd==="save_transfer"&&last().from==="bogdy"&&last().to==="larp"&&!last().also.length,lang+" transfer sent "+J(last()));
      R(`${sv("trf_to")}.set("all")`);clear();R(`${sv("trf_go")}.act()`);ok(/Larp/.test(ids["a-text"].textContent)&&/Vodka/.test(ids["a-text"].textContent),lang+" both named "+ids["a-text"].textContent);R(`askNav("left");askNav("a")`);
      ok(last().cmd==="save_transfer"&&last().from==="bogdy"&&[last().to,...last().also].sort().join()==="larp,vodka",lang+" into both others "+J(last()));
      R(`${sv("trf_from")}.set("larp")`);ok(R(`${sv("trf_to")}.opts().map(o=>o[0]).join()`)==="vodka,bogdy,all",lang+" the source is never a destination");}}
  // Installed: three engines, asked at each start: Play sends to Moteurs; chosen, it starts with "bogdy"; its warm-up and removal.
  host(E({bogdy:BOG({installed:true,tag:"v3.0.0",amd:false})}));R(`S.display.engine_run=""`);R(`sec=0;rcur=0;zone="list";rebuild()`);
  clear();R("play()");ok(!sent.some(m=>m.cmd==="launch")&&R("SECS[sec].id")==="eng",lang+" three engines, asked: to Moteurs "+R("SECS[sec].id"));
  goEng();ok(cardEl("bogdy")._warn.textContent===R(`T("eNotAmd")`),lang+" not an AMD card: said");
  R(`engChoose("bogdy")`);ok(eng()==="bogdy"&&ids["echip-t"].textContent==="VIctory Bogdy",lang+" Bogdy chosen: its identity");
  // Named on Jouer's plate (lot x-struct: the plate took the place of the selector under Play), its place among those installed beside it.
  R(`sec=0;rcur=0;zone="list";shown="";draw()`);ok(ids["xp-n"].textContent==="VIctory Bogdy"&&ids["xp-c"].textContent===R(`T("xsOneOf",3,3)`),lang+" named on the plate: "+ids["xp-n"].textContent+" "+ids["xp-c"].textContent);
  clear();R("play()");ok(last().cmd==="launch"&&last().engine==="",lang+" starts (the host reads engine_run) "+J(last()));host({type:"finished",code:0,seconds:1});host({type:"idle"});R("RUN=false");
  clear();R(`SECS.find(s=>s.id==="eng").rows.find(r=>r.id==="bgwarm").act()`);ok(last().cmd==="bogdy_warm"&&R("WARMING&&BWARM"),lang+" its warm-up");
  host({type:"bogdy_warm_progress",done:5,of:10});ok(R(`SECS[0].rows[0].head()[1]`).includes("5"),lang+" its count on the home screen");
  clear();R(`SECS[0].rows.find(r=>r.id==="wstop").act()`);ok(last().cmd==="vodka_warm_stop",lang+" stopped "+J(last()));
  host({type:"bogdy_warm_done",code:0,stopped:true});ok(!R("WARMING")&&!R("BWARM"),lang+" warm-up over");
  clear();R(`SECS.find(s=>s.id==="eng").rows.find(r=>r.id==="bgrm").act();askNav("left");askNav("a");askNav("a")`);ok(last().cmd==="bogdy_remove"&&last().keep_saves===true,lang+" removal asked, saves kept "+J(last()));
  host({type:"bogdy_removed",kept:true});ok(!R("BRMB"),lang+" removed");
  // An engine the page has no identity for: its card from `others`, the neutral identity when chosen.
  host(E({others:[{id:"zz",name:"Zed Engine",installed:true,tag:"1.0"},{id:"BAD ID"}]}));ok(J(cards())===J(["larp","vodka","zz"]),lang+" others "+J(cards()));
  R(`engChoose("zz")`);ok(eng()==="other"&&ids["ew-now"].textContent==="ENGINE",lang+" unknown engine: neutral identity "+eng());
  host(E());R("draw()");ok(eng()==="none",lang+" gone: none");
  R(`S.display.engine_run="larp"`);R("draw()");}
// Fewer animations: the attribute changes, nothing plays.
R(`S.display.dash_motion="none";motionApply()`);root.classList.remove("ewipe");R(`engChoose("vodka")`);
ok(eng()==="vodka"&&!root.classList.contains("ewipe")&&!R("EW"),"no animations: at once");
// The styles: an identity block per known engine, and the theme mapping on the root.
const html=fs.readFileSync(__dirname+"/../ui/dash.html","utf8");
for(const e of ["larp","vodka","bogdy","other"])ok(html.includes(`[data-engine="${e}"]{--e-night:`),"identity block "+e);
ok(/@property --flamingo\{syntax:"<color>"/.test(html)&&/html\[data-motion="reduced"\] \.emotif\.go/.test(html),"registered colours and fewer animations");
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
