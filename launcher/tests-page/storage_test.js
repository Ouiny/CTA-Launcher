// The storage lines of Système: the engine and each cache with its size, what is old removed by two presses that tell the size freed, all the old ones at once, nothing while the game runs.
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
const ITEMS=[{id:"larp\\cache\\shaders",kind:"shaders",state:"current",size:4237706747,engine:"larp"},{id:"larp\\cache\\pipelines",kind:"pipelines",state:"current",size:406898208,engine:"larp"},
  {id:"larp\\cache\\later",kind:"cache",state:"current",size:2048,engine:"larp"},
  {id:"larp\\cache\\pipelines\\blobs",kind:"blobs",state:"old",size:169880898,engine:"larp"},{id:"larp\\bin_avant_maj",kind:"engine",state:"old",size:265697074,engine:"larp"},
  {id:"Claude Theft Auto Launcher (avant mods).exe",kind:"launcher",state:"old",size:3943936,engine:""},{id:"sauvegarde_avant_1.3.1",kind:"backup",state:"other",size:65011916,engine:""}];
const sys=()=>R(`sections().find(s=>s.id==="store").rows.filter(r=>/^st/.test(r.id)).map(r=>[r.id,typeof r.label==="function"?r.label():r.label,r.val(),!!r.act,typeof r.about==="function"?r.about():r.about])`);
const at=id=>R(`(()=>{const i=SECS.findIndex(s=>s.id==="store");sec=i;zone="list";rcur=SECS[i].rows.findIndex(r=>r.id===${JSON.stringify(id)});draw();return rcur;})()`);
const press=id=>{at(id);R(`SECS[sec].rows[rcur].act()`);};
for(const lang of ["fr","en","es"]){
  sent.length=0;R("STORE=null;STASK=false;");
  host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});
  ok(sent.some(m=>m.cmd==="storage"),lang+" asks for the sizes at the start");
  host({type:"engine",installed:true,source:"city-amd-cta",tag:"city-1.3.0-1",city:true,warm:true});
  ok(sys().length===1&&sys()[0][0]==="st_wait",lang+" one line while measuring: "+JSON.stringify(sys()));
  host({type:"storage",engine:249050175,items:ITEMS});
  const rows=sys();
  ok(rows.length===ITEMS.length+2&&rows[0][0]==="st_engine"&&rows[rows.length-1][0]==="st_all",lang+" rows "+JSON.stringify(rows.map(r=>r[0])));
  ok(rows.every(r=>r[1]&&r[2]&&r[4]&&!/\bst[A-Z_]|^u[GMK]b/.test(r[1]+r[2]+r[4])),lang+" texts "+JSON.stringify(rows));
  ok(/city-1\.3\.0-1/.test(rows[0][2])&&/23[78]/.test(rows[0][2])&&!rows[0][3],lang+" engine with its version and size, not removable: "+rows[0][2]);
  ok(/3[.,]9/.test(rows[1][2])&&/388/.test(rows[2][2])&&/\b2\b/.test(rows[3][2]),lang+" sizes: "+rows.slice(1,4).map(r=>r[2]));
  ok(!rows[1][3]&&!rows[2][3]&&!rows[3][3],lang+" a cache the engine reads has no removal");
  ok(rows[4][3]&&rows[5][3]&&rows[6][3]&&rows[7][3],lang+" old ones and the one made by hand can be removed");
  ok(new Set([rows[1][2].split(" · ")[1],rows[4][2].split(" · ")[1],rows[7][2].split(" · ")[1]]).size===3,lang+" current, old and other read differently");
  ok(rows[6][1]==="Claude Theft Auto Launcher (avant mods).exe"&&rows[7][1]==="sauvegarde_avant_1.3.1",lang+" files by their names");
  ok(rows[4][4].includes("larp\\cache\\pipelines\\blobs")&&rows[7][4]!==rows[5][4],lang+" where it is, and a backup made by hand told as such");
  // Two presses on the same line, the first telling the size freed; the focus elsewhere disarms.
  sent.length=0;press("st:larp\\bin_avant_maj");
  ok(!sent.some(m=>m.cmd==="storage_delete"),lang+" nothing removed at the first press");
  ok(R("!!ASK")&&/253/.test(R(`$("a-text").textContent`)),lang+" the size freed told before: "+R(`$("a-text").textContent`));
  R("nav('a')");ok(R("!ASK")&&!sent.some(m=>m.cmd==="storage_delete"),lang+" the first answer cancels");
  press("st:larp\\bin_avant_maj");R("nav('left');nav('a')");
  const del=sent.filter(m=>m.cmd==="storage_delete");
  ok(del.length===1&&JSON.stringify(del[0].ids)===JSON.stringify(["larp\\bin_avant_maj"])&&!del[0].all,lang+" one removal asked: "+JSON.stringify(del));
  press("st_all");press("st_all");ok(sent.filter(m=>m.cmd==="storage_delete").length===1,lang+" nothing more while one runs");
  host({type:"storage_deleted",freed:265697074});ok(/253/.test(ids["status"].textContent),lang+" freed told: "+ids["status"].textContent);
  host({type:"storage",engine:249050175,items:ITEMS.filter(i=>i.kind!=="engine")});
  // All the old ones: the count and the sum of the old only.
  sent.length=0;press("st_all");const all=R(`$("a-text").textContent`);
  ok(/\b2\b/.test(all)&&/166/.test(all),lang+" all: count and size before: "+all);
  R("nav('left');nav('a')");ok(sent.filter(m=>m.cmd==="storage_delete"&&m.all===true&&!m.ids).length===1,lang+" all asked: "+JSON.stringify(sent.map(m=>m.cmd)));
  host({type:"storage_deleted",error:"Suppression refusée : x"});
  ok(lang==="fr"||!/Suppression/.test(ids["status"].textContent),lang+" refusal said in the language: "+ids["status"].textContent);
  host({type:"storage",engine:1,items:ITEMS.filter(i=>i.state!=="old")});
  sent.length=0;press("st_all");press("st_all");ok(!sent.some(m=>m.cmd==="storage_delete"),lang+" nothing old, nothing asked");
  // Not while the game runs; the sizes asked again after a run and after the cache is emptied.
  host({type:"storage",engine:1,items:ITEMS});host({type:"running"});sent.length=0;press("st_all");press("st_all");press("st:sauvegarde_avant_1.3.1");press("st:sauvegarde_avant_1.3.1");
  ok(!sent.some(m=>m.cmd==="storage_delete"),lang+" nothing sent while the game runs");
  ok(ids["status"].textContent.length>5&&!/stRun/.test(ids["status"].textContent),lang+" told why: "+ids["status"].textContent);
  sent.length=0;host({type:"finished",code:0,seconds:100});ok(sent.some(m=>m.cmd==="storage"),lang+" measured again after a run");
  sent.length=0;host({type:"cache_cleared"});ok(sent.some(m=>m.cmd==="storage"),lang+" measured again after the cache is emptied");
  // A refusal of the host (the game started meanwhile) ends the wait.
  press("st_all");press("st_all");host({type:"error",message:"Le jeu tourne."});ok(R("STBUSY")===false,lang+" a refusal ends the removal");}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
