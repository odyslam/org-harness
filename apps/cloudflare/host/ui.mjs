// Esbuild plugin that bundles the chat client: `import files from 'harness:ui'` yields every
// .html, .css and .js file in apps/ui by name, read at build time. The Worker serves them after Access sign-in.
import * as Fs from 'node:fs/promises'
import * as Path from 'node:path'
import * as Url from 'node:url'

const dir = Path.resolve(Path.dirname(Url.fileURLToPath(import.meta.url)), '../../ui')

export const plugin = { name: 'harness-ui', setup(build) {
  build.onResolve({ filter: /^harness:ui$/ }, () => ({ path: dir, namespace: 'harness-ui' }))
  build.onLoad({ filter: /.*/, namespace: 'harness-ui' }, async () => {
    const files = {}
    for (const name of (await Fs.readdir(dir)).sort())
      if (/^[a-z0-9-]+\.(html|css|js)$/.test(name)) files[name] = await Fs.readFile(Path.join(dir, name), 'utf8')
    if (!files['index.html']) throw new Error('apps/ui/index.html is missing')
    return { contents: `export default ${JSON.stringify(files)}`, loader: 'js', watchDirs: [dir] }
  })
} }
