# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.445233 | 1.141518 | 1.218282 | 0.003221 | 0.002941 | 0.003011 |
| constrained_ops.test | RUN | 0.503491 | 1.227164 | 1.383746 | 0.002939 | 0.002728 | 0.002877 |
| cpp-next_bug.test | RUN | 0.518492 | 1.289371 | 1.355271 | 0.002643 | 0.003071 | 0.002672 |
| deep_copy.test | RUN | 0.459436 | 1.158446 | 1.149257 | 0.002715 | 0.002939 | 0.002907 |
| display_expr.test | RUN | 0.519779 | 1.478146 | 1.427915 | 0.002966 | 0.002901 | 0.002620 |
| deduce_domain.test | RUN | 0.421342 | 1.009217 | 1.083123 | 0.002763 | 0.002837 | 0.002374 |
| env_var.test | RUN | 0.548646 | 2.496049 | 1.722463 | 0.003621 | 0.003675 | 0.003540 |
| examples.test | RUN | 0.549759 | 1.641679 | 1.651974 | 0.002762 | 0.002913 | 0.002847 |
| external_transforms.test | RUN | 0.503521 | 1.338501 | 1.433841 | 0.002465 | 0.003072 | 0.002688 |
| lambda.test | RUN | 0.499664 | 1.419336 | 1.475219 | 0.002647 | 0.003068 | 0.002634 |
| make_expr.test | RUN | 0.506735 | 2.238777 | 1.605053 | 0.003697 | 0.004047 | 0.003778 |
| matches.test | RUN | 0.464363 | 1.149681 | 1.322946 | 0.002711 | 0.002683 | 0.002899 |
| flatten.test | RUN | 0.835527 | 3.445937 | 3.215469 | 0.003220 | 0.003298 | 0.002939 |
| switch.test | RUN | 0.441628 | 1.157623 | 1.225722 | 0.003050 | 0.003138 | 0.002973 |
| toy_spirit.test | RUN | 0.492172 | 1.446162 | 1.602987 | 0.002852 | 0.003111 | 0.002786 |
| toy_spirit2.test | RUN | 0.549643 | 1.609980 | 1.724348 | 0.002924 | 0.003078 | 0.002682 |
| make.test | RUN | 0.445075 | 1.500081 | 1.196485 | 0.003393 | 0.003222 | 0.003310 |
| mem_ptr.test | RUN | 0.569409 | 2.432820 | 1.790319 | 0.003249 | 0.003701 | 0.003396 |
| mpl.test | RUN | 0.502343 | 1.241534 | 1.309704 | 0.002736 | 0.002869 | 0.002955 |
| noinvoke.test | RUN | 0.437203 | 0.991462 | 1.107534 | 0.002440 | 0.002988 | 0.002987 |
| pack_expansion.test | RUN | 0.506063 | 1.487813 | 1.374440 | 0.002539 | 0.002500 | 0.002361 |
| protect.test | RUN | 0.398583 | 0.957373 | 0.913177 | 0.002254 | 0.002540 | 0.002317 |
| bug2407.test | COMPILE | 0.321205 | 0.773623 | 0.754772 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993×† | 0.996×, 0.990× | 0.943× |
| clang | 0.995× | 0.975×, 1.015× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001592s | 0.001577s | 0.001643s | byte equality observed |
| constrained_ops.test | 10 | 0.001562s | 0.001536s | 0.001619s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001560s | 0.001546s | 0.001638s | byte equality observed |
| deduce_domain.test | 10 | 0.001562s | 0.001515s | 0.001650s | byte equality observed |
| deep_copy.test | 10 | 0.001561s | 0.001525s | 0.001616s | byte equality observed |
| display_expr.test | 10 | 0.001560s | 0.001547s | 0.001618s | byte equality observed |
| env_var.test | 10 | 0.001898s | 0.001824s | 0.001980s | byte equality observed |
| examples.test | 10 | 0.001597s | 0.001610s | 0.001663s | byte equality observed |
| external_transforms.test | 10 | 0.001576s | 0.001591s | 0.001706s | byte equality observed |
| flatten.test | 10 | 0.001658s | 0.001579s | 0.001674s | byte equality observed |
| lambda.test | 10 | 0.001560s | 0.001517s | 0.001633s | byte equality observed |
| make.test | 10 | 0.001742s | 0.001697s | 0.001807s | byte equality observed |
| make_expr.test | 10 | 0.001968s | 0.001943s | 0.002060s | byte equality observed |
| matches.test | 10 | 0.001587s | 0.001513s | 0.001608s | byte equality observed |
| mem_ptr.test | 9 | 0.001912s | 0.001844s | 0.001933s | byte equality observed |
| mpl.test | 10 | 0.001593s | 0.001551s | 0.001636s | byte equality observed |
| noinvoke.test | 10 | 0.001534s | 0.001547s | 0.001610s | byte equality observed |
| pack_expansion.test | 10 | 0.001677s | 0.001599s | 0.001667s | byte equality observed |
| protect.test | 10 | 0.001666s | 0.001600s | 0.001707s | byte equality observed |
| switch.test | 10 | 0.001617s | 0.001541s | 0.001651s | byte equality observed |
| toy_spirit.test | 10 | 0.001593s | 0.001531s | 0.001638s | byte equality observed |
| toy_spirit2.test | 10 | 0.001609s | 0.001535s | 0.001619s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
