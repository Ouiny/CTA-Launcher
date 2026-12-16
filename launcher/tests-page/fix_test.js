// The page fixes of the review: no value list, rows closed while the game runs, error/idle, engine guard, LarpCity rows.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
function el(id){const e={id,_t:"",children:[],_q:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},nextSibling:{nodeValue:"?"}};return e;}
const ids={};const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>false};
const sent=[];
const ctx={document,navigator:{language:"fr-FR",getGamepads:()=>[]},window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},addEventListener(){},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx),H=m=>ctx.window.host(m);const bad=[];const ok=(c,w)=>{if(!c)bad.push(w);};
H({type:"init",settings:{console:"series-s",display:{}},root:"C:\\x",running:false});
H({type:"engine",source:"city-amd",tag:"v1.3.0",warm:false,installed:true,city:true,suggest:"larp"});
H({type:"larp_settings",items:[{key:"first_person",label:"",about:"",section:"picture",value:"off",values:[]},{key:"frame_rate",label:"Frame-rate cap",about:"x",section:"picture",value:"60",values:["default","30","40","60"]}]});
const find=id=>{R(`(()=>{for(let i=0;i<SECS.length;i++){const j=SECS[i].rows.findIndex(r=>r.id===${JSON.stringify(id)});if(j>=0){sec=i;rcur=j;zone="list";return;}}throw "no row ${id}";})()`);R("draw()");};
// a key without values: shown, never opened, no recursion
find("first_person");R("enter()");ok(R("zone")==="list","first_person opened");ok(R("SECS[sec].rows[rcur].val()")!=null,"first_person val");
ok(ids["p-text"].textContent.includes("F10"),"first_person about: "+ids["p-text"].textContent);
R('zone="opts";draw()');ok(R("zone")==="list","empty opts not left");
// a listed key opens, and is closed while the game runs
find("frame_rate");R("enter()");ok(R("zone")==="opts","frame_rate does not open");R("back(true)");
const n=sent.length;H({type:"running"});find("frame_rate");R("enter()");ok(R("zone")==="list","frame_rate opens while running");ok(ids.status.textContent.includes("F10"),"closed status: "+ids.status.textContent);
ok(!sent.slice(n).some(m=>m.cmd==="larp_set"),"larp_set sent while running");
// an error while the game runs leaves it running; idle ends a start that failed
H({type:"error",message:"x"});ok(R("RUN")===true,"error stopped the run");
H({type:"finished",entry:null,code:3,asked:false,seconds:200,log:"C:\\l\\play.log"});ok(R("RUN")===false,"finished");ok(/code 3/.test(ids.status.textContent)&&/3 min/.test(ids.status.textContent),"end line: "+ids.status.textContent);
H({type:"running"});H({type:"finished",entry:null,code:1,asked:true,seconds:5,log:""});ok(ids.status.textContent==="","asked stop shows a line: "+ids.status.textContent);
R("RUN=true");H({type:"error",message:"boom"});H({type:"idle"});ok(R("RUN")===false&&ids.status.textContent==="boom","idle after failed start");
// LarpCity: no workers / hold rows; larp-amd: both
ok(!R("SECS.some(s=>s.rows.some(r=>r.id==='wk'||r.id==='hold'))"),"wk/hold shown on LarpCity");
H({type:"engine",source:"larp",tag:"amd-4.6.1",warm:false,installed:true,city:false,suggest:"larp"});
ok(R("SECS.some(s=>s.rows.some(r=>r.id==='wk'))&&SECS.some(s=>s.rows.some(r=>r.id==='hold'))"),"wk/hold missing on larp-amd");
// the armed engine install is dropped once the line is left
H({type:"engine_latest",source:"larp",tag:"amd-9",size:1,test:false});find("engup");R("enter()");ok(R("!!ASK")&&/amd-9/.test(R(`$("a-text").textContent`)),"not asked");R("nav('b')");ok(R("!ASK")&&R("EST")==="","still asked after B");
// the Intel build of ours is not proposed, unless installed
find("engine");ok(!R("SECS[sec].rows[rcur].opts().some(o=>o[0]==='city-arc-cta')"),"arc fork proposed");
// the engines' test versions: off by default, turned on it is kept, saved, and the newest version asked for again
{const row=`SECS.flatMap(s=>s.rows).find(r=>r.id==="engbeta")`;ok(R(`!!${row}`)&&R(`${row}.get()`)==="0"&&R(`${row}.val()`)===R(`T("engBetaOff")`),"beta not off by default");
 sent.length=0;R(`${row}.set("1")`);const cmds=sent.map(m=>m.cmd);
 ok(cmds.includes("save")&&cmds.includes("engine_check")&&sent.every(m=>m.settings.display.engine_beta==="1"),"beta on not saved and checked "+JSON.stringify(cmds));
 ok(R(`${row}.val()`)===R(`T("engBetaOn")`)&&R(`${row}.isSet()`),"beta on not shown");
 H({type:"engine_latest",source:"larp",tag:"city-1.4-rc.1-1",size:1,test:true});ok(R(`SECS.flatMap(s=>s.rows).find(r=>r.id==="engup").val()`).includes(R(`T("engTest")`)),"test version not told");
 R(`${row}.set("0")`);ok(R(`S.display.engine_beta`)==="0","beta not off again");}
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
