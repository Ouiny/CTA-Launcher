// Mods > Recommandés (lot x-reco): a card per mod of the owner's list, from the host's real list (reco_list.json); the engines
// asked before anything is sent; the step said on the card; the mod then a line of Installés; the two loaders never together and
// what to turn off named; the Love mods' warning before, their steps before the removal; what each card must say; refused while
// the game runs; the authors not answering said, with what is installed still there. The small repairs of the same lot, last.
const vm=require("vm"),fs=require("fs"),path=require("path"),{execFileSync}=require("child_process");
function page(code){const ids={},DL={};
  function el(id){const e={id,_t:"",className:"",children:[],_q:{},_a:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
    style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
    appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},
    setAttribute(k,v){this._a[k]=String(v)},getAttribute(k){return k in this._a?this._a[k]:null},scrollIntoView(){},nextSibling:{nodeValue:"?"}};return e;}
  const root=el("html");root._a["data-intro"]="0";
  const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:root,hasFocus:()=>true,
    addEventListener(t,f){(DL[t]=DL[t]||[]).push(f);}};
  const sent=[],L={},nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}};
  const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},matchMedia:()=>({matches:false}),
    addEventListener(t,f){(L[t]=L[t]||[]).push(f);},requestAnimationFrame(){},setInterval(){},setTimeout(){return 0},clearTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},
    getComputedStyle:()=>({getPropertyValue:()=>"",paddingLeft:"0"}),console};
  ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
  // A key as the browser hands it: the document's listeners first, then the window's unless one stopped it.
  const key=k=>{let stop=false;const e={key:k,keyCode:k.length===1?k.toUpperCase().charCodeAt(0):0,preventDefault(){},stopPropagation(){stop=true;},stopImmediatePropagation(){stop=true;}};
    (DL.keydown||[]).forEach(f=>{if(!stop)f(e);});if(!stop)(L.keydown||[]).forEach(f=>f(e));};
  return {ids,sent,root,key,R:c=>vm.runInContext(c,ctx),host:m=>ctx.window.host(m)};}
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);},J=x=>JSON.stringify(x);
const REAL=JSON.parse(fs.readFileSync(path.join(__dirname,"kb_real.json"),"utf8")).bindings;
const item=(key,section,value,values)=>({key,label:key,about:"",section,value,values});
const SET=[item("upscaler","picture","default",["default","dlss","fsr","xess"]),item("upscaler_mode","picture","balanced",["default","quality","balanced"]),
  item("frame_rate","perf","default",["default","60"]),item("frame_generation","perf","2x",["default","off","2x"]),item("rt_directional_shadows","rt","default",["default","low","high"]),
  item("language","game","default",["default","fr"])];
const MOD=Date.UTC(2026,11,1);
// Four engines installed (Larp, Vodka, VIctory Bogdy, Mandy), or Larp alone.
const ENGINE=four=>({type:"engine",source:"city-amd-cta",tag:"city-1.3.1-4",warm:true,installed:true,city:true,suggest:"city-amd",before:true,before_tag:"city-1.3.1-1",
  xess:{engine:true,installed:true,ultrawide:true,size:1},larp_saves:true,vodka:four?{installed:true,tag:"v0.7.5",saves:true,prepared:null}:{installed:false,tag:"",saves:false},
  ...(four?{bogdy:{installed:true,tag:"v3.0.1",saves:true,prepared:null,amd:true},mandy:{installed:true,tag:"v2.1.2",saves:true,prepared:null,adopted:[]}}:{})});
const NOW=fs.readFileSync(path.join(__dirname,"dash_script.js"),"utf8");
const T=(p,k,...a)=>p.R(`T(${J(k)}${a.map(x=>","+J(x)).join("")})`);
function feed(p,lang,o){o=o||{};p.R("sec=0;rcur=0;zone='list'");p.host({type:"init",settings:{console:"series-x",display:{lang,news_seen:"9.9.9",tour:"done",engine_run:o.run||"larp"},overrides:{}},root:"C:\\g",running:false,version:"9.9.9"});
  const e=ENGINE(true);if(o.nobogdy)e.bogdy={installed:false,tag:"",saves:false,prepared:null,amd:true};p.host(e);p.host({type:"game",exe:"C:\\g\\x.exe",ok:true});p.host({type:"larp_settings",items:SET});
  p.host({type:"larp_bindings",data:REAL});if(o.gpu!==null)p.host({type:"sysinfo",info:{gpus:[{name:o.gpu||"AMD Radeon RX 7900 XTX"}]}});p.R("sec=0;rcur=0;zone='list';rebuild()");}
