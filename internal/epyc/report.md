# Internal C++ source compilation

Fixed qualified cohort: **5,614 fixture groups / 5,724 translation units**, at `-O3`.

This measures object compilation of the common positive source subset, including driver startup. It does not replace the original assignment IR, ABI, diagnostic or runtime oracles. The fixed source selection is independent of timing; any failed compilation fails the run.

Measured compiler: `234c0711fdcabba951af0b0316d2c33b7ec3202d`. Input snapshot: `783dbfcf01360d923ff590d2048a0c1764761cc3`.

CPU: AMD EPYC 7763 64-Core Processor. Workers per compiler: 4.

| Compiler | Accepted objects | Compile CPU seconds | Speed vs cppgm ↑ |
|---|---:|---:|---:|
| cppgm | 5724 / 5724 | 46.390 | 1.00× |
| gcc | 5724 / 5724 | 197.629 | 4.26× |
| clang | 5724 / 5724 | 275.373 | 5.94× |

One complete observation per compiler; sums include compiler subprocesses. Linking, execution and harness time are excluded. This is a compile-throughput observation, with no application-runtime score or claim about small changes.

[Host and compiler identities](metadata.json) · [Measured results](results.json)

[CI run](https://github.com/urustc/urustc/actions/runs/50502673873) · [Shared comparison records](records.json)

[Raw per-unit observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873)
