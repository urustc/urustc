# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.986907 | 2.730868 | 3.460031 | 0.004431 | 0.003770 | 0.004110 |
| covariance.test | RUN | 1.912788 | 6.829343 | 8.689863 | 0.004377 | 0.004248 | 0.003336 |
| droppable.test | RUN | 1.214587 | 3.617070 | 4.632036 | 0.003887 | 0.004363 | 0.004287 |
| error_of.test | RUN | 1.311022 | 3.569705 | 4.930782 | 0.003890 | 0.004054 | 0.003779 |
| extended_p_square.test | RUN | 1.415504 | 4.499219 | 5.137653 | 0.005884 | 0.006228 | 0.005780 |
| extended_p_square_quantile.test | RUN | 1.734685 | 6.775932 | 7.265766 | 0.011744 | 0.011768 | 0.010425 |
| external_accumulator.test | RUN | 1.170420 | 3.543135 | 4.472647 | 0.004166 | 0.003813 | 0.003923 |
| external_weights.test | RUN | 1.003476 | 2.793319 | 3.536596 | 0.003708 | 0.003758 | 0.003735 |
| kurtosis.test | RUN | 1.575946 | 4.343076 | 5.845417 | 0.006245 | 0.006432 | 0.005512 |
| max.test | RUN | 0.953832 | 2.597121 | 3.421108 | 0.004236 | 0.004031 | 0.003806 |
| mean.test | RUN | 1.313929 | 3.677616 | 4.880883 | 0.003983 | 0.003793 | 0.003895 |
| median.test | RUN | 1.764129 | 7.047288 | 7.290626 | 0.170882 | 0.167701 | 0.151078 |
| min.test | RUN | 0.991661 | 2.514091 | 3.290944 | 0.003516 | 0.004312 | 0.003680 |
| moment.test | RUN | 1.142050 | 3.163635 | 3.988479 | 0.004077 | 0.004118 | 0.003593 |
| p_square_cumul_dist.test | RUN | 1.469498 | 5.023195 | 5.365051 | 1.178757 | 1.283628 | 1.071106 |
| p_square_quantile.test | RUN | 1.321722 | 4.660399 | 4.795926 | 0.037667 | 0.038348 | 0.033304 |
| reference.test | RUN | 1.159281 | 3.036890 | 3.920376 | 0.003749 | 0.004129 | 0.004124 |
| rolling_count.test | RUN | 1.094915 | 3.191408 | 4.060504 | 0.004090 | 0.004260 | 0.004058 |
| rolling_sum.test | RUN | 1.020494 | 3.434224 | 3.740302 | 0.003970 | 0.004202 | 0.003779 |
| rolling_mean.test | RUN | 1.523316 | 5.877883 | 6.619977 | 0.003550 | 0.003882 | 0.003799 |
| rolling_variance.test | RUN | 1.654532 | 6.757871 | 7.437401 | 0.003799 | 0.003967 | 0.004186 |
| rolling_moment.test | RUN | 1.343398 | 4.094327 | 4.947884 | 0.004289 | 0.004463 | 0.003752 |
| skewness.test | RUN | 1.522712 | 4.177319 | 5.651250 | 0.005715 | 0.006393 | 0.005685 |
| sum.test | RUN | 1.060592 | 2.880997 | 3.775331 | 0.004004 | 0.004154 | 0.003741 |
| sum_kahan.test | RUN | 1.124743 | 3.010058 | 3.769055 | 0.019420 | 0.031458 | 0.019710 |
| tail.test | RUN | 1.207187 | 4.298690 | 4.331705 | 0.003776 | 0.004163 | 0.003853 |
| tail_mean.test | RUN | 1.658517 | 5.012638 | 6.501729 | 0.026725 | 0.040258 | 0.028635 |
| tail_quantile.test | RUN | 1.376331 | 4.028272 | 5.047923 | 0.031853 | 0.043978 | 0.030233 |
| variance.test | RUN | 1.332695 | 3.753999 | 4.843704 | 0.003742 | 0.003905 | 0.003984 |
| vector.test | RUN | 1.429373 | 4.468651 | 5.743481 | 0.003683 | 0.003764 | 0.003370 |
| weighted_covariance.test | RUN | 1.875011 | 6.786524 | 9.065467 | 0.003403 | 0.003729 | 0.003840 |
| weighted_extended_p_square.test | RUN | 1.272141 | 4.092450 | 4.728126 | 0.034222 | 0.032519 | 0.026726 |
| weighted_kurtosis.test | RUN | 1.527720 | 4.183366 | 5.623293 | 0.005347 | 0.006358 | 0.005215 |
| weighted_mean.test | RUN | 1.297110 | 3.671686 | 4.925875 | 0.003547 | 0.003591 | 0.003945 |
| weighted_median.test | RUN | 1.633607 | 4.835924 | 6.376618 | 1.288279 | 1.452003 | 1.288089 |
| weighted_moment.test | RUN | 1.013446 | 2.688635 | 3.782189 | 0.003859 | 0.003954 | 0.003916 |
| weighted_p_square_cumul_dist.test | RUN | 1.249554 | 4.141852 | 4.453885 | 0.162034 | 0.164146 | 0.137107 |
| weighted_p_square_quantile.test | RUN | 1.232238 | 4.099355 | 4.160274 | 0.034127 | 0.041007 | 0.035955 |
| weighted_skewness.test | RUN | 1.403345 | 3.680913 | 5.379366 | 0.004904 | 0.006388 | 0.005278 |
| weighted_sum.test | RUN | 0.755258 | 2.248317 | 3.001875 | 0.003381 | 0.003348 | 0.003460 |
| weighted_sum_kahan.test | RUN | 0.950105 | 2.438485 | 3.253234 | 0.011352 | 0.017073 | 0.011300 |
| weighted_variance.test | RUN | 1.596082 | 4.520750 | 6.224566 | 0.004249 | 0.003997 | 0.004103 |
| valarray.test | RUN | 1.421979 | 4.237829 | 5.792413 | 0.003698 | 0.003677 | 0.003797 |
| tail_variate_means.test | RUN | 1.921484 | 6.600375 | 7.895285 | 0.003650 | 0.003847 | 0.003453 |
| pot_quantile.test | RUN | 2.275215 | 7.374284 | 9.783021 | 0.014991 | 0.015392 | 0.014029 |
| weighted_pot_quantile.test | RUN | 2.287479 | 6.771685 | 9.695939 | 0.022832 | 0.027401 | 0.034186 |
| weighted_tail_mean.test | RUN | 1.975313 | 5.721400 | 8.212226 | 0.026166 | 0.033391 | 0.028790 |
| weighted_tail_quantile.test | RUN | 1.947518 | 4.964804 | 7.353641 | 0.022301 | 0.028323 | 0.022683 |
| weighted_tail_variate_means.test | RUN | 2.130371 | 6.118143 | 7.971479 | 0.002647 | 0.002630 | 0.002615 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.135× | 1.139×, 1.132× | 0.990× |
| clang | 0.956× | 0.954×, 0.959× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002954s | 0.003030s | 0.002832s | byte equality observed |
| covariance.test | 1 | 0.002989s | 0.002865s | 0.003057s | byte equality observed |
| droppable.test | 1 | 0.003030s | 0.003008s | 0.002975s | byte equality observed |
| error_of.test | 1 | 0.002923s | 0.002684s | 0.002816s | byte equality observed |
| extended_p_square.test | 4 | 0.004694s | 0.004712s | 0.004446s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.010427s | 0.010338s | 0.008758s | byte equality observed |
| external_accumulator.test | 5 | 0.002707s | 0.002677s | 0.002714s | byte equality observed |
| external_weights.test | 4 | 0.002550s | 0.002511s | 0.002451s | byte equality observed |
| kurtosis.test | 4 | 0.004086s | 0.004752s | 0.004127s | byte equality observed |
| max.test | 4 | 0.002732s | 0.002657s | 0.002681s | byte equality observed |
| mean.test | 4 | 0.002753s | 0.002644s | 0.002681s | byte equality observed |
| median.test | 1 | 0.165657s | 0.167203s | 0.140513s | byte equality observed |
| min.test | 5 | 0.002653s | 0.002561s | 0.002627s | byte equality observed |
| moment.test | 4 | 0.002595s | 0.002604s | 0.002646s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.971227s | 1.136032s | 0.902803s | byte equality observed |
| p_square_quantile.test | 1 | 0.035244s | 0.034954s | 0.031212s | byte equality observed |
| pot_quantile.test | 2 | 0.012592s | 0.013544s | 0.012156s | byte equality observed |
| reference.test | 6 | 0.002658s | 0.002667s | 0.002643s | byte equality observed |
| rolling_count.test | 6 | 0.002623s | 0.002654s | 0.002599s | byte equality observed |
| rolling_mean.test | 6 | 0.002756s | 0.002754s | 0.002649s | byte equality observed |
| rolling_moment.test | 7 | 0.002730s | 0.002706s | 0.002649s | byte equality observed |
| rolling_sum.test | 6 | 0.002622s | 0.002591s | 0.002567s | byte equality observed |
| rolling_variance.test | 6 | 0.002724s | 0.002703s | 0.002677s | byte equality observed |
| skewness.test | 4 | 0.003955s | 0.004706s | 0.004054s | byte equality observed |
| sum.test | 5 | 0.002605s | 0.002598s | 0.002525s | byte equality observed |
| sum_kahan.test | 1 | 0.018188s | 0.029584s | 0.018557s | byte equality observed |
| tail.test | 6 | 0.002617s | 0.002555s | 0.002468s | byte equality observed |
| tail_mean.test | 1 | 0.025575s | 0.033480s | 0.025078s | byte equality observed |
| tail_quantile.test | 1 | 0.029615s | 0.034145s | 0.028278s | byte equality observed |
| tail_variate_means.test | 6 | 0.002537s | 0.002438s | 0.002609s | byte equality observed |
| valarray.test | 6 | 0.002570s | 0.002556s | 0.002472s | byte equality observed |
| variance.test | 6 | 0.002678s | 0.002735s | 0.002629s | byte equality observed |
| vector.test | 6 | 0.002598s | 0.002509s | 0.002565s | byte equality observed |
| weighted_covariance.test | 7 | 0.002493s | 0.002508s | 0.002464s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.028037s | 0.030389s | 0.024783s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003973s | 0.005177s | 0.003920s | byte equality observed |
| weighted_mean.test | 7 | 0.002485s | 0.002402s | 0.002446s | byte equality observed |
| weighted_median.test | 1 | 1.141763s | 1.261810s | 1.137821s | byte equality observed |
| weighted_moment.test | 6 | 0.002428s | 0.002395s | 0.002371s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.160443s | 0.201058s | 0.141526s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.034597s | 0.039221s | 0.032945s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.030171s | 0.032223s | 0.029624s | byte equality observed |
| weighted_skewness.test | 4 | 0.003798s | 0.005171s | 0.003958s | byte equality observed |
| weighted_sum.test | 6 | 0.002381s | 0.002371s | 0.002398s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.010096s | 0.015807s | 0.010054s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.023192s | 0.027138s | 0.024507s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.026168s | 0.032903s | 0.026513s | byte equality observed |
| weighted_tail_variate_means.test | 4 | 0.002618s | 0.002544s | 0.002489s | byte equality observed |
| weighted_variance.test | 6 | 0.002713s | 0.002896s | 0.002661s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
