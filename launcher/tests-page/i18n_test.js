const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
function el(id){const e={id,_t:"",children:[],_q:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},
  nextSibling:{nodeValue:"?"}};return e;}
const ids={};const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>false};
const sent=[];let navLang="de-DE";
const ctx={document,navigator:{get language(){return navLang},getGamepads:()=>[]},window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
  addEventListener(){},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;
vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx);
const bad=[];const chk=(where,v)=>{if(v==null||/undefined|\{\d\}|^\?$/.test(String(v)))bad.push(where+" => "+v);};
// key sets
const I=R("I18N"),LT=R("LTXT"),LV=R("LVAL");
for(const [name,o] of [["I18N",I],["LTXT",LT],["LVAL",LV]]){const fr=Object.keys(o.fr).sort().join();for(const l of ["en","es"])if(Object.keys(o[l]).sort().join()!==fr)bad.push(name+" keys differ in "+l);
  console.log(name,Object.fromEntries(["fr","en","es"].map(l=>[l,Object.keys(o[l]).length])));}
console.log("before init (navigator de-DE):",R("lang()"),ids.padname.textContent,ids.clock.textContent,ids["k-a"].nextSibling.nodeValue);
ctx.window.host({type:"init",settings:{console:"series-s",display:{}},root:"C:\\x",running:false});
const items=Object.keys(LT.fr).map((k,i)=>({key:k,label:"EN "+k,section:i%2?"picture":"other",value:i%3?"off":"default",values:["default","off","on","full","1 level down","2 levels down","quality","balanced","performance","ultra performance","native","boost","fsr","dlss","en","fr"]}));
items.push({key:"untested_x",label:"Engine label",section:"other",value:"on",values:["default","on"]});
items.push({key:"untested_y",label:"Engine label 2",about:"Engine about",section:"other",value:"on",values:["default","on"]});
items.find(s=>s.key==="frame_rate").value="60";items.find(s=>s.key==="upscaler").value="fsr";items.find(s=>s.key==="frame_generation").value="on";
ctx.window.host({type:"larp_settings",items});
for(const L of ["fr","en","es"]){
  R(`S.display.lang=${JSON.stringify(L)};relang();`);
  chk(L+" htmllang",document.documentElement.lang===L?L:undefined);
  const secs=R("SECS");secs.forEach((s,si)=>{chk(L+" sec",s.name);s.rows.forEach(r=>{
    const lab=typeof r.label==="function"?r.label():r.label;chk(L+" "+r.id+" label",lab);if(s.id!=="home")chk(L+" "+r.id+" about",r.about);
    if(r.sub)chk(L+" "+r.id+" sub",r.sub());if(r.val)chk(L+" "+r.id+" val",r.val());
    if(r.opts)r.opts().forEach(([v,l,sub])=>{chk(L+" "+r.id+" opt "+v,l);chk(L+" "+r.id+" optsub "+v,sub);});});
    R(`sec=${si};zone="list";rcur=0;shown="";draw();`);if(s.id!=="home")chk(L+" now",ids["p-cur"].textContent||"(none)");});
  R("RUN=true;OVER='home'");chk(L+" home label",R("SECS[0].rows[0].label()"));R("RUN=false;OVER='none'");
  R("ARMED=false;drawGuide();ARMED=true;drawGuide();ARMED=false;");chk(L+" guide armed",R("T('gArmed')"));
  R("GUIDE").forEach(g=>{chk(L+" guide",typeof g.name==="function"?g.name():g.name);if(g.sub)chk(L+" guidesub",g.sub());});
  chk(L+" summary",R("summary().join(' | ')"));
  for(const st of [{level:45,charging:true},{charging:true},{level:100,wired:true},{level:5,wired:true},{wired:true},{level:70}]){
    R(`padKind="xbox";NATS=[${JSON.stringify(Object.assign({kind:"xbox"},st))}];battery();`);chk(L+" batt",ids.batttext.textContent||"(empty)");}
  R(`hints("key")`);const keyname=ids.padname.textContent,keys=R("SIGNS.key").join(",");R(`hints("xbox")`);
  R(`setStatus("gdirPicking")`);
  const row={lang:L,sections:secs.map(s=>s.name).join("/"),pad:keyname+" / "+ids.padname.textContent,keys,hints:["h-a","h-b","h-snd","h-y"].map(i=>ids[i].textContent).concat(["g-a","g-b"].map(i=>ids[i].nextSibling.nodeValue)).join(","),
    snd:ids["h-snd"].textContent,gsub:ids["g-sub"].textContent,status:ids.status.textContent,clock:ids.clock.textContent,summary:R("summary().join(', ')"),batt:ids.batttext.textContent,
    guide:ids["g-pad"].textContent,lrowUntested:R("SECS.find(s=>s.id==='adv').rows.filter(r=>r.id.startsWith('untested')).map(r=>r.label+': '+r.about).join(' ; ')")};
  Object.values(row).forEach(v=>chk(L+" row",v));row.hints.split(",").forEach(v=>chk(L+" hint",v));console.log(row);}
// status from host stays as received, page keys follow the language
R(`window.host({type:"running"});S.display.lang="en";relang();`);console.log("running en:",ids.status.textContent,"|",ids["st-text"].textContent);
R(`window.host({type:"status",text:"HOST TEXT"});S.display.lang="es";relang();`);console.log("host status es:",ids.status.textContent,"|",ids["st-text"].textContent);
// choosing the language through the row
R(`sec=SECS.findIndex(s=>s.id==="sys");rcur=SECS[sec].rows.findIndex(r=>r.opts&&r.opts().length===3);zone="list";draw();enter();ocur=2;choose();`);
console.log("after choose es:",R("S.display.lang"),R("SECS.map(s=>s.name).join('/')"),"saved:",sent.filter(m=>m.cmd==="save").length,"lang row first:",R("SECS.find(s=>s.id==='sys').rows[0].id"));
R(`nav("mute")`);console.log("mute hint es:",ids["h-snd"].textContent);
navLang="es-MX";R("delete S.display.lang;");console.log("nav es-MX ->",R("lang()"));navLang="fr-CA";console.log("nav fr-CA ->",R("lang()"));navLang="pt-BR";console.log("nav pt-BR ->",R("lang()"));
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
