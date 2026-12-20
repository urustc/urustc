# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.582488 | 1.556760 | 1.743220 | 0.002693 | 0.002808 | 0.002659 |
| constrained_ops.test | RUN | 0.657298 | 1.661086 | 1.974375 | 0.002450 | 0.002617 | 0.002682 |
| cpp-next_bug.test | RUN | 0.678746 | 1.833729 | 2.036459 | 0.002512 | 0.002724 | 0.002505 |
| deep_copy.test | RUN | 0.590396 | 1.570318 | 1.809821 | 0.002335 | 0.002470 | 0.002710 |
| display_expr.test | RUN | 0.691902 | 1.985025 | 2.178281 | 0.002539 | 0.002678 | 0.002691 |
| deduce_domain.test | RUN | 0.543275 | 1.395749 | 1.583256 | 0.002449 | 0.002685 | 0.002594 |
| env_var.test | RUN | 0.746262 | 3.399769 | 2.577650 | 0.002878 | 0.002895 | 0.003158 |
| examples.test | RUN | 0.706044 | 2.188940 | 2.410117 | 0.002583 | 0.002416 | 0.002868 |
| external_transforms.test | RUN | 0.687746 | 1.927824 | 2.150449 | 0.002468 | 0.002472 | 0.002876 |
| lambda.test | RUN | 0.669784 | 1.909600 | 2.183187 | 0.002649 | 0.002628 | 0.002523 |
| make_expr.test | RUN | 0.674774 | 3.113478 | 2.269626 | 0.003109 | 0.003363 | 0.003126 |
| matches.test | RUN | 0.602744 | 1.540970 | 1.862278 | 0.002612 | 0.002462 | 0.002627 |
| flatten.test | RUN | 1.091919 | 4.503907 | 4.510050 | 0.002756 | 0.002893 | 0.002713 |
| switch.test | RUN | 0.584730 | 1.580394 | 1.749470 | 0.002627 | 0.002604 | 0.002542 |
| toy_spirit.test | RUN | 0.681020 | 2.038591 | 2.222643 | 0.002704 | 0.002838 | 0.002554 |
| toy_spirit2.test | RUN | 0.706359 | 2.106748 | 2.401014 | 0.002353 | 0.002584 | 0.002616 |
| make.test | RUN | 0.573134 | 2.037366 | 1.755048 | 0.002911 | 0.003066 | 0.002749 |
| mem_ptr.test | RUN | 0.729693 | 3.342541 | 2.558339 | 0.002964 | 0.003219 | 0.003195 |
| mpl.test | RUN | 0.651425 | 1.709620 | 1.951282 | 0.002517 | 0.002708 | 0.002562 |
| noinvoke.test | RUN | 0.566336 | 1.392350 | 1.580781 | 0.002523 | 0.002614 | 0.002521 |
| pack_expansion.test | RUN | 0.683889 | 2.087837 | 2.146439 | 0.001994 | 0.002893 | 0.002896 |
| protect.test | RUN | 0.454020 | 1.357914 | 1.163406 | 0.001887 | 0.001899 | 0.001915 |
| bug2407.test | COMPILE | 0.386621 | 1.018695 | 1.105127 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 0.999×, 1.013× | 1.022× |
| clang | 0.982× | 0.973×, 0.990× | 1.020× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001605s | 0.001600s | 0.001588s | byte equality observed |
| constrained_ops.test | 10 | 0.001573s | 0.001570s | 0.001571s | byte equality observed |
| cpp-next_bug.test | 9 | 0.001563s | 0.001587s | 0.001534s | byte equality observed |
| deduce_domain.test | 10 | 0.001596s | 0.001554s | 0.001533s | byte equality observed |
| deep_copy.test | 9 | 0.001586s | 0.001589s | 0.001578s | byte equality observed |
| display_expr.test | 10 | 0.001541s | 0.001544s | 0.001564s | byte equality observed |
| env_var.test | 10 | 0.001736s | 0.001750s | 0.001738s | byte equality observed |
| examples.test | 10 | 0.001578s | 0.001578s | 0.001561s | byte equality observed |
| external_transforms.test | 10 | 0.001609s | 0.001596s | 0.001605s | byte equality observed |
| flatten.test | 10 | 0.001609s | 0.001633s | 0.001625s | byte equality observed |
| lambda.test | 9 | 0.001586s | 0.001534s | 0.001595s | byte equality observed |
| make.test | 8 | 0.001687s | 0.001723s | 0.001678s | byte equality observed |
| make_expr.test | 10 | 0.001830s | 0.001837s | 0.001856s | byte equality observed |
| matches.test | 10 | 0.001570s | 0.001543s | 0.001574s | byte equality observed |
| mem_ptr.test | 10 | 0.001769s | 0.001792s | 0.001791s | byte equality observed |
| mpl.test | 10 | 0.001590s | 0.001519s | 0.001556s | byte equality observed |
| noinvoke.test | 10 | 0.001552s | 0.001529s | 0.001582s | byte equality observed |
| pack_expansion.test | 10 | 0.001659s | 0.001634s | 0.001659s | byte equality observed |
| protect.test | 10 | 0.001632s | 0.001633s | 0.001621s | byte equality observed |
| switch.test | 10 | 0.001565s | 0.001561s | 0.001562s | byte equality observed |
| toy_spirit.test | 9 | 0.001538s | 0.001573s | 0.001572s | byte equality observed |
| toy_spirit2.test | 9 | 0.001583s | 0.001520s | 0.001546s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
