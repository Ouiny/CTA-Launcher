// Runs every page test against ../ui/dash.html: node tests-page/run.js (from the launcher folder, or anywhere).
const {execFileSync}=require("child_process"),fs=require("fs"),path=require("path");
const here=__dirname,page=path.join(here,"..","ui","dash.html"),src=path.join(here,"..","src");
execFileSync(process.execPath,[path.join(here,"extract.js"),page],{stdio:"inherit"});
execFileSync(process.execPath,["--check",path.join(here,"dash_script.js")],{stdio:"inherit"});
let failed=0;
for(const f of fs.readdirSync(here).filter(f=>f.endsWith("_test.js")).sort()){
  let out="";try{out=execFileSync(process.execPath,[path.join(here,f),src],{encoding:"utf8"});}catch(e){out=(e.stdout||"")+(e.stderr||"");}
  const good=/NO PROBLEMS\s*$/.test(out);if(!good)failed++;console.log((good?"ok      ":"FAILED  ")+f);if(!good)console.log(out.split("\n").slice(-12).join("\n"));}
process.exit(failed?1:0);
