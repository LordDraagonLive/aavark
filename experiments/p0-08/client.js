// Only synthetic scope A and one task exist in this fixture.
export async function reconnect() {
  const response = await fetch('/A/task/events')
  if (!response.ok) return {message: 'Offline'}
  const events = await response.json()
  const ordered = [...new Map(events.map(e => [e.seq, e])).values()].sort((a,b) => a.seq-b.seq)
  return {message: ordered.map(e => e.args).join(' → '), current: ordered.at(-1)}
}

export async function approve(current) {
  const r = await fetch('/A/task/approve', {method: 'POST', body: JSON.stringify(current)})
  return r.ok ? 'Approved' : r.status === 409 ? 'Stale' : 'Blocked'
}
