# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.980315 | 2.764559 | 3.656867 | 0.004177 | 0.004076 | 0.004435 |
| covariance.test | RUN | 1.855088 | 6.767691 | 9.208652 | 0.004276 | 0.003917 | 0.004345 |
| droppable.test | RUN | 1.209609 | 3.810797 | 4.784378 | 0.004228 | 0.004328 | 0.004399 |
| error_of.test | RUN | 1.305126 | 3.624743 | 5.349205 | 0.003666 | 0.003897 | 0.003991 |
| extended_p_square.test | RUN | 1.432130 | 4.614833 | 5.305679 | 0.006276 | 0.006354 | 0.005926 |
| extended_p_square_quantile.test | RUN | 1.757190 | 7.005624 | 7.644849 | 0.012220 | 0.012113 | 0.011108 |
| external_accumulator.test | RUN | 1.168807 | 3.418454 | 4.617337 | 0.004304 | 0.004572 | 0.004717 |
| external_weights.test | RUN | 1.039487 | 2.802355 | 3.789214 | 0.003751 | 0.003527 | 0.003947 |
| kurtosis.test | RUN | 1.576904 | 4.395727 | 6.159682 | 0.004997 | 0.005945 | 0.005217 |
| max.test | RUN | 0.953122 | 2.602965 | 3.517834 | 0.004312 | 0.004394 | 0.004180 |
| mean.test | RUN | 1.266140 | 3.768177 | 5.104491 | 0.003958 | 0.004308 | 0.004162 |
| median.test | RUN | 1.828919 | 7.139292 | 7.808586 | 0.174087 | 0.165018 | 0.147847 |
| min.test | RUN | 0.994209 | 2.561272 | 3.495234 | 0.003507 | 0.004324 | 0.003641 |
| moment.test | RUN | 1.143809 | 3.009636 | 4.177322 | 0.004486 | 0.004341 | 0.004049 |
| p_square_cumul_dist.test | RUN | 1.458282 | 5.121995 | 5.922144 | 1.177032 | 1.285222 | 1.060630 |
| p_square_quantile.test | RUN | 1.303818 | 4.634711 | 4.961522 | 0.037360 | 0.037775 | 0.034822 |
| reference.test | RUN | 1.111526 | 3.032488 | 4.280278 | 0.003916 | 0.003876 | 0.004253 |
| rolling_count.test | RUN | 1.087682 | 3.094993 | 4.032939 | 0.003741 | 0.004268 | 0.004442 |
| rolling_sum.test | RUN | 1.095671 | 3.345390 | 4.295852 | 0.004359 | 0.004105 | 0.004385 |
| rolling_mean.test | RUN | 1.582857 | 6.013939 | 6.996172 | 0.004201 | 0.004547 | 0.004343 |
| rolling_variance.test | RUN | 1.781491 | 6.844038 | 7.932622 | 0.004141 | 0.003889 | 0.004521 |
| rolling_moment.test | RUN | 1.410664 | 4.153527 | 5.277825 | 0.004406 | 0.004186 | 0.004277 |
| skewness.test | RUN | 1.502589 | 4.177036 | 5.954150 | 0.005129 | 0.006465 | 0.005763 |
| sum.test | RUN | 1.025594 | 2.931100 | 3.862646 | 0.004109 | 0.003938 | 0.003999 |
| sum_kahan.test | RUN | 1.188745 | 3.046957 | 4.156577 | 0.019790 | 0.030876 | 0.019590 |
| tail.test | RUN | 1.240583 | 4.402475 | 4.672494 | 0.004163 | 0.004209 | 0.004335 |
| tail_mean.test | RUN | 1.707721 | 5.136496 | 6.814275 | 0.026146 | 0.036836 | 0.027291 |
| tail_quantile.test | RUN | 1.432846 | 3.954622 | 5.273902 | 0.029585 | 0.041883 | 0.031117 |
| variance.test | RUN | 1.364040 | 3.701476 | 5.161571 | 0.003660 | 0.004298 | 0.003903 |
| vector.test | RUN | 1.498678 | 4.494965 | 6.060330 | 0.003951 | 0.004013 | 0.003993 |
| weighted_covariance.test | RUN | 1.907647 | 6.867676 | 9.348853 | 0.003396 | 0.004157 | 0.003714 |
| weighted_extended_p_square.test | RUN | 1.315619 | 4.070974 | 4.845052 | 0.031080 | 0.031890 | 0.027283 |
| weighted_kurtosis.test | RUN | 1.547565 | 4.155465 | 5.948636 | 0.005449 | 0.006703 | 0.005316 |
| weighted_mean.test | RUN | 1.308937 | 3.722996 | 5.053698 | 0.003632 | 0.004021 | 0.004100 |
| weighted_median.test | RUN | 1.700763 | 5.012960 | 6.680307 | 1.294043 | 1.375523 | 1.293728 |
| weighted_moment.test | RUN | 1.060265 | 2.814987 | 3.859437 | 0.003604 | 0.003673 | 0.004103 |
| weighted_p_square_cumul_dist.test | RUN | 1.350726 | 4.052349 | 4.396573 | 0.162820 | 0.166222 | 0.136771 |
| weighted_p_square_quantile.test | RUN | 1.205895 | 4.203694 | 4.372725 | 0.032602 | 0.040780 | 0.035974 |
| weighted_skewness.test | RUN | 1.404358 | 4.096172 | 5.442543 | 0.005498 | 0.006504 | 0.004663 |
| weighted_sum.test | RUN | 0.753797 | 2.371128 | 3.122320 | 0.003426 | 0.003936 | 0.003662 |
| weighted_sum_kahan.test | RUN | 0.953253 | 2.554565 | 3.310079 | 0.011301 | 0.017769 | 0.011040 |
| weighted_variance.test | RUN | 1.534400 | 4.470110 | 6.413203 | 0.004028 | 0.004110 | 0.004186 |
| valarray.test | RUN | 1.469319 | 4.295024 | 5.896985 | 0.003948 | 0.003609 | 0.003631 |
| tail_variate_means.test | RUN | 1.866286 | 6.838281 | 8.249220 | 0.003827 | 0.004089 | 0.003336 |
| pot_quantile.test | RUN | 2.349412 | 7.456359 | 9.873798 | 0.015307 | 0.015080 | 0.014068 |
| weighted_pot_quantile.test | RUN | 2.386130 | 7.147793 | 10.029102 | 0.034401 | 0.027635 | 0.033651 |
| weighted_tail_mean.test | RUN | 1.997399 | 5.824636 | 8.361012 | 0.026706 | 0.040724 | 0.027848 |
| weighted_tail_quantile.test | RUN | 1.936876 | 5.064813 | 7.339809 | 0.021970 | 0.028603 | 0.023110 |
| weighted_tail_variate_means.test | RUN | 1.939539 | 6.314584 | 8.384075 | 0.002844 | 0.002629 | 0.002630 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.141× | 1.147×, 1.134× | 0.997× |
| clang | 0.954× | 0.954×, 0.955× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.003083s | 0.002972s | 0.003044s | byte equality observed |
| covariance.test | 1 | 0.003090s | 0.003178s | 0.003122s | byte equality observed |
| droppable.test | 1 | 0.003021s | 0.002825s | 0.003099s | byte equality observed |
| error_of.test | 1 | 0.002831s | 0.002690s | 0.002964s | byte equality observed |
| extended_p_square.test | 4 | 0.004721s | 0.004632s | 0.004324s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.010319s | 0.010554s | 0.009156s | byte equality observed |
| external_accumulator.test | 5 | 0.002786s | 0.002770s | 0.002785s | byte equality observed |
| external_weights.test | 5 | 0.002573s | 0.002529s | 0.002547s | byte equality observed |
| kurtosis.test | 4 | 0.004096s | 0.004803s | 0.004102s | byte equality observed |
| max.test | 5 | 0.002736s | 0.002687s | 0.002606s | byte equality observed |
| mean.test | 5 | 0.002738s | 0.002647s | 0.002677s | byte equality observed |
| median.test | 1 | 0.165963s | 0.171500s | 0.140742s | byte equality observed |
| min.test | 6 | 0.002655s | 0.002671s | 0.002551s | byte equality observed |
| moment.test | 4 | 0.002637s | 0.002622s | 0.002591s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.970329s | 1.166708s | 0.901273s | byte equality observed |
| p_square_quantile.test | 1 | 0.035091s | 0.034513s | 0.030705s | byte equality observed |
| pot_quantile.test | 2 | 0.012584s | 0.013708s | 0.012005s | byte equality observed |
| reference.test | 6 | 0.002663s | 0.002660s | 0.002670s | byte equality observed |
| rolling_count.test | 4 | 0.002652s | 0.002646s | 0.002672s | byte equality observed |
| rolling_mean.test | 2 | 0.002775s | 0.002755s | 0.002702s | byte equality observed |
| rolling_moment.test | 7 | 0.002762s | 0.002721s | 0.002727s | byte equality observed |
| rolling_sum.test | 5 | 0.002644s | 0.002695s | 0.002625s | byte equality observed |
| rolling_variance.test | 6 | 0.002769s | 0.002823s | 0.002746s | byte equality observed |
| skewness.test | 4 | 0.003963s | 0.004712s | 0.003948s | byte equality observed |
| sum.test | 5 | 0.002593s | 0.002539s | 0.002497s | byte equality observed |
| sum_kahan.test | 1 | 0.018146s | 0.029456s | 0.018505s | byte equality observed |
| tail.test | 6 | 0.002603s | 0.002528s | 0.002512s | byte equality observed |
| tail_mean.test | 1 | 0.025613s | 0.032806s | 0.025398s | byte equality observed |
| tail_quantile.test | 1 | 0.030019s | 0.038065s | 0.028558s | byte equality observed |
| tail_variate_means.test | 6 | 0.002602s | 0.002435s | 0.002567s | byte equality observed |
| valarray.test | 7 | 0.002607s | 0.002523s | 0.002520s | byte equality observed |
| variance.test | 7 | 0.002737s | 0.002667s | 0.002666s | byte equality observed |
| vector.test | 7 | 0.002612s | 0.002585s | 0.002511s | byte equality observed |
| weighted_covariance.test | 7 | 0.002552s | 0.002491s | 0.002427s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.028401s | 0.032219s | 0.024630s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003999s | 0.005238s | 0.003895s | byte equality observed |
| weighted_mean.test | 6 | 0.002505s | 0.002438s | 0.002435s | byte equality observed |
| weighted_median.test | 1 | 1.144899s | 1.262837s | 1.139648s | byte equality observed |
| weighted_moment.test | 5 | 0.002454s | 0.002363s | 0.002420s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.159193s | 0.178532s | 0.139827s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.034301s | 0.039431s | 0.033229s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.030300s | 0.032420s | 0.028983s | byte equality observed |
| weighted_skewness.test | 4 | 0.003863s | 0.005221s | 0.003800s | byte equality observed |
| weighted_sum.test | 7 | 0.002427s | 0.002429s | 0.002353s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.010140s | 0.015819s | 0.010012s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.023340s | 0.027387s | 0.025479s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.025859s | 0.034460s | 0.028615s | byte equality observed |
| weighted_tail_variate_means.test | 6 | 0.002538s | 0.002462s | 0.002521s | byte equality observed |
| weighted_variance.test | 6 | 0.002734s | 0.002837s | 0.002668s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
