// node serve.mjs <browser.wasm> [port]: serves page.html on this host and prints each result a page sends back.
import { readFile } from 'node:fs/promises'
import { createServer } from 'node:http'

const [wasm, port = '8116'] = process.argv.slice(2)
const files = {
  '/page.html': ['text/html', new URL('page.html', import.meta.url)],
  '/bake.mjs': ['text/javascript', new URL('bake.mjs', import.meta.url)],
  '/worker.mjs': ['text/javascript', new URL('worker.mjs', import.meta.url)],
  '/browser.wasm': ['application/wasm', wasm],
}
const server = createServer(async (request, response) => {
  if (request.method === 'POST') {
    let text = ''
    for await (const part of request) text += part
    console.log(text)
    response.end()
    return
  }
  const file = files[new URL(request.url, 'http://localhost').pathname]
  if (!file) {
    response.writeHead(404).end()
    return
  }
  response.setHeader('content-type', file[0])
  response.end(await readFile(file[1]))
})
server.listen(Number(port), '127.0.0.1', () => console.log(`http://127.0.0.1:${port}/page.html`))
