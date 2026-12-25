// Runs the `browser` example's wasm in a page, a worker or node: bakes each toy and times it.
//
// Without bindings a page can only call the wasm's `main` and read 0 or 1 back, so `turns.rs` answers a bit a call.
// A toy is a call a step, each giving 1, and one that gives 0; then a call that bakes it again at one go and stops the
// wasm if that is another toy; then its report, a bit a call, each byte's lowest bit first, up to a line's end.
// A toy of no steps is the end.

/** Bakes every toy of the wasm in `bytes`: a toy's report, how long each step took and how long it took at one go. */
export async function* bake(bytes) {
  const module = await WebAssembly.compile(bytes)
  const imports = {}
  for (const { module: from, name } of WebAssembly.Module.imports(module)) {
    imports[from] ??= {}
    imports[from][name] = () => {
      throw new Error(`the bake calls ${from}.${name}`)
    }
  }
  const { main } = (await WebAssembly.instantiate(module, imports)).exports
  const timed = () => {
    const start = performance.now()
    const more = main(0, 0)
    return { more, ms: performance.now() - start }
  }
  for (;;) {
    const steps = []
    for (let step = timed(); step.more; step = timed()) {
      steps.push(step.ms)
      await new Promise((next) => setTimeout(next))
    }
    if (!steps.length) return
    const whole = timed().ms
    let line = ''
    while (!line.endsWith('\n')) {
      let byte = 0
      for (let i = 0; i < 8; i++) byte |= main(0, 0) << i
      line += String.fromCharCode(byte)
    }
    yield { line: line.trimEnd(), steps, whole }
  }
}
