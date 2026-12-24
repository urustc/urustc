# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.944918 | 2.752937 | 3.475576 | 0.004366 | 0.003786 | 0.004110 |
| covariance.test | RUN | 1.868234 | 6.674843 | 8.995980 | 0.004218 | 0.004299 | 0.004193 |
| droppable.test | RUN | 1.202647 | 3.600055 | 4.643356 | 0.004276 | 0.003975 | 0.004300 |
| error_of.test | RUN | 1.257996 | 3.531812 | 5.044915 | 0.003439 | 0.003453 | 0.003801 |
| extended_p_square.test | RUN | 1.411520 | 4.408010 | 5.272377 | 0.006103 | 0.006135 | 0.005636 |
| extended_p_square_quantile.test | RUN | 1.765209 | 6.672065 | 7.401091 | 0.011573 | 0.011375 | 0.010714 |
| external_accumulator.test | RUN | 1.128175 | 3.502813 | 4.538968 | 0.004219 | 0.003856 | 0.004419 |
| external_weights.test | RUN | 1.034975 | 2.737059 | 3.676478 | 0.003414 | 0.003704 | 0.003734 |
| kurtosis.test | RUN | 1.536361 | 4.286706 | 6.037037 | 0.005484 | 0.006303 | 0.005520 |
| max.test | RUN | 0.992071 | 2.751769 | 3.445112 | 0.004197 | 0.004166 | 0.004158 |
| mean.test | RUN | 1.279934 | 3.650129 | 4.930489 | 0.004133 | 0.003815 | 0.003970 |
| median.test | RUN | 1.691803 | 6.918879 | 7.474516 | 0.174551 | 0.168933 | 0.148523 |
| min.test | RUN | 0.984668 | 2.693008 | 3.349530 | 0.004000 | 0.003957 | 0.004183 |
| moment.test | RUN | 1.126471 | 2.976134 | 4.057320 | 0.003731 | 0.004160 | 0.003944 |
| p_square_cumul_dist.test | RUN | 1.430409 | 5.118829 | 5.615189 | 1.180433 | 1.283742 | 1.054722 |
| p_square_quantile.test | RUN | 1.300281 | 4.461852 | 4.811573 | 0.036709 | 0.035527 | 0.032846 |
| reference.test | RUN | 1.052618 | 2.986706 | 3.819982 | 0.003584 | 0.003579 | 0.004150 |
| rolling_count.test | RUN | 1.162987 | 3.208544 | 4.269910 | 0.004026 | 0.004189 | 0.004019 |
| rolling_sum.test | RUN | 0.987689 | 3.180670 | 4.117396 | 0.003995 | 0.004141 | 0.003874 |
| rolling_mean.test | RUN | 1.550222 | 5.958559 | 6.800257 | 0.003797 | 0.004136 | 0.004374 |
| rolling_variance.test | RUN | 1.686440 | 6.795606 | 7.729180 | 0.004015 | 0.003748 | 0.004282 |
| rolling_moment.test | RUN | 1.354855 | 4.098207 | 5.117515 | 0.004376 | 0.004196 | 0.004337 |
| skewness.test | RUN | 1.500324 | 4.208041 | 5.780339 | 0.005362 | 0.005611 | 0.005797 |
| sum.test | RUN | 1.019558 | 2.851319 | 3.769804 | 0.004283 | 0.004133 | 0.004185 |
| sum_kahan.test | RUN | 1.103504 | 3.028526 | 4.029884 | 0.020235 | 0.030758 | 0.019846 |
| tail.test | RUN | 1.201302 | 4.357142 | 4.463848 | 0.004132 | 0.004170 | 0.003814 |
| tail_mean.test | RUN | 1.701543 | 4.991393 | 6.466287 | 0.027829 | 0.039990 | 0.026807 |
| tail_quantile.test | RUN | 1.406775 | 3.875804 | 5.181087 | 0.031173 | 0.044242 | 0.032164 |
| variance.test | RUN | 1.363628 | 3.538131 | 4.939715 | 0.003897 | 0.003564 | 0.004027 |
| vector.test | RUN | 1.442202 | 4.377492 | 5.832220 | 0.004014 | 0.003931 | 0.003598 |
| weighted_covariance.test | RUN | 1.955298 | 6.583901 | 8.970635 | 0.004036 | 0.003438 | 0.003518 |
| weighted_extended_p_square.test | RUN | 1.290412 | 4.051374 | 4.727507 | 0.030701 | 0.031051 | 0.027030 |
| weighted_kurtosis.test | RUN | 1.579114 | 4.087931 | 5.823499 | 0.005415 | 0.006213 | 0.005234 |
| weighted_mean.test | RUN | 1.293593 | 3.694874 | 5.000767 | 0.003867 | 0.003866 | 0.003830 |
| weighted_median.test | RUN | 1.670755 | 4.804644 | 6.393686 | 1.290870 | 1.384174 | 1.290822 |
| weighted_moment.test | RUN | 1.076966 | 2.590723 | 3.767823 | 0.003266 | 0.003814 | 0.003954 |
| weighted_p_square_cumul_dist.test | RUN | 1.285182 | 4.173913 | 4.840966 | 0.161358 | 0.167756 | 0.138593 |
| weighted_p_square_quantile.test | RUN | 1.212211 | 3.945096 | 3.891886 | 0.035841 | 0.041005 | 0.031062 |
| weighted_skewness.test | RUN | 1.247804 | 3.739291 | 5.580406 | 0.004803 | 0.006204 | 0.004925 |
| weighted_sum.test | RUN | 0.886774 | 2.234948 | 2.973417 | 0.003361 | 0.003243 | 0.003852 |
| weighted_sum_kahan.test | RUN | 0.957947 | 2.395882 | 3.224800 | 0.011626 | 0.017591 | 0.011836 |
| weighted_variance.test | RUN | 1.614655 | 4.440032 | 6.436948 | 0.003633 | 0.004340 | 0.003955 |
| valarray.test | RUN | 1.491930 | 4.246512 | 5.928771 | 0.003539 | 0.003872 | 0.003527 |
| tail_variate_means.test | RUN | 1.841941 | 6.576151 | 8.086269 | 0.003899 | 0.003958 | 0.003776 |
| pot_quantile.test | RUN | 2.262920 | 7.302337 | 9.752416 | 0.014165 | 0.014970 | 0.014010 |
| weighted_pot_quantile.test | RUN | 2.231978 | 7.125038 | 9.687553 | 0.033171 | 0.042128 | 0.034226 |
| weighted_tail_mean.test | RUN | 2.038639 | 5.821918 | 8.217999 | 0.026348 | 0.039388 | 0.021910 |
| weighted_tail_quantile.test | RUN | 1.999422 | 4.903067 | 7.389124 | 0.022063 | 0.029379 | 0.022998 |
| weighted_tail_variate_means.test | RUN | 2.165859 | 6.035212 | 8.320787 | 0.002781 | 0.002506 | 0.002725 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.137× | 1.139×, 1.136× | 1.004× |
| clang | 0.958× | 0.959×, 0.958× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 4 | 0.002782s | 0.002703s | 0.002699s | byte equality observed |
| covariance.test | 1 | 0.002968s | 0.002904s | 0.003071s | byte equality observed |
| droppable.test | 1 | 0.003132s | 0.002998s | 0.002928s | byte equality observed |
| error_of.test | 1 | 0.002953s | 0.002784s | 0.002804s | byte equality observed |
| extended_p_square.test | 4 | 0.004749s | 0.004647s | 0.004271s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.010468s | 0.010356s | 0.009413s | byte equality observed |
| external_accumulator.test | 6 | 0.002726s | 0.002708s | 0.002702s | byte equality observed |
| external_weights.test | 3 | 0.002533s | 0.002522s | 0.002557s | byte equality observed |
| kurtosis.test | 4 | 0.004201s | 0.004785s | 0.004042s | byte equality observed |
| max.test | 6 | 0.002692s | 0.002642s | 0.002648s | byte equality observed |
| mean.test | 4 | 0.002692s | 0.002653s | 0.002636s | byte equality observed |
| median.test | 1 | 0.166653s | 0.165690s | 0.141264s | byte equality observed |
| min.test | 4 | 0.002614s | 0.002564s | 0.002583s | byte equality observed |
| moment.test | 5 | 0.002626s | 0.002569s | 0.002585s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.975221s | 1.145091s | 0.909278s | byte equality observed |
| p_square_quantile.test | 1 | 0.035031s | 0.035383s | 0.031021s | byte equality observed |
| pot_quantile.test | 2 | 0.012475s | 0.013342s | 0.011960s | byte equality observed |
| reference.test | 6 | 0.002680s | 0.002592s | 0.002637s | byte equality observed |
| rolling_count.test | 6 | 0.002664s | 0.002538s | 0.002606s | byte equality observed |
| rolling_mean.test | 6 | 0.002767s | 0.002666s | 0.002729s | byte equality observed |
| rolling_moment.test | 6 | 0.002774s | 0.002657s | 0.002730s | byte equality observed |
| rolling_sum.test | 7 | 0.002762s | 0.002519s | 0.002567s | byte equality observed |
| rolling_variance.test | 7 | 0.002779s | 0.002659s | 0.002674s | byte equality observed |
| skewness.test | 4 | 0.004081s | 0.004593s | 0.004039s | byte equality observed |
| sum.test | 6 | 0.002611s | 0.002589s | 0.002598s | byte equality observed |
| sum_kahan.test | 1 | 0.018189s | 0.029292s | 0.018179s | byte equality observed |
| tail.test | 6 | 0.002545s | 0.002513s | 0.002535s | byte equality observed |
| tail_mean.test | 1 | 0.024552s | 0.033370s | 0.026558s | byte equality observed |
| tail_quantile.test | 1 | 0.028400s | 0.038682s | 0.029494s | byte equality observed |
| tail_variate_means.test | 7 | 0.002647s | 0.002381s | 0.002449s | byte equality observed |
| valarray.test | 7 | 0.002531s | 0.002428s | 0.002524s | byte equality observed |
| variance.test | 7 | 0.002705s | 0.002569s | 0.002592s | byte equality observed |
| vector.test | 7 | 0.002539s | 0.002533s | 0.002497s | byte equality observed |
| weighted_covariance.test | 8 | 0.002568s | 0.002465s | 0.002429s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.027363s | 0.030457s | 0.025078s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003950s | 0.005102s | 0.003847s | byte equality observed |
| weighted_mean.test | 6 | 0.002472s | 0.002463s | 0.002422s | byte equality observed |
| weighted_median.test | 1 | 1.141663s | 1.260750s | 1.139338s | byte equality observed |
| weighted_moment.test | 5 | 0.002449s | 0.002368s | 0.002370s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.159558s | 0.199855s | 0.137391s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.034649s | 0.039043s | 0.032579s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.029952s | 0.032326s | 0.028698s | byte equality observed |
| weighted_skewness.test | 4 | 0.003814s | 0.005170s | 0.003716s | byte equality observed |
| weighted_sum.test | 7 | 0.002416s | 0.002370s | 0.002321s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.010079s | 0.015817s | 0.009945s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.023144s | 0.027056s | 0.025027s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.025721s | 0.032625s | 0.027903s | byte equality observed |
| weighted_tail_variate_means.test | 5 | 0.002466s | 0.002469s | 0.002521s | byte equality observed |
| weighted_variance.test | 6 | 0.002681s | 0.002798s | 0.002651s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
