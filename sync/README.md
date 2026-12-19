# Local wallet sync

`sync.mjs` exports one async entry point for Node and the browser. It scans raw envelopes, checks discovered notes against public leaves, builds the depth-26 tree and returns spendable notes with locally verified paths. No own-note lookup leaves the process. Spent checks still disclose linked account addresses.

**At one million outputs**, Chromium took 12.492 s locally to return spendable notes, down from 63.535 s with shipped recovery and a batched proof fetch. Sync made 31 public downloads and one RPC request. The baseline made 15,642 requests. With 1,000 new outputs, sync read only those rows and returned in 66 ms. On Node the same incremental case took 162 ms versus 156 ms for the baseline. The round-trip savings matter most on a slower connection.

All 160 samples agreed with the SDK oracle. The 14 [fault and compatibility cases](measurements/faults.json) include recovery after a real process kill. Production adoption depends on a canonical feed containing both the public leaf and encrypted envelope, a trusted head and reliable spent checks. See [INTEGRATION.md](INTEGRATION.md).

<!-- tables -->
### Measured local times and modeled links

Each pair gives seconds to balance / ready to spend. Peak is MiB. The last two pairs include modeled round trips and transfer.

| Pool | Host | Path | Local s | Peak | 50 ms, 50 Mbit/s | 150 ms, 10 Mbit/s |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| 10,000 | node | sdk | 0.563 / 0.564 | 378.6 | 9.009 / 9.060 | 26.489 / 26.645 |
| 10,000 | node | sync | 0.209 / 0.214 | 177.0 | 0.516 / 0.522 | 1.546 / 1.551 |
| 10,000 | chromium | sdk | 0.853 / 0.853 | 494.1 | 9.298 / 9.350 | 26.779 / 26.935 |
| 10,000 | chromium | sync | 0.176 / 0.177 | 229.7 | 0.484 / 0.484 | 1.513 / 1.513 |
| 10,000 + 1,000 | node | sdk | 0.167 / 0.167 | 235.6 | 1.097 / 1.149 | 3.018 / 3.176 |
| 10,000 + 1,000 | node | sync | 0.107 / 0.111 | 170.9 | 0.228 / 0.232 | 0.512 / 0.516 |
| 10,000 + 1,000 | chromium | sdk | 0.209 / 0.209 | 330.1 | 1.139 / 1.191 | 3.061 / 3.218 |
| 10,000 + 1,000 | chromium | sync | 0.063 / 0.064 | 229.7 | 0.184 / 0.185 | 0.469 / 0.469 |
| 100,000 | node | sdk | 3.446 / 3.446 | 462.3 | 85.126 / 85.177 | 254.446 / 254.602 |
| 100,000 | node | sync | 1.357 / 1.363 | 251.0 | 3.695 / 3.701 | 12.548 / 12.553 |
| 100,000 | chromium | sdk | 6.143 / 6.143 | 620.6 | 87.823 / 87.875 | 257.143 / 257.299 |
| 100,000 | chromium | sync | 1.065 / 1.065 | 265.4 | 3.403 / 3.404 | 12.256 / 12.256 |
| 100,000 + 1,000 | node | sdk | 0.158 / 0.158 | 227.0 | 1.089 / 1.140 | 3.011 / 3.169 |
| 100,000 + 1,000 | node | sync | 0.109 / 0.114 | 167.8 | 0.231 / 0.235 | 0.516 / 0.521 |
| 100,000 + 1,000 | chromium | sdk | 0.204 / 0.204 | 332.1 | 1.135 / 1.186 | 3.057 / 3.215 |
| 100,000 + 1,000 | chromium | sync | 0.051 / 0.052 | 230.0 | 0.173 / 0.173 | 0.458 / 0.458 |
| 1,000,000 | node | sdk | 33.799 / 33.799 | 748.2 | 845.966 / 846.017 | 2530.535 / 2530.691 |
| 1,000,000 | node | sync | 12.191 / 12.198 | 439.7 | 34.830 / 34.837 | 122.185 / 122.192 |
| 1,000,000 | chromium | sdk | 63.535 / 63.535 | 2281.7 | 875.702 / 875.754 | 2560.272 / 2560.427 |
| 1,000,000 | chromium | sync | 12.492 / 12.492 | 1030.8 | 35.131 / 35.131 | 122.486 / 122.486 |
| 1,000,000 + 1,000 | node | sdk | 0.156 / 0.156 | 222.0 | 1.087 / 1.138 | 3.011 / 3.168 |
| 1,000,000 + 1,000 | node | sync | 0.155 / 0.162 | 170.9 | 0.277 / 0.283 | 0.564 / 0.570 |
| 1,000,000 + 1,000 | chromium | sdk | 0.231 / 0.231 | 332.3 | 1.162 / 1.214 | 3.086 / 3.243 |
| 1,000,000 + 1,000 | chromium | sync | 0.066 / 0.066 | 229.5 | 0.187 / 0.187 | 0.474 / 0.474 |

