# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.583103 | 1.402984 | 1.707989 | 0.002854 | 0.003129 | 0.003020 |
| constrained_ops.test | RUN | 0.634558 | 1.499503 | 1.901655 | 0.002988 | 0.003137 | 0.003263 |
| cpp-next_bug.test | RUN | 0.650326 | 1.685860 | 1.964700 | 0.002796 | 0.002387 | 0.003148 |
| deep_copy.test | RUN | 0.548513 | 1.398253 | 1.692372 | 0.002976 | 0.002747 | 0.003067 |
| display_expr.test | RUN | 0.667774 | 1.751722 | 1.936470 | 0.002954 | 0.002804 | 0.002965 |
| deduce_domain.test | RUN | 0.539549 | 1.249538 | 1.561223 | 0.002811 | 0.003028 | 0.003084 |
| env_var.test | RUN | 0.707733 | 3.003666 | 2.437711 | 0.003813 | 0.003581 | 0.004030 |
| examples.test | RUN | 0.679298 | 1.922256 | 2.332711 | 0.002917 | 0.002935 | 0.003394 |
| external_transforms.test | RUN | 0.667810 | 1.659634 | 2.131875 | 0.003044 | 0.002779 | 0.002815 |
| lambda.test | RUN | 0.656652 | 1.696765 | 2.112548 | 0.002910 | 0.003127 | 0.003133 |
| make_expr.test | RUN | 0.641104 | 2.747607 | 2.247505 | 0.003902 | 0.004477 | 0.004462 |
| matches.test | RUN | 0.578210 | 1.404850 | 1.879869 | 0.003128 | 0.002999 | 0.002914 |
| flatten.test | RUN | 1.074761 | 4.061099 | 4.541657 | 0.003329 | 0.003238 | 0.003202 |
| switch.test | RUN | 0.592737 | 1.408374 | 1.717109 | 0.003026 | 0.003273 | 0.002739 |
| toy_spirit.test | RUN | 0.675525 | 1.784164 | 2.245784 | 0.002973 | 0.003251 | 0.003126 |
| toy_spirit2.test | RUN | 0.677731 | 1.876486 | 2.324851 | 0.002853 | 0.003325 | 0.003068 |
| make.test | RUN | 0.554170 | 1.771233 | 1.739083 | 0.003622 | 0.003798 | 0.003572 |
| mem_ptr.test | RUN | 0.711940 | 2.946688 | 2.517156 | 0.003444 | 0.003894 | 0.003608 |
| mpl.test | RUN | 0.632055 | 1.500616 | 1.858405 | 0.003074 | 0.003213 | 0.002750 |
| noinvoke.test | RUN | 0.538689 | 1.224807 | 1.567403 | 0.002832 | 0.003365 | 0.003076 |
| pack_expansion.test | RUN | 0.633741 | 1.754085 | 1.898973 | 0.002485 | 0.002544 | 0.002465 |
| protect.test | RUN | 0.481180 | 1.318554 | 1.233074 | 0.002386 | 0.002532 | 0.002387 |
| bug2407.test | COMPILE | 0.389786 | 0.899319 | 1.041939 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 1.003×, 1.011× | 1.014× |
| clang | 0.985×† | 0.979×, 0.991× | 0.947× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001740s | 0.001771s | 0.001727s | byte equality observed |
| constrained_ops.test | 10 | 0.001720s | 0.001787s | 0.001724s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001721s | 0.001721s | 0.001700s | byte equality observed |
| deduce_domain.test | 10 | 0.001721s | 0.001747s | 0.001681s | byte equality observed |
| deep_copy.test | 10 | 0.001734s | 0.001737s | 0.001688s | byte equality observed |
| display_expr.test | 10 | 0.001725s | 0.001770s | 0.001705s | byte equality observed |
| env_var.test | 9 | 0.002092s | 0.002107s | 0.002051s | byte equality observed |
| examples.test | 10 | 0.001743s | 0.001748s | 0.001733s | byte equality observed |
| external_transforms.test | 10 | 0.001752s | 0.001740s | 0.001735s | byte equality observed |
| flatten.test | 10 | 0.001798s | 0.001813s | 0.001860s | byte equality observed |
| lambda.test | 10 | 0.001759s | 0.001741s | 0.001724s | byte equality observed |
| make.test | 9 | 0.001949s | 0.001926s | 0.001943s | byte equality observed |
| make_expr.test | 9 | 0.002205s | 0.002221s | 0.002210s | byte equality observed |
| matches.test | 10 | 0.001726s | 0.001720s | 0.001702s | byte equality observed |
| mem_ptr.test | 8 | 0.002111s | 0.002085s | 0.002041s | byte equality observed |
| mpl.test | 10 | 0.001709s | 0.001740s | 0.001707s | byte equality observed |
| noinvoke.test | 10 | 0.001740s | 0.001752s | 0.001753s | byte equality observed |
| pack_expansion.test | 10 | 0.001809s | 0.001792s | 0.001767s | byte equality observed |
| protect.test | 10 | 0.001806s | 0.001790s | 0.001785s | byte equality observed |
| switch.test | 10 | 0.001723s | 0.001724s | 0.001715s | byte equality observed |
| toy_spirit.test | 10 | 0.001730s | 0.001730s | 0.001713s | byte equality observed |
| toy_spirit2.test | 10 | 0.001740s | 0.001764s | 0.001742s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
