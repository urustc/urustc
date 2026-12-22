# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.703179 | 1.990332 | 2.280998 | 0.003401 | 0.003460 | 0.003165 |
| covariance.test | RUN | 1.359748 | 4.947974 | 5.981269 | 0.003509 | 0.003521 | 0.003393 |
| droppable.test | RUN | 0.868994 | 2.694904 | 3.154816 | 0.003432 | 0.003552 | 0.003552 |
| error_of.test | RUN | 0.946782 | 2.571521 | 3.470450 | 0.003100 | 0.003181 | 0.003018 |
| extended_p_square.test | RUN | 1.016138 | 3.275140 | 3.535976 | 0.004908 | 0.004948 | 0.004712 |
| extended_p_square_quantile.test | RUN | 1.263767 | 5.091857 | 5.018444 | 0.008873 | 0.009436 | 0.008000 |
| external_accumulator.test | RUN | 0.881474 | 2.597758 | 3.099645 | 0.003118 | 0.003127 | 0.003366 |
| external_weights.test | RUN | 0.783735 | 1.948943 | 2.502694 | 0.002836 | 0.003075 | 0.003055 |
| kurtosis.test | RUN | 1.149080 | 3.239274 | 4.058122 | 0.005124 | 0.005215 | 0.004271 |
| max.test | RUN | 0.721347 | 1.984637 | 2.339259 | 0.003139 | 0.003373 | 0.003320 |
| mean.test | RUN | 0.954667 | 2.629957 | 3.377171 | 0.003399 | 0.003263 | 0.003291 |
| median.test | RUN | 1.308814 | 5.245610 | 5.058684 | 0.127442 | 0.132710 | 0.113158 |
| min.test | RUN | 0.734762 | 1.944868 | 2.269144 | 0.003110 | 0.003512 | 0.003318 |
| moment.test | RUN | 0.815687 | 2.185348 | 2.738742 | 0.003344 | 0.003269 | 0.003109 |
| p_square_cumul_dist.test | RUN | 1.119931 | 3.693422 | 3.830086 | 0.907854 | 1.038873 | 0.810183 |
| p_square_quantile.test | RUN | 0.987487 | 3.356666 | 3.217623 | 0.028195 | 0.027044 | 0.024044 |
| reference.test | RUN | 0.845114 | 2.203647 | 2.774309 | 0.003278 | 0.003341 | 0.002981 |
| rolling_count.test | RUN | 0.855202 | 2.290901 | 2.687927 | 0.002933 | 0.003486 | 0.002977 |
| rolling_sum.test | RUN | 0.836554 | 2.450302 | 2.826210 | 0.003518 | 0.003393 | 0.003363 |
| rolling_mean.test | RUN | 1.131410 | 4.392344 | 4.588862 | 0.003570 | 0.003453 | 0.003494 |
| rolling_variance.test | RUN | 1.220864 | 5.056159 | 5.185007 | 0.003598 | 0.003395 | 0.003484 |
| rolling_moment.test | RUN | 1.005578 | 3.022440 | 3.536169 | 0.003555 | 0.003442 | 0.003584 |
| skewness.test | RUN | 1.075879 | 3.012959 | 3.871267 | 0.004020 | 0.004963 | 0.004642 |
| sum.test | RUN | 0.767911 | 2.110330 | 2.518461 | 0.003022 | 0.003417 | 0.003259 |
| sum_kahan.test | RUN | 0.806122 | 2.223839 | 2.734576 | 0.017296 | 0.028007 | 0.017098 |
| tail.test | RUN | 0.907432 | 3.129253 | 2.996523 | 0.003224 | 0.003372 | 0.003045 |
| tail_mean.test | RUN | 1.237960 | 3.628166 | 4.416847 | 0.020992 | 0.026927 | 0.022086 |
| tail_quantile.test | RUN | 1.063227 | 2.931324 | 3.504321 | 0.024608 | 0.030515 | 0.023959 |
| variance.test | RUN | 0.952044 | 2.649605 | 3.411615 | 0.003187 | 0.003417 | 0.003468 |
| vector.test | RUN | 1.037150 | 3.351071 | 4.066861 | 0.003178 | 0.003042 | 0.003012 |
| weighted_covariance.test | RUN | 1.387761 | 5.049907 | 6.230846 | 0.002900 | 0.003318 | 0.003185 |
| weighted_extended_p_square.test | RUN | 0.951411 | 2.948578 | 3.193848 | 0.021634 | 0.024437 | 0.020319 |
| weighted_kurtosis.test | RUN | 1.111912 | 3.003705 | 3.866458 | 0.003980 | 0.005262 | 0.004236 |
| weighted_mean.test | RUN | 0.924227 | 2.654013 | 3.308345 | 0.002908 | 0.003087 | 0.003041 |
| weighted_median.test | RUN | 1.229019 | 3.587988 | 4.409548 | 1.071320 | 1.200118 | 1.100536 |
| weighted_moment.test | RUN | 0.779582 | 2.029274 | 2.509629 | 0.003268 | 0.003331 | 0.002824 |
| weighted_p_square_cumul_dist.test | RUN | 0.950273 | 2.942440 | 3.104418 | 0.135122 | 0.184065 | 0.110104 |
| weighted_p_square_quantile.test | RUN | 0.901893 | 3.045719 | 2.607641 | 0.026532 | 0.031694 | 0.025117 |
| weighted_skewness.test | RUN | 1.065710 | 2.854035 | 3.747059 | 0.003674 | 0.005396 | 0.004216 |
| weighted_sum.test | RUN | 0.672575 | 1.654799 | 2.031340 | 0.003113 | 0.003203 | 0.003094 |
| weighted_sum_kahan.test | RUN | 0.632623 | 1.870235 | 2.127386 | 0.009640 | 0.015388 | 0.010033 |
| weighted_variance.test | RUN | 1.161733 | 3.265946 | 4.250116 | 0.003049 | 0.003424 | 0.003241 |
| valarray.test | RUN | 1.068844 | 3.099697 | 3.937999 | 0.003049 | 0.003002 | 0.003100 |
| tail_variate_means.test | RUN | 1.362915 | 4.969670 | 5.508117 | 0.003172 | 0.003185 | 0.003176 |
| pot_quantile.test | RUN | 1.664271 | 5.409308 | 6.547188 | 0.011279 | 0.012777 | 0.010751 |
| weighted_pot_quantile.test | RUN | 1.704961 | 5.100442 | 6.734385 | 0.019749 | 0.022797 | 0.025065 |
| weighted_tail_mean.test | RUN | 1.530084 | 4.265373 | 5.491859 | 0.021065 | 0.027160 | 0.018871 |
| weighted_tail_quantile.test | RUN | 1.479794 | 3.870304 | 5.077293 | 0.018687 | 0.022599 | 0.019364 |
| weighted_tail_variate_means.test | RUN | 1.675125 | 4.663603 | 5.716515 | 0.002307 | 0.002285 | 0.002242 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.166× | 1.173×, 1.159× | 1.007× |
| clang | 0.966× | 0.968×, 0.963× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002671s | 0.002679s | 0.002632s | byte equality observed |
| covariance.test | 1 | 0.002681s | 0.002524s | 0.002547s | byte equality observed |
| droppable.test | 1 | 0.002695s | 0.002680s | 0.002488s | byte equality observed |
| error_of.test | 1 | 0.002560s | 0.002576s | 0.002346s | byte equality observed |
| extended_p_square.test | 5 | 0.003697s | 0.003731s | 0.003428s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.007523s | 0.007882s | 0.006592s | byte equality observed |
| external_accumulator.test | 6 | 0.002181s | 0.002201s | 0.002171s | byte equality observed |
| external_weights.test | 6 | 0.002060s | 0.002029s | 0.002028s | byte equality observed |
| kurtosis.test | 5 | 0.003070s | 0.003800s | 0.003099s | byte equality observed |
| max.test | 7 | 0.002151s | 0.002061s | 0.002109s | byte equality observed |
| mean.test | 7 | 0.002178s | 0.002161s | 0.002142s | byte equality observed |
| median.test | 1 | 0.122703s | 0.130900s | 0.108088s | byte equality observed |
| min.test | 8 | 0.002154s | 0.002080s | 0.002104s | byte equality observed |
| moment.test | 7 | 0.002159s | 0.002083s | 0.002092s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.802674s | 0.972731s | 0.744705s | byte equality observed |
| p_square_quantile.test | 1 | 0.027876s | 0.028505s | 0.024551s | byte equality observed |
| pot_quantile.test | 2 | 0.010154s | 0.011495s | 0.009799s | byte equality observed |
| reference.test | 8 | 0.002211s | 0.002213s | 0.002141s | byte equality observed |
| rolling_count.test | 8 | 0.002172s | 0.002161s | 0.002111s | byte equality observed |
| rolling_mean.test | 8 | 0.002254s | 0.002252s | 0.002209s | byte equality observed |
| rolling_moment.test | 8 | 0.002258s | 0.002243s | 0.002206s | byte equality observed |
| rolling_sum.test | 7 | 0.002163s | 0.002160s | 0.002082s | byte equality observed |
| rolling_variance.test | 7 | 0.002254s | 0.002235s | 0.002177s | byte equality observed |
| skewness.test | 4 | 0.003148s | 0.003819s | 0.002971s | byte equality observed |
| sum.test | 8 | 0.002117s | 0.002098s | 0.002075s | byte equality observed |
| sum_kahan.test | 1 | 0.015828s | 0.026647s | 0.015677s | byte equality observed |
| tail.test | 6 | 0.002129s | 0.002064s | 0.002060s | byte equality observed |
| tail_mean.test | 1 | 0.020338s | 0.024806s | 0.020206s | byte equality observed |
| tail_quantile.test | 1 | 0.023085s | 0.026993s | 0.022072s | byte equality observed |
| tail_variate_means.test | 8 | 0.002085s | 0.001982s | 0.002075s | byte equality observed |
| valarray.test | 9 | 0.002038s | 0.002033s | 0.002019s | byte equality observed |
| variance.test | 8 | 0.002175s | 0.002142s | 0.002084s | byte equality observed |
| vector.test | 9 | 0.002014s | 0.002018s | 0.001984s | byte equality observed |
| weighted_covariance.test | 9 | 0.002038s | 0.002048s | 0.001995s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.022414s | 0.023676s | 0.019162s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003106s | 0.004443s | 0.003118s | byte equality observed |
| weighted_mean.test | 7 | 0.002033s | 0.001988s | 0.001949s | byte equality observed |
| weighted_median.test | 1 | 0.984737s | 1.109706s | 1.006637s | byte equality observed |
| weighted_moment.test | 6 | 0.002027s | 0.001958s | 0.001944s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.130171s | 0.175220s | 0.117264s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.026818s | 0.033088s | 0.025404s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.024936s | 0.027327s | 0.023268s | byte equality observed |
| weighted_skewness.test | 5 | 0.003173s | 0.004481s | 0.003117s | byte equality observed |
| weighted_sum.test | 9 | 0.002025s | 0.002033s | 0.001926s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.008792s | 0.014110s | 0.008683s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.020015s | 0.023179s | 0.020243s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.021364s | 0.025851s | 0.021843s | byte equality observed |
| weighted_tail_variate_means.test | 8 | 0.002084s | 0.002031s | 0.001953s | byte equality observed |
| weighted_variance.test | 8 | 0.002230s | 0.002354s | 0.002164s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
