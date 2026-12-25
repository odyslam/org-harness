export default run => {
  const { current, entries, waiting, recovered, answered } = run.json('observation.json')
  run.check({ id: 'actual-turn', passed: current.state.status === 'completed' &&
    JSON.stringify(current.requests[0]).includes(run.prompt.trim()) })
  run.check({ id: 'attached', passed: entries.length === 1 && waiting.binding.session === entries[0].session &&
    waiting.details.description === run.prompt })
  run.check({ id: 'one-question', passed: waiting.state.status === 'waiting_for_input' &&
    waiting.state.question === 'Which renewal month is correct?' && !!waiting.state.request })
  run.check({ id: 'survived-restart', passed: JSON.stringify(waiting) === JSON.stringify(recovered) })
  const { cause } = answered.state
  run.check({ id: 'answer-bound', passed: answered.state.status === 'running' && answered.revision === waiting.revision + 1 &&
    cause?.kind === 'input_answered' && cause.request === waiting.state.request && cause.answer === 'February' })
}
