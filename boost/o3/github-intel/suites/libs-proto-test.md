# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.640359 | 1.663626 | 1.830029 | 0.003054 | 0.002967 | 0.002810 |
| constrained_ops.test | RUN | 0.722225 | 1.746845 | 2.070892 | 0.002759 | 0.003038 | 0.003051 |
| cpp-next_bug.test | RUN | 0.726030 | 1.930338 | 2.211440 | 0.002568 | 0.003067 | 0.002840 |
| deep_copy.test | RUN | 0.618963 | 1.671592 | 1.805632 | 0.002800 | 0.002243 | 0.002749 |
| display_expr.test | RUN | 0.734265 | 2.157754 | 2.227828 | 0.003018 | 0.002619 | 0.002804 |
| deduce_domain.test | RUN | 0.597075 | 1.464176 | 1.655189 | 0.002775 | 0.002936 | 0.002837 |
| env_var.test | RUN | 0.800182 | 3.593871 | 2.698949 | 0.003022 | 0.003408 | 0.003341 |
| examples.test | RUN | 0.764528 | 2.330065 | 2.496872 | 0.002749 | 0.002693 | 0.002724 |
| external_transforms.test | RUN | 0.736833 | 2.007836 | 2.254214 | 0.002885 | 0.002454 | 0.002741 |
| lambda.test | RUN | 0.723417 | 2.056318 | 2.268568 | 0.002719 | 0.002959 | 0.002856 |
| make_expr.test | RUN | 0.726992 | 3.378214 | 2.410589 | 0.003480 | 0.003685 | 0.003532 |
| matches.test | RUN | 0.650634 | 1.652718 | 1.968114 | 0.002969 | 0.002978 | 0.002751 |
| flatten.test | RUN | 1.188140 | 4.766417 | 4.847955 | 0.003062 | 0.003357 | 0.002970 |
| switch.test | RUN | 0.636770 | 1.651659 | 1.836651 | 0.003054 | 0.002849 | 0.002560 |
| toy_spirit.test | RUN | 0.731996 | 2.166877 | 2.393233 | 0.002950 | 0.003121 | 0.002786 |
| toy_spirit2.test | RUN | 0.763990 | 2.259341 | 2.513231 | 0.002911 | 0.002979 | 0.002883 |
| make.test | RUN | 0.616558 | 2.130096 | 1.838969 | 0.003210 | 0.003240 | 0.002882 |
| mem_ptr.test | RUN | 0.805063 | 3.469280 | 2.767718 | 0.003092 | 0.003515 | 0.003141 |
| mpl.test | RUN | 0.702415 | 1.780201 | 2.014925 | 0.003052 | 0.003053 | 0.002810 |
| noinvoke.test | RUN | 0.598165 | 1.463024 | 1.668052 | 0.002806 | 0.002975 | 0.002904 |
| pack_expansion.test | RUN | 0.716459 | 2.193964 | 2.118480 | 0.002922 | 0.003210 | 0.002888 |
| protect.test | RUN | 0.447109 | 1.500613 | 1.247591 | 0.002147 | 0.001989 | 0.002086 |
| bug2407.test | COMPILE | 0.481003 | 0.982152 | 1.201007 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992× | 0.992×, 0.993× | 1.000× |
| clang | 0.975× | 0.971×, 0.980× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001744s | 0.001761s | 0.001673s | byte equality observed |
| constrained_ops.test | 10 | 0.001721s | 0.001690s | 0.001630s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001683s | 0.001691s | 0.001626s | byte equality observed |
| deduce_domain.test | 10 | 0.001665s | 0.001720s | 0.001643s | byte equality observed |
| deep_copy.test | 10 | 0.001681s | 0.001673s | 0.001641s | byte equality observed |
| display_expr.test | 10 | 0.001679s | 0.001690s | 0.001619s | byte equality observed |
| env_var.test | 10 | 0.001943s | 0.001943s | 0.001894s | byte equality observed |
| examples.test | 10 | 0.001725s | 0.001697s | 0.001704s | byte equality observed |
| external_transforms.test | 10 | 0.001710s | 0.001707s | 0.001691s | byte equality observed |
| flatten.test | 10 | 0.001752s | 0.001754s | 0.001669s | byte equality observed |
| lambda.test | 10 | 0.001686s | 0.001707s | 0.001676s | byte equality observed |
| make.test | 10 | 0.001886s | 0.001820s | 0.001832s | byte equality observed |
| make_expr.test | 9 | 0.002020s | 0.001925s | 0.002007s | byte equality observed |
| matches.test | 10 | 0.001724s | 0.001692s | 0.001656s | byte equality observed |
| mem_ptr.test | 9 | 0.001876s | 0.001923s | 0.001905s | byte equality observed |
| mpl.test | 9 | 0.001713s | 0.001674s | 0.001669s | byte equality observed |
| noinvoke.test | 10 | 0.001693s | 0.001666s | 0.001687s | byte equality observed |
| pack_expansion.test | 10 | 0.001811s | 0.001701s | 0.001697s | byte equality observed |
| protect.test | 10 | 0.001721s | 0.001718s | 0.001792s | byte equality observed |
| switch.test | 10 | 0.001695s | 0.001664s | 0.001651s | byte equality observed |
| toy_spirit.test | 10 | 0.001684s | 0.001660s | 0.001683s | byte equality observed |
| toy_spirit2.test | 10 | 0.001718s | 0.001658s | 0.001703s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
