# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.556139 | 1.682217 | 1.842774 | 0.002284 | 0.002217 | 0.001977 |
| covariance.test | RUN | 1.097500 | 4.407490 | 4.843618 | 0.002312 | 0.002516 | 0.002050 |
| droppable.test | RUN | 0.700640 | 2.303017 | 2.548694 | 0.002308 | 0.002109 | 0.001874 |
| error_of.test | RUN | 0.767758 | 2.240109 | 2.761885 | 0.002023 | 0.001944 | 0.001858 |
| extended_p_square.test | RUN | 0.830800 | 2.813844 | 2.867994 | 0.003354 | 0.003393 | 0.003252 |
| extended_p_square_quantile.test | RUN | 1.064556 | 4.511425 | 4.160222 | 0.006802 | 0.007546 | 0.006871 |
| external_accumulator.test | RUN | 0.685337 | 2.194049 | 2.504728 | 0.002238 | 0.002066 | 0.002028 |
| external_weights.test | RUN | 0.595810 | 1.701736 | 1.962712 | 0.002091 | 0.001984 | 0.001845 |
| kurtosis.test | RUN | 0.894949 | 2.686046 | 3.377155 | 0.002865 | 0.003918 | 0.002922 |
| max.test | RUN | 0.555188 | 1.626172 | 1.832948 | 0.002344 | 0.002148 | 0.002058 |
| mean.test | RUN | 0.736234 | 2.333481 | 2.711529 | 0.002315 | 0.002184 | 0.001897 |
| median.test | RUN | 1.066661 | 4.714477 | 4.164205 | 0.102787 | 0.115433 | 0.104118 |
| min.test | RUN | 0.562122 | 1.620924 | 1.887655 | 0.002141 | 0.002104 | 0.002096 |
| moment.test | RUN | 0.641985 | 1.882552 | 2.175213 | 0.002043 | 0.002248 | 0.001946 |
| p_square_cumul_dist.test | RUN | 0.837968 | 3.327978 | 3.078940 | 0.725340 | 0.902145 | 0.701153 |
| p_square_quantile.test | RUN | 0.757131 | 2.945643 | 2.677655 | 0.023166 | 0.023914 | 0.020601 |
| reference.test | RUN | 0.635213 | 1.839298 | 2.198940 | 0.002308 | 0.002257 | 0.002054 |
| rolling_count.test | RUN | 0.637853 | 2.139648 | 2.118691 | 0.001816 | 0.002158 | 0.001934 |
| rolling_sum.test | RUN | 0.675027 | 2.010032 | 2.290797 | 0.002227 | 0.002309 | 0.002115 |
| rolling_mean.test | RUN | 0.938889 | 3.818513 | 3.701485 | 0.002299 | 0.002432 | 0.002197 |
| rolling_variance.test | RUN | 1.086710 | 4.451513 | 4.225177 | 0.002196 | 0.002238 | 0.002235 |
| rolling_moment.test | RUN | 0.796567 | 2.598711 | 2.830691 | 0.002062 | 0.002333 | 0.002136 |
| skewness.test | RUN | 0.853933 | 2.553632 | 3.106181 | 0.002920 | 0.003716 | 0.002911 |
| sum.test | RUN | 0.590565 | 1.809418 | 2.064827 | 0.002130 | 0.002197 | 0.002144 |
| sum_kahan.test | RUN | 0.636943 | 1.920016 | 2.119665 | 0.010989 | 0.018778 | 0.011206 |
| tail.test | RUN | 0.707809 | 2.676767 | 2.454662 | 0.001993 | 0.002216 | 0.002075 |
| tail_mean.test | RUN | 0.982464 | 3.081904 | 3.573821 | 0.018730 | 0.021245 | 0.019144 |
| tail_quantile.test | RUN | 0.799228 | 2.531922 | 2.726063 | 0.021421 | 0.024769 | 0.020532 |
| variance.test | RUN | 0.758401 | 2.275983 | 2.695259 | 0.002070 | 0.002253 | 0.002054 |
| vector.test | RUN | 0.821324 | 2.828942 | 3.291139 | 0.002036 | 0.002054 | 0.001899 |
| weighted_covariance.test | RUN | 1.096576 | 4.344335 | 4.917126 | 0.001974 | 0.002160 | 0.001946 |
| weighted_extended_p_square.test | RUN | 0.760523 | 2.565002 | 2.484736 | 0.017714 | 0.021351 | 0.016758 |
| weighted_kurtosis.test | RUN | 0.891860 | 2.549805 | 3.093549 | 0.002913 | 0.004257 | 0.002793 |
| weighted_mean.test | RUN | 0.742550 | 2.257960 | 2.661637 | 0.002124 | 0.001995 | 0.001905 |
| weighted_median.test | RUN | 0.979603 | 3.104442 | 3.538497 | 0.976954 | 1.046311 | 0.967092 |
| weighted_moment.test | RUN | 0.609349 | 1.664983 | 2.047659 | 0.002114 | 0.002064 | 0.001907 |
| weighted_p_square_cumul_dist.test | RUN | 0.754330 | 2.464022 | 2.295652 | 0.097614 | 0.117009 | 0.095384 |
| weighted_p_square_quantile.test | RUN | 0.705429 | 2.602375 | 2.290582 | 0.022697 | 0.026225 | 0.021628 |
| weighted_skewness.test | RUN | 0.746357 | 2.396028 | 2.963888 | 0.002497 | 0.004250 | 0.002750 |
| weighted_sum.test | RUN | 0.513534 | 1.451674 | 1.592534 | 0.002246 | 0.002032 | 0.002118 |
| weighted_sum_kahan.test | RUN | 0.547965 | 1.505510 | 1.727956 | 0.006482 | 0.010378 | 0.006501 |
| weighted_variance.test | RUN | 0.931061 | 2.806164 | 3.430447 | 0.002156 | 0.002422 | 0.002302 |
| valarray.test | RUN | 0.819550 | 2.688434 | 3.199461 | 0.001859 | 0.002077 | 0.002004 |
| tail_variate_means.test | RUN | 1.107757 | 4.339759 | 4.503003 | 0.001981 | 0.002224 | 0.002164 |
| pot_quantile.test | RUN | 1.330480 | 4.811813 | 5.310673 | 0.008979 | 0.008930 | 0.008686 |
| weighted_pot_quantile.test | RUN | 1.326200 | 4.687977 | 5.291983 | 0.023053 | 0.026378 | 0.022094 |
| weighted_tail_mean.test | RUN | 1.162018 | 3.739435 | 4.559782 | 0.019694 | 0.022383 | 0.019480 |
| weighted_tail_quantile.test | RUN | 1.172503 | 3.168122 | 4.040884 | 0.015819 | 0.018075 | 0.015426 |
| weighted_tail_variate_means.test | RUN | 1.261133 | 4.010627 | 4.521685 | 0.001612 | 0.001395 | 0.001400 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.164× | 1.161×, 1.167× | 1.005× |
| clang | 0.997× | 1.003×, 0.991× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001780s | 0.001900s | 0.001821s | byte equality observed |
| covariance.test | 1 | 0.001916s | 0.001884s | 0.001785s | byte equality observed |
| droppable.test | 1 | 0.001826s | 0.001883s | 0.001685s | byte equality observed |
| error_of.test | 1 | 0.001785s | 0.001807s | 0.001545s | byte equality observed |
| extended_p_square.test | 5 | 0.002871s | 0.002986s | 0.002783s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006051s | 0.006389s | 0.005674s | byte equality observed |
| external_accumulator.test | 7 | 0.001612s | 0.001576s | 0.001538s | byte equality observed |
| external_weights.test | 7 | 0.001550s | 0.001481s | 0.001470s | byte equality observed |
| kurtosis.test | 6 | 0.002327s | 0.003102s | 0.002243s | byte equality observed |
| max.test | 8 | 0.001592s | 0.001540s | 0.001558s | byte equality observed |
| mean.test | 10 | 0.001594s | 0.001555s | 0.001536s | byte equality observed |
| median.test | 1 | 0.098420s | 0.113588s | 0.102781s | byte equality observed |
| min.test | 8 | 0.001571s | 0.001512s | 0.001545s | byte equality observed |
| moment.test | 8 | 0.001581s | 0.001554s | 0.001524s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.629722s | 0.784101s | 0.619012s | byte equality observed |
| p_square_quantile.test | 1 | 0.021517s | 0.023836s | 0.020403s | byte equality observed |
| pot_quantile.test | 3 | 0.008347s | 0.009400s | 0.008054s | byte equality observed |
| reference.test | 4 | 0.001551s | 0.001505s | 0.001505s | byte equality observed |
| rolling_count.test | 8 | 0.001586s | 0.001523s | 0.001508s | byte equality observed |
| rolling_mean.test | 8 | 0.001669s | 0.001642s | 0.001605s | byte equality observed |
| rolling_moment.test | 10 | 0.001620s | 0.001587s | 0.001560s | byte equality observed |
| rolling_sum.test | 9 | 0.001612s | 0.001539s | 0.001524s | byte equality observed |
| rolling_variance.test | 10 | 0.001661s | 0.001644s | 0.001596s | byte equality observed |
| skewness.test | 6 | 0.002278s | 0.003046s | 0.002329s | byte equality observed |
| sum.test | 10 | 0.001552s | 0.001540s | 0.001476s | byte equality observed |
| sum_kahan.test | 2 | 0.010271s | 0.017418s | 0.010164s | byte equality observed |
| tail.test | 10 | 0.001570s | 0.001498s | 0.001559s | byte equality observed |
| tail_mean.test | 2 | 0.017396s | 0.018398s | 0.018174s | byte equality observed |
| tail_quantile.test | 1 | 0.020354s | 0.021164s | 0.019644s | byte equality observed |
| tail_variate_means.test | 10 | 0.001570s | 0.001522s | 0.001562s | byte equality observed |
| valarray.test | 10 | 0.001521s | 0.001492s | 0.001448s | byte equality observed |
| variance.test | 10 | 0.001583s | 0.001567s | 0.001529s | byte equality observed |
| vector.test | 10 | 0.001541s | 0.001490s | 0.001476s | byte equality observed |
| weighted_covariance.test | 10 | 0.001520s | 0.001494s | 0.001476s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017244s | 0.021198s | 0.016268s | byte equality observed |
| weighted_kurtosis.test | 6 | 0.002329s | 0.003557s | 0.002386s | byte equality observed |
| weighted_mean.test | 8 | 0.001507s | 0.001483s | 0.001454s | byte equality observed |
| weighted_median.test | 1 | 0.851472s | 0.924534s | 0.858377s | byte equality observed |
| weighted_moment.test | 10 | 0.001469s | 0.001433s | 0.001422s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.100943s | 0.142487s | 0.102506s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021271s | 0.026654s | 0.021692s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021466s | 0.023195s | 0.020789s | byte equality observed |
| weighted_skewness.test | 5 | 0.002256s | 0.003538s | 0.002339s | byte equality observed |
| weighted_sum.test | 8 | 0.001451s | 0.001415s | 0.001413s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005732s | 0.009295s | 0.005652s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.017965s | 0.019365s | 0.018109s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.019154s | 0.021688s | 0.018847s | byte equality observed |
| weighted_tail_variate_means.test | 8 | 0.001498s | 0.001490s | 0.001462s | byte equality observed |
| weighted_variance.test | 8 | 0.001633s | 0.001779s | 0.001595s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
