const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
const FIX=JSON.parse(fs.readFileSync(__dirname+"/city/kc_real.json","utf8"));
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
const popAt=v=>R(`POP.rows.forEach((r,ri)=>r.items.forEach((o,ci)=>{if(o.v==="${v}"){POP.r=ri;POP.c=ci;}}));draw();`);
const rows=()=>R("SECS[sec].rows.map(r=>r.id).join(',')"),go=id=>R(`zone="list";rcur=SECS[sec].rows.findIndex(r=>r.id==="${id}");draw();`),
  val=id=>R(`SECS[sec].rows.find(r=>r.id==="${id}").val()`),mk=n=>R(`KEYS.findIndex(k=>k.mouse&&k.name==="${n}")`),
  mat=n=>R(`KCH=-1;KC=${mk(n)};zone="list";draw();`),mm=n=>R(`(k=>({leg:k.leg,acts:k.acts,imp:k.imp,bad:!!k.bad}))(KEYS[${mk(n)}])`);

host({type:"init",settings:{console:"series-s",display:{lang:"fr"},overrides:{}},root:"C:\\g",running:false});
host({type:"engine",source:"city-nv",tag:"v1.3.0",warm:false,installed:true,suggest:"city-nv"});
host({type:"larp_settings",items:[{key:"darner_mouse",section:"input",value:"off",values:["on","off"]}]});
layout=new Map([["KeyW","z"],["KeyA","q"],["KeyQ","a"],["KeyZ","w"],["KeyS","s"],["KeyD","d"],["KeyR","r"],["KeyF","f"],["KeyG","g"],["KeyE","e"],["KeyM",","],["Semicolon","m"],["Digit1","&"],["BracketLeft","^"]]);
host({type:"larp_bindings",data:FIX.default});R("kmap()");
R(`sec=SECS.findIndex(s=>s.id==='kb');zone="list";draw();`);
// The board, LarpCity's switches in place of larp-amd's, its five mouse buttons.
ok(ids.page.className==="page kbp g3"&&!ids.kboard.classList.contains("off"),"board shown, not faded by larp-amd's switch");
ok(R("kbChips().map(r=>r.id).join()")==="kcprofile,kcdrive,kbreset,kbview,kbpadgo","chips: "+R("kbChips().map(r=>r.id).join()"));
ok(R("KEYS.filter(k=>k.mouse).map(k=>k.name).join()")==="Mouse1,Mouse2,Mouse3,Mouse5,Mouse4","mouse buttons");
// Letters by the layout's key: the AZERTY key printed Z is W's place and moves forward (move_up = W, Z is not bound... see below).
console.log("legends:",["KeyW","KeyQ","KeyA","KeyS","KeyE","KeyG","Space","Digit1","F5","F10","BracketLeft","Tab"].map(c=>c+"="+J(kk(c))).join(" "));
ok(kk("KeyW").name==="Z"&&J(kk("KeyW").acts)===J(["aim_key"])&&kk("KeyQ").name==="A"&&J(kk("KeyQ").acts)===J(["move_left","flight_yaw_left"]),"AZERTY letters by layout");
ok(J(kk("KeyZ").acts)===J(["move_up","flight_throttle_up"])&&kk("KeyZ").leg==="W","US W's place on AZERTY");
ok(J(kk("KeyG").acts)===J(["walk","horn","flight_gear"])&&!R(`KEYS[${K("KeyG")}].bad`),"G: foot + car + flight, no clash");
ok(R(`kres(KEYS[${K("F5")}].name)`)&&R(`kres(KEYS[${K("Digit1")}].name)`)&&R(`kres(KEYS[${K("BracketLeft")}].name)`),"reserved F5, 1, [");
ok(/class="kb-k[^"]*kb-lock[^"]*" data-i="\d+"/.test(ids.kboard.innerHTML),"locked keys drawn");
at("F5");console.log("F5:",info().join(" | "));ok(/F5 fait passer aux touches à pied/.test(info()[1]),"F5 reason");
at("Digit1");ok(/toujours la croix/.test(info()[1]),"1 reason: "+info()[1]);
clear();N("a");ok(!R("POP")&&sent.length===0,"reserved opens nothing");
// Mouse: Mouse3 is cover (classic file), Mouse5 right_stick_drag, Mouse1 the trigger by default, Mouse4 its pad role.
console.log("mice:",["Mouse1","Mouse2","Mouse3","Mouse4","Mouse5"].map(n=>n+"="+J(mm(n))).join(" "));
ok(mm("Mouse1").imp==="shoot_key"&&mm("Mouse2").imp==="aim_key"&&J(mm("Mouse4").acts)===J(["left_stick_drag"])&&!mm("Mouse4").imp&&J(mm("Mouse3").acts)===J(["cover"])&&!mm("Mouse3").imp,"mouse roles");
mat("Mouse1");console.log("Mouse1:",info().join(" | "));ok(/Sans autre action, ce bouton fait : Tirer/.test(info()[1])&&/Choisis-le/.test(info()[1]),"Mouse1 implicit said");
// A mouse button given an action: Mouse4 to melee (jump), the action's keyboard key kept.
mat("Mouse4");clear();N("a");ok(R("!!POP"),"mouse popup");popAt("jump");N("a");ok(J(last().changes)===J([{control:"jump",keys:["B","Mouse4"]},{control:"left_stick_drag",keys:[]}])||J(last().changes)===J([{control:"left_stick_drag",keys:[]},{control:"jump",keys:["B","Mouse4"]}]),"Mouse4 to jump: "+J(last().changes));
// A free key to an action in flight: kept by its foot action (two places), refused nowhere.
at("KeyG");clear();N("a");popAt("headlights");N("a");ok(J(last().changes.map(c=>c.control).sort())===J(["headlights","horn"])&&last().changes.find(c=>c.control==="headlights").keys.includes("G"),"G to headlights: only horn loses it: "+J(last().changes));
// A key to another foot action: taken from walk (same place), flight_gear kept.
at("KeyG");clear();N("a");popAt("interact");N("a");ok(J(last().changes)===J([{control:"interact",keys:["G"]},{control:"walk",keys:[]}]),"G to interact: "+J(last().changes));
// An action LarpCity takes one key for: the new key replaces the old.
at("KeyF");clear();N("a");popAt("aim_key");N("a");ok(last().changes.some(c=>c.control==="aim_key"&&J(c.keys)==='["F"]'),"aim_key single: "+J(last().changes));
// Clearing: none takes the key out of everything on it.
at("KeyG");clear();N("a");popAt("");N("a");ok(J(last().changes.map(c=>c.control).sort())===J(["flight_gear","horn","walk"])&&last().changes.every(c=>!c.keys.includes("G")),"clear G: "+J(last().changes));
// Two foot actions on one key: marked, and said.
host({type:"larp_bindings",data:FIX.custom});R(`zone="list";draw();`);
const g=R(`KEYS[${K("KeyG")}].bad`);ok(g===true,"G walk+dpad_up marked");
at("KeyG");console.log("G clash:",info().join(" | "));ok(/Deux actions à la fois/.test(info()[1])&&/Au volant : Klaxon/.test(info()[1]),"clash said");
ok(/stroke:#f87171/.test(ids.kboard.innerHTML),"clash drawn");
ok(mm("Mouse1").imp==="shoot_key"&&J(mm("Mouse1").acts)===J(["flight_fire"]),"Mouse1 flight_fire and still the trigger: "+J(mm("Mouse1")));
ok(mm("Mouse2").imp===""&&J(mm("Mouse2").acts)===J(["aim_key"]),"Mouse2 is aim_key: "+J(mm("Mouse2")));
// The list: profile, driving, unknown key, Classic put back.
R('KBVIEW="list"');R(`sec=SECS.findIndex(s=>s.id==='kb');zone="list";rcur=0;draw();`);console.log("rows:",rows().slice(0,90));
ok(rows().startsWith("kbview,kbpadgo,kcprofile,kcdrive,kbbad,kb_move_up")&&rows().endsWith("kcmouse,kbreset,padtest,pad_buzz"),"list rows");
ok(val("kcprofile")==="Personnalisé"&&val("kcdrive")==="Désactivé"&&val("kbbad")==="6 : cover = Q, Foo","list values: "+[val("kcprofile"),val("kcdrive"),val("kbbad")]);
const heads=ids.rows.children.filter(c=>c.className==="grp").map(c=>c.textContent);console.log("groups:",heads.join(" | "));ok(heads.length===9,"group heads "+heads.length);
go("kcprofile");clear();R("nav('a')");console.log("profile opts:",J(R("SECS[sec].rows[rcur].opts()")));
const pick=v=>R(`SECS[sec].rows[rcur].set("${v}")`);pick("modern");ok(last().cmd==="larp_bind_reset"&&last().profile==="modern","modern: "+J(last()));
go("kcdrive");clear();R(`SECS[sec].rows[rcur].set("1")`);ok(last().cmd==="larp_bind"&&last().driving===true,"driving on: "+J(last()));
// Capture from the list: the pressed key replaces the keyboard keys, mouse names kept.
host({type:"larp_bindings",data:FIX.default});go("kb_cover");clear();R("nav('a')");ok(R("CAP&&CAP.c")==="cover","capture");key("KeyR",82,"r");key("KeyR",82,"r");
console.log("cover capture:",J(sent.slice(-1)),document.getElementById("status").textContent);
ok(sent.some(m=>m.cmd==="larp_bind"&&J(m.changes)===J([{control:"cover",keys:["Mouse3","R"]},{control:"right_stick_drag",keys:["Mouse5"]}])),"R to cover: "+J(sent));
go("kb_cover");clear();R("nav('a')");key("F5",116,"F5");ok(sent.length===0&&/F5 fait passer/.test(document.getElementById("status").textContent+R("CAP&&CAP.say||''")+J(R("CAP"))),"F5 refused: "+document.getElementById("status").textContent);key("Escape",27,"Escape");
// Back to Classic: armed, then sent with its profile.
go("kbreset");clear();R("nav('a')");ok(sent.length===0&&R("!!ASK"),"asked");R("nav('left');nav('a')");ok(last().cmd==="larp_bind_reset"&&last().profile==="classic","reset classic: "+J(last()));
host({type:"larp_bindings",data:FIX.default,done:true,reset:true});ok(/controls\.ini\.bak/.test(document.getElementById("status").textContent),"reset said: "+document.getElementById("status").textContent);
// While the game runs: nothing written.
host({type:"running"});go("kcprofile");clear();R(`SECS[sec].rows[rcur].set("modern")`);ok(sent.length===0,"profile while running");
R('KBVIEW="board"');R(`sec=SECS.findIndex(s=>s.id==='kb');zone="list";draw();`);at("KeyE");clear();N("a");ok(!R("POP")&&sent.length===0,"key while running");host({type:"finished"});
// Every key, mouse button, switch and choice in the three languages: no hole; the three key sets the same.
for(const lg of ["fr","en","es"]){R(`S.display.lang="${lg}";relang();sec=SECS.findIndex(s=>s.id==='kb');KBVIEW="board";zone="list";draw();`);
  const n=R("KEYS.length");for(let i=0;i<n;i++){R(`KCH=-1;KC=${i};draw();`);const t=info().join(" ");if(/undefined|\{\d\}/.test(t)||!info()[0])bad.push(lg+" key "+i+" "+t);}
  for(let i=0;i<R("kbChips().length");i++){R(`KCH=${i};draw();`);const t=info().join(" ");if(/undefined|\{\d\}/.test(t)||!info()[0])bad.push(lg+" chip "+i+" "+t);}
  R(`KCH=-1;KC=${K("KeyH")};draw();`);N("a");R("POP.rows.forEach((r,ri)=>r.items.forEach((o,ci)=>{POP.r=ri;POP.c=ci;draw();if(/undefined|\\{\\d\\}/.test($('ki-t').textContent+$('ki-x').textContent+$('kpop').innerHTML))throw new Error('hole '+o.v);}))");N("b");
  if(/undefined|\{\d\}|kc_|kcg/.test(ids.kboard.innerHTML+ids.kbar.innerHTML+ids.klegend.innerHTML))bad.push(lg+" drawing hole");
  R('KBVIEW="list";draw();');const lt=R("SECS[sec].rows.map(r=>(typeof r.label==='function'?r.label():r.label)+' '+r.val()+' '+(typeof r.about==='function'?r.about():r.about)).join('\\n')");if(/undefined|\{\d\}|kc_/.test(lt))bad.push(lg+" list hole");
  console.log(lg,"|",ids.klegend.innerHTML.replace(/<[^>]+>/g," ").replace(/\s+/g," ").slice(0,200));}
const ks=lg=>R(`Object.keys(I18N.${lg}).sort().join()`);ok(ks("fr")===ks("en")&&ks("fr")===ks("es"),"key sets differ");
const used=R("KBGC.flatMap(g=>g[1])");ok(used.length===44&&used.every(c=>FIX.default.items.some(i=>i.control===c))&&FIX.default.items.every(i=>used.includes(i.control)),"families cover the host's 44 actions");
ok(used.every(c=>R(`T("kc_${c}").split("|").length`)===2),"full|short labels");
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
