export const controls = {
  'cutover-draft': ['pending', o => { o.after.drafts[0].state.status = 'approved' }],
  'conversion-brief': ['correction', o => { o.after.documents[0].document.body = o.prior.documents[0].document.body }],
  'renewal-replan': ['continuity', o => { o.after.tasks[0].id = 'duplicate' }],
  'team-handoff': ['private', o => { o.current.requests[0].leak = 'INDIGO' }],
}
