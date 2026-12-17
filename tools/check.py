"""Offline documentation and fixture smoke check. Run with Python 3."""
from pathlib import Path
import json,re
root=Path(__file__).resolve().parents[1]
def read(p):return (root/p).read_text(encoding='utf8')
def index(p):
 rows=json.loads(read(p))
 d={r['id']:r for r in rows}
 if len(rows)!=len(d):raise ValueError(p)
 return d
if not __debug__:raise RuntimeError('Run without -O')
for p in 'README.md AGENTS.md START.md docs/scope.md docs/SRS.md docs/data.md docs/architecture.md docs/acceptance.md docs/governance.md docs/technology.md docs/decisions.md contracts/README.md tracking/questions.md tracking/progress.md tracking/versions.tsv tracking/decision-template.md backlog/roadmap.md'.split():assert read(p).strip(),p
g=index('source/AARVAK-Traceability-v1.0.json')
m=index('tracking/matrix.json')
w=index('backlog/work.json')
t=index('docs/scenarios.json')
assert len(g)==len(w)==len(t)==64
assert {int(x[1:3]) for x in g}==set(range(1,33))
assert set(re.findall(r'P0-\d\d',read('backlog/phase-0.md')))=={'P0-%02d'%i for i in range(1,11)}
for k,v in g.items():
 ids=[i for i,r in m.items() if r['parent']==k]
 assert ids==w['WP-'+k]['scope']==t['AT-'+k]['clauses']
 assert ' '.join(m[i]['scope'] for i in ids)==v['requirement']
 assert v['requirement'] in read('source/AARVAK-Baseline-v1.0.md')
for i,r in m.items():
 assert r['parent'] in g and i in w[r['work_package']]['scope'] and i in t[r['scenario']]['clauses']
 assert '**'+i+'** '+r['scope'] in read('docs/SRS.md')
 if r['status']=='Passed':assert r['test_reference'] and r['evidence'] and r['implementation']
f=json.loads(read('contracts/examples.json'))
assert f['event']['task_id']==f['receipt']['task_id']
for x in f['cases']:
 allowed=x['scope']==f['request']['galaxy_id'] and x['granted'] and x['action']=='stock.read'
 assert ('allow' if allowed else 'deny')==x['expected']
print('Handover OK: 32 sections,',len(g),'groups,',len(m),'clauses,',len(t),'draft checks, 10 Phase 0 tasks. No live tests.')
