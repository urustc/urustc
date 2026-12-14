# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.426791 | 1.155911 | 1.339041 | 0.002155 | 0.001890 | 0.002142 |
| constrained_ops.test | RUN | 0.483743 | 1.242251 | 1.507354 | 0.001453 | 0.002096 | 0.002085 |
| cpp-next_bug.test | RUN | 0.495000 | 1.344226 | 1.556605 | 0.001860 | 0.002020 | 0.002228 |
| deep_copy.test | RUN | 0.423290 | 1.171270 | 1.382710 | 0.001854 | 0.002019 | 0.002155 |
| display_expr.test | RUN | 0.506725 | 1.465485 | 1.670815 | 0.001876 | 0.002005 | 0.002038 |
| deduce_domain.test | RUN | 0.406607 | 1.042773 | 1.202942 | 0.002049 | 0.001976 | 0.001888 |
| env_var.test | RUN | 0.546996 | 2.567462 | 1.961848 | 0.002210 | 0.002294 | 0.002372 |
| examples.test | RUN | 0.528229 | 1.640210 | 1.835537 | 0.001978 | 0.001958 | 0.002159 |
| external_transforms.test | RUN | 0.512224 | 1.396081 | 1.642945 | 0.001996 | 0.001879 | 0.002216 |
| lambda.test | RUN | 0.490992 | 1.434491 | 1.654892 | 0.002065 | 0.001898 | 0.002091 |
| make_expr.test | RUN | 0.502563 | 2.364976 | 1.765429 | 0.002329 | 0.002509 | 0.002442 |
| matches.test | RUN | 0.450081 | 1.178401 | 1.436951 | 0.001785 | 0.002128 | 0.002287 |
| flatten.test | RUN | 0.845045 | 3.430881 | 3.512777 | 0.001976 | 0.002258 | 0.002138 |
| switch.test | RUN | 0.430249 | 1.170546 | 1.340670 | 0.002013 | 0.002008 | 0.002068 |
| toy_spirit.test | RUN | 0.493886 | 1.495765 | 1.734823 | 0.001993 | 0.002046 | 0.002021 |
| toy_spirit2.test | RUN | 0.534511 | 1.581822 | 1.842676 | 0.001970 | 0.001908 | 0.002237 |
| make.test | RUN | 0.416268 | 1.532960 | 1.356036 | 0.002163 | 0.002043 | 0.002471 |
| mem_ptr.test | RUN | 0.556686 | 2.468281 | 1.987649 | 0.002580 | 0.002383 | 0.002253 |
| mpl.test | RUN | 0.485193 | 1.246037 | 1.486787 | 0.001783 | 0.001975 | 0.002033 |
| noinvoke.test | RUN | 0.409280 | 1.021337 | 1.215073 | 0.001786 | 0.001999 | 0.002122 |
| pack_expansion.test | RUN | 0.503816 | 1.537459 | 1.508556 | 0.001491 | 0.002192 | 0.001536 |
| protect.test | RUN | 0.373692 | 1.015256 | 1.024709 | 0.001454 | 0.001420 | 0.001601 |
| bug2407.test | COMPILE | 0.273938 | 0.732469 | 0.817877 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 1.002×, 0.989× | 0.998× |
| clang | 0.970× | 0.973×, 0.966× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001282s | 0.001269s | 0.001229s | byte equality observed |
| constrained_ops.test | 10 | 0.001281s | 0.001261s | 0.001233s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001271s | 0.001253s | 0.001215s | byte equality observed |
| deduce_domain.test | 10 | 0.001239s | 0.001226s | 0.001211s | byte equality observed |
| deep_copy.test | 10 | 0.001254s | 0.001223s | 0.001206s | byte equality observed |
| display_expr.test | 10 | 0.001270s | 0.001264s | 0.001227s | byte equality observed |
| env_var.test | 10 | 0.001356s | 0.001358s | 0.001342s | byte equality observed |
| examples.test | 10 | 0.001312s | 0.001279s | 0.001240s | byte equality observed |
| external_transforms.test | 10 | 0.001240s | 0.001250s | 0.001210s | byte equality observed |
| flatten.test | 10 | 0.001276s | 0.001289s | 0.001243s | byte equality observed |
| lambda.test | 10 | 0.001231s | 0.001252s | 0.001204s | byte equality observed |
| make.test | 10 | 0.001326s | 0.001319s | 0.001282s | byte equality observed |
| make_expr.test | 10 | 0.001447s | 0.001395s | 0.001405s | byte equality observed |
| matches.test | 10 | 0.001248s | 0.001260s | 0.001203s | byte equality observed |
| mem_ptr.test | 10 | 0.001376s | 0.001351s | 0.001341s | byte equality observed |
| mpl.test | 10 | 0.001263s | 0.001255s | 0.001235s | byte equality observed |
| noinvoke.test | 10 | 0.001260s | 0.001215s | 0.001221s | byte equality observed |
| pack_expansion.test | 10 | 0.001271s | 0.001261s | 0.001228s | byte equality observed |
| protect.test | 10 | 0.001258s | 0.001271s | 0.001246s | byte equality observed |
| switch.test | 10 | 0.001241s | 0.001269s | 0.001233s | byte equality observed |
| toy_spirit.test | 10 | 0.001241s | 0.001204s | 0.001219s | byte equality observed |
| toy_spirit2.test | 10 | 0.001255s | 0.001233s | 0.001236s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
