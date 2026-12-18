import assert from 'node:assert/strict'
import {trial} from './trial.mjs'

assert.throws(()=>trial('unknown'))
for(const scope of ['garden','studio']){
  const other=scope==='garden'?'studio':'garden'
  const session=trial(scope)
  const report=session.report(scope)
  assert.equal(session.report(other),null)
  assert.equal(session.read(scope,'unknown'),null)
  assert.deepEqual(report.checks.map(c=>c.state),['Passed','Passed','Skipped'])
  for(const [i,node] of report.nodes.entries()){
    assert.equal(node.scope,scope)
    assert.equal(session.read(other,node.id),null)
    assert.equal(node.next,report.nodes[i+1]?.id)
  }
  session.revoke()
  assert.equal(session.report(scope),null)
  for(const node of report.nodes)assert.equal(session.read(scope,node.id),null)
}
console.log('PASS synthetic source chains, check states, scope, revocation and unknown records')
