// Whether this build runs the new prover. A build-time constant (vite define; true only in a lab build made with
// WISP_NEW_PROVER=1), so a build without it contains neither the supervisor nor the candidate worker: the import below is
// dropped with the branch. Installation is bounded and never rejects: if the supervisor cannot be loaded in time the build
// simply proves with the SDK's own prover ('sdk-only'). Removal while installation is pending wins.
import { enableNewProver } from './wisp-prover-dispatch.mjs';
let supervised = null, state = 'off', generation = 0;
export const newProverState = () => (state === 'new' && supervised?.state().refusing ? 'retired' : state);   // 'off' | 'installing' | 'new' | 'retired' (struck out or a discrepancy) | 'sdk-only'
export const newProverLast = () => supervised?.state().last ?? null;   // { workers, proveMs } of the last proof by the new prover
export async function installNewProver({ withinMs = 10_000 } = {}) {
  if (__WISP_NEW_PROVER__) {
    if (supervised) return true;
    const mine = ++generation; state = 'installing';
    let timer;
    try {
      const loaded = await Promise.race([import('./prover-supervisor.mjs'), new Promise((_, reject) => { timer = setTimeout(() => reject(new Error('install timeout')), withinMs); })]);
      if (mine !== generation) return false;                       // removed or re-installed meanwhile
      supervised = loaded.createSupervisedProver(); enableNewProver(supervised); state = 'new'; return true;
    } catch { if (mine === generation) state = 'sdk-only'; return false; }
    finally { clearTimeout(timer); }
  }
  return false;
}
export function removeNewProver() { generation++; enableNewProver(null); supervised?.close(); supervised = null; state = 'off'; }
