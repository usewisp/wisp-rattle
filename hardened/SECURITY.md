# Security

These experimental Rust libraries aim to keep secret arithmetic and authenticated note decoding on fixed schedules for public input sizes. Use the padded scan API if match positions are private. Protect both the output and the input. Supply fresh independent uniform proof blinders and a trusted proving key.

No independent security audit or formal verification has been completed. Do not rely on constant-time execution or guaranteed erasure. The libraries do not protect against untrusted setups or proving keys, compromised hosts, browser memory access, non-timing side channels or resource exhaustion. Parsing checks encoding and structure only.

Report issues privately to the wallet maintainers through their private security reporting channel. Include the affected version, platform and synthetic reproduction. Never send wallet files, keys, signatures or real witnesses.
