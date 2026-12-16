const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
function el(id){const e={id,_t:"",children:[],_q:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},nextSibling:{nodeValue:"?"}};return e;}
const ids={};const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>false};
const sent=[];
const ctx={document,navigator:{language:"fr-FR",getGamepads:()=>[]},window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},addEventListener(){},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx),H=m=>ctx.window.host(m);const bad=[];const ok=(c,w)=>{if(!c)bad.push(w);};
// Each engine keeps its own settings: the pages show the ones of the engine chosen, and write to that one.
const item=(key,value,values,section)=>({key,section:section||"picture",label:key,about:"",values,value,when:"now"});
const LARP=[item("frame_rate","30",["default","30","60"]),item("resolution","default",["default","1280x720"])],VOD=[item("crowd_density","default",["default","10%","100%"]),item("frame_rate","default",["default","20","60"])];
H({type:"init",settings:{console:"series-s",display:{}},root:"C:\\x",running:false});
ok(sent.some(m=>m.cmd==="settings_engine"&&m.engine===""),"asked at the start, no wish");
H({type:"engine",installed:true,source:"city-amd-cta",tag:"1.4",suggest:"city-amd",vodka:{installed:false}});H({type:"larp_settings",engine:"larp",items:LARP,queued:{},live:false});
const rows=()=>R(`SECS.flatMap(s=>s.rows).map(r=>r.id)`),row=id=>`SECS.flatMap(s=>s.rows).find(r=>r.id==="${id}")`;
ok(!rows().includes("seteng")&&rows().includes("frame_rate"),"one engine: no choice, Larp's options");
H({type:"engine",installed:true,source:"city-amd-cta",tag:"1.4",suggest:"city-amd",vodka:{installed:true,tag:"v0.7.6",saves:true}});
ok(rows().includes("seteng")&&rows().includes("seteng2")&&R(`${row("seteng")}.val()`)==="Larp","both: the choice, on Larp");
H({type:"larp_recommend",can:true,rec:{pc:"x",changes:[["frame_rate","60"]],values:{frame_rate:"60"}}});ok(R("!!REC"),"Larp's advice kept");
sent.length=0;R(`${row("seteng")}.set("vodka")`);
ok(sent.some(m=>m.cmd==="settings_engine"&&m.engine==="vodka")&&sent.some(m=>m.cmd==="save"&&m.settings.display.settings_engine==="vodka"),"Vodka asked and kept");
sent.length=0;H({type:"larp_settings",engine:"vodka",items:VOD,queued:{},live:false});
ok(R("SENG")==="vodka"&&R(`${row("seteng")}.val()`)==="Vodka"&&rows().includes("crowd_density")&&!rows().includes("resolution"),"Vodka's options shown: "+rows().join(","));
ok(R("REC")===null&&sent.some(m=>m.cmd==="larp_recommend"),"Larp's advice put away, asked again");
H({type:"larp_recommend",can:false,rec:{}});ok(!rows().includes("recapply"),"no advice row beside Vodka's options");
sent.length=0;R(`${row("crowd_density")}.set("10%")`);ok(sent.some(m=>m.cmd==="larp_set"&&m.key==="crowd_density"&&m.value==="10%"),"written through the same message");
H({type:"running"});sent.length=0;R(`${row("seteng")}.set("larp")`);ok(!sent.some(m=>m.cmd==="settings_engine"),"not changed while the game runs");
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
