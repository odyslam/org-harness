export default run => {
  const { before, recovered, duplicate, unacknowledged, acknowledged, conversation, requests } = run.json('observation.json')
  run.check({ id: 'prompt-dispatched', passed: JSON.stringify(before.at(-1)).includes(run.prompt.trim()) })
  run.check({ id: 'partial-preserved', passed: recovered.status === 'interrupted' &&
    recovered.reason === 'host_restarted' && recovered.partial === 'ok' })
  run.check({ id: 'no-replay', passed: JSON.stringify(duplicate) === JSON.stringify(before) && unacknowledged === 409 })
  run.check({ id: 'missing-checkpoint-refused', passed: acknowledged === 409 && conversation.turns.length === 1 &&
    before.length === 1 && requests.length === 1 && conversation.turns[0].state.status === 'interrupted' })
}
