# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.558949 | 1.688005 | 1.886977 | 0.002376 | 0.002312 | 0.002236 |
| covariance.test | RUN | 1.100495 | 4.585227 | 4.887270 | 0.002064 | 0.002323 | 0.002167 |
| droppable.test | RUN | 0.690429 | 2.325120 | 2.571708 | 0.002102 | 0.002381 | 0.002271 |
| error_of.test | RUN | 0.746534 | 2.250591 | 2.829507 | 0.001890 | 0.002220 | 0.002011 |
| extended_p_square.test | RUN | 0.802861 | 2.923061 | 2.932547 | 0.003726 | 0.003709 | 0.003254 |
| extended_p_square_quantile.test | RUN | 1.031298 | 4.589157 | 4.097761 | 0.006872 | 0.007634 | 0.006963 |
| external_accumulator.test | RUN | 0.662231 | 2.180992 | 2.452738 | 0.002259 | 0.002253 | 0.002154 |
| external_weights.test | RUN | 0.596633 | 1.711251 | 1.967683 | 0.001966 | 0.002051 | 0.001901 |
| kurtosis.test | RUN | 0.891331 | 2.838625 | 3.281741 | 0.003034 | 0.004067 | 0.002875 |
| max.test | RUN | 0.547433 | 1.708534 | 1.914576 | 0.002335 | 0.002281 | 0.001948 |
| mean.test | RUN | 0.747294 | 2.357654 | 2.735820 | 0.002184 | 0.002421 | 0.002356 |
| median.test | RUN | 1.062214 | 4.798978 | 4.224014 | 0.114253 | 0.122463 | 0.102661 |
| min.test | RUN | 0.556234 | 1.704004 | 1.865639 | 0.002281 | 0.002254 | 0.002064 |
| moment.test | RUN | 0.636005 | 1.922398 | 2.281296 | 0.002087 | 0.002285 | 0.002079 |
| p_square_cumul_dist.test | RUN | 0.844451 | 3.360669 | 3.136475 | 0.811853 | 0.902295 | 0.701997 |
| p_square_quantile.test | RUN | 0.746470 | 2.942747 | 2.653814 | 0.021823 | 0.024332 | 0.021772 |
| reference.test | RUN | 0.630039 | 1.883285 | 2.101082 | 0.001895 | 0.001993 | 0.002288 |
| rolling_count.test | RUN | 0.662331 | 2.015994 | 2.331239 | 0.002097 | 0.002210 | 0.002478 |
| rolling_sum.test | RUN | 0.588875 | 2.176140 | 2.346027 | 0.002131 | 0.002410 | 0.002106 |
| rolling_mean.test | RUN | 0.917388 | 3.921100 | 3.799029 | 0.002280 | 0.002289 | 0.002265 |
| rolling_variance.test | RUN | 0.997597 | 4.546331 | 4.378550 | 0.002317 | 0.002543 | 0.002345 |
| rolling_moment.test | RUN | 0.782955 | 2.671457 | 2.847619 | 0.002460 | 0.002349 | 0.002510 |
| skewness.test | RUN | 0.853746 | 2.685134 | 3.178586 | 0.002883 | 0.003808 | 0.002989 |
| sum.test | RUN | 0.584246 | 1.849824 | 2.065520 | 0.002386 | 0.002452 | 0.002119 |
| sum_kahan.test | RUN | 0.635878 | 1.947871 | 2.186036 | 0.011015 | 0.018952 | 0.011476 |
| tail.test | RUN | 0.688596 | 2.754938 | 2.480785 | 0.002305 | 0.002426 | 0.002322 |
| tail_mean.test | RUN | 0.957401 | 3.203432 | 3.634480 | 0.019092 | 0.021616 | 0.019090 |
| tail_quantile.test | RUN | 0.781878 | 2.609832 | 2.815224 | 0.021144 | 0.026272 | 0.020732 |
| variance.test | RUN | 0.744239 | 2.338594 | 2.748443 | 0.002118 | 0.002083 | 0.002156 |
| vector.test | RUN | 0.834027 | 2.859309 | 3.360150 | 0.002008 | 0.002347 | 0.002118 |
| weighted_covariance.test | RUN | 1.125236 | 4.483321 | 5.006847 | 0.002080 | 0.002048 | 0.001933 |
| weighted_extended_p_square.test | RUN | 0.750700 | 2.618912 | 2.581682 | 0.018505 | 0.021637 | 0.017440 |
| weighted_kurtosis.test | RUN | 0.881513 | 2.606831 | 3.142191 | 0.003115 | 0.004382 | 0.002979 |
| weighted_mean.test | RUN | 0.742936 | 2.266844 | 2.714702 | 0.002128 | 0.002196 | 0.002126 |
| weighted_median.test | RUN | 0.962645 | 3.144777 | 3.528186 | 1.005053 | 1.042319 | 0.967092 |
| weighted_moment.test | RUN | 0.605246 | 1.747840 | 2.070225 | 0.002065 | 0.002068 | 0.001987 |
| weighted_p_square_cumul_dist.test | RUN | 0.742593 | 2.673479 | 2.309100 | 0.104622 | 0.118452 | 0.095383 |
| weighted_p_square_quantile.test | RUN | 0.695007 | 2.488662 | 2.313804 | 0.024035 | 0.025325 | 0.022312 |
| weighted_skewness.test | RUN | 0.737282 | 2.394634 | 2.973376 | 0.002749 | 0.004310 | 0.002670 |
| weighted_sum.test | RUN | 0.511486 | 1.437886 | 1.613441 | 0.002212 | 0.002277 | 0.002135 |
| weighted_sum_kahan.test | RUN | 0.543331 | 1.560147 | 1.735769 | 0.006673 | 0.010521 | 0.006457 |
| weighted_variance.test | RUN | 0.870460 | 2.840570 | 3.415440 | 0.002352 | 0.002579 | 0.002140 |
| valarray.test | RUN | 0.839607 | 2.724381 | 3.236969 | 0.002278 | 0.002024 | 0.002160 |
| tail_variate_means.test | RUN | 1.094856 | 4.371872 | 4.440392 | 0.002036 | 0.002246 | 0.002095 |
| pot_quantile.test | RUN | 1.330760 | 4.830633 | 5.235238 | 0.009288 | 0.009998 | 0.008553 |
| weighted_pot_quantile.test | RUN | 1.322557 | 4.772986 | 5.300445 | 0.023028 | 0.026792 | 0.022058 |
| weighted_tail_mean.test | RUN | 1.146233 | 3.794346 | 4.509667 | 0.020063 | 0.021344 | 0.019383 |
| weighted_tail_quantile.test | RUN | 1.136408 | 3.417222 | 4.039971 | 0.015674 | 0.018207 | 0.016078 |
| weighted_tail_variate_means.test | RUN | 1.249402 | 3.871674 | 4.565890 | 0.001539 | 0.001590 | 0.001471 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.124× | 1.128×, 1.119× | 1.017× |
| clang | 0.942× | 0.936×, 0.948× | 0.991× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001943s | 0.001933s | 0.001801s | byte equality observed |
| covariance.test | 1 | 0.001941s | 0.001753s | 0.001946s | byte equality observed |
| droppable.test | 1 | 0.001935s | 0.001999s | 0.001893s | byte equality observed |
| error_of.test | 5 | 0.001581s | 0.001562s | 0.001546s | byte equality observed |
| extended_p_square.test | 5 | 0.002861s | 0.002973s | 0.002769s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006179s | 0.006597s | 0.005879s | byte equality observed |
| external_accumulator.test | 9 | 0.001586s | 0.001542s | 0.001522s | byte equality observed |
| external_weights.test | 8 | 0.001487s | 0.001494s | 0.001465s | byte equality observed |
| kurtosis.test | 6 | 0.002285s | 0.003115s | 0.002230s | byte equality observed |
| max.test | 8 | 0.001554s | 0.001501s | 0.001534s | byte equality observed |
| mean.test | 9 | 0.001603s | 0.001537s | 0.001566s | byte equality observed |
| median.test | 1 | 0.105987s | 0.119915s | 0.097921s | byte equality observed |
| min.test | 8 | 0.001560s | 0.001529s | 0.001511s | byte equality observed |
| moment.test | 8 | 0.001565s | 0.001530s | 0.001515s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.694098s | 0.822037s | 0.621067s | byte equality observed |
| p_square_quantile.test | 1 | 0.020872s | 0.023874s | 0.020759s | byte equality observed |
| pot_quantile.test | 2 | 0.008337s | 0.009528s | 0.008233s | byte equality observed |
| reference.test | 10 | 0.001543s | 0.001520s | 0.001490s | byte equality observed |
| rolling_count.test | 10 | 0.001568s | 0.001531s | 0.001538s | byte equality observed |
| rolling_mean.test | 10 | 0.001625s | 0.001618s | 0.001603s | byte equality observed |
| rolling_moment.test | 10 | 0.001614s | 0.001572s | 0.001558s | byte equality observed |
| rolling_sum.test | 10 | 0.001580s | 0.001519s | 0.001538s | byte equality observed |
| rolling_variance.test | 9 | 0.001645s | 0.001606s | 0.001617s | byte equality observed |
| skewness.test | 6 | 0.002269s | 0.003001s | 0.002349s | byte equality observed |
| sum.test | 9 | 0.001556s | 0.001507s | 0.001527s | byte equality observed |
| sum_kahan.test | 2 | 0.010093s | 0.017345s | 0.010537s | byte equality observed |
| tail.test | 10 | 0.001568s | 0.001515s | 0.001511s | byte equality observed |
| tail_mean.test | 2 | 0.017740s | 0.019032s | 0.018341s | byte equality observed |
| tail_quantile.test | 1 | 0.020353s | 0.022277s | 0.020477s | byte equality observed |
| tail_variate_means.test | 10 | 0.001585s | 0.001534s | 0.001481s | byte equality observed |
| valarray.test | 10 | 0.001511s | 0.001479s | 0.001491s | byte equality observed |
| variance.test | 10 | 0.001582s | 0.001543s | 0.001544s | byte equality observed |
| vector.test | 10 | 0.001510s | 0.001498s | 0.001460s | byte equality observed |
| weighted_covariance.test | 10 | 0.001498s | 0.001477s | 0.001467s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.016872s | 0.021294s | 0.016045s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.002368s | 0.003494s | 0.002402s | byte equality observed |
| weighted_mean.test | 10 | 0.001461s | 0.001476s | 0.001413s | byte equality observed |
| weighted_median.test | 1 | 0.878302s | 0.935691s | 0.859471s | byte equality observed |
| weighted_moment.test | 10 | 0.001454s | 0.001438s | 0.001415s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.107027s | 0.118232s | 0.102092s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.023605s | 0.027303s | 0.021837s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021584s | 0.023288s | 0.020887s | byte equality observed |
| weighted_skewness.test | 5 | 0.002327s | 0.003545s | 0.002355s | byte equality observed |
| weighted_sum.test | 10 | 0.001439s | 0.001423s | 0.001404s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005765s | 0.009309s | 0.005688s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.018113s | 0.020478s | 0.017923s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.018623s | 0.023751s | 0.019021s | byte equality observed |
| weighted_tail_variate_means.test | 10 | 0.001496s | 0.001515s | 0.001462s | byte equality observed |
| weighted_variance.test | 10 | 0.001639s | 0.001747s | 0.001590s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
