# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.759248 | 1.930722 | 2.499524 | 0.003461 | 0.004072 | 0.003736 |
| constrained_ops.test | RUN | 0.864351 | 2.084882 | 2.734764 | 0.003783 | 0.003962 | 0.003769 |
| cpp-next_bug.test | RUN | 0.878265 | 2.135134 | 2.892331 | 0.003702 | 0.003659 | 0.003465 |
| deep_copy.test | RUN | 0.740765 | 1.909379 | 2.451176 | 0.003136 | 0.003746 | 0.003655 |
| display_expr.test | RUN | 0.896943 | 2.384667 | 3.018273 | 0.003665 | 0.003419 | 0.003421 |
| deduce_domain.test | RUN | 0.718279 | 1.613849 | 2.290096 | 0.003451 | 0.003602 | 0.003883 |
| env_var.test | RUN | 0.957516 | 3.998249 | 3.384099 | 0.004370 | 0.004575 | 0.004586 |
| examples.test | RUN | 0.914761 | 2.639778 | 3.272006 | 0.003900 | 0.003676 | 0.003750 |
| external_transforms.test | RUN | 0.903518 | 2.205259 | 3.049784 | 0.003928 | 0.003565 | 0.003581 |
| lambda.test | RUN | 0.864792 | 2.310936 | 3.018675 | 0.003621 | 0.003332 | 0.003808 |
| make_expr.test | RUN | 0.866745 | 3.680772 | 3.161245 | 0.004960 | 0.005032 | 0.005207 |
| matches.test | RUN | 0.784914 | 1.864719 | 2.650940 | 0.003385 | 0.003672 | 0.003727 |
| flatten.test | RUN | 1.428884 | 5.283234 | 6.158755 | 0.004102 | 0.004105 | 0.003970 |
| switch.test | RUN | 0.784593 | 1.877484 | 2.557462 | 0.004049 | 0.003555 | 0.003665 |
| toy_spirit.test | RUN | 0.909525 | 2.461910 | 3.082803 | 0.004078 | 0.004037 | 0.003775 |
| toy_spirit2.test | RUN | 0.935571 | 2.465859 | 3.294139 | 0.003644 | 0.003737 | 0.003827 |
| make.test | RUN | 0.747170 | 2.375537 | 2.479839 | 0.004355 | 0.003853 | 0.004048 |
| mem_ptr.test | RUN | 0.972274 | 3.841350 | 3.598173 | 0.004019 | 0.004438 | 0.004471 |
| mpl.test | RUN | 0.867494 | 1.985706 | 2.711912 | 0.003308 | 0.003861 | 0.003660 |
| noinvoke.test | RUN | 0.750419 | 1.663941 | 2.214794 | 0.003703 | 0.003772 | 0.003414 |
| pack_expansion.test | RUN | 0.743089 | 2.541165 | 2.849533 | 0.002825 | 0.003550 | 0.002521 |
| protect.test | RUN | 0.638580 | 1.821241 | 1.664757 | 0.002909 | 0.002873 | 0.002522 |
| bug2407.test | COMPILE | 0.596772 | 1.079133 | 1.396008 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.019×, 0.984× | 1.009× |
| clang | 0.985× | 0.974×, 0.996× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 7 | 0.002084s | 0.002103s | 0.001974s | byte equality observed |
| constrained_ops.test | 9 | 0.002077s | 0.002120s | 0.001940s | byte equality observed |
| cpp-next_bug.test | 9 | 0.002118s | 0.002072s | 0.002096s | byte equality observed |
| deduce_domain.test | 9 | 0.002076s | 0.002109s | 0.002109s | byte equality observed |
| deep_copy.test | 9 | 0.002053s | 0.002086s | 0.002050s | byte equality observed |
| display_expr.test | 9 | 0.002144s | 0.002009s | 0.002008s | byte equality observed |
| env_var.test | 8 | 0.002449s | 0.002498s | 0.002425s | byte equality observed |
| examples.test | 9 | 0.002099s | 0.002039s | 0.002080s | byte equality observed |
| external_transforms.test | 9 | 0.002105s | 0.002103s | 0.002069s | byte equality observed |
| flatten.test | 8 | 0.002202s | 0.002162s | 0.002095s | byte equality observed |
| lambda.test | 9 | 0.002085s | 0.002062s | 0.002062s | byte equality observed |
| make.test | 8 | 0.002280s | 0.002304s | 0.002302s | byte equality observed |
| make_expr.test | 7 | 0.002667s | 0.002709s | 0.002621s | byte equality observed |
| matches.test | 9 | 0.002029s | 0.002053s | 0.002066s | byte equality observed |
| mem_ptr.test | 8 | 0.002454s | 0.002430s | 0.002483s | byte equality observed |
| mpl.test | 9 | 0.002043s | 0.002026s | 0.002023s | byte equality observed |
| noinvoke.test | 9 | 0.002102s | 0.002046s | 0.002008s | byte equality observed |
| pack_expansion.test | 8 | 0.002115s | 0.002141s | 0.002159s | byte equality observed |
| protect.test | 9 | 0.002196s | 0.002186s | 0.002159s | byte equality observed |
| switch.test | 9 | 0.002093s | 0.002036s | 0.002067s | byte equality observed |
| toy_spirit.test | 9 | 0.002021s | 0.002139s | 0.002027s | byte equality observed |
| toy_spirit2.test | 9 | 0.002107s | 0.002171s | 0.002028s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
