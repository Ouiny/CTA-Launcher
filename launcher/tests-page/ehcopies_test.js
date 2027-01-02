// EngineHook's own save copies in the Saves page: listed under its name, put back on its saves or exported, no removal offered.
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
  host({type:"engine",installed:true,source:"city",tag:"v1.4",city:true,warm:true,enginehook:{installed:true,tag:"3.3",variant:"amd"}});
  const id="20261231-172829-new-version";
  host({type:"saves",there:true,current:{containers:[],size:9,modified:5,print:"a"},engines:{larp:{there:true,held:true,modified:5,size:9},enginehook:{there:true,held:true,modified:9,size:9}},
    backups:[{id,made:1798738109000,kind:"engine",label:"new-version",title:"t",print:"b",saved:1,engine:"enginehook",size:1373861},
      {id:"2026-12-30_10-00-00",made:1798600000000,kind:"manual",label:"",title:"t",print:"c",saved:1,engine:"",size:5}]});
  const row=`svRows().find(r=>r.id==="svb:${id}")`,txt=c=>R(`(v=>typeof v==="function"?v():v)(${c})`);
  ok(R("!!"+row),lang+": listed");
  ok(/EngineHook/.test(txt(row+".label"))&&txt(row+".val").includes(R('T("svK_engine")'))&&R('T("svK_engine")')!=="svK_engine",lang+": under its name, its kind said "+txt(row+".label")+" / "+txt(row+".val"));
  ok(txt(row+".about").includes(R('T("svEngWhyNew")'))&&/save-copies/.test(txt(row+".about")),lang+": why and where "+txt(row+".about"));
  ok(JSON.stringify(R(row+".opts().map(o=>o[0])"))==='["restore","export"]',lang+": no removal offered");
  ok(JSON.stringify(R(`svRows().find(r=>r.id==="svb:2026-12-30_10-00-00").opts().map(o=>o[0])`))==='["restore","export","delete"]',lang+": ours as before");
  sent.length=0;R(row+'.set("export")');ok(sent.some(m=>m.cmd==="save_export"&&m.id===id),lang+": exported "+JSON.stringify(sent));host({type:"saves_done",did:"save_export",to:"D:\\x",error:null});
  sent.length=0;R(row+'.set("restore")');ok(!sent.length&&R("!!ASK"),lang+": the restore asked first");
  R('askNav("left");askNav("a")');ok(sent.some(m=>m.cmd==="save_restore"&&m.id===id),lang+": restored "+JSON.stringify(sent));
  host({type:"saves_done",did:"save_restore",id,undo:"u",error:null});
  const said=R('said("Suppression non faite : cette copie est celle du moteur, il la gère lui-même.")');
  ok(lang==="fr"||!/Suppression/.test(said),lang+": the refusal said in its language: "+said);
}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
