// Motion, our fork's lines and the signature: the animations' choice in Apparence (saved, put on the page's root, less motion
// from Windows counted as reduced); what only our fork of the engine offers greyed with another engine, never acted on, the
// panel saying where to change, and normal with our fork; the quick menu's lines kept from one move to the next; "Made by
// UniqueDreamers" on the home screen, in the quick menu, in the "what's new" window and in Système's About line.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8"),html=fs.readFileSync(__dirname+"/../ui/dash.html","utf8");
function page(o){o=o||{};const ids={};
  const el=id=>{const e={id,_t:"",className:"",children:[],_q:{},_a:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(...c){c.forEach(x=>this._s.add(x))},remove(...c){c.forEach(x=>this._s.delete(x))},contains(c){return this._s.has(c)}},
    style:{setProperty(){}},offsetWidth:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
    appendChild(c){this.children.push(c);c.parentNode=this;return c},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},
    setAttribute(k,v){this._a[k]=String(v)},getAttribute(k){return k in this._a?this._a[k]:null},scrollIntoView(){},nextSibling:{nodeValue:"?"}};return e;};
  const root=el("html"),document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:root,hasFocus:()=>true,hidden:false};
  const sent=[],ctx={document,navigator:{language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}},window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
    addEventListener(){},requestAnimationFrame(){},setInterval(){},setTimeout(){},clearTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
  if(o.less!==undefined)ctx.matchMedia=()=>({matches:!!o.less});
  ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  const R=c=>vm.runInContext(c,ctx),host=m=>ctx.window.host(m);
  host({type:"init",settings:{console:"series-s",display:Object.assign({news_seen:"x"},o.display||{}),overrides:{}},root:"C:\\g",running:false});
  host({type:"game",exe:"C:\\g\\x.exe",ok:true});
  host({type:"larp_settings",items:[{key:"frame_generation",section:"picture",value:"default",values:["default","off","2x"]},{key:"exposure",section:"picture",value:"default",values:["default","1"]}]});
  return {R,ids,sent,root,host,document};}
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const sys=id=>`SECS.find(s=>s.id==="sys").rows.find(r=>r.id==="${id}")`,at=(s,id)=>`sec=SECS.findIndex(s=>s.id==="${s}");zone="list";rcur=SECS[sec].rows.findIndex(r=>r.id==="${id}");draw();`;
const FORK={type:"engine",source:"city-amd-cta",tag:"city-1.3.1-1",warm:true,installed:true,city:true,suggest:"city-amd"},
  ORIG={type:"engine",source:"city-amd",tag:"v1.3.1",warm:false,installed:true,city:true,suggest:"city-amd"};

// --- Animations: complete, reduced, none ---
{const p=page({less:false});ok(p.root._a["data-motion"]==="full","nothing chosen: complete, got "+p.root._a["data-motion"]);
  ok(p.R(`SECS.find(s=>s.id==="sys").rows.map(r=>r.id).join()`).includes("anim,motion"),"the line after the opening's, in Apparence");
  ok(p.R(sys("motion")+".opts().map(o=>o[0]).join()")===",reduced,none"&&p.R(sys("motion")+".isSet()")===false,"its three values");
  p.sent.length=0;p.R(at("sys","motion")+"enter();ocur=1;choose();");
  ok(p.root._a["data-motion"]==="reduced"&&p.sent.some(m=>m.cmd==="save"&&m.settings.display.dash_motion==="reduced"),"reduced: applied at once and saved");
  p.R(sys("motion")+`.set("none")`);ok(p.root._a["data-motion"]==="none"&&p.R(sys("motion")+".val()")===p.R(`T("motionNone")`),"none");
  p.R(sys("motion")+`.set("")`);ok(p.root._a["data-motion"]==="full","complete again");}
ok(page({less:true}).root._a["data-motion"]==="reduced","less motion asked by Windows: reduced");
ok(page({less:true,display:{dash_motion:"none"}}).root._a["data-motion"]==="none","the player's none stays none");
ok(page({display:{dash_motion:"reduced"}}).root._a["data-motion"]==="reduced","stored choice applied at the start");
ok(/:root\{--t-fast:\d+ms;--t-glide:\d+ms;--t-med:\d+ms;--t-slow:\d+ms\}/.test(html)&&/html\[data-motion="none"\]\{--t-fast:0s;--t-glide:0s;--t-med:0s;--t-slow:0s\}/.test(html),"the durations, and none");
// Only transform and opacity move: no transition or animation names a property that makes layout or paint work.
{const css=html.slice(html.indexOf("/* Motion:"),html.indexOf("</style>"));
  const props=[...css.matchAll(/transition:([^;}]+)/g)].flatMap(m=>m[1].split(",").map(x=>x.trim().split(" ")[0])).filter(x=>x!=="none");
  ok(props.every(x=>["transform","opacity","background","color"].includes(x)),"transitions on "+props.join());
  ok(!/backdrop-filter:blur/.test(css),"no new blur");}

