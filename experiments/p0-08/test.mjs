import {build} from 'esbuild'
import {compile} from 'svelte/compiler'
import {chromium} from 'playwright-core'
import {readFileSync} from 'node:fs'
import {gzipSync} from 'node:zlib'
import assert from 'node:assert/strict'

const browser = await chromium.launch({channel:'msedge', headless:true})
try {
  console.log('Edge', browser.version())
  for (const svelte of [true, false]) {
    const file = svelte ? 'view.svelte' : 'view.jsx'
    const source = readFileSync(file, 'utf8')
    const contents = svelte
      ? compile(source, {filename:file, dev:false}).js.code +
        '\nimport {mount} from "svelte"; mount(View,{target:document.body})'
      : source
    const start = performance.now()
    const result = await build({stdin:{contents,resolveDir:process.cwd(),loader:'jsx'},
      conditions:['browser','production'], bundle:true, minify:true, write:false,
      define:{'process.env.NODE_ENV':'"production"'}})
    const bytes = result.outputFiles[0].contents
    console.log(file, 'lines', source.trim().split('\n').length, 'build ms',
      Math.round(performance.now()-start), 'bytes',bytes.length,'gzip',gzipSync(bytes).length)
    const page = await browser.newPage()
    page.setDefaultTimeout(4000)
    const events = [{seq:1,args:'one'},{seq:2,args:'two'}]
    let offline = true
    const outcomes = new Set()
    await page.route('**/*', async route => {
      const request = route.request()
      const url = request.url()
      if (url === 'http://fixture.invalid/') return route.fulfill({contentType:'text/html',body:'<!doctype html><body></body>'})
      if (url === 'http://fixture.invalid/A/task/events') {
        if (offline) return route.fulfill({status:503})
        return route.fulfill({json:[...events].reverse().concat(events[0])})
      }
      if (url === 'http://fixture.invalid/A/task/approve' && request.method() === 'POST') {
        const {seq,args} = JSON.parse(request.postData())
        if (seq !== events.at(-1).seq || args !== events.at(-1).args) return route.fulfill({status:409})
        outcomes.add('A/task/'+seq)
        return route.fulfill({json:{receipt:'A/task/'+seq}})
      }
      return route.abort()
    })
    await page.goto('http://fixture.invalid/')
    await page.addScriptTag({content:result.outputFiles[0].text})
    const key = k => page.keyboard.press(k)
    const output = text => page.locator('output').getByText(text,{exact:true}).waitFor()
    await page.getByRole('button',{name:'Reconnect'}).waitFor()
    await key('Tab')
    const failed = page.waitForResponse(r => r.status() === 503)
    await key('Enter')
    await failed
    await output('Offline')
    assert(await page.getByRole('button',{name:'Approve'}).isDisabled())
    offline = false
    await key('Enter')
    await output('one → two')
    events.push({seq:3,args:'three'})
    await key('Tab')
    await key('Space')
    await output('Stale')
    assert.equal(outcomes.size,0)
    await page.reload()
    await page.addScriptTag({content:result.outputFiles[0].text})
    await page.getByRole('button',{name:'Reconnect'}).waitFor()
    await key('Tab')
    await key('Enter')
    await output('one → two → three')
    await key('Tab')
    await key('Enter')
    await output('Approved')
    const changed = await page.evaluate(async body => (await fetch('/A/task/approve',
      {method:'POST',body:JSON.stringify(body)})).status,{seq:3,args:'changed'})
    assert.equal(changed,409)
    const receipt = await page.evaluate(async body => (await fetch('/A/task/approve',
      {method:'POST',body:JSON.stringify(body)})).json(),events.at(-1))
    assert.equal(receipt.receipt,'A/task/3')
    assert.deepEqual([...outcomes],['A/task/3'])
    console.log('PASS offline, ordered replay, stale rejection, reload, keyboard approval, changed arguments, duplicate')
    await page.close()
  }
} finally {
  await browser.close()
}
