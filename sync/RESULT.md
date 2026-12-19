# Sync lane result

Implemented the shared Node and browser entry point, dependency-free Rust scanner and compact tree, WASM host glue, local fetch mock, SDK fixture builder, shipped pagination harness, tests and [proposed integration](INTEGRATION.md). No integration files changed.

All **160 samples** passed through 1,001,000 outputs. [Tables and methods](README.md) cover five observations per case for both paths and hosts, with a separate five-repeat pace check at 10,000 and 11,000. [Raw samples](measurements/raw.jsonl), [medians](measurements/summary.json) and [redacted request sequences](measurements/requests.json.gz) are included.

At one million outputs the local Chromium spend median fell from 63.535 to 12.492 seconds. Requests fell from 15,642 to 32 including RPC. After 1,000 more outputs Chromium took 66 ms with sync. Node's local incremental spend median was slightly slower with sync (162 vs 156 ms). The network model favors sync in both cases. The model charges only recorded requests. A production head read, persistent storage, proof generation, signing and UI are outside this harness.

Two Rust tests pass. [Fault runs](measurements/faults.json) include an actual child SIGKILL, changed head, snapshot rejection, short and reordered reads and per-mint SDK agreement. The shipped recovery path is unchanged and SOL-specific, with a harness proof fetch after pagination. No live chain evaluation. Timings use sparse synthetic ownership and overlapping jobs. Integrity of encrypted event delivery and spent evidence is assumed. The root alone cannot prove either. RPC addresses remain linkable.

Rust 2024 tests and release WASM builds passed. No Rattle build or proofs were attempted. The Rust library uses fixed arrays, const generics, Vec operations, derived comparisons, slice conversions, parsing and formatting. Library method coverage and proof contracts remain unverified. Separate host glue uses thread_local, RefCell, exported ABI symbols and buffer pointers, which are outside the intended verified library. The native bench uses process arguments, printing and wall-clock timing.
