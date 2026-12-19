// This module also runs as a classic script in the offline measurement page.
export async function workerPool(module, signature, implementation) {
  if (signature.byteLength !== 64) throw Error('expected a 64-byte signature')
  const node = typeof process !== 'undefined' && process.versions?.node
  const setup = node
    ? "const port=require('node:worker_threads').parentPort;const send=x=>port.postMessage(x);const listen=f=>port.on('message',f);"
    : "const send=x=>postMessage(x);const listen=f=>onmessage=e=>f(e.data);"
  const code = setup + `
    let core
    listen(data => {
      try {
        if (!core) {
          core = (${implementation})(data.module, data.signature)
          send({value:true})
        } else {
          send({value:data===null ? core.finish() : core.scan(data)})
        }
      } catch (e) {
        send({error:e.message})
      }
    })`
  const url = node ? null : URL.createObjectURL(new Blob([code], {type:'text/javascript'}))
  const WorkerClass = node ? (await import('node:worker_threads')).Worker : Worker
  const workers = []
  async function close() {
    if (url) URL.revokeObjectURL(url)
    await Promise.all(workers.map(w => w.terminate()))
  }
  function ask(w, message, transfer = []) {
    return new Promise((resolve, reject) => {
      const done = m => m.error ? reject(Error(m.error)) : resolve(m.value)
      if (node) {
        w.once('error', reject)
        w.once('message', m => { w.off('error', reject); done(m) })
      } else {
        w.onmessage = e => done(e.data)
        w.onerror = e => reject(Error(e.message))
      }
      w.postMessage(message, transfer)
    })
  }
  try {
    for (let i = 0; i < 4; i++) workers.push(node ? new WorkerClass(code, {eval:true}) : new WorkerClass(url))
    await Promise.all(workers.map(w => ask(w, {module, signature:Uint8Array.from(signature)})))
  } catch (error) {
    await close()
    throw error
  }

  // The input may be a Node Buffer. Slice a plain view so the caller
  // retains the original bytes when transferring ownership to the worker.
  let state = 'ready'
  async function scan(input) {
    if (state !== 'ready') throw Error('worker pool busy or failed')
    state = 'scanning'
    const bytes = new Uint8Array(input.buffer, input.byteOffset, input.byteLength)
    const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.length)
    const cuts = [0]
    let last = -1
    for (let p = 0; p < bytes.length;) {
      const index = view.getUint32(p, true)
      if (index <= last) throw Error('out-of-order index')
      last = index
      if (p >= bytes.length * cuts.length / 4) cuts.push(p)
      p += 8 + view.getUint32(p + 4, true)
      if (p > bytes.length) throw Error('truncated frame')
    }
    while (cuts.length < 5) cuts.push(bytes.length)
    const counts = await Promise.all(workers.map((w,i) => {
      const part = bytes.slice(cuts[i], cuts[i+1])
      return ask(w, part, [part.buffer])
    }))
    state = 'scanned'
    return counts.reduce((a,b) => a+b, 0)
  }

  async function finish() {
    if (state !== 'scanned') throw Error('scan required')
    state = 'hashing'
    const parts = await Promise.all(workers.map(w => ask(w, null)))
    const out = new Uint8Array(parts.reduce((a,b) => a+b.length, 0))
    let pos = 0
    for (const part of parts) {
      out.set(part, pos)
      pos += part.length
    }
    state = 'ready'
    return out
  }
  return {scan, finish, close}
}
