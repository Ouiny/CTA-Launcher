// The engines' own logos: shown where the host found one on this PC, and only a PNG it sent as data.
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
const S0=lang=>host({type:"init",settings:{console:"series-s",display:{lang,news_seen:"9.9.9",tour:"done",setup:"done"},overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
const P=src=>{ctx.SRC=src;return JSON.parse(R("JSON.stringify(newsParse(SRC))"));},cut=(t,pl)=>{ctx.IT={t,pl};return JSON.parse(R("JSON.stringify(nwCut(IT))"));};
const J=JSON.stringify,say=e=>(e._t||"")+" "+e.children.map(say).join(" "),shown=()=>say(ids["n-list"]),cls=c=>{const r=[],go=e=>{if(e.className.split(" ").includes(c))r.push(e);e.children.forEach(go);};go(ids["n-list"]);return r;};
S0("fr");
{const im={_u:undefined,classList:ids["x"]?null:el("").classList};
  ok(R("typeof ELOGO")==="object"&&R("Object.keys(ELOGO).length")===0,"none before the host tells");
  host({type:"engine_logos",logos:{bogdy:"data:image/png;base64,AAAA",mandy:"https://example.org/x.png",larp:7,vodka:"data:image/svg+xml;base64,AAAA"}});
  ok(R("Object.keys(ELOGO).join()")==="bogdy","only a PNG sent as data is kept: "+R("Object.keys(ELOGO).join()"));
  ctx.IM=im;R("engLogo(IM,'bogdy')");ok(im.src==="data:image/png;base64,AAAA"&&im.classList.contains("has"),"an engine with a logo shows it");
  R("engLogo(IM,'larp')");ok(!im.classList.contains("has"),"an engine without one shows none (its name is written)");
  host({type:"engine_logos"});ok(R("Object.keys(ELOGO).length")===0,"a message without logos clears them");
  R("engLogo(null,'bogdy')");}
// The shortcut line: asks the host once, says what came of it.
{sent.length=0;R("SECS.forEach(s=>s.rows.forEach(r=>{if(r.id==='shortcut')globalThis.SC=r;}))");ok(R("typeof SC")==="object"&&R("SC.val()")===R("T('scGo')"),"the shortcut line is there");
  R("SC.act()");ok(sent.filter(m=>m.cmd==="shortcut").length===1&&R("SC.val()")===R("T('scBusy')"),"asked of the host "+JSON.stringify(sent));
  R("SC.act()");ok(sent.filter(m=>m.cmd==="shortcut").length===1,"not asked twice while it is made");
  host({type:"shortcut",ok:true});ok(R("SC.val()")===R("T('scDone')"),"made, and said");
  host({type:"shortcut",ok:false,error:"x"});ok(R("SC.val()")===R("T('scNo')"),"not made, and said");}
const html=fs.readFileSync(__dirname+"/../ui/dash.html","utf8");
ok(/<img id="echip-l" alt="">/.test(html)&&/\.xelogo\.has\{display:block\}/.test(html),"the chip and the tile have a place for it");
ok(!/data:image\/png;base64,[A-Za-z0-9+\/]{200}/.test(html),"no engine logo is shipped in the page");
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