### Traffic and disclosure

Counts include the proof step. Both hosts sent the same requests. ID counts ciphertext and commitment lookups together. N counts nullifiers tested, including repeats. Each N discloses two addresses to the RPC.

| Pool | Path | Requests | Bytes | Ranges | ID | By ciphertext | By commitment | RPC | N |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 10,000 | sdk | 164 | 1851883 | 79 | 6 | 5 | 1 | 79 | 91 |
| 10,000 | sync | 2 | 1295852 | 1 | 0 | 0 | 0 | 1 | 6 |
| 10,000 + 1,000 | sdk | 19 | 198597 | 8 | 3 | 2 | 1 | 8 | 32 |
| 10,000 + 1,000 | sync | 2 | 131764 | 1 | 0 | 0 | 0 | 1 | 8 |
| 100,000 | sdk | 1575 | 18632293 | 782 | 11 | 10 | 1 | 782 | 799 |
| 100,000 | sync | 5 | 13050725 | 4 | 0 | 0 | 0 | 1 | 11 |
| 100,000 + 1,000 | sdk | 19 | 200625 | 8 | 3 | 2 | 1 | 8 | 32 |
| 100,000 + 1,000 | sync | 2 | 133546 | 1 | 0 | 0 | 0 | 1 | 13 |
| 1,000,000 | sdk | 15642 | 188239990 | 7813 | 16 | 15 | 1 | 7813 | 7835 |
| 1,000,000 | sync | 32 | 131492371 | 31 | 0 | 0 | 0 | 1 | 16 |
| 1,000,000 + 1,000 | sdk | 19 | 202644 | 8 | 3 | 2 | 1 | 8 | 32 |
| 1,000,000 + 1,000 | sync | 2 | 135327 | 1 | 0 | 0 | 0 | 1 | 18 |

### Timer-paced check at 50 ms and 50 Mbit/s

These separate runs actually awaited the modeled delay on every request.

| Pool | Host | Path | Balance / spend s | Peak MiB |
| --- | --- | --- | ---: | ---: |
| 10,000 | node | sdk | 9.050 / 9.102 | 420.6 |
| 10,000 | node | sync | 0.535 / 0.540 | 173.3 |
| 10,000 | chromium | sdk | 9.597 / 9.648 | 261.7 |
| 10,000 | chromium | sync | 0.460 / 0.460 | 229.8 |
| 10,000 + 1,000 | node | sdk | 1.127 / 1.179 | 394.8 |
| 10,000 + 1,000 | node | sync | 0.233 / 0.238 | 170.4 |
| 10,000 + 1,000 | chromium | sdk | 1.169 / 1.221 | 470.6 |
| 10,000 + 1,000 | chromium | sync | 0.182 / 0.182 | 229.5 |

<!-- end tables -->

## Interface

Supply the wallet's existing sign-in signature as a 64-byte Uint8Array. The scanner derives both SDK versions' viewing and note material internally. The host needs WebCrypto, WebAssembly and four local workers. Compile the module once from the release artifact. In Node read the same WASM bytes from disk. In a secure browser context the call looks like this.

