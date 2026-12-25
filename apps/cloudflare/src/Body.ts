type Result = { text: string } | { status: 400 | 413; error: string }

export async function read(request: Pick<Request, 'body'>, options: read.Options): Promise<Result> {
  const reader = request.body?.getReader()
  if (!reader) return { status: 400, error: 'Command required' }
  const decoder = new TextDecoder('utf-8', { fatal: true, ignoreBOM: false })
  let bytes = 0
  let text = ''
  try {
    for (;;) {
      const next = await reader.read()
      if (next.done) return { text: text + decoder.decode() }
      bytes += next.value.byteLength
      if (bytes > options.limit) {
        await reader.cancel().catch(() => {})
        return { status: 413, error: options.tooLarge }
      }
      text += decoder.decode(next.value, { stream: true })
    }
  } catch {
    return { status: 400, error: options.invalid }
  } finally {
    reader.releaseLock()
  }
}

export declare namespace read {
  type Options = { limit: number; tooLarge: string; invalid: string }
}
