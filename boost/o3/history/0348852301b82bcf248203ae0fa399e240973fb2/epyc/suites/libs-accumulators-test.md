# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.542934 | 1.587016 | 1.628596 | 0.003336 | 0.003186 | 0.002714 |
| covariance.test | RUN | 1.056314 | 4.146854 | 4.364921 | 0.003379 | 0.003315 | 0.003035 |
| droppable.test | RUN | 0.677201 | 2.224192 | 2.227279 | 0.003157 | 0.003167 | 0.003037 |
| error_of.test | RUN | 0.761193 | 2.075796 | 2.421598 | 0.002879 | 0.002985 | 0.002685 |
| extended_p_square.test | RUN | 0.806334 | 2.683800 | 2.504526 | 0.004398 | 0.004392 | 0.003956 |
| extended_p_square_quantile.test | RUN | 1.030647 | 4.184624 | 3.683444 | 0.006849 | 0.007840 | 0.006316 |
| external_accumulator.test | RUN | 0.683802 | 2.057108 | 2.210090 | 0.003071 | 0.002481 | 0.003219 |
| external_weights.test | RUN | 0.599324 | 1.571340 | 1.806702 | 0.002893 | 0.003031 | 0.002643 |
| kurtosis.test | RUN | 0.891207 | 2.696968 | 2.894665 | 0.004120 | 0.004603 | 0.003582 |
| max.test | RUN | 0.577464 | 1.596859 | 1.619599 | 0.002903 | 0.003132 | 0.003079 |
| mean.test | RUN | 0.731262 | 2.351192 | 2.409923 | 0.003075 | 0.003238 | 0.002989 |
| median.test | RUN | 1.020211 | 4.670040 | 3.747371 | 0.092280 | 0.102537 | 0.085387 |
| min.test | RUN | 0.557665 | 1.573099 | 1.626425 | 0.003029 | 0.003407 | 0.002964 |
| moment.test | RUN | 0.652288 | 1.911608 | 1.956907 | 0.003120 | 0.003212 | 0.002931 |
| p_square_cumul_dist.test | RUN | 0.844481 | 3.181191 | 2.735527 | 0.750262 | 0.766572 | 0.643499 |
| p_square_quantile.test | RUN | 0.747186 | 2.880571 | 2.376290 | 0.019207 | 0.021137 | 0.019557 |
| reference.test | RUN | 0.642959 | 1.849325 | 1.973535 | 0.002957 | 0.003218 | 0.003065 |
| rolling_count.test | RUN | 0.631825 | 2.131991 | 1.938287 | 0.002885 | 0.003210 | 0.002989 |
| rolling_sum.test | RUN | 0.648236 | 2.112900 | 2.076267 | 0.003157 | 0.003293 | 0.003145 |
| rolling_mean.test | RUN | 0.876635 | 3.809734 | 3.354210 | 0.003336 | 0.003306 | 0.003276 |
| rolling_variance.test | RUN | 0.952014 | 4.433220 | 3.857885 | 0.003280 | 0.003315 | 0.003392 |
| rolling_moment.test | RUN | 0.782095 | 2.562827 | 2.475163 | 0.003349 | 0.003358 | 0.003251 |
| skewness.test | RUN | 0.825460 | 2.602677 | 2.804159 | 0.004147 | 0.004824 | 0.003762 |
| sum.test | RUN | 0.570693 | 1.838372 | 1.774145 | 0.002855 | 0.003188 | 0.002928 |
| sum_kahan.test | RUN | 0.623925 | 1.941319 | 1.872213 | 0.012014 | 0.021135 | 0.010786 |
| tail.test | RUN | 0.693490 | 2.582411 | 2.175154 | 0.003050 | 0.003117 | 0.003137 |
| tail_mean.test | RUN | 0.962556 | 3.101531 | 3.240532 | 0.017039 | 0.025601 | 0.019423 |
| tail_quantile.test | RUN | 0.800856 | 2.546108 | 2.462503 | 0.020154 | 0.023875 | 0.020425 |
| variance.test | RUN | 0.776462 | 2.278288 | 2.412823 | 0.002728 | 0.003232 | 0.002994 |
| vector.test | RUN | 0.829930 | 2.852534 | 3.035148 | 0.002990 | 0.003066 | 0.002817 |
| weighted_covariance.test | RUN | 1.110807 | 4.397605 | 4.502026 | 0.002708 | 0.002928 | 0.002440 |
| weighted_extended_p_square.test | RUN | 0.749806 | 2.510610 | 2.287144 | 0.017720 | 0.019563 | 0.015704 |
| weighted_kurtosis.test | RUN | 0.874205 | 2.501305 | 2.816041 | 0.004285 | 0.004890 | 0.003691 |
| weighted_mean.test | RUN | 0.748683 | 2.236478 | 2.443264 | 0.002719 | 0.003006 | 0.002740 |
| weighted_median.test | RUN | 0.936531 | 2.986380 | 3.165290 | 0.876637 | 0.947840 | 0.859134 |
| weighted_moment.test | RUN | 0.600539 | 1.653311 | 1.792913 | 0.002813 | 0.003049 | 0.002822 |
| weighted_p_square_cumul_dist.test | RUN | 0.713812 | 2.407183 | 2.166817 | 0.089325 | 0.128444 | 0.084018 |
| weighted_p_square_quantile.test | RUN | 0.696064 | 2.371607 | 1.929128 | 0.023632 | 0.025725 | 0.019410 |
| weighted_skewness.test | RUN | 0.820450 | 2.302113 | 2.586693 | 0.003891 | 0.004930 | 0.003298 |
| weighted_sum.test | RUN | 0.458763 | 1.337227 | 1.389908 | 0.002515 | 0.002918 | 0.002737 |
| weighted_sum_kahan.test | RUN | 0.553719 | 1.464559 | 1.516226 | 0.006837 | 0.011935 | 0.007117 |
| weighted_variance.test | RUN | 0.865033 | 2.673549 | 3.032806 | 0.003109 | 0.003358 | 0.002937 |
| valarray.test | RUN | 0.819672 | 2.532229 | 2.874083 | 0.003133 | 0.003033 | 0.002878 |
| tail_variate_means.test | RUN | 1.070799 | 4.114072 | 3.943532 | 0.003026 | 0.003245 | 0.002836 |
| pot_quantile.test | RUN | 1.303425 | 4.578537 | 4.679169 | 0.010963 | 0.011078 | 0.008542 |
| weighted_pot_quantile.test | RUN | 1.302347 | 4.509818 | 4.737125 | 0.022110 | 0.024802 | 0.020860 |
| weighted_tail_mean.test | RUN | 1.169459 | 3.555266 | 3.886044 | 0.018091 | 0.022339 | 0.019568 |
| weighted_tail_quantile.test | RUN | 1.157262 | 3.026832 | 3.646035 | 0.016137 | 0.018537 | 0.015629 |
| weighted_tail_variate_means.test | RUN | 1.275604 | 4.004135 | 4.256758 | 0.002117 | 0.002292 | 0.002122 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.086× | 1.081×, 1.092× | 1.010× |
| clang | 0.947× | 0.940×, 0.953× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002418s | 0.002349s | 0.002589s | byte equality observed |
| covariance.test | 1 | 0.002412s | 0.002350s | 0.002557s | byte equality observed |
| droppable.test | 1 | 0.002514s | 0.002227s | 0.002450s | byte equality observed |
| error_of.test | 1 | 0.002364s | 0.002202s | 0.002396s | byte equality observed |
| extended_p_square.test | 5 | 0.003069s | 0.003340s | 0.003276s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.005764s | 0.006469s | 0.005780s | byte equality observed |
| external_accumulator.test | 7 | 0.002050s | 0.002030s | 0.002073s | byte equality observed |
| external_weights.test | 8 | 0.001899s | 0.001797s | 0.001938s | byte equality observed |
| kurtosis.test | 6 | 0.003131s | 0.003379s | 0.002722s | byte equality observed |
| max.test | 9 | 0.001943s | 0.001922s | 0.002010s | byte equality observed |
| mean.test | 7 | 0.002012s | 0.001956s | 0.002023s | byte equality observed |
| median.test | 1 | 0.092665s | 0.097162s | 0.089469s | byte equality observed |
| min.test | 5 | 0.001990s | 0.001945s | 0.002055s | byte equality observed |
| moment.test | 5 | 0.001988s | 0.001945s | 0.002039s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.695737s | 0.739009s | 0.626764s | byte equality observed |
| p_square_quantile.test | 1 | 0.020082s | 0.021656s | 0.020521s | byte equality observed |
| pot_quantile.test | 2 | 0.010217s | 0.010041s | 0.008729s | byte equality observed |
| reference.test | 2 | 0.002264s | 0.002212s | 0.002532s | byte equality observed |
| rolling_count.test | 8 | 0.002050s | 0.001985s | 0.002191s | byte equality observed |
| rolling_mean.test | 9 | 0.002118s | 0.002045s | 0.002203s | byte equality observed |
| rolling_moment.test | 9 | 0.002108s | 0.002012s | 0.002125s | byte equality observed |
| rolling_sum.test | 6 | 0.002024s | 0.001925s | 0.001968s | byte equality observed |
| rolling_variance.test | 6 | 0.002099s | 0.002061s | 0.002059s | byte equality observed |
| skewness.test | 6 | 0.003141s | 0.003423s | 0.002969s | byte equality observed |
| sum.test | 8 | 0.001959s | 0.001938s | 0.002093s | byte equality observed |
| sum_kahan.test | 1 | 0.011626s | 0.020058s | 0.010333s | byte equality observed |
| tail.test | 9 | 0.002075s | 0.001931s | 0.002218s | byte equality observed |
| tail_mean.test | 2 | 0.017304s | 0.019409s | 0.018449s | byte equality observed |
| tail_quantile.test | 1 | 0.020395s | 0.023408s | 0.020526s | byte equality observed |
| tail_variate_means.test | 9 | 0.001951s | 0.001859s | 0.002093s | byte equality observed |
| valarray.test | 10 | 0.001929s | 0.001839s | 0.002065s | byte equality observed |
| variance.test | 9 | 0.002065s | 0.001935s | 0.002112s | byte equality observed |
| vector.test | 8 | 0.001938s | 0.001851s | 0.001928s | byte equality observed |
| weighted_covariance.test | 10 | 0.001915s | 0.001883s | 0.001917s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017593s | 0.017914s | 0.015652s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.003132s | 0.003897s | 0.002726s | byte equality observed |
| weighted_mean.test | 10 | 0.001952s | 0.001832s | 0.001878s | byte equality observed |
| weighted_median.test | 1 | 0.846005s | 0.876590s | 0.839875s | byte equality observed |
| weighted_moment.test | 8 | 0.001924s | 0.001810s | 0.001968s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.091990s | 0.130258s | 0.093060s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.023886s | 0.025526s | 0.021070s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.023136s | 0.023040s | 0.021455s | byte equality observed |
| weighted_skewness.test | 5 | 0.003658s | 0.004249s | 0.003275s | byte equality observed |
| weighted_sum.test | 9 | 0.002101s | 0.001945s | 0.002124s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.006660s | 0.011358s | 0.006214s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.018283s | 0.019938s | 0.019024s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.019796s | 0.021649s | 0.019768s | byte equality observed |
| weighted_tail_variate_means.test | 8 | 0.002127s | 0.002034s | 0.002157s | byte equality observed |
| weighted_variance.test | 8 | 0.002201s | 0.002202s | 0.002159s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
