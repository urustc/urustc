# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.568060 | 1.456777 | 1.767630 | 0.002934 | 0.003457 | 0.003391 |
| constrained_ops.test | RUN | 0.650718 | 1.579054 | 1.949794 | 0.003236 | 0.003011 | 0.003113 |
| cpp-next_bug.test | RUN | 0.654785 | 1.645774 | 2.009070 | 0.002849 | 0.002973 | 0.003034 |
| deep_copy.test | RUN | 0.552054 | 1.413269 | 1.730998 | 0.002820 | 0.003126 | 0.003157 |
| display_expr.test | RUN | 0.674856 | 1.791935 | 2.091180 | 0.003227 | 0.003021 | 0.003395 |
| deduce_domain.test | RUN | 0.545178 | 1.238901 | 1.526543 | 0.002916 | 0.003016 | 0.003063 |
| env_var.test | RUN | 0.721758 | 2.978300 | 2.533520 | 0.003889 | 0.003854 | 0.004196 |
| examples.test | RUN | 0.711840 | 1.958025 | 2.335268 | 0.002989 | 0.002658 | 0.002867 |
| external_transforms.test | RUN | 0.659912 | 1.637451 | 2.086493 | 0.003067 | 0.003106 | 0.003218 |
| lambda.test | RUN | 0.648087 | 1.709284 | 2.137076 | 0.002792 | 0.003475 | 0.003256 |
| make_expr.test | RUN | 0.655799 | 2.760767 | 2.218735 | 0.003927 | 0.004315 | 0.004497 |
| matches.test | RUN | 0.587925 | 1.404718 | 1.889869 | 0.002921 | 0.003121 | 0.003165 |
| flatten.test | RUN | 1.056250 | 4.100456 | 4.598509 | 0.003532 | 0.003516 | 0.002738 |
| switch.test | RUN | 0.581562 | 1.395438 | 1.727340 | 0.002980 | 0.003241 | 0.003326 |
| toy_spirit.test | RUN | 0.661926 | 1.797734 | 2.242839 | 0.002954 | 0.003357 | 0.003292 |
| toy_spirit2.test | RUN | 0.700173 | 1.840639 | 2.396133 | 0.003178 | 0.002998 | 0.002922 |
| make.test | RUN | 0.573285 | 1.746763 | 1.729645 | 0.003570 | 0.003881 | 0.003804 |
| mem_ptr.test | RUN | 0.715968 | 2.941420 | 2.485206 | 0.003221 | 0.003856 | 0.003777 |
| mpl.test | RUN | 0.651771 | 1.498125 | 1.874230 | 0.003195 | 0.003040 | 0.003302 |
| noinvoke.test | RUN | 0.572271 | 1.202133 | 1.590764 | 0.002824 | 0.003132 | 0.003159 |
| pack_expansion.test | RUN | 0.592930 | 1.820594 | 1.953730 | 0.003522 | 0.003578 | 0.002560 |
| protect.test | RUN | 0.530075 | 1.174540 | 1.254947 | 0.002435 | 0.002476 | 0.002450 |
| bug2407.test | COMPILE | 0.481711 | 0.874686 | 1.077554 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 0.999×, 1.012× | 0.998× |
| clang | 1.017×† | 1.060×, 0.975× | 1.066× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 9 | 0.002045s | 0.001955s | 0.002036s | byte equality observed |
| constrained_ops.test | 10 | 0.001946s | 0.001990s | 0.002063s | byte equality observed |
| cpp-next_bug.test | 10 | 0.002039s | 0.001879s | 0.001981s | byte equality observed |
| deduce_domain.test | 10 | 0.001893s | 0.001975s | 0.002010s | byte equality observed |
| deep_copy.test | 10 | 0.001965s | 0.002027s | 0.001955s | byte equality observed |
| display_expr.test | 10 | 0.001996s | 0.002034s | 0.002031s | byte equality observed |
| env_var.test | 9 | 0.002372s | 0.002363s | 0.002424s | byte equality observed |
| examples.test | 9 | 0.002019s | 0.001860s | 0.001942s | byte equality observed |
| external_transforms.test | 10 | 0.002046s | 0.002033s | 0.002072s | byte equality observed |
| flatten.test | 10 | 0.002116s | 0.001982s | 0.002132s | byte equality observed |
| lambda.test | 10 | 0.001987s | 0.001986s | 0.002037s | byte equality observed |
| make.test | 10 | 0.002257s | 0.002252s | 0.002276s | byte equality observed |
| make_expr.test | 8 | 0.002514s | 0.002625s | 0.002546s | byte equality observed |
| matches.test | 10 | 0.001957s | 0.002014s | 0.002049s | byte equality observed |
| mem_ptr.test | 9 | 0.002372s | 0.002318s | 0.002401s | byte equality observed |
| mpl.test | 10 | 0.001947s | 0.002013s | 0.001945s | byte equality observed |
| noinvoke.test | 10 | 0.001886s | 0.001968s | 0.002024s | byte equality observed |
| pack_expansion.test | 10 | 0.002102s | 0.002115s | 0.002158s | byte equality observed |
| protect.test | 10 | 0.002027s | 0.002137s | 0.002091s | byte equality observed |
| switch.test | 10 | 0.001988s | 0.002040s | 0.001988s | byte equality observed |
| toy_spirit.test | 10 | 0.002019s | 0.001993s | 0.002031s | byte equality observed |
| toy_spirit2.test | 10 | 0.002037s | 0.001987s | 0.002047s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
