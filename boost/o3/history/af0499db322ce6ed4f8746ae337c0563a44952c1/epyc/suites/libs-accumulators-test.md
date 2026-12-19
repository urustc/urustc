# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.556801 | 1.434664 | 1.689147 | 0.003047 | 0.003026 | 0.003097 |
| covariance.test | RUN | 0.979037 | 3.890609 | 4.428457 | 0.003180 | 0.002817 | 0.002977 |
| droppable.test | RUN | 0.626225 | 1.979184 | 2.313267 | 0.003024 | 0.002982 | 0.002944 |
| error_of.test | RUN | 0.693065 | 1.947423 | 2.524706 | 0.002420 | 0.002577 | 0.002569 |
| extended_p_square.test | RUN | 0.745694 | 2.537763 | 2.583533 | 0.004114 | 0.004232 | 0.004080 |
| extended_p_square_quantile.test | RUN | 0.960722 | 3.910750 | 3.666653 | 0.007779 | 0.007075 | 0.006414 |
| external_accumulator.test | RUN | 0.620299 | 1.878783 | 2.201578 | 0.002864 | 0.002905 | 0.002948 |
| external_weights.test | RUN | 0.551450 | 1.492384 | 1.738337 | 0.002655 | 0.002609 | 0.002603 |
| kurtosis.test | RUN | 0.850750 | 2.320964 | 2.947282 | 0.003537 | 0.004269 | 0.003772 |
| max.test | RUN | 0.520591 | 1.450819 | 1.616049 | 0.002573 | 0.002608 | 0.002936 |
| mean.test | RUN | 0.703031 | 2.054696 | 2.372260 | 0.002707 | 0.002936 | 0.002967 |
| median.test | RUN | 0.964790 | 3.961377 | 3.697896 | 0.088423 | 0.086552 | 0.092642 |
| min.test | RUN | 0.522424 | 1.432948 | 1.613989 | 0.002696 | 0.002937 | 0.002794 |
| moment.test | RUN | 0.593824 | 1.677492 | 1.998156 | 0.002882 | 0.002947 | 0.002950 |
| p_square_cumul_dist.test | RUN | 0.790483 | 2.823561 | 2.752310 | 0.601723 | 0.731730 | 0.664436 |
| p_square_quantile.test | RUN | 0.690300 | 2.528612 | 2.287508 | 0.020582 | 0.021192 | 0.020088 |
| reference.test | RUN | 0.578745 | 1.585516 | 1.901211 | 0.002757 | 0.002653 | 0.002933 |
| rolling_count.test | RUN | 0.599787 | 1.756226 | 1.953965 | 0.002551 | 0.002910 | 0.003308 |
| rolling_sum.test | RUN | 0.598219 | 1.827824 | 1.911213 | 0.002877 | 0.002965 | 0.002829 |
| rolling_mean.test | RUN | 0.817549 | 3.319716 | 3.293388 | 0.002774 | 0.002981 | 0.003210 |
| rolling_variance.test | RUN | 0.940180 | 3.889759 | 3.785483 | 0.003083 | 0.003004 | 0.002997 |
| rolling_moment.test | RUN | 0.752726 | 2.281200 | 2.448843 | 0.003001 | 0.002914 | 0.003207 |
| skewness.test | RUN | 0.783500 | 2.303342 | 2.807419 | 0.003622 | 0.004327 | 0.003630 |
| sum.test | RUN | 0.542978 | 1.574065 | 1.807023 | 0.002991 | 0.002946 | 0.002927 |
| sum_kahan.test | RUN | 0.605800 | 1.710323 | 1.916857 | 0.011437 | 0.019965 | 0.011002 |
| tail.test | RUN | 0.628495 | 2.284799 | 2.181680 | 0.002909 | 0.002867 | 0.002892 |
| tail_mean.test | RUN | 0.890975 | 2.715768 | 3.168831 | 0.016906 | 0.021116 | 0.019173 |
| tail_quantile.test | RUN | 0.750324 | 2.250971 | 2.468425 | 0.019878 | 0.022655 | 0.019893 |
| variance.test | RUN | 0.703946 | 2.015723 | 2.463141 | 0.002726 | 0.002883 | 0.002966 |
| vector.test | RUN | 0.765719 | 2.445859 | 2.960228 | 0.002696 | 0.002885 | 0.002895 |
| weighted_covariance.test | RUN | 0.985781 | 3.776061 | 4.388864 | 0.002255 | 0.002606 | 0.002589 |
| weighted_extended_p_square.test | RUN | 0.680999 | 2.218327 | 2.230906 | 0.016060 | 0.018900 | 0.016140 |
| weighted_kurtosis.test | RUN | 0.789475 | 2.186204 | 2.800639 | 0.003512 | 0.004524 | 0.003476 |
| weighted_mean.test | RUN | 0.664831 | 1.948765 | 2.415744 | 0.002493 | 0.002657 | 0.002417 |
| weighted_median.test | RUN | 0.862754 | 2.646031 | 3.087613 | 0.837548 | 0.904576 | 0.887372 |
| weighted_moment.test | RUN | 0.541902 | 1.466201 | 1.795641 | 0.002857 | 0.002763 | 0.002595 |
| weighted_p_square_cumul_dist.test | RUN | 0.700769 | 2.244899 | 2.180574 | 0.082052 | 0.098682 | 0.087147 |
| weighted_p_square_quantile.test | RUN | 0.626635 | 2.200580 | 1.859264 | 0.020066 | 0.025435 | 0.020143 |
| weighted_skewness.test | RUN | 0.715805 | 2.139823 | 2.589609 | 0.003290 | 0.004610 | 0.003214 |
| weighted_sum.test | RUN | 0.477211 | 1.252452 | 1.396746 | 0.002549 | 0.002825 | 0.002543 |
| weighted_sum_kahan.test | RUN | 0.518885 | 1.337009 | 1.494498 | 0.006826 | 0.011155 | 0.006494 |
| weighted_variance.test | RUN | 0.827380 | 2.502048 | 2.924063 | 0.002893 | 0.003089 | 0.002855 |
| valarray.test | RUN | 0.769729 | 2.341447 | 2.793346 | 0.002463 | 0.002798 | 0.002598 |
| tail_variate_means.test | RUN | 0.968743 | 3.840672 | 3.854441 | 0.002724 | 0.002861 | 0.002839 |
| pot_quantile.test | RUN | 1.199077 | 4.287849 | 4.584135 | 0.008801 | 0.009808 | 0.008907 |
| weighted_pot_quantile.test | RUN | 1.242757 | 4.096371 | 4.645428 | 0.020058 | 0.023748 | 0.021337 |
| weighted_tail_mean.test | RUN | 1.099756 | 3.301961 | 3.864918 | 0.020561 | 0.021525 | 0.019092 |
| weighted_tail_quantile.test | RUN | 1.061247 | 2.797581 | 3.516119 | 0.015218 | 0.017089 | 0.015666 |
| weighted_tail_variate_means.test | RUN | 1.205355 | 3.516571 | 4.014370 | 0.002031 | 0.002087 | 0.001985 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.124× | 1.134×, 1.114× | 1.029× |
| clang | 0.998× | 1.008×, 0.989× | 0.966× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002376s | 0.002357s | 0.002276s | byte equality observed |
| covariance.test | 1 | 0.002414s | 0.002393s | 0.002344s | byte equality observed |
| droppable.test | 1 | 0.002415s | 0.002325s | 0.002337s | byte equality observed |
| error_of.test | 1 | 0.002273s | 0.002290s | 0.002142s | byte equality observed |
| extended_p_square.test | 5 | 0.003072s | 0.003023s | 0.002926s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.005561s | 0.005902s | 0.005019s | byte equality observed |
| external_accumulator.test | 5 | 0.001937s | 0.001851s | 0.001880s | byte equality observed |
| external_weights.test | 6 | 0.001808s | 0.001736s | 0.001722s | byte equality observed |
| kurtosis.test | 6 | 0.002617s | 0.003155s | 0.002505s | byte equality observed |
| max.test | 6 | 0.001920s | 0.001821s | 0.001799s | byte equality observed |
| mean.test | 5 | 0.001917s | 0.001822s | 0.001869s | byte equality observed |
| median.test | 1 | 0.090150s | 0.104239s | 0.085481s | byte equality observed |
| min.test | 5 | 0.001907s | 0.001834s | 0.001857s | byte equality observed |
| moment.test | 4 | 0.001921s | 0.001807s | 0.001871s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.605295s | 0.706322s | 0.607332s | byte equality observed |
| p_square_quantile.test | 1 | 0.020470s | 0.020497s | 0.019425s | byte equality observed |
| pot_quantile.test | 2 | 0.008197s | 0.009476s | 0.007828s | byte equality observed |
| reference.test | 7 | 0.001941s | 0.001875s | 0.001864s | byte equality observed |
| rolling_count.test | 8 | 0.001912s | 0.001862s | 0.001887s | byte equality observed |
| rolling_mean.test | 8 | 0.001965s | 0.001931s | 0.001933s | byte equality observed |
| rolling_moment.test | 9 | 0.001987s | 0.001923s | 0.001952s | byte equality observed |
| rolling_sum.test | 9 | 0.001907s | 0.001827s | 0.001855s | byte equality observed |
| rolling_variance.test | 8 | 0.001942s | 0.001898s | 0.001890s | byte equality observed |
| skewness.test | 5 | 0.002623s | 0.003224s | 0.002535s | byte equality observed |
| sum.test | 9 | 0.001906s | 0.001840s | 0.001797s | byte equality observed |
| sum_kahan.test | 1 | 0.010977s | 0.019689s | 0.009747s | byte equality observed |
| tail.test | 9 | 0.001891s | 0.001820s | 0.001787s | byte equality observed |
| tail_mean.test | 2 | 0.016641s | 0.019365s | 0.017133s | byte equality observed |
| tail_quantile.test | 1 | 0.020126s | 0.022059s | 0.018312s | byte equality observed |
| tail_variate_means.test | 9 | 0.001807s | 0.001732s | 0.001738s | byte equality observed |
| valarray.test | 10 | 0.001774s | 0.001738s | 0.001701s | byte equality observed |
| variance.test | 8 | 0.001915s | 0.001826s | 0.001817s | byte equality observed |
| vector.test | 8 | 0.001807s | 0.001734s | 0.001711s | byte equality observed |
| weighted_covariance.test | 8 | 0.001826s | 0.001755s | 0.001726s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.015182s | 0.018919s | 0.014947s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.002603s | 0.003710s | 0.002459s | byte equality observed |
| weighted_mean.test | 7 | 0.001771s | 0.001736s | 0.001654s | byte equality observed |
| weighted_median.test | 1 | 0.809200s | 0.860195s | 0.810771s | byte equality observed |
| weighted_moment.test | 10 | 0.001799s | 0.001721s | 0.001679s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.091478s | 0.128139s | 0.086856s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.020839s | 0.025022s | 0.019992s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.020643s | 0.021620s | 0.019729s | byte equality observed |
| weighted_skewness.test | 5 | 0.002626s | 0.003712s | 0.002482s | byte equality observed |
| weighted_sum.test | 9 | 0.001795s | 0.001758s | 0.001687s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.006540s | 0.010963s | 0.005652s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.017660s | 0.018842s | 0.017749s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.018688s | 0.020787s | 0.018875s | byte equality observed |
| weighted_tail_variate_means.test | 8 | 0.001853s | 0.001765s | 0.001713s | byte equality observed |
| weighted_variance.test | 9 | 0.001941s | 0.002032s | 0.001799s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
