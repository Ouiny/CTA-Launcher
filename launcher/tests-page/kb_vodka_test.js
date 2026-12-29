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
host({type:"engine",source:"city-nv",tag:"v1.3.0",warm:false,installed:true,suggest:"city-nv",vodka:{installed:true,tag:"v0.8.1",saves:false}});
host({type:"larp_settings",items:[]});
const own=[["vodka:Sprint",[]],["vodka:QuickThrow",["G"]],["vodka:SwitchShoulder",["X"]],["vodka:Dive",["Ctrl"]],["vodka:VehicleAim",["Mouse2"]],["vodka:LookUp",["I"]]].map(([control,keys])=>({control,keys,note:""}));
// Both engines: Larp's actions, then Vodka's own controls in a family of their own; a change of one names it as it came.
const both=JSON.parse(J(FIX.default));both.items=both.items.concat(own);
host({type:"larp_bindings",data:both,both:true,alone:false});
R(`sec=SECS.findIndex(s=>s.id==='kb');KBVIEW="list";zone="list";draw();`);
ok(R("KBOTH&&!KALONE&&kbCity()"),"both engines, one list");
ok(R("kbg().map(g=>g[0]).join()")==="kcgMove,kcgFight,kcgAct,kcgMenu,kcgCam,kcgCar,kcgFly,kcgVod","families: "+R("kbg().map(g=>g[0]).join()"));
ok(/kb_vodka:Dive/.test(rows())&&/kbshared/.test(rows())&&/kcprofile/.test(rows()),"rows: "+rows());
ok(R(`kfull("vodka:Dive")`)==="Plonger"&&R(`kshort("vodka:Dive")`)==="Plonger"&&!/\((Larp|Vodka)\)/.test(R(`kfull("walk")+kfull("horn")`)),"labels, no engine name in brackets: "+R(`kfull("vodka:Dive")+" / "+kfull("walk")+" / "+kfull("horn")`));
// The chosen engine's list: with Vodka chosen what only Larp has is left out; with Larp chosen Vodka's own family is; none chosen, everything.
{const all=R("kbg().map(g=>g[1]).flat().join()");R(`S.display.engine_run="vodka";rcur=0;zone="list";draw();`);const v=R("kbg().map(g=>g[1]).flat().join()");
  ok(R("kbSel()")==="vodka"&&!/(^|,)walk(,|$)/.test(v)&&/vodka:Dive/.test(v)&&/(^|,)horn(,|$)/.test(v),"Vodka chosen: "+v);
  R(`S.display.engine_run="larp";rcur=0;zone="list";draw();`);const l=R("kbg().map(g=>g[1]).flat().join()");ok(!/vodka:/.test(l)&&/(^|,)walk(,|$)/.test(l)&&!/kb_vodka:Dive/.test(R("sections().find(s=>s.id==='kb').rows.map(r=>r.id).join()")),"Larp chosen: "+l);
  R(`S.display.engine_run="";rcur=0;zone="list";draw();`);ok(R("kbg().map(g=>g[1]).flat().join()")===all&&/vodka:Dive/.test(all)&&/(^|,)walk(,|$)/.test(all),"none chosen: everything");}
// The drawing with Vodka chosen: a key that only does one of Larp's own actions (walk, the plane's) is drawn free, not a failure.
{R(`S.display.engine_run="vodka";KBVIEW="board";zone="list";draw();`);const w=R(`BIND.items.find(b=>b.control==="walk").keys[0]`);
  ok(R("kbBoard()")&&R("KEYS.length")>60&&R(`KEYS.every(k=>k.acts.every(c=>!KLARP.includes(c)))`)&&!!w,"board, Vodka chosen: no action of Larp alone on a key (walk on "+w+")");
  R(`S.display.engine_run="larp";draw();`);ok(R(`KEYS.some(k=>k.acts.includes("walk"))`),"board, Larp chosen: walk on its key");
  R(`S.display.engine_run="";KBVIEW="list";rcur=0;zone="list";draw();`);}
ok(R(`kfull("vodka:LookUp")`).startsWith("Regarder en haut")&&R(`kctx("vodka:Dive")`)==="swim"&&R(`kctx("vodka:VehicleAim")`)==="car"&&R(`KSINGLE.includes("vodka:Dive")`),"contexts and one-key controls");
// Ctrl is reload on foot (Classic) and Vodka's dive while swimming: no clash; X shoots and swaps the shoulder while aiming.
ok(!R(`KEYS=kbKeys(),KEYS[${"0"}]&&KEYS.find(k=>k.code==="ControlLeft").bad`),"Ctrl: foot + swim, no clash");
ok(R(`KEYS.find(k=>k.code==="ControlLeft").acts.join()`).includes("vodka:Dive"),"Ctrl carries the dive: "+R(`KEYS.find(k=>k.code==="ControlLeft").acts.join()`));
go("kb_vodka:Dive");clear();R("SECS[sec].rows[rcur].act()");key("KeyC",67,"c");
ok(last().cmd==="larp_bind"&&J(last().changes[0])===J({control:"vodka:Dive",keys:["C"]}),"bind sent: "+J(last()));
host({type:"larp_bindings",data:both,both:true,alone:false,done:true});
ok(ids.status.textContent==="Enregistré pour Larp et Vodka. Compte au prochain lancement du jeu.","status: "+ids.status.textContent);
// Vodka alone: the same actions, only the ones it has, no profile, its own words for the file.
const alone={items:FIX.default.items.filter(b=>!["walk","pause","map","confirm","cancel","interact","radio_wheel","left_stick_drag","right_stick_drag","flight_throttle_up","flight_throttle_down","flight_roll_left","flight_roll_right","flight_fire"].includes(b.control)).concat(own),file:true,problem:"3 : B = Pause",model:"city",driving:true};
host({type:"larp_bindings",data:alone,both:false,alone:true});R("draw()");
ok(R("KALONE&&!KBOTH")&&!/kcprofile|kbshared|kb_walk|kb_flight_fire/.test(rows())&&/kcdrive/.test(rows())&&/kb_sprint/.test(rows())&&/kb_vodka:Sprint/.test(rows()),"alone rows: "+rows());
ok(R(`kfull("vodka:Dive")`)==="Plonger"&&R(`txt(SECS[sec].rows.find(r=>r.id==="kbbad").label)`)==="Ligne refusée par Vodka"&&R(`txt(SECS[sec].rows.find(r=>r.id==="kbreset").label)`)==="Remettre les touches d'origine","alone labels");
ok(R(`KEYS=kbKeys(),KEYS.filter(k=>k.mouse).every(k=>!k.imp)`),"alone: the mouse has no unasked role");
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
