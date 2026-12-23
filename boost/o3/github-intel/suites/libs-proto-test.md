# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.436337 | 1.184974 | 1.304645 | 0.002086 | 0.001979 | 0.001980 |
| constrained_ops.test | RUN | 0.490302 | 1.265922 | 1.457144 | 0.002042 | 0.002102 | 0.002086 |
| cpp-next_bug.test | RUN | 0.505375 | 1.349702 | 1.577853 | 0.001849 | 0.001997 | 0.001878 |
| deep_copy.test | RUN | 0.426932 | 1.199163 | 1.283256 | 0.001847 | 0.001850 | 0.001935 |
| display_expr.test | RUN | 0.516104 | 1.513721 | 1.584914 | 0.001947 | 0.002266 | 0.001931 |
| deduce_domain.test | RUN | 0.409835 | 1.042255 | 1.168626 | 0.002190 | 0.001947 | 0.002013 |
| env_var.test | RUN | 0.562680 | 2.601089 | 1.933800 | 0.002203 | 0.002255 | 0.002344 |
| examples.test | RUN | 0.533971 | 1.674403 | 1.774476 | 0.002130 | 0.001938 | 0.001967 |
| external_transforms.test | RUN | 0.522438 | 1.402420 | 1.614737 | 0.002109 | 0.002283 | 0.001920 |
| lambda.test | RUN | 0.510159 | 1.434524 | 1.616411 | 0.001854 | 0.002182 | 0.001912 |
| make_expr.test | RUN | 0.510357 | 2.399428 | 1.720450 | 0.002320 | 0.002621 | 0.002389 |
| matches.test | RUN | 0.453115 | 1.179451 | 1.400424 | 0.002020 | 0.002072 | 0.002213 |
| flatten.test | RUN | 0.847319 | 3.474160 | 3.486858 | 0.002057 | 0.002288 | 0.001955 |
| switch.test | RUN | 0.446008 | 1.175379 | 1.311070 | 0.001989 | 0.002097 | 0.001915 |
| toy_spirit.test | RUN | 0.506930 | 1.512945 | 1.696158 | 0.002100 | 0.002091 | 0.001825 |
| toy_spirit2.test | RUN | 0.540991 | 1.601969 | 1.834325 | 0.001896 | 0.002293 | 0.001776 |
| make.test | RUN | 0.431400 | 1.517802 | 1.310253 | 0.002285 | 0.002443 | 0.002213 |
| mem_ptr.test | RUN | 0.557514 | 2.549939 | 1.920229 | 0.002292 | 0.002480 | 0.002200 |
| mpl.test | RUN | 0.493022 | 1.246419 | 1.439717 | 0.001785 | 0.002265 | 0.001752 |
| noinvoke.test | RUN | 0.419841 | 1.061210 | 1.182270 | 0.001876 | 0.002222 | 0.001896 |
| pack_expansion.test | RUN | 0.513220 | 1.559115 | 1.568520 | 0.001523 | 0.001599 | 0.002020 |
| protect.test | RUN | 0.315104 | 1.083041 | 1.006806 | 0.001416 | 0.001536 | 0.001420 |
| bug2407.test | COMPILE | 0.374404 | 0.714096 | 0.759132 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.990×, 0.997× | 0.996× |
| clang | 0.972× | 0.973×, 0.971× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001279s | 0.001256s | 0.001253s | byte equality observed |
| constrained_ops.test | 10 | 0.001238s | 0.001252s | 0.001256s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001251s | 0.001240s | 0.001224s | byte equality observed |
| deduce_domain.test | 10 | 0.001253s | 0.001227s | 0.001197s | byte equality observed |
| deep_copy.test | 10 | 0.001236s | 0.001226s | 0.001229s | byte equality observed |
| display_expr.test | 10 | 0.001228s | 0.001241s | 0.001227s | byte equality observed |
| env_var.test | 10 | 0.001375s | 0.001374s | 0.001320s | byte equality observed |
| examples.test | 10 | 0.001292s | 0.001215s | 0.001194s | byte equality observed |
| external_transforms.test | 10 | 0.001272s | 0.001244s | 0.001264s | byte equality observed |
| flatten.test | 10 | 0.001285s | 0.001273s | 0.001232s | byte equality observed |
| lambda.test | 10 | 0.001241s | 0.001230s | 0.001220s | byte equality observed |
| make.test | 10 | 0.001312s | 0.001293s | 0.001267s | byte equality observed |
| make_expr.test | 10 | 0.001401s | 0.001386s | 0.001380s | byte equality observed |
| matches.test | 10 | 0.001256s | 0.001247s | 0.001210s | byte equality observed |
| mem_ptr.test | 10 | 0.001358s | 0.001348s | 0.001336s | byte equality observed |
| mpl.test | 10 | 0.001252s | 0.001235s | 0.001206s | byte equality observed |
| noinvoke.test | 10 | 0.001220s | 0.001197s | 0.001220s | byte equality observed |
| pack_expansion.test | 10 | 0.001257s | 0.001246s | 0.001211s | byte equality observed |
| protect.test | 10 | 0.001268s | 0.001255s | 0.001222s | byte equality observed |
| switch.test | 10 | 0.001245s | 0.001252s | 0.001195s | byte equality observed |
| toy_spirit.test | 10 | 0.001247s | 0.001231s | 0.001206s | byte equality observed |
| toy_spirit2.test | 10 | 0.001229s | 0.001250s | 0.001197s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
