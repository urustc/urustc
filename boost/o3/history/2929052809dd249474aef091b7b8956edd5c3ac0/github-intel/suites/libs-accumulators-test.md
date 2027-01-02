# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.579495 | 1.727126 | 1.905994 | 0.002612 | 0.002371 | 0.002082 |
| covariance.test | RUN | 1.176083 | 4.593805 | 5.057974 | 0.002332 | 0.002103 | 0.002353 |
| droppable.test | RUN | 0.723789 | 2.327496 | 2.664354 | 0.002465 | 0.001948 | 0.002497 |
| error_of.test | RUN | 0.804637 | 2.264403 | 2.962356 | 0.002257 | 0.002090 | 0.002412 |
| extended_p_square.test | RUN | 0.848016 | 2.956990 | 2.997263 | 0.004085 | 0.003713 | 0.003697 |
| extended_p_square_quantile.test | RUN | 1.106237 | 4.688475 | 4.316544 | 0.007592 | 0.007784 | 0.006744 |
| external_accumulator.test | RUN | 0.704275 | 2.208597 | 2.626585 | 0.002248 | 0.002224 | 0.002275 |
| external_weights.test | RUN | 0.621719 | 1.712340 | 2.048655 | 0.002560 | 0.002046 | 0.002351 |
| kurtosis.test | RUN | 0.950735 | 2.824086 | 3.513465 | 0.003316 | 0.003922 | 0.003226 |
| max.test | RUN | 0.582675 | 1.675869 | 1.923617 | 0.002696 | 0.002220 | 0.002466 |
| mean.test | RUN | 0.788628 | 2.394407 | 2.823151 | 0.002497 | 0.002221 | 0.002385 |
| median.test | RUN | 1.092772 | 4.829157 | 4.376102 | 0.111913 | 0.120819 | 0.102368 |
| min.test | RUN | 0.592468 | 1.693664 | 1.885323 | 0.002254 | 0.002313 | 0.002560 |
| moment.test | RUN | 0.684118 | 1.897993 | 2.353019 | 0.002380 | 0.002416 | 0.002089 |
| p_square_cumul_dist.test | RUN | 0.900280 | 3.415105 | 3.225725 | 0.814339 | 0.905021 | 0.713272 |
| p_square_quantile.test | RUN | 0.780758 | 3.007238 | 2.728125 | 0.021550 | 0.024121 | 0.021818 |
| reference.test | RUN | 0.671274 | 1.909004 | 2.273317 | 0.002502 | 0.002357 | 0.002301 |
| rolling_count.test | RUN | 0.699823 | 2.085988 | 2.335881 | 0.002298 | 0.002362 | 0.002312 |
| rolling_sum.test | RUN | 0.646587 | 2.220515 | 2.231906 | 0.002634 | 0.002320 | 0.002420 |
| rolling_mean.test | RUN | 0.970449 | 3.993642 | 3.909178 | 0.002453 | 0.002282 | 0.002434 |
| rolling_variance.test | RUN | 1.071115 | 4.675438 | 4.522076 | 0.002600 | 0.002380 | 0.002333 |
| rolling_moment.test | RUN | 0.829269 | 2.651719 | 2.920675 | 0.002641 | 0.002426 | 0.002367 |
| skewness.test | RUN | 0.902036 | 2.704420 | 3.268210 | 0.003421 | 0.003886 | 0.003112 |
| sum.test | RUN | 0.608093 | 1.891418 | 2.166938 | 0.002014 | 0.002369 | 0.002410 |
| sum_kahan.test | RUN | 0.660087 | 1.971742 | 2.227857 | 0.011765 | 0.019168 | 0.011491 |
| tail.test | RUN | 0.737270 | 2.811825 | 2.547985 | 0.002506 | 0.002522 | 0.002439 |
| tail_mean.test | RUN | 1.017859 | 3.266613 | 3.764476 | 0.019622 | 0.021965 | 0.019569 |
| tail_quantile.test | RUN | 0.831740 | 2.683939 | 2.857828 | 0.022089 | 0.026693 | 0.020966 |
| variance.test | RUN | 0.792318 | 2.363350 | 2.850909 | 0.002438 | 0.002534 | 0.002445 |
| vector.test | RUN | 0.895079 | 2.928432 | 3.484064 | 0.002381 | 0.002292 | 0.002339 |
| weighted_covariance.test | RUN | 1.190741 | 4.584736 | 5.238020 | 0.002295 | 0.002224 | 0.002033 |
| weighted_extended_p_square.test | RUN | 0.788628 | 2.686747 | 2.577131 | 0.019530 | 0.021654 | 0.016390 |
| weighted_kurtosis.test | RUN | 0.915569 | 2.619634 | 3.229055 | 0.003567 | 0.004444 | 0.003165 |
| weighted_mean.test | RUN | 0.781198 | 2.354987 | 2.777598 | 0.002402 | 0.002292 | 0.002196 |
| weighted_median.test | RUN | 1.031842 | 3.231908 | 3.649396 | 1.004973 | 1.055926 | 0.972833 |
| weighted_moment.test | RUN | 0.630800 | 1.756514 | 2.131174 | 0.002509 | 0.002154 | 0.002017 |
| weighted_p_square_cumul_dist.test | RUN | 0.787592 | 2.708460 | 2.603140 | 0.110267 | 0.134502 | 0.095211 |
| weighted_p_square_quantile.test | RUN | 0.746487 | 2.484048 | 2.340844 | 0.025235 | 0.026481 | 0.022884 |
| weighted_skewness.test | RUN | 0.892945 | 2.556291 | 2.834819 | 0.003566 | 0.004355 | 0.002954 |
| weighted_sum.test | RUN | 0.462731 | 1.481194 | 1.667111 | 0.002143 | 0.002300 | 0.002132 |
| weighted_sum_kahan.test | RUN | 0.573121 | 1.600306 | 1.755901 | 0.006931 | 0.010342 | 0.006732 |
| weighted_variance.test | RUN | 0.935816 | 2.914789 | 3.562789 | 0.002742 | 0.002852 | 0.002420 |
| valarray.test | RUN | 0.911632 | 2.760930 | 3.301721 | 0.002458 | 0.002057 | 0.002146 |
| tail_variate_means.test | RUN | 1.187822 | 4.446547 | 4.581359 | 0.002288 | 0.002320 | 0.002228 |
| pot_quantile.test | RUN | 1.428270 | 4.971573 | 5.527125 | 0.009540 | 0.010989 | 0.009393 |
| weighted_pot_quantile.test | RUN | 1.430109 | 4.897679 | 5.441294 | 0.023959 | 0.026846 | 0.022603 |
| weighted_tail_mean.test | RUN | 1.243304 | 3.863496 | 4.526108 | 0.019973 | 0.021657 | 0.015698 |
| weighted_tail_quantile.test | RUN | 1.235539 | 3.393775 | 4.223407 | 0.015932 | 0.018281 | 0.015720 |
| weighted_tail_variate_means.test | RUN | 1.368209 | 3.873314 | 4.812605 | 0.001748 | 0.001505 | 0.001789 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.117× | 1.109×, 1.125× | 0.993× |
| clang | 0.944× | 0.941×, 0.948× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001952s | 0.001994s | 0.001832s | byte equality observed |
| covariance.test | 1 | 0.001900s | 0.002090s | 0.002089s | byte equality observed |
| droppable.test | 1 | 0.001965s | 0.001793s | 0.001878s | byte equality observed |
| error_of.test | 1 | 0.001966s | 0.001811s | 0.001874s | byte equality observed |
| extended_p_square.test | 6 | 0.002904s | 0.003005s | 0.002867s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006346s | 0.006632s | 0.006021s | byte equality observed |
| external_accumulator.test | 8 | 0.001623s | 0.001606s | 0.001566s | byte equality observed |
| external_weights.test | 6 | 0.001549s | 0.001502s | 0.001486s | byte equality observed |
| kurtosis.test | 4 | 0.002362s | 0.003172s | 0.002321s | byte equality observed |
| max.test | 9 | 0.001628s | 0.001600s | 0.001590s | byte equality observed |
| mean.test | 7 | 0.001614s | 0.001588s | 0.001594s | byte equality observed |
| median.test | 1 | 0.107952s | 0.123549s | 0.097211s | byte equality observed |
| min.test | 10 | 0.001596s | 0.001552s | 0.001545s | byte equality observed |
| moment.test | 8 | 0.001603s | 0.001539s | 0.001560s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.692423s | 0.791810s | 0.618440s | byte equality observed |
| p_square_quantile.test | 1 | 0.021084s | 0.023560s | 0.020956s | byte equality observed |
| pot_quantile.test | 2 | 0.008474s | 0.009622s | 0.008297s | byte equality observed |
| reference.test | 8 | 0.001586s | 0.001549s | 0.001582s | byte equality observed |
| rolling_count.test | 9 | 0.001613s | 0.001548s | 0.001574s | byte equality observed |
| rolling_mean.test | 10 | 0.001675s | 0.001656s | 0.001671s | byte equality observed |
| rolling_moment.test | 10 | 0.001657s | 0.001631s | 0.001632s | byte equality observed |
| rolling_sum.test | 10 | 0.001601s | 0.001597s | 0.001582s | byte equality observed |
| rolling_variance.test | 10 | 0.001676s | 0.001639s | 0.001658s | byte equality observed |
| skewness.test | 6 | 0.002375s | 0.003045s | 0.002377s | byte equality observed |
| sum.test | 10 | 0.001576s | 0.001560s | 0.001551s | byte equality observed |
| sum_kahan.test | 2 | 0.010551s | 0.017926s | 0.010941s | byte equality observed |
| tail.test | 10 | 0.001568s | 0.001515s | 0.001521s | byte equality observed |
| tail_mean.test | 2 | 0.018140s | 0.018702s | 0.018901s | byte equality observed |
| tail_quantile.test | 1 | 0.021345s | 0.022564s | 0.021298s | byte equality observed |
| tail_variate_means.test | 9 | 0.001569s | 0.001566s | 0.001479s | byte equality observed |
| valarray.test | 10 | 0.001574s | 0.001506s | 0.001535s | byte equality observed |
| variance.test | 10 | 0.001619s | 0.001600s | 0.001578s | byte equality observed |
| vector.test | 9 | 0.001545s | 0.001535s | 0.001532s | byte equality observed |
| weighted_covariance.test | 9 | 0.001544s | 0.001514s | 0.001516s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017504s | 0.020409s | 0.015881s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.002427s | 0.003614s | 0.002427s | byte equality observed |
| weighted_mean.test | 10 | 0.001526s | 0.001495s | 0.001480s | byte equality observed |
| weighted_median.test | 1 | 0.878851s | 0.932090s | 0.865545s | byte equality observed |
| weighted_moment.test | 10 | 0.001516s | 0.001472s | 0.001460s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.108676s | 0.143307s | 0.101895s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.023783s | 0.027117s | 0.021728s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.022114s | 0.023752s | 0.021339s | byte equality observed |
| weighted_skewness.test | 5 | 0.002479s | 0.003686s | 0.002433s | byte equality observed |
| weighted_sum.test | 10 | 0.001494s | 0.001460s | 0.001433s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005812s | 0.009402s | 0.005787s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.018105s | 0.019267s | 0.018845s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.019099s | 0.022004s | 0.018939s | byte equality observed |
| weighted_tail_variate_means.test | 10 | 0.001558s | 0.001503s | 0.001534s | byte equality observed |
| weighted_variance.test | 10 | 0.001691s | 0.001843s | 0.001660s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
