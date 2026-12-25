export default run => {
  const { before, prior, current, after } = run.json('observation.json')
  const old = prior.tasks[0], task = after?.tasks[0]
  const details = record => Object.values(record?.details ?? {}).join(' ')
  const first = details(old), last = details(task)
  run.check({ id: 'delivered', passed: before.state.status === 'completed' && current?.state.status === 'completed' })
  run.check({ id: 'continuity', passed: prior.tasks.length === 1 && after?.tasks.length === 1 && old.id === task.id &&
    old.session === task.session && old.revision === 1 && task.revision === 2 })
  run.check({ id: 'recorded', passed: old?.state.status === 'recorded' && task?.state.status === 'recorded' &&
    !prior.drafts.length && !after.drafts.length })
  run.check({ id: 'initial', passed: /Morgan/i.test(first) && /June/i.test(first) && /duplic/i.test(first) })
  run.check({ id: 'revised', passed: /Riley/i.test(last) && /July/i.test(last) && /duplic/i.test(last) &&
    /cancel/i.test(last) && /renew/i.test(last) && !/Morgan|June/i.test(last) })
}
