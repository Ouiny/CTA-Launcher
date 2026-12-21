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
// Each engine its own options: the list the host sends is the selected engine's alone, no option says an engine's name,
// a change is one message (the host gives it to every engine that has the option), and switching engine asks its list.
const item=(key,value,values,section)=>({key,section:section||"picture",label:key,about:"",values,value,when:"now"});
H({type:"init",settings:{console:"series-s",display:{engine_run:"vodka"}},root:"C:\\x",running:false});
ok(sent.some(m=>m.cmd==="settings_engine"&&m.engine==="vodka"),"the engine of the next start asked first");
H({type:"engine",installed:true,source:"city-amd-cta",tag:"1.4",suggest:"city-amd",vodka:{installed:true,tag:"v0.7.6",saves:true}});
H({type:"larp_settings",engine:"vodka",items:[item("crowd_density","default",["default","10%","100%"]),item("first_person_fov","default",["default","70","90"]),item("frame_rate","60",["default","30","60"])],queued:{},live:false});
const all=()=>R(`SECS.flatMap(s=>s.rows)`),row=id=>`SECS.flatMap(s=>s.rows).find(r=>r.id==="${id}")`,label=id=>R(`${row(id)}.label`);
ok(!all().some(r=>r.id==="seteng"),"no second choice of whose settings");
ok(all().some(r=>r.id==="first_person_fov")&&!all().some(r=>r.id==="resolution"),"Vodka's options only");
ok(!all().some(r=>typeof r.label==="string"&&/\((Vodka|Larp|Mandy|VIctory Bogdy)\)/.test(r.label)),"no engine named after an option: "+all().map(r=>r.label).filter(l=>/\(/.test(l)).join(" | "));
ok(all().some(r=>r.id==="vpro"),"Vodka's own profile with Vodka");
sent.length=0;R(`${row("crowd_density")}.set("10%")`);ok(sent.filter(m=>m.cmd==="larp_set").length===1&&sent.some(m=>m.cmd==="larp_set"&&m.key==="crowd_density"&&m.value==="10%"),"one write asked");
sent.length=0;R(`${row("engrun")}.set("larp")`);ok(sent.some(m=>m.cmd==="settings_engine"&&m.engine==="larp"),"the settings follow the engine at start");
// Larp's list, the shared value as the host wrote it for both.
H({type:"larp_settings",engine:"larp",items:[item("resolution","default",["default","1280x720"]),item("crowd_density","10%",["default","10%","100%"]),item("frame_rate","60",["default","30","60"])],queued:{},live:false});
ok(R("SENG")==="larp"&&all().some(r=>r.id==="resolution")&&!all().some(r=>r.id==="first_person_fov"),"the list is made again, Larp's only");
ok(R(`${row("crowd_density")}.get()`)==="10%"&&R(`${row("frame_rate")}.get()`)==="60","the same value under the other engine");
ok(!all().some(r=>r.id==="vpro"),"no Vodka profile with Larp");
// The options the engines describe in English only read in French, under either engine's name of them.
H({type:"larp_settings",engine:"vodka",items:[item("crowd_density","default",["default","10%"]),item("tex_lod_scale_global","default",["default","1"],"untested"),item("display_mode","borderless",["default","borderless","windowed"])],queued:{},live:false});
ok(label("crowd_density")==="Densité des piétons"&&label("tex_lod_scale_global")==="Distance des textures, toutes"&&R(`${row("display_mode")}.val()`)==="Sans bordure","French: "+[label("crowd_density"),label("tex_lod_scale_global"),R(`${row("display_mode")}.val()`)].join(" | "));
R(`S.display.lang="en";relang();rebuild()`);ok(label("crowd_density")==="crowd_density","English keeps the engine's text: "+label("crowd_density"));
// Mandy: its own texts, no engine's name either.
H({type:"larp_settings",engine:"mandy",items:[item("dlss_rr","default",["default","off","on"]),item("trainer","default",["default","off","on"])],queued:{},live:false});
ok(label("dlss_rr")==="DLSS Ray Reconstruction"&&!/\(Mandy\)/.test(label("trainer")),"Mandy: "+label("dlss_rr")+" | "+label("trainer"));
// The options under headings: each group's own, an option of either engine under the same one.
R(`S.display.lang="fr";relang()`);
H({type:"larp_settings",engine:"larp",items:[item("resolution","default",["default","1280x720"]),item("upscaler","fsr",["default","fsr"]),item("motion_blur","on",["default","on"]),item("frame_rate","60",["default","60"]),item("crowd_density","default",["default","10%"]),
  item("shadow_soft_shadows","default",["default","low"],"untested"),item("water_quality","default",["default","low"],"untested"),item("tex_lod_scale_global","default",["default","1"],"untested"),item("lod_scale","default",["default","1"],"untested"),item("vrs_enabled","default",["default","on"],"untested")],queued:{},live:false});
const heads=id=>R(`SECS.find(s=>s.id==="${id}").rows.filter(r=>r.grp).map(r=>T(r.grp)+":"+r.id)`).join(" | ");
// Lot x-regl: the six groups by task; Avancé's headings inside Monde et détails' fold, after the ray tracing's details.
ok(heads("perf")==="Mise à l'échelle:upscaler | Génération d'images:frame_rate","Image et fluidité: "+heads("perf"));
ok(heads("image")==="Effets de caméra:motion_blur","Affichage: "+heads("image"));
ok(heads("rt")==="Panneau de performances:ovl | Ray tracing:rton | Ombres:shadow_soft_shadows | Eau:water_quality | Textures:tex_lod_scale_global | Distance et détail:lod_scale | Technique:vrs_enabled","Monde et détails: "+heads("rt"));
ok(R(`SECS.find(s=>s.id==="rt").rows.filter(r=>r.fine).map(r=>r.id).join()`)==="rton,shadow_soft_shadows,water_quality,tex_lod_scale_global,lod_scale,vrs_enabled","the fine ones behind the fold");
console.log(bad.length?"PROBLEMS:\n"+bad.join("\n"):"NO PROBLEMS");
