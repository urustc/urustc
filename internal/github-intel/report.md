# Internal C++ source compilation

Fixed qualified cohort: **5,614 fixture groups / 5,724 translation units**, at `-O3`.

This measures object compilation of the common positive source subset, including driver startup. It does not replace the original assignment IR, ABI, diagnostic or runtime oracles. The fixed source selection is independent of timing; any failed compilation fails the run.

Measured compiler: `67c4f755bdfafb2123ecdc66548685c944a38ce4`. Input snapshot: `783dbfcf01360d923ff590d2048a0c1764761cc3`.

CPU: Intel(R) Xeon(R) 6975P-C. Workers per compiler: 4.

| Compiler | Accepted objects | Compile CPU seconds | Speed vs cppgm ↑ |
|---|---:|---:|---:|
| cppgm | 5724 / 5724 | 26.515 | 1.00× |
| gcc | 5724 / 5724 | 119.114 | 4.49× |
| clang | 5724 / 5724 | 150.190 | 5.66× |

One complete observation per compiler; sums include compiler subprocesses. Linking, execution and harness time are excluded. This is a compile-throughput observation, with no application-runtime score or claim about small changes.

[Host and compiler identities](metadata.json) · [Measured results](results.json)

[CI run](https://github.com/urustc/urustc/actions/runs/50806026466) · [Shared comparison records](records.json)

[Raw per-unit observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466)
