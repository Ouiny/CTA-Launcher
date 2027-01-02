// The drawn Clavier section of the console page (keyboard and mouse), run against a stubbed document (stub as in kb_test.js),
// fed with the host's real answer for a copy of the installed bindings.ini (kb_real.json).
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
function fire(t,p){const e=Object.assign({stop:false,prevented:false,preventDefault(){this.prevented=true},stopPropagation(){this.stop=true}},p);
  for(const l of (L[t]||[]).filter(l=>l.cap).concat((L[t]||[]).filter(l=>!l.cap))){if(e.stop)break;l.f(e);}return e;}
const key=(code,keyCode,k)=>fire("keydown",{code,keyCode,key:k||""});
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const last=()=>sent[sent.length-1]||{},clear=()=>{sent.length=0;},J=x=>JSON.stringify(x);
const K=c=>R(`KEYS.findIndex(k=>k.code==="${c}")`),kk=c=>R(`(k=>({leg:k.leg,small:k.small,name:k.name,acts:k.acts}))(KEYS[${K(c)}])`);
const at=c=>R(`KCH=-1;KC=${K(c)};zone="list";draw();`),N=k=>R(`nav("${k}")`),info=()=>[ids["ki-t"].textContent,ids["ki-x"].textContent];
const sysRow=id=>`SECS.find(s=>s.id==="sys").rows.find(r=>r.id==="${id}")`,T=x=>R(`(v=>typeof v==="function"?v():v)(${x})`);
const engRow=id=>`SECS.find(s=>s.id==="eng").rows.find(r=>r.id==="${id}")`;
const opts=()=>R(`${engRow("engine")}.opts()`);
for(const lang of ["fr","en","es"]){
// nothing installed, NVIDIA
host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});
host({type:"engine",source:"",tag:"",warm:false,installed:false,suggest:"city-nv"});
// Lot x-fin: Jouer with no engine has one button that opens the engines' screen; Larp's line there names the build, and Moteurs' card installs it.
let e={sub:R(`xwWho("larp")`)};if(lang==="fr")console.log("home:",J(e));
ok(/· CTA Larp fork/.test(e.sub)&&!/Arc/.test(e.sub),lang+" install sub nv "+e.sub);
clear();R(`EST=""`);R(`engCardAct("larp")`);ok(last().cmd==="detect"&&last().engine==="larp",lang+" looked for first");host({type:"detected",engine:"larp",finds:[],capped:false});R(`askEnd(true)`);ok(J(last())===J({cmd:"engine_update",source:"city-nv-cta"})||last().source==="city-nv-cta",lang+" install posts fork "+J(last()));
// installed AMD fork
host({type:"init",settings:{console:"series-s",display:{lang,larp_source:"city-amd-cta"},overrides:{}},root:"C:\\g",running:false});
host({type:"engine",source:"city-amd-cta",tag:"city-1.3.0-2",warm:true,installed:true,city:true,suggest:"city-amd"});
let o=opts();if(lang==="fr")console.log("amd:",J(o),T(engRow("engine")+".val"));
ok(o.length===2&&o[0][0]==="city-amd-cta"&&o[0][1]==="CTA Larp fork"&&o[0][2]==="city-1.3.0-2"&&o[1][0]==="city-amd",lang+" amd opts");
ok(T(engRow("engine")+".val")==="CTA Larp fork",lang+" amd val");
// Arc: warning
host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});
host({type:"engine",source:"city-arc",tag:"v1.3.0-arc",warm:false,installed:true,city:true,suggest:"city-arc"});
o=opts();if(lang==="fr")console.log("arc:",J(o));
ok(o[0][0]==="city-arc-cta"&&/Arc/.test(o[0][2])&&o[1][2]==="v1.3.0-arc",lang+" arc opts");
ok(/Arc/.test(T(engRow("engine")+".about").split("\n\n")[1]||""),lang+" arc about");
// old engine installed (larp-amd): still listed, third
host({type:"engine",source:"larp",tag:"v4.6.1",warm:false,installed:true,city:false,suggest:"city-amd"});
o=opts();ok(o.length===3&&o[2][0]==="larp"&&o[2][2]==="v4.6.1",lang+" old listed "+J(o));
// unknown card
host({type:"engine",source:"",tag:"",warm:false,installed:false,suggest:"larp"});
o=opts();ok(o[0][0]==="cta"&&o[1][0]==="larp",lang+" unknown card "+J(o));
// news
const n=T(sysRow("news")+".about");ok(/^Launcher 1\.1\.0 \(b[êe]ta\)\n\n•/.test(n)&&n.split("\n").length>=7,lang+" news");ok(T(sysRow("news")+".val")==="0.8.1",lang+" version");
host({type:"self",version:"0.8.1",tag:"v0.8.1"});ok(T(sysRow("news")+".val")==="0.8.1",lang+" version self");
// the launcher's own beta versions: off until asked for, then kept and checked again at once
ok(T(sysRow("selfbeta")+".get")==="0"&&!R(sysRow("selfbeta")+".isSet()"),lang+" betas off");sent.length=0;R(sysRow("selfbeta")+'.set("1")');
ok(R("S.display.launcher_beta")==="1"&&T(sysRow("selfbeta")+".get")==="1"&&sent.map(m=>m.cmd).join()==="save,self_check",lang+" betas asked for: "+J(sent.map(m=>m.cmd)));R(sysRow("selfbeta")+'.set("0")');
// quit row over a running game
host({type:"init",settings:{console:"series-s",display:{lang},overrides:{}},root:"C:\\g",running:false});
host({type:"engine",source:"city-amd-cta",tag:"t",warm:true,installed:true,city:true,suggest:"city-amd"});host({type:"game",ok:true,exe:"C:\\g\\x.exe"});
// quitting: no line on the home screen any more; its B (and the key line's entry) opens the launcher's menu (lot x-struct, the
// mockup's ○ Menu), whose last entry asks first, then quits
ok(!R('SECS[0].rows.some(r=>r.id==="quit")'),lang+" no quit line");
const hb=()=>ids["h-b"].textContent,qt={fr:"Menu",en:"Menu",es:"Menú"}[lang],quitAt=()=>R('XS.items.findIndex(x=>x.id==="xs_quit")'),qa={fr:"Quitter le launcher ?",en:"Quit the launcher?",es:"¿Salir del launcher?"}[lang];
clear();R('sec=0;zone="list";rcur=0;draw()');ok(hb()===qt,lang+" key line says quit: "+hb());
R('nav("b")');ok(R("XS.kind")==="menu"&&!R("!!ASK"),lang+" B opens the launcher's menu");R(`XS.cur=${quitAt()};nav("a")`);
ok(R("!!ASK")&&R('$("a-title").textContent')===qa&&!J(sent).includes('"quit"'),lang+" its Quit asks first: "+R('$("a-title").textContent'));
R("nav('a')");ok(R("!ASK")&&!J(sent).includes('"quit"'),lang+" the default answer cancels "+J(sent));
R(`nav("b");XS.cur=XS.items.findIndex(x=>x.id==="xs_quit");nav("a");nav("left");nav("a")`);ok(last().cmd==="quit",lang+" confirmed quits "+J(last()));
clear();R('$("h-bk").onclick()');ok(R("XS.kind")==="menu",lang+" the key line's entry opens the menu too");R("nav('b')");ok(R("!XS.kind")&&!J(sent).includes('"quit"'),lang+" B closes the menu");
R('sec=1;zone="list";rcur=0;draw()');ok(hb()==={fr:"Retour",en:"Back",es:"Atrás"}[lang],lang+" B is back elsewhere");clear();R('nav("b")');ok(R("sec")===1&&R("zone")==="groups"&&R("!ASK"),lang+" B goes to the groups");R('nav("b")');ok(R("sec")===0&&R("!ASK"),lang+" B goes home");
host({type:"running"});host({type:"overlay",mode:"home"});R('sec=0;zone="list";draw()');
ok(hb()===R('T("resume")'),lang+" over the quick menu B resumes: "+hb());clear();R('nav("b")');ok(R("!ASK")&&J(sent).includes('"overlay"')&&!J(sent).includes('"quit"'),lang+" resumes "+J(sent));
host({type:"overlay",mode:"none"});R('sec=0;zone="list";draw()');const l0=hb();if(lang==="fr")console.log("B running:",l0);ok(lang!=="fr"||l0==="Fermer le jeu",lang+" label running");
// (the running stage covers the page then: the quit action itself, as the key line's entry would call it)
clear();R('homeQuit()');ok(R("!!ASK")&&!J(sent).includes("stop_game")&&!J(sent).includes('"quit"'),lang+" first press asks "+J(sent));
R("nav('a')");ok(R("!ASK")&&!J(sent).includes("stop_game"),lang+" the first answer cancels "+J(sent));
R('homeQuit();askNav("left");askNav("a")');ok(J(last()).includes("stop_game"),lang+" confirmed stops "+J(last()));
host({type:"finished",code:0,seconds:100});R("draw()");ok(hb()===qt,lang+" back to quit");
}
// the window of what's new: at the first start of a version, closed by A, not shown again
{const news=()=>ids["news"].classList.contains("show");
host({type:"init",version:"0.8.1",settings:{console:"series-s",display:{lang:"fr"},overrides:{}},root:"C:\\g",running:false});
ok(news()&&R("NEWS"),"news opens at first start");ok(ids["n-title"].textContent==="Launcher 1.1.0 (bêta)"&&/^Nouveautés · .* 46$/.test(ids["n-ver"].textContent)&&ids["n-list"].children[0].className==="nwt"&&ids["n-list"].children[1].children.length===7,"news content "+ids["n-ver"].textContent+" "+ids["n-list"].children.length);
clear();R(`nav("down")`);ok(news(),"other keys do nothing");R(`nav("a")`);ok(!news()&&J(sent).includes('"news_seen":"0.8.1"'),"A closes and notes it "+J(sent).slice(0,200));
host({type:"init",version:"0.8.1",settings:{console:"series-s",display:{lang:"fr",news_seen:"0.8.1"},overrides:{}},root:"C:\\g",running:false});ok(!news(),"not shown again");
host({type:"init",version:"0.8.2",settings:{console:"series-s",display:{lang:"fr",news_seen:"0.8.1"},overrides:{}},root:"C:\\g",running:false});ok(news(),"shown for the next version");R(`nav("b")`);ok(!news(),"B closes");
host({type:"init",version:"0.8.1",settings:{console:"series-s",display:{lang:"fr"},overrides:{}},root:"C:\\g",running:true});ok(!news(),"not over a running game");
host({type:"init",version:"0.8.1",settings:{console:"series-s",display:{lang:"fr",news_seen:"0.8.1"},overrides:{}},root:"C:\\g",running:false});
host({type:"engine",source:"city-amd-cta",tag:"t",warm:true,installed:true,city:true,suggest:"city-amd"});host({type:"game",ok:true,exe:"C:\\g\\x.exe"});
R(`sec=0;draw()`);ok(ids["ver"].textContent==="Version 0.8.1","version on the Play screen "+ids["ver"].textContent);
const row=R(`(r=>r&&({l:r.label(),s:r.sub()}))(SECS[0].rows.find(r=>r.id==="news"))`);ok(row&&row.l==="Nouveautés"&&row.s==="Version 0.8.1","news line "+J(row));
R(`SECS[0].rows.find(r=>r.id==="news").act()`);ok(news(),"opens from the Play screen");R(`nav("a")`);
R(`SECS.find(s=>s.id==="sys").rows.find(r=>r.id==="news").act()`);ok(news(),"opens from System");R(`nav("b")`);ok(!news(),"closed");}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
