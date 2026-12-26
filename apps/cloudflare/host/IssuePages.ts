import * as Body from '../src/Body.ts'
import * as Host from './Host.ts'

export function linear(env: Host.Env): unknown {
  if (!env.LINEAR_ISSUES || !env.LINEAR_ISSUES_TOKEN) return undefined
  try { return JSON.parse(env.LINEAR_ISSUES) }
  catch { throw new Error('Invalid Linear Issues configuration') }
}

export async function fetchPage(env: Host.Env, query: unknown, signal: AbortSignal, provider: 'github' | 'linear' = 'github') {
  signal.throwIfAborted()
  if (provider !== 'github' && provider !== 'linear') throw new Error('Unknown issue source')
  const token = provider === 'linear' ? env.LINEAR_ISSUES_TOKEN : env.GITHUB_ISSUES_TOKEN
  const url = provider === 'linear' ? 'https://api.linear.app/graphql' : 'https://api.github.com/graphql'
  if (!token) throw new Error('Missing issue credential')
  let status = 0, body = ''
  try {
    const response = await fetch(new Request(url, {
      method: 'POST', redirect: 'manual', signal, cache: 'no-store',
      headers: { authorization: 'Bearer ' + token, 'content-type': 'application/json', 'user-agent': 'org-harness' },
      body: JSON.stringify(query),
    }))
    status = response.status
    if (status === 200) {
      const result = await Body.read(response, { limit: Host.limits.request_bytes, tooLarge: 'oversized', invalid: 'invalid' })
      if ('text' in result) body = result.text
      else status = result.status
    } else await response.body?.cancel()
  } catch { status = 0 }
  signal.throwIfAborted()
  return { status, body }
}
