// The opening (lot m-anim): its movements all on one clock that starts with it, held on their first frame until their
// time; it ends by itself after about three seconds with its own exit, or at once on any key, click or pad button with a
// quick one; at its end every movement is cancelled, the canvas let go and the block emptied; it does not play turned
// off or with less motion asked; its colours come from the --eng-* variables (falling back on the theme's) in one place;
// its sounds are the launcher's own files, timed on its beats; the page's own mark waits under it for the numeral.
// The launch moment (Play pressed): the launch is sent first and the moment plays over it, made then and removed at its
// end, or at once when the launch fails, comes back or the game runs; not shown with the startup animation or motion off.
const vm=require("vm"),fs=require("fs"),path=require("path");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8"),html=fs.readFileSync(__dirname+"/../ui/dash.html","utf8");
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
// Every element can be animated: each movement asked is kept with its options, and what was done to it.
function el(id,ids){const e={id,_t:"",className:"",children:[],_q:{},_a:{},dataset:{},anims:[],classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{setProperty(){}},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];},get innerHTML(){return this._h===undefined?"<x>":this._h},
  appendChild(c){this.children.push(c);c.appendedAt=(ids._sent||[]).map(m=>m.cmd);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s,ids))},querySelectorAll(){return this.children},insertAdjacentHTML(){},
  setAttribute(k,v){this._a[k]=String(v)},getAttribute(k){return k in this._a?this._a[k]:null},removeAttribute(k){delete this._a[k]},scrollIntoView(){},remove(){this.removed=true},nextSibling:{nodeValue:"?"},
  animate(kf,o){const a={kf,o:o||{},startTime:null,currentTime:null,state:"running",cancel(){this.state="cancelled"},pause(){if(this.state==="running")this.state="paused"}};this.anims.push(a);(ids._all=ids._all||[]).push(a);return a;}};return e;}
function page(o){o=o||{};const ids={};const root=el("html",ids);Object.assign(root._a,o.root||{});
  const document={getElementById:id=>ids[id]||(ids[id]=el(id,ids)),createElement:()=>el("",ids),body:el("body",ids),documentElement:root,hasFocus:()=>true,hidden:false,timeline:{currentTime:1234}};
  const sent=ids._sent=[],L={},timers=[];
  const ctx={document,navigator:{language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}},window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
    addEventListener(t,f,c){(L[t]=L[t]||[]).push({f,cap:c===true||!!(c&&c.capture)});},requestAnimationFrame(){},setInterval(){},
    setTimeout(f,ms){timers.push({f,ms});return timers.length;},clearTimeout(i){if(timers[i-1])timers[i-1].f=null;},performance:{now:()=>0},AudioContext:function(){throw 0},console,
    innerWidth:1920,innerHeight:1080};
  ctx.matchMedia=()=>({matches:o.motion===false});
  document.addEventListener=ctx.addEventListener;ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  const R=c=>vm.runInContext(c,ctx),intro=()=>ids.intro;
  return {R,ids,timers,intro,sent,host:m=>ctx.window.host(m),body:document.body,anims:()=>ids._all||[],
    // the timer set for `ms` (the first one still waiting), run
    tick:ms=>{const t=timers.find(t=>t.f&&t.ms===ms);if(!t)return false;const f=t.f;t.f=null;f();return true;},
    runAll:()=>{for(let i=0;i<timers.length&&i<500;i++){const t=timers[i];if(t.f){const f=t.f;t.f=null;f();}}},
    fire(t,e){e=Object.assign({stopped:false,preventDefault(){},stopPropagation(){this.stopped=true},stopImmediatePropagation(){this.stopped=true}},e||{});
      for(const l of (L[t]||[]).filter(l=>l.cap).concat((L[t]||[]).filter(l=>!l.cap))){if(e.stopped)break;l.f(e);}return e;}};}
const B=(p,k)=>p.R(`IBEAT.${k}`);

