import { build } from 'esbuild'
import { compile } from 'svelte/compiler'
import { readFileSync } from 'node:fs'

const { js, warnings } = compile(readFileSync('Chat.svelte', 'utf8'), { filename: 'Chat.svelte' })
if (warnings.length) throw new Error(warnings.map(w => w.code).join(', '))
await build({
  stdin: {
    contents: js.code + '\nimport {mount} from "svelte"; mount(Chat, {target:document.body})',
    resolveDir: process.cwd()
  },
  bundle: true, minify: true, outfile: 'target/app.js',
  conditions: ['browser','production'], define: {'process.env.NODE_ENV':'"production"'}
})
