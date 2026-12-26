import * as Host from './Host.ts'
import * as SourceTurn from './SourceTurn.ts'

async function arm(storage: DurableObjectStorage) {
  const ticket = crypto.randomUUID()
  await storage.transaction(async tx => {
    await tx.put('attention', ticket)
    const current = await tx.getAlarm(), due = Date.now() + Host.taskRetryMs
    if (current === null || current > due) await tx.setAlarm(due)
  })
  return async (reply: SourceTurn.Reply) => {
    await storage.transaction(async tx => {
      if (await tx.get('attention') !== ticket) return
      if (reply.alarm_ms === undefined) throw new Error('Missing attention deadline')
      if (reply.alarm_ms === null) await tx.deleteAlarm()
      else await tx.setAlarm(reply.alarm_ms)
    })
    return reply
  }
}

export async function control(storage: DurableObjectStorage, env: Host.Env, control: unknown) {
  const command = SourceTurn.bind(env, 'attention', Host.taskMember)
  const input = { op: 'control', control }
  if ((control as { op?: unknown } | null)?.op === 'read') return command(input)
  const schedule = await arm(storage)
  return schedule(await command(input))
}

export async function alarm(storage: DurableObjectStorage, env: Host.Env) {
  const command = SourceTurn.bind(env, 'attention', Host.taskMember)
  const schedule = await arm(storage)
  const reply = await schedule(await command({ op: 'poll' }))
  if (reply.work) await schedule(await SourceTurn.run(storage, env, command, reply))
}
