// Apparence (in Système): the colour theme is put on the page's root when chosen and when the settings arrive, and saved;
// the opening plays over the page while it asks the host for everything, ends by itself or at any key, click or pad button
// (taken by it alone), and does not play turned off or with less motion asked.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8"),html=fs.readFileSync(__dirname+"/../ui/dash.html","utf8");
function el(id){const e={id,_t:"",className:"",children:[],_q:{},_a:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{setProperty(){}},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},
  setAttribute(k,v){this._a[k]=String(v)},getAttribute(k){return k in this._a?this._a[k]:null},removeAttribute(k){delete this._a[k]},scrollIntoView(){},nextSibling:{nodeValue:"?"}};return e;}
// A fresh page each time: `root` is what the host wrote on <html>, `motion` whether the system asks for less of it.
function page(o){o=o||{};const ids={};global.ids=ids;const root=el("html");Object.assign(root._a,o.root||{});
  const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:root,hasFocus:()=>true,hidden:false};
  const sent=[],L={},timers=[];
  const ctx={document,navigator:{language:"fr-FR",getGamepads:()=>o.pads||[],keyboard:{getLayoutMap:()=>({then(){}})}},window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
    addEventListener(t,f,c){(L[t]=L[t]||[]).push({f,cap:c===true||!!(c&&c.capture)});},requestAnimationFrame(){},setInterval(){},
    setTimeout(f,ms){timers.push({f,ms});return timers.length;},clearTimeout(i){if(timers[i-1])timers[i-1].f=null;},performance:{now:()=>0},AudioContext:function(){throw 0},console};
  if(o.motion!==undefined)ctx.matchMedia=()=>({matches:!o.motion});
  document.addEventListener=ctx.addEventListener;ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  const R=c=>vm.runInContext(c,ctx);
  return {R,ids,sent,L,timers,root,document,host:m=>ctx.window.host(m),
    init:d=>ctx.window.host({type:"init",settings:{console:"series-s",display:d||{},overrides:{}},root:"C:\\g",running:false,video:o.video||null}),
    // An event sent the way the browser does: the capturing listeners first, the others unless one stopped it.
    fire(t,e){e=Object.assign({stopped:false,preventDefault(){},stopPropagation(){this.stopped=true},stopImmediatePropagation(){this.stopped=true}},e||{});
      for(const l of (L[t]||[]).filter(l=>l.cap).concat((L[t]||[]).filter(l=>!l.cap))){if(e.stopped)break;l.f(e);}return e;}};}
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const row=id=>`SECS.find(s=>s.id==="sys").rows.find(r=>r.id==="${id}")`;

// --- Colour themes ---
{const p=page();p.init({});
  ok(p.root._a["data-theme"]==="bay","no theme chosen: the first one, got "+p.root._a["data-theme"]);
  const names=p.R("THEMES");ok(names.length>=5&&names[0]==="bay","themes "+names);
  for(const t of names.slice(1))ok(html.includes(`html[data-theme="${t}"]{`),"no styles for the theme "+t);
  ok(/<html[^>]* data-theme="__THEME__"/.test(html),"the host has no place to write the theme before the page starts");
  ok(p.R(row("theme")+".opts().length")===names.length&&p.R(row("theme")+".get()")==="bay","row options");
  p.sent.length=0;p.R(row("theme")+`.set("gold")`);
  ok(p.root._a["data-theme"]==="gold","chosen theme applied at once: "+p.root._a["data-theme"]);
  ok(p.R("S.display.dash_theme")==="gold"&&p.sent.some(m=>m.cmd==="save"&&m.settings.display.dash_theme==="gold"),"chosen theme saved "+JSON.stringify(p.sent.map(m=>m.cmd)));
  ok(p.R(row("theme")+".isSet()")===true&&p.R(row("theme")+".val()")===p.R(`T("th_gold")`),"row tells the theme");
  // Through the screens: the row opened, the third value chosen.
  p.R(`sec=SECS.findIndex(s=>s.id==="sys");rcur=SECS[sec].rows.findIndex(r=>r.id==="theme");zone="list";draw();enter();ocur=2;choose();`);
  ok(p.root._a["data-theme"]===names[2],"chosen with the pad: "+p.root._a["data-theme"]);
  for(const l of ["fr","en","es"]){p.R(`S.display.lang="${l}";relang()`);const o=p.R(row("theme")+".opts()");
    ok(o.every(x=>x[1]&&x[2]&&!/^ths?_/.test(x[1]+x[2])),l+" theme names "+JSON.stringify(o));}}
{const p=page({root:{"data-theme":"neon"}});p.init({dash_theme:"neon"});ok(p.root._a["data-theme"]==="neon","stored theme restored");
  const q=page();q.init({dash_theme:"<x>"});ok(q.root._a["data-theme"]==="bay","an unknown theme is the first one");}
