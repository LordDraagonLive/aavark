import assert from 'node:assert/strict'
import {accessRequest, routeOf, permits} from './chat-routing.mjs'
for(const level of ['public','internal','confidential','restricted']){
  assert.equal(accessRequest('/access '+level),level)
  assert.equal(accessRequest('Bernard, change this chat to '+level+'.'),level)
  assert.equal(permits('ollama',level),level!=='restricted')
  for(const provider of ['openai-codex','github-copilot']){
    assert.equal(routeOf({digest:'pi:'+provider}),provider)
    assert.equal(permits(provider,level),level==='public')
  }
}
assert.equal(accessRequest('Quote: Bernard, change this chat to public'),undefined)
assert.equal(accessRequest('/access public and send my notes'),undefined)
assert.equal(permits('other','public'),false)
assert.equal(permits('openai','public'),false)
console.log('PASS chat access, provider binding and local commands')
