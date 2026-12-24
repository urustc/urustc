# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.698189 | 1.766712 | 2.210673 | 0.003910 | 0.004113 | 0.003827 |
| constrained_ops.test | RUN | 0.818229 | 1.895676 | 2.428286 | 0.003565 | 0.003858 | 0.003753 |
| cpp-next_bug.test | RUN | 0.815523 | 2.037243 | 2.579335 | 0.003557 | 0.003808 | 0.003969 |
| deep_copy.test | RUN | 0.710306 | 1.786881 | 2.159390 | 0.003485 | 0.003636 | 0.003947 |
| display_expr.test | RUN | 0.838528 | 2.172285 | 2.607653 | 0.003702 | 0.003675 | 0.004085 |
| deduce_domain.test | RUN | 0.675118 | 1.558670 | 1.989423 | 0.003603 | 0.003629 | 0.004019 |
| env_var.test | RUN | 0.903716 | 3.703788 | 3.040498 | 0.004486 | 0.004628 | 0.005002 |
| examples.test | RUN | 0.842056 | 2.376387 | 2.948348 | 0.003842 | 0.003554 | 0.003405 |
| external_transforms.test | RUN | 0.813649 | 2.099231 | 2.647481 | 0.003402 | 0.003616 | 0.003750 |
| lambda.test | RUN | 0.804986 | 2.128743 | 2.702206 | 0.003539 | 0.003459 | 0.003709 |
| make_expr.test | RUN | 0.799241 | 3.387692 | 2.843404 | 0.004678 | 0.005221 | 0.005603 |
| matches.test | RUN | 0.725858 | 1.737077 | 2.315767 | 0.003691 | 0.003642 | 0.003766 |
| flatten.test | RUN | 1.341981 | 4.943433 | 5.599208 | 0.003885 | 0.003896 | 0.003610 |
| switch.test | RUN | 0.707969 | 1.732462 | 2.223418 | 0.003925 | 0.003704 | 0.003903 |
| toy_spirit.test | RUN | 0.808073 | 2.248361 | 2.747705 | 0.003477 | 0.003734 | 0.003895 |
| toy_spirit2.test | RUN | 0.854933 | 2.339626 | 2.982174 | 0.003644 | 0.003952 | 0.003818 |
| make.test | RUN | 0.713802 | 2.243131 | 2.196177 | 0.004321 | 0.004262 | 0.004369 |
| mem_ptr.test | RUN | 0.875470 | 3.479133 | 3.107917 | 0.004449 | 0.005076 | 0.004969 |
| mpl.test | RUN | 0.802939 | 1.859631 | 2.330332 | 0.003765 | 0.003970 | 0.003823 |
| noinvoke.test | RUN | 0.692406 | 1.564909 | 1.955906 | 0.003663 | 0.003882 | 0.004027 |
| pack_expansion.test | RUN | 0.837338 | 2.335412 | 2.564319 | 0.002995 | 0.002963 | 0.004209 |
| protect.test | RUN | 0.618518 | 1.651015 | 1.444091 | 0.003054 | 0.002905 | 0.002975 |
| bug2407.test | COMPILE | 0.446793 | 0.992582 | 1.300128 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.989× | 0.986×, 0.992× | 1.005× |
| clang | 0.993× | 1.003×, 0.983× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 8 | 0.002300s | 0.002227s | 0.002270s | byte equality observed |
| constrained_ops.test | 8 | 0.002218s | 0.002195s | 0.002229s | byte equality observed |
| cpp-next_bug.test | 8 | 0.002239s | 0.002203s | 0.002170s | byte equality observed |
| deduce_domain.test | 8 | 0.002231s | 0.002173s | 0.002188s | byte equality observed |
| deep_copy.test | 7 | 0.002213s | 0.002189s | 0.002154s | byte equality observed |
| display_expr.test | 8 | 0.002219s | 0.002150s | 0.002187s | byte equality observed |
| env_var.test | 7 | 0.002679s | 0.002687s | 0.002648s | byte equality observed |
| examples.test | 8 | 0.002221s | 0.002238s | 0.002223s | byte equality observed |
| external_transforms.test | 8 | 0.002219s | 0.002228s | 0.002195s | byte equality observed |
| flatten.test | 8 | 0.002329s | 0.002303s | 0.002254s | byte equality observed |
| lambda.test | 8 | 0.002217s | 0.002168s | 0.002176s | byte equality observed |
| make.test | 6 | 0.002427s | 0.002471s | 0.002481s | byte equality observed |
| make_expr.test | 7 | 0.002844s | 0.002828s | 0.002896s | byte equality observed |
| matches.test | 8 | 0.002216s | 0.002201s | 0.002188s | byte equality observed |
| mem_ptr.test | 6 | 0.002667s | 0.002643s | 0.002700s | byte equality observed |
| mpl.test | 7 | 0.002257s | 0.002158s | 0.002217s | byte equality observed |
| noinvoke.test | 7 | 0.002229s | 0.002222s | 0.002235s | byte equality observed |
| pack_expansion.test | 8 | 0.002384s | 0.002287s | 0.002285s | byte equality observed |
| protect.test | 7 | 0.002325s | 0.002297s | 0.002254s | byte equality observed |
| switch.test | 7 | 0.002209s | 0.002202s | 0.002233s | byte equality observed |
| toy_spirit.test | 8 | 0.002210s | 0.002174s | 0.002223s | byte equality observed |
| toy_spirit2.test | 8 | 0.002246s | 0.002200s | 0.002247s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
