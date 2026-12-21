// The new look's foundations (lot x-fond): the glyphs drawn for the pad in use, the key bar's gestures on each page, the top
// bar kept from one drawing to the next, and an error's notice that stays where a plain one goes by itself.
// Stub as in pad_test.js, its timers kept so the notice's own can be run.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
function el(id){const e={id,_t:"",className:"",children:[],_q:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},
  nextSibling:{nodeValue:"?"}};return e;}
const ids={};const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>true};
const timers=[];
const sent=[];const nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}};
const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},addEventListener(){},requestAnimationFrame(){},setInterval(){},
  setTimeout(f,ms){timers.push({f,ms});return timers.length;},clearTimeout(n){if(timers[n-1])timers[n-1].f=null;},performance:{now:()=>0},AudioContext:function(){throw 0},console,Promise};
ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx),host=m=>ctx.window.host(m),J=x=>JSON.stringify(x);
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
host({type:"init",settings:{console:"series-x",display:{lang:"fr"},overrides:{}},root:"C:\\g",running:false});
host({type:"engine",source:"city-amd",tag:"v1.4",warm:true,installed:true,city:true,suggest:"city-amd"});

// 1. The glyphs follow the pad: a DualSense (either kind) its shapes, an Xbox pad its letters, the keyboard its keys.
const pad=k=>{R(`padKind=${J(k)};hints(padKind);signs();`);return {a:ids["k-a"].innerHTML,b:ids["k-b"].innerHTML,x:ids["k-x"].innerHTML,y:ids["k-y"].innerHTML,l:(ids["t-l"]||{}).innerHTML||"",pl:ids["xk-l"].innerHTML};};
for(const k of ["ps","ps4"]){const g=pad(k);
  ok(/M8\.1 8\.1l7\.8 7\.8/.test(g.a)&&/<circle cx="12" cy="12" r="4\.8"/.test(g.b)&&/<rect x="7\.7"/.test(g.x)&&/M12 6\.6l5\.2 9H6\.8z/.test(g.y),k+": cross, circle, square, triangle");
  ok(/>L1<\/text>/.test(g.pl)&&!/>LB</.test(g.pl),k+": L1 for the pages");ok(R("xg('l2')").includes(">L2<")&&R("xg('share')").includes("M12 15.5v-7"),k+": L2 and Create");}
{const g=pad("xbox");ok(/>A<\/text>/.test(g.a)&&/>B<\/text>/.test(g.b)&&/>X<\/text>/.test(g.x)&&/>Y<\/text>/.test(g.y)&&/>LB<\/text>/.test(g.pl),"xbox: A B X Y, LB");
  ok(R("xg('r2')").includes(">RT<")&&R("xg('share')").includes('<rect x="10"'),"xbox: RT and View");
  ok(!/M8\.1 8\.1/.test(g.a),"xbox: no PlayStation shape");}
{const g=pad("key");ok(/class="kc">Entrée</.test(g.a)&&/class="kc">Échap</.test(g.b)&&/class="kc">M</.test(g.x)&&/class="kc">R</.test(g.y)&&/class="kc">A</.test(g.pl),"keyboard: its keys: "+g.a);
  ok(!/<svg/.test(g.a),"keyboard: no pad drawing");}
ok(R(`padKind="";xgPad()`)==="kb"&&R(`padKind="ps4";xgPad()`)==="ds"&&R(`padKind="xbox";xgPad()`)==="xb","the kinds of glyphs");
ok(R(`padKind="ps";tk("a")`).includes("M8.1 8.1")&&R(`padKind="key";tk("a")`).includes("Entrée"),"the tour's signs: drawn for a pad, keys for the keyboard");
R(`padKind="ps";hints(padKind);signs();`);
ok(ids["k-a"].classList.contains("xg")&&ids["k-b"].classList.contains("xg"),"the key bar's signs marked as glyphs");

// 2. The key bar on each page: ✕ naming the focused action, ○ where it does something, △ where there are actions, □ the quick
// settings, L1 R1 for the pages (lot x-struct gave △ and □ their meaning: they are no longer shown apart).
const bar=()=>R("xfBar()").map(([b,w])=>b+":"+w);
const go=(t,r)=>{R(`sec=tabSec(${J(t)});zone="list";rcur=${r||0};shown="";draw();`);return bar();};
let b=go("home");
ok(b[0]==="a:"+ids["h-a"].textContent&&b.some(x=>x==="lr:Pages")&&b.some(x=>x.startsWith("x:"))&&b.findIndex(x=>x.startsWith("x:"))<b.indexOf("lr:Pages"),"home: "+J(b));
ok(ids["h-pg"]&&ids["h-pg"].style.display===""&&ids["h-pgt"].textContent==="Pages","home: the pages' gesture shown");
for(const t of ["eng","set","saves"]){const i=R(`tabSec(${J(t)})`);if(i<0)continue;b=go(t);
  ok(b[0]==="a:"+ids["h-a"].textContent&&b.includes("b:"+ids["h-b"].textContent)&&b.includes("lr:Pages"),t+": "+J(b));}
