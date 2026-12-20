# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.808784 | 2.027685 | 2.628541 | 0.003751 | 0.003809 | 0.004072 |
| constrained_ops.test | RUN | 0.895219 | 2.055473 | 2.954778 | 0.003638 | 0.003874 | 0.003972 |
| cpp-next_bug.test | RUN | 0.912855 | 2.213246 | 2.995991 | 0.003778 | 0.003949 | 0.003848 |
| deep_copy.test | RUN | 0.780969 | 1.989628 | 2.557234 | 0.003767 | 0.003960 | 0.003428 |
| display_expr.test | RUN | 0.899629 | 2.378805 | 3.183496 | 0.004066 | 0.003851 | 0.004005 |
| deduce_domain.test | RUN | 0.757790 | 1.700308 | 2.313727 | 0.003673 | 0.003499 | 0.004150 |
| env_var.test | RUN | 0.984275 | 4.063443 | 3.555816 | 0.004739 | 0.004677 | 0.005043 |
| examples.test | RUN | 0.950221 | 2.673544 | 3.462505 | 0.003681 | 0.003331 | 0.003431 |
| external_transforms.test | RUN | 0.917361 | 2.371190 | 3.181089 | 0.003693 | 0.003791 | 0.003652 |
| lambda.test | RUN | 0.895169 | 2.315535 | 3.191070 | 0.003491 | 0.003848 | 0.003166 |
| make_expr.test | RUN | 0.900611 | 3.794196 | 3.333414 | 0.005055 | 0.005591 | 0.005328 |
| matches.test | RUN | 0.825815 | 1.963136 | 2.837872 | 0.003726 | 0.003634 | 0.004069 |
| flatten.test | RUN | 1.465153 | 5.474971 | 6.493105 | 0.004273 | 0.004425 | 0.004191 |
| switch.test | RUN | 0.809735 | 1.950594 | 2.554049 | 0.004215 | 0.003940 | 0.003256 |
| toy_spirit.test | RUN | 0.927665 | 2.441328 | 3.223083 | 0.003630 | 0.003635 | 0.003882 |
| toy_spirit2.test | RUN | 0.932766 | 2.569607 | 3.544893 | 0.003637 | 0.004117 | 0.003751 |
| make.test | RUN | 0.792241 | 2.398445 | 2.604645 | 0.004709 | 0.004701 | 0.004670 |
| mem_ptr.test | RUN | 0.981275 | 4.007575 | 3.776294 | 0.004480 | 0.005297 | 0.004943 |
| mpl.test | RUN | 0.912829 | 2.014264 | 2.800967 | 0.003699 | 0.004170 | 0.003711 |
| noinvoke.test | RUN | 0.765780 | 1.724388 | 2.347163 | 0.003718 | 0.003934 | 0.004003 |
| pack_expansion.test | RUN | 0.907174 | 2.523297 | 2.859216 | 0.002941 | 0.002839 | 0.002769 |
| protect.test | RUN | 0.673027 | 1.739561 | 1.828267 | 0.002903 | 0.002812 | 0.002904 |
| bug2407.test | COMPILE | 0.428850 | 1.241131 | 1.491539 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.984×, 0.987× | 0.984× |
| clang | 0.982× | 0.990×, 0.975× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 7 | 0.002133s | 0.002207s | 0.002061s | byte equality observed |
| constrained_ops.test | 7 | 0.002200s | 0.002120s | 0.002051s | byte equality observed |
| cpp-next_bug.test | 9 | 0.002107s | 0.002108s | 0.002124s | byte equality observed |
| deduce_domain.test | 8 | 0.002160s | 0.002037s | 0.002085s | byte equality observed |
| deep_copy.test | 9 | 0.002118s | 0.002138s | 0.002091s | byte equality observed |
| display_expr.test | 8 | 0.002127s | 0.002026s | 0.002109s | byte equality observed |
| env_var.test | 8 | 0.002523s | 0.002505s | 0.002570s | byte equality observed |
| examples.test | 8 | 0.002153s | 0.002117s | 0.002162s | byte equality observed |
| external_transforms.test | 9 | 0.002207s | 0.002207s | 0.002209s | byte equality observed |
| flatten.test | 8 | 0.002322s | 0.002187s | 0.002150s | byte equality observed |
| lambda.test | 9 | 0.002080s | 0.002111s | 0.002070s | byte equality observed |
| make.test | 7 | 0.002350s | 0.002382s | 0.002351s | byte equality observed |
| make_expr.test | 7 | 0.002671s | 0.002666s | 0.002727s | byte equality observed |
| matches.test | 8 | 0.002114s | 0.002108s | 0.002034s | byte equality observed |
| mem_ptr.test | 8 | 0.002531s | 0.002519s | 0.002514s | byte equality observed |
| mpl.test | 9 | 0.002115s | 0.002064s | 0.002114s | byte equality observed |
| noinvoke.test | 9 | 0.002135s | 0.002082s | 0.002061s | byte equality observed |
| pack_expansion.test | 8 | 0.002253s | 0.002293s | 0.002218s | byte equality observed |
| protect.test | 9 | 0.002190s | 0.002168s | 0.002168s | byte equality observed |
| switch.test | 8 | 0.002164s | 0.002123s | 0.002031s | byte equality observed |
| toy_spirit.test | 9 | 0.002145s | 0.002212s | 0.002124s | byte equality observed |
| toy_spirit2.test | 8 | 0.002194s | 0.002122s | 0.002059s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
