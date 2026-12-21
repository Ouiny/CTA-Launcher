// The Benchmark page drawn from sample runs: the engines side by side with their bars and the best marked when the settings
// match, what differs named instead when they do not, the run compared by default and picked, the empty states, and a timed
// benchmark started through the usual start (its minutes in the "launch" message) and told over the game.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
function page(){const ids={};
  function el(id){const e={id,_t:"",className:"",children:[],_q:{},_a:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
    style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
    appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},
    setAttribute(k,v){this._a[k]=v;},scrollIntoView(){},nextSibling:{nodeValue:"?"}};return e;}
  const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>true};
  const sent=[],nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}};
  const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},addEventListener(){},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},
    AudioContext:function(){throw 0},getComputedStyle:()=>({getPropertyValue:()=>"#123456",paddingLeft:"0"}),console};
  ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  return {ids,sent,R:c=>vm.runInContext(c,ctx),host:m=>ctx.window.host(m)};}
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);},J=x=>JSON.stringify(x);
const SET={console:"series-s",output:"2560x1440",render:"1712x960",upscaler:"fsr",mode:"quality",fg:"fsr",fg_factor:2,rt:true};
const run=(engine,at,o)=>Object.assign({id:engine+"-"+at.replace(/\D/g,""),engine,kind:"session",at,seconds:600,samples:120,fps:{median:40,mean:40.5,low10:33,worst:30},
  shown:80,gap:60,cpu_ms:2.2,draws:7800,setup:Object.assign({},SET)},o||{});
