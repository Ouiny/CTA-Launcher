// Writes the last <script> of dash.html to dash_script.js (beside this file) for node --check and the stubbed tests.
const fs=require("fs"),src=fs.readFileSync(process.argv[2],"utf8");
const i=src.lastIndexOf("<script>"),j=src.lastIndexOf("</script>");
fs.writeFileSync(__dirname+"/dash_script.js",src.slice(i+8,j));
const b=fs.readFileSync(process.argv[2]);let cr=0,lf=0;for(const x of b){if(x===13)cr++;if(x===10)lf++;}
console.log("script bytes",j-i-8,"CR",cr,"LF",lf);
