import assert from 'node:assert/strict'

// Column vectors, row-major matrices. All operations are in Fr.
export function optimize(c, m, t, partial, p) {
  const mod = x => (x % p + p) % p
  const vector = f => Array.from({length:t}, (_,i) => f(i))
  const matrix = f => vector(i => vector(j => f(i,j)))
  const identity = (i,j) => BigInt(i === j)
  const dot = (a,b) => mod(a.reduce((s,x,j) => s+x*b[j],0n))
  const apply = (a,b) => a.map(row => dot(row,b))
  const multiply = (a,b) => matrix((i,j) => dot(a[i], b.map(row => row[j])))
  const dense = matrix((i,j) => m[i*t+j])

  function inverse(a) {
    const rows = a.map((row,i) => row.concat(vector(j => identity(i,j))))
    for (let j=0; j<t; j++) {
      const k = rows.findIndex((row,i) => i >= j && row[j] !== 0n)
      assert(k >= j)
      ;[rows[k],rows[j]] = [rows[j],rows[k]]
      let x = rows[j][j], inv = 1n
      for (let n=p-2n; n; n >>= 1n) {
        if (n & 1n) inv = mod(inv*x)
        x = mod(x*x)
      }
      rows[j] = rows[j].map(v => mod(v*inv))
      for (let i=0; i<t; i++) {
        if (i === j) continue
        const scale = rows[i][j]
        rows[i] = rows[i].map((v,l) => mod(v-scale*rows[j][l]))
      }
    }
    const result = rows.map(row => row.slice(t))
    assert.deepEqual(multiply(a,result),matrix(identity))
    return result
  }

  // Move the next constants back through M. Only the first coordinate
  // is nonlinear, so its offset stays immediately after the fifth power.
  const inv = inverse(dense)
  const round = r => c.slice(t*r,t*(r+1))
  let offset = round(4+partial)
  const keys = [], sparse = []
  let a = dense
  for (let r=partial-1; r>=0; r--) {
    const delta = apply(inv,offset)
    keys.unshift(delta[0])
    offset = round(4+r).map((v,j) => j ? mod(v+delta[j]) : v)

    // A = S D where D = diag(1, lower-right block of A). D commutes
    // with the partial S-box and its first-coordinate offset.
    const d = matrix((i,j) => i && j ? a[i][j] : identity(i,j))
    const s = multiply(a,inverse(d))
    assert.deepEqual(multiply(s,d),a)
    for (let i=1; i<t; i++) for (let j=1; j<t; j++) assert.equal(s[i][j],identity(i,j))
    sparse.unshift(...s[0],...s.slice(1).map(row => row[0]))
    a = multiply(d,dense)
  }
  return [['K', [...apply(inv,offset), ...keys]], ['P', a.flat()], ['S', sparse]]
}
