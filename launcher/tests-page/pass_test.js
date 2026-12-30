const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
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
// The group's password: typed once in the Multijoueur tab, never shown nor kept by the page, sent with what is the group's.
const clear=()=>{sent.length=0;},J=x=>JSON.stringify(x),E=i=>document.getElementById(i),cmd=c=>sent.find(m=>m.cmd===c);
const st=()=>E("status").textContent,pw=()=>E("a-pw").textContent,type=t=>[...t].forEach(k=>key("",0,k));
const row=id=>"SECS.find(s=>s.id==='multi').rows.find(r=>r.id==='"+id+"')",act=id=>R(row(id)+".act()"),val=()=>R(row("mu_pw")+".val()");
host({type:"init",settings:{console:"series-s",display:{online_name:"Moi",lang:"fr",dash_intro:"0",engine_run:"vodka",save_share:"0",online_server:"203.0.113.10:27025"},overrides:{}},root:"C:\\g",running:false});
host({type:"engine",source:"city-nv",tag:"v1.3.0",warm:false,installed:true,suggest:"city-nv",vodka:{installed:true,tag:"v0.8.1",saves:false}});
R("if(typeof introEnd==='function')introEnd(true);");
ok(!!cmd("online_pw"),"asked at the start whether one is kept");
host({type:"online_info",engines:["vodka"],mods:{vodka:0},shared:[]});host({type:"online_pw",set:false,done:false,error:null});
R("sec=SECS.findIndex(s=>s.id==='multi');zone='list';rcur=0;page(true);draw()");
ok(/ouvertes à tous/.test(val())&&R("V.blocks.find(b=>b.k==='more').ids.length")===3,"none kept, said on its line: "+val());
// Typing: every key goes to the field (those the page uses too), as dots only.
clear();act("mu_pw");ok(R("!!(ASK&&ASK.pw)")&&E("a-pw").classList.contains("on"),"the field is open");
type("aEm r");ok(pw()==="•••••▏"&&R("ASK.pw.v")==="aEm r","typed as dots: "+pw());
key("Backspace",8,"Backspace");ok(pw()==="••••▏"&&R("!!ASK"),"Backspace erases one: "+pw());
fire("keydown",{key:"@",ctrlKey:true,altKey:true});ok(R("ASK.pw.v")==="aEm @","AltGr types: "+R("ASK.pw.v"));
const v=fire("keydown",{key:"v",ctrlKey:true});ok(!v.prevented&&R("ASK.pw.v")==="aEm @","Ctrl+V is left to the paste");
fire("paste",{clipboardData:{getData:()=>" 26\r\n"}});ok(R("ASK.pw.v")==="aEm @26","pasted: "+R("ASK.pw.v"));
type("x".repeat(30));ok(R("ASK.pw.v").length===24&&/Trop long/.test(E("a-text").textContent),"24 at most, said");
fire("paste",{clipboardData:{getData:()=>"yy"}});ok(R("ASK.pw.v").length===24,"a paste too long is refused, not cut");
key("Enter",13,"Enter");ok(J(sent.filter(m=>m.cmd==="online_pw_set").map(m=>m.pw))===J(["aEm @26"+"x".repeat(17)])&&!R("ASK"),"sent once: "+J(sent.map(m=>m.cmd)));
host({type:"online_pw",set:true,done:true,error:null});ok(/enregistré/.test(st())&&val()==="••••••••","kept: "+st()+" "+val());
clear();R('post("save")');ok(!/aEm/.test(J(sent)),"not in the settings");
ok(!/aEm/.test(J(Object.values(ids).map(e=>[e._t,e._h])))&&!/aEm/.test(J(R("[S,MUPW,MUL]"))),"nowhere in the page once typed");
// Nothing typed keeps nothing; Escape gives up; the one kept can be removed, only when chosen.
clear();act("mu_pw");ok(!R("!!ASK.pw"),"asked first when one is kept");key("Escape",27,"Escape");ok(!sent.length,"Escape changes nothing: "+J(sent));
act("mu_pw");R("askEnd(true)");ok(R("!!ASK.pw"),"to change it");key("Enter",13,"Enter");ok(!cmd("online_pw_set"),"an empty one is not sent");
act("mu_pw");R("askEnd(false,true)");ok(!!cmd("online_pw_drop"),"removed when chosen");
host({type:"online_pw",set:false,done:true,error:null});ok(/enlevé/.test(st()),"said: "+st());
// Another question afterwards has no field.
R('ask("x","y","",()=>{})');ok(!E("a-pw").classList.contains("on"),"no field on another question");R("askEnd(false)");
// A protected session without the password: asked for it, then joined.
const rows=[{dedicated:true,code:"",address:"203.0.113.10:27025",name:"CTA",host:"Dedicated",about:"",players:1,max:8,password:true},{dedicated:false,code:"UDR-4ZK",address:"",name:"CTA story 2",host:"Lou",about:"",players:1,max:2,password:true}];
host({type:"online_list",relay:"203.0.113.10:27019",ok:true,rows});R("page(true);draw()");
clear();act("mu_s1");ok(/mot de passe/.test(E("a-text").textContent)&&!cmd("launch"),"told it is protected: "+E("a-text").textContent);
R("askEnd(true)");type("secret");key("Enter",13,"Enter");ok(cmd("online_pw_set").pw==="secret","typed from the session");
host({type:"online_pw",set:true,done:true,error:null});ok(E("a-title").textContent==="Rejoindre la session","then asked to join: "+E("a-title").textContent);
R("askEnd(true)");let l=cmd("launch")||{};ok(l.online&&l.online.do==="join"&&l.online.code==="UDR-4ZK"&&!/secret/.test(J(l)),"joined, the password not in the page's request: "+J(l.online));host({type:"idle"});
clear();act("mu_s0");R("askEnd(true)");l=cmd("launch")||{};ok(l.online&&l.online.do==="server","the protected server joined");host({type:"idle"});
// Its code copied goes by the same rule.
host({type:"online_pw",set:false,done:false,error:null});clear();host({type:"online_clip",for:"vodka",kind:"code",value:"UDR-4ZK"});
ok(E("a-title").textContent==="Mot de passe du groupe"&&!cmd("launch"),"the same from its code");R("askEnd(false)");
// Not kept: what waited does not go on.
act("mu_s1");R("askEnd(true)");type("s");key("Enter",13,"Enter");clear();host({type:"online_pw",set:false,done:true,error:"Mot de passe du groupe non gardé : x"});
ok(!R("ASK")&&/non gardé/.test(st()),"not kept, said: "+st());
// What the game says: refused, then good; a session created that nothing says protected.
host({type:"online_pw",set:true,done:false,error:null});host({type:"running",exe:"vodka.exe",variant:"Vodka"});
host({type:"online",engine:"vodka",active:false,error:"Invalid server password",refused:true});ok(/Mot de passe refusé/.test(st())&&/refusé/.test(val()),"refused, clearly: "+st());
host({type:"online",engine:"vodka",active:true,host:false,code:"UDR-4ZK",players:2,names:[]});ok(val()==="••••••••"&&!/attention/.test(st()),"then in: "+st());
host({type:"online",engine:"vodka",active:true,host:true,code:"UDR-4ZK",players:1,names:[],locked:null});ok(/attention/.test(st()),"an unconfirmed session is said: "+st());
host({type:"online",engine:"vodka",active:true,host:true,code:"UDR-4ZK",players:1,names:[],locked:true});ok(!/attention/.test(st())&&/UDR-4ZK/.test(st()),"a protected one is not: "+st());
host({type:"online_pw",set:false,done:false,error:null});host({type:"online",engine:"vodka",active:false,error:"Incorrect lobby password",refused:true});ok(/il faut un mot de passe/.test(st()),"refused without one: "+st());
host({type:"finished",code:0,seconds:10});
// One that cannot be read is said, in the reader's language too.
const lost="Mot de passe du groupe illisible : tape-le à nouveau dans l'onglet Multijoueur.";
host({type:"online_pw",set:false,done:false,error:lost});ok(/retaper/.test(val()),"unreadable: "+val());
R('S.display.lang="en"');ok(/type it again/.test(R("said("+J(lost)+")")),"in English");
ok(["fr","en","es"].every(g=>R("Object.keys(I18N.fr).filter(k=>/^muPw/.test(k)).every(k=>I18N."+g+"[k])")),"every text in three languages");
console.log(bad.length?bad.join("\n"):"NO PROBLEMS");
