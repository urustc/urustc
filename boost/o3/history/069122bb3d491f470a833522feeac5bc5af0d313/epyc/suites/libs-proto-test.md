# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.559549 | 1.379073 | 1.709470 | 0.002617 | 0.003231 | 0.003292 |
| constrained_ops.test | RUN | 0.630607 | 1.479484 | 1.909862 | 0.002849 | 0.003202 | 0.003206 |
| cpp-next_bug.test | RUN | 0.642172 | 1.557098 | 1.945636 | 0.002980 | 0.003007 | 0.003209 |
| deep_copy.test | RUN | 0.549180 | 1.392839 | 1.661133 | 0.002528 | 0.002947 | 0.003102 |
| display_expr.test | RUN | 0.665980 | 1.731087 | 2.058029 | 0.003102 | 0.002865 | 0.003189 |
| deduce_domain.test | RUN | 0.535466 | 1.165049 | 1.547505 | 0.002862 | 0.002926 | 0.002694 |
| env_var.test | RUN | 0.703143 | 2.928002 | 2.325068 | 0.003674 | 0.003740 | 0.003983 |
| examples.test | RUN | 0.670311 | 1.884692 | 2.276856 | 0.003087 | 0.002982 | 0.002953 |
| external_transforms.test | RUN | 0.653407 | 1.619694 | 2.080986 | 0.003027 | 0.002803 | 0.003097 |
| lambda.test | RUN | 0.641105 | 1.638367 | 2.067051 | 0.002799 | 0.003121 | 0.002957 |
| make_expr.test | RUN | 0.633848 | 2.660066 | 2.207840 | 0.003892 | 0.004388 | 0.004048 |
| matches.test | RUN | 0.586097 | 1.375485 | 1.722959 | 0.003209 | 0.002942 | 0.003093 |
| flatten.test | RUN | 1.092273 | 3.873375 | 4.393715 | 0.003311 | 0.003513 | 0.003363 |
| switch.test | RUN | 0.575677 | 1.354391 | 1.716708 | 0.003322 | 0.002612 | 0.003386 |
| toy_spirit.test | RUN | 0.642945 | 1.729804 | 2.132699 | 0.002979 | 0.003269 | 0.003297 |
| toy_spirit2.test | RUN | 0.673389 | 1.783633 | 2.257540 | 0.003013 | 0.003195 | 0.003226 |
| make.test | RUN | 0.569670 | 1.706358 | 1.642086 | 0.003582 | 0.003794 | 0.003630 |
| mem_ptr.test | RUN | 0.712732 | 2.819284 | 2.412534 | 0.003612 | 0.003694 | 0.003660 |
| mpl.test | RUN | 0.640634 | 1.442480 | 1.832448 | 0.002845 | 0.003057 | 0.003012 |
| noinvoke.test | RUN | 0.540402 | 1.218576 | 1.516657 | 0.003151 | 0.003131 | 0.003217 |
| pack_expansion.test | RUN | 0.584736 | 1.802778 | 1.829001 | 0.002562 | 0.002425 | 0.002329 |
| protect.test | RUN | 0.520717 | 1.345488 | 1.225478 | 0.002412 | 0.002347 | 0.002313 |
| bug2407.test | COMPILE | 0.478424 | 0.755786 | 1.027719 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.010× | 0.992×, 1.029× | 0.993× |
| clang | 0.981× | 0.978×, 0.983× | 1.013× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001758s | 0.001721s | 0.001698s | byte equality observed |
| constrained_ops.test | 10 | 0.001721s | 0.001696s | 0.001693s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001793s | 0.001689s | 0.001704s | byte equality observed |
| deduce_domain.test | 10 | 0.001703s | 0.001706s | 0.001685s | byte equality observed |
| deep_copy.test | 9 | 0.001723s | 0.001704s | 0.001682s | byte equality observed |
| display_expr.test | 10 | 0.001725s | 0.001673s | 0.001723s | byte equality observed |
| env_var.test | 9 | 0.002089s | 0.002080s | 0.002031s | byte equality observed |
| examples.test | 10 | 0.001725s | 0.001717s | 0.001699s | byte equality observed |
| external_transforms.test | 10 | 0.001742s | 0.001702s | 0.001788s | byte equality observed |
| flatten.test | 10 | 0.001813s | 0.001824s | 0.001769s | byte equality observed |
| lambda.test | 9 | 0.001685s | 0.001679s | 0.001725s | byte equality observed |
| make.test | 9 | 0.001955s | 0.001876s | 0.001877s | byte equality observed |
| make_expr.test | 8 | 0.002194s | 0.002186s | 0.002181s | byte equality observed |
| matches.test | 9 | 0.001699s | 0.001702s | 0.001684s | byte equality observed |
| mem_ptr.test | 9 | 0.002072s | 0.002049s | 0.002037s | byte equality observed |
| mpl.test | 10 | 0.001688s | 0.001728s | 0.001670s | byte equality observed |
| noinvoke.test | 10 | 0.001718s | 0.001709s | 0.001697s | byte equality observed |
| pack_expansion.test | 10 | 0.001778s | 0.001781s | 0.001725s | byte equality observed |
| protect.test | 10 | 0.001785s | 0.001808s | 0.001783s | byte equality observed |
| switch.test | 10 | 0.001720s | 0.001755s | 0.001680s | byte equality observed |
| toy_spirit.test | 10 | 0.001709s | 0.001756s | 0.001705s | byte equality observed |
| toy_spirit2.test | 10 | 0.001729s | 0.001697s | 0.001715s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