// Larp and Vodka installed, then the runs sent.
function feed(p,lang,vodka){p.host({type:"init",settings:{console:"series-s",display:{lang,news_seen:"9.9.9",tour:"done"},overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
  p.host({type:"engine",source:"city-amd-cta",tag:"v1.4",warm:true,installed:true,vodka:vodka===false?{installed:false,tag:"",saves:false}:{installed:true,tag:"v0.8.1",saves:true}});
  p.host({type:"game",exe:"C:\\g\\x.exe",ok:true});}
// Lot x-partie: the comparison of before is the page's « Détails et mesure libre » view (△), opened here.
const open=p=>p.R("sec=SECS.findIndex(s=>s.id==='bench');zone='list';rcur=0;if(typeof XP!=='undefined')XP.bview='more';draw()");
// Larp and Vodka here: one engine VIrage can run (it is off for Larp for now), so no line for "all of them".
const CONTROLS="bn_eng,vr_tool,vr_go,vr_stats,vr_track,bn_dur,bn_go";
const T=(p,k,...a)=>p.R("T("+[k,...a].map(J).join(",")+")");
const rows=p=>p.ids["v-bcmp"].children.filter(c=>/\bbnrow\b/.test(c.className)&&!/bnhd/.test(c.className));
const cells=row=>row.children.filter(c=>/^bncell/.test(c.className));

for(const lang of ["fr","en","es"]){
  // 1. Asked once when the page opens, read meanwhile; nothing kept yet: what to do.
  {const p=page();feed(p,lang);p.sent.length=0;open(p);
    ok(p.R("SECS[sec].id")==="bench"&&p.R("SECS[sec].tab")==="tools"&&p.ids.page.classList.contains("vbench"),lang+" Benchmark (in Outils since lot x-struct) and its page");
    ok(p.sent.filter(m=>m.cmd==="bench").length===1,lang+" the runs asked once "+J(p.sent.map(m=>m.cmd)));
    ok(p.ids["v-bcmp"].children[0].textContent===T(p,"bnLoad"),lang+" reading");p.R("draw()");ok(p.sent.filter(m=>m.cmd==="bench").length===1,lang+" not asked again");
    p.host({type:"bench",runs:[]});open(p);ok(p.ids["v-bcmp"].children[0].textContent===T(p,"bnNone"),lang+" no run: "+p.ids["v-bcmp"].children[0].textContent);
    ok(p.R("SECS[sec].rows.map(r=>r.id).join()")===CONTROLS,lang+" the controls "+p.R("SECS[sec].rows.map(r=>r.id).join()"));
    ok(p.ids["v-bfair"].textContent===T(p,"bnFair")&&T(p,"bnFair").length>40,lang+" the fair comparison told");}
  // 2. No engine installed.
  {const p=page();feed(p,lang,false);p.host({type:"engine",installed:false,source:"",tag:"",vodka:{installed:false,tag:"",saves:false}});p.host({type:"bench",runs:[]});open(p);
    ok(p.R("SECS[sec].rows.map(r=>r.id).join()")==="bn_none"&&p.ids["v-bcmp"].children[0].textContent===T(p,"bnNoEngAbout"),lang+" no engine: "+p.ids["v-bcmp"].children[0].textContent);}
  // 3. The same settings: one line per engine in its colours (Mandy's from its runs, not installed here), the best marked.
  {const p=page();feed(p,lang);
    p.host({type:"bench",runs:[run("vodka","2026-12-20T18:00:00Z",{kind:"bench",planned:300,complete:true,seconds:300,fps:{median:45,mean:45,low10:38,worst:35},shown:88,gap:50,over50:3,over100:1}),
      run("larp","2026-12-20T17:00:00Z"),run("mandy","2026-12-21T12:00:00Z",{fps:{median:42,mean:42,low10:40,worst:39},shown:84,gap:44,draws:8000})]});open(p);
    const R=rows(p);ok(J(R.map(r=>r.engine))===J(["larp","vodka","mandy"])&&J(R.map(r=>r._a["data-bn"]))===J(["larp","vodka","mandy"]),lang+" one line each, in order "+J(R.map(r=>r.engine)));
    ok(R[2].children[0].children[0].textContent==="Mandy",lang+" Mandy named");
    const fps=R.map(r=>cells(r)[0]),gap=R.map(r=>cells(r)[2]);
    ok(fps[1].className.includes("best")&&!fps[0].className.includes("best")&&!fps[2].className.includes("best"),lang+" the highest frame rate marked");
    ok(gap[2].className.includes("best")&&!gap[1].className.includes("best"),lang+" the shortest gap marked");
    ok(cells(R[1])[1].className.includes("best"),lang+" the most pictures shown marked");
    ok(fps[1].children[1].children[0].style.width==="100.0%"&&fps[0].children[1].children[0].style.width===(40/45*100).toFixed(1)+"%",lang+" bars to the best "+fps[0].children[1].children[0].style.width);
    ok(fps[0].children[1].children[1].style.left===(33/45*100).toFixed(1)+"%",lang+" the lowest tenth marked on the bar");
    ok(fps[1].children[0].textContent===T(p,"bnFpsV",p.R("num(45)"))&&cells(R[1])[2].children[2].textContent===T(p,"bnOver","3","1"),lang+" numbers with units");
    ok(cells(R[0])[3].children[0].textContent===T(p,"bnDraws",p.R("num(7800)")),lang+" the scene's load shown");
    ok(p.ids["v-bnote"].textContent===T(p,"bnSame"),lang+" same settings: "+p.ids["v-bnote"].textContent);
    // The history: each engine's runs to pick from, the benchmark first by default; another one picked.
    p.host({type:"bench",runs:[run("larp","2026-12-21T10:00:00Z",{seconds:90,fps:{median:20,mean:20,low10:15,worst:10}}),run("larp","2026-12-20T17:00:00Z"),
      run("vodka","2026-12-20T18:00:00Z",{kind:"bench",fps:{median:45,mean:45,low10:38,worst:35}}),run("vodka","2026-12-21T09:00:00Z",{seconds:900,fps:{median:30,mean:30,low10:25,worst:20},draws:3000})].sort((a,b)=>b.at.localeCompare(a.at))});
    open(p);ok(p.R("bnPicked('larp').id")==="larp-20261220170000"&&p.R("bnPicked('vodka').id")==="vodka-20261220180000",lang+" default: latest benchmark, else a game of 2 min");
    const pk=p.R("SECS[sec].rows.filter(r=>/^bn_pick:/.test(r.id)).map(r=>[r.id,r.opts().length,r.val()])");
    ok(J(pk.map(x=>x[0]))===J(["bn_pick:larp","bn_pick:vodka"])&&pk[0][1]===2&&pk[0][2].includes(T(p,"bnKSession")),lang+" the runs to pick "+J(pk));
    p.R("SECS[sec].rows.find(r=>r.id==='bn_pick:vodka').set('vodka-20261221090000')");
    ok(rows(p)[1].children[0].children[1].textContent.includes(T(p,"bnKSession"))&&p.ids["v-bnote"].textContent===T(p,"bnSame")+T(p,"bnScene"),lang+" picked; scenes not alike told: "+p.ids["v-bnote"].textContent);
    // The controls and the runs (lot x-partie: under △ on the page, VIrage's own button on it).
    p.R("zone='list';draw();nav('min')");const xi=p.R("XS.items.map(x=>x&&x.id).join()");ok(["bn_eng","bn_dur","bn_go","bn_pick:larp","bn_pick:vodka"].every(x=>xi.split(",").includes(x)),lang+" △: the controls and the runs "+xi);
    p.R("xsClose(true)");}
  // 4. Different settings: named with their values, no winner.
  {const p=page();feed(p,lang);
    p.host({type:"bench",runs:[run("larp","2026-12-20T17:00:00Z"),run("vodka","2026-12-20T18:00:00Z",{kind:"bench",shown:undefined,setup:Object.assign({},SET,{render:"1488x832",fg:"off",fg_factor:undefined})}),
      run("bogdy","2026-12-20T19:00:00Z",{kind:"bench",setup:{output:"2560x1440",rt:true}})]});open(p);
    const n=p.ids["v-bnote"].textContent;ok(n.startsWith(T(p,"bnDiff","").slice(0,8))&&n.includes(T(p,"bnF_render")+" (1712x960 / 1488x832)")&&n.includes(T(p,"bnF_fg")+" (FSR 2x / "+T(p,"bnFgOff")+")"),lang+" what differs: "+n);
    ok(!n.includes(T(p,"bnF_console"))&&!n.includes(T(p,"bnF_rt")),lang+" what a log did not say is not held against it: "+n);
    ok(!rows(p).some(r=>cells(r).some(c=>c.className.includes("best"))),lang+" no winner crowned");
    ok(cells(rows(p)[1])[1].children[0].textContent==="—"&&cells(rows(p)[1])[1].children[1].textContent===T(p,"bnNoFg"),lang+" no frame generation said");}
  // 5. One engine measured: another asked for; one with only a short game: told to pick.
  {const p=page();feed(p,lang);p.host({type:"bench",runs:[run("larp","2026-12-20T17:00:00Z"),run("vodka","2026-12-20T18:00:00Z",{seconds:60})]});open(p);
    ok(p.ids["v-bnote"].textContent===T(p,"bnOne"),lang+" one run: "+p.ids["v-bnote"].textContent);
    ok(rows(p)[1].children[1].textContent===T(p,"bnNoLong"),lang+" a short game only: "+rows(p)[1].children[1].textContent);}
  // 6. A benchmark: the usual start with its engine and minutes; told over the game at its start and its end; kept and compared.
  {const p=page();feed(p,lang);p.host({type:"bench",runs:[]});open(p);
    p.R("SECS[sec].rows.find(r=>r.id==='bn_eng').set('vodka');SECS[sec].rows.find(r=>r.id==='bn_dur').set('2')");p.sent.length=0;
    p.R("xsRowGo('bench','bn_go')");const l=p.sent.find(m=>m.cmd==="launch");
    ok(l&&l.engine==="vodka"&&l.bench===2,lang+" started with its minutes "+J(p.sent.map(m=>[m.cmd,m.engine,m.bench])));
    ok(p.R("SECS[sec].rows.find(r=>r.id==='bn_go').val()")===T(p,"bnLvAsked"),lang+" starting said");
    p.sent.length=0;p.R("post('launch',{engine:'larp'})");ok(p.sent[0].bench===undefined,lang+" a later start is no benchmark");
    p.sent.length=0;p.host({type:"bench_live",state:"on",engine:"vodka",seconds:120});const t=p.sent.find(m=>m.cmd==="toast");
    ok(t&&t.card.head===T(p,"bnToastOn")&&t.card.name.includes("Vodka")&&t.card.left===T(p,"bnToastOnSub",T(p,"bnMin",2)),lang+" told at its start "+J(t));
    p.sent.length=0;p.host({type:"bench_live",state:"done",engine:"vodka",seconds:120,run:run("vodka","2026-12-21T12:00:00Z",{kind:"bench"})});
    ok(p.sent.some(m=>m.cmd==="toast"&&m.card.head===T(p,"bnToastDone")),lang+" told at its end");ok(p.R("SECS[sec].rows.find(r=>r.id==='bn_go').val()")===T(p,"bnLvDone"),lang+" done said");
    p.host({type:"idle"});p.host({type:"bench",runs:[run("vodka","2026-12-21T12:00:00Z",{kind:"bench"}),run("vodka","2026-12-21T11:00:00Z",{kind:"bench"})],added:"vodka-20261221120000"});
    ok(p.R("BN.live")===null&&p.R("bnPicked('vodka').id")==="vodka-20261221120000",lang+" the new run compared");
    // Refused while the game runs; a start refused leaves nothing waiting.
    p.R("RUN=true");p.sent.length=0;p.R("bnGo()");ok(!p.sent.some(m=>m.cmd==="launch")&&p.ids.status.textContent===T(p,"bnBusy"),lang+" not while the game runs");
    p.R("RUN=false;WARMING=true");p.R("bnGo()");ok(p.R("BN.live")===null&&!p.sent.some(m=>m.cmd==="launch"),lang+" not during a warm-up");p.R("WARMING=false");
    p.host({type:"bench_live",state:"empty"});ok(p.ids.status.textContent===T(p,"bnEmpty"),lang+" nothing measured said");}}
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
