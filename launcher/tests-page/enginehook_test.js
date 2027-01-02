// EngineHook, the fifth engine: its card and green identity, looked for on this PC before anything (it has no download of
// its own yet), its import, another version taken, its removal with its saves asked, what a run's end says, its errors said
// in the page's language.
const vm=require("vm"),fs=require("fs"),path=require("path");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8"),html=fs.readFileSync(path.join(__dirname,"..","ui","dash.html"),"utf8");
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
const eng=()=>root._a["data-engine"],E=(more)=>Object.assign({type:"engine",source:"city-amd-cta",tag:"city-1.4",warm:true,installed:true,city:true,suggest:"city-amd",
  xess:{engine:false,installed:false,ultrawide:false,size:1},vodka:{installed:false,tag:"",saves:false,prepared:null},larp_saves:true},more||{});
const HOOK=(m)=>Object.assign({installed:false,tag:"",variant:"",saves:false,cache:null},m||{});
const cards=()=>R(`SECS.find(s=>s.id==="eng").rows.filter(r=>r.ecard).map(r=>r.ecard)`),goEng=()=>R(`sec=SECS.findIndex(s=>s.id==="eng");zone="list";rcur=0;shown="";draw()`);
const cardEl=id=>R(`ROWEL.find(d=>d&&d.engine==="${id}")`),erow=id=>`SECS.find(s=>s.id==="eng").rows.find(r=>r.id==="${id}")`;
// The French messages of its Rust file, each said in English and Spanish.
const src=fs.readFileSync(path.join(process.argv[2]||path.join(__dirname,"..","src"),"enginehook.rs"),"utf8").split("#[cfg(test)]")[0];
const FR=[...src.matchAll(/(?:Err\(|ok_or\(|ok_or_else\(\|\| |map_err\(\|e\| |= \|e: std::io::Error\| )(?:format!\()?"((?:[^"\\]|\\.)*)"/g)].map(m=>m[1].replace(/\\\\/g,"\\")).filter(s=>/[a-zà-ü]{4}/i.test(s)&&!/^\{\}/.test(s));
ok(FR.length>=6,"its messages read from its file "+FR.length);
for(const lang of ["fr","en","es"]){
  host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});root.classList.remove("ewipe");R('ETHEME="";HRMB=false');
  // Not named by the host: no card. Named: a card after the others, not installed, in its identity.
  host(E());ok(!cards().includes("enginehook"),lang+" no card unless the host names it");
  host(E({enginehook:HOOK()}));goEng();
  ok(J(cards())===J(["larp","vodka","enginehook"]),lang+" its card "+J(cards()));
  ok(cardEl("enginehook")._a["data-engine"]==="enginehook"&&cardEl("enginehook").classList.contains("off"),lang+" its card in its identity, not installed");
  ok(R(`engAbout("enginehook")`)===R(`T("hookAbout")`)&&["eWhoHook","xpS_enginehook1","xpS_enginehook2","xpH_enginehook","hTake","hRmAsk"].every(k=>R(`T("${k}")`)!==k),lang+" its texts");
  ok(!R(`SECS.find(s=>s.id==="eng").rows.some(r=>r.id==="ehrm"||r.id==="ehtake")`),lang+" no removal line while it is not there");
  // Its card looks on this PC first, and nothing is downloaded: found, it is offered; nowhere, its folder is asked.
  clear();R(`rcur=SECS[sec].rows.findIndex(r=>r.id==="ec:enginehook");draw();nav("a")`);ok(last().cmd==="detect"&&last().engine==="enginehook",lang+" the card looks first "+J(last()));
  const F=(folder,version,saves)=>({engine:"enginehook",folder,short:folder,version,saves,settings:true,keys:true,cache:5,same:false,from:"common"});
  host({type:"detected",engine:"enginehook",capped:false,finds:[F("C:\\Users\\x\\Desktop\\enginehook-3.3-amd","3.3.0",true)]});
  ok(R("SUI.map(x=>x.id).join()")==="imp:0,dl,pick,later"&&ids["su-title"].textContent===R(`T("dtWantT","EngineHook")`),lang+" its place offered, a download beside "+R("SUI.map(x=>x.id).join()"));
  clear();R(`nav("a")`);ok(last().cmd==="engine_import"&&last().engine==="enginehook"&&last().from==="C:\\Users\\x\\Desktop\\enginehook-3.3-amd"&&last().saves===""&&R("ATT"),lang+" taken "+J(last()));
  clear();host({type:"engine_imported",engine:"enginehook",tag:"3.3.0",brought:["saves","settings","controls","cache"],kept:null});
  ok(!R("ATT")&&ids.status.textContent.startsWith(R(`T("dtDone","EngineHook","3.3.0")`)),lang+" imported, said "+ids.status.textContent);
  clear();R(`engWant("enginehook",null)`);host({type:"detected",engine:"enginehook",capped:false,finds:[]});
  ok(R("!!ASK")&&ids["a-text"].textContent===R(`T("dtNoneNoDl","EngineHook")`),lang+" found nowhere, no download given: its folder asked "+ids["a-text"].textContent);
  clear();R(`askNav("left");askNav("a")`);ok(last().cmd==="engine_import"&&last().from==="pick"&&last().engine==="enginehook",lang+" the folder shown by hand "+J(last()));host({type:"engine_imported",engine:"enginehook",cancelled:true});
  // Installed: its version, its variant and where its cache is on its card; its actions.
  host(E({enginehook:HOOK({installed:true,tag:"3.3.0",variant:"amd",saves:true,cache:{path:"F:\\VI",size:173946175488}})}));goEng();
  const c=cardEl("enginehook");
  ok(c._f[0][2].textContent==="3.3.0"&&!c.classList.contains("off")&&!c.classList.contains("up"),lang+" installed, its version "+c._f[0][2].textContent);
  ok(c._var.textContent.includes("AMD")&&c._var.textContent.includes("F:\\VI")&&/162/.test(c._var.textContent),lang+" its variant and its cache "+c._var.textContent);
  ok(c._hintt.textContent===R(`T("xpH_enginehook")`),lang+" its hint");
  ok(J(R(`xsEngItems("enginehook").map(x=>[x.id,!!x.bad])`))===J([["ehinst",false],["enews:enginehook",false],["ehwarm",false],["ehbench",false],["ehruns",false],["ehtake",false],["edetect",false],["engbeta",false],["ehrm",true]])||J(R(`xsEngItems("enginehook").map(x=>x.id)`).filter(x=>/^eh/.test(x)))===J(["ehinst","ehwarm","ehbench","ehtake","ehrm"]),lang+" its actions "+J(R(`xsEngItems("enginehook").map(x=>[x.id,!!x.bad])`)));
  // Its own benchmark: asked first, started as a game with its route, its result shown as written (or said missing).
  sent.length=0;R(`hBenchGo()`);ok(!sent.length&&R("!!ASK"),lang+" the benchmark asked first");R(`askNav("left");askNav("a")`);
  ok(sent.some(m=>m.cmd==="launch"&&m.engine==="enginehook"&&m.route===true),lang+" the benchmark started "+J(sent));
  host({type:"finished",entry:null,code:0,asked:false,seconds:90,engine:"enginehook",route:{file:"C:\\g\\r.txt",text:"EngineHook benchmark, route 1"}});
  ok(R("!!ASK")&&/route 1/.test(R(`$("a-text").textContent||$("a-x").textContent||""`)+R(`JSON.stringify(ASK)`)),lang+" its result shown");R(`askEnd(false)`);
  host({type:"idle"});
  ok(R(`xsEngItems("enginehook").find(x=>x.id==="ehrm").bad`)===true,lang+" its removal apart");
  // Chosen: the page wears its green identity, and Play starts with it.
  R(`engChoose("enginehook")`);ok(eng()==="enginehook"&&ids["echip-t"].textContent==="EngineHook"&&ids["ew-now"].textContent==="HOOK",lang+" chosen: its identity "+eng()+" "+ids["ew-now"].textContent);
  clear();R(`play("enginehook")`);ok(sent.some(m=>m.cmd==="launch"&&m.engine==="enginehook"),lang+" Play starts it "+J(sent.map(m=>m.cmd)));
  host({type:"running",exe:"enginehook.exe",variant:"EngineHook",keys:["F1","F2","F4"],started:"2026-12-31T12:00:00+01:00"});
  host({type:"finished",entry:null,code:0,asked:false,seconds:510,played:600,log:"x.log",summary:null,why:null,engine:"enginehook",frames:{count:40712,mean_ms:12.2}});
  ok(ids.status.textContent===R(`T("hRun",82)`),lang+" its run's mean said "+ids.status.textContent);
  host({type:"running",exe:"enginehook.exe",variant:"EngineHook",keys:["F1","F2","F4"],started:"2026-12-31T12:00:00+01:00"});
  host({type:"finished",entry:null,code:3,asked:false,seconds:20,played:620,log:"x.log",summary:null,why:{kind:"unknown",detail:"",code:3},engine:"enginehook",frames:null});
  ok(!ids.status.textContent.includes("82")&&/3/.test(ids.status.textContent),lang+" a run that failed says its code "+ids.status.textContent);R("if(typeof sumHide==='function')sumHide();ASK=null");
  // Another version, the same way; its removal, the saves asked since it holds some.
  goEng();clear();R(`${erow("ehtake")}.act()`);ok(last().cmd==="detect"&&last().engine==="enginehook",lang+" another version looked for "+J(last()));host({type:"detected",engine:"enginehook",capped:false,finds:[]});R("ASK=null");
  clear();R(`${erow("ehrm")}.act()`);ok(R("!!ASK")&&ids["a-text"].textContent===R(`T("hRmAsk")`)&&!sent.length,lang+" removal asked first");
  R(`askNav("left");askNav("a")`);ok(R("!!ASK")&&ids["a-text"].textContent===R(`T("hKeepX")`)&&!sent.length,lang+" its saves asked "+ids["a-text"].textContent);
  R(`askNav("left");askNav("a")`);ok(last().cmd==="enginehook_remove"&&last().keep_saves===true&&R("HRMB&&engBusy()"),lang+" removal sent, saves kept "+J(last()));
  host({type:"enginehook_removed",error:null,kept:"enginehook\\data\\saves"});ok(!R("HRMB")&&ids.status.textContent===R(`T("hRmDoneKept")`),lang+" removed, said "+ids.status.textContent);
  // Without saves: one question.
  host(E({enginehook:HOOK({installed:true,tag:"3.3.0",variant:"standard"})}));goEng();ok(cardEl("enginehook")._var.textContent===R(`T("hVar","standard")`),lang+" its variant alone");
  clear();R(`${erow("ehrm")}.act();askNav("left");askNav("a")`);ok(last().cmd==="enginehook_remove"&&last().keep_saves===false&&!R("ASK"),lang+" removal without the saves' question "+J(last()));
  host({type:"enginehook_removed",error:"EngineHook non retiré, ferme ce qui utilise ses fichiers : x"});ok(!R("HRMB")&&(lang==="fr"||!ids.status.textContent.startsWith("EngineHook non")),lang+" its failure said "+ids.status.textContent);
  host(E());
  if(lang!=="fr")for(const m of FR){const lit=m.replace(/\{[^}]*\}/g,"X");ok(R(`said(${J(lit)})`)!==lit,lang+" not said: "+lit);}
}
ok(/\[data-engine="enginehook"\]\{--e-night:/.test(html)&&/\/\* lot enginehook \*\//.test(html),"identity block enginehook");
ok(R(`ETHEMES.includes("enginehook")&&EACTS.enginehook.length===8&&DETE.includes("enginehook")&&vname("enginehook")==="EngineHook"`),"in the engine lists");
// Its options in Réglages: its own texts and value words, each placed in a group, the launcher's lines that are other engines' left out;
// a change posted as any engine's option. Its keys in Touches: its own actions by family, a key moved within one place only.
const ITEMS=[{key:"internal_resolution",section:"picture",label:"Internal resolution",about:"",values:["1080p","1440p","2160p","2880p"],value:"1440p",when:"reset"},
  {key:"upscaler",section:"picture",label:"Upscaler",about:"",values:["native","rockstar","fsr"],value:"fsr",when:"reset"},
  {key:"render_scale",section:"picture",label:"Render scale",about:"",values:["100","77","67","59","50"],value:"50",when:"reset"},
  {key:"language",section:"picture",label:"Language",about:"",values:["auto","en","fr"],value:"fr",when:"start"},
  {key:"effect_vignette",section:"picture",label:"Effect vignette",about:"Darker corners all the time",values:["off","on"],value:"off",when:"start"},
  {key:"title.lighting",section:"picture",label:"Lighting",about:"",values:["default","low","medium","high","ultra"],value:"default",when:"now"},
  {key:"title.mip_bias",section:"untested",label:"Mip bias",about:"",values:["default","-1.5","-1"],value:"-1",when:"start"},
  {key:"fix_mixer_lock",section:"untested",label:"Fix mixer lock",about:"The sound mixer gives its lock back",values:["off","on"],value:"on",when:"start"},
  {key:"fix_new_one",section:"untested",label:"Fix new one",about:"A fix this page has no text for",values:["off","on"],value:"on",when:"start"}];
const KEYS=[["MoveUp","all",["W"]],["Jump","all",["Space"]],["Handbrake","drive",["Space"]],["Shoulder","foot",["X"]],["Duck","ride",["X"]],["RadioNext","ride",["0xBE"]],["RB","all",["Q","Mouse5"]],["SwitchToJason","choose",["Q","Mouse4"]],["Reel","fish",["Space"]]];
for(const lang of ["fr","en","es"]){
  host({type:"init",settings:{console:"series-x",display:{lang,engine_run:"enginehook"},overrides:{}},root:"C:\\g",running:false});
  host(E({enginehook:HOOK({installed:true,tag:"3.3.0",variant:"amd"})}));clear();
  host({type:"larp_settings",engine:"enginehook",items:JSON.parse(J(ITEMS)),queued:{},live:false,sharing:["larp"],shared:{}});
  const row=id=>`SECS.filter(s=>s.tab==="set").map(s=>s.rows.find(r=>r.id===${J(id)})).find(Boolean)`,grp=id=>R(`(SECS.find(s=>s.tab==="set"&&s.id!=="xrfind"&&s.rows.some(r=>r.id===${J(id)}))||{}).id`),txt=x=>R(`(r=>typeof r==="function"?r():r)(${x})`);
  ok(R("SENG")==="enginehook","its options are the ones shown");
  // Its texts are asked of the launcher once, the program's own words shown until they come.
  if(lang==="fr"){ok(sent.some(m=>m.cmd==="enginehook_texts"),"its texts asked for");ok(txt(row("internal_resolution")+".label")==="Internal resolution"&&R(row("title.lighting")+".val()")===R(`lv("default")`),"the program's words before they come");
    host({type:"enginehook_texts",data:JSON.parse(fs.readFileSync(path.join(__dirname,"..","ui","enginehook-texts.json"),"utf8"))});}
  else ok(!sent.some(m=>m.cmd==="enginehook_texts"),lang+" asked once only");
  ok(grp("internal_resolution")==="perf"&&grp("render_scale")==="perf"&&grp("language")==="game"&&grp("effect_vignette")==="image"&&grp("title.lighting")==="rt"&&grp("title.mip_bias")==="rt"&&grp("fix_mixer_lock")==="game"&&grp("fix_new_one")==="game",
    lang+" each option in its group "+["internal_resolution","render_scale","language","effect_vignette","title.lighting","title.mip_bias","fix_mixer_lock","fix_new_one"].map(grp));
  ok(R(`!${row("title.lighting")}.fine&&${row("title.mip_bias")}.fine==="rt"&&${row("fix_mixer_lock")}.fine==="game"`),lang+" the rare ones folded");
  ok(!R(`SECS.some(s=>s.tab==="set"&&s.rows.some(r=>["console","ovl","intro"].includes(r.id)))`),lang+" the other engines' launcher lines left out");
  const want={fr:["Résolution du jeu","Valeur du jeu","Aucune","50 %","Français","Coins sombres","Blocage du son"],en:["Game resolution","The game's value","None","50 %","Français","Vignette","Sound mixer lock"],es:["Resolución del juego","Valor del juego","Ninguno","50 %","Français","Viñeta","Bloqueo del sonido"]}[lang];
  const got=[txt(row("internal_resolution")+".label"),R(row("title.lighting")+".val()"),R(row("upscaler")+".opts()[0][1]"),R(row("render_scale")+".val()"),R(row("language")+".val()"),txt(row("effect_vignette")+".label"),txt(row("fix_mixer_lock")+".label")];
  ok(J(got)===J(want),lang+" its texts and value words "+J(got));
  ok(txt(row("fix_new_one")+".about")==="A fix this page has no text for"&&txt(row("fix_new_one")+".label")==="Fix new one",lang+" an option without a text keeps the program's own");
  ok(lang==="fr"?/verrou/.test(txt(row("fix_mixer_lock")+".about")):lang==="en"?txt(row("fix_mixer_lock")+".about")==="The sound mixer gives its lock back":/cerrojo/.test(txt(row("fix_mixer_lock")+".about")),lang+" a fix's help "+txt(row("fix_mixer_lock")+".about"));
  clear();R(row("title.lighting")+`.set("high")`);ok(last().cmd==="larp_set"&&last().key==="title.lighting"&&last().value==="high",lang+" a change posted "+J(last()));
  // Another engine's options afterwards: nothing of its placement stays.
  host({type:"larp_settings",engine:"larp",items:[{key:"render_scale",section:"untested",label:"x",about:"",values:["default","1"],value:"default",when:""}],queued:{},live:false,sharing:["larp"],shared:{}});
  ok(R(`!XRAT["render_scale"]&&!XRAT["title.lighting"]&&!XRDEP["render_scale"]&&!!XRAT["resolution"]`),lang+" its placement gone with another engine's options");
  host({type:"larp_settings",engine:"enginehook",items:JSON.parse(J(ITEMS)),queued:{},live:false,sharing:["larp"],shared:{}});
  // Keys.
  host({type:"larp_bindings",data:{items:KEYS.map(([control,note,keys])=>({control,note,keys})),file:true,problem:"11 : Jump = F7",model:"hook"},done:false,both:false,alone:false,reset:false,error:null,engine:"enginehook"});
  const kb=id=>`SECS.find(s=>s.id==="kb").rows.find(r=>r.id===${J(id)})`;
  ok(R("kbHook()&&kbCity()")&&R(`!!${kb("kb_Handbrake")}&&!${kb("kcdrive")}&&!${kb("kcprofile")}`),lang+" its actions listed, LarpCity's own lines left out");
  const lab={fr:["Frein à main","Passer à Jason","Pêche"],en:["Handbrake","Switch to Jason","Fishing"],es:["Freno de mano","Cambiar a Jason","Pesca"]}[lang];
  ok(txt(kb("kb_Handbrake")+".label")===lab[0]&&txt(kb("kb_SwitchToJason")+".label")===lab[1]&&R(`T(${kb("kb_Reel")}.grp)`)===lab[2],lang+" its actions' names "+txt(kb("kb_Handbrake")+".label")+" / "+R(`T(${kb("kb_Reel")}.grp||"")`));
  ok(txt(kb("kb_Handbrake")+".about").includes(R(`T("kcCtx_drive")`))&&txt(kb("kb_Jump")+".about").includes(R(`T("kcCtx_all")`)),lang+" where an action acts is said");
  ok(R(`kmeet("Shoulder","Duck")`)===false&&R(`kmeet("Jump","Handbrake")`)===false&&R(`kmeet("Duck","RadioNext")`)===true,lang+" two actions meet in the same place only");
  ok(R(`kpl("M")&&kpl("W")&&!kpl("5")&&kres("0x7A")&&kres("0x75")&&!kres("0x74")&&!kres("1")`),lang+" all letters by place, its own keys kept");
  ok(txt(kb("kbbad")+".label")===R(`T("hkProblem")`)&&/11/.test(txt(kb("kbbad")+".about")),lang+" a refused line said in its words");
  clear();R(kb("kbreset")+`.act();askNav("left");askNav("a")`);ok(last().cmd==="larp_bind_reset"&&last().engine==="enginehook",lang+" its defaults asked back "+J(last()));
  host({type:"larp_bindings",data:{items:[],file:true,problem:null,model:"hook"},done:true,both:false,alone:false,reset:true,error:null,engine:"enginehook"});
  ok(ids.status.textContent===R(`T("hkResetDone")`),lang+" said "+ids.status.textContent);
  host({type:"larp_bindings",data:{items:[],file:false,problem:null},done:false,both:false,alone:false,reset:false,error:null});
  host({type:"larp_settings",engine:"larp",items:[],queued:{},live:false,sharing:[],shared:{}});host(E());
}
// Lot 3. Its release asked once it is named; installed and behind, an update offered on its card and its line, asked before anything,
// its steps said, its end said; not installed, its download offered beside its place on this PC. Its saves among the others', its sizes in Stockage.
for(const lang of ["fr","en","es"]){
  host({type:"init",settings:{console:"series-x",display:{lang},overrides:{}},root:"C:\\g",running:false});R('HCHK=false;HLATEST=null;HST=""');clear();
  host(E({enginehook:HOOK({installed:true,tag:"3.3.0",variant:"amd",saves:true}),vodka:{installed:true,tag:"v0.8.1",saves:true,prepared:null}}));
  ok(sent.filter(m=>m.cmd==="enginehook_check").length===1,lang+" its release asked once");
  const card=()=>R(`engList().find(e=>e.id==="enginehook")`);
  ok(card().checking&&!card().isNew,lang+" checking first");
  host({type:"enginehook_latest",newer:false,tag:"3.3",variant:"amd",size:49425044});goEng();
  ok(!card().isNew&&!card().checking&&R(erow("ehinst")+".val()")===R(`T("eUpToDate")`),lang+" 3.3 is 3.3.0: up to date "+R(erow("ehinst")+".val()"));
  clear();R(erow("ehinst")+".act()");ok(!R("!!ASK")&&!sent.some(m=>m.cmd==="enginehook_install"),lang+" nothing to install when up to date");
  host({type:"enginehook_latest",newer:true,tag:"3.4",variant:"amd",size:52428800});
  ok(card().isNew&&card().latest==="3.4"&&R(erow("ehinst")+".val()")==="3.3.0 → 3.4"&&!!R(`xpUpdSize("enginehook")`),lang+" an update offered "+R(erow("ehinst")+".val()"));
  clear();R(erow("ehinst")+".act()");ok(R("!!ASK")&&ids["a-text"].textContent===R(`T("askHook","3.4","AMD",50)`)&&!sent.some(m=>m.cmd==="enginehook_install"),lang+" asked first "+ids["a-text"].textContent);
  R(`askNav("left");askNav("a")`);ok(last().cmd==="enginehook_install"&&R("HST")==="engDl"&&R("engBusy()"),lang+" started "+J(last()));
  host({type:"enginehook_step",step:"download",percent:42});ok(card().busy===R(`T("engDl")`)+" 42 %",lang+" its download said "+card().busy);
  host({type:"enginehook_step",step:"install",percent:0});ok(card().busy===R(`T("engInst")`),lang+" its install said");
  clear();host({type:"enginehook_done",tag:"3.4.0"});
  ok(!R("HST")&&!R("engBusy()")&&ids.status.textContent===R(`T("hDone","3.4.0")`)&&["enginehook_check","saves","storage","larp_bindings"].every(c=>sent.some(m=>m.cmd===c)),lang+" done, said "+ids.status.textContent);
  host({type:"enginehook_latest",newer:true,tag:"3.4",variant:"nvidia",size:52428800});R(erow("ehinst")+".act()");
  ok(ids["a-text"].textContent.includes(R(`T("askHookExp")`))&&ids["a-text"].textContent.includes("NVIDIA"),lang+" an experimental variant said so");R(`askNav("b")`);
  R(erow("ehinst")+".act();askNav('left');askNav('a')");host({type:"enginehook_done",error:"Archive illisible."});ok(!R("HST")&&ids.status.textContent===R(`said("Archive illisible.")`),lang+" a failure said "+ids.status.textContent);
  host({type:"enginehook_latest",newer:true,tag:"3.4",variant:"amd",size:52428800});R(erow("ehinst")+".act();askNav('left');askNav('a')");host({type:"error",message:"Le jeu tourne déjà."});ok(!R("HST"),lang+" an error ends the step");
  // Its saves among the others'.
  ok(R(`svEngs().includes("enginehook")&&svHeld("enginehook")`),lang+" its saves among the others'");
  host({type:"saves",there:true,current:{containers:[],size:0,modified:0,print:""},backups:[],engines:{larp:{there:true,held:false,current:{size:0}},vodka:{there:true,held:true,modified:5,size:9},enginehook:{there:true,held:true,modified:9,size:9}}});
  clear();R(`xpCopyFrom("enginehook")`);ok(R(`XS&&XS.items.some(i=>i.id==="xp_to:vodka")`),lang+" its saves offered to another engine");
  R(`xsClose(true);xpCopyAsk("vodka",["enginehook"]);askNav("left");askNav("a")`);ok(last().cmd==="save_transfer"&&last().from==="vodka"&&last().to==="enginehook",lang+" another engine's saves put in its place "+J(last()));
  // Its sizes.
  host({type:"storage",engine:10,vodka:20,bogdy:null,bogdy_cache:null,mandy:null,mandy_cache:null,enginehook:93000000,enginehook_cache:{path:"F:\\VI",size:173307007293},free:1,
    items:[{id:"enginehook\\data\\logs",kind:"logs",state:"other",size:600000,engine:"enginehook"},{id:"enginehook\\bin_avant_maj",kind:"engine",state:"old",size:93000000,engine:"enginehook"}]});
  const st=R(`stRows().filter(r=>r.whose==="enginehook").map(r=>[r.id,!!r.info,r.grp||""])`);
  ok(J(st)===J([["st_enginehook",true,"hookHead"],["st:enginehook\\data\\logs",false,""],["st:enginehook\\bin_avant_maj",false,""],["st_enginehook_cache",true,""]]),lang+" its lines in Stockage "+J(st));
  ok(R(`stRows().find(r=>r.id==="st_enginehook").val()`).startsWith("EngineHook 3.3.0 · ")&&R(`stRows().find(r=>r.id==="st_enginehook_cache").about`).includes("F:\\VI")&&R(`T("hookHead")`)==="EngineHook",lang+" its engine and its cache said");
  ok(R(`xpStCats().find(c=>c[0]==="eng")[2]`)===10+20+93000000&&R(`xpStCats().find(c=>c[0]==="cache")[2]`)===173307007293,lang+" counted in the bar");
  // Not installed: a download beside its place on this PC; found nowhere, the download or its folder.
  host(E({enginehook:HOOK()}));host({type:"enginehook_latest",newer:true,tag:"3.4",variant:"amd",size:52428800});goEng();
  ok(!card().isNew&&card().latest==="3.4"&&!R(`SECS.find(s=>s.id==="eng").rows.some(r=>r.id==="ehinst")`),lang+" not installed: no update line");
  clear();R(`hTake()`);host({type:"detected",engine:"enginehook",capped:false,finds:[]});
  ok(R("!!ASK")&&ids["a-text"].textContent===R(`T("dtNoneX","EngineHook")`),lang+" found nowhere: download or folder "+ids["a-text"].textContent);
  R(`askNav("a")`);ok(R("!!ASK")&&ids["a-text"].textContent.startsWith(R(`T("askHook","3.4","AMD",50)`))&&ids["a-text"].textContent.includes(R(`T("askHookFirst")`)),lang+" its download asked "+ids["a-text"].textContent);
  clear();R(`askNav("left");askNav("a")`);ok(last().cmd==="enginehook_install",lang+" downloaded on a yes "+J(last()));host({type:"enginehook_done",tag:"3.4.0"});
  ok(R(`xwEngs().includes("enginehook")&&T("eWhoEnginehook")!=="eWhoEnginehook"`),lang+" in the first-start window's engines");
  host({type:"storage",engine:0,vodka:null,bogdy:null,bogdy_cache:null,mandy:null,mandy_cache:null,items:[],free:1});host({type:"saves",there:false,current:{containers:[],size:0,modified:0,print:""},backups:[],engines:{}});host(E());
}
// Lot 4. Its preparation: asked first when nothing is ready (long, large), started at once otherwise; its step and count said; stopped; its end said.
for(const lang of ["fr","en","es"]){
  host({type:"init",settings:{console:"series-x",display:{lang,engine_run:"enginehook"},overrides:{}},root:"C:\\g",running:false});
  host(E({enginehook:HOOK({installed:true,tag:"3.3.0",variant:"amd"})}));goEng();
  const card=()=>R(`engList().find(e=>e.id==="enginehook")`);
  ok(card().shaders&&!card().shaders.ok&&R(erow("ehwarm")+".val()")===R(`T("vwNever")`),lang+" nothing ready: to prepare");
  clear();R(erow("ehwarm")+".act()");ok(R("!!ASK")&&ids["a-text"].textContent===R(`T("hwAsk","enginehook\\\\cache")`)&&!sent.some(m=>m.cmd==="enginehook_warm"),lang+" its first preparation asked "+ids["a-text"].textContent);
  R(`askNav("left");askNav("a")`);ok(last().cmd==="enginehook_warm"&&R("WARMING&&HWARM")&&R(`xpWarming()`)==="enginehook",lang+" started "+J(last()));
  host({type:"enginehook_warm_progress",step:"textures",done:1200,of:358274});
  ok(R(erow("ehwarm")+".val()").startsWith(R(`T("hw_textures")`)+" · ")&&/358/.test(R(erow("ehwarm")+".val()"))&&card().busy===R(`T("mwRun")`),lang+" its step and count "+R(erow("ehwarm")+".val()"));
  clear();R(`xpWarmStop()`);ok(last().cmd==="vodka_warm_stop",lang+" stopped as the others' "+J(last()));
  host({type:"enginehook_warm_done",code:null,error:null,stopped:true});ok(!R("WARMING||HWARM")&&ids.status.textContent===R(`T("bwStopped")`),lang+" stopped, said");
  R(erow("ehwarm")+`.act();askNav("left");askNav("a")`);host({type:"enginehook_warm_done",code:1,error:null,stopped:false});ok(ids.status.textContent===R(`T("hwFail",1)`),lang+" a failure said "+ids.status.textContent);
  // Ready (a preparation of ours, or the cache of the folder it came from): no question, and said ready.
  host(E({enginehook:HOOK({installed:true,tag:"3.3.0",variant:"amd",prepared:{tag:"3.3.0",pipelines:4042}})}));
  ok(card().shaders.ok&&card().shaders.n===4042&&R(erow("ehwarm")+".val()")===R(`T("eShOk")`),lang+" prepared: ready");
  host(E({enginehook:HOOK({installed:true,tag:"3.3.0",variant:"amd",cache:{path:"F:\\VI",size:173307007293}})}));
  ok(card().shaders.ok&&R(`warmEng()`)==="enginehook"&&R(`warmRow().val()`)===R(`T("eShOk")`),lang+" its cache taken with it: ready, also on Jouer's line");
  clear();R(`startWarm()`);ok(!R("!!ASK")&&last().cmd==="enginehook_warm",lang+" started at once from Jouer "+J(last()));
  host({type:"enginehook_warm_done",code:0,error:null,stopped:false});ok(ids.status.textContent===R(`T("hwDone")`)&&!R("WARMING"),lang+" done, said");
  host(E());
}
// Its mods: among the Mods page's engines; held off by itself after a bad end, said on its card and let go on a yes only.
for(const lang of ["fr","en","es"]){
  host({type:"init",settings:{console:"series-x",display:{lang},overrides:{}},root:"C:\\g",running:false});
  host(E({enginehook:HOOK({installed:true,tag:"3.3.0",variant:"amd"})}));goEng();
  ok(R(`XMENG.includes("enginehook")&&modEngs().includes("enginehook")`),lang+" its mods among the engines'");
  ok(!R(`engList().find(e=>e.id==="enginehook").warn`)&&!R(`SECS.find(s=>s.id==="eng").rows.some(r=>r.id==="ehmods")`),lang+" nothing held: nothing said");
  host(E({enginehook:HOOK({installed:true,tag:"3.3.0",variant:"amd",mods_held:true})}));goEng();
  ok(R(`engList().find(e=>e.id==="enginehook").warn`)===R(`T("hHeld")`)&&R(erow("ehmods")+".val()")===R(`T("hHeld")`),lang+" held: said on its card and its line");
  clear();R(erow("ehmods")+".act()");ok(R("!!ASK")&&ids["a-text"].textContent===R(`T("hHeldAsk")`)&&!sent.some(m=>m.cmd==="enginehook_mods_release"),lang+" asked first");
  R(`askNav("b")`);ok(!sent.some(m=>m.cmd==="enginehook_mods_release"),lang+" a no leaves them held");
  R(erow("ehmods")+`.act();askNav("left");askNav("a")`);ok(sent.some(m=>m.cmd==="enginehook_mods_release")&&ids.status.textContent===R(`T("hHeldDone")`),lang+" let go on a yes "+ids.status.textContent);
  host(E());
}
// The Rust keys file's messages too.
{const s2=fs.readFileSync(path.join(process.argv[2]||path.join(__dirname,"..","src"),"enginehook_keys.rs"),"utf8").split("#[cfg(test)]")[0];
 const F2=[...s2.matchAll(/(?:Err\(|ok_or\(|ok_or_else\(\|\| )(?:format!\()?"((?:[^"\\]|\\.)*)"/g)].map(m=>m[1].replace(/\\\\/g,"\\")).filter(s=>/[a-zà-ü]{4}/i.test(s));
 ok(F2.length>=4,"its keys' messages read "+F2.length);
 for(const lang of ["en","es"]){host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});
   for(const m of F2){const lit=m.replace(/\{[^}]*\}/g,"X");ok(R(`said(${J(lit)})`)!==lit,lang+" not said: "+lit);}}}
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
