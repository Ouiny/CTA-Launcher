// Mandy, the fourth engine: its card and identity, its install asked first and its steps, its import from the install of
// its own launcher, its warm-up, its removal, its options with their texts in the three languages, its keys asked again when
// its options are shown, its mods, its sizes on disk, its saves in a transfer, its errors said in the page's language.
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
const MAN=(m)=>Object.assign({installed:false,tag:"",saves:false,prepared:null,adopted:[]},m||{});
const cards=()=>R(`SECS.find(s=>s.id==="eng").rows.filter(r=>r.ecard).map(r=>r.ecard)`),goEng=()=>R(`sec=SECS.findIndex(s=>s.id==="eng");zone="list";rcur=0;shown="";draw()`);
const cardEl=id=>R(`ROWEL.find(d=>d&&d.engine==="${id}")`),erow=id=>`SECS.find(s=>s.id==="eng").rows.find(r=>r.id==="${id}")`;
// The settings Mandy writes in its file, as the host sends them (src/mandy-settings-2.1.2.json, plus the two the launcher passes).
const TABLE=JSON.parse(fs.readFileSync(path.join(process.argv[2]||path.join(__dirname,"..","src"),"mandy-settings-2.1.2.json"),"utf8")).settings;
const ITEMS=TABLE.map(s=>({key:s.key,section:s.page,label:s.key,about:"",values:["default",...s.values],value:"default",when:s.when,only:""}))
  .concat([["display_mode",["borderless","windowed"]],["hdr",["on"]]].map(([key,v])=>({key,section:"picture",label:key,about:"",values:["default",...v],value:"default",when:"start",only:""})));
