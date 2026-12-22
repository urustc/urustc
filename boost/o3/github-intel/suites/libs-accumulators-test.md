# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.574923 | 1.711534 | 1.997640 | 0.002501 | 0.002367 | 0.002251 |
| covariance.test | RUN | 1.145803 | 4.520349 | 5.078200 | 0.002244 | 0.002234 | 0.002542 |
| droppable.test | RUN | 0.729361 | 2.374218 | 2.660994 | 0.002398 | 0.002455 | 0.002397 |
| error_of.test | RUN | 0.785672 | 2.311824 | 2.969190 | 0.002168 | 0.002070 | 0.002135 |
| extended_p_square.test | RUN | 0.840369 | 2.955670 | 3.015970 | 0.004097 | 0.003954 | 0.003372 |
| extended_p_square_quantile.test | RUN | 1.079408 | 4.671973 | 4.322107 | 0.007375 | 0.007638 | 0.006669 |
| external_accumulator.test | RUN | 0.688020 | 2.184584 | 2.558614 | 0.001977 | 0.002205 | 0.002314 |
| external_weights.test | RUN | 0.605751 | 1.770385 | 2.047405 | 0.001942 | 0.002260 | 0.002331 |
| kurtosis.test | RUN | 0.928614 | 2.839717 | 3.394662 | 0.003141 | 0.003917 | 0.003318 |
| max.test | RUN | 0.556041 | 1.674098 | 1.979376 | 0.002436 | 0.002207 | 0.002249 |
| mean.test | RUN | 0.768189 | 2.450087 | 2.854161 | 0.002200 | 0.002301 | 0.002277 |
| median.test | RUN | 1.078601 | 4.843142 | 4.412191 | 0.111655 | 0.116673 | 0.101080 |
| min.test | RUN | 0.584925 | 1.690571 | 1.921909 | 0.002345 | 0.002300 | 0.002193 |
| moment.test | RUN | 0.653903 | 1.960643 | 2.269331 | 0.002347 | 0.002460 | 0.002377 |
| p_square_cumul_dist.test | RUN | 0.884407 | 3.400206 | 3.292248 | 0.803771 | 0.902074 | 0.700198 |
| p_square_quantile.test | RUN | 0.768757 | 2.973513 | 2.678407 | 0.022415 | 0.024233 | 0.021042 |
| reference.test | RUN | 0.647324 | 1.924641 | 2.287290 | 0.002077 | 0.002215 | 0.002421 |
| rolling_count.test | RUN | 0.692520 | 2.155903 | 2.198797 | 0.002174 | 0.001895 | 0.002538 |
| rolling_sum.test | RUN | 0.619006 | 2.028559 | 2.382985 | 0.002183 | 0.002212 | 0.002366 |
| rolling_mean.test | RUN | 0.941075 | 3.877682 | 3.874922 | 0.002076 | 0.002349 | 0.002603 |
| rolling_variance.test | RUN | 1.034238 | 4.556531 | 4.408519 | 0.002138 | 0.002406 | 0.002542 |
| rolling_moment.test | RUN | 0.810172 | 2.647073 | 2.949286 | 0.002035 | 0.002440 | 0.002594 |
| skewness.test | RUN | 0.884927 | 2.664871 | 3.238771 | 0.003041 | 0.003793 | 0.003226 |
| sum.test | RUN | 0.591847 | 1.850349 | 2.193463 | 0.002207 | 0.002439 | 0.002475 |
| sum_kahan.test | RUN | 0.648535 | 1.981653 | 2.219612 | 0.011095 | 0.019059 | 0.011564 |
| tail.test | RUN | 0.720890 | 2.767580 | 2.507400 | 0.002049 | 0.002218 | 0.002264 |
| tail_mean.test | RUN | 0.985651 | 3.179957 | 3.741720 | 0.019749 | 0.022019 | 0.019740 |
| tail_quantile.test | RUN | 0.805588 | 2.634814 | 2.910879 | 0.021753 | 0.026533 | 0.021586 |
| variance.test | RUN | 0.771034 | 2.337126 | 2.803349 | 0.002110 | 0.002510 | 0.002260 |
| vector.test | RUN | 0.856297 | 2.906029 | 3.436058 | 0.002124 | 0.002352 | 0.002137 |
| weighted_covariance.test | RUN | 1.152788 | 4.472320 | 5.118331 | 0.002423 | 0.002202 | 0.002317 |
| weighted_extended_p_square.test | RUN | 0.773952 | 2.640196 | 2.637745 | 0.018097 | 0.021623 | 0.017239 |
| weighted_kurtosis.test | RUN | 0.903637 | 2.602592 | 3.285873 | 0.002871 | 0.004294 | 0.003145 |
| weighted_mean.test | RUN | 0.759725 | 2.335029 | 2.812240 | 0.001958 | 0.002311 | 0.002090 |
| weighted_median.test | RUN | 0.989840 | 3.229987 | 3.728281 | 0.993663 | 1.056264 | 0.997437 |
| weighted_moment.test | RUN | 0.613754 | 1.710979 | 2.082761 | 0.002189 | 0.002095 | 0.002251 |
| weighted_p_square_cumul_dist.test | RUN | 0.760177 | 2.612570 | 2.538955 | 0.106832 | 0.143997 | 0.098129 |
| weighted_p_square_quantile.test | RUN | 0.722585 | 2.646176 | 2.205610 | 0.023479 | 0.026842 | 0.021520 |
| weighted_skewness.test | RUN | 0.839397 | 2.528683 | 3.045770 | 0.003231 | 0.004290 | 0.002857 |
| weighted_sum.test | RUN | 0.447200 | 1.458355 | 1.628360 | 0.001861 | 0.002262 | 0.002176 |
| weighted_sum_kahan.test | RUN | 0.565577 | 1.520420 | 1.779806 | 0.006643 | 0.010570 | 0.006753 |
| weighted_variance.test | RUN | 0.900279 | 2.869970 | 3.579328 | 0.002385 | 0.002637 | 0.002317 |
| valarray.test | RUN | 0.870826 | 2.769048 | 3.270452 | 0.002288 | 0.002293 | 0.002158 |
| tail_variate_means.test | RUN | 1.160499 | 4.390556 | 4.670093 | 0.002360 | 0.002064 | 0.002288 |
| pot_quantile.test | RUN | 1.377993 | 4.909965 | 5.433961 | 0.009340 | 0.011071 | 0.009300 |
| weighted_pot_quantile.test | RUN | 1.391948 | 4.791075 | 5.622554 | 0.022782 | 0.026227 | 0.021720 |
| weighted_tail_mean.test | RUN | 1.212441 | 3.756036 | 4.607566 | 0.019644 | 0.021767 | 0.015849 |
| weighted_tail_quantile.test | RUN | 1.185038 | 3.114282 | 4.206997 | 0.020024 | 0.017761 | 0.015611 |
| weighted_tail_variate_means.test | RUN | 1.330605 | 4.056870 | 4.873654 | 0.001648 | 0.001478 | 0.001610 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.115× | 1.123×, 1.107× | 1.004× |
| clang | 0.958× | 0.953×, 0.962× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001950s | 0.001895s | 0.001821s | byte equality observed |
| covariance.test | 1 | 0.001991s | 0.002117s | 0.001980s | byte equality observed |
| droppable.test | 1 | 0.001938s | 0.001922s | 0.001945s | byte equality observed |
| error_of.test | 1 | 0.001828s | 0.001759s | 0.001903s | byte equality observed |
| extended_p_square.test | 5 | 0.002936s | 0.003012s | 0.002794s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006299s | 0.006580s | 0.005742s | byte equality observed |
| external_accumulator.test | 8 | 0.001601s | 0.001568s | 0.001560s | byte equality observed |
| external_weights.test | 6 | 0.001554s | 0.001527s | 0.001511s | byte equality observed |
| kurtosis.test | 6 | 0.002340s | 0.003095s | 0.002335s | byte equality observed |
| max.test | 4 | 0.001615s | 0.001575s | 0.001624s | byte equality observed |
| mean.test | 8 | 0.001621s | 0.001564s | 0.001528s | byte equality observed |
| median.test | 1 | 0.109128s | 0.114860s | 0.102300s | byte equality observed |
| min.test | 9 | 0.001574s | 0.001529s | 0.001572s | byte equality observed |
| moment.test | 9 | 0.001569s | 0.001528s | 0.001551s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.681268s | 0.789972s | 0.621731s | byte equality observed |
| p_square_quantile.test | 1 | 0.022339s | 0.023831s | 0.020773s | byte equality observed |
| pot_quantile.test | 2 | 0.008238s | 0.009521s | 0.008271s | byte equality observed |
| reference.test | 8 | 0.001569s | 0.001522s | 0.001527s | byte equality observed |
| rolling_count.test | 10 | 0.001592s | 0.001556s | 0.001571s | byte equality observed |
| rolling_mean.test | 10 | 0.001657s | 0.001626s | 0.001611s | byte equality observed |
| rolling_moment.test | 9 | 0.001631s | 0.001608s | 0.001611s | byte equality observed |
| rolling_sum.test | 8 | 0.001592s | 0.001579s | 0.001581s | byte equality observed |
| rolling_variance.test | 10 | 0.001658s | 0.001632s | 0.001618s | byte equality observed |
| skewness.test | 6 | 0.002339s | 0.003101s | 0.002399s | byte equality observed |
| sum.test | 10 | 0.001575s | 0.001521s | 0.001523s | byte equality observed |
| sum_kahan.test | 2 | 0.010597s | 0.017768s | 0.010756s | byte equality observed |
| tail.test | 10 | 0.001555s | 0.001501s | 0.001509s | byte equality observed |
| tail_mean.test | 2 | 0.017982s | 0.018765s | 0.018700s | byte equality observed |
| tail_quantile.test | 1 | 0.020515s | 0.021281s | 0.020051s | byte equality observed |
| tail_variate_means.test | 10 | 0.001554s | 0.001562s | 0.001488s | byte equality observed |
| valarray.test | 10 | 0.001532s | 0.001499s | 0.001503s | byte equality observed |
| variance.test | 10 | 0.001582s | 0.001533s | 0.001580s | byte equality observed |
| vector.test | 10 | 0.001521s | 0.001521s | 0.001489s | byte equality observed |
| weighted_covariance.test | 10 | 0.001516s | 0.001514s | 0.001499s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.018250s | 0.019533s | 0.016852s | byte equality observed |
| weighted_kurtosis.test | 6 | 0.002354s | 0.003571s | 0.002379s | byte equality observed |
| weighted_mean.test | 10 | 0.001497s | 0.001477s | 0.001461s | byte equality observed |
| weighted_median.test | 1 | 0.875786s | 0.922033s | 0.867077s | byte equality observed |
| weighted_moment.test | 10 | 0.001474s | 0.001437s | 0.001455s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.107215s | 0.144456s | 0.103857s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021769s | 0.025780s | 0.022121s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021157s | 0.023381s | 0.021377s | byte equality observed |
| weighted_skewness.test | 6 | 0.002253s | 0.003546s | 0.002419s | byte equality observed |
| weighted_sum.test | 10 | 0.001467s | 0.001439s | 0.001434s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005777s | 0.009291s | 0.005765s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.018282s | 0.019111s | 0.018727s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.018644s | 0.021277s | 0.019028s | byte equality observed |
| weighted_tail_variate_means.test | 9 | 0.001533s | 0.001463s | 0.001493s | byte equality observed |
| weighted_variance.test | 8 | 0.001646s | 0.001810s | 0.001635s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
