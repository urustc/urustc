# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.577079 | 1.678212 | 1.904025 | 0.002244 | 0.002192 | 0.002262 |
| covariance.test | RUN | 1.138080 | 4.407172 | 4.984340 | 0.002297 | 0.002274 | 0.002341 |
| droppable.test | RUN | 0.712978 | 2.328648 | 2.555967 | 0.002429 | 0.002139 | 0.002314 |
| error_of.test | RUN | 0.778231 | 2.212903 | 2.772881 | 0.002179 | 0.002037 | 0.002073 |
| extended_p_square.test | RUN | 0.834949 | 2.909366 | 2.879483 | 0.003580 | 0.003840 | 0.003256 |
| extended_p_square_quantile.test | RUN | 1.082871 | 4.576560 | 4.174583 | 0.007270 | 0.007583 | 0.006402 |
| external_accumulator.test | RUN | 0.706725 | 2.130335 | 2.466064 | 0.002305 | 0.002366 | 0.002205 |
| external_weights.test | RUN | 0.608807 | 1.720354 | 2.035928 | 0.002220 | 0.002173 | 0.002012 |
| kurtosis.test | RUN | 0.923912 | 2.812631 | 3.311985 | 0.003104 | 0.003882 | 0.002794 |
| max.test | RUN | 0.570621 | 1.670202 | 1.855716 | 0.002484 | 0.002406 | 0.002185 |
| mean.test | RUN | 0.784439 | 2.413840 | 2.733322 | 0.002267 | 0.002238 | 0.002184 |
| median.test | RUN | 1.085235 | 4.768172 | 4.202381 | 0.105008 | 0.120226 | 0.105003 |
| min.test | RUN | 0.585964 | 1.674478 | 1.900599 | 0.001962 | 0.002607 | 0.002281 |
| moment.test | RUN | 0.665297 | 1.911342 | 2.181371 | 0.002298 | 0.002356 | 0.002169 |
| p_square_cumul_dist.test | RUN | 0.879678 | 3.362131 | 3.120497 | 0.726247 | 0.899509 | 0.698488 |
| p_square_quantile.test | RUN | 0.781014 | 2.956210 | 2.679026 | 0.022245 | 0.024237 | 0.021665 |
| reference.test | RUN | 0.642348 | 1.875802 | 2.099986 | 0.002016 | 0.002147 | 0.002069 |
| rolling_count.test | RUN | 0.687019 | 1.998652 | 2.328861 | 0.002095 | 0.002306 | 0.002216 |
| rolling_sum.test | RUN | 0.647409 | 2.158462 | 2.350200 | 0.002228 | 0.002410 | 0.002263 |
| rolling_mean.test | RUN | 0.948595 | 3.876810 | 3.779114 | 0.002408 | 0.002485 | 0.002364 |
| rolling_variance.test | RUN | 1.043937 | 4.501329 | 4.329796 | 0.002341 | 0.002440 | 0.002193 |
| rolling_moment.test | RUN | 0.816971 | 2.602990 | 2.879279 | 0.002506 | 0.002259 | 0.002402 |
| skewness.test | RUN | 0.898809 | 2.656560 | 3.151839 | 0.003240 | 0.003946 | 0.003051 |
| sum.test | RUN | 0.608679 | 1.826337 | 2.057534 | 0.002501 | 0.002251 | 0.002336 |
| sum_kahan.test | RUN | 0.655078 | 1.918654 | 2.133967 | 0.011267 | 0.018959 | 0.011370 |
| tail.test | RUN | 0.716340 | 2.723814 | 2.466885 | 0.002110 | 0.002075 | 0.002156 |
| tail_mean.test | RUN | 1.001176 | 3.143911 | 3.657597 | 0.018622 | 0.021363 | 0.019600 |
| tail_quantile.test | RUN | 0.825935 | 2.562229 | 2.774929 | 0.022054 | 0.026162 | 0.020632 |
| variance.test | RUN | 0.781721 | 2.331343 | 2.747381 | 0.002264 | 0.002174 | 0.002244 |
| vector.test | RUN | 0.852486 | 2.842515 | 3.358153 | 0.002028 | 0.002185 | 0.001988 |
| weighted_covariance.test | RUN | 1.128202 | 4.437595 | 4.944777 | 0.001705 | 0.002363 | 0.001995 |
| weighted_extended_p_square.test | RUN | 0.782274 | 2.599949 | 2.546181 | 0.018498 | 0.021313 | 0.017993 |
| weighted_kurtosis.test | RUN | 0.903289 | 2.567543 | 3.130205 | 0.003085 | 0.004272 | 0.003089 |
| weighted_mean.test | RUN | 0.757286 | 2.306880 | 2.686441 | 0.002177 | 0.002142 | 0.002174 |
| weighted_median.test | RUN | 1.005141 | 3.166754 | 3.493233 | 0.982401 | 1.054675 | 0.976725 |
| weighted_moment.test | RUN | 0.621329 | 1.721793 | 2.054566 | 0.002217 | 0.002070 | 0.002082 |
| weighted_p_square_cumul_dist.test | RUN | 0.768147 | 2.558507 | 2.383264 | 0.097855 | 0.143897 | 0.105328 |
| weighted_p_square_quantile.test | RUN | 0.720891 | 2.605823 | 2.296453 | 0.022988 | 0.026913 | 0.021724 |
| weighted_skewness.test | RUN | 0.770905 | 2.488339 | 3.009004 | 0.002560 | 0.004292 | 0.003086 |
| weighted_sum.test | RUN | 0.517895 | 1.469401 | 1.622866 | 0.002127 | 0.002155 | 0.002096 |
| weighted_sum_kahan.test | RUN | 0.561410 | 1.546334 | 1.720546 | 0.006865 | 0.010611 | 0.006764 |
| weighted_variance.test | RUN | 0.958948 | 2.878293 | 3.464984 | 0.002390 | 0.002458 | 0.002410 |
| valarray.test | RUN | 0.840895 | 2.712279 | 3.262844 | 0.002312 | 0.002243 | 0.002131 |
| tail_variate_means.test | RUN | 1.115947 | 4.394534 | 4.443629 | 0.002130 | 0.001950 | 0.002280 |
| pot_quantile.test | RUN | 1.356113 | 4.845581 | 5.384283 | 0.008995 | 0.010165 | 0.008914 |
| weighted_pot_quantile.test | RUN | 1.364769 | 4.794790 | 5.341472 | 0.023359 | 0.026412 | 0.022594 |
| weighted_tail_mean.test | RUN | 1.200623 | 3.781338 | 4.538663 | 0.019655 | 0.021908 | 0.017537 |
| weighted_tail_quantile.test | RUN | 1.186906 | 3.304791 | 3.993211 | 0.015945 | 0.018227 | 0.015406 |
| weighted_tail_variate_means.test | RUN | 1.274254 | 3.925526 | 4.682061 | 0.001558 | 0.001580 | 0.001466 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.178× | 1.185×, 1.171× | 1.004× |
| clang | 0.991× | 0.979×, 1.003× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001955s | 0.002053s | 0.001870s | byte equality observed |
| covariance.test | 1 | 0.001959s | 0.001913s | 0.002016s | byte equality observed |
| droppable.test | 1 | 0.001956s | 0.001953s | 0.001873s | byte equality observed |
| error_of.test | 1 | 0.001907s | 0.001746s | 0.001697s | byte equality observed |
| extended_p_square.test | 5 | 0.002859s | 0.002968s | 0.002803s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006131s | 0.006581s | 0.005927s | byte equality observed |
| external_accumulator.test | 5 | 0.001628s | 0.001586s | 0.001596s | byte equality observed |
| external_weights.test | 7 | 0.001543s | 0.001481s | 0.001484s | byte equality observed |
| kurtosis.test | 6 | 0.002293s | 0.003089s | 0.002314s | byte equality observed |
| max.test | 7 | 0.001583s | 0.001534s | 0.001553s | byte equality observed |
| mean.test | 6 | 0.001608s | 0.001608s | 0.001568s | byte equality observed |
| median.test | 1 | 0.100100s | 0.123377s | 0.098080s | byte equality observed |
| min.test | 7 | 0.001580s | 0.001504s | 0.001533s | byte equality observed |
| moment.test | 4 | 0.001607s | 0.001514s | 0.001552s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.634173s | 0.809364s | 0.628773s | byte equality observed |
| p_square_quantile.test | 1 | 0.021660s | 0.023584s | 0.020747s | byte equality observed |
| pot_quantile.test | 3 | 0.008393s | 0.009406s | 0.008235s | byte equality observed |
| reference.test | 10 | 0.001540s | 0.001524s | 0.001545s | byte equality observed |
| rolling_count.test | 10 | 0.001590s | 0.001545s | 0.001549s | byte equality observed |
| rolling_mean.test | 10 | 0.001665s | 0.001619s | 0.001628s | byte equality observed |
| rolling_moment.test | 10 | 0.001633s | 0.001577s | 0.001590s | byte equality observed |
| rolling_sum.test | 10 | 0.001606s | 0.001532s | 0.001548s | byte equality observed |
| rolling_variance.test | 9 | 0.001671s | 0.001629s | 0.001627s | byte equality observed |
| skewness.test | 5 | 0.002270s | 0.003044s | 0.002384s | byte equality observed |
| sum.test | 9 | 0.001580s | 0.001504s | 0.001532s | byte equality observed |
| sum_kahan.test | 2 | 0.010275s | 0.017276s | 0.010705s | byte equality observed |
| tail.test | 8 | 0.001580s | 0.001561s | 0.001514s | byte equality observed |
| tail_mean.test | 2 | 0.017961s | 0.019341s | 0.018712s | byte equality observed |
| tail_quantile.test | 1 | 0.021199s | 0.024005s | 0.020546s | byte equality observed |
| tail_variate_means.test | 7 | 0.001593s | 0.001477s | 0.001523s | byte equality observed |
| valarray.test | 10 | 0.001540s | 0.001495s | 0.001458s | byte equality observed |
| variance.test | 10 | 0.001594s | 0.001566s | 0.001568s | byte equality observed |
| vector.test | 10 | 0.001536s | 0.001514s | 0.001475s | byte equality observed |
| weighted_covariance.test | 10 | 0.001520s | 0.001468s | 0.001501s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017680s | 0.021031s | 0.015022s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.002365s | 0.003599s | 0.002432s | byte equality observed |
| weighted_mean.test | 9 | 0.001488s | 0.001466s | 0.001457s | byte equality observed |
| weighted_median.test | 1 | 0.858059s | 0.931831s | 0.866767s | byte equality observed |
| weighted_moment.test | 10 | 0.001483s | 0.001442s | 0.001447s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.101187s | 0.136754s | 0.103936s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021655s | 0.026372s | 0.022073s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021596s | 0.023288s | 0.021406s | byte equality observed |
| weighted_skewness.test | 5 | 0.002291s | 0.003548s | 0.002442s | byte equality observed |
| weighted_sum.test | 10 | 0.001461s | 0.001429s | 0.001439s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005762s | 0.009333s | 0.005781s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.018531s | 0.020068s | 0.018707s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.019418s | 0.022762s | 0.019110s | byte equality observed |
| weighted_tail_variate_means.test | 10 | 0.001513s | 0.001503s | 0.001492s | byte equality observed |
| weighted_variance.test | 10 | 0.001636s | 0.001791s | 0.001624s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
