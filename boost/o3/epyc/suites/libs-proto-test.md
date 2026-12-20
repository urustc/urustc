# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.783902 | 1.955885 | 2.590231 | 0.003528 | 0.003668 | 0.003808 |
| constrained_ops.test | RUN | 0.859673 | 2.014762 | 2.883173 | 0.003481 | 0.004008 | 0.003516 |
| cpp-next_bug.test | RUN | 0.879681 | 2.234709 | 2.938190 | 0.003662 | 0.003603 | 0.003753 |
| deep_copy.test | RUN | 0.752244 | 1.900033 | 2.561783 | 0.003378 | 0.003734 | 0.003933 |
| display_expr.test | RUN | 0.879473 | 2.397286 | 2.901324 | 0.003578 | 0.003666 | 0.003850 |
| deduce_domain.test | RUN | 0.709482 | 1.677371 | 2.338757 | 0.003200 | 0.003509 | 0.003763 |
| env_var.test | RUN | 0.943160 | 3.993800 | 3.692493 | 0.004705 | 0.004395 | 0.005401 |
| examples.test | RUN | 0.914930 | 2.634649 | 3.422856 | 0.003560 | 0.003232 | 0.003696 |
| external_transforms.test | RUN | 0.901079 | 2.319256 | 3.056949 | 0.003493 | 0.003572 | 0.003438 |
| lambda.test | RUN | 0.856593 | 2.318672 | 3.148580 | 0.003720 | 0.003917 | 0.003974 |
| make_expr.test | RUN | 0.876887 | 3.692455 | 3.324228 | 0.004669 | 0.005185 | 0.005626 |
| matches.test | RUN | 0.808074 | 1.885085 | 2.767244 | 0.003531 | 0.003780 | 0.003856 |
| flatten.test | RUN | 1.459846 | 5.350176 | 6.524175 | 0.004008 | 0.004236 | 0.003439 |
| switch.test | RUN | 0.763223 | 1.966979 | 2.613415 | 0.003849 | 0.003778 | 0.003870 |
| toy_spirit.test | RUN | 0.864032 | 2.374109 | 3.232034 | 0.003489 | 0.003946 | 0.004026 |
| toy_spirit2.test | RUN | 0.971194 | 2.544954 | 3.426993 | 0.003368 | 0.004050 | 0.003258 |
| make.test | RUN | 0.726303 | 2.373404 | 2.605426 | 0.004146 | 0.004562 | 0.004226 |
| mem_ptr.test | RUN | 0.988330 | 3.833611 | 3.723168 | 0.004549 | 0.004366 | 0.004052 |
| mpl.test | RUN | 0.880065 | 2.029503 | 2.788114 | 0.003267 | 0.003868 | 0.003666 |
| noinvoke.test | RUN | 0.736166 | 1.730865 | 2.355551 | 0.003626 | 0.004072 | 0.003943 |
| pack_expansion.test | RUN | 0.915776 | 2.552937 | 2.955399 | 0.003913 | 0.002700 | 0.003846 |
| protect.test | RUN | 0.476475 | 1.816238 | 1.578241 | 0.002604 | 0.002705 | 0.002710 |
| bug2407.test | COMPILE | 0.599255 | 0.986126 | 1.312508 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 1.001×, 0.986× | 0.997× |
| clang | 0.980× | 0.985×, 0.976× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 8 | 0.002135s | 0.002128s | 0.002053s | byte equality observed |
| constrained_ops.test | 9 | 0.002076s | 0.002023s | 0.002080s | byte equality observed |
| cpp-next_bug.test | 9 | 0.002072s | 0.002139s | 0.002036s | byte equality observed |
| deduce_domain.test | 9 | 0.002049s | 0.002005s | 0.002037s | byte equality observed |
| deep_copy.test | 9 | 0.002095s | 0.002067s | 0.002017s | byte equality observed |
| display_expr.test | 9 | 0.002022s | 0.002059s | 0.002069s | byte equality observed |
| env_var.test | 8 | 0.002458s | 0.002490s | 0.002446s | byte equality observed |
| examples.test | 8 | 0.002096s | 0.002033s | 0.001975s | byte equality observed |
| external_transforms.test | 9 | 0.002077s | 0.002115s | 0.002124s | byte equality observed |
| flatten.test | 8 | 0.002160s | 0.002221s | 0.002058s | byte equality observed |
| lambda.test | 9 | 0.002109s | 0.002040s | 0.002048s | byte equality observed |
| make.test | 8 | 0.002292s | 0.002256s | 0.002240s | byte equality observed |
| make_expr.test | 7 | 0.002645s | 0.002610s | 0.002606s | byte equality observed |
| matches.test | 8 | 0.001991s | 0.002063s | 0.002019s | byte equality observed |
| mem_ptr.test | 8 | 0.002532s | 0.002424s | 0.002426s | byte equality observed |
| mpl.test | 8 | 0.002028s | 0.001996s | 0.002040s | byte equality observed |
| noinvoke.test | 9 | 0.002060s | 0.002154s | 0.002112s | byte equality observed |
| pack_expansion.test | 8 | 0.002182s | 0.002107s | 0.002144s | byte equality observed |
| protect.test | 9 | 0.002148s | 0.002139s | 0.002087s | byte equality observed |
| switch.test | 9 | 0.002051s | 0.002081s | 0.002045s | byte equality observed |
| toy_spirit.test | 9 | 0.002043s | 0.002031s | 0.002066s | byte equality observed |
| toy_spirit2.test | 9 | 0.002143s | 0.002126s | 0.001967s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
