// lot refonte: the engine identities (every --eng-* for every engine, Larp's exactly as before), the tokens, and the wipe
// from one engine to the next: it starts on a change, ends on the final engine with nothing left over, is put at once with
// fewer animations, and a change while it plays goes to the live side without a second wipe.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
function el(id){const e={id,_t:"",className:"",children:[],_q:{},_a:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},
  setAttribute(k,v){this._a[k]=String(v)},getAttribute(k){return k in this._a?this._a[k]:null},scrollIntoView(){},nextSibling:{nodeValue:"?"}};return e;}
const ids={},root=el("html");root.lang="";root._a["data-intro"]="0";
const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:root,hasFocus:()=>true};
const sent=[],L={};const nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}};
const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},matchMedia:()=>({matches:false}),
  addEventListener(t,f){(L[t]=L[t]||[]).push(f);},requestAnimationFrame(){},setInterval(){},setTimeout(){return 0},clearTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx),host=m=>ctx.window.host(m);
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);},J=x=>JSON.stringify(x),clear=()=>{sent.length=0;},last=()=>sent[sent.length-1]||{};
const eng=()=>root._a["data-engine"],E=(more)=>Object.assign({type:"engine",source:"city-amd-cta",tag:"city-1.3.1-4",warm:true,installed:true,city:true,suggest:"city-amd",
  xess:{engine:false,installed:false,ultrawide:false,size:1},vodka:{installed:true,tag:"v0.7.5",saves:false,prepared:null},larp_saves:true},more||{});
const BOG=(b)=>Object.assign({installed:false,tag:"",saves:false,prepared:null,amd:true,elsewhere:null},b||{});
const cards=()=>R(`SECS.find(s=>s.id==="eng").rows.filter(r=>r.ecard).map(r=>r.ecard)`),goEng=()=>R(`sec=SECS.findIndex(s=>s.id==="eng");zone="list";rcur=0;shown="";draw()`);
const cardEl=id=>R(`ROWEL.find(d=>d&&d.engine==="${id}")`);
const VTS=[];document.startViewTransition=cb=>{let done;const v={cb,finished:new Promise(r=>{done=r;}),skipped:false,skipTransition(){this.skipped=true;done();}};v.end=()=>done();cb();VTS.push(v);return v;};
const html=fs.readFileSync(__dirname+"/../ui/dash.html","utf8");
// Identities: every engine block, and the shared rule giving every --eng-* from them.
const ENGV=["--eng-a","--eng-b","--eng-ink","--eng-night","--eng-glow","--eng-warm","--eng-sun"],EV={"--eng-a":"--e-a1","--eng-b":"--e-a2","--eng-ink":"--e-ink","--eng-night":"--e-night","--eng-glow":"--e-glow","--eng-warm":"--e-warm","--eng-sun":"--e-sun"};
const shared=(html.match(/\n\[data-engine\]\{(--eng-[^}]*)\}/)||[])[1]||"";
for(const v of ENGV)ok(shared.includes(v+":var("+EV[v]+")"),"shared rule gives "+v);
for(const e of ["larp","vodka","bogdy","mandy","other"]){const b=(html.match(new RegExp('\\[data-engine="'+e+'"\\]\\{(--e-night:[^}]*)\\}'))||[])[1]||"";
  for(const v of Object.values(EV))ok(new RegExp(v+":[^;]+;").test(b),e+" defines "+v);}
