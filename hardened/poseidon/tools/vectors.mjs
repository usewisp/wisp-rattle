import { createHash } from 'node:crypto'
import { writeFileSync } from 'node:fs'
import assert from 'node:assert/strict'
import { p, hasher, privacycash } from './reference.mjs'

function save(name, lines) {
  writeFileSync(new URL('../tests/' + name + '.txt', import.meta.url), lines.join('\n') + '\n')
  console.log(name, lines.length)
}

// Deterministic 254-bit candidates with rejection sampling.
const stream = createHash('shake256', {outputLength: 8*1024*1024}).update('wisp_poseidon v1').digest()
let offset = 0
function randomField() {
  for (;;) {
    assert(offset + 32 <= stream.length)
    const x = BigInt('0x' + stream.toString('hex', offset, offset += 32)) >> 2n
    if (x < p) return x
  }
}
const lines = []
const edges = []
for (let n = 1; n <= 4; n++) {
  for (let i = 0; i < 10000; i++) {
    const input = Array.from({length:n}, () => String(randomField()))
    lines.push([...input, hasher.poseidonHashString(input)].join(' '))
  }
  for (const x of [0n,1n,p-1n,p,p+1n,(1n<<256n)-1n,1n<<256n,'01','+1','1_0','-1','0x10']) {
    const input = Array(n).fill(String(x))
    let result
    try { result = hasher.poseidonHashString(input) } catch { result = 'reject' }
    edges.push([...input, result].join(' '))
  }
}
save('poseidon', lines)
save('edges', edges)
const field = []
for (let i=0; i<512; i++) {
  const x = randomField(), y = randomField()
  field.push([x,y,(x+y)%p,(x-y+p)%p,(x*y)%p,x**37n%p,x.toString(16).padStart(64,'0')].join(' '))
}
save('field', field)

const {Keypair,Utxo,PublicKey,mintField,depth,MerkleTree} = privacycash()
assert.equal(depth,26)
const mints = ['11111111111111111111111111111112', 'EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v',
  'Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB', 'So11111111111111111111111111111111111111112']
const notes = [], leaves = []
for (let i=0; i<33; i++) {
  const raw = [0n,1n,p-1n,p,p+1n,2n**256n-1n][i] ?? randomField()
  const hex = raw.toString(16).padStart(64,'0')
  const keypair = new Keypair('0x'+hex, hasher)
  const amount = String([0n,1n,2n**64n-1n][i] ?? randomField() % (2n**64n))
  const blinding = String(i === 0 ? 0n : randomField())
  const mintAddress = mints[i % mints.length], mint = new PublicKey(mintAddress)
  const index = i === 32 ? 2**depth-1 : i
  const note = new Utxo({lightWasm:hasher, amount, blinding, index, keypair, mintAddress})
  const c = note.getCommitment()
  notes.push([hex,keypair.privkey,keypair.pubkey,amount,blinding,index,mintAddress,mint.toBuffer().toString('hex'),
    mintField(mint),c,keypair.sign(c,String(index)),await note.getNullifier()].join(' '))
  leaves.push(c)
}
save('notes', notes)
const trees = []
for (const count of [0,1,2,3,7,16,31,32,33]) {
  const tree = new MerkleTree(depth,hasher,leaves.slice(0,count))
  if (!count) save('zeros', tree.serialize()._zeros)
  for (let index=0; index<count; index++) {
    const path = tree.path(index)
    trees.push([count,index,tree.root(),path.pathIndices.join(''),...path.pathElements].join(' '))
  }
}
save('trees', trees)
