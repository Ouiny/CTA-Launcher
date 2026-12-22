// Closing (lot x-close): each window, menu and panel is closed at once for the keys and the pointer, its element kept drawn (xcl, or
// a picture of the panel) for the time of its movement, then put away; opened again meanwhile there is one of it, alive; one
// replacing another in the same press; less motion a fade, none (or Windows asking for less) at once; the engines' wipe; nothing
// left behind (timers, listeners, pictures). The timers and the observer are run by hand here.
const vm=require("vm"),fs=require("fs"),path=require("path");
function page(code,opt){opt=opt||{};const ids={},made=[],anims=[];let q=new Set(),obs=[],listeners=0,now=1000,tid=0;const timers=new Map();
  const touch=e=>obs.forEach(o=>{if(o.on.has(e))q.add(o);});
  function el(id,kid){let cls="",text="";const e={id,children:[],_q:{},_a:{},dataset:{},parentNode:null,scrollTop:0,offsetWidth:0,offsetHeight:0,style:{},nextSibling:{nodeValue:"?"},
      get className(){return cls},set className(v){cls=String(v);touch(e);},
      classList:{contains:c=>cls.split(/\s+/).includes(c),add(...c){const l=cls.split(/\s+/).filter(Boolean);c.forEach(x=>{if(!l.includes(x))l.push(x);});cls=l.join(" ");touch(e);},
        remove(...c){cls=cls.split(/\s+/).filter(x=>x&&!c.includes(x)).join(" ");touch(e);},toggle(c,v){if(v===undefined)v=!this.contains(c);v?this.add(c):this.remove(c);return v;}},
      set textContent(v){text=String(v)},get textContent(){return text},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
      appendChild(c){c.parentNode=e;e.children.push(c);return c},removeChild(c){e.children=e.children.filter(x=>x!==c);c.parentNode=null;return c},remove(){if(e.parentNode)e.parentNode.removeChild(e);},
      cloneNode(){const c=el(e.id);c.className=e.className;c._clone=true;return c;},
      getBoundingClientRect(){const off=id==="panel"&&!e.classList.contains("open");return off?{left:0,top:0,right:0,bottom:0,width:0,height:0}:{left:0,top:0,right:100,bottom:100,width:100,height:100}},
      querySelector(s){return this._q[s]||(this._q[s]=el(""))},querySelectorAll(){return this._clone?[]:this.children},insertAdjacentHTML(){},contains(){return true},
      setAttribute(k,v){this._a[k]=String(v)},removeAttribute(k){delete this._a[k];if(k==="id")e.id="";},getAttribute(k){return k in this._a?this._a[k]:null},scrollIntoView(){},addEventListener(){listeners++;},
      getAnimations(){return anims.filter(a=>a.el===e&&!a.gone)},
      animate(f,o){const a={el:e,f,o,rev:0,gone:false,currentTime:0,playState:"finished",finished:Promise.resolve(),cancel(){a.gone=true},reverse(){a.rev++},pause(){},play(){},finish(){}};anims.push(a);return a;}};return e;}
  const root=el("html");root._a["data-intro"]="0";const frame=el("frame"),get=id=>{if(!ids[id]){ids[id]=el(id);if(id==="page")ids[id].parentNode=frame;}return ids[id];};
  const document={getElementById:get,createElement:()=>el(""),body:Object.assign(el("body"),{appendChild(c){if(c.id)ids[c.id]=c;return c;}}),documentElement:root,hasFocus:()=>true,hidden:false,addEventListener(){listeners++;}};
  const sent=[],ctx={document,navigator:{language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}},window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
    matchMedia:()=>({matches:!!opt.less}),addEventListener(){listeners++;},requestAnimationFrame(){},setInterval(){},setTimeout(f,ms){timers.set(++tid,{f,at:now+(ms||0)});return tid;},clearTimeout(i){timers.delete(i);},
    performance:{now:()=>now},AudioContext:function(){throw 0},getComputedStyle:()=>({getPropertyValue:()=>"",paddingLeft:"0"}),console,
    MutationObserver:function(cb){const o={cb,on:new Set()};obs.push(o);this.observe=e=>o.on.add(e);}};
  ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  // What the browser does once a press is done: the observer told. Then the time going by.
  const flush=()=>{for(let i=0;i<9&&q.size;i++){const l=[...q];q=new Set();l.forEach(o=>o.cb());}};
  const tick=ms=>{flush();const to=now+ms;for(;;){const n=[...timers].filter(([,t])=>t.at<=to).sort((a,b)=>a[1].at-b[1].at)[0];if(!n)break;timers.delete(n[0]);now=n[1].at;n[1].f();flush();}now=to;};
  return {ids,get,frame,sent,anims,root,flush,tick,obs,timers,listeners:()=>listeners,R:c=>{const r=vm.runInContext(c,ctx);flush();return r;},host:m=>{ctx.window.host(m);flush();}};}