// --- Our fork's lines ---
for(const L of ["fr","en","es"]){
  const p=page({display:{lang:L}});p.host(ORIG);p.host({type:"larp_warm_check",missing:12345,of:20000});
  // Lot x-pages: the warm-up is Larp's card's button when its shaders are to prepare; greyed the same way.
  p.R(at("eng","em:larp"));const i=p.R("rcur"),row=p.R(`ROWEL[${i}]`);
  ok(row.classList.contains("xfork"),L+" warm-up greyed with the original engine");
  ok(p.ids["p-text"].textContent.endsWith("\n\n"+p.R(`T("forkOnly")`))&&/CTA Larp fork/.test(p.R(`T("forkOnly")`)),L+" the panel says it: "+p.ids["p-text"].textContent);
  p.sent.length=0;p.R("nav('a')");ok(!p.sent.some(m=>m.cmd==="larp_warm")&&p.ids.status.textContent===p.R(`T("forkShort")`)&&p.R("zone")==="list",L+" not acted on, said: "+JSON.stringify(p.sent)+" "+p.ids.status.textContent);
  p.R("nav('down')");ok(p.R("rcur")!==i&&p.R("zone")==="list",L+" the focus goes past it");
  // The frame generation line: usable either way, its fix our fork's.
  p.R(at("perf","frame_generation"));ok(!p.R("ROWEL[rcur]").classList.contains("xfork")&&p.ids["p-text"].textContent.endsWith(p.R(`T("forkFg")`)),L+" frame generation: note only");
  // The home screen's proposal: greyed, its "later" still usable.
  p.host({type:"larp_warm_check",missing:12345,of:20000});p.R(`sec=0;zone="list";rcur=SECS[0].rows.findIndex(r=>r.id==="wnow");draw();`);
  ok(p.R("ROWEL[rcur]").classList.contains("xfork")&&p.R("ROWEL[rcur]").querySelector("small").textContent===p.R(`T("forkShort")`),L+" proposal greyed");
  p.sent.length=0;p.R("nav('a')");ok(!p.sent.some(m=>m.cmd==="larp_warm"),L+" proposal not acted on");
  p.R("nav('down');nav('a')");ok(p.R("LATER")===true,L+" later still puts it off");
  // Our fork installed: as any other line.
  p.host(FORK);p.R(at("eng","em:larp"));ok(!p.R("ROWEL[rcur]").classList.contains("xfork")&&!p.ids["p-text"].textContent.includes(p.R(`T("forkOnly")`)),L+" normal with our fork");
  p.sent.length=0;p.R("nav('a')");ok(p.sent.some(m=>m.cmd==="larp_warm"),L+" warm-up started with our fork");
  p.R("WARMING=false");p.R(at("perf","frame_generation"));ok(!p.ids["p-text"].textContent.includes(p.R(`T("forkFg")`)),L+" no note with our fork");
  for(const k of ["forkOnly","forkShort","forkFg","motion","motionAbout","motionFull","motionReduced","motionNone"])ok(p.R(`I18N.${L}.${k}`),L+" text "+k);}
// larp-amd's fork counts as ours; nothing installed greys the warm-up (the host says it cannot).
{const p=page();p.host({type:"engine",source:"cta",tag:"v1",warm:true,installed:true,city:false,suggest:"larp"});ok(p.R("eIsFork()"),"larp-amd's fork");
  p.host({type:"engine",source:"",tag:"",warm:false,installed:false,suggest:"city-amd"});p.R(at("eng","em:larp"));ok(p.R("ROWEL[rcur]").textContent===p.R(`T("xpInstall")`)&&!p.R(`xsEngItems("larp").some(x=>/warm/.test(x.id))`),"no engine: its install offered, no warm-up (lot x-pages)");}

// --- The quick menu keeps its lines from one move to the next ---
{const p=page();p.R("RUN=true");p.host({type:"overlay",mode:"guide"});const b=p.ids["g-opts"],first=b.children.slice(0,4);
  p.R("nav('down')");ok(p.R("gcur")===1&&b.children.slice(0,4).every((d,i)=>d===first[i]),"same lines after a move");
  ok(first[1].className==="opt on"&&first[0].className==="opt","the focus moved: "+first.map(d=>d.className));}

// --- Who made it ---
ok(/<div class="top">.*<span class="sig hsig">Made by UniqueDreamers<\/span>/.test(html),"home screen's top line");
ok(/id="guide"[\s\S]*class="foot"[^\n]*<span class="sig gsig">Made by UniqueDreamers<\/span>/.test(html),"quick menu's foot");
ok(/id="news"[^\n]*<div class="sig nsig">Made by UniqueDreamers<\/div>/.test(html),"what's new window");
ok(/body\.onhome \.hsig\{opacity:1\}/.test(html),"shown on the home screen");
for(const L of ["fr","en","es"]){const p=page({display:{lang:L}});p.host({type:"self",version:"0.7.0",tag:"v0.7.0"});
  const r=p.R(`(r=>({info:r.info,label:r.label,about:r.about(),val:r.val()}))(${sys("about")})`);
  ok(r.info&&r.val==="Launcher 0.7.0 · Made by UniqueDreamers"&&r.about.includes("0.7.0")&&r.about.endsWith("Made by UniqueDreamers")&&r.label===p.R(`T("aboutRow")`),L+" About: "+JSON.stringify(r));
  ok(p.R(`SECS.find(s=>s.id==="sys").rows.map(r=>r.id).join()`).includes("self,about"),L+" About after the launcher's update");
  p.R(`sec=0;draw()`);ok(p.document.body.classList.contains("onhome"),L+" home");p.R(`sec=1;draw()`);ok(!p.document.body.classList.contains("onhome"),L+" not home");}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
