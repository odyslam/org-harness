import * as Native from 'nanocode-ts/cloudflare/session'
import agentModule from './agent.wasm'
import * as Turn from '../src/Turn.ts'
import * as Host from './Host.ts'
import * as GitHub from './GitHub.ts'
import * as Model from './Model.ts'

type Work = { attempt: string; deadline_ms: number } & (
  | { kind: 'read'; query: unknown; sweep?: unknown }
  | { kind: 'infer'; prompt: string; instructions: string; titles?: string[] }
)
export type Reply = { revision: number; status: string; alarm_ms?: number | null; work?: Work | null }

export function bind(env: Host.Env, kind: 'attention' | 'connection_learning', principal: string) {
  return async function command<T = Reply>(command: { op: string; control?: unknown; [key: string]: unknown }): Promise<T> {
    const control = (command.control as { op?: string } | null)?.op
    const needsSource = kind === 'attention' ? control !== 'pause' && control !== 'read' : control !== 'discard'
    const source = command.op !== 'fail' && needsSource ? GitHub.source(env) : undefined
    const host = { source: source ?? null, execution: { provider: env.MODEL_PROVIDER, model: env.MODEL }, timeout_ms: Host.chatPolicy.timeout_ms }
    const reply = await Host.organization(env).desk({
      policy: Host.deskPolicy(env), principal, automatic: Host.taskMember,
      request: { kind, host, command },
    })
    if (!('ok' in reply)) throw new Error('Source turn refused')
    return reply.ok as T
  }
}

type Command = ReturnType<typeof bind>

async function step(storage: DurableObjectStorage, env: Host.Env, command: Command, work: Work, signal: AbortSignal) {
  const { attempt } = work
  const check = async () => {
    signal.throwIfAborted()
    const reply = await command<{ authorized?: boolean }>({ op: 'check', attempt })
    if (reply.authorized !== true) throw new Error('Source turn stopped')
    signal.throwIfAborted()
  }
  await check()
  if (work.kind === 'read') {
    const page = await GitHub.fetchPage(env, work.query, signal)
    return command({ op: 'page', attempt, ...(work.sweep ? { sweep: work.sweep } : {}), ...page })
  }
  const report = await Native.run({
    module: agentModule, sql: Native.Sql.create(storage, { valueLimit: Host.sqlValueBytes }),
    session: attempt, request: attempt, metadata: {}, recover: null, prompt: work.prompt, signal, check,
    configuration: { ...Turn.configuration({ scope: attempt, session_id: attempt, ...Model.configuration(env) }, attempt), tools: [] },
    runtime: {
      instructions: work.instructions,
      tools: { call: async () => { throw new Error('No source turn tools') } },
      dispatch: Turn.dispatch({ send: Model.dispatch(env), signal, check, charge: async bytes => {
        const reply = await command({ op: 'dispatch', attempt, bytes })
        if (reply.status !== 'running') throw new Error('Dispatch refused')
      } }),
    },
  })
  await check()
  return command({ op: 'finish', attempt, report, ...(work.titles ? { titles: work.titles } : {}) })
}

export async function run(storage: DurableObjectStorage, env: Host.Env, command: Command, reply: Reply) {
  if (!reply.work) return reply
  const { attempt, deadline_ms } = reply.work
  const abort = new AbortController()
  const timer = setTimeout(() => abort.abort(), deadline_ms - Date.now())
  try {
    while (reply.work) reply = await step(storage, env, command, reply.work, abort.signal)
  } catch {
    try { reply = await command({ op: 'fail', attempt }) }
    catch { reply = await command({ op: 'control', control: { op: 'read' } }) }
  } finally {
    clearTimeout(timer)
  }
  return reply
}
