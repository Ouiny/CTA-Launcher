// Apparence (in Système): the colour theme is put on the page's root when chosen and when the settings arrive, and saved.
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
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
