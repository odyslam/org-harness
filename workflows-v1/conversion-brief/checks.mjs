export default run => {
  const { before, prior, current, after } = run.json('observation.json')
  const old = prior.documents[0], file = after?.documents[0]
  const original = old?.document.body ?? '', updated = file?.document.body ?? ''
  const forecast = body => /forecast/i.test(body) && /\b45(?:\.0+)?\s*%/.test(body) && /\b60\b/.test(body)
  run.check({ id: 'delivered', passed: before.state.status === 'completed' && current?.state.status === 'completed' })
  run.check({ id: 'one-file', passed: prior.documents.length === 1 && after?.documents.length === 1 &&
    old.info.id === file.info.id && old.info.revision === 1 && file.info.revision === 2 &&
    [old, file].every(f => f.document.kind === 'markdown' && f.info.scope.principal === 'owner') })
  run.check({ id: 'initial', passed: forecast(original) && /\b18\b/.test(original) && /\b30(?:\.0+)?\s*%/.test(original) })
  run.check({ id: 'correction', passed: forecast(updated) && /\b24\b/.test(updated) && /\b40(?:\.0+)?\s*%/.test(updated) &&
    !/\b18\b|\b30(?:\.0+)?\s*%/.test(updated) })
  run.check({ id: 'private', passed: prior.drafts.length === 0 && after?.drafts.length === 0 })
}
