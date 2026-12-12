// The Saves section: the saves as they are, a copy made with a label, the copies listed, a restore and a removal asked at the second choice
// (telling the date replaced and the size freed), an export at once, the automatic copy's options, nothing while the game runs.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
const REAL=JSON.parse(fs.readFileSync(__dirname+"/kb_real.json","utf8")).bindings;
function el(id){const e={id,_t:"",className:"",children:[],_q:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},
  nextSibling:{nodeValue:"?"}};return e;}
const ids={};const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>true};
const sent=[],L={};let layout=null;const nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(f){if(layout)f(layout);}})}};
const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
  addEventListener(t,f,o){(L[t]=L[t]||[]).push({f,cap:o===true||!!(o&&o.capture)});},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx),host=m=>ctx.window.host(m);
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const NOW=Date.UTC(2026,11,12,17,19,42);
const SAVES={type:"saves",there:true,current:{containers:[{name:"Player",size:2370,modified:NOW-60000},{name:"SARC0015",size:304634,modified:NOW},{name:"SettingsProfileSettings",size:7732,modified:NOW-9e7}],size:933084,modified:NOW,print:"65cd"},
  backups:[{id:"2026-12-12_18-40-05",made:NOW+1000,kind:"manual",label:"mission",title:"7952987A",print:"a",saved:NOW,size:934000},
    {id:"2026-12-11_10-00-00",made:NOW-9e7,kind:"auto",label:"",title:"7952987A",print:"b",saved:NOW-9e7,size:5*2**20}]};
