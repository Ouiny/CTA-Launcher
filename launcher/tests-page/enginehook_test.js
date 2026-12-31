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
  ok(R("SUI.map(x=>x.id).join()")==="imp:0,pick,later"&&ids["su-title"].textContent===R(`T("dtWantT","EngineHook")`),lang+" its place offered, no download "+R("SUI.map(x=>x.id).join()"));
  clear();R(`nav("a")`);ok(last().cmd==="engine_import"&&last().engine==="enginehook"&&last().from==="C:\\Users\\x\\Desktop\\enginehook-3.3-amd"&&last().saves===""&&R("ATT"),lang+" taken "+J(last()));
  clear();host({type:"engine_imported",engine:"enginehook",tag:"3.3.0",brought:["saves","settings","controls","cache"],kept:null});
  ok(!R("ATT")&&ids.status.textContent.startsWith(R(`T("dtDone","EngineHook","3.3.0")`)),lang+" imported, said "+ids.status.textContent);
  clear();R(`engWant("enginehook",null)`);host({type:"detected",engine:"enginehook",capped:false,finds:[]});
  ok(R("!!ASK")&&ids["a-text"].textContent===R(`T("dtNoneNoDl","EngineHook")`),lang+" found nowhere: its folder asked "+ids["a-text"].textContent);
  clear();R(`askNav("left");askNav("a")`);ok(last().cmd==="engine_import"&&last().from==="pick"&&last().engine==="enginehook",lang+" the folder shown by hand "+J(last()));host({type:"engine_imported",engine:"enginehook",cancelled:true});
  // Installed: its version, its variant and where its cache is on its card; its actions.
  host(E({enginehook:HOOK({installed:true,tag:"3.3.0",variant:"amd",saves:true,cache:{path:"F:\\VI",size:173946175488}})}));goEng();
  const c=cardEl("enginehook");
  ok(c._f[0][2].textContent==="3.3.0"&&!c.classList.contains("off")&&!c.classList.contains("up"),lang+" installed, its version "+c._f[0][2].textContent);
  ok(c._var.textContent.includes("AMD")&&c._var.textContent.includes("F:\\VI")&&/162/.test(c._var.textContent),lang+" its variant and its cache "+c._var.textContent);
  ok(c._hintt.textContent===R(`T("xpH_enginehook")`),lang+" its hint");
  ok(J(R(`xsEngItems("enginehook").map(x=>[x.id,!!x.bad])`))===J([["ehtake",false],["edetect",false],["engbeta",false],["ehrm",true]])||J(R(`xsEngItems("enginehook").map(x=>x.id)`).filter(x=>/^eh/.test(x)))===J(["ehtake","ehrm"]),lang+" its actions "+J(R(`xsEngItems("enginehook").map(x=>[x.id,!!x.bad])`)));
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
ok(R(`ETHEMES.includes("enginehook")&&EACTS.enginehook.length===3&&DETE.includes("enginehook")&&vname("enginehook")==="EngineHook"`),"in the engine lists");
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
