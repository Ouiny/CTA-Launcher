const vm=require("vm"),fs=require("fs");
const code=fs.readFileSync(__dirname+"/dash_script.js","utf8");
function el(id){const e={id,_t:"",children:[],_q:{},classList:{_s:new Set(),toggle(c,v){if(v===undefined)v=!this._s.has(c);v?this._s.add(c):this._s.delete(c);},add(c){this._s.add(c)},remove(c){this._s.delete(c)},contains(c){return this._s.has(c)}},
  style:{},offsetWidth:0,set textContent(v){this._t=String(v)},get textContent(){return this._t},set innerHTML(v){this._h=v;this.children=[];},get innerHTML(){return this._h||""},
  appendChild(c){this.children.push(c);return c},querySelector(s){return this._q[s]||(this._q[s]=el(s))},querySelectorAll(){return this.children},insertAdjacentHTML(){},setAttribute(){},scrollIntoView(){},nextSibling:{nodeValue:"?"}};return e;}
const ids={};const document={getElementById:id=>ids[id]||(ids[id]=el(id)),createElement:()=>el(""),body:el("body"),documentElement:{lang:""},hasFocus:()=>false};
const sent=[];
const ctx={document,navigator:{language:"fr-FR",getGamepads:()=>[]},window:{ipc:{postMessage:m=>sent.push(JSON.parse(m))}},addEventListener(){},requestAnimationFrame(){},setInterval(){},setTimeout(){},performance:{now:()=>0},AudioContext:function(){throw 0},console};
ctx.window.document=document;vm.createContext(ctx);ctx.globalThis=ctx;vm.runInContext(code,ctx);
const R=c=>vm.runInContext(c,ctx),H=m=>ctx.window.host(m);const bad=[];const ok=(c,w)=>{if(!c)bad.push(w);};
// Both engines installed: one list of options, a change written once (the host puts it in both files), and the
// options only one engine has carry its name.
const item=(key,value,values,only,section)=>({key,section:section||"picture",label:key,about:"",values,value,when:"now",only:only||""});
H({type:"init",settings:{console:"series-s",display:{engine_run:"vodka"}},root:"C:\\x",running:false});
ok(sent.some(m=>m.cmd==="settings_engine"&&m.engine==="vodka"),"the engine of the next start asked first");
H({type:"engine",installed:true,source:"city-amd-cta",tag:"1.4",suggest:"city-amd",vodka:{installed:true,tag:"v0.7.6",saves:true}});
H({type:"larp_settings",engine:"vodka",items:[item("crowd_density","default",["default","10%","100%"]),item("first_person_fov","default",["default","70","90"],"vodka"),item("resolution","default",["default","1280x720"],"larp")],queued:{},live:false});
const all=()=>R(`SECS.flatMap(s=>s.rows)`),row=id=>`SECS.flatMap(s=>s.rows).find(r=>r.id==="${id}")`,label=id=>R(`${row(id)}.label`);
ok(!all().some(r=>r.id==="seteng"),"no choice of whose settings");
ok(/ \(Vodka\)$/.test(label("first_person_fov"))&&/ \(Larp\)$/.test(label("resolution"))&&!/\(/.test(label("crowd_density")),"own options named: "+[label("first_person_fov"),label("resolution"),label("crowd_density")].join(" | "));
sent.length=0;R(`${row("crowd_density")}.set("10%")`);ok(sent.filter(m=>m.cmd==="larp_set").length===1&&sent.some(m=>m.cmd==="larp_set"&&m.key==="crowd_density"&&m.value==="10%"),"one write asked");
sent.length=0;R(`${row("engrun")}.set("larp")`);ok(sent.some(m=>m.cmd==="settings_engine"&&m.engine==="larp"),"the first engine follows the engine at start");
H({type:"larp_settings",engine:"larp",items:[item("resolution","default",["default","1280x720"],"larp"),item("crowd_density","10%",["default","10%","100%"])],queued:{},live:false});
ok(R("SENG")==="larp"&&all().some(r=>r.id==="resolution")&&!all().some(r=>r.id==="first_person_fov"),"the list is made again");
// The options the engines describe in English only read in French, under either engine's name of them.
H({type:"larp_settings",engine:"vodka",items:[item("crowd_density","default",["default","10%"],"vodka"),item("tex_lod_scale_global","default",["default","1"],"","untested"),item("display_mode","borderless",["default","borderless","windowed"],"vodka")],queued:{},live:false});
ok(label("crowd_density")==="Densité des piétons (Vodka)"&&label("tex_lod_scale_global")==="Distance des textures, toutes"&&R(`${row("display_mode")}.val()`)==="Sans bordure","French: "+[label("crowd_density"),label("tex_lod_scale_global"),R(`${row("display_mode")}.val()`)].join(" | "));
R(`S.display.lang="en";relang();rebuild()`);ok(label("crowd_density")==="crowd_density (Vodka)","English keeps the engine's text: "+label("crowd_density"));
// The options under headings: each page's own, an option of either engine under the same one.
R(`S.display.lang="fr";relang()`);
H({type:"larp_settings",engine:"larp",items:[item("resolution","default",["default","1280x720"],"larp"),item("upscaler","fsr",["default","fsr"]),item("motion_blur","on",["default","on"]),item("frame_rate","60",["default","60"]),item("crowd_density","default",["default","10%"],"vodka"),
  item("shadow_soft_shadows","default",["default","low"],"","untested"),item("water_quality","default",["default","low"],"","untested"),item("tex_lod_scale_global","default",["default","1"],"","untested"),item("lod_scale","default",["default","1"],"","untested"),item("vrs_enabled","default",["default","on"],"","untested")],queued:{},live:false});
const heads=id=>R(`SECS.find(s=>s.id==="${id}").rows.filter(r=>r.grp).map(r=>T(r.grp)+":"+r.id)`).join(" | ");
ok(heads("image")==="Écran:resolution | Mise à l'échelle et netteté:upscaler | Effets d'image:motion_blur","image: "+heads("image"));
ok(heads("perf")==="Fluidité:frame_rate | Charge du PC:crowd_density | Panneau de performances:ovl","perf: "+heads("perf"));
ok(heads("adv")==="Ombres:shadow_soft_shadows | Eau:water_quality | Textures:tex_lod_scale_global | Distance et détail:lod_scale | Technique:vrs_enabled","adv: "+heads("adv"));
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
