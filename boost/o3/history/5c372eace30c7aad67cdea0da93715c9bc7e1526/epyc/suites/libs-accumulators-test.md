# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.564652 | 1.715508 | 1.574122 | 0.003285 | 0.003532 | 0.002816 |
| covariance.test | RUN | 1.073194 | 4.581937 | 4.139433 | 0.003200 | 0.003315 | 0.003024 |
| droppable.test | RUN | 0.668116 | 2.317810 | 2.205589 | 0.003117 | 0.003583 | 0.002324 |
| error_of.test | RUN | 0.735487 | 2.273469 | 2.420063 | 0.002521 | 0.003209 | 0.002595 |
| extended_p_square.test | RUN | 0.795302 | 2.918656 | 2.458316 | 0.004293 | 0.004618 | 0.003931 |
| extended_p_square_quantile.test | RUN | 1.017013 | 4.702239 | 3.480438 | 0.006969 | 0.007930 | 0.006398 |
| external_accumulator.test | RUN | 0.660198 | 2.117575 | 2.102496 | 0.003280 | 0.003363 | 0.002850 |
| external_weights.test | RUN | 0.607898 | 1.743871 | 1.704853 | 0.003194 | 0.003133 | 0.002528 |
| kurtosis.test | RUN | 0.917168 | 2.757699 | 2.798324 | 0.004476 | 0.004797 | 0.003486 |
| max.test | RUN | 0.556612 | 1.670075 | 1.535761 | 0.003365 | 0.003413 | 0.002970 |
| mean.test | RUN | 0.733826 | 2.368923 | 2.338454 | 0.003144 | 0.003159 | 0.002812 |
| median.test | RUN | 1.054092 | 4.935829 | 3.624838 | 0.095653 | 0.102360 | 0.086720 |
| min.test | RUN | 0.565798 | 1.690429 | 1.604610 | 0.002894 | 0.003428 | 0.002483 |
| moment.test | RUN | 0.631853 | 1.892188 | 1.953396 | 0.003084 | 0.003531 | 0.002651 |
| p_square_cumul_dist.test | RUN | 0.850567 | 3.448931 | 2.653045 | 0.728596 | 0.782648 | 0.647704 |
| p_square_quantile.test | RUN | 0.753485 | 3.070833 | 2.324216 | 0.021269 | 0.021819 | 0.018815 |
| reference.test | RUN | 0.630026 | 1.917994 | 1.926915 | 0.002985 | 0.003453 | 0.003003 |
| rolling_count.test | RUN | 0.660472 | 2.193181 | 2.005382 | 0.003045 | 0.003347 | 0.002856 |
| rolling_sum.test | RUN | 0.645990 | 2.189263 | 1.891238 | 0.003236 | 0.003155 | 0.002955 |
| rolling_mean.test | RUN | 0.881516 | 3.818008 | 3.270391 | 0.003187 | 0.003259 | 0.003061 |
| rolling_variance.test | RUN | 0.978268 | 4.537219 | 3.728766 | 0.003319 | 0.003021 | 0.003038 |
| rolling_moment.test | RUN | 0.790724 | 2.664654 | 2.479180 | 0.003446 | 0.003365 | 0.002950 |
| skewness.test | RUN | 0.852530 | 2.732039 | 2.726389 | 0.004310 | 0.004870 | 0.003612 |
| sum.test | RUN | 0.597504 | 1.871448 | 1.780411 | 0.002928 | 0.003530 | 0.003058 |
| sum_kahan.test | RUN | 0.635528 | 2.002664 | 1.872647 | 0.012488 | 0.022275 | 0.010423 |
| tail.test | RUN | 0.701226 | 2.760667 | 2.085013 | 0.003015 | 0.003439 | 0.002812 |
| tail_mean.test | RUN | 0.965328 | 3.225511 | 3.006776 | 0.019063 | 0.021573 | 0.018290 |
| tail_quantile.test | RUN | 0.801565 | 2.659792 | 2.345545 | 0.027795 | 0.026880 | 0.019988 |
| variance.test | RUN | 0.746163 | 2.355892 | 2.274242 | 0.003124 | 0.003434 | 0.002806 |
| vector.test | RUN | 0.884001 | 2.842029 | 2.806077 | 0.002977 | 0.003246 | 0.002899 |
| weighted_covariance.test | RUN | 1.105948 | 4.556308 | 4.315973 | 0.002569 | 0.003130 | 0.002691 |
| weighted_extended_p_square.test | RUN | 0.734922 | 2.599582 | 2.173995 | 0.016830 | 0.020315 | 0.015800 |
| weighted_kurtosis.test | RUN | 0.877070 | 2.674963 | 2.680344 | 0.003957 | 0.005189 | 0.003463 |
| weighted_mean.test | RUN | 0.707334 | 2.360497 | 2.354979 | 0.002725 | 0.003244 | 0.002646 |
| weighted_median.test | RUN | 0.937251 | 3.150841 | 3.085890 | 0.904928 | 0.977604 | 0.861271 |
| weighted_moment.test | RUN | 0.608256 | 1.721632 | 1.788750 | 0.002786 | 0.003187 | 0.002623 |
| weighted_p_square_cumul_dist.test | RUN | 0.741940 | 2.594807 | 2.119051 | 0.097642 | 0.132944 | 0.085859 |
| weighted_p_square_quantile.test | RUN | 0.688191 | 2.600170 | 1.903817 | 0.022533 | 0.026044 | 0.018484 |
| weighted_skewness.test | RUN | 0.804173 | 2.474053 | 2.336172 | 0.003794 | 0.004848 | 0.003127 |
| weighted_sum.test | RUN | 0.494615 | 1.462906 | 1.379467 | 0.002796 | 0.003212 | 0.002625 |
| weighted_sum_kahan.test | RUN | 0.503846 | 1.574586 | 1.451282 | 0.007304 | 0.012521 | 0.006446 |
| weighted_variance.test | RUN | 0.916894 | 2.854103 | 2.854894 | 0.003219 | 0.003763 | 0.002837 |
| valarray.test | RUN | 0.850234 | 2.711532 | 2.622225 | 0.002587 | 0.003096 | 0.002599 |
| tail_variate_means.test | RUN | 1.097259 | 4.368242 | 3.736207 | 0.002985 | 0.003164 | 0.002774 |
| pot_quantile.test | RUN | 1.337720 | 4.773922 | 4.418092 | 0.011535 | 0.011595 | 0.008984 |
| weighted_pot_quantile.test | RUN | 1.351020 | 4.677783 | 4.524546 | 0.019225 | 0.019542 | 0.020270 |
| weighted_tail_mean.test | RUN | 1.136382 | 3.761959 | 3.838245 | 0.019040 | 0.020546 | 0.018326 |
| weighted_tail_quantile.test | RUN | 1.165593 | 3.401998 | 3.430705 | 0.016917 | 0.018987 | 0.014857 |
| weighted_tail_variate_means.test | RUN | 1.309121 | 4.150198 | 3.876223 | 0.002238 | 0.002398 | 0.001926 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.085× | 1.079×, 1.091× | 1.030× |
| clang | 0.935× | 0.932×, 0.938× | 0.980× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002548s | 0.002481s | 0.002276s | byte equality observed |
| covariance.test | 1 | 0.002481s | 0.002518s | 0.002342s | byte equality observed |
| droppable.test | 1 | 0.002517s | 0.002546s | 0.002318s | byte equality observed |
| error_of.test | 5 | 0.001995s | 0.002035s | 0.001827s | byte equality observed |
| extended_p_square.test | 5 | 0.003105s | 0.003349s | 0.002946s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.005684s | 0.006602s | 0.005014s | byte equality observed |
| external_accumulator.test | 6 | 0.002005s | 0.002035s | 0.001900s | byte equality observed |
| external_weights.test | 5 | 0.001858s | 0.001896s | 0.001757s | byte equality observed |
| kurtosis.test | 5 | 0.003120s | 0.003536s | 0.002527s | byte equality observed |
| max.test | 9 | 0.001965s | 0.002010s | 0.001871s | byte equality observed |
| mean.test | 6 | 0.001972s | 0.002018s | 0.001920s | byte equality observed |
| median.test | 1 | 0.095209s | 0.107780s | 0.086673s | byte equality observed |
| min.test | 8 | 0.002039s | 0.002051s | 0.001841s | byte equality observed |
| moment.test | 5 | 0.001966s | 0.001994s | 0.001850s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.679640s | 0.755594s | 0.609372s | byte equality observed |
| p_square_quantile.test | 1 | 0.019320s | 0.021797s | 0.019342s | byte equality observed |
| pot_quantile.test | 2 | 0.010363s | 0.010514s | 0.007718s | byte equality observed |
| reference.test | 7 | 0.002222s | 0.002230s | 0.001890s | byte equality observed |
| rolling_count.test | 8 | 0.002045s | 0.002061s | 0.001833s | byte equality observed |
| rolling_mean.test | 8 | 0.002085s | 0.002075s | 0.001906s | byte equality observed |
| rolling_moment.test | 8 | 0.002082s | 0.002101s | 0.001920s | byte equality observed |
| rolling_sum.test | 8 | 0.001987s | 0.001985s | 0.001823s | byte equality observed |
| rolling_variance.test | 6 | 0.002083s | 0.002093s | 0.001939s | byte equality observed |
| skewness.test | 6 | 0.003059s | 0.003560s | 0.002502s | byte equality observed |
| sum.test | 8 | 0.001966s | 0.001971s | 0.001865s | byte equality observed |
| sum_kahan.test | 1 | 0.011647s | 0.020613s | 0.009824s | byte equality observed |
| tail.test | 9 | 0.001995s | 0.002063s | 0.001837s | byte equality observed |
| tail_mean.test | 1 | 0.017777s | 0.020409s | 0.017218s | byte equality observed |
| tail_quantile.test | 1 | 0.020354s | 0.023310s | 0.019207s | byte equality observed |
| tail_variate_means.test | 7 | 0.001902s | 0.001936s | 0.001797s | byte equality observed |
| valarray.test | 8 | 0.001878s | 0.001894s | 0.001780s | byte equality observed |
| variance.test | 8 | 0.001964s | 0.002001s | 0.001856s | byte equality observed |
| vector.test | 8 | 0.001906s | 0.001902s | 0.001746s | byte equality observed |
| weighted_covariance.test | 6 | 0.001923s | 0.001911s | 0.001754s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.015838s | 0.020016s | 0.014427s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.003145s | 0.003947s | 0.002458s | byte equality observed |
| weighted_mean.test | 7 | 0.001892s | 0.001951s | 0.001752s | byte equality observed |
| weighted_median.test | 1 | 0.856820s | 0.917257s | 0.811740s | byte equality observed |
| weighted_moment.test | 7 | 0.001873s | 0.001978s | 0.001682s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.096373s | 0.120236s | 0.084851s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.023456s | 0.027080s | 0.019714s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.022648s | 0.024261s | 0.019654s | byte equality observed |
| weighted_skewness.test | 5 | 0.003340s | 0.004539s | 0.002522s | byte equality observed |
| weighted_sum.test | 7 | 0.001964s | 0.002315s | 0.001745s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.006750s | 0.011846s | 0.005699s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.018063s | 0.021566s | 0.017780s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.019512s | 0.023448s | 0.018754s | byte equality observed |
| weighted_tail_variate_means.test | 7 | 0.001940s | 0.002167s | 0.001779s | byte equality observed |
| weighted_variance.test | 7 | 0.002161s | 0.002267s | 0.001799s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
