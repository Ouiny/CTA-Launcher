// The shared save on the Saves page (lot m-savecommune): its lines after the automatic copy's when the host tells its state,
// the warning the first time it is turned on, the state line for each case, the safety copy and its advice, the copies made for
// it listed apart and restored into their engine, and at a start the question asked once the start is over, answered by the
// next launch message. Stubbed document as in saves_test.js.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
function el(id){const e={id,_t:"",className:"",children:[],_q:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},
  nextSibling:{nodeValue:"?"}};return e;}
const ids={};const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>true};
const sent=[],L={};const nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}};
const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
  addEventListener(t,f,o){(L[t]=L[t]||[]).push({f,cap:o===true||!!(o&&o.capture)});},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx),host=m=>ctx.window.host(m);
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const NOW=Date.UTC(2026,11,21,17,0,0);
const cur={containers:[{name:"SARC0015",size:300000,modified:NOW}],size:300000,modified:NOW,print:"x"};
const st=(on,engines,safety)=>({on,safety:!!safety,min:600,keep:10,last:{engine:"larp",seconds:720,end:NOW},engines});
const saves=(share,backups)=>({type:"saves",there:true,current:cur,backups:backups||[],engines:{larp:{there:true,held:true,...cur},vodka:{there:true,held:true,...cur}},share});
const rows=()=>R(`sections().find(s=>s.id==="saves").rows.map(r=>[r.id,typeof r.label==="function"?r.label():r.label,r.val?r.val():"",typeof r.about==="function"?r.about():r.about,r.grp||""])`);