// In a line's values the ✕ words change with the zone, the bar keeps its order.
R(`sec=tabSec("set");zone="list";rcur=0;shown="";draw();`);const a0=ids["h-a"].textContent;
ok(J(bar().map(x=>x.split(":")[0]))===J(["a","b","x","lr","l2"]),"settings: ✕ ○ □ L1R1 L2R2 in order: "+J(bar()));
// The pages' gesture leaves when the game runs over the launcher with a single page shown (or none): only where it does something.
R(`const s0=SECS;SECS=SECS.filter(s=>s.tab==="home");sec=0;shown="";draw();`);
ok(!bar().some(x=>x.startsWith("lr:"))&&ids["h-pg"].style.display==="none","one page: no Pages gesture: "+J(bar()));
R(`SECS=s0;rebuild();`);
host({type:"running"});R(`sec=0;zone="list";draw();`);b=bar();
ok(!b.some(x=>x.startsWith("y:")),"running: no actions (△) shown on Jouer: "+J(b));
host({type:"exited",code:0});

// 3. The top bar kept: drawing again, choosing a value, news from the host keep its very nodes; the language changes them.
R(`sec=tabSec("home");zone="tabs";draw();`);
const kids=()=>ids.tabs.children.slice();const k0=kids();
ok(k0.length>3&&k0.filter(c=>c.className==="tab").length===R("tabsShown().length"),"the tabs: "+k0.length);
R("rebuild()");R("draw()");host({type:"engine",source:"city-amd",tag:"v1.4",warm:true,installed:true,city:true,suggest:"city-amd"});
const k1=kids();ok(k1.length===k0.length&&k1.every((c,i)=>c===k0[i]),"same nodes after rebuild and host news");
R(`goTab("set")`);const k2=kids();ok(k2.every((c,i)=>c===k0[i]),"same nodes after a change of page");
R(`S.display.lang="en";relang();`);const k3=kids();ok(k3[0]!==k0[0]&&k3[0].textContent==="Play","new nodes for another language: "+k3[0].textContent);
R(`S.display.lang="fr";relang();`);

// 4. Notices: a plain line goes after a while; an error's stays (marked) until it is clicked or another page is opened.
timers.length=0;R(`setStatus("saved")`);const st=ids.status;
ok(!st.classList.contains("err")&&!st.classList.contains("gone"),"plain notice shown");
const mine=timers.filter(t=>t.ms===6000&&t.f);ok(mine.length===1,"plain notice: one timer: "+mine.length);mine.forEach(t=>t.f());
ok(st.classList.contains("gone")&&st.textContent===R(`T("saved")`),"plain notice gone, its text kept for what reads it");
timers.length=0;host({type:"error",message:"Impossible d'écrire le fichier"});
ok(st.classList.contains("err")&&!st.classList.contains("gone")&&!timers.some(t=>t.ms===6000&&t.f),"error stays, no timer");
R("draw()");R("rebuild()");ok(st.classList.contains("err")&&!st.classList.contains("gone"),"error still there after drawings");
st.onclick();ok(st.classList.contains("gone")&&!st.classList.contains("err"),"error acknowledged by a click");
host({type:"error",message:"Impossible d'écrire le fichier"});ok(st.classList.contains("err"),"error again");
R(`goTab("eng")`);ok(st.classList.contains("gone"),"error put away when another page is opened");
// A line written just before the refusal sound is an error too; another notice takes an error's place.
R(`$("status").textContent="Rien à faire ici";SND.no();`);ok(st.classList.contains("err"),"refusal sound: error");
timers.length=0;R(`setStatus("saved")`);ok(!st.classList.contains("err")&&timers.some(t=>t.ms===6000&&t.f),"a plain notice replaces it, and goes");
// The language changed: the line is translated in place, not a new notice.
R(`setStatus("saved")`);const n0=R("XN");R(`S.display.lang="en";relang();S.display.lang="fr";relang();`);ok(R("XN")===n0,"relang keeps the notice");

// 5. Its styles: only transform, opacity and filter move (colours change without movement); nothing under less motion.
{const html=fs.readFileSync(__dirname+"/../ui/dash.html","utf8"),css=html.slice(html.indexOf("/* lot x-fond */"),html.indexOf("/* end lot x-fond */"));
  const props=[...css.matchAll(/transition:([^;}]+)/g)].flatMap(m=>m[1].split(",").map(x=>x.trim().split(" ")[0])).filter(x=>x!=="none"&&x!=="none!important");
  ok(css.length>2000&&props.length&&props.every(x=>["transform","opacity","filter","background","color"].includes(x)),"x-fond transitions on "+props.join());
  ok(/html\[data-motion="reduced"\],html\[data-motion="none"\]\{--t-hov:0ms;--t-focus:0ms/.test(css)&&/\.page\.notr,\.page\.notr \*/.test(css),"less motion: no hover, no glide; a page drawn in place does not move");
  ok(/--ok:#7fe0a0;--warn:#ffb35c;--bad:#ff6b6b;--info:#9ec9ff/.test(css)&&/--tx1:rgba\(255,255,255,\.95\);--tx2:rgba\(255,255,255,\.70\);--tx3:rgba\(255,255,255,\.48\)/.test(css),"fixed state colours and three text levels");
  const n=(html.match(/\/\* lot x-fond \*\//g)||[]).length;ok(n===2,"two x-fond blocks (styles, script): "+n);}

if(bad.length){console.log("FAILED:\n"+bad.join("\n"));process.exitCode=1;}else console.log("NO PROBLEMS");