const LIST=f=>{const l=JSON.parse(fs.readFileSync(path.join(__dirname,"reco_list.json"),"utf8")),g=id=>l.mods.find(m=>m.id===id);if(f)f(g,l);return l;};
const put=(m,e,o)=>Object.assign(m.engines[e],{state:"ours",on:true,version:m.latest.version,files:[e+"\\mods\\x.dll"],block:null},o||{});
const MX=mods=>({type:"modsx_list",running:false,conflicts:[],achievements:{},mods});
const at=(p,id)=>p.R(`xsClose(true);if(ASK)askEnd(false);sec=SECS.findIndex(s=>s.id==="reco");zone="list";draw();rcur=SECS[sec].rows.findIndex(r=>r.id==="rk:${id}");draw()`);
const card=(p,id)=>p.R(`ROWEL.find(d=>d&&d._rk==="${id}")`),main=(p,id)=>card(p,id)._bt.textContent,lines=(p,id)=>card(p,id)._l._h;
const sent=(p,c)=>p.sent.filter(m=>m.cmd===c).map(({settings,...m})=>m),none=p=>!p.sent.some(m=>/^reco_(install|update|remove)$/.test(m.cmd)),go=p=>p.R(`XS.cur=XS.items.findIndex(x=>x.go);nav("a")`);
const tick=p=>p.R(`XS.items.filter(x=>x.tick&&x.tick()).map(x=>x.eng).join()`),esc=(p,s)=>p.R(`kesc(${J(s)})`);
for(const lang of ["fr","en","es"]){const t=(p,k,...a)=>T(p,k,...a);
  // 1. The cards: nine, two groups, asked to the host once; the list not there yet is said.
  {const p=page(NOW);feed(p,lang);p.sent.length=0;p.R(`sec=SECS.findIndex(s=>s.id==="reco");zone="list";rcur=0;draw()`);
    ok(sent(p,"reco").length>=1&&sent(p,"reco_check").length===1&&sent(p,"reco_check")[0].force===false,lang+" the list and the versions asked "+J(p.sent));
    p.host(LIST());at(p,"kerosene");const ids=p.R(`ROWEL.filter(d=>d&&d._rk).map(d=>d._rk)`);
    ok(J(ids)===J(["kerosene","palmline","homestead","spotify-radio","modmee","no-honor","vicky-love","mandy-love","drivehud"]),lang+" nine cards "+J(ids));
    // What each says of the achievements, by its kind.
    ["homestead","spotify-radio","modmee","no-honor","vicky-love","mandy-love","drivehud"].forEach(i=>ok(lines(p,i).includes(esc(p,t(p,"rkAchExp"))),lang+" "+i+": the achievements keep counting"));
    ok(lines(p,"kerosene").includes(esc(p,t(p,"rkAchMenu")))&&lines(p,"palmline").includes(esc(p,t(p,"rkAchMenuPalm"))),lang+" the menus cut them, Palmline not on Mandy");
    ok(lines(p,"no-honor").includes(esc(p,t(p,"rkAlways"))),lang+" No Honor always on");ok(lines(p,"spotify-radio").includes(esc(p,t(p,"rkSelf"))),lang+" Spotify Radio updates itself");
    ok(lines(p,"homestead").includes(esc(p,t(p,"rkWarp")))&&lines(p,"homestead").includes(esc(p,t(p,"rkLic")))&&card(p,"homestead")._m._h.includes(esc(p,t(p,"rkLicOwn"))),lang+" Homestead: the teleport and the licence");
    ["vicky-love","mandy-love"].forEach(i=>ok(lines(p,i).includes(esc(p,t(p,"rkLoveKey")))&&lines(p,i).includes(esc(p,t(p,"rkLoveNoVer"))),lang+" "+i+": the warning on the card"));
    ok(/data-engine="bogdy" class="no"/.test(card(p,"kerosene")._tags._h),lang+" Kerosene not offered on VIctory Bogdy");ok(lines(p,"homestead").includes(esc(p,t(p,"rkUntestedBy",p.R(`rkNames(["vodka","bogdy"])`)))),lang+" not tested by us said");
    // The pictures: the author's address, never a file of ours.
    ok(p.R(`RKL.mods.flatMap(m=>m.images).every(u=>u.startsWith("https://"))`),lang+" pictures from the authors' addresses");
    // 2. The engines asked, those known ticked; nothing sent before the button; then the exact message.
    p.sent.length=0;at(p,"homestead");ok(p.ids["h-a"].textContent===t(p,"rkInstall"),lang+" ✕ says Installer");p.R('nav("a")');
    ok(p.R("XS.kind")==="reco"&&none(p)&&tick(p)==="vodka,bogdy",lang+" the window, the known engines ticked: "+tick(p));ok(p.R("XS.html()").includes(esc(p,t(p,"rkSaves"))),lang+" the save's backup advised");
    ok(p.ids["h-a"].textContent===t(p,"rkInstall"),lang+" the bar names the button the cursor is on: "+p.ids["h-a"].textContent);
    p.R(`XS.cur=XS.items.findIndex(x=>x.eng==="bogdy");xsRender()`);ok(p.ids["h-a"].textContent===t(p,"rkUntick"),lang+" … then the engine's tick");p.R('nav("a")');ok(tick(p)==="vodka"&&none(p),lang+" one unticked");
    go(p);ok(J(sent(p,"reco_install"))===J([{cmd:"reco_install",id:"homestead",engines:["vodka"]}]),lang+" the install sent "+J(sent(p,"reco_install")));
    // 3. The work under way on its card; a second refused; then done, and the mod a line of Installés.
    p.host({type:"reco_step",id:"homestead",step:"download",what:"Homestead",done:41,total:100,engine:null});ok(main(p,"homestead")===t(p,"rkS_download","Homestead",41)&&card(p,"homestead")._bar.style.width==="41%",lang+" 41 % said "+main(p,"homestead"));
    p.host({type:"reco_step",id:"homestead",step:"copy",what:"",done:1,total:2,engine:"vodka"});ok(main(p,"homestead")===t(p,"rkS_copy","Vodka"),lang+" the copy said");
    p.sent.length=0;at(p,"drivehud");p.R('nav("a")');ok(none(p)&&!p.R("XS.kind"),lang+" one at a time");at(p,"homestead");p.R('nav("a")');ok(sent(p,"reco_stop").length===1,lang+" ✕ stops it");
    p.host({type:"reco_done",id:"homestead",op:"install",error:null,report:{version:"v0.2.0-rc.25",engines:{vodka:{ok:true,cut:[],kept:[]}}}});ok(p.ids.status.textContent===t(p,"rkInDone","Homestead","Vodka"),lang+" done said "+p.ids.status.textContent);
    p.host(LIST(g=>put(g("homestead"),"vodka")));p.host(MX([{id:"homestead",name:"Homestead",kind:"experience",known:true,switchable:true,state:"on",keys:["H"],engines:{vodka:{on:true,files:[]}},conflicts:[]}]));
    ok(p.R(`SECS[sec].id+":"+SECS[sec].rows[rcur].id`)==="mods:mx:homestead",lang+" shown in Installés "+p.R(`SECS[sec].id+":"+(SECS[sec].rows[rcur]||{}).id`));at(p,"homestead");ok(main(p,"homestead")===t(p,"rkDone"),lang+" its card says Installé");}
  // 4. Kerosene and VISE: the question names what goes off; Annuler sends nothing; the answer sends turn_off.
  {const p=page(NOW);feed(p,lang);p.host(LIST(g=>{put(g("no-honor"),"vodka");g("kerosene").engines.vodka.block={code:"loaders",who:["No Honor"]};}));p.sent.length=0;at(p,"kerosene");p.R('nav("a")');go(p);
    ok(p.R("!!ASK")&&none(p),lang+" asked before anything is turned off");const txt=t(p,"rkClashX","Kerosene","No Honor","Vodka");ok(p.R("JSON.stringify(ASK)").includes(J(txt).slice(1,-1))||Object.values(p.ids).some(e=>e._t===txt),lang+" the sentence names what to turn off");
    p.R("askEnd(false)");ok(none(p),lang+" Annuler sends nothing");p.R('nav("a")');go(p);p.R("askEnd(true)");ok(J(sent(p,"reco_install"))===J([{cmd:"reco_install",id:"kerosene",engines:["larp","vodka"],turn_off:true}]),lang+" turned off and installed "+J(sent(p,"reco_install")));
    // Refused by the host (its state changed meanwhile): asked again, for that engine only.
    p.host({type:"reco_done",id:"kerosene",op:"install",error:null,report:{engines:{larp:{ok:true,cut:["No Honor"]},vodka:{ok:false,code:"loaders",error:"x"}}}});ok(p.R("RKE.kerosene").length>3,lang+" the refusal kept on the card");}
  // 5. The Love mods: the warning, then the window; the removal gives the steps, the cursor on Annuler, and says they are done.
  {const p=page(NOW);feed(p,lang);p.host(LIST());p.sent.length=0;at(p,"vicky-love");p.R('nav("a")');ok(p.R("!!ASK")&&!p.R("XS.kind")&&none(p),lang+" Love: the warning first");p.R("askEnd(false)");ok(!p.R("XS.kind")&&none(p),lang+" Love: refused, nothing");
    p.R('nav("a")');p.R("askEnd(true)");ok(p.R("XS.kind")==="reco"&&tick(p)==="larp",lang+" Love: then the engines "+tick(p));go(p);ok(J(sent(p,"reco_install"))===J([{cmd:"reco_install",id:"vicky-love",engines:["larp"]}]),lang+" Love: sent");
    p.R("RKB=null");p.host(LIST(g=>{put(g("vicky-love"),"larp");g("mandy-love").engines.larp.block={code:"love",who:["Vicky Love"]};}));p.sent.length=0;
    ok(!p.R(`rkFree(rkGet("mandy-love"))`).includes("larp"),lang+" never both on an engine");p.R('rkRemove("vicky-love")');const h=p.R("XS.html()");ok([1,2,3,4,5].every(n=>h.includes(esc(p,t(p,"rkStep"+n)))),lang+" Love: the steps before the removal");
    ok(p.R("XS.items[XS.cur].id")==="rk_no"&&p.ids["h-a"].textContent===t(p,"rkCancel"),lang+" Love: the cursor on Annuler");p.R('nav("a")');ok(none(p),lang+" Love: Annuler removes nothing");
    at(p,"vicky-love");p.R('rkRemove("vicky-love")');go(p);ok(J(sent(p,"reco_remove"))===J([{cmd:"reco_remove",id:"vicky-love",engines:["larp"],steps:true}]),lang+" Love: removed once done "+J(sent(p,"reco_remove")));}
  // 6. An update, one's own copy, the game running, offline, a file refused, the author's page.
  {const p=page(NOW);feed(p,lang);p.host(LIST(g=>{put(g("drivehud"),"vodka",{version:"v2.0.0",update:true});g("palmline").engines.vodka.state="yours";}));p.sent.length=0;
    at(p,"drivehud");ok(main(p,"drivehud").startsWith(t(p,"rkUpdate"))&&card(p,"drivehud")._m._h.includes("v2.0.0 → v2.1.0"),lang+" the update said");p.R('nav("a")');ok(J(sent(p,"reco_update"))===J([{cmd:"reco_update",id:"drivehud"}]),lang+" the update sent");
    // VISE behind where the mod itself is not: the update offered and named, then said done.
    {const q=page(NOW);feed(q,lang);q.host(LIST((g,l)=>{g("no-honor").latest={version:"v1.1.0",size:1};put(g("no-honor"),"vodka",{version:"v1.1.0",update:true,vise_update:true});l.vise_latest="v1.1.0";}));at(q,"no-honor");
    ok(card(q,"no-honor")._m._h.includes("v1.1.0 + "+esc(q,t(q,"rkViseUp","v1.1.0")))&&!card(q,"no-honor")._m._h.includes("v1.1.0 → v1.1.0"),lang+" the VISE update named: "+card(q,"no-honor")._m._h);
    q.host({type:"reco_done",id:"no-honor",op:"update",error:null,report:{version:"v1.1.0",engines:{vodka:{ok:true,vise:"updated",cut:[],kept:[]}}}});ok(q.ids.status.textContent.includes(t(q,"rkViseUpDone","v1.1.0")),lang+" the VISE update said done: "+q.ids.status.textContent);}
    p.R("RKB=null");at(p,"drivehud");p.R('nav("min")');const it=p.R("XS.items.map(x=>x.id)");ok(it[it.length-1]==="rk_rm"&&it.includes("rk_page")&&it.includes("rk_check"),lang+" △ of a card "+J(it));p.R(`XS.cur=XS.items.findIndex(x=>x.id==="rk_page");nav("a")`);ok(J(sent(p,"reco_page"))===J([{cmd:"reco_page",id:"drivehud"}]),lang+" the author's page");
    ok(/class="yours"/.test(card(p,"palmline")._tags._h),lang+" one's own copy said as such");
    p.host({type:"reco_done",id:"kerosene",op:"install",error:"Le paquet de l'auteur est abîmé : rien n'a été installé.",report:null});ok(card(p,"kerosene")._e.textContent&&(lang==="fr")===/abîmé/.test(card(p,"kerosene")._e.textContent),lang+" the failure stays, in the language: "+card(p,"kerosene")._e.textContent);
    p.sent.length=0;p.R("RUN=true;draw()");for(const i of ["kerosene","homestead","vicky-love","drivehud"]){at(p,i);p.R('nav("a")');}p.R('rkRemove("drivehud")');ok(none(p)&&!p.R("XS.kind")&&!p.R("ASK")&&p.ids["rk-n"]._h.includes(esc(p,t(p,"xmRunning"))),lang+" refused while the game runs");p.R("RUN=false");
    p.host(LIST(g=>{["kerosene","palmline","homestead","spotify-radio","modmee","no-honor","drivehud"].forEach(i=>{if(i==="drivehud")put(g(i),"vodka");g(i).latest=null;g(i).error="x";});}));at(p,"drivehud");
    ok(p.ids["rk-n"]._h.includes(esc(p,t(p,"rkOffline")))&&main(p,"drivehud")===t(p,"rkDone"),lang+" offline said, what is installed still there");
    // The list comes back with no engine but Larp: nothing offered elsewhere.
    p.host(LIST(g=>["vodka","bogdy","mandy"].forEach(e=>{const x=g("homestead").engines[e];if(x)x.here=false;})));at(p,"homestead");ok(J(p.R(`rkFree(rkGet("homestead"))`))===J(["larp"])&&J(p.R(`rkFirst(rkGet("homestead"))`))===J(["larp"]),lang+" only the engines on this PC");}
  // 7. The small repairs: the two HDR peaks told apart, the captures' own words.
  {const p=page(NOW);feed(p,lang);const L=lang==="fr"?"fr":lang;ok(p.R(`LTXT.${L}.hdr_peak_nits[0]!==LTXT.${L}.hdr_peak_brightness[0]`),lang+" the HDR peaks have two names");if(lang==="fr")ok(t(p,"shot_ach_on")==="Activée"&&t(p,"shot_game_on")==="Activées",lang+" the captures' on and off agree "+t(p,"shot_ach_on"));}}
{const c=fs.readFileSync(path.join(__dirname,"../ui/dash.html"),"utf8");ok(/\.xsg\.xrchips\{display:flex;flex-wrap:wrap/.test(c),"the search's words wrap");ok(/\.xpvl>\.xpvlast\{flex:0 1 auto;min-height:0/.test(c),"the benchmark's panel gives way in its list");
  ok(/xcgap\{grid-template-columns:/.test(c)&&/remove\("xcgap"\)/.test(c),"the lines wait for the closing panel");}
console.log(bad.length?bad.join("\n")+"\n"+bad.length+" PROBLEMS":"NO PROBLEMS");if(bad.length)process.exitCode=1;