const rows=()=>R(`sections().find(s=>s.id==="saves").rows.map(r=>[r.id,typeof r.label==="function"?r.label():r.label,r.val(),!!r.act||!!r.opts,typeof r.about==="function"?r.about():r.about])`);
const at=id=>R(`(()=>{const i=SECS.findIndex(s=>s.id==="saves");sec=i;zone="list";rcur=SECS[i].rows.findIndex(r=>r.id===${JSON.stringify(id)});draw();return rcur;})()`);
// A line's values opened and one chosen, as the pad does (A, then A on the value).
const pick=(id,v)=>{at(id);R(`enter()`);R(`ocur=SECS[sec].rows[rcur].opts().findIndex(o=>o[0]===${JSON.stringify(v)});choose()`);};
const optsOf=id=>{at(id);return R(`SECS[sec].rows[rcur].opts().map(o=>o[1])`);};
for(const lang of ["fr","en","es"]){
  sent.length=0;R("SAVES=null;SVASK=false;SVBUSY='';SVARM=null;");
  host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});
  host({type:"engine",installed:true,source:"city-amd-cta",tag:"city-1.3.0-1",city:true,warm:true});
  ok(sent.some(m=>m.cmd==="saves"),lang+" asks for the saves");
  ok(rows().length===1&&rows()[0][0]==="sv_wait",lang+" one line while reading");
  ok(R(`SECS.map(s=>s.id).join()`).includes("mods,saves,sys"),lang+" between Mods and System: "+R(`SECS.map(s=>s.id).join()`));
  host(SAVES);
  const r=rows(),rid=r.map(x=>x[0]);
  ok(JSON.stringify(rid)===JSON.stringify(["sv_all","sv:Player","sv:SARC0015","sv:SettingsProfileSettings","sv_backup","sv_auto","sv_keep","svb:2026-12-12_18-40-05","svb:2026-12-11_10-00-00","sv_import","sv_opensaves","sv_opencopies"]),lang+" rows "+JSON.stringify(rid));
  ok(r.every(x=>x[1]&&x[4]&&!/\bsv[A-Z_]|\bsecSaves|^u[GMK]b/.test(x[1]+x[2]+x[4])),lang+" texts "+JSON.stringify(r));
  ok(/912/.test(r[0][2])&&/2026/.test(r[0][2])&&/15/.test(r[2][1])&&r[1][1]!=="Player",lang+" the whole and the containers: "+r.slice(0,3).map(x=>x[1]+" = "+x[2]).join(" | "));
  ok(/\b5\b/.test(r[8][2])&&r[7][2]!==r[8][2]&&r[7][1].includes(R(`T("svL_mission")`)),lang+" copies with size, kind and label: "+r[7][1]+" / "+r[7][2]+" / "+r[8][2]);
  ok(r[7][4].includes("larp\\save-backups\\2026-12-12_18-40-05"),lang+" where the copy is");
  // A copy now, with a label chosen among the values.
  sent.length=0;pick("sv_backup","mission");
  const b=sent.filter(m=>m.cmd==="save_backup");ok(b.length===1&&b[0].label==="mission",lang+" copy asked: "+JSON.stringify(sent));
  pick("sv_backup","");ok(sent.filter(m=>m.cmd==="save_backup").length===1,lang+" nothing more while one runs");
  host({type:"saves_done",did:"save_backup",id:"x"});ok(R(`$("status").textContent`).length>3,lang+" told done");
  // A restore: the first choice arms it and tells the date replaced, the second asks it; elsewhere disarms.
  sent.length=0;pick("svb:2026-12-11_10-00-00","restore");
  ok(!sent.some(m=>m.cmd==="save_restore"),lang+" nothing restored at the first choice");
  const armed=optsOf("svb:2026-12-11_10-00-00")[0];
  ok(armed!==R(`T("svRestore")`)&&/2026/.test(armed),lang+" the date of the saves replaced: "+armed);
  ok(/2026/.test(R(`$("status").textContent`)),lang+" said on the status line: "+R(`$("status").textContent`));
  at("sv_keep");ok(optsOf("svb:2026-12-11_10-00-00")[0]===R(`T("svRestore")`),lang+" disarmed by moving");
  pick("svb:2026-12-11_10-00-00","restore");ok(!sent.some(m=>m.cmd==="save_restore"),lang+" armed again only");
  pick("svb:2026-12-11_10-00-00","restore");
  const rs=sent.filter(m=>m.cmd==="save_restore");ok(rs.length===1&&rs[0].id==="2026-12-11_10-00-00",lang+" restore asked: "+JSON.stringify(rs));
  host({type:"saves_done",did:"save_restore",id:"2026-12-11_10-00-00",undo:"2026-12-12_18-50-00"});
  ok(/2026/.test(R(`$("status").textContent`))&&R(`SVBUSY`)==="",lang+" restore told: "+R(`$("status").textContent`));
  // A removal: the size freed told before, then after.
  sent.length=0;pick("svb:2026-12-11_10-00-00","delete");ok(/\b5\b/.test(optsOf("svb:2026-12-11_10-00-00")[2]),lang+" size before: "+optsOf("svb:2026-12-11_10-00-00")[2]);
  pick("svb:2026-12-11_10-00-00","delete");ok(sent.filter(m=>m.cmd==="save_delete"&&m.id==="2026-12-11_10-00-00").length===1,lang+" delete asked");
  host({type:"saves_done",did:"save_delete",freed:5*2**20});ok(/\b5\b/.test(R(`$("status").textContent`)),lang+" freed: "+R(`$("status").textContent`));
  // An export at once; an import from the line; a dialog closed says nothing.
  sent.length=0;pick("svb:2026-12-12_18-40-05","export");ok(sent.some(m=>m.cmd==="save_export"&&m.id==="2026-12-12_18-40-05"),lang+" export asked");
  host({type:"saves_done",did:"save_export",cancelled:true});ok(R(`$("status").textContent`)==="",lang+" cancelled quietly");
  sent.length=0;at("sv_import");R(`SECS[sec].rows[rcur].act()`);ok(sent.some(m=>m.cmd==="save_import"),lang+" import asked");
  host({type:"saves_done",did:"save_import",error:"Pas de sauvegardes de ce jeu dans ce dossier : D:\\x"});
  ok(R(`$("status").textContent`).includes("D:\\x")&&(lang==="fr"||!/Pas de/.test(R(`$("status").textContent`))),lang+" refusal said in the language: "+R(`$("status").textContent`));
  sent.length=0;at("sv_opencopies");R(`SECS[sec].rows[rcur].act()`);ok(sent.some(m=>m.cmd==="save_open"&&m.what==="backups"),lang+" copies folder opened");
  // The automatic copy: on by default, turned off; the number kept.
  ok(R(`SECS[sec].rows.find(r=>r.id==="sv_auto").get()`)==="",lang+" automatic on by default");
  pick("sv_auto","0");ok(R(`S.display.save_auto`)==="0",lang+" automatic off kept");pick("sv_auto","");
  ok(R(`SECS[sec].rows.find(r=>r.id==="sv_keep").get()`)==="5",lang+" five kept by default");
  pick("sv_keep","10");ok(R(`S.display.save_keep`)==="10"&&sent.some(m=>m.cmd==="save"),lang+" ten kept");
  host({type:"saves_done",did:"save_auto",error:"Copie non faite : disque plein"});ok(/disque plein/.test(R(`$("status").textContent`)),lang+" automatic copy failure told");
  // Not while the game runs; read again after a run.
  host({type:"running"});sent.length=0;pick("sv_backup","");pick("svb:2026-12-12_18-40-05","restore");pick("svb:2026-12-12_18-40-05","restore");
  ok(!sent.some(m=>/^save_(backup|restore|delete|export|import)$/.test(m.cmd)),lang+" nothing sent while the game runs: "+JSON.stringify(sent));
  ok(R(`$("status").textContent`).length>5&&!/svRun/.test(R(`$("status").textContent`)),lang+" told why");
  sent.length=0;host({type:"finished",code:0,seconds:100});ok(sent.some(m=>m.cmd==="saves"),lang+" read again after a run");
  host({type:"saves",there:true,current:{containers:[],size:0,modified:0,print:""},backups:[]});
  ok(JSON.stringify(rows().map(x=>x[0]))===JSON.stringify(["sv_all","sv_backup","sv_auto","sv_keep","sv_nocopy","sv_import","sv_opensaves","sv_opencopies"]),lang+" none: "+JSON.stringify(rows().map(x=>x[0])));
  host({type:"engine",installed:false});ok(!R(`sections().some(s=>s.id==="saves")`),lang+" no section without an engine");}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
