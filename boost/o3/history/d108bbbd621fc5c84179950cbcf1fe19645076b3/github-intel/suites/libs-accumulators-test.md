# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.742389 | 2.278370 | 2.388268 | 0.002745 | 0.002972 | 0.002481 |
| covariance.test | RUN | 1.453851 | 5.855421 | 6.239402 | 0.002666 | 0.002887 | 0.002788 |
| droppable.test | RUN | 0.895413 | 3.085291 | 3.240679 | 0.002773 | 0.002922 | 0.002691 |
| error_of.test | RUN | 0.971512 | 3.002840 | 3.486139 | 0.002500 | 0.002610 | 0.002484 |
| extended_p_square.test | RUN | 1.097363 | 3.891674 | 3.697992 | 0.004653 | 0.004934 | 0.004136 |
| extended_p_square_quantile.test | RUN | 1.360816 | 5.974227 | 5.192293 | 0.009212 | 0.009158 | 0.008264 |
| external_accumulator.test | RUN | 0.864409 | 2.920965 | 3.105483 | 0.002850 | 0.002839 | 0.002612 |
| external_weights.test | RUN | 0.793806 | 2.260047 | 2.477163 | 0.002604 | 0.002686 | 0.002502 |
| kurtosis.test | RUN | 1.187131 | 3.695139 | 4.237706 | 0.003776 | 0.004636 | 0.003754 |
| max.test | RUN | 0.752375 | 2.222340 | 2.344444 | 0.002800 | 0.002899 | 0.002630 |
| mean.test | RUN | 0.965075 | 3.170389 | 3.475333 | 0.002743 | 0.002986 | 0.002692 |
| median.test | RUN | 1.357322 | 6.151893 | 5.185386 | 0.149516 | 0.150308 | 0.127486 |
| min.test | RUN | 0.741326 | 2.205649 | 2.360071 | 0.002589 | 0.002811 | 0.002614 |
| moment.test | RUN | 0.832011 | 2.616603 | 2.855672 | 0.002601 | 0.002737 | 0.002557 |
| p_square_cumul_dist.test | RUN | 1.132716 | 4.434102 | 3.890359 | 1.013245 | 1.111610 | 0.902143 |
| p_square_quantile.test | RUN | 1.029565 | 3.991981 | 3.304862 | 0.029942 | 0.031608 | 0.026596 |
| reference.test | RUN | 0.858555 | 2.458704 | 2.792409 | 0.002813 | 0.002797 | 0.002357 |
| rolling_count.test | RUN | 0.901993 | 2.864179 | 2.915441 | 0.002689 | 0.002783 | 0.002525 |
| rolling_sum.test | RUN | 0.867095 | 2.855591 | 2.723291 | 0.002856 | 0.002852 | 0.002555 |
| rolling_mean.test | RUN | 1.162506 | 5.127840 | 4.692626 | 0.002929 | 0.002893 | 0.002828 |
| rolling_variance.test | RUN | 1.294327 | 5.870782 | 5.348825 | 0.002750 | 0.003141 | 0.002715 |
| rolling_moment.test | RUN | 1.079137 | 3.412228 | 3.603749 | 0.002882 | 0.002859 | 0.002702 |
| skewness.test | RUN | 1.101067 | 3.527094 | 3.913313 | 0.003498 | 0.004866 | 0.003448 |
| sum.test | RUN | 0.773833 | 2.467809 | 2.608661 | 0.002497 | 0.002902 | 0.002553 |
| sum_kahan.test | RUN | 0.846600 | 2.594132 | 2.656878 | 0.013162 | 0.022021 | 0.012362 |
| tail.test | RUN | 0.923969 | 3.616354 | 3.062125 | 0.003107 | 0.002933 | 0.002559 |
| tail_mean.test | RUN | 1.262269 | 4.130048 | 4.482933 | 0.024198 | 0.025176 | 0.024064 |
| tail_quantile.test | RUN | 1.056953 | 3.408706 | 3.502968 | 0.028629 | 0.031418 | 0.024607 |
| variance.test | RUN | 0.998989 | 3.091319 | 3.359853 | 0.002680 | 0.002767 | 0.002497 |
| vector.test | RUN | 1.106252 | 3.732789 | 4.130651 | 0.002920 | 0.002934 | 0.002426 |
| weighted_covariance.test | RUN | 1.488100 | 5.770651 | 6.156386 | 0.002428 | 0.002802 | 0.002421 |
| weighted_extended_p_square.test | RUN | 0.972662 | 3.374262 | 3.201025 | 0.023171 | 0.025643 | 0.019936 |
| weighted_kurtosis.test | RUN | 1.115881 | 3.385904 | 3.903555 | 0.003554 | 0.005303 | 0.003208 |
| weighted_mean.test | RUN | 0.979477 | 3.054429 | 3.339450 | 0.002497 | 0.002639 | 0.002349 |
| weighted_median.test | RUN | 1.239580 | 4.127804 | 4.437439 | 1.275625 | 1.341349 | 1.232142 |
| weighted_moment.test | RUN | 0.777306 | 2.306827 | 2.558221 | 0.002401 | 0.002891 | 0.002474 |
| weighted_p_square_cumul_dist.test | RUN | 0.983298 | 3.508706 | 3.187428 | 0.137263 | 0.146240 | 0.124217 |
| weighted_p_square_quantile.test | RUN | 0.914970 | 3.434786 | 2.703564 | 0.029068 | 0.034345 | 0.026810 |
| weighted_skewness.test | RUN | 0.980372 | 3.012204 | 3.764024 | 0.003312 | 0.005186 | 0.003326 |
| weighted_sum.test | RUN | 0.663262 | 1.946705 | 2.024635 | 0.002718 | 0.002386 | 0.002504 |
| weighted_sum_kahan.test | RUN | 0.707095 | 2.050621 | 2.204497 | 0.008216 | 0.012415 | 0.007230 |
| weighted_variance.test | RUN | 1.174633 | 3.761268 | 4.247335 | 0.002811 | 0.003142 | 0.002869 |
| valarray.test | RUN | 1.102277 | 3.533326 | 3.994770 | 0.002508 | 0.002685 | 0.002417 |
| tail_variate_means.test | RUN | 1.432825 | 5.473980 | 5.510015 | 0.002589 | 0.002786 | 0.002351 |
| pot_quantile.test | RUN | 1.749691 | 6.087334 | 6.594689 | 0.012498 | 0.013906 | 0.011542 |
| weighted_pot_quantile.test | RUN | 1.742430 | 6.019551 | 6.606285 | 0.027880 | 0.034536 | 0.028617 |
| weighted_tail_mean.test | RUN | 1.509299 | 4.841110 | 5.505869 | 0.023558 | 0.025985 | 0.018741 |
| weighted_tail_quantile.test | RUN | 1.475022 | 4.209777 | 5.052387 | 0.018894 | 0.021785 | 0.017827 |
| weighted_tail_variate_means.test | RUN | 1.630879 | 4.898637 | 5.714233 | 0.001849 | 0.001868 | 0.001688 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.128× | 1.127×, 1.130× | 0.999× |
| clang | 0.952× | 0.964×, 0.941× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002224s | 0.002255s | 0.002229s | byte equality observed |
| covariance.test | 1 | 0.002410s | 0.002342s | 0.002315s | byte equality observed |
| droppable.test | 1 | 0.002308s | 0.002302s | 0.002446s | byte equality observed |
| error_of.test | 1 | 0.002295s | 0.002292s | 0.002332s | byte equality observed |
| extended_p_square.test | 5 | 0.003612s | 0.003828s | 0.003380s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.007619s | 0.008175s | 0.007066s | byte equality observed |
| external_accumulator.test | 5 | 0.002023s | 0.001993s | 0.002004s | byte equality observed |
| external_weights.test | 8 | 0.001931s | 0.001964s | 0.001850s | byte equality observed |
| kurtosis.test | 5 | 0.002903s | 0.003919s | 0.003050s | byte equality observed |
| max.test | 6 | 0.002049s | 0.001971s | 0.001963s | byte equality observed |
| mean.test | 7 | 0.002095s | 0.002041s | 0.001990s | byte equality observed |
| median.test | 1 | 0.142446s | 0.145902s | 0.126395s | byte equality observed |
| min.test | 6 | 0.002072s | 0.002033s | 0.001998s | byte equality observed |
| moment.test | 5 | 0.002047s | 0.002013s | 0.002018s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.842003s | 0.990515s | 0.772625s | byte equality observed |
| p_square_quantile.test | 1 | 0.029870s | 0.031449s | 0.027128s | byte equality observed |
| pot_quantile.test | 2 | 0.010531s | 0.012047s | 0.010558s | byte equality observed |
| reference.test | 9 | 0.001998s | 0.002042s | 0.001952s | byte equality observed |
| rolling_count.test | 9 | 0.002046s | 0.002054s | 0.001998s | byte equality observed |
| rolling_mean.test | 8 | 0.002143s | 0.002116s | 0.002020s | byte equality observed |
| rolling_moment.test | 9 | 0.002110s | 0.002081s | 0.002049s | byte equality observed |
| rolling_sum.test | 7 | 0.002059s | 0.002047s | 0.001950s | byte equality observed |
| rolling_variance.test | 8 | 0.002159s | 0.002196s | 0.002015s | byte equality observed |
| skewness.test | 5 | 0.003068s | 0.004091s | 0.002990s | byte equality observed |
| sum.test | 9 | 0.002032s | 0.001981s | 0.001989s | byte equality observed |
| sum_kahan.test | 1 | 0.013186s | 0.022101s | 0.012952s | byte equality observed |
| tail.test | 9 | 0.002049s | 0.001957s | 0.001939s | byte equality observed |
| tail_mean.test | 1 | 0.022927s | 0.022844s | 0.022878s | byte equality observed |
| tail_quantile.test | 1 | 0.026237s | 0.029607s | 0.024940s | byte equality observed |
| tail_variate_means.test | 3 | 0.002064s | 0.002022s | 0.001961s | byte equality observed |
| valarray.test | 4 | 0.001998s | 0.001998s | 0.001996s | byte equality observed |
| variance.test | 8 | 0.002059s | 0.002017s | 0.001976s | byte equality observed |
| vector.test | 9 | 0.001931s | 0.001975s | 0.001890s | byte equality observed |
| weighted_covariance.test | 8 | 0.001912s | 0.001896s | 0.001886s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.023295s | 0.024875s | 0.020584s | byte equality observed |
| weighted_kurtosis.test | 3 | 0.003144s | 0.004635s | 0.003153s | byte equality observed |
| weighted_mean.test | 9 | 0.001942s | 0.001916s | 0.001841s | byte equality observed |
| weighted_median.test | 1 | 1.093789s | 1.184354s | 1.090207s | byte equality observed |
| weighted_moment.test | 8 | 0.001873s | 0.001929s | 0.001796s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.137481s | 0.183721s | 0.125277s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.028699s | 0.034041s | 0.027050s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.026867s | 0.029309s | 0.025681s | byte equality observed |
| weighted_skewness.test | 5 | 0.002934s | 0.004498s | 0.003048s | byte equality observed |
| weighted_sum.test | 8 | 0.001883s | 0.001893s | 0.001822s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.007078s | 0.011964s | 0.007098s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.023072s | 0.023996s | 0.024243s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.023750s | 0.027473s | 0.024253s | byte equality observed |
| weighted_tail_variate_means.test | 9 | 0.001963s | 0.001939s | 0.001911s | byte equality observed |
| weighted_variance.test | 8 | 0.002155s | 0.002365s | 0.002082s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