// The French messages of Mandy's Rust files, each said in English and Spanish.
const src=["mandy.rs","mandy_keys.rs"].map(f=>fs.readFileSync(path.join(process.argv[2]||path.join(__dirname,"..","src"),f),"utf8")).join("\n");
const FR=[...src.matchAll(/(?:Err\(|ok_or\(|ok_or_else\(\|\| |map_err\(\|e\| )(?:format!\()?"((?:[^"\\]|\\.)*)"/g)].map(m=>m[1].replace(/\\\\/g,"\\")).filter(s=>/[a-zà-ü]{4}/i.test(s)&&!/^\{\}|\.bak: /.test(s));
for(const lang of ["fr","en","es"]){
  host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});root.classList.remove("ewipe");R('ETHEME="";MCHK=false;MLATEST=null');
  // Named by the host: a card, its release asked once.
  clear();host(E({mandy:MAN({saves:true})}));
  ok(J(cards())===J(["larp","vodka","mandy"])&&sent.some(m=>m.cmd==="mandy_check"),lang+" Mandy's card and its release asked "+J(cards()));
  clear();host(E({mandy:MAN({saves:true})}));ok(!sent.some(m=>m.cmd==="mandy_check"),lang+" its release asked once");
  host({type:"mandy_latest",tag:"v2.1.3",size:52428800,newer:true});goEng();
  ok(!R(`SECS.find(s=>s.id==="eng").rows.some(r=>r.id==="mgimp")`)&&R(`SECS.find(s=>s.id==="eng").rows.some(r=>r.id==="mginst")`),lang+" one install line, no import line of its own");
  ok(cardEl("mandy")._a["data-engine"]==="mandy"&&cardEl("mandy").classList.contains("off"),lang+" its card in its identity, not installed");
  ok(R(`engAbout("mandy")`)===R(`T("mandyAbout")`)&&R(`T("eWhoMandy")`)!=="eWhoMandy",lang+" its texts");
  // Already on this PC (lot m-detect): the card looks first; two finds offered; both holding saves, which to keep is asked.
  clear();R(`rcur=SECS[sec].rows.findIndex(r=>r.id==="ec:mandy");draw();nav("a")`);ok(last().cmd==="detect"&&last().engine==="mandy"&&!sent.some(m=>/^mandy_/.test(m.cmd)),lang+" the card looks first "+J(last()));
  const F=(folder,version,saves)=>({engine:"mandy",folder,short:folder,version,saves,settings:true,keys:true,cache:5,same:false,from:"theirs"});
  host({type:"detected",engine:"mandy",capped:false,finds:[F("C:\\Mandy","v2.1.2",true),F("D:\\old\\Mandy","",false),{engine:"larp",folder:"X",short:"X",version:"",saves:false,same:false}]});
  ok(R("SUI.map(x=>x.id).join()")==="imp:0,imp:1,dl,pick,later"&&ids["su-title"].textContent===R(`T("dtWantT","Mandy")`),lang+" its two places offered "+R("SUI.map(x=>x.id).join()"));
  clear();R(`nav("a")`);ok(!sent.some(m=>m.cmd==="engine_import")&&R("!!ASK")&&ids["a-title"].textContent===R(`T("dtSavesT","Mandy")`),lang+" saves asked before anything");
  R(`askNav("right");askNav("a")`);ok(last().cmd==="engine_import"&&last().from==="C:\\Mandy"&&last().saves==="take"&&R("ATT"),lang+" theirs taken "+J(last()));
  clear();host({type:"engine_imported",engine:"mandy",tag:"v2.1.2",brought:["saves","settings","controls","cache"],kept:"x"});
  ok(!R("ATT")&&ids.status.textContent.startsWith(R(`T("dtDone","Mandy","v2.1.2")`))&&ids.status.textContent.includes(R(`T("dtKept")`))&&["mandy_check","saves","storage","mods","larp_bindings"].every(c=>sent.some(m=>m.cmd===c)),lang+" imported, everything asked again "+ids.status.textContent);
  // A folder shown by hand that needs the saves' choice: asked, then sent back with it; ours kept.
  clear();host({type:"engine_import_ask",find:F("E:\\M","v2.1.0",true)});ok(R("!!ASK"),lang+" the host asks the saves' choice");
  R(`askNav("left");askNav("a")`);ok(last().cmd==="engine_import"&&last().from==="E:\\M"&&last().saves==="keep",lang+" ours kept "+J(last()));host({type:"engine_imported",engine:"mandy",cancelled:true});
  // Its download from the same question (its release told again after the check the import asked).
  host({type:"mandy_latest",tag:"v2.1.3",size:52428800,newer:true});clear();R(`${erow("mginst")}.act()`);host({type:"detected",engine:"mandy",capped:false,finds:[F("C:\\Mandy","v2.1.2",false)]});
  R(`SUF=SUI.findIndex(x=>x.id==="dl");nav("a")`);ok(R("!!ASK")&&/v2\.1\.3/.test(ids["a-text"].textContent)&&!R("SETUP"),lang+" the download asked as before");R("ASK=null");
  // Not on this PC: its install, asked first, its size and what its archive lacks named; its steps on its card.
  host(E({mandy:MAN()}));host({type:"mandy_latest",tag:"v2.1.3",size:52428800,newer:true});goEng();
  clear();R(`${erow("mginst")}.act()`);host({type:"detected",engine:"mandy",capped:false,finds:[]});R(`askEnd(true)`);ok(R("!!ASK")&&/v2\.1\.3/.test(ids["a-text"].textContent)&&/50/.test(ids["a-text"].textContent)&&ids["a-text"].textContent.includes(R(`T("askMandyRt")`))&&!sent.some(m=>m.cmd==="mandy_install"),lang+" install asked "+ids["a-text"].textContent);
  R(`askNav("left");askNav("a")`);ok(last().cmd==="mandy_install",lang+" install sent "+J(last()));
  host({type:"mandy_step",step:"download",percent:42});goEng();ok(cardEl("mandy")._m.textContent===R(`T("engDl")`)+" 42 %",lang+" its download on the card (its button, lot x-pages) "+cardEl("mandy")._m.textContent);
  host({type:"mandy_step",step:"unpack",percent:0});ok(cardEl("mandy")._m.textContent===R(`T("engUnpack")`),lang+" its next step");
  clear();R(`${erow("mginst")}.act()`);ok(!sent.length&&!R("!!ASK")||R("ASK=null"),lang+" nothing twice while busy");
  host({type:"mandy_done",error:"Archive illisible."});ok(!R("MST")&&(lang==="fr"||ids.status.textContent!=="Archive illisible."),lang+" its failure said "+ids.status.textContent);
  // Installed and up to date: no update offered; with a newer one, "vA → vB".
  host(E({mandy:MAN({installed:true,tag:"v2.1.2",saves:true})}));host({type:"mandy_latest",tag:"v2.1.2",size:1,newer:false});goEng();
  ok(!/→/.test(cardEl("mandy")._f[0][2].textContent)&&!cardEl("mandy").classList.contains("up"),lang+" up to date");
  host({type:"mandy_latest",tag:"v2.1.3",size:1,newer:true});goEng();ok(cardEl("mandy")._f[0][2].textContent==="v2.1.2 → v2.1.3"&&cardEl("mandy").classList.contains("up")&&cardEl("mandy")._m.textContent.startsWith(R(`T("xpUpdate")`)),lang+" update named");
  // Two engines installed: chosen on its card, the page takes its identity; Play starts with the one fixed.
  R(`engChoose("mandy")`);ok(eng()==="mandy"&&ids["echip-t"].textContent==="Mandy"&&ids["ew-now"].textContent==="MANDY",lang+" Mandy chosen: its identity "+eng());
  ok(sent.some(m=>m.cmd==="settings_engine"&&m.engine==="mandy"),lang+" its options asked");
  // Its warm-up, counted from the host, stopped as the others are.
  clear();R(`${erow("mgwarm")}.act()`);ok(last().cmd==="mandy_warm"&&R("WARMING&&MWARM"),lang+" its warm-up "+J(last()));
  host({type:"mandy_warm_progress",done:120,of:96066});ok(R(`SECS[0].rows[0].head()[1]`).includes("120"),lang+" its count on the home screen");
  clear();R(`SECS[0].rows.find(r=>r.id==="wstop").act()`);ok(last().cmd==="vodka_warm_stop",lang+" stopped "+J(last()));
  host({type:"mandy_warm_done",code:0,stopped:false});ok(!R("WARMING")&&!R("MWARM")&&ids.status.textContent===R(`T("mwDone")`),lang+" warm-up done");
  // Its options: placed by the page's groups (lot x-regl: the upscaler in Image et fluidité, Avancé's in Monde et détails' fold),
  // with texts in the language; the launcher's two in Image; a change sent.
  clear();host({type:"larp_settings",engine:"mandy",items:ITEMS,queued:{},live:false});
  ok(sent.some(m=>m.cmd==="larp_bindings"),lang+" its keys asked again when its options are shown");
  const where=k=>R(`sections().filter(s=>s.rows.some(r=>r.id==="${k}")).map(s=>s.id).join()`);
  ok(where("upscaler")==="perf"&&where("frame_rate")==="perf"&&where("language")==="game"&&where("display_mode")==="image"&&where("water_quality")==="rt"&&where("rt_local_shadows")==="rt",lang+" placed "+["upscaler","frame_rate","language","display_mode","water_quality","rt_local_shadows"].map(where));
  const labels=R(`sections().flatMap(s=>s.rows).filter(r=>${J(ITEMS.map(i=>i.key))}.includes(r.id)).map(r=>[r.id,r.label,r.about])`);
  ok(labels.length>=ITEMS.length-1,lang+" every option shown "+labels.length+"/"+ITEMS.length);
  const raw=labels.filter(([k,l,a])=>l===k||!a||/undefined/.test(l+a));ok(!raw.length,lang+" every option has a text "+J(raw.slice(0,5)));
  ok(R(`sections().flatMap(s=>s.rows).find(r=>r.id==="trainer").label`).includes("F4"),lang+" its own option named");
  clear();R(`sections().flatMap(s=>s.rows).find(r=>r.id==="display_mode").set("windowed")`);ok(last().cmd==="larp_set"&&last().key==="display_mode"&&last().value==="windowed",lang+" a change sent "+J(last()));
  // Another engine's options: its texts are not Mandy's.
  clear();host({type:"larp_settings",engine:"larp",items:[{key:"trainer",section:"picture",label:"Engine trainer",about:"Its own",values:["default","on"],value:"default",when:"now",only:""}],queued:{},live:false});
  ok(R(`sections().flatMap(s=>s.rows).find(r=>r.id==="trainer").label`)==="Engine trainer"&&sent.some(m=>m.cmd==="larp_bindings"),lang+" Larp's own text, its keys asked");
  // Mods (lot x-pages, on the launcher's one view): its own under its engine's tag, its menu kept as its own (the achievements
  // count), switched by its id, its folder opened.
  host({type:"mods",items:[["Trainer.asi",true]],others:{mandy:[["palmline.dll",true]]}});
  host({type:"modsx_list",running:false,conflicts:[],mods:[{id:"palmline",name:"PalmLine",kind:"menu",known:true,switchable:true,state:"on",keys:["F1"],
    engines:{mandy:{on:true,files:[{path:"mandy\\bin\\mods\\palmline.dll",on:true,size:1}]}},conflicts:[]}],
    achievements:{mandy:{on:true,code:"own_menu",reason:"x",by:["palmline"],without:{on:true,code:"engine_keeps"}}}});
  const mods=R(`sections().find(s=>s.id==="mods").rows.map(r=>[r.id,typeof r.label==="function"?r.label():r.label])`);
  const at=mods.findIndex(r=>r[0]==="mx:palmline"),mm=mods.findIndex(r=>r[0]==="mmods");
  ok(at===0&&mm>0&&mods[mm][1]===R(`T("mmods")`)&&R(`xmEngs(xmGet("palmline")).join()`)==="mandy"&&R(`xmAch("mandy").on`),lang+" its mods "+J(mods));
  clear();R(`sections().find(s=>s.id==="mods").rows[${at}].act()`);ok(last().cmd==="modsx_set"&&last().id==="palmline"&&last().on===false,lang+" switched "+J(last()));
  clear();R(`sections().find(s=>s.id==="mods").rows[${mm}].act()`);ok(J(last()).includes("mandy\\\\bin\\\\mods"),lang+" its folder "+J(last()));
  // Storage: its engine, its leftovers and its cache outside, under its name; counted in the bar.
  host({type:"storage",engine:1000,vodka:null,bogdy:null,mandy:3000,mandy_cache:{path:"D:\\elsewhere\\cache",size:5000},items:[{id:"mandy\\logs",kind:"logs",state:"other",size:41,engine:"mandy"}]});
  const st=R(`sections().find(s=>s.id==="store").rows.map(r=>[r.id,r.grp||"",r.whose||""])`),mi=st.findIndex(r=>r[0]==="st_mandy");
  ok(mi>0&&st[mi][1]==="mandyHead"&&st[mi+1][0]==="st:mandy\\logs"&&st[mi+2][0]==="st_mandy_cache"&&st[mi+2][2]==="mandy",lang+" its sizes "+J(st));
  ok(R(`vStCats().some(c=>c[0]==="mandy"&&c[2]===5000)`)&&R(`T("vStCat_mandy")`)!=="vStCat_mandy",lang+" its cache in the bar");
  // Saves: in a transfer between any two engines.
  host(E({vodka:{installed:true,tag:"v0.8",saves:true},mandy:MAN({installed:true,tag:"v2.1.2",saves:true})}));
  {const sv=i=>`sections().find(s=>s.id==="saves").rows.find(r=>r.id==="${i}")`;
    ok(R(`svEngs().join()`)==="larp,vodka,mandy",lang+" its saves "+R(`svEngs().join()`));
    R(`${sv("trf_from")}.set("mandy");${sv("trf_to")}.set("vodka")`);clear();R(`${sv("trf_go")}.act();askNav("left");askNav("a")`);
    ok(last().cmd==="save_transfer"&&last().from==="mandy"&&last().to==="vodka",lang+" transfer sent "+J(last()));
    R(`${sv("trf_from")}.set("larp")`);ok(R(`${sv("trf_to")}.opts().map(o=>o[0]).join()`)==="vodka,mandy,all",lang+" a destination "+R(`${sv("trf_to")}.opts().map(o=>o[0]).join()`));}
  ok(R(`vname("mandy")`)==="Mandy",lang+" its name in the other pages");
  // Removal: asked twice, its saves kept by default.
  host(E({mandy:MAN({installed:true,tag:"v2.1.2",saves:true})}));goEng();
  clear();R(`${erow("mgrm")}.act();askNav("left");askNav("a");askNav("a")`);ok(last().cmd==="mandy_remove"&&last().keep_saves===true,lang+" removal asked, saves kept "+J(last()));
  host({type:"mandy_removed",kept:"x",error:null});ok(!R("MRMB")&&ids.status.textContent===R(`T("mRmDoneKept")`),lang+" removed");
  // Its errors in the language.
  if(lang!=="fr")for(const m of FR){const lit=m.replace(/\{[^}]*\}/g,"X");ok(R(`said(${J(lit)})`)!==lit,lang+" not said: "+lit);}
}
ok(/\[data-engine="mandy"\]\{--e-night:/.test(html)&&/\/\* lot mandy \*\//.test(html),"identity block mandy");
ok(R(`ETHEMES.includes("mandy")&&EACTS.mandy.length===4`),"in the engine lists");
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
