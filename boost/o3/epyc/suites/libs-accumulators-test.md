# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.757132 | 1.986700 | 2.387486 | 0.003510 | 0.003554 | 0.003078 |
| covariance.test | RUN | 1.420569 | 5.269883 | 6.229458 | 0.003467 | 0.003530 | 0.003492 |
| droppable.test | RUN | 0.893960 | 2.771695 | 3.233672 | 0.004518 | 0.003593 | 0.003574 |
| error_of.test | RUN | 0.976852 | 2.697544 | 3.556657 | 0.003283 | 0.003251 | 0.003238 |
| extended_p_square.test | RUN | 1.045100 | 3.384676 | 3.637420 | 0.004960 | 0.005098 | 0.004393 |
| extended_p_square_quantile.test | RUN | 1.293278 | 5.234006 | 5.156438 | 0.009159 | 0.009331 | 0.008187 |
| external_accumulator.test | RUN | 0.884074 | 2.672015 | 3.166570 | 0.003384 | 0.003618 | 0.003446 |
| external_weights.test | RUN | 0.779133 | 1.996477 | 2.515073 | 0.003025 | 0.003061 | 0.003141 |
| kurtosis.test | RUN | 1.181224 | 3.297891 | 4.276423 | 0.004332 | 0.005225 | 0.004302 |
| max.test | RUN | 0.758994 | 1.885257 | 2.337995 | 0.003389 | 0.003248 | 0.003299 |
| mean.test | RUN | 0.959518 | 2.843876 | 3.442188 | 0.003613 | 0.003342 | 0.003309 |
| median.test | RUN | 1.310460 | 5.408253 | 5.229378 | 0.129034 | 0.135953 | 0.110090 |
| min.test | RUN | 0.731978 | 2.006561 | 2.329562 | 0.003388 | 0.003483 | 0.002802 |
| moment.test | RUN | 0.834068 | 2.255384 | 2.802504 | 0.003569 | 0.003447 | 0.003496 |
| p_square_cumul_dist.test | RUN | 1.096727 | 3.873974 | 3.921531 | 0.904569 | 1.038870 | 0.812267 |
| p_square_quantile.test | RUN | 0.983549 | 3.466911 | 3.379867 | 0.025982 | 0.026527 | 0.024848 |
| reference.test | RUN | 0.844215 | 2.154238 | 2.816846 | 0.003379 | 0.003169 | 0.003537 |
| rolling_count.test | RUN | 0.880710 | 2.448832 | 2.906879 | 0.003263 | 0.003353 | 0.003417 |
| rolling_sum.test | RUN | 0.825705 | 2.398731 | 2.662592 | 0.003512 | 0.003420 | 0.003341 |
| rolling_mean.test | RUN | 1.156132 | 4.462897 | 4.746527 | 0.003587 | 0.003584 | 0.003770 |
| rolling_variance.test | RUN | 1.309810 | 5.176289 | 5.375460 | 0.003510 | 0.003347 | 0.003312 |
| rolling_moment.test | RUN | 1.026242 | 3.078955 | 3.523868 | 0.003410 | 0.003728 | 0.003330 |
| skewness.test | RUN | 1.146705 | 3.116019 | 3.922402 | 0.004452 | 0.005142 | 0.004378 |
| sum.test | RUN | 0.761408 | 2.184031 | 2.599926 | 0.003404 | 0.003518 | 0.003316 |
| sum_kahan.test | RUN | 0.840006 | 2.317424 | 2.709084 | 0.017126 | 0.027817 | 0.017201 |
| tail.test | RUN | 0.901150 | 3.195900 | 3.138199 | 0.003135 | 0.003509 | 0.003246 |
| tail_mean.test | RUN | 1.268352 | 3.722239 | 4.541405 | 0.021126 | 0.026245 | 0.022231 |
| tail_quantile.test | RUN | 1.033794 | 2.996037 | 3.570673 | 0.024334 | 0.026993 | 0.023757 |
| variance.test | RUN | 0.995976 | 2.757589 | 3.434274 | 0.003445 | 0.003425 | 0.003422 |
| vector.test | RUN | 1.072306 | 3.333596 | 4.174920 | 0.003244 | 0.003242 | 0.003161 |
| weighted_covariance.test | RUN | 1.390040 | 5.245588 | 6.414724 | 0.002988 | 0.003342 | 0.002984 |
| weighted_extended_p_square.test | RUN | 0.979591 | 3.035457 | 3.181625 | 0.022302 | 0.024711 | 0.020570 |
| weighted_kurtosis.test | RUN | 1.147464 | 3.083529 | 3.987986 | 0.004128 | 0.005728 | 0.004214 |
| weighted_mean.test | RUN | 0.949061 | 2.753689 | 3.441884 | 0.003112 | 0.003226 | 0.003307 |
| weighted_median.test | RUN | 1.251670 | 3.701210 | 4.439535 | 1.072121 | 1.195328 | 1.101593 |
| weighted_moment.test | RUN | 0.815547 | 2.019647 | 2.615945 | 0.002910 | 0.003212 | 0.003176 |
| weighted_p_square_cumul_dist.test | RUN | 0.961792 | 3.063411 | 3.211584 | 0.123333 | 0.178960 | 0.109512 |
| weighted_p_square_quantile.test | RUN | 0.898291 | 3.025625 | 2.685711 | 0.027097 | 0.031234 | 0.026267 |
| weighted_skewness.test | RUN | 1.082036 | 2.961078 | 3.873125 | 0.004289 | 0.005488 | 0.004242 |
| weighted_sum.test | RUN | 0.593087 | 1.695691 | 2.103733 | 0.002899 | 0.003172 | 0.002929 |
| weighted_sum_kahan.test | RUN | 0.717485 | 1.803183 | 2.238658 | 0.009777 | 0.015259 | 0.010057 |
| weighted_variance.test | RUN | 1.212814 | 3.449277 | 4.438168 | 0.003376 | 0.003635 | 0.003422 |
| valarray.test | RUN | 1.119290 | 3.300667 | 4.032917 | 0.003172 | 0.003282 | 0.003141 |
| tail_variate_means.test | RUN | 1.399137 | 5.000437 | 5.565575 | 0.003317 | 0.003240 | 0.003048 |
| pot_quantile.test | RUN | 1.768839 | 5.581223 | 6.749173 | 0.011425 | 0.012992 | 0.010955 |
| weighted_pot_quantile.test | RUN | 1.746103 | 5.407520 | 6.785717 | 0.026598 | 0.023111 | 0.025392 |
| weighted_tail_mean.test | RUN | 1.568272 | 4.448127 | 5.726010 | 0.021151 | 0.029060 | 0.022808 |
| weighted_tail_quantile.test | RUN | 1.549385 | 4.030773 | 5.203539 | 0.018801 | 0.022494 | 0.019576 |
| weighted_tail_variate_means.test | RUN | 1.630779 | 4.983363 | 6.011286 | 0.002484 | 0.002367 | 0.002339 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.180× | 1.183×, 1.177× | 1.002× |
| clang | 0.968× | 0.975×, 0.961× | 0.982× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002623s | 0.002432s | 0.002616s | byte equality observed |
| covariance.test | 1 | 0.002667s | 0.002494s | 0.002561s | byte equality observed |
| droppable.test | 1 | 0.002453s | 0.002484s | 0.002365s | byte equality observed |
| error_of.test | 1 | 0.002378s | 0.002366s | 0.002470s | byte equality observed |
| extended_p_square.test | 4 | 0.003688s | 0.003728s | 0.003410s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.007253s | 0.007829s | 0.006386s | byte equality observed |
| external_accumulator.test | 6 | 0.002262s | 0.002197s | 0.002080s | byte equality observed |
| external_weights.test | 4 | 0.002083s | 0.001993s | 0.002003s | byte equality observed |
| kurtosis.test | 4 | 0.003195s | 0.003772s | 0.002916s | byte equality observed |
| max.test | 6 | 0.002114s | 0.002062s | 0.002093s | byte equality observed |
| mean.test | 7 | 0.002165s | 0.002127s | 0.002136s | byte equality observed |
| median.test | 1 | 0.123153s | 0.155676s | 0.108726s | byte equality observed |
| min.test | 6 | 0.002142s | 0.002139s | 0.002127s | byte equality observed |
| moment.test | 4 | 0.002134s | 0.001927s | 0.002138s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.804317s | 0.995448s | 0.750612s | byte equality observed |
| p_square_quantile.test | 1 | 0.026034s | 0.025180s | 0.024512s | byte equality observed |
| pot_quantile.test | 2 | 0.010121s | 0.011492s | 0.009800s | byte equality observed |
| reference.test | 6 | 0.002229s | 0.002139s | 0.002144s | byte equality observed |
| rolling_count.test | 8 | 0.002206s | 0.002061s | 0.002132s | byte equality observed |
| rolling_mean.test | 8 | 0.002246s | 0.002165s | 0.002200s | byte equality observed |
| rolling_moment.test | 8 | 0.002260s | 0.002171s | 0.002183s | byte equality observed |
| rolling_sum.test | 7 | 0.002159s | 0.002090s | 0.002139s | byte equality observed |
| rolling_variance.test | 6 | 0.002268s | 0.002115s | 0.002208s | byte equality observed |
| skewness.test | 4 | 0.003150s | 0.003752s | 0.003196s | byte equality observed |
| sum.test | 6 | 0.002175s | 0.002100s | 0.002029s | byte equality observed |
| sum_kahan.test | 1 | 0.015820s | 0.026555s | 0.015634s | byte equality observed |
| tail.test | 8 | 0.002212s | 0.002050s | 0.002118s | byte equality observed |
| tail_mean.test | 1 | 0.020455s | 0.022430s | 0.021108s | byte equality observed |
| tail_quantile.test | 1 | 0.023156s | 0.026677s | 0.023039s | byte equality observed |
| tail_variate_means.test | 7 | 0.002122s | 0.001968s | 0.002053s | byte equality observed |
| valarray.test | 5 | 0.002073s | 0.001967s | 0.001990s | byte equality observed |
| variance.test | 8 | 0.002191s | 0.002103s | 0.002124s | byte equality observed |
| vector.test | 8 | 0.002052s | 0.002061s | 0.001982s | byte equality observed |
| weighted_covariance.test | 9 | 0.002063s | 0.002028s | 0.001998s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.021950s | 0.022708s | 0.018540s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.003219s | 0.004229s | 0.003059s | byte equality observed |
| weighted_mean.test | 8 | 0.002036s | 0.002007s | 0.001962s | byte equality observed |
| weighted_median.test | 1 | 0.983509s | 1.124677s | 1.010395s | byte equality observed |
| weighted_moment.test | 8 | 0.002017s | 0.001960s | 0.001966s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.130872s | 0.142881s | 0.112994s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.026433s | 0.033418s | 0.025786s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.024955s | 0.026939s | 0.023910s | byte equality observed |
| weighted_skewness.test | 4 | 0.003237s | 0.004319s | 0.003170s | byte equality observed |
| weighted_sum.test | 8 | 0.002003s | 0.001955s | 0.001945s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.008876s | 0.013996s | 0.008743s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.020028s | 0.022624s | 0.020688s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.021571s | 0.025617s | 0.021595s | byte equality observed |
| weighted_tail_variate_means.test | 6 | 0.002120s | 0.001986s | 0.002025s | byte equality observed |
| weighted_variance.test | 8 | 0.002205s | 0.002349s | 0.002164s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
