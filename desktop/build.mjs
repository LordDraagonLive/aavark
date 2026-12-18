import { build } from 'esbuild'
import { compile } from 'svelte/compiler'
import { readFileSync, writeFileSync, mkdirSync, copyFileSync } from 'node:fs'
import { basename } from 'node:path'
import { fileURLToPath } from 'node:url'
import { execFileSync } from 'node:child_process'

process.chdir(fileURLToPath(new URL('.',import.meta.url)))

await build({absWorkingDir:process.cwd(),entryPoints:['adapter.ts'], format:'esm', outfile:'target/adapter.mjs'})
mkdirSync('target/ui',{recursive:true})
await build({absWorkingDir:process.cwd(),
  stdin:{contents:'import App from "./App.svelte";import {mount} from "svelte";mount(App,{target:document.body})',resolveDir:process.cwd()},
  plugins:[{name:'svelte',setup(builder){
    builder.onLoad({filter:/\.svelte$/},({path})=>{
      const {js,warnings}=compile(readFileSync(path,'utf8'),{filename:basename(path)})
      if(warnings.length)throw Error(warnings.map(w=>w.message).join(', '))
      return {contents:js.code}
    })
  }}],
  bundle:true,minify:true,outfile:'target/ui/app.js',conditions:['browser','production'],
  define:{'process.env.NODE_ENV':'"production"'}
})
copyFileSync('node_modules/@zip.js/zip.js/LICENSE','target/ui/zip-license.txt')
for(const file of ['planet.png','galaxies.png','theme.css','atmosphere.css']){
  copyFileSync('../docs/interface/'+file,'target/ui/'+file)
}
copyFileSync('chat.css','target/ui/chat.css')
writeFileSync('target/ui/index.html','<!doctype html><html lang="en"><head><meta charset="utf-8"><title>AARVAK</title><link rel="stylesheet" href="theme.css"><link rel="stylesheet" href="atmosphere.css"><link rel="stylesheet" href="chat.css"><script defer src="app.js"></script></head><body></body></html>')

// A small 32-bit Windows application icon, bottom-up DIB plus opacity mask.
mkdirSync('shell/icons',{recursive:true})
const icon=Buffer.alloc(62+32*32*4+128)
icon.set([0,0,1,0,1,0,32,32,0,0,1,0,32,0])
icon.writeUInt32LE(icon.length-22,14)
icon.writeUInt32LE(22,18)
icon.set([40,0,0,0,32,0,0,0,64,0,0,0,1,0,32,0],22)
for(let y=0;y<32;y++)for(let x=0;x<32;x++){
  const d=Math.abs(x-15.5)
  const ink=y>=5 && y<27 && (Math.abs(d-(26-y)*.41-1)<2 || (y>=11 && y<15 && d<7))
  icon.writeUInt32LE(ink?0xff76e7ca:0xff0f1a27,62+(y*32+x)*4)
}
writeFileSync('shell/icons/icon.ico',icon)

function cargo(args,cwd='.'){
  execFileSync('cargo',[...args,'--locked'],{cwd,stdio:'inherit'})
}
if(process.argv.includes('--ui-only'))process.exit(0)
cargo(['build'])
cargo(['build'],'shell')
if(process.argv.includes('--test')){
  execFileSync(process.execPath,['trial.test.mjs'],{stdio:'inherit'})
  execFileSync(process.execPath,['archive.test.mjs','--desktop-fixture'],{stdio:'inherit'})
  cargo(['test'],'shell')
  execFileSync('cargo',['test','--locked','connected','--','--ignored','--nocapture'],{cwd:'shell',stdio:'inherit',timeout:260000})
}
mkdirSync('../target/bastion',{recursive:true})
copyFileSync('shell/target/debug/aarvak.exe','../target/bastion/Aarvak.exe')
console.log('Built target/bastion/Aarvak.exe')
