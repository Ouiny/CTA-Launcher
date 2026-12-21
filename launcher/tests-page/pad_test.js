// Clavier, souris et manette: the section's name, its three parts, the controller part's lines for the selected engine
// (its own ones appear and go with it, a shared one is written once for every engine), the pad drawn as it is held, and
// the way there with the pad itself. Stub as in kb_city_test.js.
const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
const FIX=JSON.parse(fs.readFileSync(__dirname+"/city/kc_real.json","utf8"));
function el(id){const e={id,_t:"",className:"",children:[],_q:{},dataset:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,offsetHeight:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];String(v).replace(/id="([^"]+)"/g,(_,x)=>{delete ids[x];});},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},getBoundingClientRect(){return {left:0,top:0,right:100,bottom:100,width:100,height:100}},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},
  nextSibling:{nodeValue:"?"}};return e;}
const ids={};const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>true};
// A DualSense as the web view gives it: the cross held, the left stick right, R2 half pressed; its vibrations noted.
const buzzed=[];let pads=[];
const ds={id:"DualSense Wireless Controller (STANDARD GAMEPAD Vendor: 054c Product: 0ce6)",connected:true,axes:[1,0,0,0],
  buttons:Array.from({length:18},(_,i)=>({pressed:i===0,value:i===0?1:i===7?.5:0})),vibrationActuator:{playEffect:(t,o)=>buzzed.push([t,o.duration])}};
const sent=[];const nav={language:"fr-FR",getGamepads:()=>pads,keyboard:{getLayoutMap:()=>({then(){}})}};
const ctx={document,navigator:nav,window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},addEventListener(){},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx),host=m=>ctx.window.host(m),J=x=>JSON.stringify(x);
const bad=[],ok=(c,what)=>{if(!c)bad.push(what);};
const kb=()=>`SECS.find(s=>s.id==="kb")`,ids_=()=>R(`${kb()}.rows.map(r=>r.id)`),row=id=>`${kb()}.rows.find(r=>r.id==="${id}")`,val=id=>R(`${row(id)}.val()`);
const item=(key,value,values,only,section)=>({key,section:section||"picture",label:"L "+key,about:"A "+key,values:["default",...values],value,when:"now",only:only||""});
const settings=(engine,items)=>host({type:"larp_settings",engine,items,queued:{},live:false});
const SHARED=["pad_controls","pad_prompts","pad_triggers","pad_strength","pad_haptics","pad_gain","pad_lightbar"];
const shared=()=>ids_().filter(i=>SHARED.includes(i)).join();