// A line's value chosen as the pad's choice does (its rows taken fresh: the section draws its cards apart).
const pick=(id,v)=>R(`sections().find(s=>s.id==="saves").rows.find(r=>r.id===${JSON.stringify(id)}).set(${JSON.stringify(v)})`);
const val=id=>(rows().find(r=>r[0]===id)||[])[2];
for(const lang of ["fr","en","es"]){
  sent.length=0;R("SAVES=null;SVASK=false;SVBUSY='';SVARM=null;SHCH='';SHQ=null;if(ASK)askEnd(false);");
  host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});
  host({type:"engine",installed:true,source:"city-amd-cta",tag:"city-1.4.0",city:true,warm:true,vodka:{installed:true,tag:"0.8.1",saves:true}});
  // An older host (no share): the Saves rows as before.
  host(saves(undefined));
  ok(!rows().some(r=>/^sv_(share|safety)/.test(r[0])),lang+" nothing without the host's state");
  // Off by default: the option, its state, the advice, the safety copy, no copy yet; after the automatic copy's lines.
  host(saves(st(false,{larp:{state:"off"},vodka:{state:"off"}})));
  let r=rows(),rid=r.map(x=>x[0]),k=rid.indexOf("sv_keep");
  ok(JSON.stringify(rid.slice(k+1,k+6))===JSON.stringify(["sv_share","sv_share_state","sv_share_tip","sv_safety","sv_sfnone"]),lang+" rows "+JSON.stringify(rid));
  ok(r.filter(x=>/^sv_(share|safety|sf)/.test(x[0])).every(x=>x[1]&&x[3]&&!/\bsv[A-Z_]|undefined|\{\d\}/.test(x[1]+x[2]+x[3])),lang+" texts "+JSON.stringify(r.filter(x=>/^sv_(share|safety|sf)/.test(x[0]))));
  ok(r.find(x=>x[0]==="sv_share")[4]==="svShGrp"&&r.find(x=>x[0]==="sv_sfnone")[4]==="svSfCopies",lang+" grouped");
  ok(val("sv_share_state")===R(`T("svShOff")`),lang+" off said");
  // Turned on: the warning first; its first answer changes nothing, the second turns it on once and for all.
  sent.length=0;pick("sv_share","1");
  ok(R("!!ASK")&&R(`$("a-text").textContent`)===R(`T("svShWarn")`)&&R(`S.display.save_share`)!=="1",lang+" warned before");
  R("nav('a')");ok(R("!ASK")&&R(`S.display.save_share`)!=="1",lang+" the first answer keeps it off");
  pick("sv_share","1");R("nav('left');nav('a')");
  ok(R(`S.display.save_share`)==="1"&&R(`S.display.save_share_seen`)==="1"&&sent.some(m=>m.cmd==="save")&&sent.some(m=>m.cmd==="saves"),lang+" on: "+JSON.stringify(sent));
  pick("sv_share","");ok(R(`S.display.save_share`)===""&&!R("!!ASK"),lang+" off at once");
  pick("sv_share","1");ok(!R("!!ASK")&&R(`S.display.save_share`)==="1",lang+" no warning the second time");
  // Each state, for the engine chosen to start.
  R(`S.display.engine_run="vodka"`);
  const line=e=>{host(saves(st(true,{larp:{state:"none",why:"own"},vodka:e})));return val("sv_share_state");};
  ok(line({state:"same",from:"larp"})===R(`T("svShSame")`),lang+" up to date");
  const t=line({state:"take",from:"larp",played:720,saved:NOW});ok(/Larp/.test(t)&&/12/.test(t)&&/Vodka/.test(t),lang+" take: "+t);
  const s=line({state:"short",from:"larp",played:240,saved:NOW});ok(/Larp/.test(s)&&/4/.test(s),lang+" short: "+s);
  const c=line({state:"conflict",from:"larp",why:"played",played:720,saved:NOW,to_saved:NOW,to_played:60});ok(/Larp/.test(c)&&/Vodka/.test(c),lang+" conflict: "+c);
  ok(/Vodka/.test(line({state:"kept",from:"larp"})),lang+" kept");
  ok(line({state:"none",why:"history"})===R(`T("svShNone")`),lang+" no history");
  // No engine chosen ("ask each time"): the engine with the most to say.
  R(`S.display.engine_run=""`);host(saves(st(true,{larp:{state:"none",why:"own"},vodka:{state:"short",from:"larp",played:300}})));
  ok(/Larp/.test(val("sv_share_state")),lang+" without a chosen engine: "+val("sv_share_state"));
  ok(!rows().some(x=>x[0]==="sv_share_tip"),lang+" no advice with the shared save on");
  // The safety copy turned on; the advice goes when it is on, shared save off.
  pick("sv_share","");pick("sv_safety","1");ok(R(`S.display.save_safety`)==="1",lang+" safety on");
  host(saves(st(false,{larp:{state:"off"},vodka:{state:"off"}},true)));ok(!rows().some(x=>x[0]==="sv_share_tip"),lang+" advice gone with the safety copy");
  // The copies made for it: apart, under their engine, out of the general list; restored into that engine after a question.
  const B=[{id:"2026-12-21_17-00-00_vodka_share",made:NOW,kind:"share",label:"Larp",engine:"vodka",size:300000,print:"a",saved:NOW,title:"7952987A"},
    {id:"2026-12-21_16-00-00_larp_safety",made:NOW-36e5,kind:"safety",label:"Larp",engine:"larp",size:300000,print:"b",saved:NOW,title:"7952987A"},
    {id:"2026-12-20_10-00-00",made:NOW-9e7,kind:"auto",label:"",size:300000,print:"c",saved:NOW,title:"7952987A"}];
  host(saves(st(false,{larp:{state:"off"},vodka:{state:"off"}}),B));r=rows();rid=r.map(x=>x[0]);
  ok(rid.includes("svs:2026-12-21_17-00-00_vodka_share")&&rid.includes("svs:2026-12-21_16-00-00_larp_safety")&&!rid.includes("svb:2026-12-21_17-00-00_vodka_share")&&rid.includes("svb:2026-12-20_10-00-00"),lang+" lists "+JSON.stringify(rid));
  ok(r.find(x=>x[0]==="svb:2026-12-20_10-00-00")[4]==="svCopies"&&!rid.includes("sv_sfnone"),lang+" the general list keeps its heading");
  const vs=r.find(x=>x[0]==="svs:2026-12-21_17-00-00_vodka_share");ok(/Vodka/.test(vs[1])&&/Larp/.test(vs[3])&&!/svK_/.test(vs[2]),lang+" whose: "+JSON.stringify(vs));
  sent.length=0;pick("svs:2026-12-21_17-00-00_vodka_share","restore");ok(R("!!ASK")&&/Vodka/.test(R(`$("a-text").textContent`))&&!sent.some(m=>m.cmd==="save_restore"),lang+" asked first");
  R("nav('left');nav('a')");ok(sent.some(m=>m.cmd==="save_restore"&&m.id==="2026-12-21_17-00-00_vodka_share"),lang+" restore asked");
  host({type:"saves_done",did:"save_restore",id:"2026-12-21_17-00-00_vodka_share"});
  // Only share/safety copies: the general list says it has none.
  host(saves(st(false,{larp:{state:"off"},vodka:{state:"off"}}),B.slice(0,2)));ok(rows().some(x=>x[0]==="sv_nocopy"&&x[4]==="svCopies"),lang+" none in the general list");
  // At a start: taken, said in one line.
  host({type:"share_done",from:"larp",to:"vodka",played:720,backup:"x"});const said1=R(`$("status").textContent`);ok(/Larp/.test(said1)&&/12/.test(said1),lang+" taken said: "+said1);
  host({type:"share_done",from:"larp",to:"vodka",error:"Sauvegarde commune non faite : la copie ne correspond pas à l'original"});
  ok(lang==="fr"||!/non faite/.test(R(`$("status").textContent`)),lang+" failure in the language: "+R(`$("status").textContent`));
  // A conflict: asked once the start is over, with both sides; each answer starts again carrying it.
  for(const [path,answer] of [[["left","a"],"take"],[["right","a","left","a"],"keep"],[["right","a","right","a"],"later"]]){
    R("RUN=true");sent.length=0;
    host({type:"share_ask",from:"larp",to:"vodka",why:"played",a:{saved:NOW,played:720},b:{saved:NOW-6e5,played:300}});
    ok(!R("!!ASK"),lang+" not while the start is under way");
    host({type:"idle"});ok(R("!!ASK")&&/Larp/.test(R(`$("a-text").textContent`))&&/Vodka/.test(R(`$("a-text").textContent`))&&/12/.test(R(`$("a-text").textContent`)),lang+" asked: "+R(`$("a-text").textContent`));
    path.forEach(k=>R(`nav(${JSON.stringify(k)})`));
    const l=sent.filter(m=>m.cmd==="launch");ok(l.length===1&&l[0].share===answer&&l[0].engine==="vodka",lang+" "+answer+": "+JSON.stringify(sent));
    host({type:"idle"});sent.length=0;R("RUN=false");R(`play("vodka")`);ok(sent.filter(m=>m.cmd==="launch").every(m=>!m.share),lang+" the answer goes with one start only");host({type:"idle"});}
  // B on the question: nothing started.
  R("RUN=true");host({type:"share_ask",from:"larp",to:"vodka",a:{saved:NOW,played:720},b:{saved:NOW,played:0}});host({type:"idle"});sent.length=0;R("nav('b')");
  ok(!sent.some(m=>m.cmd==="launch")&&!R("!!ASK"),lang+" cancelled");
  host({type:"safety_done",error:"Aucune sauvegarde à copier."});ok(R(`$("status").textContent`).length>10,lang+" safety failure said");}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
