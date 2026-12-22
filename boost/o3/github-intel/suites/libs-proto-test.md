# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.543008 | 1.368070 | 1.465339 | 0.002791 | 0.002751 | 0.002499 |
| constrained_ops.test | RUN | 0.579702 | 1.442208 | 1.755306 | 0.002692 | 0.002746 | 0.002260 |
| cpp-next_bug.test | RUN | 0.612116 | 1.558947 | 1.731059 | 0.002591 | 0.002776 | 0.001996 |
| deep_copy.test | RUN | 0.505359 | 1.394303 | 1.441217 | 0.002344 | 0.002603 | 0.002348 |
| display_expr.test | RUN | 0.611428 | 1.693956 | 1.766358 | 0.002614 | 0.002622 | 0.002205 |
| deduce_domain.test | RUN | 0.484665 | 1.211080 | 1.354769 | 0.002516 | 0.002371 | 0.002404 |
| env_var.test | RUN | 0.656105 | 3.006991 | 2.157196 | 0.002760 | 0.003116 | 0.002740 |
| examples.test | RUN | 0.643846 | 1.905319 | 2.052127 | 0.002586 | 0.002336 | 0.002569 |
| external_transforms.test | RUN | 0.612923 | 1.628643 | 1.819616 | 0.002710 | 0.002686 | 0.002817 |
| lambda.test | RUN | 0.607847 | 1.672152 | 1.843552 | 0.002431 | 0.002935 | 0.002358 |
| make_expr.test | RUN | 0.598360 | 2.717273 | 1.965071 | 0.002948 | 0.003232 | 0.003024 |
| matches.test | RUN | 0.541517 | 1.366262 | 1.587933 | 0.002254 | 0.002766 | 0.002361 |
| flatten.test | RUN | 1.010184 | 4.088667 | 3.970270 | 0.002701 | 0.002840 | 0.002517 |
| switch.test | RUN | 0.525629 | 1.398163 | 1.479819 | 0.002706 | 0.002853 | 0.002301 |
| toy_spirit.test | RUN | 0.607483 | 1.737952 | 1.928345 | 0.002650 | 0.002826 | 0.002351 |
| toy_spirit2.test | RUN | 0.641987 | 1.867901 | 2.055139 | 0.002490 | 0.002769 | 0.002388 |
| make.test | RUN | 0.526938 | 1.733561 | 1.467931 | 0.003021 | 0.003086 | 0.002754 |
| mem_ptr.test | RUN | 0.677228 | 2.928247 | 2.243483 | 0.003109 | 0.003159 | 0.002854 |
| mpl.test | RUN | 0.590161 | 1.437958 | 1.631010 | 0.002563 | 0.002752 | 0.002456 |
| noinvoke.test | RUN | 0.511011 | 1.242874 | 1.369068 | 0.002411 | 0.002663 | 0.002546 |
| pack_expansion.test | RUN | 0.620742 | 1.764137 | 1.787575 | 0.002017 | 0.001994 | 0.002666 |
| protect.test | RUN | 0.365595 | 1.218545 | 1.098554 | 0.001904 | 0.002044 | 0.001888 |
| bug2407.test | COMPILE | 0.440190 | 0.885740 | 0.864971 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.980× | 0.967×, 0.993× | 0.995× |
| clang | 0.979× | 0.980×, 0.978× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001436s | 0.001421s | 0.001408s | byte equality observed |
| constrained_ops.test | 10 | 0.001397s | 0.001388s | 0.001392s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001408s | 0.001389s | 0.001387s | byte equality observed |
| deduce_domain.test | 10 | 0.001383s | 0.001405s | 0.001360s | byte equality observed |
| deep_copy.test | 10 | 0.001413s | 0.001376s | 0.001386s | byte equality observed |
| display_expr.test | 10 | 0.001427s | 0.001383s | 0.001413s | byte equality observed |
| env_var.test | 10 | 0.001553s | 0.001558s | 0.001529s | byte equality observed |
| examples.test | 10 | 0.001427s | 0.001424s | 0.001369s | byte equality observed |
| external_transforms.test | 10 | 0.001417s | 0.001419s | 0.001430s | byte equality observed |
| flatten.test | 10 | 0.001444s | 0.001429s | 0.001402s | byte equality observed |
| lambda.test | 10 | 0.001397s | 0.001370s | 0.001359s | byte equality observed |
| make.test | 10 | 0.001531s | 0.001473s | 0.001440s | byte equality observed |
| make_expr.test | 10 | 0.001604s | 0.001584s | 0.001576s | byte equality observed |
| matches.test | 10 | 0.001414s | 0.001373s | 0.001338s | byte equality observed |
| mem_ptr.test | 10 | 0.001550s | 0.001530s | 0.001523s | byte equality observed |
| mpl.test | 10 | 0.001393s | 0.001365s | 0.001382s | byte equality observed |
| noinvoke.test | 10 | 0.001374s | 0.001352s | 0.001363s | byte equality observed |
| pack_expansion.test | 10 | 0.001454s | 0.001434s | 0.001404s | byte equality observed |
| protect.test | 10 | 0.001442s | 0.001406s | 0.001380s | byte equality observed |
| switch.test | 10 | 0.001407s | 0.001376s | 0.001376s | byte equality observed |
| toy_spirit.test | 10 | 0.001395s | 0.001377s | 0.001360s | byte equality observed |
| toy_spirit2.test | 10 | 0.001420s | 0.001390s | 0.001364s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
