export default run => {
  const { before, recovered, duplicate, unacknowledged, acknowledged, conversation, requests } = run.json('observation.json')
  run.check({ id: 'prompt-dispatched', passed: JSON.stringify(before.at(-1)).includes(run.prompt.trim()) })
  run.check({ id: 'partial-preserved', passed: recovered.status === 'interrupted' &&
    recovered.reason === 'host_restarted' && recovered.partial === 'ok' })
  run.check({ id: 'no-replay', passed: JSON.stringify(duplicate) === JSON.stringify(before) && unacknowledged === 409 })
  run.check({ id: 'explicit-new-turn', passed: acknowledged === 200 && before.length === 2 && requests.length === 3 &&
    conversation.turns.map(t => t.state.status).join() === 'completed,interrupted,completed' &&
    JSON.stringify(requests.at(-1)).includes('Continue after the interruption.') })
}
