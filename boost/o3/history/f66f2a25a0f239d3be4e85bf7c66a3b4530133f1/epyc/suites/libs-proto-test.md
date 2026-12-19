# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.554881 | 1.405353 | 1.701484 | 0.003285 | 0.003270 | 0.003074 |
| constrained_ops.test | RUN | 0.626742 | 1.459099 | 1.865077 | 0.002906 | 0.003296 | 0.003186 |
| cpp-next_bug.test | RUN | 0.638095 | 1.567474 | 1.936414 | 0.002984 | 0.002980 | 0.003024 |
| deep_copy.test | RUN | 0.560260 | 1.432673 | 1.675122 | 0.002877 | 0.002671 | 0.002857 |
| display_expr.test | RUN | 0.638142 | 1.719393 | 1.935470 | 0.003258 | 0.002996 | 0.003042 |
| deduce_domain.test | RUN | 0.528655 | 1.209836 | 1.518603 | 0.003006 | 0.002941 | 0.003021 |
| env_var.test | RUN | 0.689929 | 2.941449 | 2.427838 | 0.003754 | 0.003922 | 0.003972 |
| examples.test | RUN | 0.664283 | 1.860852 | 2.249042 | 0.003015 | 0.002672 | 0.003052 |
| external_transforms.test | RUN | 0.656049 | 1.683628 | 2.036004 | 0.003224 | 0.002894 | 0.002969 |
| lambda.test | RUN | 0.649011 | 1.657846 | 2.107346 | 0.002851 | 0.003284 | 0.003060 |
| make_expr.test | RUN | 0.645918 | 2.659577 | 2.209572 | 0.004090 | 0.004389 | 0.004241 |
| matches.test | RUN | 0.592812 | 1.369105 | 1.763180 | 0.003052 | 0.003257 | 0.003075 |
| flatten.test | RUN | 1.016894 | 3.956856 | 4.334558 | 0.003258 | 0.003351 | 0.003170 |
| switch.test | RUN | 0.569810 | 1.388044 | 1.658624 | 0.003348 | 0.003189 | 0.003071 |
| toy_spirit.test | RUN | 0.628457 | 1.720757 | 2.110298 | 0.003244 | 0.003316 | 0.002871 |
| toy_spirit2.test | RUN | 0.674904 | 1.823037 | 2.311210 | 0.003146 | 0.003384 | 0.002771 |
| make.test | RUN | 0.557967 | 1.715708 | 1.654024 | 0.004027 | 0.003804 | 0.003524 |
| mem_ptr.test | RUN | 0.696683 | 2.860369 | 2.401295 | 0.003583 | 0.004035 | 0.003390 |
| mpl.test | RUN | 0.625189 | 1.436745 | 1.828478 | 0.002751 | 0.003255 | 0.002610 |
| noinvoke.test | RUN | 0.547359 | 1.239213 | 1.513440 | 0.002644 | 0.003096 | 0.003011 |
| pack_expansion.test | RUN | 0.560795 | 1.759860 | 1.862180 | 0.002625 | 0.002571 | 0.002346 |
| protect.test | RUN | 0.488929 | 1.269494 | 1.152177 | 0.002456 | 0.002555 | 0.002366 |
| bug2407.test | COMPILE | 0.438455 | 0.913891 | 1.012474 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.994× | 1.003×, 0.984× | 1.003× |
| clang | 0.982× | 0.976×, 0.987× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001721s | 0.001691s | 0.001712s | byte equality observed |
| constrained_ops.test | 9 | 0.001707s | 0.001658s | 0.001685s | byte equality observed |
| cpp-next_bug.test | 9 | 0.001681s | 0.001677s | 0.001675s | byte equality observed |
| deduce_domain.test | 10 | 0.001678s | 0.001683s | 0.001684s | byte equality observed |
| deep_copy.test | 10 | 0.001674s | 0.001683s | 0.001672s | byte equality observed |
| display_expr.test | 10 | 0.001677s | 0.001689s | 0.001662s | byte equality observed |
| env_var.test | 8 | 0.002069s | 0.002044s | 0.002030s | byte equality observed |
| examples.test | 10 | 0.001724s | 0.001729s | 0.001686s | byte equality observed |
| external_transforms.test | 10 | 0.001731s | 0.001676s | 0.001715s | byte equality observed |
| flatten.test | 10 | 0.001774s | 0.001791s | 0.001739s | byte equality observed |
| lambda.test | 10 | 0.001719s | 0.001707s | 0.001662s | byte equality observed |
| make.test | 10 | 0.001895s | 0.001849s | 0.001900s | byte equality observed |
| make_expr.test | 9 | 0.002194s | 0.002171s | 0.002204s | byte equality observed |
| matches.test | 10 | 0.001703s | 0.001653s | 0.001654s | byte equality observed |
| mem_ptr.test | 9 | 0.002048s | 0.002034s | 0.002003s | byte equality observed |
| mpl.test | 9 | 0.001710s | 0.001654s | 0.001693s | byte equality observed |
| noinvoke.test | 10 | 0.001699s | 0.001714s | 0.001693s | byte equality observed |
| pack_expansion.test | 10 | 0.001761s | 0.001786s | 0.001734s | byte equality observed |
| protect.test | 10 | 0.001776s | 0.001722s | 0.001715s | byte equality observed |
| switch.test | 10 | 0.001704s | 0.001676s | 0.001649s | byte equality observed |
| toy_spirit.test | 10 | 0.001744s | 0.001713s | 0.001644s | byte equality observed |
| toy_spirit2.test | 10 | 0.001701s | 0.001710s | 0.001660s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
