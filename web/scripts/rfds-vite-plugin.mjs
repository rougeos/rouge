// Vite plugin that generates RFD modules from ../decisions/ + web/src/content/rfds/
// at build/dev start and regenerates automatically when either directory changes during dev.
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { generateRfds } from './generate-rfds.mjs'

const scriptDir = dirname(fileURLToPath(import.meta.url))
const decisionsDir = resolve(scriptDir, '../../decisions')
const curatedRfdsDir = resolve(scriptDir, '../src/content/rfds')

export function rfdsPlugin() {
  let hasGenerated = false

  return {
    name: 'rouge-rfds-generator',
    buildStart() {
      if (!hasGenerated) {
        generateRfds()
        hasGenerated = true
      }
    },
    configureServer(server) {
      generateRfds()
      hasGenerated = true
      server.watcher.add(decisionsDir)
      server.watcher.add(curatedRfdsDir)

      const handleRfdSourceChange = filePath => {
        if (
          (filePath.startsWith(decisionsDir) || filePath.startsWith(curatedRfdsDir)) &&
          filePath.endsWith('.md')
        ) {
          generateRfds()
        }
      }

      server.watcher.on('add', handleRfdSourceChange)
      server.watcher.on('change', handleRfdSourceChange)
      server.watcher.on('unlink', handleRfdSourceChange)
    },
  }
}
