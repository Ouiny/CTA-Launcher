// The Mods page (lot x-pages: on the launcher's one view, modsx): a line per mod from the host's list, a press asks the host to
// turn the mod off or on for every engine that has it, not while the game runs; Larp's « load the mods » and the folders kept.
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
const MX=(on,running)=>({type:"modsx_list",running:!!running,mods:[
  {id:"trainer",name:"Trainer",kind:"menu",known:true,switchable:true,state:on?"on":"off",version:"",keys:["F4"],engines:{larp:{on:!!on,by:"file",needs:[],missing:[],files:[{path:"larp\\mods\\Trainer.asi",on:!!on}]}},conflicts:[]},
  {id:"file:old.dll",name:"old.dll",kind:"unknown",known:false,switchable:true,state:"off",version:"",keys:[],engines:{larp:{on:false,by:"file",needs:[],missing:[],files:[{path:"larp\\mods\\old.dll",on:false}]}},conflicts:[]}],
  conflicts:[],achievements:{larp:{on:!on,code:on?"menu":"none",reason:"x",by:on?["trainer"]:[],without:{on:true,code:"our_file_off"}}}});
for(const lang of ["fr","en","es"]){
  sent.length=0;host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});
  ok(sent.some(m=>m.cmd==="modsx"),lang+" asks for the mods at the start: "+JSON.stringify(sent.slice(0,3).map(m=>m.cmd)));
  host({type:"engine",installed:true,source:"city-amd-cta",tag:"city-1.3.0-3",city:true,warm:true});
  host({type:"mods",items:[["Trainer.asi",true],["old.dll",false]]});host(MX(true));
  const sec=()=>R(`sections().find(s=>s.id==="mods")`);
  ok(!!sec(),lang+" section there");
  const rows=R(`sections().find(s=>s.id==="mods").rows.map(r=>[r.id,typeof r.label==="function"?r.label():r.label,r.val?r.val():""])`);
  ok(rows[0][0]==="mx:trainer"&&rows[1][0]==="mx:file:old.dll"&&!rows.some(r=>/^mod:/.test(r[0]))&&["modsall","modsdir"].every(i=>rows.some(r=>r[0]===i)),lang+" rows "+JSON.stringify(rows.map(r=>r[0])));
  ok(rows.every(r=>r[1]&&!/^(secMods|mod|mods|xm)[A-Z]/.test(r[1])&&!/^(mods?|xm)[A-Z]/.test(r[2])),lang+" texts "+JSON.stringify(rows));
  ok(rows[0][2]!==rows[1][2],lang+" on and off read differently");
  R(`sec=SECS.findIndex(s=>s.id==="mods");zone="list";rcur=0;draw()`);ok(/1/.test(ids["xm-h"].textContent)&&/2/.test(ids["xm-h"].textContent),lang+" count "+ids["xm-h"].textContent);
  sent.length=0;R(`sections().find(s=>s.id==="mods").rows[0].act()`);
  ok(sent.some(m=>m.cmd==="modsx_set"&&m.id==="trainer"&&m.on===false),lang+" switch sent "+JSON.stringify(sent));
  sent.length=0;R(`sections().find(s=>s.id==="mods").rows.find(r=>r.id==="modsdir").act()`);ok(JSON.stringify(sent).includes('"mods"'),lang+" folder opened "+JSON.stringify(sent));
  R(`sections().find(s=>s.id==="mods").rows.find(r=>r.id==="modsall").set("off")`);ok(R(`S.display.larp_mods`)==="off",lang+" without mods kept");R(`S.display.larp_mods=""`);
  host({type:"running"});sent.length=0;R(`sections().find(s=>s.id==="mods").rows[0].act()`);
  ok(!sent.some(m=>m.cmd==="modsx_set"),lang+" nothing sent while the game runs");
  ok(ids["status"].textContent===R(`T("xmRunning")`),lang+" told why: "+ids["status"].textContent);
  host({type:"finished",code:0,seconds:100});R("RUN=false");
  host({type:"engine",installed:false});host({type:"modsx_list",running:false,mods:[],conflicts:[],achievements:{}});ok(!sec(),lang+" no section without an engine nor a mod");}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
