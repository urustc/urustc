# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.560179 | 1.718707 | 1.873425 | 0.002280 | 0.002288 | 0.001988 |
| covariance.test | RUN | 1.108950 | 4.463282 | 4.835284 | 0.002255 | 0.002184 | 0.002208 |
| droppable.test | RUN | 0.707819 | 2.337350 | 2.597434 | 0.002214 | 0.002056 | 0.001888 |
| error_of.test | RUN | 0.764905 | 2.236623 | 2.753323 | 0.001951 | 0.002013 | 0.001949 |
| extended_p_square.test | RUN | 0.849219 | 2.864221 | 2.877042 | 0.003565 | 0.003710 | 0.003384 |
| extended_p_square_quantile.test | RUN | 1.071358 | 4.564042 | 4.118087 | 0.007272 | 0.007524 | 0.006745 |
| external_accumulator.test | RUN | 0.688482 | 2.207233 | 2.527879 | 0.002118 | 0.002290 | 0.002188 |
| external_weights.test | RUN | 0.597771 | 1.592135 | 1.962743 | 0.001926 | 0.002054 | 0.001899 |
| kurtosis.test | RUN | 0.894920 | 2.802732 | 3.376592 | 0.002996 | 0.003843 | 0.002993 |
| max.test | RUN | 0.571617 | 1.646692 | 1.876447 | 0.002294 | 0.002142 | 0.001996 |
| mean.test | RUN | 0.762105 | 2.354088 | 2.721907 | 0.002093 | 0.002240 | 0.002174 |
| median.test | RUN | 1.061354 | 4.777857 | 4.184221 | 0.111770 | 0.120176 | 0.105741 |
| min.test | RUN | 0.576770 | 1.704718 | 1.856260 | 0.001859 | 0.002145 | 0.001939 |
| moment.test | RUN | 0.644675 | 1.915819 | 2.224901 | 0.002056 | 0.002201 | 0.001976 |
| p_square_cumul_dist.test | RUN | 0.859117 | 3.352486 | 3.165895 | 0.808271 | 0.909538 | 0.716518 |
| p_square_quantile.test | RUN | 0.754880 | 3.006048 | 2.634336 | 0.022512 | 0.024283 | 0.021676 |
| reference.test | RUN | 0.642090 | 1.850263 | 2.101983 | 0.002213 | 0.002346 | 0.001783 |
| rolling_count.test | RUN | 0.682626 | 1.997910 | 2.326689 | 0.002054 | 0.002255 | 0.002060 |
| rolling_sum.test | RUN | 0.621797 | 2.191884 | 2.333414 | 0.002294 | 0.002358 | 0.002143 |
| rolling_mean.test | RUN | 0.937649 | 3.939662 | 3.683094 | 0.002513 | 0.002407 | 0.002151 |
| rolling_variance.test | RUN | 1.036148 | 4.527773 | 4.239373 | 0.002131 | 0.002329 | 0.002366 |
| rolling_moment.test | RUN | 0.807637 | 2.650613 | 2.864605 | 0.002268 | 0.002162 | 0.002182 |
| skewness.test | RUN | 0.870706 | 2.705979 | 3.156397 | 0.003100 | 0.003925 | 0.003034 |
| sum.test | RUN | 0.608616 | 1.857548 | 2.010892 | 0.002126 | 0.002296 | 0.002094 |
| sum_kahan.test | RUN | 0.650396 | 1.972454 | 2.147956 | 0.011103 | 0.018400 | 0.011258 |
| tail.test | RUN | 0.708781 | 2.754125 | 2.458698 | 0.002150 | 0.002294 | 0.001951 |
| tail_mean.test | RUN | 0.980648 | 3.162999 | 3.601402 | 0.019218 | 0.020689 | 0.019437 |
| tail_quantile.test | RUN | 0.824745 | 2.603173 | 2.781935 | 0.021424 | 0.025559 | 0.020303 |
| variance.test | RUN | 0.755053 | 2.374767 | 2.689890 | 0.002100 | 0.002302 | 0.002057 |
| vector.test | RUN | 0.834157 | 2.882112 | 3.323133 | 0.002032 | 0.002214 | 0.002032 |
| weighted_covariance.test | RUN | 1.124140 | 4.549803 | 5.003624 | 0.002212 | 0.001881 | 0.001889 |
| weighted_extended_p_square.test | RUN | 0.768344 | 2.668846 | 2.462255 | 0.018524 | 0.021997 | 0.016892 |
| weighted_kurtosis.test | RUN | 0.883921 | 2.662729 | 3.097922 | 0.002803 | 0.004507 | 0.002799 |
| weighted_mean.test | RUN | 0.740613 | 2.354416 | 2.647893 | 0.002040 | 0.001877 | 0.001916 |
| weighted_median.test | RUN | 0.971875 | 3.202597 | 3.456373 | 1.003570 | 1.048363 | 0.981713 |
| weighted_moment.test | RUN | 0.597943 | 1.744210 | 2.044998 | 0.002073 | 0.002187 | 0.001952 |
| weighted_p_square_cumul_dist.test | RUN | 0.757387 | 2.540807 | 2.502512 | 0.106140 | 0.131497 | 0.096538 |
| weighted_p_square_quantile.test | RUN | 0.696897 | 2.602987 | 2.298290 | 0.023328 | 0.027277 | 0.022551 |
| weighted_skewness.test | RUN | 0.747630 | 2.523496 | 2.713555 | 0.002577 | 0.004332 | 0.003029 |
| weighted_sum.test | RUN | 0.485833 | 1.488063 | 1.624901 | 0.002053 | 0.002235 | 0.001939 |
| weighted_sum_kahan.test | RUN | 0.559504 | 1.537402 | 1.716494 | 0.006474 | 0.010578 | 0.006677 |
| weighted_variance.test | RUN | 0.920938 | 2.888474 | 3.425024 | 0.002254 | 0.002430 | 0.002214 |
| valarray.test | RUN | 0.813840 | 2.713040 | 3.186329 | 0.002066 | 0.002194 | 0.001978 |
| tail_variate_means.test | RUN | 1.120041 | 4.442970 | 4.419732 | 0.001931 | 0.002054 | 0.001956 |
| pot_quantile.test | RUN | 1.356922 | 4.867809 | 5.282227 | 0.009463 | 0.011244 | 0.008879 |
| weighted_pot_quantile.test | RUN | 1.347047 | 4.629985 | 5.275949 | 0.022527 | 0.018825 | 0.022823 |
| weighted_tail_mean.test | RUN | 1.174678 | 3.801730 | 4.398568 | 0.019398 | 0.022698 | 0.015555 |
| weighted_tail_quantile.test | RUN | 1.134651 | 3.256326 | 4.049576 | 0.015369 | 0.018158 | 0.015454 |
| weighted_tail_variate_means.test | RUN | 1.236497 | 4.150451 | 4.508693 | 0.001456 | 0.001608 | 0.001725 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.122× | 1.121×, 1.122× | 0.987× |
| clang | 0.957× | 0.953×, 0.960× | 0.988× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001815s | 0.001775s | 0.001677s | byte equality observed |
| covariance.test | 1 | 0.002064s | 0.001976s | 0.001814s | byte equality observed |
| droppable.test | 4 | 0.001690s | 0.001624s | 0.001634s | byte equality observed |
| error_of.test | 1 | 0.001659s | 0.001804s | 0.001836s | byte equality observed |
| extended_p_square.test | 5 | 0.002872s | 0.003000s | 0.002783s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006302s | 0.006662s | 0.005766s | byte equality observed |
| external_accumulator.test | 7 | 0.001612s | 0.001575s | 0.001544s | byte equality observed |
| external_weights.test | 7 | 0.001507s | 0.001543s | 0.001495s | byte equality observed |
| kurtosis.test | 5 | 0.002323s | 0.003123s | 0.002304s | byte equality observed |
| max.test | 7 | 0.001586s | 0.001565s | 0.001557s | byte equality observed |
| mean.test | 8 | 0.001636s | 0.001574s | 0.001556s | byte equality observed |
| median.test | 1 | 0.110999s | 0.114459s | 0.096877s | byte equality observed |
| min.test | 9 | 0.001561s | 0.001550s | 0.001530s | byte equality observed |
| moment.test | 9 | 0.001602s | 0.001553s | 0.001511s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.673029s | 0.786848s | 0.622967s | byte equality observed |
| p_square_quantile.test | 1 | 0.022544s | 0.024056s | 0.020783s | byte equality observed |
| pot_quantile.test | 2 | 0.008246s | 0.009510s | 0.008255s | byte equality observed |
| reference.test | 10 | 0.001552s | 0.001520s | 0.001531s | byte equality observed |
| rolling_count.test | 5 | 0.001608s | 0.001576s | 0.001523s | byte equality observed |
| rolling_mean.test | 8 | 0.001671s | 0.001633s | 0.001623s | byte equality observed |
| rolling_moment.test | 10 | 0.001629s | 0.001602s | 0.001580s | byte equality observed |
| rolling_sum.test | 8 | 0.001606s | 0.001580s | 0.001561s | byte equality observed |
| rolling_variance.test | 4 | 0.001671s | 0.001656s | 0.001649s | byte equality observed |
| skewness.test | 6 | 0.002282s | 0.003099s | 0.002295s | byte equality observed |
| sum.test | 5 | 0.001567s | 0.001538s | 0.001537s | byte equality observed |
| sum_kahan.test | 2 | 0.010496s | 0.017497s | 0.010082s | byte equality observed |
| tail.test | 9 | 0.001568s | 0.001515s | 0.001582s | byte equality observed |
| tail_mean.test | 2 | 0.017889s | 0.018263s | 0.018246s | byte equality observed |
| tail_quantile.test | 1 | 0.020223s | 0.024004s | 0.019602s | byte equality observed |
| tail_variate_means.test | 10 | 0.001598s | 0.001501s | 0.001532s | byte equality observed |
| valarray.test | 10 | 0.001539s | 0.001501s | 0.001479s | byte equality observed |
| variance.test | 10 | 0.001584s | 0.001551s | 0.001544s | byte equality observed |
| vector.test | 10 | 0.001516s | 0.001493s | 0.001495s | byte equality observed |
| weighted_covariance.test | 9 | 0.001526s | 0.001474s | 0.001478s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017977s | 0.020045s | 0.017043s | byte equality observed |
| weighted_kurtosis.test | 6 | 0.002375s | 0.003567s | 0.002364s | byte equality observed |
| weighted_mean.test | 10 | 0.001471s | 0.001476s | 0.001437s | byte equality observed |
| weighted_median.test | 1 | 0.875601s | 0.931110s | 0.863643s | byte equality observed |
| weighted_moment.test | 10 | 0.001482s | 0.001435s | 0.001440s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.108283s | 0.143805s | 0.101292s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021595s | 0.026918s | 0.021772s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021095s | 0.023391s | 0.020840s | byte equality observed |
| weighted_skewness.test | 6 | 0.002239s | 0.003557s | 0.002345s | byte equality observed |
| weighted_sum.test | 10 | 0.001449s | 0.001415s | 0.001411s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005796s | 0.009329s | 0.005719s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.017842s | 0.019446s | 0.018342s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.018685s | 0.021212s | 0.019005s | byte equality observed |
| weighted_tail_variate_means.test | 6 | 0.001502s | 0.001466s | 0.001478s | byte equality observed |
| weighted_variance.test | 8 | 0.001626s | 0.001788s | 0.001592s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
