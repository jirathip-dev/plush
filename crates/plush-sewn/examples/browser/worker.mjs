// Bakes off the page's thread, so the page never waits.
import { bake } from './bake.mjs'

self.onmessage = async ({ data }) => {
  for await (const toy of bake(data)) self.postMessage(toy)
  self.postMessage(null)
}
