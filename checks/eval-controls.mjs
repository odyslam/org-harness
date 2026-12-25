export const controls = {
  'shared-recall': ['member-isolation', o => { o.current.requests[0].leak = 'LILAC' }],
  'corrected-recall': ['stale-removed', o => { o.current.requests[1].stale = 'Use the Tuesday cutoff.' }],
  'procedure-context': ['unselected-body-absent', o => { o.current.requests[0].extra = 'Reconcile outstanding invoices.' }],
  'pending-draft': ['persisted-for-human', o => { o.draft.state.status = 'accepted' }],
  'task-question': ['answer-bound', o => { o.answered.state.cause.request = 'different-question' }],
  'first-interruption': ['missing-checkpoint-refused', o => { o.acknowledged = 200 }],
  'interrupted-turn': ['no-replay', o => { o.duplicate.push(o.before.at(-1)) }],
}
