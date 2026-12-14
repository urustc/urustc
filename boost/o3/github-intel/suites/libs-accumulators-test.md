# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.594490 | 1.767928 | 1.887938 | 0.002715 | 0.002326 | 0.002016 |
| covariance.test | RUN | 1.167134 | 4.634116 | 4.903929 | 0.002521 | 0.002498 | 0.002011 |
| droppable.test | RUN | 0.741286 | 2.403254 | 2.571133 | 0.002478 | 0.002355 | 0.002335 |
| error_of.test | RUN | 0.812526 | 2.321120 | 2.841195 | 0.002480 | 0.002408 | 0.002211 |
| extended_p_square.test | RUN | 0.880796 | 3.000957 | 2.963781 | 0.003630 | 0.003871 | 0.003518 |
| extended_p_square_quantile.test | RUN | 1.139711 | 4.762412 | 4.165075 | 0.007251 | 0.007802 | 0.006781 |
| external_accumulator.test | RUN | 0.729258 | 2.237124 | 2.477141 | 0.002389 | 0.002316 | 0.002261 |
| external_weights.test | RUN | 0.628920 | 1.760297 | 2.001522 | 0.002115 | 0.002416 | 0.001976 |
| kurtosis.test | RUN | 0.953583 | 2.897981 | 3.415546 | 0.003237 | 0.004285 | 0.003140 |
| max.test | RUN | 0.592649 | 1.713652 | 1.867111 | 0.002575 | 0.002358 | 0.002199 |
| mean.test | RUN | 0.797450 | 2.474594 | 2.814240 | 0.002439 | 0.002578 | 0.002310 |
| median.test | RUN | 1.105331 | 4.917548 | 4.235228 | 0.103496 | 0.120760 | 0.106441 |
| min.test | RUN | 0.594874 | 1.738472 | 1.871495 | 0.002233 | 0.002363 | 0.002365 |
| moment.test | RUN | 0.684714 | 1.948371 | 2.220648 | 0.002446 | 0.002468 | 0.002227 |
| p_square_cumul_dist.test | RUN | 0.894930 | 3.458619 | 3.153177 | 0.727537 | 0.899983 | 0.709567 |
| p_square_quantile.test | RUN | 0.799806 | 3.028346 | 2.699952 | 0.021310 | 0.024790 | 0.021554 |
| reference.test | RUN | 0.677606 | 1.941482 | 2.100141 | 0.002471 | 0.002490 | 0.001846 |
| rolling_count.test | RUN | 0.676930 | 2.043545 | 2.322109 | 0.001828 | 0.002414 | 0.001880 |
| rolling_sum.test | RUN | 0.673544 | 2.237577 | 2.336891 | 0.002538 | 0.002598 | 0.002246 |
| rolling_mean.test | RUN | 1.052409 | 4.029994 | 3.756085 | 0.002503 | 0.002750 | 0.002345 |
| rolling_variance.test | RUN | 1.182065 | 4.676769 | 4.317957 | 0.002351 | 0.002715 | 0.002139 |
| rolling_moment.test | RUN | 0.860436 | 2.693674 | 2.873389 | 0.002496 | 0.002491 | 0.002185 |
| skewness.test | RUN | 0.923624 | 2.778285 | 3.108372 | 0.003124 | 0.004154 | 0.002868 |
| sum.test | RUN | 0.627903 | 1.876343 | 2.089093 | 0.002499 | 0.002402 | 0.002013 |
| sum_kahan.test | RUN | 0.691368 | 2.017310 | 2.154192 | 0.012010 | 0.019531 | 0.011304 |
| tail.test | RUN | 0.731527 | 2.837322 | 2.426171 | 0.002204 | 0.002470 | 0.002170 |
| tail_mean.test | RUN | 1.054515 | 3.264092 | 3.613105 | 0.018914 | 0.022995 | 0.019308 |
| tail_quantile.test | RUN | 0.862458 | 2.682899 | 2.827409 | 0.021811 | 0.024235 | 0.020805 |
| variance.test | RUN | 0.804197 | 2.392651 | 2.746715 | 0.002350 | 0.002580 | 0.002319 |
| vector.test | RUN | 0.870826 | 2.962827 | 3.351574 | 0.002352 | 0.002383 | 0.002074 |
| weighted_covariance.test | RUN | 1.178010 | 4.643551 | 4.948339 | 0.002468 | 0.002489 | 0.001868 |
| weighted_extended_p_square.test | RUN | 0.808306 | 2.697234 | 2.530691 | 0.018077 | 0.021279 | 0.017412 |
| weighted_kurtosis.test | RUN | 0.932104 | 2.679143 | 3.169127 | 0.003113 | 0.004416 | 0.002856 |
| weighted_mean.test | RUN | 0.786785 | 2.397666 | 2.698323 | 0.002506 | 0.002201 | 0.001960 |
| weighted_median.test | RUN | 1.027732 | 3.280631 | 3.592675 | 0.979175 | 1.058010 | 0.980232 |
| weighted_moment.test | RUN | 0.638469 | 1.772907 | 2.036593 | 0.002353 | 0.002311 | 0.002002 |
| weighted_p_square_cumul_dist.test | RUN | 0.797957 | 2.641627 | 2.309628 | 0.099391 | 0.143125 | 0.097650 |
| weighted_p_square_quantile.test | RUN | 0.746318 | 2.698615 | 2.282976 | 0.021954 | 0.027381 | 0.022298 |
| weighted_skewness.test | RUN | 0.878210 | 2.634376 | 2.967620 | 0.002726 | 0.004504 | 0.002814 |
| weighted_sum.test | RUN | 0.461293 | 1.481770 | 1.606874 | 0.002717 | 0.002359 | 0.001940 |
| weighted_sum_kahan.test | RUN | 0.565398 | 1.606246 | 1.708153 | 0.006945 | 0.010916 | 0.006364 |
| weighted_variance.test | RUN | 1.004513 | 2.951748 | 3.400314 | 0.002342 | 0.002704 | 0.002201 |
| valarray.test | RUN | 0.909626 | 2.841583 | 3.139224 | 0.002176 | 0.002404 | 0.001897 |
| tail_variate_means.test | RUN | 1.167075 | 4.544809 | 4.416971 | 0.002637 | 0.002231 | 0.001932 |
| pot_quantile.test | RUN | 1.420915 | 5.024633 | 5.264140 | 0.009191 | 0.010629 | 0.008443 |
| weighted_pot_quantile.test | RUN | 1.413091 | 4.984713 | 5.255431 | 0.023773 | 0.026840 | 0.021351 |
| weighted_tail_mean.test | RUN | 1.239180 | 3.911645 | 4.442987 | 0.019714 | 0.022055 | 0.019223 |
| weighted_tail_quantile.test | RUN | 1.227925 | 3.462410 | 3.992599 | 0.016122 | 0.018294 | 0.015432 |
| weighted_tail_variate_means.test | RUN | 1.363395 | 4.116200 | 4.511661 | 0.001720 | 0.001681 | 0.001380 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.173× | 1.165×, 1.181× | 1.001× |
| clang | 0.998× | 0.998×, 0.998× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001972s | 0.001839s | 0.001932s | byte equality observed |
| covariance.test | 1 | 0.002017s | 0.001993s | 0.001961s | byte equality observed |
| droppable.test | 1 | 0.001878s | 0.001876s | 0.001905s | byte equality observed |
| error_of.test | 7 | 0.001589s | 0.001568s | 0.001539s | byte equality observed |
| extended_p_square.test | 5 | 0.002925s | 0.003014s | 0.002805s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006102s | 0.006726s | 0.005847s | byte equality observed |
| external_accumulator.test | 7 | 0.001594s | 0.001558s | 0.001548s | byte equality observed |
| external_weights.test | 9 | 0.001528s | 0.001509s | 0.001462s | byte equality observed |
| kurtosis.test | 6 | 0.002237s | 0.003087s | 0.002313s | byte equality observed |
| max.test | 6 | 0.001600s | 0.001588s | 0.001544s | byte equality observed |
| mean.test | 9 | 0.001628s | 0.001576s | 0.001570s | byte equality observed |
| median.test | 1 | 0.099164s | 0.124154s | 0.096588s | byte equality observed |
| min.test | 10 | 0.001592s | 0.001532s | 0.001532s | byte equality observed |
| moment.test | 9 | 0.001570s | 0.001569s | 0.001546s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.628134s | 0.788149s | 0.626788s | byte equality observed |
| p_square_quantile.test | 1 | 0.021746s | 0.023737s | 0.020876s | byte equality observed |
| pot_quantile.test | 2 | 0.008396s | 0.009551s | 0.008246s | byte equality observed |
| reference.test | 8 | 0.001561s | 0.001539s | 0.001515s | byte equality observed |
| rolling_count.test | 8 | 0.001607s | 0.001546s | 0.001541s | byte equality observed |
| rolling_mean.test | 10 | 0.001672s | 0.001619s | 0.001619s | byte equality observed |
| rolling_moment.test | 10 | 0.001653s | 0.001599s | 0.001595s | byte equality observed |
| rolling_sum.test | 10 | 0.001592s | 0.001534s | 0.001557s | byte equality observed |
| rolling_variance.test | 10 | 0.001699s | 0.001621s | 0.001609s | byte equality observed |
| skewness.test | 6 | 0.002298s | 0.003063s | 0.002322s | byte equality observed |
| sum.test | 10 | 0.001565s | 0.001529s | 0.001544s | byte equality observed |
| sum_kahan.test | 2 | 0.010317s | 0.017492s | 0.010395s | byte equality observed |
| tail.test | 8 | 0.001553s | 0.001510s | 0.001543s | byte equality observed |
| tail_mean.test | 2 | 0.017831s | 0.018254s | 0.018440s | byte equality observed |
| tail_quantile.test | 1 | 0.020541s | 0.023532s | 0.020337s | byte equality observed |
| tail_variate_means.test | 7 | 0.001574s | 0.001510s | 0.001554s | byte equality observed |
| valarray.test | 10 | 0.001550s | 0.001518s | 0.001482s | byte equality observed |
| variance.test | 10 | 0.001605s | 0.001552s | 0.001545s | byte equality observed |
| vector.test | 9 | 0.001534s | 0.001519s | 0.001506s | byte equality observed |
| weighted_covariance.test | 9 | 0.001539s | 0.001480s | 0.001477s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017345s | 0.020046s | 0.016022s | byte equality observed |
| weighted_kurtosis.test | 6 | 0.002325s | 0.003585s | 0.002377s | byte equality observed |
| weighted_mean.test | 10 | 0.001499s | 0.001470s | 0.001449s | byte equality observed |
| weighted_median.test | 1 | 0.857636s | 0.936127s | 0.868983s | byte equality observed |
| weighted_moment.test | 10 | 0.001475s | 0.001456s | 0.001429s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.103062s | 0.144055s | 0.100698s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021769s | 0.027008s | 0.021984s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021798s | 0.023733s | 0.021228s | byte equality observed |
| weighted_skewness.test | 5 | 0.002303s | 0.003653s | 0.002405s | byte equality observed |
| weighted_sum.test | 8 | 0.001473s | 0.001458s | 0.001435s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005776s | 0.009388s | 0.005777s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.018642s | 0.019703s | 0.018530s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.019063s | 0.021712s | 0.019216s | byte equality observed |
| weighted_tail_variate_means.test | 8 | 0.001532s | 0.001525s | 0.001462s | byte equality observed |
| weighted_variance.test | 8 | 0.001664s | 0.001799s | 0.001616s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
