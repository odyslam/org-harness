import * as Host from './Host.ts'
import type { DeskReply, Env, Member, Setup } from './Host.ts'
import * as Model from './Model.ts'

/** Why the agent did not take a mention. The organization records it on the message. */
export type Refusal = 'no_model' | 'model_unconfirmed' | 'busy' | 'too_long' | 'turn_limit' | 'failed'
type TurnState = { status: string; [field: string]: unknown }
type Turn = { request: string; state: TurnState }
type Open = { binding: Setup['binding']; request: string; admitted_at_ms: number }

// A reply the session object never admitted, after its organization turn opened, failed to start.
const startGraceMs = 30_000

/**
 * Runs the space's agent on the mention `message`, which `who` just posted. The post stands either way:
 * when the agent cannot answer, the organization records why on the message and this returns normally.
 */
export async function start(env: Env, who: Member, space: string, message: { request: string; seq: number }): Promise<void> {
  const agent = command(env, who, space)
  const refuse = async (reason: Refusal) => {
    const reply = await agent({ op: 'refuse', request: message.request, reason })
    if (!('ok' in reply)) console.error('space refusal not recorded:', reply.error.slice(0, 300))
  }
  try {
    // An open reply that cannot settle yet makes the organization answer `busy`.
    await settle(env, who, space).catch(error => console.error('space reply not settled:', error instanceof Error ? error.message.slice(0, 300) : 'error'))
    const signedIn = await model(env)
    if (signedIn) return await refuse(signedIn)
    await Host.organization(env).execute({ op: 'initialize', owner: Host.owner(env) })
    const opened = ok(await agent({ op: 'start', request: message.request, seq: message.seq })) as { binding?: Setup['binding']; prompt?: string }
    if (!opened.binding || opened.prompt === undefined) return
    const { stub, identity } = await session(env, opened.binding)
    const turns = await read(stub, identity)
    const last = turns.at(-1)
    await stub.converse(identity, { op: 'send', request: message.request, prompt: opened.prompt,
      after: last?.request ?? null, acknowledge: last?.state.status === 'interrupted' ? last.request : null })
  } catch (error) {
    const text = error instanceof Error ? error.message : String(error)
    console.error('space agent did not start:', text.slice(0, 300))
    // Refusing closes the organization's turn, so a session that did accept it stops at its next check.
    await refuse(/turn budget exhausted/.test(text) ? 'turn_limit' : 'failed').catch(() => {})
  }
}

/**
 * Copies a finished reply from the space session into the organization and closes its turn.
 * Returns the reply that is still running, with its progress, for the reader to see.
 */
export async function settle(env: Env, who: Member, space: string): Promise<Turn | null> {
  const agent = command(env, who, space)
  const open = ok(await agent({ op: 'open' })) as Open | null
  if (!open) return null
  let turn: Turn | undefined, readable = true
  try {
    const { stub, identity } = await session(env, open.binding)
    turn = (await read(stub, identity)).find(t => t.request === open.request)
  } catch (error) {
    readable = false
    console.error('space reply unreadable:', error instanceof Error ? error.message.slice(0, 300) : 'error')
  }
  if (turn?.state.status === 'running') return turn
  const age = Date.now() - open.admitted_at_ms
  // A reply nobody can read stays open until its own deadline could have passed.
  const lost = !turn && age > (readable ? startGraceMs : Host.chatPolicy.timeout_ms + startGraceMs)
  if (turn || lost) {
    const state = turn?.state ?? { status: 'interrupted', reason: 'failed', partial: '' }
    ok(await agent({ op: 'settle', request: open.request, state }))
  }
  return null
}

/** Stops the space's running reply. Any contributor can. */
export async function stop(env: Env, who: Member, space: string, request: string): Promise<void> {
  const open = ok(await command(env, who, space)({ op: 'stop', request })) as Open
  const { stub, identity } = await session(env, open.binding)
  await stub.converse(identity, { op: 'stop', request })
}

function command(env: Env, who: Member, space: string) {
  return (command: unknown) => Host.organization(env).desk({ policy: Host.deskPolicy(env), principal: who.principal,
    request: { kind: 'space_agent', space, command } })
}

function ok(reply: DeskReply): unknown {
  if (!('ok' in reply)) throw new Error(reply.error)
  return reply.ok
}

async function session(env: Env, binding: Setup['binding']) {
  const stub = Host.session(env, binding.session)
  await stub.provision({ binding, provider: env.MODEL_PROVIDER, model: env.MODEL })
  return { stub, identity: { scope: binding.context.scope, session: binding.session } }
}

async function read(stub: ReturnType<typeof Host.session>, identity: { scope: Setup['binding']['context']['scope']; session: string }) {
  const result = await stub.converse(identity, { op: 'read' }) as { conversation: { turns: Turn[] } }
  return result.conversation.turns
}

/** Null when the host's model plan is signed in, else why the agent cannot answer. */
async function model(env: Env): Promise<Refusal | null> {
  const provider = Model.configuration(env).provider
  let state: string | undefined
  try { state = (await Model.account(env).status())[provider === 'codex' ? 'codex' : 'claude']?.state }
  catch { return 'model_unconfirmed' }
  if (state === 'authenticated') return null
  return state === 'signed_out' || state === 'expired' || state === 'pending' ? 'no_model' : 'model_unconfirmed'
}
