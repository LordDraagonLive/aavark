import { build } from 'esbuild'
import { compile } from 'svelte/compiler'
import { readFileSync, writeFileSync } from 'node:fs'
import { createHash } from 'node:crypto'

await build({entryPoints:['adapter.ts'], format:'esm', outfile:'target/adapter.mjs'})
const { js, warnings } = compile(readFileSync('Chat.svelte','utf8'), {filename:'Chat.svelte'})
if (warnings.length) throw Error(warnings.map(w=>w.code).join(', '))
const result = await build({
  stdin:{contents:js.code+'\nimport {mount} from "svelte"; mount(Chat,{target:document.body})',resolveDir:process.cwd()},
  bundle:true, minify:true, write:false, conditions:['browser','production'],
  define:{'process.env.NODE_ENV':'"production"'}
})
const script=result.outputFiles[0].text
const digest=createHash('sha256').update(script).digest('base64')
writeFileSync('target/chat.html',`<!doctype html><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'sha256-${digest}'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
<style>${readFileSync('chat.css','utf8')}</style><body><script>${script}</script>`)
