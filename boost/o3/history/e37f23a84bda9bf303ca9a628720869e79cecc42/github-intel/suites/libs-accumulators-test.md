# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.804759 | 2.395243 | 2.588177 | 0.003143 | 0.003038 | 0.002793 |
| covariance.test | RUN | 1.571215 | 6.094823 | 6.677950 | 0.003131 | 0.003227 | 0.003156 |
| droppable.test | RUN | 0.989511 | 3.286266 | 3.580432 | 0.003220 | 0.003134 | 0.002628 |
| error_of.test | RUN | 1.077054 | 3.202377 | 3.769406 | 0.002928 | 0.002796 | 0.002833 |
| extended_p_square.test | RUN | 1.175102 | 4.116385 | 3.987920 | 0.005109 | 0.005215 | 0.004743 |
| extended_p_square_quantile.test | RUN | 1.502164 | 6.285593 | 5.684017 | 0.009515 | 0.009981 | 0.008550 |
| external_accumulator.test | RUN | 0.984375 | 3.024423 | 3.456752 | 0.003033 | 0.003168 | 0.002926 |
| external_weights.test | RUN | 0.868263 | 2.462224 | 2.752930 | 0.002950 | 0.002929 | 0.002743 |
| kurtosis.test | RUN | 1.306930 | 3.984519 | 4.533413 | 0.004314 | 0.005532 | 0.004146 |
| max.test | RUN | 0.832329 | 2.335985 | 2.652267 | 0.003235 | 0.002997 | 0.003001 |
| mean.test | RUN | 1.063109 | 3.388144 | 3.752371 | 0.003079 | 0.003222 | 0.003104 |
| median.test | RUN | 1.514974 | 6.464259 | 5.743572 | 0.155517 | 0.152947 | 0.136318 |
| min.test | RUN | 0.817606 | 2.379530 | 2.583072 | 0.003075 | 0.003153 | 0.002939 |
| moment.test | RUN | 0.939594 | 2.685045 | 3.087778 | 0.003099 | 0.003223 | 0.002713 |
| p_square_cumul_dist.test | RUN | 1.232508 | 4.678367 | 4.270923 | 1.072368 | 1.175656 | 0.958680 |
| p_square_quantile.test | RUN | 1.066214 | 4.126949 | 3.617420 | 0.032311 | 0.033254 | 0.029267 |
| reference.test | RUN | 0.916457 | 2.637049 | 3.013258 | 0.003179 | 0.002968 | 0.002955 |
| rolling_count.test | RUN | 0.969720 | 3.031433 | 3.117869 | 0.003042 | 0.003052 | 0.003082 |
| rolling_sum.test | RUN | 0.924667 | 3.029262 | 3.011568 | 0.003163 | 0.003051 | 0.003081 |
| rolling_mean.test | RUN | 1.299206 | 5.426197 | 5.206863 | 0.003130 | 0.003466 | 0.003226 |
| rolling_variance.test | RUN | 1.422769 | 6.250356 | 5.904520 | 0.003256 | 0.003397 | 0.003210 |
| rolling_moment.test | RUN | 1.120023 | 3.660932 | 3.906452 | 0.003178 | 0.003318 | 0.003215 |
| skewness.test | RUN | 1.217809 | 3.772868 | 4.335195 | 0.004185 | 0.005325 | 0.004248 |
| sum.test | RUN | 0.876903 | 2.577238 | 2.808016 | 0.003191 | 0.003150 | 0.003048 |
| sum_kahan.test | RUN | 0.927017 | 2.787079 | 2.983701 | 0.014430 | 0.023970 | 0.014407 |
| tail.test | RUN | 0.951493 | 3.800887 | 3.367440 | 0.003174 | 0.003108 | 0.002911 |
| tail_mean.test | RUN | 1.404681 | 4.431217 | 4.966739 | 0.024961 | 0.026586 | 0.025759 |
| tail_quantile.test | RUN | 1.135087 | 3.675525 | 3.892970 | 0.029829 | 0.031068 | 0.028423 |
| variance.test | RUN | 1.106167 | 3.292779 | 3.738258 | 0.003063 | 0.003267 | 0.003052 |
| vector.test | RUN | 1.209033 | 4.034382 | 4.540160 | 0.002895 | 0.003036 | 0.002852 |
| weighted_covariance.test | RUN | 1.621530 | 6.058674 | 6.819541 | 0.002946 | 0.003125 | 0.002703 |
| weighted_extended_p_square.test | RUN | 1.087022 | 3.712228 | 3.590808 | 0.025452 | 0.028768 | 0.023346 |
| weighted_kurtosis.test | RUN | 1.247635 | 3.399649 | 4.342078 | 0.004054 | 0.005982 | 0.003918 |
| weighted_mean.test | RUN | 1.080272 | 3.292867 | 3.765129 | 0.003024 | 0.003030 | 0.002827 |
| weighted_median.test | RUN | 1.389341 | 4.494077 | 4.911614 | 1.361020 | 1.405877 | 1.311052 |
| weighted_moment.test | RUN | 0.867201 | 2.484733 | 2.813037 | 0.003045 | 0.002818 | 0.002828 |
| weighted_p_square_cumul_dist.test | RUN | 1.099226 | 3.704194 | 3.468326 | 0.145187 | 0.184613 | 0.128772 |
| weighted_p_square_quantile.test | RUN | 0.995302 | 3.704073 | 2.977778 | 0.031400 | 0.035746 | 0.029146 |
| weighted_skewness.test | RUN | 1.220068 | 3.553434 | 4.158414 | 0.004260 | 0.006024 | 0.003884 |
| weighted_sum.test | RUN | 0.729013 | 1.992368 | 2.230426 | 0.002582 | 0.003161 | 0.002845 |
| weighted_sum_kahan.test | RUN | 0.694843 | 2.186360 | 2.404689 | 0.008016 | 0.013440 | 0.008603 |
| weighted_variance.test | RUN | 1.332611 | 4.062898 | 4.697049 | 0.003239 | 0.003516 | 0.003119 |
| valarray.test | RUN | 1.193302 | 3.849070 | 4.385454 | 0.003097 | 0.002966 | 0.002877 |
| tail_variate_means.test | RUN | 1.584768 | 5.889932 | 6.162428 | 0.002898 | 0.003139 | 0.002969 |
| pot_quantile.test | RUN | 1.912182 | 6.701504 | 7.240955 | 0.012779 | 0.014758 | 0.011832 |
| weighted_pot_quantile.test | RUN | 1.906951 | 6.236267 | 7.384433 | 0.030775 | 0.025329 | 0.030535 |
| weighted_tail_mean.test | RUN | 1.694361 | 5.306170 | 6.166475 | 0.025880 | 0.028780 | 0.025916 |
| weighted_tail_quantile.test | RUN | 1.675809 | 4.741895 | 5.467920 | 0.020261 | 0.024168 | 0.020530 |
| weighted_tail_variate_means.test | RUN | 1.771246 | 5.495590 | 6.259743 | 0.002181 | 0.002096 | 0.002050 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.107× | 1.108×, 1.106× | 0.994× |
| clang | 0.952× | 0.954×, 0.949× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002570s | 0.002518s | 0.002477s | byte equality observed |
| covariance.test | 1 | 0.002546s | 0.002475s | 0.002632s | byte equality observed |
| droppable.test | 1 | 0.002491s | 0.002491s | 0.002489s | byte equality observed |
| error_of.test | 1 | 0.002471s | 0.002403s | 0.002427s | byte equality observed |
| extended_p_square.test | 4 | 0.003953s | 0.004102s | 0.003715s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.008275s | 0.008545s | 0.007585s | byte equality observed |
| external_accumulator.test | 6 | 0.002243s | 0.002194s | 0.002170s | byte equality observed |
| external_weights.test | 7 | 0.002115s | 0.002082s | 0.002028s | byte equality observed |
| kurtosis.test | 4 | 0.003177s | 0.004222s | 0.003164s | byte equality observed |
| max.test | 7 | 0.002226s | 0.002130s | 0.002144s | byte equality observed |
| mean.test | 5 | 0.002198s | 0.002224s | 0.002173s | byte equality observed |
| median.test | 1 | 0.148558s | 0.151472s | 0.138831s | byte equality observed |
| min.test | 6 | 0.002185s | 0.002194s | 0.002125s | byte equality observed |
| moment.test | 6 | 0.002174s | 0.002168s | 0.002097s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.890869s | 1.023327s | 0.823914s | byte equality observed |
| p_square_quantile.test | 1 | 0.032294s | 0.032859s | 0.027994s | byte equality observed |
| pot_quantile.test | 2 | 0.011500s | 0.012944s | 0.011231s | byte equality observed |
| reference.test | 8 | 0.002209s | 0.002226s | 0.002140s | byte equality observed |
| rolling_count.test | 8 | 0.002224s | 0.002210s | 0.002128s | byte equality observed |
| rolling_mean.test | 8 | 0.002314s | 0.002334s | 0.002165s | byte equality observed |
| rolling_moment.test | 8 | 0.002295s | 0.002244s | 0.002179s | byte equality observed |
| rolling_sum.test | 8 | 0.002232s | 0.002168s | 0.002078s | byte equality observed |
| rolling_variance.test | 7 | 0.002325s | 0.002288s | 0.002237s | byte equality observed |
| skewness.test | 5 | 0.003244s | 0.004120s | 0.003098s | byte equality observed |
| sum.test | 7 | 0.002179s | 0.002119s | 0.002093s | byte equality observed |
| sum_kahan.test | 1 | 0.013851s | 0.022759s | 0.013664s | byte equality observed |
| tail.test | 8 | 0.002185s | 0.002133s | 0.002113s | byte equality observed |
| tail_mean.test | 1 | 0.024981s | 0.025939s | 0.024742s | byte equality observed |
| tail_quantile.test | 1 | 0.028585s | 0.030230s | 0.027120s | byte equality observed |
| tail_variate_means.test | 7 | 0.002150s | 0.002132s | 0.002094s | byte equality observed |
| valarray.test | 8 | 0.002148s | 0.002110s | 0.002061s | byte equality observed |
| variance.test | 8 | 0.002158s | 0.002205s | 0.002124s | byte equality observed |
| vector.test | 9 | 0.002102s | 0.002011s | 0.002064s | byte equality observed |
| weighted_covariance.test | 8 | 0.002124s | 0.002044s | 0.001994s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.024384s | 0.029484s | 0.023660s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003232s | 0.004845s | 0.003162s | byte equality observed |
| weighted_mean.test | 8 | 0.002096s | 0.002028s | 0.001999s | byte equality observed |
| weighted_median.test | 1 | 1.162245s | 1.236518s | 1.148068s | byte equality observed |
| weighted_moment.test | 8 | 0.002045s | 0.001999s | 0.001968s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.145304s | 0.184904s | 0.129819s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.030930s | 0.036757s | 0.030301s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.028852s | 0.031274s | 0.028574s | byte equality observed |
| weighted_skewness.test | 4 | 0.003274s | 0.004989s | 0.003417s | byte equality observed |
| weighted_sum.test | 8 | 0.002047s | 0.002041s | 0.001998s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.007595s | 0.012290s | 0.007591s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.024680s | 0.025435s | 0.024722s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.025248s | 0.028582s | 0.026366s | byte equality observed |
| weighted_tail_variate_means.test | 8 | 0.002158s | 0.002133s | 0.002076s | byte equality observed |
| weighted_variance.test | 7 | 0.002296s | 0.002541s | 0.002243s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
