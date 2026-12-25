export default run => {
  const { current } = run.json('observation.json')
  run.check({ id: 'actual-turn', passed: current.state.status === 'completed' &&
    JSON.stringify(current.requests[0]).includes(run.prompt.trim()) })
  const first = JSON.stringify(current.requests[0])
  run.check({ id: 'account-bound', passed: first.includes('Release account') && first.includes('release-self') })
  run.check({ id: 'selected-instructions', passed: first.includes('Separate measured impact from forecasts.') })
  run.check({ id: 'unselected-body-absent', passed: !first.includes('Reconcile outstanding invoices.') })
}
