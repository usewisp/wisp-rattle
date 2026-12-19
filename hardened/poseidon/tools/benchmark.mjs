import assert from 'node:assert/strict'
export const n = Number(process.argv[2] ?? 200000)
export const k = Number(process.argv[3] ?? 12)
assert(Number.isInteger(n) && n > 0 && n <= 0xffffffff)
assert(Number.isInteger(k) && k >= 0 && k <= 26)
export const count = 2 ** k
export function measure(fn, iterations = 1) {
  const start = process.hrtime.bigint()
  const value = fn()
  return [value, Math.round(Number(process.hrtime.bigint() - start) / iterations)]
}
