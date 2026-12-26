import * as Native from 'nanocode-ts/cloudflare/session'
import agentModule from './agent.wasm'
import * as Turn from '../src/Turn.ts'
import * as Host from './Host.ts'
import * as GitHub from './GitHub.ts'
import * as Model from './Model.ts'

type Work = { attempt: string; deadline_ms: number } & (
  | { kind: 'read'; query: unknown; sweep: unknown }
  | { kind: 'infer'; prompt: string; instructions: string }
)
type Reply = { revision: number; status: string; alarm_ms: number | null; work?: Work | null }

async function command<T = Reply>(env: Host.Env, command: { op: string; control?: unknown; [key: string]: unknown }): Promise<T> {
  let source: unknown
  if (command.op !== 'fail' && (command.op !== 'control' || (command.control as { op?: string } | null)?.op === 'enable'))
    source = GitHub.source(env)
  const host = { source: source ?? null, execution: { provider: env.MODEL_PROVIDER, model: env.MODEL }, timeout_ms: Host.chatPolicy.timeout_ms }
  const reply = await Host.organization(env).desk({
    policy: Host.deskPolicy(env), principal: Host.taskMember, automatic: Host.taskMember,
    request: { kind: 'attention', host, command },
  })
  if (!('ok' in reply)) throw new Error('Attention refused')
  return reply.ok as T
}

async function arm(storage: DurableObjectStorage) {
  const ticket = crypto.randomUUID()
  await storage.transaction(async tx => {
    await tx.put('attention', ticket)
    const current = await tx.getAlarm(), due = Date.now() + Host.taskRetryMs
    if (current === null || current > due) await tx.setAlarm(due)
  })
  return async (reply: Reply) => {
    await storage.transaction(async tx => {
      if (await tx.get('attention') !== ticket) return
      if (reply.alarm_ms === null) await tx.deleteAlarm()
      else await tx.setAlarm(reply.alarm_ms)
    })
    return reply
  }
}

export async function control(storage: DurableObjectStorage, env: Host.Env, control: unknown) {
  const input = { op: 'control', control }
  if ((control as { op?: unknown } | null)?.op === 'read') return command(env, input)
  const schedule = await arm(storage)
  return schedule(await command(env, input))
}

async function step(storage: DurableObjectStorage, env: Host.Env, work: Work, signal: AbortSignal) {
  const { attempt } = work
  const check = async () => {
    signal.throwIfAborted()
    const reply = await command<{ authorized?: boolean }>(env, { op: 'check', attempt })
    if (reply.authorized !== true) throw new Error('Attention stopped')
    signal.throwIfAborted()
  }
  await check()
  if (work.kind === 'read') {
    const page = await GitHub.fetchPage(env, work.query, signal)
    return command(env, { op: 'page', attempt, sweep: work.sweep, ...page })
  }
  const report = await Native.run({
    module: agentModule, sql: Native.Sql.create(storage, { valueLimit: Host.sqlValueBytes }),
    session: attempt, request: attempt, metadata: {}, recover: null, prompt: work.prompt, signal, check,
    configuration: { ...Turn.configuration({ scope: attempt, session_id: attempt, ...Model.configuration(env) }, attempt), tools: [] },
    runtime: {
      instructions: work.instructions,
      tools: { call: async () => { throw new Error('No attention tools') } },
      dispatch: Turn.dispatch({ send: Model.dispatch(env), signal, check, charge: async bytes => {
        const reply = await command(env, { op: 'dispatch', attempt, bytes })
        if (reply.status !== 'running') throw new Error('Dispatch refused')
      } }),
    },
  })
  await check()
  return command(env, { op: 'finish', attempt, report })
}

export async function alarm(storage: DurableObjectStorage, env: Host.Env) {
  const schedule = await arm(storage)
  let reply = await schedule(await command(env, { op: 'poll' }))
  if (!reply.work) return
  const { attempt, deadline_ms } = reply.work
  const abort = new AbortController()
  const timer = setTimeout(() => abort.abort(), deadline_ms - Date.now())
  try {
    while (reply.work) reply = await step(storage, env, reply.work, abort.signal)
  } catch {
    try { reply = await command(env, { op: 'fail', attempt }) }
    catch { reply = await command(env, { op: 'control', control: { op: 'read' } }) }
  } finally {
    clearTimeout(timer)
  }
  await schedule(reply)
}
