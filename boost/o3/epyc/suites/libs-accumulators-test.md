# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.749573 | 2.052055 | 2.306433 | 0.003410 | 0.003448 | 0.003262 |
| covariance.test | RUN | 1.369017 | 5.329619 | 6.098631 | 0.003320 | 0.003444 | 0.003454 |
| droppable.test | RUN | 0.896820 | 2.754314 | 3.159312 | 0.003406 | 0.003525 | 0.003381 |
| error_of.test | RUN | 0.961292 | 2.749445 | 3.420370 | 0.003314 | 0.003309 | 0.003039 |
| extended_p_square.test | RUN | 1.019596 | 3.344460 | 3.550536 | 0.004955 | 0.004917 | 0.004705 |
| extended_p_square_quantile.test | RUN | 1.327712 | 5.323082 | 5.060540 | 0.009297 | 0.009415 | 0.007995 |
| external_accumulator.test | RUN | 0.882793 | 2.682082 | 3.169046 | 0.003409 | 0.003572 | 0.003516 |
| external_weights.test | RUN | 0.790444 | 1.993258 | 2.480272 | 0.003072 | 0.003045 | 0.003455 |
| kurtosis.test | RUN | 1.168464 | 3.366129 | 4.156661 | 0.004716 | 0.005106 | 0.004278 |
| max.test | RUN | 0.721792 | 2.054238 | 2.340879 | 0.003343 | 0.003409 | 0.003179 |
| mean.test | RUN | 0.997391 | 2.813728 | 3.377062 | 0.003278 | 0.003534 | 0.003088 |
| median.test | RUN | 1.367607 | 5.492652 | 5.169091 | 0.126754 | 0.134442 | 0.113812 |
| min.test | RUN | 0.762130 | 1.989789 | 2.302602 | 0.002887 | 0.003612 | 0.003177 |
| moment.test | RUN | 0.870528 | 2.349383 | 2.833325 | 0.003290 | 0.003858 | 0.003098 |
| p_square_cumul_dist.test | RUN | 1.098151 | 3.988512 | 3.870661 | 0.906240 | 1.035160 | 0.801651 |
| p_square_quantile.test | RUN | 0.956290 | 3.542943 | 3.332915 | 0.028392 | 0.029374 | 0.024908 |
| reference.test | RUN | 0.815102 | 2.198840 | 2.580712 | 0.003457 | 0.003332 | 0.003001 |
| rolling_count.test | RUN | 0.843428 | 2.531896 | 2.850072 | 0.002972 | 0.003397 | 0.003526 |
| rolling_sum.test | RUN | 0.876676 | 2.536292 | 2.838621 | 0.003403 | 0.003281 | 0.003301 |
| rolling_mean.test | RUN | 1.129267 | 4.565856 | 4.562403 | 0.003520 | 0.003146 | 0.003418 |
| rolling_variance.test | RUN | 1.274155 | 5.245188 | 5.308221 | 0.003204 | 0.003658 | 0.003502 |
| rolling_moment.test | RUN | 1.013623 | 3.013117 | 3.451536 | 0.003507 | 0.003377 | 0.003471 |
| skewness.test | RUN | 1.061497 | 3.117622 | 3.961254 | 0.004294 | 0.005067 | 0.004657 |
| sum.test | RUN | 0.753008 | 2.102044 | 2.502889 | 0.003001 | 0.003462 | 0.003311 |
| sum_kahan.test | RUN | 0.819654 | 2.310716 | 2.673127 | 0.016881 | 0.027942 | 0.016837 |
| tail.test | RUN | 0.894040 | 3.198946 | 3.084550 | 0.003267 | 0.003424 | 0.003178 |
| tail_mean.test | RUN | 1.199382 | 3.626991 | 4.514513 | 0.022059 | 0.025865 | 0.022257 |
| tail_quantile.test | RUN | 1.017040 | 3.089604 | 3.529274 | 0.025069 | 0.031058 | 0.024131 |
| variance.test | RUN | 0.958045 | 2.859733 | 3.389201 | 0.003025 | 0.003334 | 0.003305 |
| vector.test | RUN | 1.061423 | 3.406149 | 4.101291 | 0.003123 | 0.003267 | 0.003180 |
| weighted_covariance.test | RUN | 1.422564 | 5.188552 | 6.219350 | 0.002976 | 0.003257 | 0.003107 |
| weighted_extended_p_square.test | RUN | 0.948430 | 3.053769 | 3.174230 | 0.021425 | 0.024714 | 0.019955 |
| weighted_kurtosis.test | RUN | 1.105581 | 3.216492 | 3.978422 | 0.004142 | 0.005506 | 0.004133 |
| weighted_mean.test | RUN | 0.939000 | 2.740187 | 3.437314 | 0.003003 | 0.003070 | 0.003214 |
| weighted_median.test | RUN | 1.223393 | 3.768214 | 4.468738 | 1.072260 | 1.194430 | 1.099214 |
| weighted_moment.test | RUN | 0.788149 | 2.087467 | 2.521451 | 0.003175 | 0.003275 | 0.003144 |
| weighted_p_square_cumul_dist.test | RUN | 0.973401 | 3.037082 | 3.183738 | 0.135689 | 0.178444 | 0.110565 |
| weighted_p_square_quantile.test | RUN | 0.889904 | 3.032677 | 2.626346 | 0.026795 | 0.034674 | 0.025514 |
| weighted_skewness.test | RUN | 1.040647 | 2.935703 | 3.786852 | 0.003876 | 0.005660 | 0.003658 |
| weighted_sum.test | RUN | 0.654642 | 1.731148 | 2.044910 | 0.003029 | 0.002952 | 0.002783 |
| weighted_sum_kahan.test | RUN | 0.635431 | 1.801594 | 2.177244 | 0.009658 | 0.015142 | 0.009984 |
| weighted_variance.test | RUN | 1.179474 | 3.487182 | 4.412180 | 0.002670 | 0.003778 | 0.003477 |
| valarray.test | RUN | 1.101537 | 3.327690 | 4.046332 | 0.002945 | 0.003344 | 0.002735 |
| tail_variate_means.test | RUN | 1.392179 | 5.109299 | 5.657985 | 0.003195 | 0.003254 | 0.003195 |
| pot_quantile.test | RUN | 1.696903 | 5.687607 | 6.716522 | 0.011442 | 0.013119 | 0.011008 |
| weighted_pot_quantile.test | RUN | 1.692322 | 5.578612 | 6.775044 | 0.019918 | 0.023106 | 0.025336 |
| weighted_tail_mean.test | RUN | 1.541166 | 4.458998 | 5.758593 | 0.021673 | 0.027339 | 0.022735 |
| weighted_tail_quantile.test | RUN | 1.511800 | 4.170080 | 5.127283 | 0.018630 | 0.022827 | 0.019546 |
| weighted_tail_variate_means.test | RUN | 1.697317 | 5.109227 | 5.950030 | 0.002475 | 0.002416 | 0.002248 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.168× | 1.159×, 1.178× | 1.001× |
| clang | 0.976× | 0.974×, 0.979× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002590s | 0.002550s | 0.002551s | byte equality observed |
| covariance.test | 1 | 0.002680s | 0.002616s | 0.002528s | byte equality observed |
| droppable.test | 1 | 0.002748s | 0.002520s | 0.002572s | byte equality observed |
| error_of.test | 4 | 0.002242s | 0.002087s | 0.002137s | byte equality observed |
| extended_p_square.test | 4 | 0.003689s | 0.003761s | 0.003491s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.007716s | 0.007856s | 0.006287s | byte equality observed |
| external_accumulator.test | 6 | 0.002215s | 0.002156s | 0.002189s | byte equality observed |
| external_weights.test | 6 | 0.002068s | 0.001933s | 0.002024s | byte equality observed |
| kurtosis.test | 5 | 0.003199s | 0.003834s | 0.002942s | byte equality observed |
| max.test | 7 | 0.002171s | 0.002091s | 0.002115s | byte equality observed |
| mean.test | 5 | 0.002217s | 0.002138s | 0.002175s | byte equality observed |
| median.test | 1 | 0.125323s | 0.131190s | 0.110246s | byte equality observed |
| min.test | 8 | 0.002179s | 0.002142s | 0.002106s | byte equality observed |
| moment.test | 6 | 0.002208s | 0.002107s | 0.002123s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.807757s | 0.979506s | 0.759119s | byte equality observed |
| p_square_quantile.test | 1 | 0.027537s | 0.028701s | 0.024546s | byte equality observed |
| pot_quantile.test | 2 | 0.010178s | 0.011530s | 0.009771s | byte equality observed |
| reference.test | 7 | 0.002240s | 0.002190s | 0.002176s | byte equality observed |
| rolling_count.test | 8 | 0.002231s | 0.002120s | 0.002133s | byte equality observed |
| rolling_mean.test | 4 | 0.002331s | 0.002232s | 0.002236s | byte equality observed |
| rolling_moment.test | 3 | 0.002373s | 0.002243s | 0.002239s | byte equality observed |
| rolling_sum.test | 7 | 0.002225s | 0.002114s | 0.002136s | byte equality observed |
| rolling_variance.test | 8 | 0.002319s | 0.002218s | 0.002220s | byte equality observed |
| skewness.test | 5 | 0.003179s | 0.003896s | 0.003186s | byte equality observed |
| sum.test | 8 | 0.002199s | 0.002118s | 0.002118s | byte equality observed |
| sum_kahan.test | 1 | 0.015952s | 0.026661s | 0.015856s | byte equality observed |
| tail.test | 8 | 0.002227s | 0.002071s | 0.002165s | byte equality observed |
| tail_mean.test | 1 | 0.020353s | 0.023551s | 0.020454s | byte equality observed |
| tail_quantile.test | 1 | 0.022765s | 0.028477s | 0.022041s | byte equality observed |
| tail_variate_means.test | 8 | 0.002088s | 0.001990s | 0.002057s | byte equality observed |
| valarray.test | 6 | 0.002126s | 0.002039s | 0.002020s | byte equality observed |
| variance.test | 8 | 0.002233s | 0.002093s | 0.002151s | byte equality observed |
| vector.test | 6 | 0.002101s | 0.002015s | 0.002016s | byte equality observed |
| weighted_covariance.test | 8 | 0.002129s | 0.001993s | 0.002023s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.020880s | 0.025302s | 0.018696s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003270s | 0.004327s | 0.003073s | byte equality observed |
| weighted_mean.test | 6 | 0.002118s | 0.002008s | 0.001996s | byte equality observed |
| weighted_median.test | 1 | 0.982111s | 1.110034s | 1.008479s | byte equality observed |
| weighted_moment.test | 6 | 0.002125s | 0.001963s | 0.002012s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.131782s | 0.174704s | 0.117698s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.026517s | 0.033867s | 0.025774s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.025038s | 0.027750s | 0.024087s | byte equality observed |
| weighted_skewness.test | 4 | 0.003422s | 0.004557s | 0.003290s | byte equality observed |
| weighted_sum.test | 6 | 0.002161s | 0.002032s | 0.001961s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.009017s | 0.014072s | 0.008711s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.020518s | 0.023216s | 0.020325s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.021712s | 0.026043s | 0.022297s | byte equality observed |
| weighted_tail_variate_means.test | 6 | 0.002241s | 0.002176s | 0.002123s | byte equality observed |
| weighted_variance.test | 7 | 0.002314s | 0.002390s | 0.002194s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
