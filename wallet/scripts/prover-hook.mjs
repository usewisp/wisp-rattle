// The one place the SDK's prove() is redirected. The SDK's own function is kept intact under another name and called with its
// original arguments as the fallback; the exported prove() goes through the worker-private dispatcher in
// src/wisp-prover-dispatch.mjs, which does nothing unless a prover has been enabled there. The rewrite refuses to apply unless
// the SDK file is byte-for-byte the reviewed one.
import { createHash } from 'node:crypto';
export const PINNED_PROVER_SHA256 = 'e6d8680b8622a36280e50c208d3932839b52b07c32431ed705d9295ea139714f';   // privacycash@1.2.3 dist/utils/prover.js
const HEAD = 'async function prove(input, keyBasePath, options) {';
const EXPORT = /export\s*\{[^}]*\bprove\b[^}]*\}/;
export function hookProverSource(source, dispatchSpecifier) {
  if (createHash('sha256').update(source).digest('hex') !== PINNED_PROVER_SHA256) throw new Error('Privacy Cash prover source changed; review required before hooking the prover');
  if (source.split(HEAD).length !== 2 || !EXPORT.test(source) || source.includes('__sdkProve') || source.includes('__wispDispatch')) throw new Error('Privacy Cash prover source has an unexpected shape');
  if (typeof dispatchSpecifier !== 'string' || !dispatchSpecifier) throw new Error('dispatcher module specifier required');
  return `import { dispatchProve as __wispDispatch } from ${JSON.stringify(dispatchSpecifier)};\n` +
    source.replace(HEAD, 'async function __sdkProve(input, keyBasePath, options) {') +
    `\nasync function prove(input, keyBasePath, options) {\n    return __wispDispatch(input, keyBasePath, options, () => __sdkProve(input, keyBasePath, options));\n}\n`;
}