```js
import {sync} from './sync.mjs'

const module = await WebAssembly.compileStreaming(fetch('./wisp_sync_wasm.wasm'))
const result = await sync({
  module, signature, snapshot, head, isSpent,
  async read(from, to) {
    const response = await fetch('/outputs?start='+from+'&end='+to)
    if (!response.ok) throw Error('range unavailable')
    return new Uint8Array(await response.arrayBuffer())
  },
  checkpoint: saveAtomically,
  onBalance: displayBaseUnits
})
const {notes, balances, count, root, snapshot: next} = result
```

- `head()` returns a trusted `{pool, count, root}` with a stable pool identifier, next insertion index and canonical decimal root. An end bound and independent root are necessary for completeness. Read in contiguous half-open ranges of up to 32,768 by default. Set `batch` to 1–65,536. Each record is LE u32 position, LE u32 length, 32-byte canonical LE commitment, then that many raw ciphertext bytes. See [proposed deployment changes](INTEGRATION.md).
- `isSpent(nullifiers)` receives ordered decimal strings and must return matching Booleans. The host handles both PDA slots, account validation and RPC batching. Every positive match is rechecked on every open, even if previously spent. No hit means no RPC. The result excludes zero and spent notes. Balances map base58 mint to decimal base units. A mint with only spent positive notes has balance "0". A mint with no positive matches is absent.
- For each note use `index`, numeric `version` (1 or 2), `mint`, decimal `amount`, `blinding`, `commitment` and `nullifier`, and arrays `pathElements` (decimal siblings) and `pathIndices` (direction bits), leaf first. The encrypted prediction never overrides insertion order. The scanner accepts SDK text, V1, V2 and both legacy binary layouts within its typed bounds (u64 amount and canonical scalar blinding for text).
- Pass an optional prior `snapshot`. Awaited `checkpoint(snapshot)` must durably replace the previous value atomically for crash recovery. The default is a no-op. Persist just the returned snapshot if progress saves are unnecessary. Snapshots are JSON-safe, with random AES-GCM IVs, WebCrypto HKDF-SHA256 from the signature under a local version label, and pool, version and cursor bound as associated data. Equivalent runs produce the same notes and paths and different encrypted bytes. The cursor and approximate size remain visible. Never serialize the whole return value into public storage.
- Workers combine scan and tree work. The scanner and field implementation come from the scan lane. The tree lane's compact frontier and watched paths are adapted to a stack of complete aligned subtrees. Every time two siblings merge, watches gain the opposite root. Worker fragments merge in position order even at unaligned boundaries. Only the frontier and paths for positive hits survive a batch. Finishing pads a copy and verifies every cached path. No general lookup or late discovery is available without replay. Duplicate checking is quadratic in owned positives. Storage grows with owned history, including spent hits.
- A partial checkpoint represents a prefix awaiting final root validation. The head is pinned for a pass and checked again after spent reads. Growth triggers suffix-only catch-up for at most eight passes. Regression, fixed-count root changes, missing or reordered frames, commitment and path failures, duplicate positive commitments and malformed spent evidence fail closed. After a failed save resume the prior durable checkpoint. Reject a mismatched head and rebuild if necessary. The root covers commitments alone. **Correct balances require authentic, complete ciphertexts and trustworthy spent evidence.** Substituting a miss for a ciphertext while retaining the correct leaf cannot be detected from that root alone.

## What was timed

