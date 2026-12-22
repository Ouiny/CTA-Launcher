// The drawn Clavier section of the console page (keyboard and mouse), run against a stubbed document (stub as in kb_test.js),
// fed with the host's real answer for a copy of the installed bindings.ini (kb_real.json).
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
function fire(t,p){const e=Object.assign({stop:false,prevented:false,preventDefault(){this.prevented=true},stopPropagation(){this.stop=true}},p);
  for(const l of (L[t]||[]).filter(l=>l.cap).concat((L[t]||[]).filter(l=>!l.cap))){if(e.stop)break;l.f(e);}return e;}
const key=(code,keyCode,k)=>fire("keydown",{code,keyCode,key:k||""});
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const last=()=>sent[sent.length-1]||{},clear=()=>{sent.length=0;},J=x=>JSON.stringify(x);
const K=c=>R(`KEYS.findIndex(k=>k.code==="${c}")`),kk=c=>R(`(k=>({leg:k.leg,small:k.small,name:k.name,acts:k.acts}))(KEYS[${K(c)}])`);
const at=c=>R(`KCH=-1;KC=${K(c)};zone="list";draw();`),N=k=>R(`nav("${k}")`),info=()=>[ids["ki-t"].textContent,ids["ki-x"].textContent];
const st=()=>ids["status"].textContent;
// every French message of the host has its English and Spanish
const fs2=require("fs"),path=require("path"),src=["backend.rs","main.rs","modsreco.rs"].map(f=>fs2.readFileSync(path.join(process.argv[2],f),"utf8")).join("\n");
const fr=[...src.matchAll(/(?:error\(&proxy, |Err\(|ok_or\(|ok_or_else\(\|\| |map_err\(\|_\| |map_err\(\|e\| )(?:format!\()?"((?:[^"\\]|\\.)*)"/g)].concat([...fs2.readFileSync(path.join(process.argv[2],"modsreco.rs"),"utf8").matchAll(/^(?:pub )?const [A-Z_]+: &str = "((?:[^"\\]|\\.)* (?:[^"\\]|\\.)*)";/gm)]).map(m=>m[1].replace(/\\\\/g,"\\")).filter(s=>/[a-zà-ü]{4}/i.test(s)&&!/^\{\}|^(\{[^}]*\})+$|^curl|\.bak: /.test(s));
console.log("host messages:",fr.length);
for(const lang of ["en","es"]){host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});
  for(const m of fr){const lit=m.replace(/\{[^}]*\}/g,"X");const out=R(`said(${J(lit)})`);ok(out!==lit,lang+" not translated: "+lit);}
  ok(R(`said("Exe introuvable : C:\\\\a\\\\b.exe")`)===(lang==="en"?"Exe not found: C:\\a\\b.exe":"Exe no encontrado: C:\\a\\b.exe"),lang+" tail kept "+R(`said("Exe introuvable : C:\\\\a\\\\b.exe")`));
  ok(/1\.3\.0/.test(R(`said("Cette version (city-1.3.0-2) se pose sur le moteur 1.3.0, qui n'est plus publié : rien n'a été changé. Prends le moteur officiel en attendant.")`))&&!/Cette/.test(R(`said("Cette version (city-1.3.0-2) se pose sur le moteur 1.3.0, qui n'est plus publié : rien n'a été changé. Prends le moteur officiel en attendant.")`)),lang+" base message");
  host({type:"error",message:"Le jeu tourne encore."});ok(!/tourne/.test(st()),lang+" error shown "+st());
  host({type:"running"});host({type:"finished",code:78,seconds:3,log:"play.log"});ok(/ray tracing/.test(st())&&/play\.log/.test(st()),lang+" no RT "+st());
  host({type:"running"});host({type:"finished",code:5,seconds:3,log:"play.log"});ok(/5/.test(st())&&!/ray tracing/.test(st()),lang+" other code");}
host({type:"init",settings:{console:"series-s",display:{lang:"fr"},overrides:{}},root:"C:\\g",running:false});
ok(R(`said("Le jeu tourne encore.")`)==="Le jeu tourne encore.","fr untouched");
host({type:"running"});host({type:"finished",code:78,seconds:3,log:"play.log"});console.log("fr 78:",st());
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
