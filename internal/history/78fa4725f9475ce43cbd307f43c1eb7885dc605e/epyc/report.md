# Internal C++ source compilation

Fixed qualified cohort: **5,614 fixture groups / 5,724 translation units**, at `-O3`.

This measures object compilation of the common positive source subset, including driver startup. It does not replace the original assignment IR, ABI, diagnostic or runtime oracles. The fixed source selection is independent of timing; any failed compilation fails the run.

Measured compiler: `78fa4725f9475ce43cbd307f43c1eb7885dc605e`. Input snapshot: `783dbfcf01360d923ff590d2048a0c1764761cc3`.

CPU: AMD EPYC 9V74 80-Core Processor. Workers per compiler: 4.

| Compiler | Accepted objects | Compile CPU seconds | Speed vs cppgm ↑ |
|---|---:|---:|---:|
| cppgm | 5724 / 5724 | 36.253 | 1.00× |
| gcc | 5724 / 5724 | 152.703 | 4.21× |
| clang | 5724 / 5724 | 228.559 | 6.30× |

One complete observation per compiler; sums include compiler subprocesses. Linking, execution and harness time are excluded. This is a compile-throughput observation, with no application-runtime score or claim about small changes.

[Host and compiler identities](metadata.json) · [Measured results](results.json)

[CI run](https://github.com/urustc/urustc/actions/runs/49605817601) · [Shared comparison records](records.json)

[Raw per-unit observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601)