const NOW=fs.readFileSync(path.join(__dirname,"dash_script.js"),"utf8"),HTML=fs.readFileSync(path.join(__dirname,"../ui/dash.html"),"utf8");
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const item=(key,section,value,values)=>({key,label:key,about:"",section,value,values});
function feed(p,motion){p.host({type:"init",settings:{console:"series-x",display:{lang:"fr",news_seen:"9.9.9",tour:"done",setup:"done",discord:"1",dash_motion:motion||""},overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
  p.host({type:"engine",source:"city-amd-cta",tag:"city-1.3.1-4",warm:true,installed:true,city:true,suggest:"city-amd",before:false,larp_saves:true,vodka:{installed:true,tag:"v0.7.5",saves:true,prepared:null}});
  p.host({type:"game",exe:"C:\\g\\x.exe",ok:true});p.host({type:"larp_settings",items:[item("upscaler","picture","default",["default","dlss","fsr","xess"]),item("frame_rate","perf","default",["default","60"])]});
  p.host({type:"shots",items:[{name:"a_key.jpg",size:1,at:1},{name:"b_key.jpg",size:1,at:2}],base:"http://x/shot/"});p.host({type:"friends",state:"ok",items:[]});p.R("INTRO=false;sec=0;rcur=0;zone='list';rebuild()");p.tick(5000);}
const cl=(p,id)=>p.get(id).className.split(/\s+/),dying=(p,id)=>cl(p,id).includes("xcl"),live=(p,id)=>cl(p,id).includes("show");
// [what, element, open, close, whether its state is open, the class it keeps while it goes]
const KINDS=[["a question","ask","ask('t','x','',()=>{})","nav('b')","!!ASK"],
  ["the news","news","newsOpen()","newsClose()","NEWS"],["a capture","shotv","shotOpen(0)","nav('b')","SHOTV>=0"],
  ["the launcher's menu","xso","xsMenu()","nav('b')","!!XS.kind","menu"],["the actions","xso","xsShow('acts',{title:'t',items:[{id:'a',label:()=>'a',act(){}}]})","nav('b')","!!XS.kind","acts"],
  ["the quick settings","xso","xsQuick()","nav('mute')","!!XS.kind","quick"],["the friends","xso","xsFriends()","nav('share')","!!XS.kind","friends"],
  ["the copy menu","xso","xsShow('acts',{title:'c',items:[{id:'c',label:()=>'c',act(){}}]})","xsClose(true)","!!XS.kind","acts"],
  ["the skip question","ask","xwSkipAsk()","askEnd(false)","!!ASK"],["the help question","ask","xwHelp()","nav('b')","!!ASK"],
  ["the first start","setup","xwOpen(1)","setupClose(true)","SETUP","xw"],["the engines' block","setup","DET.mode='scan';DET.finds=[];detShow()","detHide()","SETUP","xwd"],
  ["the tour","tour","tourStart(false)","tourEnd()","!!TOUR"]];
for(const [what,id,open,close,state,keep] of KINDS){const p=page(NOW);feed(p);const L=p.listeners();
  p.R(open);ok(live(p,id)&&!dying(p,id)&&p.R(state),what+": opened "+cl(p,id));p.tick(400);
  p.R(close);ok(!p.R(state)&&!live(p,id),what+": closed at once");ok(dying(p,id)&&(!keep||cl(p,id).includes(keep)),what+": still drawn, "+cl(p,id));
  ok(p.anims.some(a=>a.el===p.get(id)&&!a.gone&&a.f[1].opacity===0&&a.o.fill==="forwards"),what+": fades with its dim");
  // The page has the keys at once; a drawing neither cuts the closing nor starts it again.
  if(id!=="tour"&&id!=="setup"){const c=p.R("rcur+zone+sec"),n=p.anims.filter(a=>a.el===p.get(id)).length;p.R("nav('rb')");ok(p.R("rcur+zone+sec")!==c,what+": the next key is the page's");p.R("draw();draw()");
    ok(dying(p,id)&&p.anims.filter(a=>a.el===p.get(id)).length===n,what+": a drawing leaves it alone");}
  p.tick(100);ok(dying(p,id),what+": still going at 100 ms");p.tick(200);ok(!dying(p,id)&&!live(p,id)&&(!keep||keep==="xw"||!cl(p,id).includes(keep)),what+": put away "+cl(p,id));
  ok(!p.anims.some(a=>a.el===p.get(id)&&a.o.fill==="forwards"&&!a.gone),what+": no movement held");
  // Opened again while it closes: one, alive, the closing played back; what was planned for its end does not come.
  p.R(open);p.tick(400);p.R(close);p.tick(60);p.R(open);ok(live(p,id)&&!dying(p,id)&&p.R(state),what+": opened again "+cl(p,id));
  ok(p.anims.some(a=>a.el===p.get(id)&&a.rev===1),what+": played back from where it was");p.tick(1000);ok(live(p,id)&&p.R(state),what+": stays open");
  for(let i=0;i<5;i++){p.R(close);p.tick(30);p.R(open);p.tick(30);}p.R(close);p.tick(1000);ok(!live(p,id)&&!dying(p,id),what+": five times over, put away");
  ok(p.listeners()===L&&p.obs.length===1,what+": no listener added "+(p.listeners()-L));ok([...p.timers.values()].every(t=>!/w\.end|xcGone/.test(String(t.f))),what+": no timer left");
  // Less motion: a shorter fade, nothing moves. None, or Windows asking for less: at once.
  const r=page(NOW);feed(r,"reduced");r.R(open);r.tick(400);r.R(close);const now=r.anims.filter(a=>a.o.fill==="forwards"&&!a.gone);
  ok(dying(r,id)&&now.length===1&&!("transform" in now[0].f[1])&&now[0].o.duration<150,what+": reduced, a fade "+now.length);r.tick(200);ok(!dying(r,id),what+": reduced, gone");
  for(const [how,o,m] of [["none",{},"none"],["Windows",{less:true},""]]){const n=page(NOW,o);feed(n,m);n.R(open);n.tick(400);n.R(close);ok(!live(n,id)&&!dying(n,id),what+": "+how+", at once");}}

// One replacing another in the same press: the menu goes while the question is there; the same window for another menu never closes.
{const p=page(NOW);feed(p);p.R("xsMenu()");p.tick(400);p.R("XS.cur=XS.items.findIndex(x=>x.id==='xs_quit');nav('a')");ok(p.R("!!ASK")&&live(p,"ask")&&dying(p,"xso")&&cl(p,"xso").includes("menu"),"menu to question: both drawn");
  p.R("nav('b')");ok(!p.R("!!ASK")&&dying(p,"ask"),"the question takes the next key");p.tick(400);ok(!dying(p,"ask")&&!dying(p,"xso"),"both put away");
  p.R("xsMenu()");p.tick(400);p.R("nav('mute')");ok(p.R("XS.kind")==="quick"&&live(p,"xso")&&!dying(p,"xso")&&!p.anims.some(a=>a.el===p.get("xso")&&!a.gone&&a.o.fill==="forwards"),"menu to quick settings: the dim stays");
  p.R("nav('b')");p.tick(60);p.R("xsMenu()");ok(live(p,"xso")&&cl(p,"xso").includes("menu")&&!cl(p,"xso").includes("quick"),"another menu while one closes: one window "+cl(p,"xso"));p.tick(500);ok(live(p,"xso")&&!dying(p,"xso"),"it stays");
  p.R("xsClose(true);ask('1','','',()=>ask('2','','',()=>{}))");p.tick(500);p.R("askEnd(true)");ok(p.R("!!ASK")&&live(p,"ask")&&!dying(p,"ask"),"a question after a question: no closing between");}
// A capture keeps its picture until it is out of sight; a window with one answer keeps one.
{const p=page(NOW);feed(p);p.R("shotOpen(0)");p.tick(400);const src=p.get("sv-img").src;p.R("nav('b')");ok(src&&p.get("sv-img").src===src,"the picture is kept while it goes");p.tick(400);ok(p.get("sv-img").src==="","then let go");
  p.R("shotOpen(0)");p.tick(300);p.R("nav('b')");p.tick(40);p.R("shotOpen(1)");p.tick(500);ok(/b_key/.test(p.get("sv-img").src),"opened on another one meanwhile: that one stays");
  p.R("shotClose();tell('t','x')");p.tick(400);p.R("nav('a')");ok(cl(p,"ask").includes("xcone")&&dying(p,"ask"),"one answer while it goes");p.tick(400);p.R("ask('q','','',()=>{});askEnd(false)");ok(!cl(p,"ask").includes("xcone"),"two answers for the next");}
// The engines' wipe: what is going is put away when it starts, nothing starts to go during it. The launcher put down: at once.
{const p=page(NOW);feed(p);p.R("xsMenu()");p.tick(400);p.R("nav('b')");ok(dying(p,"xso"),"going");p.R("document.documentElement.classList.add('ewipe')");ok(!dying(p,"xso"),"the wipe puts it away");
  p.R("xsMenu()");p.R("nav('b')");ok(!dying(p,"xso"),"during the wipe: at once");p.R("document.documentElement.classList.remove('ewipe');SHOWN=false;xsMenu()");p.R("nav('b')");ok(!dying(p,"xso"),"unseen: at once");
  p.R("SHOWN=true;OVER='home';ask('t','','',()=>{})");p.R("OVER='none';askEnd(false)");ok(!dying(p,"ask"),"the window given back to the game: at once");}
// The values of a line (Réglages): the page is drawn without them at once, a picture of them goes over it; one at most.
{const p=page(NOW);feed(p);const ghosts=()=>p.frame.children.filter(c=>/\bxcg\b/.test(c.className));
  const open=()=>p.R("zone='opts';ocur=0;vals();draw()");p.R("sec=SECS.findIndex(s=>s.tab==='set'&&s.rows.some(r=>r.id==='frame_rate'));rcur=SECS[sec].rows.findIndex(r=>r.id==='frame_rate');zone='list';draw()");
  open();ok(p.get("panel").classList.contains("open")&&!ghosts().length,"values open");p.R("back()");ok(p.R("zone")==="list"&&!p.get("panel").classList.contains("open"),"values: closed at once");
  ok(ghosts().length===1&&!ghosts()[0].children[0].id,"values: one picture going, without the ids "+ghosts().length);p.R("draw();rebuild()");ok(ghosts().length===1,"values: a drawing leaves it alone");p.tick(400);ok(!ghosts().length,"values: gone");
  open();p.R("back()");p.tick(50);open();ok(!ghosts().length&&p.get("panel").classList.contains("open"),"values: opened again, no picture left");p.R("back()");p.R("goTab('mods')");ok(!ghosts().length,"values: another page, gone with it");p.tick(400);
  p.R("sec=SECS.findIndex(s=>s.id==='bench');rcur=0;zone='list';draw();XP.bview='more';draw()");p.R("XP.bview='';draw()");ok(!p.get("xp-more").classList.contains("show")&&ghosts().length===1,"the history: a picture going "+ghosts().length);p.tick(400);ok(!ghosts().length,"the history: gone");
  p.R("S.display.dash_motion='none';XP.bview='more';draw();XP.bview='';draw()");ok(!ghosts().length,"no motion: no picture");}
// The focus frame: after a closing its next place is taken at once.
{const p=page(NOW);feed(p);p.R("xsMenu()");p.tick(400);p.R("nav('b')");ok(p.R("XC.snap")===true,"the frame: at once");p.R("xfPlace()");ok(p.R("XC.snap")===false,"once only");}
// The styles: a closing element is drawn, out of the pointer's way.
{const css=HTML.slice(0,HTML.lastIndexOf("<script>"));ok(/\.xcl,\.xcl \*,\.xcg,\.xcg \*\{pointer-events:none!important\}/.test(css)&&/\.news\.xcl,\.setup\.xcl\{display:flex\}\.xso\.xcl,\.tour\.xcl\{display:block\}/.test(css),"the styles");}
console.log(bad.length?"PROBLEMS:\n"+bad.slice(0,40).join("\n"):"NO PROBLEMS");
