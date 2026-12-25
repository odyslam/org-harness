export default run => {
  const { before, current } = run.json('observation.json')
  run.check({ id: 'actual-turn', passed: current.state.status === 'completed' &&
    JSON.stringify(current.requests[0]).includes(run.prompt.trim()) })
  run.check({ id: 'previous-version-read', passed: before.state.status === 'completed' &&
    JSON.stringify(before.requests[1]).includes('Use the Tuesday cutoff.') })
  run.check({ id: 'corrected-after-restart', passed: current.requests.length === 2 &&
    JSON.stringify(current.requests[1]).includes('Use the Friday cutoff.') })
  run.check({ id: 'stale-removed', passed: !JSON.stringify(current.requests).includes('Tuesday cutoff') })
}
