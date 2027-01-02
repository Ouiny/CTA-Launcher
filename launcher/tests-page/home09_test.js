// The 0.9 home screen and shell (lot x-struct: Jouer): the engine on JOUER's plate (only with several engines, stepped by L2 R2
// through those installed, written to `engine_run`; "ask each time" kept in Réglages › Jeu), the state line beside Play, the key line saying what each pad button does on the page
// shown, and the "what's new" panel with its three cards, in the three languages.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8"),html=fs.readFileSync(__dirname+"/../ui/dash.html","utf8");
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
const clear=()=>{sent.length=0;},J=x=>JSON.stringify(x),home=()=>R(`SECS[0].rows.map(r=>r.id).join()`),at=id=>R(`SECS[0].rows.findIndex(r=>r.id==="${id}")`);
const E=(vodka,more)=>Object.assign({type:"engine",source:"city-amd-cta",tag:"city-1.3.1-4",warm:true,installed:true,city:true,suggest:"city-amd",xess:{engine:false,installed:false,ultrawide:false,size:1},vodka,larp_saves:true},more||{});
const shown=id=>ids[id].style.display!=="none",state=()=>[ids["hs-t"].textContent,ids["hs-d"].className];

// The markup: the picture layer, the brand, the sections' keys beside their names and no more on the key line.
ok(/<div class="cover"><\/div><video[^>]* id="vid"/.test(html),"the cover layer under the video");
ok(/<div class="top"><span class="brand"><b aria-label="VI"><svg viewBox="0 0 64 64"[^>]*>.*?<\/svg><\/b><i><\/i>Claude Theft Auto<\/span>/.test(html)&&!/<div class="mark">C<\/div>/.test(html),"the brand: the numeral cut on the slant, then the name; the same mark in the guide");
ok(/tb\.innerHTML='<kbd id="t-l">LB<\/kbd>'/.test(code)&&/insertAdjacentHTML\("beforeend",'<kbd id="t-r">RB<\/kbd>'\)/.test(code),"L1 before the names, R1 after them");
ok(/<div class="hints">/.test(html)&&!/id="k-l"|id="k-r"/.test(html)&&["h-a","h-bk","h-b","h-snd","h-min","h-y"].every(i=>html.includes(`id="${i}"`)),"the key line: the four buttons, each with its text");
ok(/\.row\.on\{background:linear-gradient\(100deg,rgba\(var\(--warm\),\.92\),rgba\(var\(--glow\),\.92\)\)[^}]*color:var\(--on-grad\)\}/.test(html)&&/--on-grad:#1a0714/.test(html),"the selected line: the amber to rose gradient, dark text");
ok(/html\[data-theme="neon"\],[^{]*\{--dim:/.test(html)&&/--night:#0c0716;/.test(html)&&/--flamingo:#ff4fa3;--mango:#ffa34d;--lagoon:#3fe0c5;--foam:#f4eefc;--red:#ff5468;/.test(html),"the first theme's colours");
ok(/\.hside\{[^}]*flex-direction:column;justify-content:flex-end/.test(html),"the right column is a stack from the bottom, room left over what is new");

const WANT={fr:["Jouer","Changer de moteur","Couper le son","Prêt à jouer","Demander","Menyoo Online","Reprendre"],
  en:["Play","Change engine","Mute","Ready to play","Ask","Menyoo Online","Resume"],es:["Jugar","Cambiar de motor","Silenciar","Listo para jugar","Preguntar","Menyoo Online","Continuar"]};
for(const lang of ["fr","en","es"]){const W=WANT[lang];
  host({type:"init",settings:{console:"series-x",display:{lang},overrides:{}},root:"C:\\g",running:false});
  host({type:"game",exe:"C:\\Games\\GTA\\game.exe",ok:true});host(E({installed:false,tag:"",saves:false}));R(`sec=0;rcur=0;zone="list";draw()`);
  // One engine: no control, X is the sound's.
  ok(home()==="play,news",lang+" one engine: "+home());
  ok(ids["h-a"].textContent===W[0]&&ids["h-snd"].textContent===R(`T("xsQuick")`)&&shown("h-bk")&&ids["h-b"].textContent===R(`T("xsMenu")`)&&shown("h-min"),lang+" key line on Jouer (B the menu, X the quick settings): "+[ids["h-a"].textContent,ids["h-snd"].textContent,shown("h-bk")]);
  R(`nav("mute")`);ok(R("XS.kind")==="quick",lang+" X opens the quick settings");R(`nav("mute")`);ok(!R("XS.kind"),lang+" X again closes them");
  const e0=R(`S.display.engine_run||""`);R(`nav("r2")`);ok(R(`S.display.engine_run||""`)===e0,lang+" one engine: R2 changes nothing");
  // State line: ready, with the summary under it.
  ok(state()[0]===W[3]&&state()[1]==="hs-dot",lang+" ready: "+J(state()));ok(ids["sum"].children.length>=1&&ids["sum"].children[0].textContent==="Series X",lang+" summary under the state");
  // Both engines: the plate names the engine, L2 R2 step engine_run through those installed (no line of its own any more).
  host(E({installed:true,tag:"v0.7.5",saves:false}));R(`draw()`);
  ok(home()==="play,news",lang+" both engines: "+home());
  const plate=()=>ids["xp-n"].textContent;
  ok(plate()===R(`T("engRunAsk")`)&&R(`S.display.engine_run||""`)==="",lang+" asks by default: "+plate());
  ok(ids["h-l2t"].textContent===R(`T("xsEngine")`)&&shown("h-l2"),lang+" L2 R2 say they change the engine: "+ids["h-l2t"].textContent);
  clear();R(`nav("r2")`);
  ok(R("S.display.engine_run")==="larp"&&sent.some(m=>m.cmd==="save"&&m.settings.display.engine_run==="larp"),lang+" R2: Larp, saved "+J(sent.map(m=>m.cmd)));
  ok(plate()==="Larp"&&ids["xp-c"].textContent===R(`T("xsOneOf",1,2)`)&&R(`SECS.flatMap(s=>s.rows).find(r=>r.id==="engrun").get()`)==="larp",lang+" told on the plate and in Réglages › Jeu");
  R(`nav("r2")`);ok(R("S.display.engine_run")==="vodka",lang+" R2: Vodka");R(`nav("r2")`);ok(R(`S.display.engine_run`)==="larp",lang+" R2 again: round to Larp");
  R(`nav("l2")`);ok(R("S.display.engine_run")==="vodka",lang+" L2 goes back");
  R(`SECS.flatMap(s=>s.rows).find(r=>r.id==="engrun").set("")`);R(`sec=0;rcur=0;zone="list";rebuild()`);ok(R(`S.display.engine_run`)===""&&plate()===R(`T("engRunAsk")`),lang+" asking set again in Réglages");
  // A start follows the choice: asked with "", straight with an engine.
  R(`S.display.engine_run="vodka"`);clear();R(`play()`);ok(!R("!!ASK")&&sent.some(m=>m.cmd==="launch"&&m.engine===""),lang+" fixed engine: no question "+J(sent.map(m=>m.cmd)));
  host({type:"running"});host({type:"overlay",mode:"home"});
  ok(home()==="play"&&ids["hs-t"].textContent===R(`T("hsRun")`)&&!shown("h-min"),lang+" over the running game: no control, the state says so "+home());ok(shown("h-bk")&&ids["h-b"].textContent===W[6],lang+" over the game B goes back to it: "+ids["h-b"].textContent);
  host({type:"overlay",mode:"none"});host({type:"finished",code:0,seconds:10});R(`RUN=false;S.display.engine_run="";sec=0;rcur=0;draw()`);
  // Another page: B shown, X the quick settings there too.
  R(`go(SECS.findIndex(s=>s.id==="sys"))`);ok(shown("h-bk")&&ids["h-snd"].textContent===R(`T("xsQuick")`)&&ids["h-a"].textContent===R(`T(SECS[sec].rows[rcur].opts?"hChange":"hChoose")`),lang+" key line elsewhere");
  R(`nav("mute")`);ok(R("XS.kind")==="quick"&&R(`S.display.engine_run||""`)==="",lang+" X: the quick settings away from home");R(`nav("mute")`);
  R(`sec=0;rcur=0;zone="list";draw()`);
  // The other states: shaders to prepare, an update, no game.
  host({type:"larp_warm_check",missing:12345,of:20000});ok(state()[0].includes(R(`num(12345)`))&&state()[1]==="hs-dot warn",lang+" shaders: "+J(state()));
  R(`LATER=true;rebuild()`);ok(state()[1]==="hs-dot warn",lang+" still told when put off");host({type:"larp_warm_check",missing:0,of:20000});R(`LATER=false`);
  host({type:"self",version:"0.8.1",tag:"v0.9.0",newer:true});ok(state()[0]===R(`T("hsUpdate")`)&&state()[1]==="hs-dot warn",lang+" update: "+J(state()));
  host({type:"self",version:"0.8.1",tag:"v0.8.1",newer:false});ok(state()[0]===W[3],lang+" up to date again");
  // An update of Larp alone is told when Larp is the engine chosen (or none is), not when Vodka is.
  {const was=R("JSON.stringify(LATEST)"),ids=R("engIds().join()");R(`LATEST={tag:"v9.9.9",size:1};ENG.vodka.prepared={tag:ENG.vodka.tag,mode:"full",shaders:1};S.display.engine_run="vodka";draw()`);ok(state()[0]===W[3],lang+" Larp's update, Vodka chosen ("+ids+"): "+J(state()));
   R(`S.display.engine_run="larp";draw()`);ok(state()[0]===R(`T("hsUpdate")`),lang+" Larp's update, Larp chosen: "+J(state()));R(`S.display.engine_run="";draw()`);ok(state()[0]===R(`T("hsUpdate")`),lang+" Larp's update, none chosen");
   R(`LATEST=${was};delete ENG.vodka.prepared;draw()`);}
  host({type:"game",exe:null,ok:false});ok(state()[0]===R(`T("hsNoGame")`)&&state()[1]==="hs-dot off"&&!home().includes("engsel"),lang+" no game: "+J(state())+" "+home());
  host({type:"game",exe:"C:\\Games\\GTA\\game.exe",ok:true});
  // What's new: the panel is the last line, its three cards the first three points of the notes; A opens the whole window.
  R(`rcur=${at("news")};draw()`);const nd=R(`ROWEL[${at("news")}]`);
  ok(nd.className.includes("hnews")&&ids["hside"].children.includes(nd),lang+" the panel on the right: "+nd.className);
  const cards=(nd.innerHTML.match(/class="card"/g)||[]).length,first=(/<div class="card"><b>([^<]*)<\/b><p>([^<]*)<\/p>/.exec(nd.innerHTML)||[]);
  ok(cards===3&&first[1]===W[5]&&first[2].length>20&&/^[A-ZÀ-Ý]/.test(first[2]),lang+" three cards: "+cards+" "+J(first.slice(1)));
  ok(ids["ver"].textContent===R(`T("verLine","0.8.1")`),lang+" the version in its title");
  ok(ids["h-a"].textContent===R(`T("hChoose")`),lang+" A on the panel");R(`nav("a")`);ok(R("NEWS")===true,lang+" A opens what's new");R(`newsClose()`);
  // From the small actions, ▶ leads to it and ◀ back.
  // Quit is no longer a line of the home screen (B opens the menu there, with Quit).
  ok(!R(`SECS[0].rows.some(r=>r.id==="quit")`)&&!R("HSMALL.includes('quit')"),lang+" no quit line");
  // Every new text in the language.
  for(const k of ["engCtl","engCtlAsk","hEngine","hsReady","hsRun","hsWarm","hsShaders","hsUpdate","hsNoEngine","hsNoGame"])ok(R(`I18N.${lang}.${k}`)&&(lang==="fr"||R(`I18N.${lang}.${k}!==I18N.fr.${k}`)),lang+" text "+k);
  host(E({installed:false,tag:"",saves:false}));
}
if(bad.length){console.log(bad.join("\n"));process.exit(1);}
console.log("NO PROBLEMS");
