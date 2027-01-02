// The release notes: read into headlines, cards and points, ours and the engines', without losing or running anything of their text.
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
const S0=lang=>host({type:"init",settings:{console:"series-s",display:{lang,news_seen:"9.9.9",tour:"done",setup:"done"},overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
const P=src=>{ctx.SRC=src;return JSON.parse(R("JSON.stringify(newsParse(SRC))"));},cut=(t,pl)=>{ctx.IT={t,pl};return JSON.parse(R("JSON.stringify(nwCut(IT))"));};
const J=JSON.stringify,say=e=>(e._t||"")+" "+e.children.map(say).join(" "),shown=()=>say(ids["n-list"]),cls=c=>{const r=[],go=e=>{if(e.className.split(" ").includes(c))r.push(e);e.children.forEach(go);};go(ids["n-list"]);return r;};
S0("fr");
// --- What the notes are made of.
{const p=P("**The first start is long, once.** Let it finish.\n\n**Speed**\n- Native, RTX: the fog takes less. This is the fog alone\n- plain one\n\n**Crashes**\n- **Import your own mods**: a file\n  on two lines\n  - a point below\n\n**Update:** open the launcher.\n");
  ok(p.top.length===1&&p.cards.map(c=>c.h).join()==="Speed,Crashes"&&p.cards.map(c=>c.it.length).join()==="2,2"&&p.n===4&&!p.tiles.length,"lines in bold are cards "+J(p));
  ok(p.cards[1].it[0].t.endsWith("a file on two lines")&&p.cards[1].it[1].sub,"a point on two lines, a point below another");
  ok(p.end.length===1&&p.end[0].t.startsWith("**Update:**"),"the last words apart "+J(p.end));}
{const p=P("- A: one\n- two\n\n## Mods\n* x\n1. first\n### Empty\n## Top\n#### Sub\n+ y\n## Last");
  ok(p.tiles.length===2&&p.cards.map(c=>c.h).join("|")==="Mods|Top · Sub"&&p.n===5,"headlines, then headings of every level "+J(p));
  ok(J(p).includes("Empty")&&J(p).includes("Last")&&J(p).includes("1. first"),"a heading with nothing under it is still there "+J(p));}
{const p=P("- a\n- b");ok(!p.tiles.length&&p.cards.length===1&&!p.cards[0].h,"points alone: one card without a title");}
ok(J(cut("Native, RTX: the fog takes less. This is the fog alone"))===J(["Native, RTX","The fog takes less.","This is the fog alone"]),"a point in three");
ok(J(cut("**Import your own mods**: a `file`, see [the page](https://h/x)"))===J(["Import your own mods","A file, see the page",""]),"its marks taken off");
ok(cut("16:10 sizes, version 2.2.7 of *Auto* and LEONIDA_LIST_CUT")[1]==="16:10 sizes, version 2.2.7 of Auto and LEONIDA_LIST_CUT"&&cut("2 * 3 * 4")[1]==="2 * 3 * 4","what only looks like a mark is kept");
// Nothing is lost, whatever comes: every word of the source is shown, and markup is only text.
{const src="Intro <b>x</b>\n\n| Card | File |\n|---|---|\n| AMD | `a.zip` |\n\n```ini\nkey = *v*  ## not a heading\n```\n> quoted\n***\n## H <script>alert(1)</script>\nlone line\n- <img src=x onerror=alert(2)> text. Second part: here\n\tcontinued\n\nodd ** stars\n- last &amp; one";
  R("newsShow('mandy','t','v')");ctx.SRC=src;R('nwRel($("n-list"),newsParse(SRC))');const out=shown().toLowerCase();
  for(const w of ["intro <b>x</b>","card · file","amd · a.zip","key = *v*  ## not a heading","quoted","h <script>alert(1)</script>","lone line","<img src=x onerror=alert(2)> text.","second part: here continued","odd ** stars","last &amp; one"])ok(out.includes(w),"kept: "+w+" in "+out);
  const html=[];(function go(e){if(e._h)html.push(e._h);e.children.forEach(go);})(ids["n-list"]);ok(!html.length,"never written as HTML "+J(html));R("newsClose()");}
ok(P("").cards.length===0&&P(null).n===0&&P("- ").top.length+P("- ").end.length===1,"an empty text, an empty point");
// --- Our own notes, the same in the three languages.
const shape=[];
for(const lang of ["fr","en","es"]){S0(lang);R("newsOpen()");shape.push(J([cls("nwt")[0].children.length,cls("nwc").map(c=>c.children.length)]));
  ok(R("NEWS")&&!shown().includes("##")&&!shown().includes("•"),lang+": our notes");R("nav('a')");
  const about=R(`SECS.find(s=>s.id==="sys").rows.find(r=>r.id==="news").about()`);ok(!about.includes("##"),lang+": no mark in the line's text");}
ok(new Set(shape).size===1&&shape[0].startsWith("[3,"),"three headlines and the same cards "+shape.join(" "));
// --- An engine's.
for(const lang of ["fr","en","es"]){const T=(k,...a)=>{ctx.A=a;return R(`T("${k}",...A)`);};S0(lang);
  host({type:"engine",installed:true,source:"city-nv",tag:"v1.4",city:true,warm:true,suggest:"city-nv",vodka:{installed:true,tag:"v0.8.1"},mandy:{installed:true,tag:"v2.2.5"},enginehook:{installed:true,tag:"3.3",variant:"amd",runs:[]}});
  host({type:"mandy_latest",tag:"v2.2.7",size:5,newer:true});
  const it=e=>`xsEngItems("${e}").find(x=>x.id==="enews:${e}")`;
  ok(R(it("mandy")+".val()")==="v2.2.5 → v2.2.7"&&R(it("mandy")+".label()")===T("news"),lang+": its line, from and to");
  sent.length=0;R("S.display.news_seen='kept'");R(it("mandy")+".act()");
  ok(R("NEWS")&&sent.some(m=>m.cmd==="engine_notes"&&m.engine==="mandy")&&ids["n-ver"].textContent===T("engChecking"),lang+": asked of the host "+J(sent));
  host({type:"engine_notes",engine:"larp",list:[{tag:"v9",date:"",text:"- no"}],have:"v1"});ok(!shown().trim(),lang+": another engine's answer is not shown");
  host({type:"engine_notes",engine:"mandy",have:"v2.2.5",mine:false,more:true,list:[{tag:"v2.2.7",date:"2027-01-01",text:"**Speed**\n- a\n- b"},{tag:"v2.2.6",date:"",text:""}]});
  ok(ids["n-title"].textContent==="Mandy v2.2.5 → v2.2.7"&&ids["n-ver"].textContent===T("nwV",2)+" · "+T("nwN",2),lang+": from and to, how much "+ids["n-title"].textContent+" | "+ids["n-ver"].textContent);
  const h=cls("nwh");ok(h.length===2&&h[0]._t==="v2.2.7"&&say(h[0]).includes("2027")&&h[1]._t==="v2.2.6",lang+": each version with its date");
  ok([T("nwBy"),T("nwNo"),T("nwMore")].every(x=>shown().includes(x))&&!shown().includes(T("nwLate","v2.2.7")),lang+": a version without notes, older ones left out");
  // The pad: down and up scroll, right and left go from a version to the next, B closes without marking our own notes as seen.
  const u=ids["n-list"];u.scrollTop=0;u.clientHeight=100;u.offsetTop=10;h[0].offsetTop=10;h[1].offsetTop=410;
  R("nav('down')");ok(u.scrollTop===30,lang+": down "+u.scrollTop);R("nav('right')");ok(u.scrollTop===400,lang+": the next version "+u.scrollTop);
  R("nav('right')");ok(u.scrollTop===400,lang+": none after");R("nav('up')");R("nav('left')");ok(u.scrollTop===0,lang+": back to the first "+u.scrollTop);R("nav('up')");ok(u.scrollTop===0&&R("NEWS"),lang+": the top");
  sent.length=0;R("nav('b')");ok(!R("NEWS")&&!sent.some(m=>m.cmd==="save")&&R("S.display.news_seen")==="kept",lang+": closed "+J(sent));
  host({type:"engine_notes",engine:"mandy",have:"",list:[]});ok(!R("NEWS"),lang+": an answer come late opens nothing");
  const ask=(e,m)=>{R(`newsEng("${e}")`);host(Object.assign({type:"engine_notes",engine:e},m));const t=shown();R("newsClose()");return t;};
  ok(ask("mandy",{have:"v2.2.5",list:[{tag:"v2.2.6",date:"",text:"- a"}]}).includes(T("nwLate","v2.2.7")),lang+": the version offered has no notes yet");
  ok(ask("mandy",{have:"",list:[{tag:"v2.2.7",date:"",text:"- a"}]}).includes(T("nwUnk")),lang+": the version installed is not known");
  ok(ask("enginehook",{none:true,list:[]}).includes(T("nwNone")),lang+": an engine without notes");
  ok(ask("larp",{have:"v1.4",list:[]}).includes(T("nwNo")),lang+": nothing published");
  const closed="La source de Vodka ne répond plus : son dépôt est fermé depuis le 22/12/2026. Ni installation ni mise à jour possibles. Un Vodka déjà sur ce PC se reprend par « Rechercher les moteurs déjà installés ».";
  ctx.M=closed;ok(ask("vodka",{error:closed,list:[]}).includes(R("said(M)"))&&(lang==="fr"||R("said(M)")!==closed),lang+": Vodka's source is closed");
  host({type:"mandy_latest",tag:"v2.2.5",size:5,newer:false});R(`newsEng("mandy")`);host({type:"engine_notes",engine:"mandy",have:"v2.2.5",mine:true,list:[{tag:"v2.2.5",date:"2026-12-30",text:"- a"}]});
  ok(ids["n-title"].textContent==="Mandy v2.2.5"&&ids["n-ver"].textContent.startsWith(T("eUpToDate"))&&!shown().includes("v2.2.5 "),lang+": up to date, what it brought "+ids["n-ver"].textContent);R("newsClose()");
}
console.log(bad.length?"FAILED:\n"+bad.join("\n"):"NO PROBLEMS");
