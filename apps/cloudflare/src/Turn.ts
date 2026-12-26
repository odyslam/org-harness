import type { Contracts } from 'nanocode-ts'

export type ProviderDispatch = (...args: [...Parameters<Contracts.RuntimeOptions['dispatch']>, beforePhysicalDispatch: () => Promise<void>]) => ReturnType<Contracts.RuntimeOptions['dispatch']>

export function configuration(configuration: Contracts.AgentConfiguration, session: string): Contracts.AgentConfiguration {
  return { ...configuration, scope: session, session_id: session,
    subagents: false, codesign: false, code_mode: false, host_cells: false,
    claude_orchestration: 'direct', codex_orchestration: 'direct', headless: configuration.provider === 'codex' }
}

export function dispatch(options: dispatch.Options): Contracts.RuntimeOptions['dispatch'] {
  return async (request, signal, timing) => {
    await options.check()
    await options.charge(request.length)
    const response = await options.send(request, AbortSignal.any([signal, options.signal]), timing, options.check)
    try { await options.check(); return response }
    catch (error) { await response.body?.cancel(); throw error }
  }
}

export declare namespace dispatch {
  type Options = {
    send: ProviderDispatch
    signal: AbortSignal
    check(): Promise<void>
    charge(bytes: number): unknown
  }
}
