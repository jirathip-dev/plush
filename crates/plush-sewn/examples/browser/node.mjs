// node node.mjs <browser.wasm>: prints what the example prints on the desktop, and the times on stderr.
import { readFile } from 'node:fs/promises'
import { bake } from './bake.mjs'

for await (const { line, steps, whole } of bake(await readFile(process.argv[2]))) {
  console.log(line)
  const longest = Math.max(...steps)
  console.error(`${whole.toFixed(0)} ms, ${steps.length} steps, longest ${longest.toFixed(0)} ms: ${steps.map((ms) => ms.toFixed(0))}`)
}
