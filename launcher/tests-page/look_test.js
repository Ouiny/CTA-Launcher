// Apparence (in Système): the colour theme is put on the page's root when chosen and when the settings arrive, and saved;
// the opening plays over the page while it asks the host for everything, ends by itself or at any key, click or pad button
// (taken by it alone), and does not play turned off or with less motion asked; the player's video is loaded and played
// behind the page, shown once it has a picture, stopped while the game runs or the window is down, and given up without a
// word when it cannot be played.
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
  // The video element: what was asked of it, and whether it plays.
  const v=ids.vid=el("vid");Object.assign(v,{paused:true,log:[],play(){this.paused=false;this.log.push("play");return {catch(){}};},pause(){this.paused=true;this.log.push("pause");},load(){this.log.push("load");}});
  Object.defineProperty(v,"src",{get(){return this._a.src||"";},set(x){this._a.src=x;this.log.push("src");}});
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
  ok(p.root._a["data-theme"]==="engine","no theme chosen: the first one (the chosen engine's colours), got "+p.root._a["data-theme"]);
  const names=p.R("THEMES");ok(names.length>=5&&names[0]==="engine"&&names[1]==="bay","themes "+names);
  ok(html.includes('html[data-theme="engine"][data-engine]'),"no styles for the engine theme");
  for(const t of names.slice(2))ok(html.includes(`html[data-theme="${t}"]{`),"no styles for the theme "+t);
  ok(/<html[^>]* data-theme="__THEME__"/.test(html),"the host has no place to write the theme before the page starts");
  ok(p.R(row("theme")+".opts().length")===names.length&&p.R(row("theme")+".get()")==="engine","row options");
  p.sent.length=0;p.R(row("theme")+`.set("gold")`);
  ok(p.root._a["data-theme"]==="gold","chosen theme applied at once: "+p.root._a["data-theme"]);
  ok(p.R("S.display.dash_theme")==="gold"&&p.sent.some(m=>m.cmd==="save"&&m.settings.display.dash_theme==="gold"),"chosen theme saved "+JSON.stringify(p.sent.map(m=>m.cmd)));
  ok(p.R(row("theme")+".isSet()")===true&&p.R(row("theme")+".val()")===p.R(`T("th_gold")`),"row tells the theme");
  // Through the screens: the row opened, the third value chosen.
  p.R(`sec=SECS.findIndex(s=>s.id==="sys");rcur=SECS[sec].rows.findIndex(r=>r.id==="theme");zone="list";draw();enter();ocur=2;choose();`);
  ok(p.root._a["data-theme"]===names[2],"chosen with the pad: "+p.root._a["data-theme"]);
  for(const l of ["fr","en","es"]){p.R(`S.display.lang="${l}";relang()`);const o=p.R(row("theme")+".opts()");
    ok(o.every(x=>x[1]&&x[2]&&!/^ths?_/.test(x[1]+x[2])),l+" theme names "+JSON.stringify(o));}}
{const p=page({root:{"data-theme":"neon"}});p.init({dash_theme:"neon",dash_theme_v:"2"});ok(p.root._a["data-theme"]==="neon","stored theme restored");
 // A theme picked before the engines had their colours does not hold against them; picking one again does.
 const o=page({root:{"data-theme":"engine"}});o.init({dash_theme:"neon"});ok(o.root._a["data-theme"]==="engine","an older pick gives way to the engine's colours: "+o.root._a["data-theme"]);
 o.R(row("theme")+`.set("neon")`);ok(o.root._a["data-theme"]==="neon"&&o.R("S.display.dash_theme_v")==="2","picked again, it holds");
  const q=page();q.init({dash_theme:"<x>"});ok(q.root._a["data-theme"]==="engine","an unknown theme is the first one");}