// Larp exactly as it was.
ok(html.includes('[data-engine="larp"]{--e-night:#041319;--e-dusk:#0b2f3b;--e-a1:#2ee6d6;--e-a2:#8fb8ff;--e-ok:#b6ff6a;--e-foam:#eefcfd;\r\n  --e-dim:rgba(226,248,250,.68);--e-faint:rgba(226,248,250,.5);--e-glow:46,230,214;--e-warm:143,184,255;--e-shade:4,19,25;--e-deep:5,24,31;--e-lift:9,34,43;\r\n  --e-sky:#020c10;--e-sun:#d6fff9;--e-ink:#03191f;--e-ink2:rgba(3,25,31,.74);\r\n'),"Larp's identity unchanged");
ok(!/\[data-engine="larp"\]\{[^}]*--e-tint/.test(html)&&!/\[data-engine="larp"\]\{[^}]*--e-dark/.test(html),"no tint or darkening for Larp");
// The colours asked: Vodka orange on black, Bogdy red on black, Mandy pink to orange.
ok(/\[data-engine="vodka"\]\{--e-night:#0a0706;[^}]*--e-a1:#ff7a1a/.test(html),"Vodka orange on black");
ok(/\[data-engine="bogdy"\]\{--e-night:#0b0405;[^}]*--e-a1:#ff2a3d/.test(html),"Bogdy red on black");
ok(/\[data-engine="mandy"\]\{[^}]*--e-a1:#ff3d8b;--e-a2:#ff9233/.test(html),"Mandy pink to orange");
// Tokens, and the old band gone.
ok(/--t-wipe:\d+ms/.test(html)&&/html\[data-motion="none"\]\{--t-enter:0s;--t-wipe:0s;--stagger:0s\}/.test(html),"wipe duration token, none with no motion");
ok(!/eflip|eswap/.test(html),"the old change of engine gone");
ok(/@keyframes ewnew\{/.test(html)&&/@keyframes ewnewr\{/.test(html)&&/view-transition-name:ewblade/.test(html),"the wipe's styles");
// The wipe.
host({type:"init",settings:{console:"series-s",display:{lang:"fr"},overrides:{}},root:"C:\\g",running:false});R('ETHEME=""');
host(E({bogdy:BOG({installed:true,tag:"b1"})}));R(`S.display.engine_run="larp";draw()`);ok(eng()==="larp"&&VTS.length===0,"first identity at once "+eng()+" "+VTS.length);
(async()=>{
  R(`engChoose("vodka")`);
  ok(VTS.length===1&&eng()==="vodka"&&root.classList.contains("ewipe")&&!!R("EW"),"a change starts the wipe "+VTS.length+" "+eng());
  ok(!root.classList.contains("ewr"),"to a card on the right: from the left");
  // Changed again while it plays: the live side takes it, no second wipe.
  R(`engChoose("bogdy")`);ok(VTS.length===1&&eng()==="bogdy","a change during the wipe goes to the live side "+VTS.length+" "+eng());
  VTS[0].end();await new Promise(r=>setImmediate(r));
  ok(eng()==="bogdy"&&!root.classList.contains("ewipe")&&!root.classList.contains("ewr")&&!R("EW"),"the wipe ends on the last engine, nothing left over");
  // Back to the left: from the right.
  R(`engChoose("larp")`);ok(VTS.length===2&&root.classList.contains("ewr"),"to a card on the left: from the right");
  VTS[1].end();await new Promise(r=>setImmediate(r));ok(!root.classList.contains("ewr")&&!R("EW"),"ended "+[...root.classList._s]+" "+R("!!EW")+" "+VTS.length);
  // Fewer animations, or none: at once.
  for(const m of ["reduced","none"]){R(`S.display.dash_motion="${m}";motionApply()`);const n=VTS.length;R(`engChoose("vodka")`);
    ok(VTS.length===n&&eng()==="vodka"&&!root.classList.contains("ewipe"),m+": at once");R(`engChoose("larp")`);}
  R(`S.display.dash_motion="full";motionApply()`);
  // The window down, or the game running: at once.
  R("SHOWN=false");let n=VTS.length;R(`engChoose("vodka")`);ok(VTS.length===n&&eng()==="vodka","window down: at once");R("SHOWN=true");
  R("RUN=true");n=VTS.length;R(`S.display.engine_run="larp";engApply()`);ok(VTS.length===n&&eng()==="larp","game running: at once");R("RUN=false");
  // A wipe that never ends is stopped (the safety stop skips it and clears).
  R(`engChoose("mandy")`);ok(R("!!EW"),"a wipe");VTS[VTS.length-1].skipTransition();await new Promise(r=>setImmediate(r));ok(!R("EW")&&!root.classList.contains("ewipe"),"skipped: cleared");
  // Held while unseen.
  host({type:"shown",on:false});ok(root.classList.contains("still"),"held while the window is down");
  host({type:"shown",on:true});ok(!root.classList.contains("still"),"let go when shown");
  console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");})();
