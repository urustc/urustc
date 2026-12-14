# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.443225 | 1.183459 | 1.338681 | 0.002228 | 0.002037 | 0.002026 |
| constrained_ops.test | RUN | 0.500097 | 1.279588 | 1.486640 | 0.001960 | 0.002190 | 0.002324 |
| cpp-next_bug.test | RUN | 0.509780 | 1.370356 | 1.522323 | 0.001759 | 0.002003 | 0.001977 |
| deep_copy.test | RUN | 0.432513 | 1.208394 | 1.385807 | 0.002031 | 0.001960 | 0.002154 |
| display_expr.test | RUN | 0.516027 | 1.502566 | 1.614386 | 0.002010 | 0.001963 | 0.002003 |
| deduce_domain.test | RUN | 0.417846 | 1.055608 | 1.249278 | 0.001957 | 0.002004 | 0.002108 |
| env_var.test | RUN | 0.554567 | 2.625247 | 1.961004 | 0.002183 | 0.002310 | 0.002247 |
| examples.test | RUN | 0.538473 | 1.678083 | 1.826065 | 0.002023 | 0.002024 | 0.002008 |
| external_transforms.test | RUN | 0.518903 | 1.437673 | 1.640567 | 0.002088 | 0.001936 | 0.001916 |
| lambda.test | RUN | 0.511407 | 1.473603 | 1.641453 | 0.001972 | 0.002159 | 0.001941 |
| make_expr.test | RUN | 0.509958 | 2.430595 | 1.755075 | 0.002332 | 0.002431 | 0.002377 |
| matches.test | RUN | 0.453099 | 1.196937 | 1.461861 | 0.002068 | 0.002355 | 0.002142 |
| flatten.test | RUN | 0.874218 | 3.502881 | 3.524578 | 0.002263 | 0.002132 | 0.001998 |
| switch.test | RUN | 0.442778 | 1.190415 | 1.358749 | 0.002229 | 0.002046 | 0.001990 |
| toy_spirit.test | RUN | 0.502275 | 1.528681 | 1.736077 | 0.002471 | 0.002217 | 0.001950 |
| toy_spirit2.test | RUN | 0.541949 | 1.610768 | 1.854389 | 0.001974 | 0.002205 | 0.001965 |
| make.test | RUN | 0.433355 | 1.521332 | 1.340198 | 0.002268 | 0.002294 | 0.002287 |
| mem_ptr.test | RUN | 0.562424 | 2.559396 | 2.014127 | 0.002389 | 0.002365 | 0.002448 |
| mpl.test | RUN | 0.490583 | 1.233004 | 1.494020 | 0.001900 | 0.002164 | 0.002195 |
| noinvoke.test | RUN | 0.415653 | 1.073308 | 1.233422 | 0.001878 | 0.002136 | 0.001985 |
| pack_expansion.test | RUN | 0.460206 | 1.571228 | 1.621942 | 0.001512 | 0.002360 | 0.002256 |
| protect.test | RUN | 0.404059 | 1.071948 | 0.972950 | 0.001506 | 0.001825 | 0.001648 |
| bug2407.test | COMPILE | 0.377801 | 0.715290 | 0.851826 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.988× | 0.987×, 0.990× | 1.007× |
| clang | 0.971× | 0.979×, 0.963× | 1.016× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001296s | 0.001275s | 0.001251s | byte equality observed |
| constrained_ops.test | 10 | 0.001280s | 0.001266s | 0.001253s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001271s | 0.001263s | 0.001225s | byte equality observed |
| deduce_domain.test | 10 | 0.001273s | 0.001269s | 0.001227s | byte equality observed |
| deep_copy.test | 10 | 0.001288s | 0.001259s | 0.001264s | byte equality observed |
| display_expr.test | 10 | 0.001305s | 0.001284s | 0.001251s | byte equality observed |
| env_var.test | 10 | 0.001406s | 0.001407s | 0.001378s | byte equality observed |
| examples.test | 10 | 0.001321s | 0.001282s | 0.001273s | byte equality observed |
| external_transforms.test | 10 | 0.001292s | 0.001267s | 0.001280s | byte equality observed |
| flatten.test | 10 | 0.001329s | 0.001285s | 0.001282s | byte equality observed |
| lambda.test | 10 | 0.001292s | 0.001268s | 0.001276s | byte equality observed |
| make.test | 10 | 0.001349s | 0.001300s | 0.001325s | byte equality observed |
| make_expr.test | 10 | 0.001460s | 0.001419s | 0.001418s | byte equality observed |
| matches.test | 10 | 0.001299s | 0.001254s | 0.001292s | byte equality observed |
| mem_ptr.test | 10 | 0.001398s | 0.001434s | 0.001404s | byte equality observed |
| mpl.test | 10 | 0.001293s | 0.001257s | 0.001261s | byte equality observed |
| noinvoke.test | 10 | 0.001287s | 0.001253s | 0.001282s | byte equality observed |
| pack_expansion.test | 10 | 0.001281s | 0.001263s | 0.001294s | byte equality observed |
| protect.test | 10 | 0.001310s | 0.001296s | 0.001267s | byte equality observed |
| switch.test | 10 | 0.001270s | 0.001258s | 0.001239s | byte equality observed |
| toy_spirit.test | 10 | 0.001281s | 0.001290s | 0.001290s | byte equality observed |
| toy_spirit2.test | 10 | 0.001284s | 0.001244s | 0.001255s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
