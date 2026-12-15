# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.981577 | 2.706453 | 3.542117 | 0.003913 | 0.004288 | 0.004282 |
| covariance.test | RUN | 1.820238 | 6.667702 | 9.081153 | 0.004228 | 0.004260 | 0.004365 |
| droppable.test | RUN | 1.169452 | 3.675908 | 4.745723 | 0.003790 | 0.004321 | 0.004314 |
| error_of.test | RUN | 1.306500 | 3.566013 | 5.216152 | 0.003742 | 0.003941 | 0.004128 |
| extended_p_square.test | RUN | 1.433506 | 4.450115 | 5.362786 | 0.005986 | 0.006154 | 0.005669 |
| extended_p_square_quantile.test | RUN | 1.766247 | 6.840346 | 7.329535 | 0.011281 | 0.011487 | 0.010882 |
| external_accumulator.test | RUN | 1.221377 | 3.409272 | 4.522095 | 0.004066 | 0.003985 | 0.004501 |
| external_weights.test | RUN | 1.052109 | 2.829397 | 3.703258 | 0.003555 | 0.003529 | 0.003743 |
| kurtosis.test | RUN | 1.579844 | 4.323590 | 6.165779 | 0.005323 | 0.006365 | 0.005532 |
| max.test | RUN | 0.948964 | 2.606665 | 3.421718 | 0.004243 | 0.003719 | 0.004578 |
| mean.test | RUN | 1.317800 | 3.708951 | 5.091717 | 0.003997 | 0.004243 | 0.004206 |
| median.test | RUN | 1.745457 | 7.042194 | 7.547569 | 0.144316 | 0.165575 | 0.149101 |
| min.test | RUN | 0.988083 | 2.550503 | 3.450743 | 0.003944 | 0.004286 | 0.004234 |
| moment.test | RUN | 1.109628 | 3.134275 | 4.184028 | 0.004130 | 0.004112 | 0.003826 |
| p_square_cumul_dist.test | RUN | 1.442533 | 5.138684 | 5.775925 | 1.046003 | 1.287432 | 1.069952 |
| p_square_quantile.test | RUN | 1.293653 | 4.675670 | 4.916431 | 0.035426 | 0.038568 | 0.033716 |
| reference.test | RUN | 1.100457 | 2.848873 | 4.149600 | 0.003667 | 0.004176 | 0.003916 |
| rolling_count.test | RUN | 1.079459 | 3.133202 | 3.896777 | 0.003433 | 0.004222 | 0.004095 |
| rolling_sum.test | RUN | 1.137525 | 3.301327 | 4.224915 | 0.004455 | 0.004066 | 0.004412 |
| rolling_mean.test | RUN | 1.563934 | 6.065381 | 6.870418 | 0.004226 | 0.004014 | 0.004126 |
| rolling_variance.test | RUN | 1.683811 | 6.844877 | 7.764335 | 0.003960 | 0.004041 | 0.004251 |
| rolling_moment.test | RUN | 1.408741 | 4.106045 | 5.128337 | 0.004167 | 0.003877 | 0.004609 |
| skewness.test | RUN | 1.481185 | 4.209211 | 5.819627 | 0.004901 | 0.005755 | 0.005433 |
| sum.test | RUN | 1.051764 | 2.876256 | 3.774717 | 0.004183 | 0.004143 | 0.003886 |
| sum_kahan.test | RUN | 1.107505 | 3.007199 | 3.982236 | 0.019711 | 0.031617 | 0.020594 |
| tail.test | RUN | 1.194853 | 4.274713 | 4.473164 | 0.003942 | 0.004178 | 0.004083 |
| tail_mean.test | RUN | 1.662733 | 4.972063 | 6.541329 | 0.026015 | 0.041284 | 0.028085 |
| tail_quantile.test | RUN | 1.368875 | 3.978052 | 5.117470 | 0.028975 | 0.040147 | 0.029787 |
| variance.test | RUN | 1.341856 | 3.684377 | 4.964698 | 0.003699 | 0.004134 | 0.004187 |
| vector.test | RUN | 1.394110 | 4.411634 | 5.872420 | 0.003769 | 0.004011 | 0.003539 |
| weighted_covariance.test | RUN | 1.857076 | 6.669195 | 9.283109 | 0.003706 | 0.004091 | 0.003922 |
| weighted_extended_p_square.test | RUN | 1.266868 | 4.086358 | 4.721232 | 0.029010 | 0.032598 | 0.027058 |
| weighted_kurtosis.test | RUN | 1.469214 | 4.180479 | 5.974130 | 0.005133 | 0.006850 | 0.005402 |
| weighted_mean.test | RUN | 1.293523 | 3.600591 | 5.042817 | 0.003593 | 0.003597 | 0.003641 |
| weighted_median.test | RUN | 1.628844 | 4.992533 | 6.563479 | 1.273516 | 1.388220 | 1.286041 |
| weighted_moment.test | RUN | 1.029878 | 2.806114 | 3.850650 | 0.003949 | 0.004010 | 0.003804 |
| weighted_p_square_cumul_dist.test | RUN | 1.302854 | 3.991682 | 4.713304 | 0.150213 | 0.206129 | 0.139566 |
| weighted_p_square_quantile.test | RUN | 1.206850 | 4.202229 | 3.957750 | 0.036807 | 0.040734 | 0.036827 |
| weighted_skewness.test | RUN | 1.441922 | 3.983118 | 5.502697 | 0.005276 | 0.006538 | 0.004748 |
| weighted_sum.test | RUN | 0.899943 | 2.199629 | 2.973205 | 0.003441 | 0.003603 | 0.004114 |
| weighted_sum_kahan.test | RUN | 0.793244 | 2.444200 | 3.269371 | 0.011380 | 0.017704 | 0.011067 |
| weighted_variance.test | RUN | 1.549075 | 4.441714 | 6.227000 | 0.003834 | 0.004474 | 0.004036 |
| valarray.test | RUN | 1.411238 | 4.234141 | 5.842645 | 0.004189 | 0.003619 | 0.004274 |
| tail_variate_means.test | RUN | 1.777865 | 6.631005 | 8.017616 | 0.003815 | 0.003875 | 0.003296 |
| pot_quantile.test | RUN | 2.216165 | 7.226996 | 9.610497 | 0.014161 | 0.015546 | 0.014277 |
| weighted_pot_quantile.test | RUN | 2.284496 | 7.186663 | 9.736698 | 0.034147 | 0.042328 | 0.030870 |
| weighted_tail_mean.test | RUN | 1.955747 | 5.795645 | 8.223219 | 0.026208 | 0.038054 | 0.022076 |
| weighted_tail_quantile.test | RUN | 1.964288 | 5.204734 | 7.156614 | 0.022229 | 0.027928 | 0.022999 |
| weighted_tail_variate_means.test | RUN | 2.131014 | 6.201673 | 8.149633 | 0.002762 | 0.002623 | 0.002528 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.187× | 1.195×, 1.179× | 0.998× |
| clang | 0.996× | 0.993×, 1.000× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.003077s | 0.002950s | 0.003047s | byte equality observed |
| covariance.test | 1 | 0.003168s | 0.002966s | 0.003101s | byte equality observed |
| droppable.test | 1 | 0.003018s | 0.003100s | 0.003073s | byte equality observed |
| error_of.test | 1 | 0.002875s | 0.002891s | 0.002804s | byte equality observed |
| extended_p_square.test | 4 | 0.004564s | 0.004757s | 0.004431s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.009889s | 0.010498s | 0.009121s | byte equality observed |
| external_accumulator.test | 5 | 0.002713s | 0.002721s | 0.002729s | byte equality observed |
| external_weights.test | 5 | 0.002554s | 0.002489s | 0.002499s | byte equality observed |
| kurtosis.test | 4 | 0.004142s | 0.004697s | 0.004007s | byte equality observed |
| max.test | 4 | 0.002753s | 0.002717s | 0.002710s | byte equality observed |
| mean.test | 5 | 0.002688s | 0.002741s | 0.002683s | byte equality observed |
| median.test | 1 | 0.141828s | 0.164335s | 0.141220s | byte equality observed |
| min.test | 4 | 0.002716s | 0.002605s | 0.002600s | byte equality observed |
| moment.test | 4 | 0.002720s | 0.002596s | 0.002617s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.903039s | 1.159133s | 0.912651s | byte equality observed |
| p_square_quantile.test | 1 | 0.034461s | 0.035245s | 0.030902s | byte equality observed |
| pot_quantile.test | 2 | 0.012535s | 0.013400s | 0.012131s | byte equality observed |
| reference.test | 6 | 0.002774s | 0.002602s | 0.002679s | byte equality observed |
| rolling_count.test | 7 | 0.002707s | 0.002554s | 0.002660s | byte equality observed |
| rolling_mean.test | 7 | 0.002826s | 0.002655s | 0.002830s | byte equality observed |
| rolling_moment.test | 7 | 0.002793s | 0.002630s | 0.002833s | byte equality observed |
| rolling_sum.test | 7 | 0.002700s | 0.002505s | 0.002676s | byte equality observed |
| rolling_variance.test | 6 | 0.002818s | 0.002658s | 0.002737s | byte equality observed |
| skewness.test | 4 | 0.003893s | 0.004763s | 0.003971s | byte equality observed |
| sum.test | 6 | 0.002594s | 0.002526s | 0.002556s | byte equality observed |
| sum_kahan.test | 1 | 0.018367s | 0.029691s | 0.018390s | byte equality observed |
| tail.test | 4 | 0.002605s | 0.002513s | 0.002714s | byte equality observed |
| tail_mean.test | 1 | 0.022252s | 0.031720s | 0.025626s | byte equality observed |
| tail_quantile.test | 1 | 0.029272s | 0.034711s | 0.028495s | byte equality observed |
| tail_variate_means.test | 6 | 0.002669s | 0.002487s | 0.002639s | byte equality observed |
| valarray.test | 6 | 0.002564s | 0.002437s | 0.002484s | byte equality observed |
| variance.test | 7 | 0.002682s | 0.002683s | 0.002708s | byte equality observed |
| vector.test | 7 | 0.002573s | 0.002498s | 0.002539s | byte equality observed |
| weighted_covariance.test | 7 | 0.002537s | 0.002464s | 0.002517s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.027376s | 0.030131s | 0.025250s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003976s | 0.005112s | 0.003946s | byte equality observed |
| weighted_mean.test | 7 | 0.002501s | 0.002401s | 0.002487s | byte equality observed |
| weighted_median.test | 1 | 1.140334s | 1.260774s | 1.139583s | byte equality observed |
| weighted_moment.test | 7 | 0.002445s | 0.002387s | 0.002418s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.141043s | 0.182614s | 0.137837s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.033947s | 0.039393s | 0.032694s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.030381s | 0.032906s | 0.029560s | byte equality observed |
| weighted_skewness.test | 4 | 0.004068s | 0.005221s | 0.004065s | byte equality observed |
| weighted_sum.test | 7 | 0.002455s | 0.002425s | 0.002528s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.010262s | 0.016089s | 0.010474s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.024146s | 0.029161s | 0.026558s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.026951s | 0.034807s | 0.028813s | byte equality observed |
| weighted_tail_variate_means.test | 7 | 0.002543s | 0.002541s | 0.002699s | byte equality observed |
| weighted_variance.test | 7 | 0.002711s | 0.002916s | 0.002791s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
