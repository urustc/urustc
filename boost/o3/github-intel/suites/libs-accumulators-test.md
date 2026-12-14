# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.572271 | 1.765381 | 1.901991 | 0.002578 | 0.002598 | 0.002118 |
| covariance.test | RUN | 1.144794 | 4.563061 | 5.106159 | 0.002254 | 0.002327 | 0.002346 |
| droppable.test | RUN | 0.727350 | 2.335544 | 2.538970 | 0.002369 | 0.002267 | 0.002315 |
| error_of.test | RUN | 0.808092 | 2.267266 | 2.803519 | 0.002123 | 0.002313 | 0.001976 |
| extended_p_square.test | RUN | 0.842761 | 2.964561 | 2.901946 | 0.003889 | 0.003752 | 0.003501 |
| extended_p_square_quantile.test | RUN | 1.084394 | 4.634584 | 4.232428 | 0.006848 | 0.007791 | 0.006597 |
| external_accumulator.test | RUN | 0.715167 | 2.249817 | 2.601748 | 0.002411 | 0.002404 | 0.002349 |
| external_weights.test | RUN | 0.620217 | 1.694382 | 2.003250 | 0.002493 | 0.002336 | 0.002105 |
| kurtosis.test | RUN | 0.960393 | 2.895219 | 3.422915 | 0.003124 | 0.004262 | 0.003043 |
| max.test | RUN | 0.595311 | 1.744792 | 1.905889 | 0.002562 | 0.002389 | 0.002150 |
| mean.test | RUN | 0.773317 | 2.429039 | 2.762854 | 0.002573 | 0.002446 | 0.002434 |
| median.test | RUN | 1.093760 | 4.928069 | 4.260308 | 0.106025 | 0.116792 | 0.105465 |
| min.test | RUN | 0.582510 | 1.715551 | 1.867839 | 0.002355 | 0.002266 | 0.002228 |
| moment.test | RUN | 0.668457 | 1.973490 | 2.269539 | 0.002137 | 0.002254 | 0.002273 |
| p_square_cumul_dist.test | RUN | 0.883692 | 3.390092 | 3.179761 | 0.736065 | 0.901509 | 0.710108 |
| p_square_quantile.test | RUN | 0.767144 | 3.068677 | 2.669186 | 0.021723 | 0.024036 | 0.021055 |
| reference.test | RUN | 0.664144 | 1.918336 | 2.138103 | 0.002129 | 0.002424 | 0.002240 |
| rolling_count.test | RUN | 0.679227 | 2.195440 | 2.380767 | 0.001938 | 0.002317 | 0.002336 |
| rolling_sum.test | RUN | 0.686814 | 2.071540 | 2.380971 | 0.002352 | 0.002278 | 0.002307 |
| rolling_mean.test | RUN | 1.020727 | 4.037736 | 3.787732 | 0.002379 | 0.002450 | 0.002329 |
| rolling_variance.test | RUN | 1.073364 | 4.640656 | 4.337491 | 0.002322 | 0.002382 | 0.002330 |
| rolling_moment.test | RUN | 0.857702 | 2.642689 | 2.940728 | 0.002402 | 0.002366 | 0.002223 |
| skewness.test | RUN | 0.892177 | 2.755375 | 3.195262 | 0.003262 | 0.003970 | 0.003199 |
| sum.test | RUN | 0.625316 | 1.897737 | 2.067232 | 0.002397 | 0.002369 | 0.002112 |
| sum_kahan.test | RUN | 0.676820 | 1.951338 | 2.251779 | 0.011470 | 0.019069 | 0.011361 |
| tail.test | RUN | 0.736817 | 2.787008 | 2.495567 | 0.002324 | 0.002286 | 0.002090 |
| tail_mean.test | RUN | 1.020359 | 3.219744 | 3.693717 | 0.019216 | 0.021073 | 0.018618 |
| tail_quantile.test | RUN | 0.837205 | 2.655706 | 2.832760 | 0.021772 | 0.026755 | 0.020889 |
| variance.test | RUN | 0.776196 | 2.362368 | 2.761181 | 0.002268 | 0.002181 | 0.002237 |
| vector.test | RUN | 0.863428 | 2.910821 | 3.387842 | 0.002120 | 0.002406 | 0.002012 |
| weighted_covariance.test | RUN | 1.146901 | 4.532251 | 4.978084 | 0.002102 | 0.002192 | 0.002037 |
| weighted_extended_p_square.test | RUN | 0.795314 | 2.635645 | 2.510708 | 0.017487 | 0.021196 | 0.016709 |
| weighted_kurtosis.test | RUN | 0.916494 | 2.654725 | 3.222253 | 0.003147 | 0.004537 | 0.002864 |
| weighted_mean.test | RUN | 0.775060 | 2.352204 | 2.776435 | 0.002266 | 0.002146 | 0.001992 |
| weighted_median.test | RUN | 0.995525 | 3.238961 | 3.606736 | 0.977527 | 1.058498 | 0.974766 |
| weighted_moment.test | RUN | 0.624566 | 1.744827 | 2.051236 | 0.002276 | 0.002188 | 0.001946 |
| weighted_p_square_cumul_dist.test | RUN | 0.775245 | 2.643388 | 2.548857 | 0.104125 | 0.143552 | 0.096705 |
| weighted_p_square_quantile.test | RUN | 0.731843 | 2.661548 | 2.128541 | 0.022410 | 0.026382 | 0.021724 |
| weighted_skewness.test | RUN | 0.880199 | 2.554396 | 3.018102 | 0.003042 | 0.004355 | 0.003036 |
| weighted_sum.test | RUN | 0.530359 | 1.465641 | 1.600554 | 0.001897 | 0.002248 | 0.001936 |
| weighted_sum_kahan.test | RUN | 0.482050 | 1.519244 | 1.736822 | 0.006208 | 0.010748 | 0.006588 |
| weighted_variance.test | RUN | 0.937530 | 2.929496 | 3.455540 | 0.002389 | 0.002680 | 0.002314 |
| valarray.test | RUN | 0.895751 | 2.807721 | 3.229794 | 0.002174 | 0.002178 | 0.002040 |
| tail_variate_means.test | RUN | 1.161735 | 4.496449 | 4.592720 | 0.002349 | 0.002282 | 0.002169 |
| pot_quantile.test | RUN | 1.396420 | 4.979971 | 5.321446 | 0.009226 | 0.011026 | 0.008556 |
| weighted_pot_quantile.test | RUN | 1.393770 | 4.717296 | 5.462982 | 0.023974 | 0.026700 | 0.022292 |
| weighted_tail_mean.test | RUN | 1.214504 | 3.915855 | 4.571579 | 0.019216 | 0.021798 | 0.019466 |
| weighted_tail_quantile.test | RUN | 1.215797 | 3.419988 | 4.057343 | 0.015841 | 0.018356 | 0.015458 |
| weighted_tail_variate_means.test | RUN | 1.362126 | 4.225476 | 4.801043 | 0.001582 | 0.001501 | 0.001547 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.173× | 1.178×, 1.168× | 1.002× |
| clang | 0.988× | 0.989×, 0.988× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001935s | 0.001827s | 0.001959s | byte equality observed |
| covariance.test | 1 | 0.002008s | 0.001994s | 0.001808s | byte equality observed |
| droppable.test | 6 | 0.001702s | 0.001601s | 0.001660s | byte equality observed |
| error_of.test | 6 | 0.001650s | 0.001579s | 0.001552s | byte equality observed |
| extended_p_square.test | 5 | 0.002876s | 0.002984s | 0.002811s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006061s | 0.006597s | 0.005611s | byte equality observed |
| external_accumulator.test | 7 | 0.001621s | 0.001584s | 0.001511s | byte equality observed |
| external_weights.test | 8 | 0.001558s | 0.001508s | 0.001501s | byte equality observed |
| kurtosis.test | 5 | 0.002348s | 0.003111s | 0.002294s | byte equality observed |
| max.test | 9 | 0.001636s | 0.001596s | 0.001579s | byte equality observed |
| mean.test | 10 | 0.001651s | 0.001576s | 0.001577s | byte equality observed |
| median.test | 1 | 0.099278s | 0.126943s | 0.100669s | byte equality observed |
| min.test | 9 | 0.001623s | 0.001547s | 0.001568s | byte equality observed |
| moment.test | 8 | 0.001590s | 0.001538s | 0.001560s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.633341s | 0.805170s | 0.620964s | byte equality observed |
| p_square_quantile.test | 1 | 0.021737s | 0.023518s | 0.020724s | byte equality observed |
| pot_quantile.test | 3 | 0.008458s | 0.009574s | 0.008194s | byte equality observed |
| reference.test | 10 | 0.001599s | 0.001536s | 0.001549s | byte equality observed |
| rolling_count.test | 10 | 0.001621s | 0.001587s | 0.001590s | byte equality observed |
| rolling_mean.test | 10 | 0.001708s | 0.001628s | 0.001634s | byte equality observed |
| rolling_moment.test | 10 | 0.001687s | 0.001616s | 0.001626s | byte equality observed |
| rolling_sum.test | 10 | 0.001608s | 0.001576s | 0.001566s | byte equality observed |
| rolling_variance.test | 8 | 0.001711s | 0.001646s | 0.001654s | byte equality observed |
| skewness.test | 5 | 0.002321s | 0.003111s | 0.002395s | byte equality observed |
| sum.test | 9 | 0.001602s | 0.001536s | 0.001571s | byte equality observed |
| sum_kahan.test | 2 | 0.010639s | 0.017558s | 0.010378s | byte equality observed |
| tail.test | 10 | 0.001593s | 0.001548s | 0.001544s | byte equality observed |
| tail_mean.test | 2 | 0.017996s | 0.019130s | 0.018507s | byte equality observed |
| tail_quantile.test | 1 | 0.020730s | 0.022398s | 0.020179s | byte equality observed |
| tail_variate_means.test | 10 | 0.001590s | 0.001557s | 0.001601s | byte equality observed |
| valarray.test | 10 | 0.001553s | 0.001511s | 0.001526s | byte equality observed |
| variance.test | 9 | 0.001647s | 0.001593s | 0.001596s | byte equality observed |
| vector.test | 10 | 0.001551s | 0.001546s | 0.001495s | byte equality observed |
| weighted_covariance.test | 8 | 0.001552s | 0.001475s | 0.001480s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017760s | 0.019716s | 0.015380s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.002397s | 0.003571s | 0.002448s | byte equality observed |
| weighted_mean.test | 10 | 0.001538s | 0.001505s | 0.001501s | byte equality observed |
| weighted_median.test | 1 | 0.859765s | 0.932254s | 0.862630s | byte equality observed |
| weighted_moment.test | 8 | 0.001503s | 0.001475s | 0.001460s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.102066s | 0.130754s | 0.101932s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021843s | 0.027284s | 0.021842s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.022096s | 0.023721s | 0.021417s | byte equality observed |
| weighted_skewness.test | 5 | 0.002411s | 0.003649s | 0.002495s | byte equality observed |
| weighted_sum.test | 10 | 0.001500s | 0.001465s | 0.001423s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005873s | 0.009419s | 0.005751s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.018613s | 0.019893s | 0.018690s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.019577s | 0.022730s | 0.019125s | byte equality observed |
| weighted_tail_variate_means.test | 8 | 0.001570s | 0.001564s | 0.001520s | byte equality observed |
| weighted_variance.test | 7 | 0.001687s | 0.001850s | 0.001667s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
