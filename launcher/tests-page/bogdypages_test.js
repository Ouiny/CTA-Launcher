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
  // Mods (lot x-pages, on the launcher's one view): a line per mod with the engines that have it, VIctory Bogdy's own menu said
  // as keeping the achievements, a switch sent by the mod's id, its folder opened, nothing while the game runs.
  host({type:"mods",items:[["Trainer.asi",true]],others:{vodka:[["v.dll",false]],bogdy:[["BogdyMenu.asi",true],["mine.asi",false]]}});
  const F=(p,on)=>({path:p,on,size:1});
  host({type:"modsx_list",running:false,conflicts:[],mods:[
    {id:"trainer",name:"Trainer",kind:"menu",known:true,switchable:true,state:"on",keys:[],engines:{larp:{on:true,files:[F("larp\\mods\\Trainer.asi",true)]}},conflicts:[]},
    {id:"file:v.dll",name:"v.dll",kind:"unknown",known:false,switchable:true,state:"off",keys:[],engines:{vodka:{on:false,files:[F("vodka\\mods\\v.dll",false)]}},conflicts:[]},
    {id:"bogdymenu",name:"BogdyMenu",kind:"menu",known:true,switchable:true,state:"on",keys:[],engines:{bogdy:{on:true,files:[F("bogdy\\bin\\mods\\BogdyMenu.asi",true)]}},conflicts:[]},
    {id:"file:mine.asi",name:"mine.asi",kind:"unknown",known:false,switchable:true,state:"off",keys:[],engines:{bogdy:{on:false,files:[F("bogdy\\bin\\mods\\mine.asi",false)]}},conflicts:[]}],
    achievements:{larp:{on:false,code:"menu",reason:"x",by:["trainer"],without:{on:true,code:"our_file_off"}},vodka:{on:true,code:"none",reason:"",by:[],without:{on:true,code:"engine_keeps"}},
      bogdy:{on:true,code:"own_menu",reason:"x",by:["bogdymenu"],without:{on:true,code:"engine_keeps"}}}});
  const rows=()=>R(`sections().find(s=>s.id==="mods").rows.map(r=>[r.id,typeof r.label==="function"?r.label():r.label,r.val?r.val():""])`);
  let r=rows();const id=r.map(x=>x[0]);
  ok(JSON.stringify(id.filter(x=>/^mx:/.test(x)))===JSON.stringify(["mx:trainer","mx:file:v.dll","mx:bogdymenu","mx:file:mine.asi"])&&!id.some(x=>/^mod:/.test(x))&&["modsall","modsdir","vmods","bmods"].every(x=>id.includes(x)),lang+" rows "+JSON.stringify(id));
  ok(r.every(x=>x[1]&&!/^(mods|bmods|vmods|mod|xm)[A-Z]?[a-z]*$/.test(x[1])),lang+" texts "+JSON.stringify(r.map(x=>x[1])));
  ok(r[2][1]==="BogdyMenu"&&r[2][2]!==r[3][2],lang+" names and states "+JSON.stringify([r[2],r[3]]));
  ok(R(`xmAch("bogdy").t`)===R(`T("xmA_own","BogdyMenu","VIctory Bogdy")`)&&R(`xmAch("bogdy").on`),lang+" the menu that comes with the engine keeps the achievements: "+R(`xmAch("bogdy").t`));
  sent.length=0;R(`sections().find(s=>s.id==="mods").rows[3].act()`);
  ok(sent.some(m=>m.cmd==="modsx_set"&&m.id==="file:mine.asi"&&m.on===true),lang+" switch sent by its id "+JSON.stringify(sent));
  sent.length=0;R(`sections().find(s=>s.id==="mods").rows[1].act()`);ok(sent.some(m=>m.cmd==="modsx_set"&&m.id==="file:v.dll"),lang+" Vodka's too "+JSON.stringify(sent));
  sent.length=0;R(`sections().find(s=>s.id==="mods").rows.find(r=>r.id==="bmods").act()`);ok(JSON.stringify(sent).includes("bogdy\\\\bin\\\\mods"),lang+" its folder opened "+JSON.stringify(sent));
  host({type:"running"});sent.length=0;R(`sections().find(s=>s.id==="mods").rows[3].act()`);ok(!sent.some(m=>m.cmd==="modsx_set"),lang+" nothing sent while the game runs");
  host({type:"finished",code:0,seconds:100});R("RUN=false");
  // Without Larp, the page stays for the engines that are there.
  host(ENGINE(false,true));r=rows();ok(r.some(x=>x[0]==="mx:bogdymenu")&&["vmods","bmods"].every(x=>r.some(y=>y[0]===x))&&!r.some(x=>x[0]==="modsall"||x[0]==="modsdir"),lang+" without Larp "+JSON.stringify(r.map(x=>x[0])));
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