// --- The opening ---
const gone=p=>p.document.getElementById("intro").classList.contains("gone"),out=p=>p.document.getElementById("intro").classList.contains("out"),run=p=>{for(let i=0;i<p.timers.length;i++){const t=p.timers[i];if(t.f){const f=t.f;t.f=null;f();}}};
ok(/<html[^>]* data-intro="__INTRO__"/.test(html)&&/id="intro"/.test(html)&&/Made by <b>UniqueDreamers<\/b>/.test(html)&&/Claude<\/i>.*Theft<\/i>.*Auto<\/i>/.test(html),"the opening's block, its two lines, the host's place for turning it off");
ok(/prefers-reduced-motion:reduce\)\{\.intro\{display:none\}/.test(html)&&/html\[data-intro="0"\] \.intro\{display:none\}/.test(html),"styles hide the opening turned off and with less motion");
{const p=page({motion:true});
  ok(p.R("INTRO")===true&&!gone(p)&&!out(p),"plays at the start");
  ok(p.sent.some(m=>m.cmd==="init"),"the page asks the host while it plays: "+JSON.stringify(p.sent.map(m=>m.cmd)));
  const t=p.timers.find(t=>t.f&&t.ms>=2000&&t.ms<=3000);ok(!!t,"ends by itself after about three seconds: "+p.timers.map(t=>t.ms));
  p.init({});ok(p.R("SECS.length")>0&&p.R("INTRO")===true,"the page is built under it");
  run(p);ok(p.R("INTRO")===false&&out(p)&&gone(p)&&!p.document.getElementById("intro").classList.contains("fast"),"ended by itself, then removed");}
{const p=page({motion:true});p.init({});p.R(`sec=0;rcur=0;zone="list";draw()`);p.sent.length=0;
  const e=p.fire("keydown",{key:"Enter",keyCode:13});
  ok(e.stopped&&p.R("INTRO")===false&&out(p)&&p.document.getElementById("intro").classList.contains("fast"),"a key skips it");
  ok(!p.sent.some(m=>m.cmd==="launch")&&p.R("RUN")===false,"the key that skips does nothing else: "+JSON.stringify(p.sent.map(m=>m.cmd)));
  run(p);ok(gone(p),"removed after the skip");
  p.fire("keydown",{key:"ArrowDown",keyCode:40});ok(p.R("rcur")===1,"keys reach the page afterwards");}
{const p=page({motion:true});p.init({});const e=p.fire("mousedown",{});ok(e.stopped&&p.R("INTRO")===false,"a click skips it");}
{const pad={id:"xbox",connected:true,axes:[0,0,0,0],buttons:Array.from({length:17},()=>({pressed:false}))},p=page({motion:true,pads:[pad]});p.init({});p.R(`sec=0;rcur=0;zone="list";draw()`);p.sent.length=0;
  p.R("pads()");ok(p.R("INTRO")===true,"a pad at rest leaves it");
  pad.buttons[0].pressed=true;p.R("pads()");ok(p.R("INTRO")===false&&out(p),"a pad button skips it");
  p.R("pads()");ok(!p.sent.some(m=>m.cmd==="launch"),"the button that skips does not also press Play: "+JSON.stringify(p.sent.map(m=>m.cmd)));
  pad.buttons[0].pressed=false;p.R("pads()");pad.buttons[9].pressed=true;p.R("pads()");pad.buttons[9].pressed=false;pad.buttons[13].pressed=true;p.R("pads()");ok(p.R("rcur")===1,"the pad drives the page afterwards: "+p.R("rcur"));}
{const p=page({motion:true,root:{"data-intro":"0"}});ok(p.R("INTRO")===false&&gone(p),"turned off: not played");
  p.init({dash_intro:"0"});p.R(`sec=0;rcur=0;zone="list";draw()`);p.fire("keydown",{key:"ArrowDown",keyCode:40});ok(p.R("rcur")===1,"turned off: the first key is the page's");
  ok(p.R(row("anim")+".get()")==="0"&&p.R(row("anim")+".isSet()"),"the row tells it is off");p.sent.length=0;p.R(row("anim")+`.set("")`);
  ok(p.sent.some(m=>m.cmd==="save"&&m.settings.display.dash_intro===""),"turning it back on is saved");
  p.R(row("anim")+`.set("0")`);ok(p.sent.some(m=>m.cmd==="save"&&m.settings.display.dash_intro==="0"),"turning it off is saved");}
{const p=page({motion:false});ok(p.R("INTRO")===false&&gone(p),"less motion asked: not played");}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
