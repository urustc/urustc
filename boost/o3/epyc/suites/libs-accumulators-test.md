# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.712903 | 1.949176 | 2.363454 | 0.003347 | 0.003419 | 0.003303 |
| covariance.test | RUN | 1.331363 | 4.944309 | 6.110265 | 0.003386 | 0.003464 | 0.003550 |
| droppable.test | RUN | 0.866743 | 2.677501 | 3.218826 | 0.003509 | 0.003560 | 0.003596 |
| error_of.test | RUN | 0.935739 | 2.566468 | 3.532606 | 0.003116 | 0.003208 | 0.003117 |
| extended_p_square.test | RUN | 1.019156 | 3.268410 | 3.579690 | 0.004902 | 0.005128 | 0.004741 |
| extended_p_square_quantile.test | RUN | 1.241403 | 5.085644 | 5.028164 | 0.008535 | 0.009435 | 0.008129 |
| external_accumulator.test | RUN | 0.881477 | 2.550145 | 3.140609 | 0.003455 | 0.003134 | 0.003615 |
| external_weights.test | RUN | 0.744405 | 1.951739 | 2.464422 | 0.002853 | 0.003306 | 0.003109 |
| kurtosis.test | RUN | 1.155333 | 3.256847 | 4.168907 | 0.004417 | 0.004901 | 0.004474 |
| max.test | RUN | 0.734772 | 1.940780 | 2.330084 | 0.003390 | 0.003089 | 0.003263 |
| mean.test | RUN | 0.929919 | 2.763731 | 3.345112 | 0.003401 | 0.003303 | 0.002988 |
| median.test | RUN | 1.294102 | 5.317580 | 5.162290 | 0.109242 | 0.136069 | 0.112305 |
| min.test | RUN | 0.727524 | 1.901999 | 2.304474 | 0.003185 | 0.003276 | 0.002950 |
| moment.test | RUN | 0.809392 | 2.203806 | 2.797523 | 0.003056 | 0.003362 | 0.003338 |
| p_square_cumul_dist.test | RUN | 1.050162 | 3.716544 | 3.907943 | 0.813612 | 1.037086 | 0.801886 |
| p_square_quantile.test | RUN | 0.926357 | 3.367385 | 3.277975 | 0.027835 | 0.026938 | 0.024612 |
| reference.test | RUN | 0.822251 | 2.239516 | 2.620527 | 0.002962 | 0.003469 | 0.003289 |
| rolling_count.test | RUN | 0.855914 | 2.305940 | 2.849950 | 0.003256 | 0.003510 | 0.003227 |
| rolling_sum.test | RUN | 0.821557 | 2.446776 | 2.870070 | 0.003645 | 0.003503 | 0.003392 |
| rolling_mean.test | RUN | 1.150184 | 4.389978 | 4.708158 | 0.003419 | 0.003588 | 0.003585 |
| rolling_variance.test | RUN | 1.249696 | 5.041532 | 5.354362 | 0.003751 | 0.003050 | 0.003548 |
| rolling_moment.test | RUN | 1.024260 | 3.008062 | 3.537606 | 0.003475 | 0.003279 | 0.003533 |
| skewness.test | RUN | 1.071516 | 3.088745 | 3.955815 | 0.004040 | 0.004861 | 0.004606 |
| sum.test | RUN | 0.756503 | 2.142639 | 2.601572 | 0.003294 | 0.003368 | 0.003546 |
| sum_kahan.test | RUN | 0.823136 | 2.259835 | 2.679244 | 0.016846 | 0.029550 | 0.017270 |
| tail.test | RUN | 0.878034 | 3.079567 | 3.077920 | 0.003247 | 0.003441 | 0.003287 |
| tail_mean.test | RUN | 1.220482 | 3.568270 | 4.544644 | 0.020601 | 0.028549 | 0.021494 |
| tail_quantile.test | RUN | 0.977006 | 2.982167 | 3.456832 | 0.023751 | 0.032116 | 0.022764 |
| variance.test | RUN | 0.934268 | 2.649477 | 3.398165 | 0.003276 | 0.003621 | 0.003394 |
| vector.test | RUN | 1.024607 | 3.282228 | 4.097364 | 0.003165 | 0.003304 | 0.003066 |
| weighted_covariance.test | RUN | 1.337902 | 4.976010 | 6.267257 | 0.003091 | 0.003254 | 0.002811 |
| weighted_extended_p_square.test | RUN | 0.949657 | 2.988922 | 3.207349 | 0.021602 | 0.025019 | 0.020070 |
| weighted_kurtosis.test | RUN | 1.093311 | 2.994281 | 3.987146 | 0.003165 | 0.005453 | 0.004361 |
| weighted_mean.test | RUN | 0.922948 | 2.625869 | 3.446874 | 0.002854 | 0.003069 | 0.002977 |
| weighted_median.test | RUN | 1.197958 | 3.625141 | 4.492980 | 1.070961 | 1.177963 | 1.100485 |
| weighted_moment.test | RUN | 0.764089 | 2.035293 | 2.588356 | 0.003062 | 0.003277 | 0.003262 |
| weighted_p_square_cumul_dist.test | RUN | 0.927151 | 2.973635 | 2.882115 | 0.109996 | 0.137393 | 0.109810 |
| weighted_p_square_quantile.test | RUN | 0.871760 | 2.869021 | 2.901339 | 0.025906 | 0.034471 | 0.025472 |
| weighted_skewness.test | RUN | 1.056418 | 2.862233 | 3.702697 | 0.004101 | 0.005700 | 0.003898 |
| weighted_sum.test | RUN | 0.575681 | 1.694550 | 1.972351 | 0.002911 | 0.003181 | 0.003233 |
| weighted_sum_kahan.test | RUN | 0.702323 | 1.808102 | 2.169037 | 0.009885 | 0.015443 | 0.010075 |
| weighted_variance.test | RUN | 1.094023 | 3.243475 | 4.391940 | 0.003399 | 0.003671 | 0.003219 |
| valarray.test | RUN | 1.074549 | 3.160334 | 4.082311 | 0.003053 | 0.003282 | 0.003269 |
| tail_variate_means.test | RUN | 1.314337 | 4.934531 | 5.553377 | 0.003113 | 0.003275 | 0.003190 |
| pot_quantile.test | RUN | 1.650895 | 5.445143 | 6.683648 | 0.010928 | 0.013430 | 0.010831 |
| weighted_pot_quantile.test | RUN | 1.683030 | 5.414707 | 6.770393 | 0.025916 | 0.030448 | 0.026027 |
| weighted_tail_mean.test | RUN | 1.484102 | 4.231610 | 5.747617 | 0.022181 | 0.027542 | 0.022434 |
| weighted_tail_quantile.test | RUN | 1.458882 | 3.950189 | 5.141710 | 0.019244 | 0.022693 | 0.019473 |
| weighted_tail_variate_means.test | RUN | 1.550919 | 4.562159 | 5.748653 | 0.002304 | 0.002295 | 0.002284 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.216× | 1.221×, 1.211× | 1.002× |
| clang | 1.008× | 1.008×, 1.009× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002716s | 0.002625s | 0.002550s | byte equality observed |
| covariance.test | 1 | 0.002671s | 0.002664s | 0.002690s | byte equality observed |
| droppable.test | 1 | 0.002622s | 0.002695s | 0.002445s | byte equality observed |
| error_of.test | 1 | 0.002502s | 0.002521s | 0.002371s | byte equality observed |
| extended_p_square.test | 4 | 0.003608s | 0.003785s | 0.003417s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.007166s | 0.008046s | 0.006441s | byte equality observed |
| external_accumulator.test | 6 | 0.002203s | 0.002164s | 0.002148s | byte equality observed |
| external_weights.test | 6 | 0.002050s | 0.001997s | 0.002000s | byte equality observed |
| kurtosis.test | 5 | 0.003175s | 0.003805s | 0.003080s | byte equality observed |
| max.test | 7 | 0.002179s | 0.002116s | 0.002113s | byte equality observed |
| mean.test | 5 | 0.002179s | 0.002112s | 0.002147s | byte equality observed |
| median.test | 1 | 0.109091s | 0.143167s | 0.108615s | byte equality observed |
| min.test | 6 | 0.002157s | 0.002097s | 0.002060s | byte equality observed |
| moment.test | 6 | 0.002145s | 0.002105s | 0.002075s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.747276s | 0.978444s | 0.758306s | byte equality observed |
| p_square_quantile.test | 1 | 0.026953s | 0.026638s | 0.024406s | byte equality observed |
| pot_quantile.test | 2 | 0.010166s | 0.011434s | 0.009672s | byte equality observed |
| reference.test | 8 | 0.002204s | 0.002109s | 0.002119s | byte equality observed |
| rolling_count.test | 8 | 0.002169s | 0.002079s | 0.002110s | byte equality observed |
| rolling_mean.test | 8 | 0.002255s | 0.002190s | 0.002190s | byte equality observed |
| rolling_moment.test | 8 | 0.002260s | 0.002221s | 0.002197s | byte equality observed |
| rolling_sum.test | 8 | 0.002180s | 0.002095s | 0.002107s | byte equality observed |
| rolling_variance.test | 7 | 0.002264s | 0.002195s | 0.002212s | byte equality observed |
| skewness.test | 5 | 0.003149s | 0.003820s | 0.003133s | byte equality observed |
| sum.test | 8 | 0.002114s | 0.002083s | 0.002061s | byte equality observed |
| sum_kahan.test | 1 | 0.015779s | 0.026292s | 0.015646s | byte equality observed |
| tail.test | 7 | 0.002091s | 0.002066s | 0.002054s | byte equality observed |
| tail_mean.test | 1 | 0.019196s | 0.021919s | 0.020703s | byte equality observed |
| tail_quantile.test | 1 | 0.022576s | 0.025469s | 0.021866s | byte equality observed |
| tail_variate_means.test | 6 | 0.002148s | 0.001975s | 0.002093s | byte equality observed |
| valarray.test | 7 | 0.002078s | 0.001998s | 0.001990s | byte equality observed |
| variance.test | 8 | 0.002168s | 0.002105s | 0.002096s | byte equality observed |
| vector.test | 8 | 0.002041s | 0.001983s | 0.001954s | byte equality observed |
| weighted_covariance.test | 8 | 0.002052s | 0.001999s | 0.001980s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.020238s | 0.023571s | 0.018827s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003233s | 0.004275s | 0.003116s | byte equality observed |
| weighted_mean.test | 7 | 0.002019s | 0.001971s | 0.001953s | byte equality observed |
| weighted_median.test | 1 | 0.986190s | 1.116101s | 1.010499s | byte equality observed |
| weighted_moment.test | 8 | 0.001987s | 0.001953s | 0.001950s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.117974s | 0.176269s | 0.113522s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.026915s | 0.032939s | 0.025763s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.024899s | 0.026981s | 0.023951s | byte equality observed |
| weighted_skewness.test | 5 | 0.003197s | 0.004322s | 0.003128s | byte equality observed |
| weighted_sum.test | 9 | 0.001998s | 0.001953s | 0.001945s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.008795s | 0.013983s | 0.008702s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.020349s | 0.022703s | 0.020657s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.021858s | 0.025620s | 0.022391s | byte equality observed |
| weighted_tail_variate_means.test | 8 | 0.002052s | 0.002010s | 0.002039s | byte equality observed |
| weighted_variance.test | 7 | 0.002193s | 0.002330s | 0.002150s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
