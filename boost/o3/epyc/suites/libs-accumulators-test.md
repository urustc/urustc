# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.713263 | 2.004354 | 2.302855 | 0.003482 | 0.003317 | 0.003189 |
| covariance.test | RUN | 1.411330 | 5.090970 | 5.985239 | 0.003464 | 0.003667 | 0.003386 |
| droppable.test | RUN | 0.892784 | 2.681540 | 3.159320 | 0.003240 | 0.003316 | 0.003481 |
| error_of.test | RUN | 0.957700 | 2.672460 | 3.474957 | 0.003209 | 0.003334 | 0.003305 |
| extended_p_square.test | RUN | 1.039169 | 3.289880 | 3.532392 | 0.005015 | 0.005062 | 0.004715 |
| extended_p_square_quantile.test | RUN | 1.319203 | 5.002072 | 5.021238 | 0.008393 | 0.009379 | 0.007949 |
| external_accumulator.test | RUN | 0.884871 | 2.570374 | 3.063278 | 0.003499 | 0.003383 | 0.003469 |
| external_weights.test | RUN | 0.760252 | 2.030508 | 2.402437 | 0.002968 | 0.003037 | 0.002998 |
| kurtosis.test | RUN | 1.174515 | 3.277877 | 4.117588 | 0.004925 | 0.005349 | 0.003636 |
| max.test | RUN | 0.715772 | 1.876051 | 2.276401 | 0.003279 | 0.003249 | 0.003279 |
| mean.test | RUN | 0.979453 | 2.818414 | 3.349226 | 0.003384 | 0.003306 | 0.003064 |
| median.test | RUN | 1.301847 | 5.264710 | 4.997662 | 0.110646 | 0.133330 | 0.113711 |
| min.test | RUN | 0.737716 | 1.974759 | 2.271865 | 0.003368 | 0.003432 | 0.003325 |
| moment.test | RUN | 0.811741 | 2.205566 | 2.689751 | 0.003427 | 0.003593 | 0.003156 |
| p_square_cumul_dist.test | RUN | 1.084379 | 3.760282 | 3.808021 | 0.817613 | 1.039920 | 0.818285 |
| p_square_quantile.test | RUN | 0.975539 | 3.328756 | 3.239069 | 0.026338 | 0.029213 | 0.024539 |
| reference.test | RUN | 0.848084 | 2.127679 | 2.818389 | 0.003332 | 0.003042 | 0.003578 |
| rolling_count.test | RUN | 0.827478 | 2.467463 | 2.798639 | 0.003280 | 0.003179 | 0.003302 |
| rolling_sum.test | RUN | 0.822258 | 2.468891 | 2.603935 | 0.003488 | 0.003216 | 0.003133 |
| rolling_mean.test | RUN | 1.226631 | 4.429136 | 4.551964 | 0.003421 | 0.003246 | 0.003482 |
| rolling_variance.test | RUN | 1.337851 | 5.129734 | 5.153726 | 0.004277 | 0.003438 | 0.003183 |
| rolling_moment.test | RUN | 1.019981 | 2.972314 | 3.481235 | 0.003316 | 0.003190 | 0.003638 |
| skewness.test | RUN | 1.096739 | 3.080237 | 3.887552 | 0.004322 | 0.005037 | 0.004473 |
| sum.test | RUN | 0.759535 | 2.082477 | 2.461790 | 0.003446 | 0.003526 | 0.003396 |
| sum_kahan.test | RUN | 0.817897 | 2.254628 | 2.587236 | 0.016792 | 0.027960 | 0.016830 |
| tail.test | RUN | 0.894357 | 3.136785 | 3.061900 | 0.003222 | 0.003503 | 0.003147 |
| tail_mean.test | RUN | 1.252127 | 3.608183 | 4.471943 | 0.021169 | 0.028516 | 0.020885 |
| tail_quantile.test | RUN | 1.005711 | 2.973500 | 3.428662 | 0.023302 | 0.030485 | 0.023386 |
| variance.test | RUN | 0.958468 | 2.696330 | 3.320698 | 0.003060 | 0.003449 | 0.003314 |
| vector.test | RUN | 1.028080 | 3.275240 | 4.054762 | 0.003097 | 0.003216 | 0.003008 |
| weighted_covariance.test | RUN | 1.366795 | 4.972299 | 6.124011 | 0.003222 | 0.003391 | 0.003057 |
| weighted_extended_p_square.test | RUN | 0.944709 | 3.006256 | 3.132938 | 0.021037 | 0.025139 | 0.019814 |
| weighted_kurtosis.test | RUN | 1.110838 | 2.978057 | 3.904380 | 0.004274 | 0.005535 | 0.004313 |
| weighted_mean.test | RUN | 0.927218 | 2.636988 | 3.338883 | 0.002741 | 0.003306 | 0.002931 |
| weighted_median.test | RUN | 1.234726 | 3.660944 | 4.370634 | 1.059400 | 1.190940 | 1.103358 |
| weighted_moment.test | RUN | 0.783875 | 1.939643 | 2.544239 | 0.002964 | 0.003272 | 0.002980 |
| weighted_p_square_cumul_dist.test | RUN | 0.935769 | 2.991874 | 3.111641 | 0.109139 | 0.180809 | 0.109972 |
| weighted_p_square_quantile.test | RUN | 0.923521 | 3.044860 | 2.575716 | 0.026333 | 0.030802 | 0.025592 |
| weighted_skewness.test | RUN | 1.041994 | 2.895130 | 3.714842 | 0.004229 | 0.005434 | 0.003910 |
| weighted_sum.test | RUN | 0.579526 | 1.664569 | 1.991132 | 0.002716 | 0.003172 | 0.003168 |
| weighted_sum_kahan.test | RUN | 0.700452 | 1.823910 | 2.128463 | 0.009417 | 0.015199 | 0.009821 |
| weighted_variance.test | RUN | 1.155859 | 3.267422 | 4.279001 | 0.003294 | 0.003567 | 0.003431 |
| valarray.test | RUN | 1.076225 | 3.125712 | 3.885499 | 0.003244 | 0.003112 | 0.003121 |
| tail_variate_means.test | RUN | 1.382031 | 4.832518 | 5.387945 | 0.003026 | 0.003329 | 0.003034 |
| pot_quantile.test | RUN | 1.631757 | 5.451294 | 6.582213 | 0.011110 | 0.012864 | 0.010746 |
| weighted_pot_quantile.test | RUN | 1.671169 | 5.378947 | 6.668715 | 0.025852 | 0.031611 | 0.025908 |
| weighted_tail_mean.test | RUN | 1.456723 | 4.319769 | 5.636240 | 0.021969 | 0.026416 | 0.022426 |
| weighted_tail_quantile.test | RUN | 1.433486 | 4.007159 | 5.059648 | 0.019505 | 0.022338 | 0.019396 |
| weighted_tail_variate_means.test | RUN | 1.582305 | 4.664519 | 5.734758 | 0.002324 | 0.002259 | 0.002210 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.219× | 1.219×, 1.219× | 0.988× |
| clang | 1.005× | 1.005×, 1.005× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002647s | 0.002567s | 0.002526s | byte equality observed |
| covariance.test | 1 | 0.002567s | 0.002581s | 0.002578s | byte equality observed |
| droppable.test | 1 | 0.002690s | 0.002644s | 0.002587s | byte equality observed |
| error_of.test | 1 | 0.002530s | 0.002466s | 0.002285s | byte equality observed |
| extended_p_square.test | 4 | 0.003609s | 0.003774s | 0.003465s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.007062s | 0.008042s | 0.006688s | byte equality observed |
| external_accumulator.test | 5 | 0.002237s | 0.002179s | 0.002175s | byte equality observed |
| external_weights.test | 7 | 0.002072s | 0.002050s | 0.002000s | byte equality observed |
| kurtosis.test | 4 | 0.003185s | 0.003829s | 0.003142s | byte equality observed |
| max.test | 6 | 0.002171s | 0.002110s | 0.002136s | byte equality observed |
| mean.test | 6 | 0.002188s | 0.002133s | 0.002153s | byte equality observed |
| median.test | 1 | 0.109886s | 0.134623s | 0.116125s | byte equality observed |
| min.test | 6 | 0.002189s | 0.002116s | 0.002115s | byte equality observed |
| moment.test | 7 | 0.002169s | 0.002098s | 0.002123s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.749124s | 0.971558s | 0.764096s | byte equality observed |
| p_square_quantile.test | 1 | 0.026827s | 0.028453s | 0.023531s | byte equality observed |
| pot_quantile.test | 2 | 0.010190s | 0.011413s | 0.009704s | byte equality observed |
| reference.test | 8 | 0.002223s | 0.002154s | 0.002135s | byte equality observed |
| rolling_count.test | 8 | 0.002190s | 0.002106s | 0.002070s | byte equality observed |
| rolling_mean.test | 8 | 0.002269s | 0.002189s | 0.002212s | byte equality observed |
| rolling_moment.test | 8 | 0.002282s | 0.002199s | 0.002221s | byte equality observed |
| rolling_sum.test | 9 | 0.002168s | 0.002094s | 0.002119s | byte equality observed |
| rolling_variance.test | 5 | 0.002300s | 0.002199s | 0.002216s | byte equality observed |
| skewness.test | 5 | 0.003103s | 0.003844s | 0.003026s | byte equality observed |
| sum.test | 8 | 0.002127s | 0.002039s | 0.002117s | byte equality observed |
| sum_kahan.test | 1 | 0.015815s | 0.026542s | 0.015695s | byte equality observed |
| tail.test | 8 | 0.002130s | 0.002065s | 0.002062s | byte equality observed |
| tail_mean.test | 1 | 0.019275s | 0.023522s | 0.020609s | byte equality observed |
| tail_quantile.test | 1 | 0.022573s | 0.028431s | 0.021936s | byte equality observed |
| tail_variate_means.test | 8 | 0.002100s | 0.001986s | 0.001995s | byte equality observed |
| valarray.test | 8 | 0.002081s | 0.001992s | 0.001976s | byte equality observed |
| variance.test | 8 | 0.002169s | 0.002111s | 0.002108s | byte equality observed |
| vector.test | 8 | 0.002068s | 0.002027s | 0.001966s | byte equality observed |
| weighted_covariance.test | 9 | 0.002045s | 0.001992s | 0.001990s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.019920s | 0.023991s | 0.018711s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003168s | 0.004260s | 0.003092s | byte equality observed |
| weighted_mean.test | 8 | 0.002037s | 0.001969s | 0.001937s | byte equality observed |
| weighted_median.test | 1 | 0.986723s | 1.127257s | 1.009233s | byte equality observed |
| weighted_moment.test | 8 | 0.002002s | 0.001958s | 0.001946s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.119088s | 0.178996s | 0.113409s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.027047s | 0.032989s | 0.025757s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.024989s | 0.027115s | 0.023891s | byte equality observed |
| weighted_skewness.test | 5 | 0.003256s | 0.004291s | 0.003151s | byte equality observed |
| weighted_sum.test | 9 | 0.002020s | 0.001965s | 0.001932s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.008810s | 0.014006s | 0.008746s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.020404s | 0.023083s | 0.020126s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.021668s | 0.026201s | 0.021881s | byte equality observed |
| weighted_tail_variate_means.test | 7 | 0.002075s | 0.002025s | 0.002066s | byte equality observed |
| weighted_variance.test | 8 | 0.002216s | 0.002330s | 0.002129s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
