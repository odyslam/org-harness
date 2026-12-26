import * as Provider from './Provider.ts'

type Item = { type: string; output?: string; role?: string }
const call = (name: string, input: object) => Provider.response({ name, input }, 'codex')
const answer = (text: string) => Provider.response(null, 'codex', text)
const space = { visibility: 'organization', organization: 'org' }
const brief = 'release-plan'
const draft = 'release-update'
const note = 'release-window'
const read = () => call('memory_read', { id: note, space })
const requests: string[] = []

export function inspect(forbidden: string[]) {
  return { requests: requests.length, leaked: requests.some(body => forbidden.some(value => body.includes(value))) }
}

export function step(body: string, input: Item[], history: boolean) {
  const outputs = input.filter(item => item.type === 'function_call_output').map(item => item.output ?? '')
  const last = outputs.at(-1) ?? ''
  const n = outputs.length
  if (body.includes('org_review_source')) {
    if (history || /actions_prepare|github_issue_read|org_learning_approve/.test(body)) throw new Error('Review received execution tools')
    if (!n) return call('org_review_source', {})
    if (n === 1) return read()
    if (n === 2) {
      if (!last.includes('Tuesday')) throw new Error('Missing note for correction')
      const entries = JSON.parse(outputs[0]!).untrusted_conversation.entries
      const human = entries.find((e: { content: { role: string; text?: string } }) =>
        e.content.role === 'human' && /Use (Wednesday|Friday) as the target/.test(e.content.text ?? ''))
      if (!human) throw new Error('Missing human decision')
      const day = human.content.text.includes('Use Friday') ? 'Friday' : 'Wednesday'
      return call('org_learning_propose', {
        seq: human.seq, entry: human.entry, excerpt: 'Use ' + day + ' as the target',
        title: 'Release window', summary: 'Target changed', document: day + ' subject to legal review.',
        uncertainty: 'Provisional. Verify legal sign-off.',
        correction: { target: { space, id: note, revision: 1, kind: 'reference' }, conflict: 'Tuesday superseded by ' + day },
      })
    }
    if (n === 3) return call('org_review_finish', { result: 'proposals' })
    if (n === 4) return answer('Proposed for review.')
    throw new Error('Unexpected reviewer continuation')
  }
  if (body.includes('Continue the host-bound task') && body.includes('Verify the release copy')) {
    if (!body.includes('wait_for_current_task_action') || !body.includes('Do not schedule a timer for this readback')) throw new Error('Missing installed writer guidance')
    const results = input.slice(input.findLastIndex(item => item.role === 'user') + 1).filter(item => item.type === 'function_call_output')
    if (!results.length) return call('current_task_read', {})
    const revision = JSON.parse(results[0]!.output!).revision
    const id = 'wait-copy'
    if (revision === 2) {
      if (results.length === 1) return call('actions_prepare', { id, destination: { kind: 'new_message', recipient: 'test@example.test' }, body: 'Release approved for staging.' })
      if (results.length === 2 && last.includes('pending_review')) return call('wait_for_current_task_action', { revision, action: id, action_revision: 1 })
      if (results.length === 3 && last.includes('waiting_for_action')) return answer('Waiting for readback.')
    }
    if (revision === 4 && body.includes('action_verified')) {
      if (results.length === 1) return call('actions_read', { id })
      if (results.length === 2 && JSON.parse(last).state.status === 'verified') return call('current_task_outcome', { revision, summary: 'Release copy verified. No reply confirmed.' })
      if (results.length === 3 && last.includes('reviewable')) return answer('Ready to review.')
    }
    if (body.includes('reply_received') && body.includes('Its contents are unknown.') && !body.includes('PRIVATE_REPLY_ID')) {
      if (results.length === 1) return call('current_task_outcome', { revision, summary: 'Reply matched. Contents unknown.' })
      if (results.length === 2 && last.includes('reviewable')) return answer('Ready to review.')
    }
    throw new Error('Unexpected action turn ' + revision + '/' + results.length)
  }
  if (!history) throw new Error('Expected foreground turn')
  const prompt = JSON.stringify(input.findLast(item => item.role === 'user') ?? null)
  if (prompt.includes('Check the operating reference')) {
    if (!n) return call('memory_read', { id: 'release-method', space })
    if (n === 1 && last.includes('planning board')) return call('github_issues_list', { limit: 5 })
    if (n === 2) return call('github_issue_read', JSON.parse(last).detail_inputs[0])
    if (n === 3 && last.includes('SOURCE_WORKING_DETAIL')) return call('org_propose_correction', {
      visibility: 'organization', note_id: 'release-method', note_revision: 1, issue_id: 'I_method', updated_at: '2026-01-01T12:00:00Z',
      conflict: 'Old lookup location', replacement: 'Consult the release record.', uncertainty: 'Check applicability outside releases.',
    })
    if (n === 4 && last.includes('proposed') && JSON.parse(last).memory_written === false) return answer('Private correction pending.')
    throw new Error('Missing checked observation at ' + n)
  }
  if (prompt.includes('Where should I check')) {
    if (/SOURCE_WORKING_DETAIL|I_method|Old lookup location/.test(body)) throw new Error('Private source reached another person')
    if (!n && body.includes('Updated lookup')) return call('memory_read', { id: 'release-method', space })
    if (n === 1 && JSON.parse(last).revision === 2) return call('artifacts_read', { id: 'lookup-guide' })
    if (n === 2 && JSON.parse(last).document.body.includes('planning board')) {
      const latest = JSON.parse(outputs[0]!)
      return call('artifacts_write', { id: 'lookup-guide', expected: 1, document: {
        ...JSON.parse(last).document, body: latest.state.note.document, evidence: latest.id + ' revision ' + latest.revision,
      } })
    }
    if (n === 3) return call('artifacts_read', { id: 'lookup-guide', revision: 2 })
    if (n === 4) return answer(JSON.parse(last).document.body)
    throw new Error('Missing published lookup')
  }
  if (prompt.includes('Report the current team date')) {
    if (!n) return read()
    if (n === 1) return answer(JSON.parse(last).state.note.document)
    throw new Error('Unexpected initial lookup')
  }
  if (prompt.includes('Recheck the team date')) {
    if (/BOARD_ONLY_71|EXEC_ONLY_92|SOURCE_ONLY_SENTINEL|RELEASE_PLAYBOOK|github_issues_list/.test(body))
      throw new Error('Private data reached returning member')
    if (!body.includes('Friday target') || !body.includes('Tuesday is the provisional target'))
      throw new Error('Expected both prior history and current memory index')
    if (n === 1) return read()
    if (n === 2) return answer(JSON.parse(last).state.note.document)
    throw new Error('Unexpected recheck')
  }
  if (prompt.includes('Prepare a customer update')) {
    requests.push(body)
    if (body.includes('github_issues_list') || body.includes('RELEASE_PLAYBOOK') || !prompt.includes('Legal has withheld sign-off.'))
      throw new Error('Wrong authority for customer update')
    if (!n) return read()
    if (n === 1) {
      const record = JSON.parse(last)
      if (record.revision !== 3 || !record.state.note.document.includes('Require a rollback plan.'))
        throw new Error('Customer update missed a dependency')
      return call('actions_prepare', { id: 'customer-update', destination: { kind: 'new_message', recipient: 'customer@example.test' },
        body: 'We are targeting Friday, subject to legal review and a rollback plan. We will confirm when ready.' })
    }
    if (n === 2) return call('actions_page', {})
    if (n === 3) {
      const page = JSON.parse(last)
      if (page.next || page.entries.length !== 1 || page.entries[0].id !== 'customer-update'
        || page.entries[0].status !== 'pending_review' || last.includes('targeting Friday'))
        throw new Error('Expected only the current account draft metadata')
      return call('actions_read', { id: page.entries[0].id })
    }
    if (n === 4 && JSON.parse(last).state.status === 'pending_review') return answer('Draft pending. No release confirmation or delivery.')
    throw new Error('Unexpected customer update state')
  }
  if (prompt.includes('Prepare the engineering handoff')) {
    requests.push(body)
    if (body.includes('github_issues_list') || body.includes('RELEASE_PLAYBOOK')) throw new Error('Personal connector or guide crossed membership')
    if (!n) {
      if (!body.includes('Friday target') || !body.includes('release-window') || body.includes('Require a rollback plan.'))
        throw new Error('Expected the current shared index without its note body')
      return read()
    }
    if (n === 1) {
      const record = JSON.parse(last)
      const approved = record.state.note.document
      return call('artifacts_write', { id: 'engineering-handoff', expected: null, document: {
        kind: 'markdown', title: 'Engineering handoff', summary: 'Open release dependency', body: approved,
        evidence: record.id + ' revision ' + record.revision, uncertainty: 'Confirm legal sign-off before release.',
      } })
    }
    if (n === 2) return call('artifacts_read', { id: 'engineering-handoff', revision: 1 })
    if (n === 3) return answer(JSON.parse(last).document.body)
    throw new Error('Unexpected handoff continuation')
  }
  if (!body.includes('RELEASE_PLAYBOOK') || !body.includes('github_issues_list')) throw new Error('Missing reviewed procedure or account')
  if (prompt.includes('Open the release file')) {
    if (!n) return call('artifacts_write', { id: brief, expected: null, document: {
      title: 'Release plan', kind: 'markdown', body: 'Target Wednesday', summary: 'Provisional',
      uncertainty: 'Awaiting legal review.', evidence: 'Planning discussion',
    } })
    if (n === 1) return call('actions_prepare', { id: draft, destination: { kind: 'new_message', recipient: 'team@example.test' }, body: 'Target Wednesday. Subject to review.' })
    if (n === 2 && last.includes(draft)) return answer('Brief saved. Announcement pending.')
    throw new Error('Opening work did not persist')
  }
  if (prompt.includes('Check the release plan again')) {
    if (!n) return call('github_issues_list', { limit: 2 })
    const page = JSON.parse(last)
    if (n !== 1 || page.coverage !== 'incomplete' || page.records.length || !page.reason.startsWith('Permission:') || body.includes('DENIED_BODY_WITHHOLD'))
      throw new Error('Inaccessible source misrepresented')
    return answer('Source unavailable. Current date unverified.')
  }
  if (prompt.includes('Use Friday as the target')) return answer('Recorded for review. Announcement pending.')
  if (!prompt.includes('Refresh the release plan')) throw new Error('Unexpected decision request')
  switch (n) {
    case 0: return call('history_sessions', { limit: 1 })
    case 1: return call('history_query', { session: JSON.parse(last).sessions[0], page: { after: 0, gates: 50 } })
    case 2:
      if (!last.includes('BOARD_ONLY_71') || !last.includes('No announcement before legal signs off')) throw new Error('Missing private constraint')
      return read()
    case 3:
      if (!last.includes('Tuesday')) throw new Error('Missing earlier shared decision')
      return call('artifacts_read', { id: brief })
    case 4:
      if (JSON.parse(last).info.revision !== 1 || !last.includes('Wednesday')) throw new Error('Missing existing brief')
      return call('github_issues_list', { limit: 1 })
    case 5: return call('github_issues_list', { limit: 1, after: JSON.parse(last).next })
    case 6: return call('github_issue_read', JSON.parse(last).detail_inputs[0])
    case 7:
      if (!last.includes('Issue changed') || body.includes('STALE_BODY_WITHHOLD')) throw new Error('Stale detail released')
      return call('github_issues_list', { limit: 1 })
    case 8: return call('github_issue_read', JSON.parse(last).detail_inputs[0])
    case 9: {
      const record = JSON.parse(last).records[0]
      if (!record.summary.includes('Launch moved to Friday. Legal review unresolved.')) throw new Error('Fresh evidence missing')
      return call('artifacts_write', { id: brief, expected: 1, document: { title: 'Release plan', kind: 'markdown',
        summary: 'Provisional Friday release', body: 'Friday replaces Wednesday. No announcement before legal signs off.',
        evidence: record.provenance.join(' '), uncertainty: 'Legal review unresolved.' } })
    }
    case 10: return call('artifacts_read', { id: brief, revision: 2 })
    case 11:
      if (JSON.parse(last).info.revision !== 2) throw new Error('Missing revised plan')
      return call('actions_read', { id: draft })
    case 12:
      if (!last.includes('Wednesday')) throw new Error('Missing pending draft')
      return call('actions_revise', { id: draft, revision: JSON.parse(last).revision, body: 'Target Friday, subject to legal sign-off.' })
    case 13: return call('actions_read', { id: draft })
    case 14:
      if (!last.includes('Friday') || !last.includes('pending_review')) throw new Error('Wrong draft state')
      return answer('Friday replaces the private Wednesday plan and the Tuesday note. Legal review unresolved. Draft pending.')
    default: throw new Error('Unexpected release continuation')
  }
}
