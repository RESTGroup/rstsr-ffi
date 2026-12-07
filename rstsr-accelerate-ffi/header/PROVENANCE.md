# Header provenance

The six headers in this directory are copied verbatim from the macOS SDK. They are the
binding input for `../scripts/perform_bindgen.py`; nothing in this crate includes them at
build time.

| item | value |
|---|---|
| SDK | `/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk` (26.5) |
| source | `System/Library/Frameworks/Accelerate.framework/Frameworks/vecLib.framework/Headers` |
| framework version | vecLib-1126.100 (`Accelerate.tbd`) |
| LAPACK version (new interface) | 3.12.0 (`lapack_version.h`) |
| copied | 2026-12-02 |
| generated | 2026-12-07, `bindgen` 0.73.2 (the stamp is kept in `src/*/ffi_content.rs`) |

| file | bytes | sha256 |
|---|---|---|
| `blas_new.h` | 60846 | `180d53cf9e5ed1416ee031449ca0cdaf2fb9615c0a9059e7780aafa4c56e09cc` |
| `cblas_new.h` | 65659 | `63ed0344da046cb21a273de6a27522e3f2817d51c96773b99132478e357b3617` |
| `lapack.h` | 1021207 | `0a8e9b19e98e6ea16f84aad688efebea790163786bb506aed85cb20a8a3ac431` |
| `lapack_types.h` | 1612 | `13f5883531fbf42697bff8ff5f9cc265cc0448e614ed76e3a91ecff96a23b8af` |
| `lapack_version.h` | 522 | `dbcd4c709a707748a97cd1d12219091eb0f79821cf58fc1992af31337ed5c253` |
| `thread_api.h` | 1661 | `e44eeadae112b338725a0ad1773149102824500bcd15fdb605680047abfac87d` |

Refresh procedure: copy the same six files from a newer SDK, update this table, run the
generator, and check that the diff is confined to `src/`, `header/` and the version line of
`readme.md`.
