const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
function el(id){const e={id,_t:"",children:[],_q:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},nextSibling:{nodeValue:"?"}};return e;}
const ids={};const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>false};
const sent=[];
// The launcher's music: the player's file played in a loop behind the menus, silent while the game runs or the window is down.
const made=[];function Audio(){const a={paused:true,volume:1,loop:false,src:"",plays:0,play(){this.paused=false;this.plays++;},pause(){this.paused=true;},removeAttribute(){this.src="";},load(){}};made.push(a);return a;}
const ticks=[];
const ctx={document,navigator:{language:"fr-FR",getGamepads:()=>[]},window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},addEventListener(){},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
ctx.Audio=Audio;ctx.setInterval=f=>{ticks.push(f);return ticks.length;};ctx.clearInterval=()=>{};
ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx),H=m=>ctx.window.host(m);const bad=[];const ok=(c,w)=>{if(!c)bad.push(w);};
const run=()=>{for(let i=0;i<200;i++)ticks[ticks.length-1]();};
const U="http://ctavideo.localhost/music.mp3?v=1-2";
H({type:"init",settings:{console:"series-s",display:{}},root:"C:\\x",running:false});
ok(made.length===0,"no music, nothing made");
const row=id=>`SECS.flatMap(s=>s.rows).find(r=>r.id==="${id}")`;
ok(R(`${row("mus")}.val()`)===R(`T("vidNone")`)&&R(`${row("musv")}.get()`)==="40","rows without music: "+R(`${row("mus")}.val()`));
sent.length=0;R(`${row("mus")}.act()`);ok(sent.some(m=>m.cmd==="pick_music"),"pick asked");
H({type:"music",url:U});const a=made[0];
ok(made.length===1&&a.src===U&&a.loop&&!a.paused&&a.volume===0,"played from silence, in a loop");run();
ok(Math.abs(a.volume-.24)<1e-9,"faded in to 40 %: "+a.volume);ok(R(`${row("mus")}.val()`)===R(`T("musOwn")`),"row says own");
R(`${row("musv")}.set("100")`);run();ok(Math.abs(a.volume-.6)<1e-9&&sent.some(m=>m.cmd==="save"&&m.settings.display.music_vol==="100"),"volume kept: "+a.volume);
H({type:"running"});run();ok(a.paused&&a.volume===0,"silent while the game runs");
H({type:"finished",entry:null,code:0,asked:true,seconds:5,log:""});run();ok(!a.paused&&Math.abs(a.volume-.6)<1e-9,"back after the game");
H({type:"shown",on:false});run();ok(a.paused,"silent while the window is down");H({type:"shown",on:true});run();ok(!a.paused,"back with the window");
R(`${row("musv")}.set("0")`);run();ok(a.paused&&R(`${row("musv")}.val()`)===R(`T("musMute")`),"volume 0 is silence");R(`${row("musv")}.set("40")`);run();
a.onerror();ok(R("MBAD")&&R(`${row("mus")}.val()`)===R(`T("musBad")`)&&a.paused,"a file that cannot be played is given up");
sent.length=0;R(`${row("musr")}.act()`);ok(sent.some(m=>m.cmd==="reset_music"),"removal asked");H({type:"music",url:null});
ok(R("MUS")===""&&R(`${row("mus")}.val()`)===R(`T("vidNone")`),"removed");const n=made.length;R("draw()");ok(made.length===n,"nothing made without music");
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
