// VIctory Bogdy in the Mods and Storage pages: its mods listed and switched as Larp's, its folder, its sizes on disk.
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
for(const lang of ["fr","en","es"]){
  host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});
  const ENGINE=(larp,bogdy)=>({type:"engine",installed:larp,source:"city",tag:"v1.4",city:true,warm:true,vodka:{installed:true,tag:"v0.8.1",saves:false},bogdy:{installed:bogdy,tag:"v3.0.0",saves:false}});
  host(ENGINE(true,true));
  host({type:"mods",items:[["Trainer.asi",true]],others:{vodka:[["v.dll",false]],bogdy:[["BogdyMenu.asi",true],["mine.asi",false]]}});
  const rows=()=>R(`sections().find(s=>s.id==="mods").rows.map(r=>[r.id,r.grp||"",typeof r.label==="function"?r.label():r.label,r.val()])`);
  let r=rows();
  ok(JSON.stringify(r.map(x=>x[0]))===JSON.stringify(["modsall","mod:Trainer.asi","modsdir","mod:vodka/v.dll","vmods","mod:bogdy/BogdyMenu.asi","mod:bogdy/mine.asi","bmods"]),lang+" rows "+JSON.stringify(r.map(x=>x[0])));
  ok(r[3][1]==="modsVodka"&&r[5][1]==="modsBogdy"&&!r[4][1]&&!r[6][1]&&!r[7][1],lang+" each engine's mods under its name "+JSON.stringify(r.map(x=>x[1])));
  ok(r.every(x=>x[2]&&!/^(mods|bmods|vmods|mod)[A-Z]?[a-z]*$/.test(x[2])||/\.(asi|dll)$/.test(x[2])),lang+" texts "+JSON.stringify(r.map(x=>x[2])));
  ok(r[5][2]==="BogdyMenu.asi"&&r[5][3]!==r[6][3]&&/1/.test(r[7][3])&&/2/.test(r[7][3]),lang+" names, states and count "+JSON.stringify([r[5],r[6],r[7]]));
  const about=i=>R(`(a=>typeof a==="function"?a():a)(sections().find(s=>s.id==="mods").rows[${i}].about)`);
  ok(about(5).startsWith(R(`T("modAboutBM")`))&&!about(6).startsWith(R(`T("modAboutBM")`))&&!/modAboutBM|bmodsAbout/.test(about(5)+about(7)),lang+" the menu that comes with the engine is said: "+about(5));
  sent.length=0;R(`sections().find(s=>s.id==="mods").rows[6].act()`);
  ok(sent.some(m=>m.cmd==="mod_toggle"&&m.engine==="bogdy"&&m.name==="mine.asi"),lang+" toggle sent with its engine "+JSON.stringify(sent));
  sent.length=0;R(`sections().find(s=>s.id==="mods").rows[3].act()`);ok(sent.some(m=>m.cmd==="mod_toggle"&&m.engine==="vodka"&&m.name==="v.dll"),lang+" Vodka's too "+JSON.stringify(sent));
  sent.length=0;R(`sections().find(s=>s.id==="mods").rows[7].act()`);ok(JSON.stringify(sent).includes("bogdy\\\\bin\\\\mods"),lang+" its folder opened "+JSON.stringify(sent));
  host({type:"running"});sent.length=0;R(`sections().find(s=>s.id==="mods").rows[6].act()`);ok(!sent.some(m=>m.cmd==="mod_toggle"),lang+" nothing sent while the game runs");
  host({type:"finished",code:0,seconds:100});
  // Without Larp, the page stays for the engines that are there.
  host(ENGINE(false,true));r=rows();ok(JSON.stringify(r.map(x=>x[0]))===JSON.stringify(["mod:vodka/v.dll","vmods","mod:bogdy/BogdyMenu.asi","mod:bogdy/mine.asi","bmods"]),lang+" without Larp "+JSON.stringify(r.map(x=>x[0])));
  host(ENGINE(true,true));
  // Storage: the engine, what is in its folder and the cache its own launcher filled, under its name.
  host({type:"storage",engine:1000,vodka:null,bogdy:3000,bogdy_cache:{path:"C:\\u\\VIctoryBogdy\\bogdy-cache",size:5000},items:[
    {id:"bogdy\\logs",kind:"logs",state:"other",size:41,engine:"bogdy"},{id:"bogdy\\bin_avant_maj",kind:"engine",state:"old",size:2900,engine:"bogdy"}]});
  const st=R(`sections().find(s=>s.rows.some(r=>r.id==="st_engine")).rows.filter(r=>/^st[_:]/.test(r.id)).map(r=>[r.id,r.grp||"",typeof r.label==="function"?r.label():r.label,r.val(),!!r.act,typeof r.about==="function"?r.about():r.about])`);
  ok(JSON.stringify(st.map(x=>x[0]))===JSON.stringify(["st_engine","st_bogdy","st:bogdy\\logs","st:bogdy\\bin_avant_maj","st_bogdy_cache","st_all"]),lang+" storage rows "+JSON.stringify(st.map(x=>x[0])));
  ok(st[1][1]==="bogdyHead"&&R(`T("bogdyHead")`)==="VIctory Bogdy"&&/v3\.0\.0/.test(st[1][3])&&!st[1][4]&&st[2][4]&&st[3][4]&&!st[4][4],lang+" what may go and what stays "+JSON.stringify(st.map(x=>[x[1],x[3],x[4]])));
  ok(st[4][5].includes("bogdy-cache")&&st.every(x=>x[2]&&!/^st[A-Z]/.test(x[2])&&!/^st[A-Z]/.test(x[5]||"")),lang+" texts "+JSON.stringify(st.map(x=>x[2])));
  const cats=R(`vStCats().map(c=>[c[0],c[2]])`);
  ok(JSON.stringify(cats)===JSON.stringify([["bogdy",5000],["rest",1000+3000+41+2900]])&&R(`T("vStCat_bogdy")`)!=="vStCat_bogdy",lang+" the bar counts its cache "+JSON.stringify(cats));}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
