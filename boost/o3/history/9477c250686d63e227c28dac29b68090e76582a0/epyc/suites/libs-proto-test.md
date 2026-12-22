# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.563588 | 1.382084 | 1.686009 | 0.002909 | 0.003322 | 0.003141 |
| constrained_ops.test | RUN | 0.627730 | 1.443889 | 1.881779 | 0.003100 | 0.003120 | 0.003180 |
| cpp-next_bug.test | RUN | 0.654249 | 1.607927 | 1.931532 | 0.002804 | 0.003005 | 0.003095 |
| deep_copy.test | RUN | 0.546710 | 1.342747 | 1.679664 | 0.002998 | 0.002791 | 0.002973 |
| display_expr.test | RUN | 0.656892 | 1.690435 | 1.945726 | 0.002782 | 0.002939 | 0.002969 |
| deduce_domain.test | RUN | 0.523082 | 1.210766 | 1.533514 | 0.003247 | 0.002884 | 0.003127 |
| env_var.test | RUN | 0.710719 | 2.904885 | 2.379880 | 0.003772 | 0.003747 | 0.004040 |
| examples.test | RUN | 0.679751 | 1.858087 | 2.269284 | 0.002883 | 0.002831 | 0.002727 |
| external_transforms.test | RUN | 0.645101 | 1.615139 | 2.069751 | 0.002971 | 0.002670 | 0.002864 |
| lambda.test | RUN | 0.642059 | 1.651042 | 2.042620 | 0.002649 | 0.003271 | 0.002441 |
| make_expr.test | RUN | 0.655326 | 2.666850 | 2.165624 | 0.003899 | 0.004154 | 0.004056 |
| matches.test | RUN | 0.585016 | 1.377229 | 1.762272 | 0.003094 | 0.003008 | 0.003029 |
| flatten.test | RUN | 1.040656 | 3.898634 | 4.357640 | 0.003025 | 0.003241 | 0.003011 |
| switch.test | RUN | 0.571137 | 1.340414 | 1.697551 | 0.003314 | 0.003000 | 0.003145 |
| toy_spirit.test | RUN | 0.637923 | 1.780071 | 2.114253 | 0.003210 | 0.003046 | 0.003296 |
| toy_spirit2.test | RUN | 0.696870 | 1.837182 | 2.316777 | 0.003075 | 0.003118 | 0.002825 |
| make.test | RUN | 0.535780 | 1.756445 | 1.648726 | 0.003572 | 0.003480 | 0.003440 |
| mem_ptr.test | RUN | 0.714463 | 2.806229 | 2.388050 | 0.003854 | 0.004027 | 0.003636 |
| mpl.test | RUN | 0.635740 | 1.471897 | 1.832056 | 0.002492 | 0.003087 | 0.003097 |
| noinvoke.test | RUN | 0.532727 | 1.194525 | 1.537873 | 0.002762 | 0.003181 | 0.003118 |
| pack_expansion.test | RUN | 0.643344 | 1.772947 | 1.899306 | 0.002535 | 0.003198 | 0.003294 |
| protect.test | RUN | 0.479152 | 1.253593 | 1.240506 | 0.002395 | 0.002499 | 0.002284 |
| bug2407.test | COMPILE | 0.353681 | 0.903946 | 1.044053 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.940×† | 0.981×, 0.899× | 1.081× |
| clang | 0.986× | 0.972×, 0.999× | 0.988× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001766s | 0.001690s | 0.001708s | byte equality observed |
| constrained_ops.test | 10 | 0.001751s | 0.001725s | 0.001699s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001743s | 0.001679s | 0.001690s | byte equality observed |
| deduce_domain.test | 9 | 0.001756s | 0.001687s | 0.001663s | byte equality observed |
| deep_copy.test | 10 | 0.001763s | 0.001687s | 0.001676s | byte equality observed |
| display_expr.test | 10 | 0.001698s | 0.001712s | 0.001689s | byte equality observed |
| env_var.test | 8 | 0.002085s | 0.002093s | 0.002053s | byte equality observed |
| examples.test | 10 | 0.001740s | 0.001713s | 0.001732s | byte equality observed |
| external_transforms.test | 10 | 0.001814s | 0.001732s | 0.001737s | byte equality observed |
| flatten.test | 10 | 0.001841s | 0.001792s | 0.001764s | byte equality observed |
| lambda.test | 10 | 0.001738s | 0.001674s | 0.001692s | byte equality observed |
| make.test | 9 | 0.001942s | 0.001925s | 0.001899s | byte equality observed |
| make_expr.test | 9 | 0.002231s | 0.002238s | 0.002178s | byte equality observed |
| matches.test | 9 | 0.001685s | 0.001699s | 0.001644s | byte equality observed |
| mem_ptr.test | 9 | 0.002079s | 0.002049s | 0.002019s | byte equality observed |
| mpl.test | 10 | 0.001710s | 0.001710s | 0.001716s | byte equality observed |
| noinvoke.test | 10 | 0.001703s | 0.001717s | 0.001704s | byte equality observed |
| pack_expansion.test | 10 | 0.001803s | 0.001780s | 0.001735s | byte equality observed |
| protect.test | 10 | 0.001788s | 0.001744s | 0.001747s | byte equality observed |
| switch.test | 10 | 0.001735s | 0.001678s | 0.001708s | byte equality observed |
| toy_spirit.test | 10 | 0.001764s | 0.001698s | 0.001752s | byte equality observed |
| toy_spirit2.test | 10 | 0.001819s | 0.001719s | 0.001704s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
