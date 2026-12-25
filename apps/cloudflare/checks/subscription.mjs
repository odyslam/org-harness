import assert from 'node:assert/strict'
import { Egress } from 'nanocode-ts/plans'
import * as Login from '../../../.deps/nanoeval/cli/Login.ts'
import * as Atif from '../../../.deps/nanoeval/src/Atif.ts'
import * as Price from '../../../.deps/nanoeval/src/Price.ts'
import * as Sse from '../../../.deps/nanoeval/src/Sse.ts'

export const model = 'gpt-6.3-astra'

export async function connect() {
  if (process.env.EVAL_AUTHORIZE !== 'synthetic-org-to-chatgpt') throw new Error('Live evaluation requires explicit authorization')
  const { headers, expiresAt } = await Login.login('codex', process.env.EVAL_AUTH_FILE)
  const account = {
    async inject(provider) {
      assert.equal(provider, 'codex')
      if (expiresAt !== undefined && expiresAt <= Date.now()) throw new Error('ChatGPT login expired')
      return { headers, generation: 'local' }
    },
    async rejected() { throw new Error('ChatGPT subscription rejected. No retry.') },
  }
  return (arm, record) => {
    const calls = []
    const claimed = new Set()
    const usage = () => Atif.sum(calls)
    return { arm, model, usage, async dispatch({ id, request }, signal) {
      assert.ok(!claimed.has(id))
      claimed.add(id)
      assert.equal(request.provider, 'codex')
      assert.equal(request.endpoint, Egress.codexResponses)
      assert.equal(request.method, 'POST')
      assert.equal(request.body.model, model)
      assert.equal(request.body.store, false)
      const call = { ...Atif.sum([]), modelCalls: 1, unmeteredRequests: 1 }
      calls.push(call)
      record(calls)
      const response = await Egress.send(account, { ...request, body: Buffer.from(JSON.stringify(request.body)) }, {
        signal: AbortSignal.any([signal, AbortSignal.timeout(30_000)]),
      })
      if (!response.ok) {
        await response.body?.cancel()
        throw new Error('ChatGPT HTTP ' + response.status)
      }
      const text = await response.text()
      const events = Sse.parse(text).messages.filter(m => m.event === 'response.completed')
      if (events.length !== 1) throw new Error('Expected one metered completion')
      const result = JSON.parse(events[0].data).response
      const u = result.usage
      const tokens = { inputTokens: u.input_tokens, outputTokens: u.output_tokens,
        cachedTokens: u.input_tokens_details.cached_tokens, reasoningTokens: u.output_tokens_details.reasoning_tokens,
        cacheWriteTokens: u.input_tokens_details.cache_write_tokens ?? 0 }
      assert.ok(Object.values(tokens).every(n => Number.isSafeInteger(n) && n >= 0))
      assert.equal(tokens.inputTokens + tokens.outputTokens, u.total_tokens)
      assert.ok(tokens.cachedTokens <= tokens.inputTokens && tokens.reasoningTokens <= tokens.outputTokens)
      Object.assign(call, tokens, { costBy: 'list', costUsd: Price.usd(Price.listed[model], tokens),
        toolCalls: result.output.filter(o => o.type === 'function_call' || o.type === 'custom_tool_call').length,
        unmeteredRequests: 0 })
      record(calls)
      assert.equal(result.model, model)
      return text
    } }
  }
}
