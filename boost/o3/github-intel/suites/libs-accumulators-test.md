# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.685522 | 1.973742 | 2.086301 | 0.003205 | 0.002850 | 0.002619 |
| covariance.test | RUN | 1.375997 | 5.199966 | 5.395460 | 0.002591 | 0.002747 | 0.002746 |
| droppable.test | RUN | 0.834267 | 2.705350 | 2.844431 | 0.002582 | 0.002777 | 0.002795 |
| error_of.test | RUN | 0.935056 | 2.579278 | 3.165470 | 0.002671 | 0.002519 | 0.002599 |
| extended_p_square.test | RUN | 1.001557 | 3.492301 | 3.201092 | 0.004741 | 0.004528 | 0.004061 |
| extended_p_square_quantile.test | RUN | 1.227007 | 5.332298 | 4.668604 | 0.008034 | 0.008674 | 0.007707 |
| external_accumulator.test | RUN | 0.830196 | 2.567174 | 2.752782 | 0.002795 | 0.002898 | 0.002548 |
| external_weights.test | RUN | 0.737154 | 1.939716 | 2.287824 | 0.002397 | 0.002641 | 0.002219 |
| kurtosis.test | RUN | 1.119859 | 3.252834 | 3.796300 | 0.003676 | 0.004544 | 0.003660 |
| max.test | RUN | 0.664699 | 1.965161 | 2.099889 | 0.002746 | 0.002649 | 0.002729 |
| mean.test | RUN | 0.881211 | 2.783867 | 3.041812 | 0.003062 | 0.003653 | 0.002516 |
| median.test | RUN | 1.306104 | 5.559200 | 4.748091 | 0.124961 | 0.132473 | 0.106401 |
| min.test | RUN | 0.673758 | 1.965992 | 2.166963 | 0.002525 | 0.002952 | 0.002673 |
| moment.test | RUN | 0.775792 | 2.268190 | 2.491998 | 0.002894 | 0.003021 | 0.002506 |
| p_square_cumul_dist.test | RUN | 1.043414 | 3.880006 | 3.560011 | 0.922200 | 0.977881 | 0.756021 |
| p_square_quantile.test | RUN | 0.923546 | 3.378329 | 2.963880 | 0.027174 | 0.026731 | 0.024110 |
| reference.test | RUN | 0.794329 | 2.183209 | 2.390056 | 0.002439 | 0.002596 | 0.002237 |
| rolling_count.test | RUN | 0.879626 | 2.480881 | 2.612091 | 0.002941 | 0.003015 | 0.002736 |
| rolling_sum.test | RUN | 0.759412 | 2.283812 | 2.633553 | 0.003019 | 0.002724 | 0.002693 |
| rolling_mean.test | RUN | 1.093234 | 4.535939 | 4.206536 | 0.002671 | 0.003099 | 0.002925 |
| rolling_variance.test | RUN | 1.204135 | 5.251267 | 4.886026 | 0.002726 | 0.003127 | 0.002881 |
| rolling_moment.test | RUN | 0.987367 | 3.069244 | 3.240468 | 0.003080 | 0.002836 | 0.002839 |
| skewness.test | RUN | 1.037972 | 3.104722 | 3.554164 | 0.003723 | 0.004635 | 0.003669 |
| sum.test | RUN | 0.714256 | 2.126237 | 2.253248 | 0.002690 | 0.002870 | 0.002670 |
| sum_kahan.test | RUN | 0.779529 | 2.274779 | 2.442064 | 0.012428 | 0.021648 | 0.012795 |
| tail.test | RUN | 0.872244 | 3.204199 | 2.726040 | 0.002564 | 0.003014 | 0.002491 |
| tail_mean.test | RUN | 1.158227 | 3.689727 | 4.063612 | 0.021089 | 0.025121 | 0.020777 |
| tail_quantile.test | RUN | 0.974792 | 3.040229 | 3.158207 | 0.023755 | 0.026340 | 0.022940 |
| variance.test | RUN | 0.907963 | 2.715978 | 3.132951 | 0.002929 | 0.002902 | 0.002643 |
| vector.test | RUN | 1.014534 | 3.328974 | 3.790078 | 0.002726 | 0.002884 | 0.002358 |
| weighted_covariance.test | RUN | 1.412437 | 5.234262 | 5.599671 | 0.002513 | 0.002863 | 0.002531 |
| weighted_extended_p_square.test | RUN | 0.900289 | 3.015701 | 2.811377 | 0.026954 | 0.023403 | 0.019241 |
| weighted_kurtosis.test | RUN | 1.059157 | 3.049682 | 3.586012 | 0.003577 | 0.005257 | 0.003585 |
| weighted_mean.test | RUN | 0.930501 | 2.687214 | 3.060574 | 0.002329 | 0.002628 | 0.002356 |
| weighted_median.test | RUN | 1.185332 | 3.744262 | 4.000831 | 1.081954 | 1.145674 | 1.060765 |
| weighted_moment.test | RUN | 0.723557 | 1.961331 | 2.259925 | 0.002664 | 0.002493 | 0.002628 |
| weighted_p_square_cumul_dist.test | RUN | 0.903132 | 3.103859 | 2.795344 | 0.119772 | 0.157907 | 0.104099 |
| weighted_p_square_quantile.test | RUN | 0.838082 | 2.899296 | 2.541042 | 0.025313 | 0.029310 | 0.023225 |
| weighted_skewness.test | RUN | 1.032898 | 2.972649 | 3.102009 | 0.003492 | 0.005089 | 0.003426 |
| weighted_sum.test | RUN | 0.616411 | 1.700894 | 1.845058 | 0.002580 | 0.002686 | 0.002622 |
| weighted_sum_kahan.test | RUN | 0.550917 | 1.819403 | 1.894433 | 0.006855 | 0.012162 | 0.007491 |
| weighted_variance.test | RUN | 1.144697 | 3.350051 | 3.842697 | 0.002502 | 0.003252 | 0.002820 |
| valarray.test | RUN | 1.035430 | 3.178236 | 3.623942 | 0.002836 | 0.002720 | 0.002329 |
| tail_variate_means.test | RUN | 1.388472 | 5.197548 | 5.064590 | 0.002791 | 0.003005 | 0.002596 |
| pot_quantile.test | RUN | 1.631560 | 5.651983 | 6.078270 | 0.010185 | 0.012423 | 0.009567 |
| weighted_pot_quantile.test | RUN | 1.597947 | 5.575872 | 6.016371 | 0.025064 | 0.029676 | 0.023960 |
| weighted_tail_mean.test | RUN | 1.437840 | 4.402950 | 5.060231 | 0.021898 | 0.025009 | 0.021602 |
| weighted_tail_quantile.test | RUN | 1.413588 | 3.856253 | 4.471066 | 0.017273 | 0.020245 | 0.017071 |
| weighted_tail_variate_means.test | RUN | 1.586386 | 4.702916 | 5.309806 | 0.001988 | 0.001840 | 0.001757 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.142× | 1.147×, 1.136× | 1.018× |
| clang | 0.949× | 0.938×, 0.959× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002305s | 0.002195s | 0.002091s | byte equality observed |
| covariance.test | 1 | 0.002186s | 0.002221s | 0.002265s | byte equality observed |
| droppable.test | 1 | 0.002230s | 0.002066s | 0.002129s | byte equality observed |
| error_of.test | 4 | 0.001808s | 0.001775s | 0.001804s | byte equality observed |
| extended_p_square.test | 5 | 0.003145s | 0.003203s | 0.002972s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006827s | 0.007152s | 0.006172s | byte equality observed |
| external_accumulator.test | 6 | 0.001780s | 0.001744s | 0.001702s | byte equality observed |
| external_weights.test | 7 | 0.001665s | 0.001634s | 0.001632s | byte equality observed |
| kurtosis.test | 6 | 0.002450s | 0.003395s | 0.002540s | byte equality observed |
| max.test | 8 | 0.001744s | 0.001706s | 0.001683s | byte equality observed |
| mean.test | 8 | 0.001736s | 0.001712s | 0.001698s | byte equality observed |
| median.test | 1 | 0.112654s | 0.136506s | 0.103325s | byte equality observed |
| min.test | 9 | 0.001706s | 0.001662s | 0.001680s | byte equality observed |
| moment.test | 7 | 0.001738s | 0.001644s | 0.001696s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.727966s | 0.897268s | 0.664675s | byte equality observed |
| p_square_quantile.test | 1 | 0.024236s | 0.025394s | 0.022457s | byte equality observed |
| pot_quantile.test | 2 | 0.008988s | 0.010648s | 0.008875s | byte equality observed |
| reference.test | 10 | 0.001705s | 0.001688s | 0.001667s | byte equality observed |
| rolling_count.test | 10 | 0.001743s | 0.001645s | 0.001715s | byte equality observed |
| rolling_mean.test | 8 | 0.001813s | 0.001769s | 0.001786s | byte equality observed |
| rolling_moment.test | 10 | 0.001797s | 0.001744s | 0.001754s | byte equality observed |
| rolling_sum.test | 9 | 0.001735s | 0.001671s | 0.001700s | byte equality observed |
| rolling_variance.test | 7 | 0.001831s | 0.001763s | 0.001792s | byte equality observed |
| skewness.test | 5 | 0.002416s | 0.003342s | 0.002543s | byte equality observed |
| sum.test | 10 | 0.001711s | 0.001698s | 0.001678s | byte equality observed |
| sum_kahan.test | 1 | 0.011408s | 0.019154s | 0.011610s | byte equality observed |
| tail.test | 10 | 0.001716s | 0.001688s | 0.001717s | byte equality observed |
| tail_mean.test | 1 | 0.019432s | 0.020907s | 0.019852s | byte equality observed |
| tail_quantile.test | 1 | 0.021999s | 0.024773s | 0.021547s | byte equality observed |
| tail_variate_means.test | 9 | 0.001691s | 0.001647s | 0.001656s | byte equality observed |
| valarray.test | 7 | 0.001669s | 0.001659s | 0.001684s | byte equality observed |
| variance.test | 9 | 0.001721s | 0.001761s | 0.001694s | byte equality observed |
| vector.test | 10 | 0.001655s | 0.001641s | 0.001638s | byte equality observed |
| weighted_covariance.test | 9 | 0.001668s | 0.001590s | 0.001594s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.019397s | 0.023932s | 0.016684s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.002552s | 0.003787s | 0.002636s | byte equality observed |
| weighted_mean.test | 8 | 0.001640s | 0.001579s | 0.001589s | byte equality observed |
| weighted_median.test | 1 | 0.945162s | 1.014667s | 0.932296s | byte equality observed |
| weighted_moment.test | 10 | 0.001617s | 0.001552s | 0.001576s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.114181s | 0.127031s | 0.109741s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.023462s | 0.029725s | 0.023204s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.023275s | 0.025729s | 0.022719s | byte equality observed |
| weighted_skewness.test | 4 | 0.002520s | 0.003952s | 0.002594s | byte equality observed |
| weighted_sum.test | 9 | 0.001609s | 0.001596s | 0.001559s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.006318s | 0.010337s | 0.006251s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.020153s | 0.021198s | 0.020252s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.020338s | 0.025771s | 0.020868s | byte equality observed |
| weighted_tail_variate_means.test | 8 | 0.001692s | 0.001697s | 0.001632s | byte equality observed |
| weighted_variance.test | 8 | 0.001777s | 0.001925s | 0.001792s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