host({type:"init",settings:{console:"series-s",display:{lang:"fr"},overrides:{}},root:"C:\\g",running:false});
// Before any engine or key file: the section is there for the controller alone, no drawing.
ok(R(`${kb()}.name`)==="Clavier, souris et manette"&&J(ids_())===J(["padtest","pad_buzz"])&&!R("kbBoardOk()"),"controller alone: "+J(ids_()));
host({type:"engine",source:"city-amd",tag:"v1.4",warm:true,installed:true,city:true,suggest:"city-amd",vodka:{installed:true,tag:"v0.8.1"},bogdy:{installed:true,tag:"v3.0.0"}});
host({type:"larp_bindings",data:FIX.default});
// LarpCity selected: its keys, its mouse, then every shared controller line; no line of its own.
settings("larp",[item("frame_rate","60",["30","60"],"","picture"),item("left_stick_sensitivity","default",["50%","100%"],"vodka")]);
const all=ids_();
ok(all.indexOf("kbview")===0&&all.indexOf("kcmouse")>all.indexOf("kb_move_up")&&all.indexOf("padtest")>all.indexOf("kbreset"),"three parts in order: "+J(all));
ok(shared()===SHARED.join()&&!all.includes("left_stick_sensitivity"),"Larp's controller lines: "+shared());
// The parts' heads drawn above their first line.
R(`sec=SECS.findIndex(s=>s.id==="kb");KBVIEW="list";zone="list";rcur=0;shown="";draw();`);
const parts=ids.rows.children.filter(c=>c.className==="grp mn-part").map(c=>c.textContent);
ok(J(parts)===J(["Clavier","Souris","Manette"]),"parts: "+J(parts));
// Vodka selected: its four DualSense lines and its sticks, which leave the Image page; shared lines it has not are gone.
settings("vodka",[item("frame_rate","60",["30","60"]),item("left_stick_sensitivity","default",["50%","100%"],"vodka"),item("right_stick_curve","default",["linear","quadratic"],"vodka")]);
ok(shared()==="pad_triggers,pad_strength,pad_haptics,pad_gain","Vodka's shared lines: "+shared());
ok(ids_().includes("left_stick_sensitivity")&&ids_().includes("right_stick_curve")&&!R(`SECS.some(s=>s.id!=="kb"&&s.rows.some(r=>/_stick_/.test(r.id)))`),"Vodka's sticks here, not in Image");
ok(R(`${row("left_stick_sensitivity")}.grp`)==="mnOwn_vodka"&&R(`T("mnOwn_vodka")`)==="Propres à Vodka","Vodka's own head");
ok(R(`${row("pad_strength")}.opts().find(o=>o[0]==="off")[3]`)===true,"a value Vodka does not know cannot be chosen");
// A shared line written once: the launcher's settings, nothing to an engine's file; the same value under each engine.
sent.length=0;R(`${row("pad_triggers")}.set("0")`);
ok(sent.length===1&&sent[0].cmd==="save"&&sent[0].settings.display.pad_triggers==="0"&&!sent.some(m=>m.cmd==="larp_set"),"one save: "+J(sent.map(m=>m.cmd)));
ok(val("pad_triggers")==="Désactivé","value under Vodka: "+val("pad_triggers"));
// VIctory Bogdy selected: its three shared lines (its own ds_triggers not shown twice), its own strengths and buttons.
settings("bogdy",[item("ds_triggers","default",["on","off","auto"],"","controller"),item("ds_strength_left","default",["strong","weak"],"","controller"),item("pad_a","default",["A","B"],"","controller"),item("frame_rate","60",["60"],"","perf")]);
ok(shared()==="pad_triggers,pad_haptics,pad_lightbar"&&!ids_().includes("ds_triggers")&&ids_().includes("ds_strength_left")&&ids_().includes("pad_a"),"Bogdy's lines: "+J(ids_()));
ok(!ids_().includes("left_stick_sensitivity")&&!R(`SECS.some(s=>s.id!=="kb"&&s.rows.some(r=>r.id==="pad_a"||r.id==="ds_strength_left"))`),"Vodka's sticks gone, Bogdy's buttons not in Advanced");
ok(val("pad_triggers")==="Désactivé","the same value under Bogdy: "+val("pad_triggers"));
sent.length=0;R(`${row("pad_a")}.set("B")`);ok(sent.some(m=>m.cmd==="larp_set"&&m.key==="pad_a"&&m.value==="B"),"an engine's own line goes as its other settings");
settings("larp",[item("frame_rate","60",["30","60"])]);ok(val("pad_triggers")==="Désactivé"&&!ids_().includes("pad_a"),"the same value under Larp, Bogdy's lines gone");
// Back to the game's own: the key leaves the launcher's settings.
R(`${row("pad_triggers")}.set("")`);ok(!("pad_triggers" in R("S.display"))&&val("pad_triggers")==="Celui du jeu","back to the game's own");
// A Larp that is not one of LarpCity's builds names none of them.
host({type:"engine",source:"amd",tag:"v0.9",warm:true,installed:true,city:false,suggest:"amd",vodka:{installed:true},bogdy:{installed:true}});settings("larp",[]);
ok(shared()==="","larp-amd: no shared line: "+shared());
host({type:"engine",source:"city-amd",tag:"v1.4",warm:true,installed:true,city:true,suggest:"city-amd",vodka:{installed:true,tag:"v0.8.1"},bogdy:{installed:true,tag:"v3.0.0"}});settings("larp",[]);
// With the pad: from the drawing's switch straight to the controller part, B back to the drawing.
R(`KBVIEW="board";sec=SECS.findIndex(s=>s.id==="kb");zone="list";KCH=kbChips().findIndex(r=>r.id==="kbpadgo");draw();`);
ok(R("kbBoard()")&&R("KCH")>=0,"the switch on the drawing");R(`nav("a")`);
ok(R("KBVIEW")==="list"&&R("SECS[sec].rows[rcur].id")==="padtest","to the controller: "+R("KBVIEW")+" "+R("SECS[sec].rows[rcur].id"));
R(`nav("down")`);ok(R("SECS[sec].rows[rcur].id")==="pad_controls","down to its lines");R(`nav("a")`);ok(R("zone")==="opts","A opens its values");
R(`nav("down");nav("a")`);ok(R("S.display.pad_controls")==="pad","a value chosen with the pad");R(`nav("up")`);
// The pad drawn while its line is chosen: the cross held in PlayStation's shape, the stick, the trigger's pressure.
pads=[ds];R("padLook()");R(`rcur=SECS[sec].rows.findIndex(r=>r.id==="padtest");zone="list";draw();`);
const live=ids.panel._mn;ok(!!live&&live.style.display===""&&/<svg/.test(live.innerHTML),"pad drawn");
ok(/class="k on" cx="226" cy="86"/.test(live.innerHTML)&&/class="g2" d="M222 82/.test(live.innerHTML)&&/R2 50 %/.test(live.innerHTML)&&/cx="91\.0" cy="70\.0"/.test(live.innerHTML),"its state: "+live.innerHTML.slice(0,200));
ok(val("padtest").startsWith("DualSense"),"its name: "+val("padtest"));
R(`S.display.pad_prompts="xbox";draw();`);ok(/<text class="g" x="226" y="86">A</.test(live.innerHTML),"Xbox's letters when chosen");R(`delete S.display.pad_prompts`);
buzzed.length=0;R(`SECS[sec].rows[rcur].act()`);ok(buzzed.length===1,"A makes it vibrate");
R(`${row("pad_buzz")}.set("0")`);buzzed.length=0;R(`SECS[sec].rows.find(r=>r.id==="padtest").act();SND.move()`);ok(buzzed.length===0,"not when the launcher's vibrations are off");
R(`rcur=SECS[sec].rows.findIndex(r=>r.id==="pad_buzz");draw();`);ok(live.style.display==="none","hidden on another line");
R(`nav("b")`);ok(R("kbBoard()"),"B back to the drawing");
// Every line of the controller part in the three languages: no hole, no key, no {0}.
for(const lg of ["fr","en","es"]){R(`S.display.lang="${lg}";relang();`);
  ok(R(`${kb()}.name`)===({fr:"Clavier, souris et manette",en:"Keyboard, mouse and controller",es:"Teclado, ratón y mando"})[lg],lg+" name");
  for(const e of ["larp","vodka","bogdy"]){settings(e,e==="vodka"?[item("left_stick_curve","default",["linear"],"vodka")]:[]);
    R(`${kb()}.rows.slice(${kb()}.rows.findIndex(r=>r.id==="padtest"))`).forEach((r,i)=>{const id=R(`${kb()}.rows.slice(${kb()}.rows.findIndex(r=>r.id==="padtest"))[${i}].id`);
      const tx=R(`(r=>{const t=x=>typeof x==="function"?x():x;return [t(r.label),t(r.about),r.val(),...(r.opts?r.opts().flatMap(o=>[o[1],o[2]===undefined?"-":o[2]]):[]),r.grp?T(r.grp):"-",r.part?T(r.part):"-"];})(${kb()}.rows.slice(${kb()}.rows.findIndex(r=>r.id==="padtest"))[${i}])`);
      tx.forEach((t,j)=>{if(t==null||/undefined|\{\d\}|^mn[A-Z_]/.test(String(t))||(j<3&&t===""))bad.push(lg+" "+e+" "+id+" "+j+" => "+t);});});}}
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