// --- Its clock and its beats ---
{const p=page();ok(p.R("INTRO")===true&&p.anims().length===0,"waits on a black screen before anything moves");
  ok(p.timers.some(t=>t.f&&t.ms>=2500&&t.ms<=4500),"a last resort ends it even if it never starts: "+p.timers.map(t=>t.ms));
  ok(p.tick(1200),"starts at the latest 1.2 s after the page");
  const A=p.anims();ok(A.length>=20,"its movements laid on the clock: "+A.length);
  ok(A.every(a=>a.startTime===null),"made in one go, they start together at the next frame (one clock)");
  ok(A.every(a=>a.o.fill==="both"&&a.o.delay>=0&&a.o.delay+a.o.duration<=B(p,"end")*1000+1),"each holds its first frame until its time and is over by the end");
  ok(B(p,"end")>=2.5&&B(p,"end")<=3.5&&B(p,"hit")<1.5&&B(p,"cut")<B(p,"end")-.4,"about three seconds, the hit early, the exit last: "+JSON.stringify(p.R("IBEAT")));
  ok(p.timers.some(t=>t.f&&t.ms===B(p,"end")*1000),"ends by itself at its last beat");
  // the hand-off: the numeral flies to the page's mark a moment before the cut
  ok(p.timers.some(t=>t.f&&Math.abs(t.ms-(B(p,"cut")-.08)*1000)<1),"the numeral is measured for its flight before the cut");
  ok(/movements/.test(p.R(`introSeek(1800)`))&&A.every(a=>a.state==="paused"&&a.currentTime===1800),"held at a moment for a look: "+p.R(`introSeek(1800)`));}

// --- Ended by itself: its own exit has played, then nothing of it is left ---
{const p=page();p.tick(1200);const A=p.anims();p.tick(B(p,"end")*1000);
  const b=p.intro();ok(p.R("INTRO")===false&&b.classList.contains("out")&&!b.classList.contains("fast"),"ended by itself, not cut short");
  ok(!b.classList.contains("gone")&&p.tick(0),"removed right after its last frame");
  ok(b.classList.contains("gone")&&b.innerHTML===""&&A.every(a=>a.state==="cancelled")&&p.R("INTROA.length")===0&&p.R("ICV")===null,"gone: every movement cancelled, the block emptied, the canvas let go");
  ok(p.R(`introSeek(100)`)==="not playing","nothing to hold afterwards");}

// --- Cut short: the quick exit, a quarter of a second ---
for(const how of ["key","click","early"]){const p=page();if(how!=="early")p.tick(1200);const n0=p.anims().length;
  const e=how==="key"?p.fire("keydown",{key:"Enter"}):p.fire("mousedown",{});
  const b=p.intro();ok(e.stopped&&p.R("INTRO")===false&&b.classList.contains("fast")&&b.classList.contains("out"),how+": cut short");
  const q=p.anims().slice(n0);ok(q.length>=4&&q.every(a=>a.o.duration<=300&&a.o.fill==="forwards"),how+": the quick exit, the halves and the rest "+q.map(a=>a.o.duration));
  ok(p.anims().slice(0,n0).every(a=>a.state==="paused"),how+": what was there freezes");
  ok(p.timers.some(t=>t.f&&t.ms>0&&t.ms<=320)&&!b.classList.contains("gone"),how+": removed within a third of a second");
  p.runAll();ok(b.classList.contains("gone")&&b.innerHTML===""&&p.anims().every(a=>a.state==="cancelled"),how+": then gone, every movement cancelled");}

// --- Not played: turned off, less motion ---
{const p=page({root:{"data-intro":"0"}});ok(p.R("INTRO")===false&&p.intro().classList.contains("gone")&&!p.timers.length,"turned off: not played, nothing waiting");}
{const p=page({motion:false});ok(p.R("INTRO")===false&&p.intro().classList.contains("gone")&&!p.timers.length,"less motion: not played, nothing waiting");}