- **Real code.** Fresh Node process or fresh offline headless Chromium for each sample. Start with signature, preloaded application code, compiled sync WASM and mock dataset in memory. Include key derivation, SDK hasher initialization on its path, worker startup on sync, range handling, serialization, decryption, hashes, checkpoints and spent reads. Stop the balance clock at the completed SOL recovery result or the sync balance callback. The latter waits for verified paths and a stable head. Stop spend timing when all open paths are available and the call returns, including worker shutdown. UI paint, signing, persistent disk or IndexedDB, getting a trusted head, program proofs and transaction submission are excluded. The head is a supplied local fixture, with no network request charged. Checkpoints use structured clones in memory. Sync also seals snapshots. The baseline caller does no additional encryption.
- **Shipped pagination.** The harness imports the unchanged integration `sdk-recovery.mjs`, `recovery-scan.mjs` and `note-codec.mjs`. It loops until providerComplete with the default 128 × 8 bounds, inclusive provider end conversion, per-page saves, re-decryptions, index checks, real nullifiers and Solana PDA derivation. It injects the fetch and RPC adapters. Recovery itself does not fetch proofs. To measure all paths in hand the harness adds one batched `/merkle/proofv2/` request for all open commitments, using the SDK URL and response shape. A real withdrawal selects inputs and may include a dummy. No withdrawal was run. Browser SDK bundling uses esbuild, node-stdlib-browser and buffer.
- **Fixture.** `tools/pool.mjs` adapts the scan lane's SDK writers with two public synthetic signing seeds. Fresh encryption IVs and legacy blindings vary across rebuilds. Each tenth position uses V1 except legacy records. Four early matches include two spent legacy notes, a zero and one long-lived open note. Each of 10k, 100k and 1M adds three matches near the end and two in the next 1,000. Older groups are marked spent at larger heads. Sparse ownership keeps the unmodified per-page spent loop tractable. Counts and timings depend on that distribution. The paired pools use SOL because the shipped adapter only reports SPL for manual recovery. A separate mixed fixture exercises both mints.
- **Oracle.** SDK writers produce every envelope. SDK decryption and getCommitment supply every leaf. SDK MerkleTree builds 4,096-leaf depth-12 subtrees and a depth-14 upper tree with the depth-12 empty root as zero. Concatenated SDK paths cover all 26 levels. Each sample must match count, root, unspent count, ordered indices, commitments, amounts, mints, balances, siblings and directions. Sync also checks version, blinding and nullifier against the oracle. The RPC mock rejects unknown PDAs. Warm samples receive their corresponding cold sample's checkpoint in a new process and only the 1,000-row suffix is available.
- **Mock link.** The local indexer is a fetch function in the measured host. It serializes actual responses, without sockets. Bytes sum request target, request body and response payload, excluding HTTP headers, TLS, compression and framing. RPC uses real PDA strings and minimal owner/null responses. Operations are serial. For each local sample, the link model adds one RTT per request plus 8 × bytes / bitrate up to each milestone. Local times are observed wall times. The two profile columns are modeled. A separate five-run timer-paced check at 10k and +1k awaits those delays. Timer scheduling, GC and host load can change the result. Configure `indexer` with `{ms, mbps}` to pace other profiles.
- **Memory.** Median high-water RSS via Node maxRSS or largest Chromium renderer VmHWM from CDP process IDs, including workers, setup, SDK bundle, mock input, offset table and browser transfer overhead. Browser driver, other processes and fixture generation are excluded. Warm input contains only the suffix. This measures total harness footprint. It cannot isolate wallet-only memory.
- **Environment.** Ryzen 9 5950X, 31 GiB Linux VM, rustc 1.98.1, Node 24.24.0, Chromium 153.0.8010.12, Playwright 1.58.2, privacycash 1.2.3 and Light hasher 0.2.1. Shared machine with overlapping measurement jobs. Five independent samples per cell, median per metric. No extrapolation from smaller pool sizes.

## Reproduce offline

Run from this directory with Node 24 first on PATH, Rust's wasm32-unknown-unknown target installed, NODE_PATH pointing at the reference integration node_modules and the specified Chromium build already cached.

```sh
bash tools/run.sh
```

This runs the tests, builds WASM, creates the SDK dataset and replaces measurements. It schedules cases serially for repeatability. The recorded runs used the same commands with several independent jobs overlapping, including separate Chromium SDK million-output repetitions 1–3 and 4–5 via FIRST. Run `node tools/report.mjs` to recompute the tables from [samples](measurements/raw.jsonl). [Summary](measurements/summary.json) and [request logs](measurements/requests.json.gz) contain each distinct traffic pattern, with identifying values omitted. Individual logs go to target. `node tests/faults.mjs` reruns the [fault checks](measurements/faults.json) after building WASM. `cargo run --release --offline --bin bench` prints one JSON line for the native frontier with 10,000 empty envelopes. It is a separate smoke measurement. Poseidon parameter regeneration uses `node tools/params.mjs`.
