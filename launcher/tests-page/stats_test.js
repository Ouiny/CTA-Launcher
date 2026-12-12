// The time played and the PC in the System section: what the host sends is said in the three languages, on the Play screen too.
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
const INFO={cpu:"AMD Ryzen 7 7700X 8-Core Processor",cores:8,threads:16,gpus:[{name:"AMD Radeon RX 7800 XT",vram_mb:16368},{name:"NVIDIA GeForce GTX 1050 Ti",vram_mb:4096},{name:"Microsoft Basic Display Adapter",vram_mb:null}],ram_mb:32768,os:"Windows 11 Pro 26H2",build:"26300.1",screen:{w:3440,h:1440,hz:100}};
const row=id=>`sections().find(s=>s.id==="sys").rows.find(r=>r.id==="${id}")`,V=x=>R(`(v=>typeof v==="function"?v():v)(${x})`);
for(const lang of ["fr","en","es"]){
  sent.length=0;R("SYSINFO=null");
  host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false,played:45240});
  ok(sent.some(m=>m.cmd==="sysinfo"||m.type==="sysinfo"),lang+" asks for the PC at the start: "+JSON.stringify(sent.slice(0,4)));
  ok(V(row("played")+".val")==="12 h 34 min",lang+" hours: "+V(row("played")+".val"));
  ok(R(row("played")+".info")&&R(row("sysinfo")+".info"),lang+" rows only tell");
  for(const k of ["played","sysinfo"])ok(V(row(k)+".label").length>3&&!/^(played|sysInfo)$/.test(V(row(k)+".label"))&&V(row(k)+".about").length>5,lang+" texts of "+k);
  ok(V(row("sysinfo")+".val")==="…"&&!/sysWait/.test(V(row("sysinfo")+".about")),lang+" waits for the host");
  host({type:"sysinfo",info:INFO});
  const lines=V(row("sysinfo")+".about").split("\n");if(lang==="fr")console.log(lines.join("\n"));
  ok(lines.length===7&&!lines.some(l=>/sys[A-Z]|undefined|null|NaN/.test(l)),lang+" lines "+JSON.stringify(lines));
  ok(/7700X/.test(lines[0])&&/8\D+16/.test(lines[0]),lang+" processor "+lines[0]);
  ok(/7800 XT, 16 (Go|GB)$/.test(lines[1])&&/1050 Ti, 4 (Go|GB)$/.test(lines[2])&&/Adapter$/.test(lines[3]),lang+" cards "+lines.slice(1,4).join(" | "));
  ok(/32 (Go|GB)$/.test(lines[4]),lang+" memory "+lines[4]);
  ok(V(row("sysinfo")+".val")==="AMD Radeon RX 7800 XT",lang+" value");
  // The Play screen: the time beside the version, once there is a minute of it.
  R(`sec=0;zone="list";rcur=0;page(true);draw();`);ok(/0\.6\.0 · 12 h 34 min/.test(ids["ver"].textContent),lang+" home: "+ids["ver"].textContent);
  host({type:"running"});host({type:"finished",code:0,seconds:1500,played:46740});
  ok(V(row("played")+".val")==="12 h 59 min"&&/12 h 59 min/.test(ids["ver"].textContent),lang+" after a run: "+V(row("played")+".val")+" / "+ids["ver"].textContent);
  host({type:"finished",entry:null});ok(V(row("played")+".val")==="12 h 59 min",lang+" kept when the host tells none");
  R("PLAYED=2040");ok(V(row("played")+".val")==="34 min",lang+" under an hour: "+V(row("played")+".val"));
  R("PLAYED=30;draw()");ok(V(row("played")+".val")==="0 min"&&!/min/.test(ids["ver"].textContent),lang+" nothing on the Play screen before a minute: "+ids["ver"].textContent);
  // No screen read, a small card.
  host({type:"sysinfo",info:{cpu:"X",cores:0,threads:0,gpus:[{name:"G",vram_mb:512}],ram_mb:16384,os:"Windows 10 Home",build:"",screen:null}});
  const few=V(row("sysinfo")+".about").split("\n");ok(few.length===4&&/512 (Mo|MB)$/.test(few[1])&&few[3]==="Windows 10 Home"&&/X$/.test(few[0]),lang+" short "+JSON.stringify(few));}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