// --- Its colours: the engine's, in one place, falling back on the theme ---
const css=(html.match(/\/\* lot m-anim: the opening \*\/([\s\S]*?)\/\* end lot m-anim: the opening \*\//)||[])[1]||"";
ok(css.length>1000,"its styles in one marked block");
const VARS={ia:["eng-a","flamingo"],ib:["eng-b","mango"],ik:["eng-ink","on-grad"],in:["eng-night","night"],ig:["eng-glow","glow"],iw:["eng-warm","warm"],isun:["eng-sun","sun"]};
for(const [k,[e,t]] of Object.entries(VARS))ok(/\.intro,\.lfx\{[^}]*/.exec(css)&&/\.intro,\.lfx\{[^}]*/.exec(css)[0].includes(`--${k}:var(--${e},var(--${t}))`),"--"+k+" from --"+e+", else the theme's --"+t+", for the opening and the launch moment");
{const rest=css.replace(/\.intro,\.lfx\{[^}]*\}/,"").replace(/\.intro\{[^}]*\}/,"");ok(!/var\(--(flamingo|mango|night|glow|warm|sun|on-grad|dusk|lagoon)\)/.test(rest),"no theme colour used directly outside the one place");
  ok(!/#[0-9a-f]{3,6}\b/i.test(rest.replace(/#000\b|#fff\b/gi,"")),"no colour of its own in hex but black and white");}
ok(/\.intro\{[^}]*transition:--flamingo [^}]*--mango [^}]*--night [^}]*--glow /.test(css),"the engine's colours arriving late blend in");
for(const v of ["flamingo","mango","night","glow","warm","sun","on-grad"])ok(new RegExp(`@property --${v}\\{`).test(html),"--"+v+" is registered (so it can blend)");
{const p=page();ok(/"--ia"/.test(p.R("introDraw.toString()"))&&/"--ib"/.test(p.R("introDraw.toString()")),"the canvas draws in the same colours");
  const mark=html.match(/<!-- lot m-anim: the opening -->([\s\S]*?)<!-- end lot m-anim: the opening -->/);
  ok(mark&&!/#[0-9a-f]{3,6}"/i.test(mark[1].replace(/#ff2a4a|#28e0ff|#fff"/gi,"")),"its markup's gradients take the variables");}
// one place: no .oi- styles or markup outside the marked blocks
ok((html.replace(/\/\* lot m-anim: the opening \*\/[\s\S]*?\/\* end lot m-anim: the opening \*\//,"").replace(/<!-- lot m-anim: the opening -->[\s\S]*?<!-- end lot m-anim: the opening -->/,"")
  .replace(/\/\/ lot m-anim: the opening[\s\S]*?\/\/ end lot m-anim: the opening/,"").match(/oi-/g)||[]).length===0,"everything of it inside its marked blocks");

// --- Its sounds and the hand-off ---
{const p=page(),cues=p.R("ICUE"),files=fs.readdirSync(path.join(__dirname,"..","ui","sons"));
  ok(cues.every(([n,at,v])=>files.includes(n+".mp3")&&at>=0&&at<B(p,"end")&&v>0),"the launcher's own sounds, within its length: "+JSON.stringify(cues));
  ok(cues.some(([n,at])=>n==="impact"&&at===0)&&cues.some(([n,at])=>n==="impact"&&at===B(p,"hit")),"a strike on the blade and on the hit");}
ok(/html:has\(\.intro:not\(\.gone\)\) \.top \.brand b\{opacity:0\}/.test(css)&&/<span class="brand"><b aria-label="VI"><svg /.test(html),"the page's mark waits under the opening, for the numeral to land on it");
// --- The launch moment ---
const lpage=d=>{const p=page({root:{"data-intro":"0"}});p.host({type:"init",settings:{console:"series-s",display:Object.assign({news_seen:"9.9.9",tour:"done"},d||{}),overrides:{}},root:"C:\\g",running:false});
  p.host({type:"engine",installed:true,tag:"t",source:"city-amd-cta",warm:true,city:true});p.host({type:"game",exe:"C:\\g\\x.exe",ok:true});p.R(`sec=0;rcur=0;zone="list";draw()`);p.sent.length=0;return p;};
const lfx=p=>p.body.children.find(c=>c.className==="lfx");
{const p=lpage(),n0=p.anims().length;p.R("play()");const b=lfx(p);
  ok(p.sent.some(m=>m.cmd==="launch")&&b&&b.appendedAt.includes("launch"),"the launch is sent first, the moment made after it: "+JSON.stringify(p.sent.map(m=>m.cmd)));
  ok(p.R("LFX")===b&&/class="lf-p lf-pa"/.test(b.innerHTML)&&/class="lf-vi"/.test(b.innerHTML),"the moment over the page");
  const A=p.anims().slice(n0);ok(A.length>=6&&A.every(a=>a.o.fill==="both"&&a.o.delay+a.o.duration<=p.R("LBEAT.end")*1000+1),"its movements, all within its length: "+A.length);
  ok(p.R("LBEAT.end")>=1&&p.R("LBEAT.end")<=1.5,"between one and one and a half seconds");
  ok(/movements/.test(p.R("launchSeek(600)"))&&A.every(a=>a.state==="paused"&&a.currentTime===600),"held at a moment for a look");}
{const p=lpage(),n0=p.anims().length;p.R("play()");const b=lfx(p),A=p.anims().slice(n0);
  ok(p.tick(p.R("LBEAT.end")*1000+20)&&b.removed&&p.R("LFX")===null&&A.every(a=>a.state==="cancelled"),"ends by itself: removed, every movement cancelled");}
// The host says the game runs as soon as the engine is started: the moment plays on to its own end.
{const p=lpage(),n0=p.anims().length;p.R("play()");const b=lfx(p),A=p.anims().slice(n0);p.host({type:"running"});
  ok(!b.removed&&p.R("LFX")!==null&&A.every(a=>a.state==="running"),"the game said running: not cut");
  ok(p.tick(p.R("LBEAT.end")*1000+20)&&b.removed&&p.R("LFX")===null,"and it ends by itself");}
for(const type of ["error","finished"]){const p=lpage(),n0=p.anims().length;p.R("play()");const b=lfx(p),A=p.anims().slice(n0);
  p.host(type==="error"?{type,message:"Exe introuvable : x"}:type==="finished"?{type,code:1,seconds:1}:{type});
  const q=p.anims().slice(n0+A.length);ok(A.every(a=>a.state==="paused")&&q.length>=4&&q.every(a=>a.o.duration<=250),type+": cut short at once");
  ok(!p.timers.some(t=>t.f&&t.ms===p.R("LBEAT.end")*1000+20)&&p.tick(250)&&b.removed&&p.R("LFX")===null&&p.anims().every(a=>a.state==="cancelled"),type+": gone within a quarter of a second, nothing left");}
{const p=lpage({dash_intro:"0"});p.R("play()");ok(p.sent.some(m=>m.cmd==="launch")&&!lfx(p)&&p.R("LFX")===null,"startup animation off: the launch alone");}
{const p=lpage({dash_motion:"reduced"});p.R("play()");ok(p.sent.some(m=>m.cmd==="launch")&&!lfx(p),"less motion asked in the launcher: the launch alone");}
{const p=lpage();p.R("RUN=true");p.R("play()");ok(!lfx(p),"Play while the game runs: no moment");}
{const lc=(html.match(/\/\* lot m-anim: the launch moment \*\/([\s\S]*?)\/\* end lot m-anim: the launch moment \*\//)||[])[1]||"";
  ok(lc.length>500&&!/var\(--(flamingo|mango|night|glow|warm|sun|on-grad)\)/.test(lc)&&/var\(--ia\)/.test(lc)&&/var\(--ig\)/.test(lc),"the launch moment in the same colours, from the same place");}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
