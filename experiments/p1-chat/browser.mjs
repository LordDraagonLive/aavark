import {chromium} from 'playwright-core'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'

const {port,token,stage} = JSON.parse(readFileSync(0, 'utf8'))
assert(Number.isInteger(port) && port > 0 && port < 65536)
const origin = 'http://127.0.0.1:' + port
const browser = await chromium.launch({channel:'msedge', headless:stage !== 'preview'})
try {
  const context = await browser.newContext({serviceWorkers:'block'})
  // Only the test driver holds the synthetic grant. Never put it in the UI or a URL.
  await context.route('**/*', async route => {
    const req = route.request()
    const url = new URL(req.url())
    if (url.origin !== origin) return route.abort()
    if (url.pathname !== '/chat') return route.continue()
    await route.continue({headers:{...req.headers(),authorization:'Bearer '+token}})
  })
  const page = await context.newPage()
  const errors = []
  page.on('pageerror', () => errors.push('script error'))
  page.setDefaultTimeout(5000)
  await page.goto(origin)
  const message = page.getByRole('textbox',{name:'Message'})
  const button = name => page.getByRole('button',{name,exact:true})
  const history = page.getByRole('log')
  const visible = value => page.getByText(value,{exact:true}).waitFor()
  if (stage === 'preview') {
    await message.waitFor()
    console.log('Local fixture open. Close the window to discard this database.')
    await page.waitForEvent('close',{timeout:600000}).catch(() => {})
  } else if (stage === 'before') {
    await visible('Drafts')
    await message.fill('Studio only <b>original</b>')
    await message.press('Enter')
    await visible('Studio only <b>original</b>')
    assert.equal(await history.locator('b').count(),0)
    const stale = await context.newPage()
    await stale.goto(origin)
    await stale.getByText('Studio only <b>original</b>',{exact:true}).waitFor()
    await message.fill('Unsent studio draft')
    await button('Garden').click()
    await visible('Notes')
    assert.equal(await message.inputValue(),'')
    assert.doesNotMatch(await history.innerText(),/Studio only/)
    await message.fill('Garden only')
    await button('Send').click()
    await visible('Garden only')
    if (await stale.getByRole('textbox').isEnabled()) {
      await stale.getByRole('textbox').fill('stale write')
      await stale.getByRole('button',{name:'Send'}).click()
    }
    await stale.getByText(/out of date/).waitFor()
    assert.equal(await stale.locator('article').count(),0)
    await stale.getByRole('button',{name:'Reconnect'}).click()
    await stale.getByText('Garden only',{exact:true}).waitFor()
    console.log('PASS keyboard send, literal text, switch, draft clearing, stale tab rejection and reconnect')
  } else if (stage === 'after') {
    await page.setViewportSize({width:375,height:740})
    await visible('Garden only')
    assert.doesNotMatch(await history.innerText(),/Studio only/)
    await button('Studio').click()
    await visible('Studio only <b>original</b>')
    assert.doesNotMatch(await history.innerText(),/Garden only|stale write/)
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
    await button('Preview Pi task').click()
    await button('Approve').click()
    await button('Run sample').click()
    await visible('Local reply.')
    await visible('Execution succeeded · verified · 10 test units')
    console.log('PASS restart, scoped history, narrow viewport, UI approval, Pi receipt')
  } else {
    if (stage === 'live') {
      await visible('Studio only <b>original</b>')
      await message.fill('discard after revocation')
      console.log('VISIBLE')
    }
    await visible('Access denied. Conversation closed.')
    assert.equal(await history.locator('article').count(),0)
    assert(await message.isDisabled())
    assert.equal(await message.inputValue(),'')
    console.log('PASS revoked browser cannot replay or send')
  }
  assert.deepEqual(errors,[])
} finally {
  await browser.close()
}
