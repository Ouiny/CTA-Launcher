// The pad at the start: a press right after the page starts moves it, with the opening playing (the press that skips it
// does nothing else), turned off, cut short by a key, or not played for less motion; the pad's loop survives an error in
// what a press does; and the pad drives the page while the host says its window is the active one, before the web view
// has the keyboard.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
function el(id){const e={id,_t:"",className:"",children:[],_q:{},_a:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{setProperty(){}},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},
  setAttribute(k,v){this._a[k]=String(v)},getAttribute(k){return k in this._a?this._a[k]:null},removeAttribute(k){delete this._a[k]},scrollIntoView(){},nextSibling:{nodeValue:"?"}};return e;}
let ids;
// A fresh page with a DualSense plugged in: `root` what the host wrote on <html>, `motion` whether motion is welcome,
// `focus` what document.hasFocus() says. frame() runs the pad's next look as the browser would.
function page(o){o=o||{};ids={};const root=el("html");Object.assign(root._a,o.root||{});let focus=o.focus!==false;
  const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:root,hasFocus:()=>focus,hidden:false};
  const v=ids.vid=el("vid");Object.assign(v,{paused:true,play(){return {catch(){}};},pause(){},load(){}});
  const pad={id:"DualSense Wireless Controller (STANDARD GAMEPAD Vendor: 054c Product: 0ce6)",connected:true,axes:[0,0,0,0],buttons:Array.from({length:17},()=>({pressed:false}))};
  const sent=[],L={},timers=[];let raf=[];
  const ctx={document,navigator:{language:"fr-FR",getGamepads:()=>[pad],keyboard:{getLayoutMap:()=>({then(){}})}},window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
    addEventListener(t,f,c){(L[t]=L[t]||[]).push({f,cap:c===true||!!(c&&c.capture)});},requestAnimationFrame(f){raf.push(f);},setInterval(){},
    setTimeout(f,ms){timers.push({f,ms});return timers.length;},clearTimeout(i){if(timers[i-1])timers[i-1].f=null;},performance:{now:()=>0},AudioContext:function(){throw 0},console:{log(){},error(){}},
    matchMedia:()=>({matches:o.motion===false})};
  document.addEventListener=ctx.addEventListener;ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  const R=c=>vm.runInContext(c,ctx);
  const frame=()=>{const f=raf;raf=[];f.forEach(g=>g());return raf.length;};
  const press=b=>{pad.buttons[b].pressed=true;frame();pad.buttons[b].pressed=false;frame();};
  return {R,sent,pad,frame,press,setFocus:f=>{focus=f;},timers,host:m=>ctx.window.host(m),
    init:(d,more)=>ctx.window.host(Object.assign({type:"init",settings:{console:"series-s",display:d||{},overrides:{}},root:"C:\\g",running:false,played:0},more||{})),
    fire(t,e){e=Object.assign({stopped:false,preventDefault(){},stopPropagation(){this.stopped=true},stopImmediatePropagation(){this.stopped=true}},e||{});
      for(const l of (L[t]||[]).filter(l=>l.cap).concat((L[t]||[]).filter(l=>!l.cap))){if(e.stopped)break;l.f(e);}return e;}};}
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const DOWN=13,CROSS=0;
// The page's own loop: its first look before the host answers, then the host's answer, then the pad's.
const start=(o,d)=>{const p=page(o);p.frame();p.init(d);p.host({type:"pad",pads:[{kind:"ps",level:80,wired:true}]});p.frame();p.R(`sec=0;rcur=0;zone="list";draw()`);return p;};

// The opening plays: the first press skips it and does nothing else, the next one moves the page.
{const p=start({});ok(p.R("INTRO")===true,"the opening plays");
  p.press(CROSS);ok(p.R("INTRO")===false&&!p.sent.some(m=>m.cmd==="launch"),"the press that skips it does not press Play: "+JSON.stringify(p.sent.map(m=>m.cmd)));
  p.press(DOWN);ok(p.R("rcur")===1,"the pad drives the page right after the opening: "+p.R("rcur"));
  ok(p.R("padKind")==="ps","the pad named: "+p.R("padKind"));}
// Ended by itself while the pad was untouched.
{const p=start({});p.timers.forEach(t=>{if(t.f&&t.ms>=2000){const f=t.f;t.f=null;f();}});ok(p.R("INTRO")===false,"ends by itself");
  p.press(DOWN);ok(p.R("rcur")===1,"after the opening ended by itself: "+p.R("rcur"));}
// Turned off: the first press is the page's.
{const p=start({root:{"data-intro":"0"}},{dash_intro:"0"});ok(p.R("INTRO")===false,"turned off");
  p.press(DOWN);ok(p.R("rcur")===1,"opening off, first press: "+p.R("rcur"));}
// Less motion asked: not played, the first press is the page's.
{const p=start({motion:false});ok(p.R("INTRO")===false,"less motion: not played");
  p.press(DOWN);ok(p.R("rcur")===1,"less motion, first press: "+p.R("rcur"));}
// Cut short by a key: the pad works at once afterwards.
{const p=start({});p.fire("keydown",{key:"Enter",keyCode:13});ok(p.R("INTRO")===false,"a key skips it");
  p.press(DOWN);ok(p.R("rcur")===1,"pad after a key skipped it: "+p.R("rcur"));}
// An error in what a press does no longer stops the pad for the rest of the session.
{const p=start({root:{"data-intro":"0"}});p.R(`{const d0=nav;let once=1;nav=function(k){if(once){once=0;throw new Error("drawn from odd data");}return d0(k);};}`);
  p.press(DOWN);ok(p.frame()===1,"the loop goes on after an error");p.press(DOWN);ok(p.R("rcur")===1,"the next press works: "+p.R("rcur"));}
// The window active but the web view without the keyboard yet (document.hasFocus() false): the host's word is enough.
{const p=start({root:{"data-intro":"0"},focus:false});p.press(DOWN);ok(p.R("rcur")===0,"neither the page nor the window has the front: no move");
  p.host({type:"focused",on:true});p.press(DOWN);ok(p.R("rcur")===1,"window active: the pad moves the page "+p.R("rcur"));
  p.host({type:"focused",on:false});p.press(DOWN);ok(p.R("rcur")===1,"window left for the game: no move");}
{const p=page({root:{"data-intro":"0"},focus:false});p.frame();p.init({},{focused:true});p.frame();p.R(`sec=0;rcur=0;zone="list";draw()`);
  p.press(DOWN);ok(p.R("rcur")===1,"active at the start, told with init: "+p.R("rcur"));}
// A window shown or uncovered under a still pointer sends a move: the pad stays the device shown; a real move names the mouse.
{const p=start({root:{"data-intro":"0"}});p.press(DOWN);ok(p.R("USED")==="ps","pad in use");
  p.fire("mousemove",{screenX:500,screenY:300});ok(p.R("USED")==="ps","a first move in place does not take it: "+p.R("USED"));
  p.fire("mousemove",{screenX:500,screenY:300});ok(p.R("USED")==="ps","a move without moving does not take it");
  p.fire("mousemove",{screenX:520,screenY:300});ok(p.R("USED")==="key","the mouse moved: keyboard and mouse shown");}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
