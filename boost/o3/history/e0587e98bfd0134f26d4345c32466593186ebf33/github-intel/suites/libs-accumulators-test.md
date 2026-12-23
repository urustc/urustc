# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.562828 | 1.705757 | 1.862191 | 0.002266 | 0.002115 | 0.002297 |
| covariance.test | RUN | 1.086600 | 4.382665 | 4.786488 | 0.002165 | 0.002211 | 0.002160 |
| droppable.test | RUN | 0.693930 | 2.309072 | 2.598985 | 0.002376 | 0.002161 | 0.001895 |
| error_of.test | RUN | 0.751977 | 2.194270 | 2.720091 | 0.001892 | 0.001970 | 0.001866 |
| extended_p_square.test | RUN | 0.838345 | 2.902094 | 2.839072 | 0.003427 | 0.003928 | 0.003502 |
| extended_p_square_quantile.test | RUN | 1.051748 | 4.535734 | 4.141558 | 0.007135 | 0.007652 | 0.006452 |
| external_accumulator.test | RUN | 0.677259 | 2.133771 | 2.438964 | 0.002120 | 0.002022 | 0.001869 |
| external_weights.test | RUN | 0.588024 | 1.695962 | 2.007699 | 0.002097 | 0.002173 | 0.002014 |
| kurtosis.test | RUN | 0.885070 | 2.784118 | 3.293351 | 0.002965 | 0.003972 | 0.002997 |
| max.test | RUN | 0.562480 | 1.670077 | 1.849604 | 0.002333 | 0.001902 | 0.002049 |
| mean.test | RUN | 0.751683 | 2.320540 | 2.673961 | 0.002241 | 0.002124 | 0.002092 |
| median.test | RUN | 1.038818 | 4.676918 | 4.157778 | 0.113880 | 0.118118 | 0.101660 |
| min.test | RUN | 0.567453 | 1.696989 | 1.882859 | 0.001975 | 0.002239 | 0.002026 |
| moment.test | RUN | 0.630667 | 1.886059 | 2.171404 | 0.002071 | 0.002199 | 0.002123 |
| p_square_cumul_dist.test | RUN | 0.855350 | 3.331328 | 3.153039 | 0.807690 | 0.905633 | 0.706386 |
| p_square_quantile.test | RUN | 0.752080 | 2.960150 | 2.602000 | 0.021698 | 0.024078 | 0.021433 |
| reference.test | RUN | 0.632556 | 1.806112 | 2.103040 | 0.002075 | 0.002222 | 0.001886 |
| rolling_count.test | RUN | 0.645630 | 2.135824 | 2.301212 | 0.001857 | 0.002184 | 0.002124 |
| rolling_sum.test | RUN | 0.666247 | 2.044619 | 2.326077 | 0.002166 | 0.002306 | 0.002256 |
| rolling_mean.test | RUN | 0.916776 | 3.899861 | 3.736648 | 0.002321 | 0.002246 | 0.002264 |
| rolling_variance.test | RUN | 0.928283 | 4.464357 | 4.316784 | 0.002312 | 0.002372 | 0.002192 |
| rolling_moment.test | RUN | 0.809812 | 2.602298 | 2.853150 | 0.002145 | 0.002393 | 0.002336 |
| skewness.test | RUN | 0.842851 | 2.643175 | 3.154396 | 0.002742 | 0.003772 | 0.003086 |
| sum.test | RUN | 0.594238 | 1.814414 | 2.079335 | 0.002030 | 0.002296 | 0.002104 |
| sum_kahan.test | RUN | 0.629809 | 1.960099 | 2.148040 | 0.011117 | 0.018639 | 0.011181 |
| tail.test | RUN | 0.689987 | 2.668610 | 2.429953 | 0.001984 | 0.002121 | 0.002019 |
| tail_mean.test | RUN | 0.958382 | 3.153479 | 3.585190 | 0.019180 | 0.021143 | 0.019185 |
| tail_quantile.test | RUN | 0.802693 | 2.534680 | 2.739870 | 0.021164 | 0.023998 | 0.020887 |
| variance.test | RUN | 0.740113 | 2.319628 | 2.703635 | 0.002240 | 0.002308 | 0.002034 |
| vector.test | RUN | 0.829564 | 2.835910 | 3.335199 | 0.002041 | 0.002302 | 0.002126 |
| weighted_covariance.test | RUN | 1.106577 | 4.405072 | 4.959108 | 0.002111 | 0.002248 | 0.001941 |
| weighted_extended_p_square.test | RUN | 0.758353 | 2.583509 | 2.537518 | 0.018144 | 0.021180 | 0.016832 |
| weighted_kurtosis.test | RUN | 0.867843 | 2.586601 | 3.175240 | 0.002746 | 0.004518 | 0.002769 |
| weighted_mean.test | RUN | 0.731858 | 2.302223 | 2.718586 | 0.001942 | 0.002119 | 0.002002 |
| weighted_median.test | RUN | 0.955659 | 3.180318 | 3.567538 | 0.998048 | 1.043493 | 0.976226 |
| weighted_moment.test | RUN | 0.592595 | 1.691354 | 2.029001 | 0.002160 | 0.002266 | 0.002036 |
| weighted_p_square_cumul_dist.test | RUN | 0.740531 | 2.671054 | 2.276374 | 0.107446 | 0.118944 | 0.096115 |
| weighted_p_square_quantile.test | RUN | 0.702264 | 2.570942 | 2.311492 | 0.021145 | 0.026262 | 0.022616 |
| weighted_skewness.test | RUN | 0.814062 | 2.484666 | 2.960953 | 0.002538 | 0.004324 | 0.002910 |
| weighted_sum.test | RUN | 0.508259 | 1.382853 | 1.588837 | 0.001750 | 0.002242 | 0.001942 |
| weighted_sum_kahan.test | RUN | 0.463361 | 1.536476 | 1.727747 | 0.006579 | 0.010531 | 0.006473 |
| weighted_variance.test | RUN | 0.907635 | 2.910956 | 3.394306 | 0.002064 | 0.002503 | 0.002262 |
| valarray.test | RUN | 0.849547 | 2.727579 | 3.177325 | 0.002170 | 0.002251 | 0.002122 |
| tail_variate_means.test | RUN | 1.076615 | 4.419804 | 4.401677 | 0.002152 | 0.002279 | 0.002096 |
| pot_quantile.test | RUN | 1.321750 | 4.854703 | 5.310841 | 0.008745 | 0.010602 | 0.008842 |
| weighted_pot_quantile.test | RUN | 1.317574 | 4.569405 | 5.305811 | 0.022754 | 0.019971 | 0.021784 |
| weighted_tail_mean.test | RUN | 1.159930 | 3.781834 | 4.462156 | 0.019448 | 0.023354 | 0.019092 |
| weighted_tail_quantile.test | RUN | 1.142446 | 3.465861 | 3.926310 | 0.015264 | 0.017966 | 0.015456 |
| weighted_tail_variate_means.test | RUN | 1.249829 | 4.136826 | 4.604576 | 0.001436 | 0.001585 | 0.001440 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.130× | 1.126×, 1.134× | 1.001× |
| clang | 0.963× | 0.957×, 0.968× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001897s | 0.001901s | 0.001852s | byte equality observed |
| covariance.test | 1 | 0.001965s | 0.002048s | 0.001888s | byte equality observed |
| droppable.test | 1 | 0.001916s | 0.001801s | 0.001909s | byte equality observed |
| error_of.test | 1 | 0.001870s | 0.001825s | 0.001697s | byte equality observed |
| extended_p_square.test | 5 | 0.002891s | 0.002981s | 0.002739s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006309s | 0.006396s | 0.005840s | byte equality observed |
| external_accumulator.test | 9 | 0.001578s | 0.001553s | 0.001547s | byte equality observed |
| external_weights.test | 8 | 0.001529s | 0.001490s | 0.001496s | byte equality observed |
| kurtosis.test | 6 | 0.002280s | 0.003087s | 0.002305s | byte equality observed |
| max.test | 9 | 0.001574s | 0.001549s | 0.001557s | byte equality observed |
| mean.test | 8 | 0.001589s | 0.001566s | 0.001554s | byte equality observed |
| median.test | 1 | 0.107847s | 0.113794s | 0.104048s | byte equality observed |
| min.test | 9 | 0.001568s | 0.001529s | 0.001528s | byte equality observed |
| moment.test | 9 | 0.001558s | 0.001549s | 0.001538s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.674513s | 0.783443s | 0.622024s | byte equality observed |
| p_square_quantile.test | 1 | 0.022297s | 0.023783s | 0.020604s | byte equality observed |
| pot_quantile.test | 2 | 0.008241s | 0.009515s | 0.008245s | byte equality observed |
| reference.test | 10 | 0.001545s | 0.001524s | 0.001502s | byte equality observed |
| rolling_count.test | 10 | 0.001573s | 0.001532s | 0.001510s | byte equality observed |
| rolling_mean.test | 9 | 0.001637s | 0.001599s | 0.001603s | byte equality observed |
| rolling_moment.test | 10 | 0.001608s | 0.001582s | 0.001596s | byte equality observed |
| rolling_sum.test | 10 | 0.001591s | 0.001545s | 0.001530s | byte equality observed |
| rolling_variance.test | 10 | 0.001639s | 0.001601s | 0.001595s | byte equality observed |
| skewness.test | 6 | 0.002287s | 0.003049s | 0.002282s | byte equality observed |
| sum.test | 9 | 0.001557s | 0.001508s | 0.001490s | byte equality observed |
| sum_kahan.test | 2 | 0.010423s | 0.017647s | 0.010312s | byte equality observed |
| tail.test | 10 | 0.001532s | 0.001491s | 0.001450s | byte equality observed |
| tail_mean.test | 2 | 0.017810s | 0.018331s | 0.018904s | byte equality observed |
| tail_quantile.test | 1 | 0.020108s | 0.022961s | 0.021204s | byte equality observed |
| tail_variate_means.test | 10 | 0.001578s | 0.001520s | 0.001465s | byte equality observed |
| valarray.test | 9 | 0.001520s | 0.001487s | 0.001564s | byte equality observed |
| variance.test | 10 | 0.001586s | 0.001543s | 0.001523s | byte equality observed |
| vector.test | 10 | 0.001513s | 0.001468s | 0.001461s | byte equality observed |
| weighted_covariance.test | 10 | 0.001493s | 0.001456s | 0.001462s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017461s | 0.021091s | 0.016217s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.002290s | 0.003509s | 0.002398s | byte equality observed |
| weighted_mean.test | 10 | 0.001485s | 0.001452s | 0.001430s | byte equality observed |
| weighted_median.test | 1 | 0.870700s | 0.924198s | 0.862079s | byte equality observed |
| weighted_moment.test | 10 | 0.001469s | 0.001435s | 0.001423s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.108623s | 0.143539s | 0.103038s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021519s | 0.026714s | 0.021858s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021304s | 0.023381s | 0.021032s | byte equality observed |
| weighted_skewness.test | 5 | 0.002274s | 0.003579s | 0.002411s | byte equality observed |
| weighted_sum.test | 10 | 0.001455s | 0.001434s | 0.001429s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005740s | 0.009290s | 0.005733s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.018032s | 0.019165s | 0.018525s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.018396s | 0.021393s | 0.018995s | byte equality observed |
| weighted_tail_variate_means.test | 10 | 0.001495s | 0.001473s | 0.001476s | byte equality observed |
| weighted_variance.test | 10 | 0.001635s | 0.001791s | 0.001608s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
