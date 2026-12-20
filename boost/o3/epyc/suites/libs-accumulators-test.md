# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.998554 | 2.809160 | 3.526153 | 0.004350 | 0.004204 | 0.004046 |
| covariance.test | RUN | 1.949551 | 7.097086 | 9.217637 | 0.004432 | 0.003893 | 0.004189 |
| droppable.test | RUN | 1.228877 | 3.720530 | 4.766456 | 0.004378 | 0.004416 | 0.004277 |
| error_of.test | RUN | 1.328604 | 3.749936 | 5.376965 | 0.003835 | 0.003700 | 0.004080 |
| extended_p_square.test | RUN | 1.477817 | 4.718721 | 5.291328 | 0.006076 | 0.006582 | 0.005815 |
| extended_p_square_quantile.test | RUN | 1.783146 | 7.257042 | 7.509611 | 0.011905 | 0.012253 | 0.011206 |
| external_accumulator.test | RUN | 1.223067 | 3.489052 | 4.694454 | 0.003894 | 0.004462 | 0.004195 |
| external_weights.test | RUN | 1.034509 | 2.927602 | 3.792358 | 0.003522 | 0.004165 | 0.004022 |
| kurtosis.test | RUN | 1.577381 | 4.583445 | 6.136784 | 0.004360 | 0.005922 | 0.005493 |
| max.test | RUN | 0.979776 | 2.686500 | 3.472776 | 0.004229 | 0.004268 | 0.004350 |
| mean.test | RUN | 1.391267 | 3.977543 | 5.070625 | 0.004102 | 0.004457 | 0.003550 |
| median.test | RUN | 1.840598 | 7.563576 | 7.698782 | 0.169481 | 0.165038 | 0.148950 |
| min.test | RUN | 1.075741 | 2.635375 | 3.505443 | 0.003781 | 0.003942 | 0.004141 |
| moment.test | RUN | 1.188409 | 3.192875 | 4.228175 | 0.003955 | 0.004340 | 0.003957 |
| p_square_cumul_dist.test | RUN | 1.538162 | 5.377855 | 5.795220 | 1.173508 | 1.280577 | 1.060979 |
| p_square_quantile.test | RUN | 1.327097 | 4.727859 | 4.920380 | 0.035662 | 0.038501 | 0.033027 |
| reference.test | RUN | 1.175047 | 3.130918 | 4.159176 | 0.003871 | 0.004118 | 0.003670 |
| rolling_count.test | RUN | 1.241931 | 3.420322 | 4.033970 | 0.004328 | 0.004180 | 0.004437 |
| rolling_sum.test | RUN | 1.040813 | 3.314703 | 4.329139 | 0.004630 | 0.004164 | 0.003878 |
| rolling_mean.test | RUN | 1.622308 | 6.334835 | 6.920272 | 0.004610 | 0.004658 | 0.004384 |
| rolling_variance.test | RUN | 1.770553 | 7.159829 | 7.946502 | 0.004601 | 0.004155 | 0.004372 |
| rolling_moment.test | RUN | 1.499298 | 4.274547 | 5.282156 | 0.004368 | 0.004429 | 0.004422 |
| skewness.test | RUN | 1.594553 | 4.396210 | 5.971623 | 0.005548 | 0.006044 | 0.005604 |
| sum.test | RUN | 1.090290 | 2.975532 | 3.783885 | 0.004067 | 0.004280 | 0.004398 |
| sum_kahan.test | RUN | 1.136630 | 3.154836 | 4.148195 | 0.019542 | 0.031806 | 0.020206 |
| tail.test | RUN | 1.235334 | 4.466039 | 4.650670 | 0.004105 | 0.004361 | 0.004141 |
| tail_mean.test | RUN | 1.700231 | 5.191143 | 6.675178 | 0.025270 | 0.037570 | 0.027372 |
| tail_quantile.test | RUN | 1.450290 | 4.281573 | 5.257427 | 0.031261 | 0.039644 | 0.030943 |
| variance.test | RUN | 1.339717 | 3.776454 | 5.154094 | 0.004327 | 0.003970 | 0.004489 |
| vector.test | RUN | 1.434595 | 4.826654 | 5.961011 | 0.004131 | 0.004096 | 0.004071 |
| weighted_covariance.test | RUN | 1.963119 | 7.060722 | 9.245862 | 0.003818 | 0.003814 | 0.004034 |
| weighted_extended_p_square.test | RUN | 1.335189 | 4.279537 | 4.958657 | 0.030490 | 0.032605 | 0.027481 |
| weighted_kurtosis.test | RUN | 1.554786 | 4.354005 | 6.032356 | 0.005558 | 0.006370 | 0.005268 |
| weighted_mean.test | RUN | 1.354901 | 3.791486 | 5.209895 | 0.003979 | 0.003946 | 0.003569 |
| weighted_median.test | RUN | 1.735748 | 5.252606 | 6.544845 | 1.290630 | 1.389117 | 1.290216 |
| weighted_moment.test | RUN | 1.115775 | 2.747944 | 3.817761 | 0.004059 | 0.003746 | 0.004064 |
| weighted_p_square_cumul_dist.test | RUN | 1.352026 | 4.309073 | 4.707699 | 0.162062 | 0.202416 | 0.136205 |
| weighted_p_square_quantile.test | RUN | 1.253932 | 4.223036 | 4.381397 | 0.037583 | 0.040645 | 0.035091 |
| weighted_skewness.test | RUN | 1.479758 | 4.115598 | 5.175360 | 0.005071 | 0.006414 | 0.004905 |
| weighted_sum.test | RUN | 0.782402 | 2.285169 | 3.030582 | 0.003653 | 0.004143 | 0.003629 |
| weighted_sum_kahan.test | RUN | 1.004781 | 2.496743 | 3.372873 | 0.011569 | 0.017763 | 0.011882 |
| weighted_variance.test | RUN | 1.611839 | 4.713148 | 6.400956 | 0.004100 | 0.004429 | 0.004267 |
| valarray.test | RUN | 1.522619 | 4.478963 | 5.996027 | 0.003858 | 0.003830 | 0.003809 |
| tail_variate_means.test | RUN | 1.952542 | 7.060615 | 8.334694 | 0.003852 | 0.003879 | 0.004123 |
| pot_quantile.test | RUN | 2.320896 | 7.741410 | 9.914368 | 0.014795 | 0.016738 | 0.013887 |
| weighted_pot_quantile.test | RUN | 2.391350 | 7.391305 | 10.163090 | 0.023305 | 0.027654 | 0.033868 |
| weighted_tail_mean.test | RUN | 2.103009 | 6.093758 | 8.720344 | 0.026027 | 0.036955 | 0.028872 |
| weighted_tail_quantile.test | RUN | 2.038460 | 5.431269 | 7.696522 | 0.022247 | 0.028935 | 0.022959 |
| weighted_tail_variate_means.test | RUN | 2.189448 | 6.464177 | 8.130667 | 0.002949 | 0.002771 | 0.002743 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.135× | 1.132×, 1.137× | 0.990× |
| clang | 0.956× | 0.957×, 0.956× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.003040s | 0.002975s | 0.003127s | byte equality observed |
| covariance.test | 1 | 0.003178s | 0.003095s | 0.002855s | byte equality observed |
| droppable.test | 1 | 0.003122s | 0.003126s | 0.003018s | byte equality observed |
| error_of.test | 1 | 0.002982s | 0.002940s | 0.002968s | byte equality observed |
| extended_p_square.test | 4 | 0.004797s | 0.004737s | 0.004485s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.010442s | 0.010395s | 0.009072s | byte equality observed |
| external_accumulator.test | 4 | 0.002802s | 0.002738s | 0.002721s | byte equality observed |
| external_weights.test | 6 | 0.002598s | 0.002515s | 0.002535s | byte equality observed |
| kurtosis.test | 4 | 0.004204s | 0.004806s | 0.004095s | byte equality observed |
| max.test | 6 | 0.002783s | 0.002639s | 0.002666s | byte equality observed |
| mean.test | 5 | 0.002815s | 0.002701s | 0.002720s | byte equality observed |
| median.test | 1 | 0.166623s | 0.173669s | 0.141199s | byte equality observed |
| min.test | 4 | 0.002740s | 0.002678s | 0.002731s | byte equality observed |
| moment.test | 6 | 0.002671s | 0.002652s | 0.002640s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.976741s | 1.134114s | 0.906223s | byte equality observed |
| p_square_quantile.test | 1 | 0.033983s | 0.035025s | 0.030967s | byte equality observed |
| pot_quantile.test | 2 | 0.012841s | 0.013731s | 0.012272s | byte equality observed |
| reference.test | 6 | 0.002809s | 0.002768s | 0.002757s | byte equality observed |
| rolling_count.test | 7 | 0.002733s | 0.002646s | 0.002675s | byte equality observed |
| rolling_mean.test | 6 | 0.002817s | 0.002758s | 0.002920s | byte equality observed |
| rolling_moment.test | 7 | 0.002814s | 0.002728s | 0.002908s | byte equality observed |
| rolling_sum.test | 7 | 0.002676s | 0.002605s | 0.002742s | byte equality observed |
| rolling_variance.test | 6 | 0.002791s | 0.002778s | 0.002746s | byte equality observed |
| skewness.test | 4 | 0.004039s | 0.004853s | 0.004126s | byte equality observed |
| sum.test | 3 | 0.002714s | 0.002632s | 0.002671s | byte equality observed |
| sum_kahan.test | 1 | 0.018489s | 0.029803s | 0.018370s | byte equality observed |
| tail.test | 4 | 0.002617s | 0.002509s | 0.002744s | byte equality observed |
| tail_mean.test | 1 | 0.024923s | 0.031783s | 0.027440s | byte equality observed |
| tail_quantile.test | 1 | 0.027860s | 0.032379s | 0.029367s | byte equality observed |
| tail_variate_means.test | 6 | 0.002704s | 0.002511s | 0.002604s | byte equality observed |
| valarray.test | 6 | 0.002649s | 0.002676s | 0.002632s | byte equality observed |
| variance.test | 5 | 0.002794s | 0.002713s | 0.002636s | byte equality observed |
| vector.test | 7 | 0.002617s | 0.002615s | 0.002565s | byte equality observed |
| weighted_covariance.test | 6 | 0.002564s | 0.002463s | 0.002533s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.028004s | 0.031610s | 0.025245s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.004078s | 0.005265s | 0.003998s | byte equality observed |
| weighted_mean.test | 7 | 0.002572s | 0.002442s | 0.002499s | byte equality observed |
| weighted_median.test | 1 | 1.143601s | 1.267575s | 1.140525s | byte equality observed |
| weighted_moment.test | 7 | 0.002513s | 0.002409s | 0.002474s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.158953s | 0.185821s | 0.141234s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.034924s | 0.039406s | 0.033366s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.030872s | 0.033095s | 0.029732s | byte equality observed |
| weighted_skewness.test | 4 | 0.004078s | 0.005301s | 0.004014s | byte equality observed |
| weighted_sum.test | 6 | 0.002555s | 0.002440s | 0.002435s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.010412s | 0.016040s | 0.010349s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.023866s | 0.027586s | 0.027325s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.026247s | 0.032910s | 0.029623s | byte equality observed |
| weighted_tail_variate_means.test | 6 | 0.002681s | 0.002607s | 0.002688s | byte equality observed |
| weighted_variance.test | 5 | 0.002811s | 0.002919s | 0.002827s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
