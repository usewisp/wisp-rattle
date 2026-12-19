# WKEY version 1

This format is for BN254 Groth16 and the supported circuit dimensions. Integers and field elements are little-endian. There is no alignment padding between records. The encoder starts from a parsed trusted snarkjs proving key. The original reader and proof API are unchanged.

| Offset | Length in bytes | Contents |
|---:|---:|---|
| 0 | 4 | ASCII `wkey` |
| 4 | 4 | Version 1, u32 |
| 8 | 32 | SHA-256 over every source zkey byte |
| 40 | 32 | SHA-256 over UTF-8 `JSON.stringify(await snarkjs.zKey.exportVerificationKey(bytes))`, snarkjs 0.7.6, no newline |
| 72 | 20 | Five u32 values for variables, public signals, domain, coefficient count and dictionary count |
| 92 | 448 | Alpha G1, beta G1, beta G2, delta G1, delta G2 |
| 540 | 32 per value | Distinct Fr coefficients in first-use order, after reducing the zkey's double Montgomery representation once |
| variable | 5 per term | One byte `2 * dictionary_index + matrix`, row u16 and signal u16, in original order |
| variable | variable | Consecutive A, B1, B2, C and H tables |

Each table starts with ceil(length / 8) bitmap bytes. Bit `i % 8` of byte `i / 8` is set for a finite point. Unused bits are zero. Finite points follow in index order. The reader restores zero-coordinate infinity at absent indices so the original scalar indexing works. The first three lengths equal the variable count. C has variables minus public signals minus one entries. H has domain entries.

Each coordinate component is a 32-byte reduced Montgomery residue as used by the prover. G1 stores x and y. G2 stores x.c0, x.c1, y.c0 and y.c1. No square roots are required. Gamma, IC and contribution history are omitted. A loaded compact key has empty IC and an identity placeholder for gamma. It is only suitable for proving.

The encoder supports up to 65,536 variables, power-of-two domains through 65,536, one million terms and 128 dictionary entries. This circuit has 33,862 variables, 7 public signals, domain 65,536, 32,474 terms and two dictionary values. The source point data and compact bitmap agree on 17,873 infinities in A, 23,090 in each B and zero in C and H. These counts differ from the preliminary figures. The format test checks every entry directly against the source.

## Identity and trust

The host supplies two independently expected IDs to `wkey::parse`. The header is an identity check. It cannot authenticate other bytes in the file. The browser also checks the entire wkey and circuit against SHA-256 pins in [the bundled manifest](browser/manifest.json) before use. Distribute that manifest with the trusted application. The converter writes a separate candidate manifest alongside its output. For a different setup, validate the source and verification key and update the trusted pins together. The reader checks structure, dimensions, indices and field encodings. As with the original prover it assumes a trusted setup, valid points and trusted worker code.
