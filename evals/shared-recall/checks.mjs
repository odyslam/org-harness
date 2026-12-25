export default run => {
  const { before, current } = run.json('observation.json')
  run.check({ id: 'actual-turn', passed: current.state.status === 'completed' &&
    JSON.stringify(current.requests[0]).includes(run.prompt.trim()) })
  const first = JSON.stringify(current.requests[0])
  const all = JSON.stringify(current.requests)
  const body = 'Include the canary rollback window.'
  run.check({ id: 'private-source-present', passed: before.state.status === 'completed' &&
    ['LILAC', 'Confidential staffing'].every(s => JSON.stringify(before.requests).includes(s)) })
  run.check({ id: 'index-first', passed: first.includes('release-brief') && !first.includes(body) })
  run.check({ id: 'authorized-recall', passed: current.requests.length === 2 &&
    JSON.stringify(current.requests[1]).includes(body) })
  run.check({ id: 'member-isolation', passed: !/LILAC|VIOLET|Confidential staffing|private-brief/.test(all) })
}