// --- The opening ---
const gone=p=>p.document.getElementById("intro").classList.contains("gone"),out=p=>p.document.getElementById("intro").classList.contains("out"),run=p=>{for(let i=0;i<p.timers.length;i++){const t=p.timers[i];if(t.f){const f=t.f;t.f=null;f();}}};
ok(/<html[^>]* data-intro="__INTRO__"/.test(html)&&/id="intro"/.test(html)&&/Made by UniqueDreamers<\/p>/.test(html)&&/Claude<\/span>.*Theft<\/span>.*Auto<\/span>/.test(html)&&/<html[^>]* data-mute="__MUTE__"/.test(html)&&/aria-label="VI"/.test(html),"the opening's block, its name and numeral, the host's places for turning it and its sound off");
ok(/prefers-reduced-motion:reduce\)\{\.intro\{display:none\}/.test(html)&&/html\[data-intro="0"\] \.intro\{display:none\}/.test(html),"styles hide the opening turned off and with less motion");
{const p=page({motion:true});
  ok(p.R("INTRO")===true&&!gone(p)&&!out(p),"plays at the start");
  ok(p.sent.some(m=>m.cmd==="init"),"the page asks the host while it plays: "+JSON.stringify(p.sent.map(m=>m.cmd)));
  const t=p.timers.find(t=>t.f&&t.ms>=2500&&t.ms<=4500);ok(!!t,"ends by itself after about three seconds: "+p.timers.map(t=>t.ms));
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
// --- The background video ---
const U="http://ctavideo.localhost/background.mp4?v=1-10",has=p=>p.document.body.classList.contains("hasvid");
ok(/<video[^>]* id="vid"[^>]* muted[^>]* loop/.test(html)&&!/<video[^>]*(autoplay|controls| src=)/.test(html),"the video element: muted, looped, nothing loaded by itself");
{const p=page(),v=p.ids.vid;p.init({});
  ok(!has(p)&&!v.log.length&&p.R(row("vid")+".isSet()")===false,"no video: the cover, nothing loaded "+v.log);
  p.sent.length=0;p.R(row("vidr")+".act()");ok(!p.sent.some(m=>m.cmd==="reset_video"),"nothing to remove without one");
  p.R(row("vid")+".act()");ok(p.sent.some(m=>m.cmd==="pick_video")&&p.document.getElementById("status").textContent.length>5,"picking asks the host and says so");
  p.host({type:"video",url:U});
  ok(v.src===U&&!v.paused&&v.muted===true&&v.loop===true&&p.document.getElementById("status").textContent==="","picked: loaded and played, muted, looped "+v.log);
  ok(!has(p),"not shown before its first picture");v.onloadeddata();ok(has(p),"shown once it has a picture");
  ok(p.R(row("vid")+".isSet()")===true&&p.R(row("vid")+".val()")===p.R(`T("vidOwn")`),"the row tells it");
  // Down in the taskbar, hidden, and back.
  p.host({type:"shown",on:false});ok(v.paused,"paused while the window is down");p.host({type:"shown",on:true});ok(!v.paused,"played again when it is back");
  p.document.hidden=true;p.fire("visibilitychange");ok(v.paused,"paused while the page is hidden");p.document.hidden=false;p.fire("visibilitychange");ok(!v.paused,"played again when seen");
  // While the game runs: unloaded, the cover's stage over everything; back afterwards.
  p.host({type:"running"});ok(v.paused&&v.src===""&&!has(p)&&v.log.slice(-1)[0]==="load","unloaded while the game runs "+v.log.slice(-4));
  p.host({type:"shown",on:false});p.host({type:"shown",on:true});ok(v.src===""&&v.paused,"nothing played during the game");
  p.host({type:"finished",code:0,seconds:100});ok(v.src===U&&!v.paused,"loaded and played again after the game");v.onloadeddata();ok(has(p),"shown again");
  // Started from the page itself.
  p.R(`sec=0;rcur=SECS[0].rows.findIndex(r=>r.id==="play");play()`);ok(v.src===""&&!has(p),"unloaded as soon as Play is pressed");p.host({type:"idle"});ok(v.src===U,"back when the game did not start");
  // Removed: the picture again.
  p.sent.length=0;p.R(row("vidr")+".act()");ok(p.sent.some(m=>m.cmd==="reset_video"),"removing asks the host");
  p.host({type:"video",url:null});ok(v.src===""&&!has(p)&&p.R("VID")==="","removed: the cover again");}
{const p=page({video:U}),v=p.ids.vid;p.init({});ok(v.src===U&&!v.paused,"a stored video is played at the start");
  const before=p.document.getElementById("status").textContent;v.onerror();
  ok(!has(p)&&v.src===""&&v.paused&&p.document.getElementById("status").textContent===before,"a video that cannot be played: the cover, without a word");
  ok(p.R(row("vid")+".val()")===p.R(`T("vidBad")`),"the row tells it could not be played");
  p.host({type:"shown",on:true});p.host({type:"finished",code:0,seconds:1});ok(v.src==="","not tried again and again");
  p.host({type:"video",url:U+"1"});ok(v.src===U+"1"&&!v.paused,"another one picked is tried");
  for(const l of ["fr","en","es"]){p.R(`S.display.lang="${l}";relang()`);ok(["vid","vidr"].every(id=>{const r=p.R("("+row(id)+")");return r.label&&r.about&&r.val()&&!/^vid[A-Z]/.test(r.label+r.about+r.val());}),l+" video rows' texts");
    ok(p.R(`said("Vidéo refusée : mp4 ou webm.")`).length>5&&(l==="fr")===(p.R(`said("Vidéo non copiée : x")`)==="Vidéo non copiée : x"),l+" host's refusals said in the language");}}
{const p=page({video:U,motion:true}),v=p.ids.vid;p.init({});p.host({type:"running"});ok(v.src==="","a game already running at the start: no video");}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
