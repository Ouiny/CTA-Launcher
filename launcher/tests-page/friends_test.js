// The Friends panel, in the three languages (lot x-struct: over any page, opened by Create / View / P or the top bar's chip, and
// told on Jouer by a pill, in place of the home screen's column): each state the host can say (off: no panel; unlinked: a
// sentence and the button posting `friends_link`, whose steps the host answers on the status line; unavailable; ok, empty or
// with friends in the host's order), the time in game counted from `since` and again each minute, "N playing", the way in and
// out of it with the pad, the panel hidden while the game runs, and the settings' "Discord account" row that unlinks after a
// question.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8"),html=fs.readFileSync(__dirname+"/../ui/dash.html","utf8");
function el(id){const e={id,_t:"",className:"",children:[],_q:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];this._q={};String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},
  nextSibling:{nodeValue:"?"}};return e;}
const ids={};const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>true};
const sent=[],ticks=[];const nav={language:"fr-FR",getGamepads:()=>[],keyboard:{getLayoutMap:()=>({then(){}})}};
const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},
  addEventListener(){},requestAnimationFrame(){},setInterval(f){ticks.push(f);},setTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx),host=m=>ctx.window.host(m);
// The A entry of the key line, in its span: left out where A does nothing.
const KA=el("ka-span");document.getElementById("k-a").parentNode=KA;const aShown=()=>KA.style.display!=="none";
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const J=x=>JSON.stringify(x),rows=()=>R(`SECS[0].rows.map(r=>r.id).join()`),at=id=>R(`SECS[0].rows.findIndex(r=>r.id==="${id}")`);
const open=()=>{if(R("XS.kind")!=="friends")R("xsFriends()");},panel=()=>ids["xs-box"],body=()=>{open();return ids["xs-l"].innerHTML;};
const lines=()=>[...body().matchAll(/<div class="fl[^"]*" data-i="\d+"><i class="fav">([^<]*)(?:<img [^>]*>)?<\/i><div><b><span>([^<]*)<\/span><i class="fd( off)?"><\/i><\/b><p>([^<]*)<\/p>(?:<div class="fbar"><u style="width:([\d.]+)%"><\/u><\/div><p class="fnum">([^<]*)<\/p>)?/g)]
  .map(m=>({init:m[1],name:m[2],off:!!m[3],line:m[4],bar:m[5],ach:m[6]}));
const cur=()=>(/class="fl[^"]* cur" data-i="(\d+)"/.exec(body())||[])[1];
const NOW=1_765_900_000;R(`FRNOW=()=>${NOW}`);const clock=t=>R(`FRNOW=()=>${t}`);
const it=(id,name,more)=>Object.assign({id,name,avatar:null,online:true,playing:false,since:null,details:null,achievements:null,achievements_total:null,last_seen:null},more||{});
// The host's order, kept as it is: in game the longest first, then online, then offline.
const LIST=[it("1","Mathis",{playing:true,since:NOW-70*60,details:"En jeu · Larp · Series X",achievements:12,achievements_total:55}),
  it("2","kaylan",{playing:true,since:NOW-5*60,details:"Playing · Larp · Series S"}),
  it("3","Léa",{details:"En el launcher",achievements:1,achievements_total:55}),
  it("4","Sofiane",{online:false,last_seen:NOW-3*86400-3600}),it("5","Zoé",{online:false}),
  it("6","<b>Ugo</b>",{online:false,avatar:"https://cdn.discordapp.com/avatars/6/x.png"})];
const W={fr:{title:"Amis",n:"2 en jeu",unl:"Relie ton compte Discord pour voir tes amis qui jouent.",link:"Relier Discord",open:"Ouverture de Discord pour relier ton compte…",wait:"Accepte la liaison dans Discord ou dans ton navigateur.",done:"Compte Discord relié.",missing:"Le fichier de Discord pour le panneau Amis (discord_partner_sdk.dll) manque et n'a pas pu être récupéré. L'activité Discord marche sans lui.",linked:"Relié",notLinked:"Non relié",noAct:"Active d'abord l'activité Discord",
    l1:"En jeu depuis 1 h 10",l2:"En jeu depuis 5 min",on:"En ligne",seen:"Hors ligne, vu il y a 3 jours",off:"Hors ligne",ach:"Succès 12/55"},
  en:{title:"Friends",n:"2 playing",unl:"Link your Discord account to see your friends who play.",link:"Link Discord",open:"Opening Discord to link your account…",wait:"Accept the link in Discord or in your browser.",done:"Discord account linked.",missing:"Discord's file for the Friends panel (discord_partner_sdk.dll) is missing and could not be fetched. The Discord activity works without it.",linked:"Linked",notLinked:"Not linked",noAct:"Turn on the Discord activity first",
    l1:"Playing for 1 h 10 min",l2:"Playing for 5 min",on:"Online",seen:"Offline, seen 3 days ago",off:"Offline",ach:"Achievements 12/55"},
  es:{title:"Amigos",n:"2 jugando",unl:"Vincula tu cuenta de Discord para ver a tus amigos que juegan.",link:"Vincular Discord",open:"Abriendo Discord para vincular tu cuenta…",wait:"Acepta la vinculación en Discord o en tu navegador.",done:"Cuenta de Discord vinculada.",missing:"Falta el archivo de Discord para el panel Amigos (discord_partner_sdk.dll) y no se pudo obtener. La actividad de Discord funciona sin él.",linked:"Vinculada",notLinked:"No vinculada",noAct:"Activa primero la actividad en Discord",
    l1:"Jugando desde hace 1 h 10 min",l2:"Jugando desde hace 5 min",on:"En línea",seen:"Desconectado, visto hace 3 días",off:"Desconectado",ach:"Logros 12/55"}};

// The markup: the panel's look in the styles, drawn in the right column, its line just before what is new.
ok(/\.btn\.hfr\{[^}]*width:23rem/.test(html)&&/\.flist\{max-height:24\.4rem;min-height:0;overflow:hidden auto/.test(html)&&/\.page\.home\{grid-template-rows:minmax\(0,1fr\)\}/.test(html)&&/\.fl\{[^}]*height:6\.1rem/.test(html),"styles: 4 lines of 6.1rem seen, the rest scrolled, the list shrinking on a small window");
ok(/function xsFriends\(\)/.test(code)&&/k==="share"/.test(code),"drawn in its window, opened by Share");

for(const lang of ["fr","en","es"]){const w=W[lang];
  host({type:"init",settings:{console:"series-x",display:{lang,discord:"0"},overrides:{}},root:"C:\\g",running:false});
  host({type:"game",exe:"C:\\g\\game.exe",ok:true});host({type:"engine",source:"cta",tag:"v1",warm:true,installed:true,suggest:"larp",vodka:{installed:false},xess:{}});
  R(`sec=0;rcur=0;zone="list";draw()`);
  ok(sent.some(m=>m.cmd==="friends"),lang+" asked at the start");
  // Off: no panel, the home screen as before.
  host({type:"friends",state:"off",items:[]});ok(!rows().includes("frpill"),lang+" off: "+rows());
  // A state it does not know, or friends sent with another state, show nothing invented.
  host({type:"friends",state:"weird",items:LIST});ok(!rows().includes("frpill")&&R("FR.items.length")===0,lang+" unknown state: off");
  // Unlinked: the sentence and the button; A (or a click) posts friends_link and says it comes later.
  host({type:"friends",state:"unlinked",items:LIST});
  ok(rows().endsWith(",frpill"),lang+" unlinked: the pill "+rows());R("xsFriends()");ok(R("XS.kind")==="friends"&&ids["xs-h"].textContent===w.title,lang+" its window");
  ok(R("FR.items.length")===0&&body().includes(w.unl)&&body().includes('<span class="fbtn">'+w.link+"</span>")&&!/class="fl/.test(body()),lang+" unlinked text: "+body());
  R(`draw()`);ok(ids["h-a"].textContent===w.link&&aShown(),lang+" A says link: "+ids["h-a"].textContent);
  sent.length=0;R(`nav("a")`);ok(sent.some(m=>m.cmd==="friends_link"),lang+" A posts friends_link: "+J(sent.map(m=>m.cmd)));
  // The host's steps of the linking on the status line, in the player's language; an error the host says in French translated.
  const st=()=>ids["status"].textContent;
  host({type:"friends_link",step:"opening",error:null});ok(st()===w.open,lang+" opening: "+st());
  host({type:"friends_link",step:"waiting",error:null});ok(st()===w.wait,lang+" waiting: "+st());
  host({type:"friends_link",step:"done",error:null});ok(st()===w.done,lang+" done: "+st());
  host({type:"friends_link",step:"error",error:"Le fichier de Discord pour le panneau Amis (discord_partner_sdk.dll) manque et n'a pas pu être récupéré. L'activité Discord marche sans lui."});ok(st()===w.missing,lang+" error translated: "+st());
  host({type:"friends_link",step:"error",error:null});ok(st()===R(`T("frlErr")`)&&st().length>5,lang+" error without a text: "+st());
  host({type:"friends_link",step:"weird"});ok(st()===R(`T("frlErr")`),lang+" an unknown step changes nothing");
  // The settings' row: not linked while unlinked, nothing to do; linked (reached or not) it unlinks after a question.
  const arow=`sections().flatMap(s=>s.rows).find(r=>r.id==="dacc")`,aval=()=>R(`${arow}.val()`);
  ok(aval()===w.notLinked,lang+" account row unlinked: "+aval());
  sent.length=0;R(`${arow}.act()`);ok(!sent.length&&!R("ASK"),lang+" nothing to unlink");
  host({type:"friends",state:"unlinked",items:[]});ok(R("XS.kind")==="friends",lang+" the same answer keeps the window");
  // Unavailable; ok with no one.
  host({type:"friends",state:"unavailable",items:[]});ok(aval()===w.linked,lang+" account row linked while Discord is not reached: "+aval());
  R(`${arow}.act()`);ok(R("ASK")&&ids["a-text"].textContent===R(`T("askUnlink")`)&&ids["a-yes"].textContent===R(`T("daccUnlink")`),lang+" unlinking asked first");
  sent.length=0;R(`askEnd(false)`);ok(!sent.some(m=>m.cmd==="friends_unlink"),lang+" a no unlinks nothing");
  R(`${arow}.act()`);R(`askEnd(true,true)`);ok(sent.some(m=>m.cmd==="friends_unlink"),lang+" a yes posts friends_unlink: "+J(sent.map(m=>m.cmd)));
  ok(body()===`<p class="fsay">${R(`kesc(T("frUnavail"))`)}</p>`&&R(`I18N.${lang}.frUnavail`).length>20,lang+" unavailable: "+body());R("xsClose();xsFriends()");
  sent.length=0;R(`nav("a")`);ok(!sent.some(m=>m.cmd==="friends_link"),lang+" no link while unavailable");
  host({type:"friends",state:"ok",items:[]});ok(aval()===w.linked,lang+" account row linked: "+aval());ok(body()===`<p class="fsay">${R(`kesc(T("frNone"))`)}</p>`,lang+" nobody: "+body());
  // The list, in the host's order.
  host({type:"friends",state:"ok",items:LIST});const L=lines();
  ok(J(L.map(x=>x.name))===J(["Mathis","kaylan","Léa","Sofiane","Zoé","&lt;b&gt;Ugo&lt;/b&gt;"]),lang+" order kept, names escaped: "+J(L.map(x=>x.name)));
  ok(J(L.map(x=>x.init))===J(["M","K","L","S","Z","&lt;"]),lang+" initials: "+J(L.map(x=>x.init)));
  ok((body().match(/<img/g)||[]).length===1&&body().includes('<img src="https://cdn.discordapp.com/avatars/6/x.png"'),lang+" only a friend with a Discord picture gets one");
  R("xsClose()");R(`sec=0;rcur=0;zone="list";draw()`);const pill=R(`SECS[0].rows.find(r=>r.id==="frpill").sub()`);ok(pill.includes(w.n),lang+" count on the pill: "+pill);R("xsFriends()");
  ok(L[0].line===w.l1&&L[1].line===w.l2,lang+" since: "+L[0].line+" | "+L[1].line);
  ok(L[2].line==="En el launcher"&&!L[2].off,lang+" online, his own launcher's words: "+L[2].line);
  ok(L[3].line===w.seen&&L[3].off&&L[4].line===w.off&&L[4].off,lang+" offline: "+L[3].line+" | "+L[4].line);
  ok(L[0].ach===w.ach&&L[0].bar==="21.8"&&L[1].ach===undefined&&L[2].bar==="1.8",lang+" achievements: "+J(L.map(x=>[x.ach,x.bar])));
  // The durations: minutes, hours, days, and under a minute.
  const dur=s=>R(`frDur(${s})`),ago=s=>R(`frDur(${s},true)`);
  ok(dur(0)===R(`T("frLess")`)&&dur(59)===R(`T("frLess")`)&&dur(60)===R(`T("frMin",1)`)&&dur(59*60+59)===R(`T("frMin",59)`),lang+" minutes: "+[dur(0),dur(60),dur(3599)]);
  ok(dur(3600)===R(`T("frH",1)`)&&dur(2*3600+5*60)===(lang==="fr"?"2 h 05":"2 h 5 min")&&dur(23*3600+59*60)===(lang==="fr"?"23 h 59":"23 h 59 min"),lang+" hours: "+[dur(3600),dur(7500)]);
  ok(dur(86400)===R(`T("frDay1")`)&&dur(2*86400+3*3600+600)===R(`T("frDays",2)`)+" 3 h"&&ago(2*86400+3*3600)===R(`T("frDays",2)`)&&ago(3*3600+59*60)===R(`T("frH",3)`),lang+" days: "+[dur(86400),dur(183600),ago(183600)]);
  ok(dur(-50)===R(`T("frLess")`),lang+" a start in the future: under a minute");
  // The time ticks each minute without the host.
  clock(NOW+9*60);ticks.forEach(f=>f());ok(lines()[0].line===w.l1.replace("10","19")&&lines()[1].line===w.l2.replace("5","14"),lang+" ticked: "+lines()[0].line+" | "+lines()[1].line);
  clock(NOW);ticks.forEach(f=>f());
  // The way in and out: Share from any page opens it on the first line, up and down through the lines (stopping at the ends),
  // B or Share again closes it where the page was.
  R("xsClose()");for(const t of ["home","eng","set","part","tools"]){R(`sec=tabSec("${t}");zone="list";rcur=0;draw();nav("share")`);ok(R("XS.kind")==="friends"&&cur()==="0",lang+" Share on "+t+": the friends, first line "+cur());R(`nav("share")`);ok(!R("XS.kind")&&R("SECS[sec].tab")===t,lang+" Share again closes it on "+t);}
  R(`sec=0;rcur=0;zone="list";draw();nav("share")`);ok(!aShown()&&ids["h-a"].textContent!==w.link,lang+" no link on the list");
  for(let i=1;i<6;i++){R(`nav("down")`);ok(cur()===String(i),lang+" down "+i+": "+cur());}
  R(`nav("down")`);ok(cur()==="5",lang+" down past the last: stays");
  R(`nav("up")`);ok(cur()==="4",lang+" up: "+cur());
  sent.length=0;R(`nav("a")`);ok(!sent.some(m=>m.cmd==="friends_link"),lang+" A on the list does nothing");
  R(`nav("b")`);ok(!R("XS.kind")&&R("sec")===0,lang+" B closes it");R("xsFriends()");
  // A list shrinking keeps the focus on a line that is there.
  R(`FRC=5`);host({type:"friends",state:"ok",items:LIST.slice(0,2)});ok(cur()==="1"&&lines().length===2,lang+" focus kept in the list: "+cur());R("xsClose()");
  // While the game runs: no panel; back after it.
  host({type:"running"});R(`rebuild()`);ok(!rows().includes("frpill"),lang+" no pill while the game runs: "+rows());
  host({type:"overlay",mode:"home"});ok(!rows().includes("frpill"),lang+" none over the running game");host({type:"overlay",mode:"none"});
  host({type:"finished",code:0,seconds:10});R(`RUN=false;rebuild()`);ok(rows().endsWith(",frpill"),lang+" back after the game: "+rows());
  // Turned off: gone, the focus back on a line there.
  R(`rcur=${at("frpill")};draw()`);host({type:"friends",state:"off",items:[]});ok(!rows().includes("frpill")&&R(`SECS[0].rows[rcur]`)!=null,lang+" off again: "+rows()+" focus "+R(`SECS[0].rows[rcur].id`));
  ok(aShown(),lang+" A shown again away from it");
  ok(aval()===w.noAct,lang+" account row with the activity off: "+aval());
  for(const k of ["frTitle","frPlaying","frUnlinked","frLink","frlOpen","frlWait","frlDone","frlErr","dacc","daccAbout","daccOn","daccOff","daccNoAct","daccUnlink","askUnlink","frUnavail","frNone","frOnline","frOff","frOffSeen","frSince","frAch","frLess","frDay1","frDays"])
    ok(R(`I18N.${lang}.${k}`)&&(lang==="fr"||R(`I18N.${lang}.${k}!==I18N.fr.${k}`)),lang+" text "+k);
}
if(bad.length){console.log(bad.join("\n"));process.exit(1);}
console.log("NO PROBLEMS");
