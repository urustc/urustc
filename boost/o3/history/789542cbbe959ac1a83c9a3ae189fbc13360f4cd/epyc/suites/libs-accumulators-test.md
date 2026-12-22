# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.758795 | 2.049780 | 2.404655 | 0.003670 | 0.003529 | 0.003413 |
| covariance.test | RUN | 1.438411 | 5.231545 | 6.260419 | 0.003623 | 0.003593 | 0.003522 |
| droppable.test | RUN | 0.966743 | 2.738243 | 3.353256 | 0.003640 | 0.003694 | 0.003417 |
| error_of.test | RUN | 1.031309 | 2.689883 | 3.551824 | 0.003400 | 0.003785 | 0.003311 |
| extended_p_square.test | RUN | 1.066403 | 3.370406 | 3.722671 | 0.005037 | 0.005095 | 0.004894 |
| extended_p_square_quantile.test | RUN | 1.394994 | 5.276414 | 5.284923 | 0.009175 | 0.009356 | 0.007901 |
| external_accumulator.test | RUN | 0.892459 | 2.550956 | 3.192140 | 0.003549 | 0.003490 | 0.003540 |
| external_weights.test | RUN | 0.830196 | 2.096553 | 2.578445 | 0.003392 | 0.003132 | 0.003051 |
| kurtosis.test | RUN | 1.189955 | 3.379586 | 4.304272 | 0.004676 | 0.005314 | 0.004550 |
| max.test | RUN | 0.765174 | 1.956726 | 2.387459 | 0.003570 | 0.003373 | 0.003426 |
| mean.test | RUN | 0.998946 | 2.813908 | 3.454733 | 0.003576 | 0.003256 | 0.003680 |
| median.test | RUN | 1.365002 | 5.442205 | 5.361046 | 0.127444 | 0.131735 | 0.109641 |
| min.test | RUN | 0.760079 | 2.020543 | 2.347596 | 0.003438 | 0.003528 | 0.003320 |
| moment.test | RUN | 0.867683 | 2.263066 | 2.885840 | 0.004268 | 0.003502 | 0.003100 |
| p_square_cumul_dist.test | RUN | 1.126642 | 3.929041 | 3.958032 | 0.892471 | 1.035366 | 0.815712 |
| p_square_quantile.test | RUN | 0.999413 | 3.368671 | 3.329972 | 0.028700 | 0.026010 | 0.024896 |
| reference.test | RUN | 0.863351 | 2.276131 | 2.887080 | 0.003562 | 0.003302 | 0.003287 |
| rolling_count.test | RUN | 0.887553 | 2.459553 | 2.963569 | 0.003641 | 0.003589 | 0.003693 |
| rolling_sum.test | RUN | 0.904775 | 2.516640 | 2.716045 | 0.003564 | 0.003624 | 0.003571 |
| rolling_mean.test | RUN | 1.231667 | 4.600415 | 4.933630 | 0.003584 | 0.003201 | 0.003734 |
| rolling_variance.test | RUN | 1.323768 | 5.251605 | 5.575387 | 0.003587 | 0.003515 | 0.003287 |
| rolling_moment.test | RUN | 1.088528 | 3.109252 | 3.663999 | 0.003652 | 0.003338 | 0.003447 |
| skewness.test | RUN | 1.143852 | 3.172390 | 4.107318 | 0.004262 | 0.005036 | 0.004449 |
| sum.test | RUN | 0.808539 | 2.189637 | 2.567569 | 0.003257 | 0.003480 | 0.003512 |
| sum_kahan.test | RUN | 0.851455 | 2.354677 | 2.738700 | 0.017013 | 0.028159 | 0.017040 |
| tail.test | RUN | 0.937111 | 3.155188 | 3.128165 | 0.003434 | 0.003609 | 0.003408 |
| tail_mean.test | RUN | 1.262208 | 3.714940 | 4.545897 | 0.021807 | 0.028131 | 0.022074 |
| tail_quantile.test | RUN | 1.065545 | 3.037741 | 3.524807 | 0.023870 | 0.029601 | 0.024010 |
| variance.test | RUN | 1.044578 | 2.832585 | 3.434641 | 0.003488 | 0.003457 | 0.003216 |
| vector.test | RUN | 1.097363 | 3.384301 | 4.163201 | 0.003304 | 0.003355 | 0.002776 |
| weighted_covariance.test | RUN | 1.477681 | 5.159963 | 6.224552 | 0.002915 | 0.003157 | 0.003275 |
| weighted_extended_p_square.test | RUN | 0.995803 | 3.105783 | 3.182852 | 0.021364 | 0.025290 | 0.019939 |
| weighted_kurtosis.test | RUN | 1.149618 | 3.145810 | 4.037304 | 0.004437 | 0.005571 | 0.004319 |
| weighted_mean.test | RUN | 1.006394 | 2.796085 | 3.429340 | 0.003128 | 0.003373 | 0.003269 |
| weighted_median.test | RUN | 1.245893 | 3.714465 | 4.510199 | 1.073927 | 1.172390 | 1.104702 |
| weighted_moment.test | RUN | 0.813911 | 2.024739 | 2.596461 | 0.003166 | 0.003301 | 0.003279 |
| weighted_p_square_cumul_dist.test | RUN | 0.980569 | 3.047502 | 3.188276 | 0.123703 | 0.138996 | 0.109769 |
| weighted_p_square_quantile.test | RUN | 0.913533 | 3.063337 | 2.875824 | 0.025948 | 0.031434 | 0.026151 |
| weighted_skewness.test | RUN | 1.020828 | 2.833119 | 3.452488 | 0.004213 | 0.005350 | 0.004156 |
| weighted_sum.test | RUN | 0.670703 | 1.693536 | 2.022023 | 0.002716 | 0.003707 | 0.002969 |
| weighted_sum_kahan.test | RUN | 0.720414 | 1.866263 | 2.191020 | 0.010155 | 0.015629 | 0.010015 |
| weighted_variance.test | RUN | 1.203939 | 3.412108 | 4.346436 | 0.003236 | 0.003672 | 0.003589 |
| valarray.test | RUN | 1.107766 | 3.274137 | 4.027853 | 0.003340 | 0.003239 | 0.003184 |
| tail_variate_means.test | RUN | 1.436492 | 5.128583 | 5.588672 | 0.003218 | 0.003255 | 0.003230 |
| pot_quantile.test | RUN | 1.741139 | 5.628490 | 6.694006 | 0.011449 | 0.012957 | 0.011051 |
| weighted_pot_quantile.test | RUN | 1.774169 | 5.458870 | 6.814942 | 0.026076 | 0.030656 | 0.024986 |
| weighted_tail_mean.test | RUN | 1.530441 | 4.377843 | 5.764431 | 0.021959 | 0.028122 | 0.022647 |
| weighted_tail_quantile.test | RUN | 1.576441 | 3.871635 | 5.216355 | 0.019019 | 0.022359 | 0.019610 |
| weighted_tail_variate_means.test | RUN | 1.731698 | 4.860543 | 5.839782 | 0.002503 | 0.002390 | 0.002304 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.173× | 1.188×, 1.159× | 1.004× |
| clang | 0.943× | 0.955×, 0.932× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002606s | 0.002666s | 0.002712s | byte equality observed |
| covariance.test | 1 | 0.002667s | 0.002689s | 0.002683s | byte equality observed |
| droppable.test | 1 | 0.002674s | 0.002712s | 0.002662s | byte equality observed |
| error_of.test | 5 | 0.002141s | 0.002098s | 0.002187s | byte equality observed |
| extended_p_square.test | 4 | 0.003680s | 0.003652s | 0.003521s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.006838s | 0.007893s | 0.006687s | byte equality observed |
| external_accumulator.test | 7 | 0.002229s | 0.002217s | 0.002243s | byte equality observed |
| external_weights.test | 5 | 0.002080s | 0.001976s | 0.002034s | byte equality observed |
| kurtosis.test | 4 | 0.003108s | 0.003812s | 0.003025s | byte equality observed |
| max.test | 8 | 0.002176s | 0.002158s | 0.002068s | byte equality observed |
| mean.test | 5 | 0.002212s | 0.002131s | 0.002138s | byte equality observed |
| median.test | 1 | 0.120470s | 0.125619s | 0.110666s | byte equality observed |
| min.test | 6 | 0.002160s | 0.002124s | 0.002142s | byte equality observed |
| moment.test | 5 | 0.002213s | 0.002141s | 0.002074s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.807314s | 0.938336s | 0.713337s | byte equality observed |
| p_square_quantile.test | 1 | 0.028090s | 0.028609s | 0.024237s | byte equality observed |
| pot_quantile.test | 2 | 0.010225s | 0.011667s | 0.009893s | byte equality observed |
| reference.test | 8 | 0.002260s | 0.002254s | 0.002192s | byte equality observed |
| rolling_count.test | 8 | 0.002232s | 0.002164s | 0.002145s | byte equality observed |
| rolling_mean.test | 8 | 0.002269s | 0.002241s | 0.002141s | byte equality observed |
| rolling_moment.test | 8 | 0.002279s | 0.002238s | 0.002248s | byte equality observed |
| rolling_sum.test | 8 | 0.002173s | 0.002131s | 0.002168s | byte equality observed |
| rolling_variance.test | 6 | 0.002301s | 0.002221s | 0.002230s | byte equality observed |
| skewness.test | 4 | 0.003013s | 0.003876s | 0.003248s | byte equality observed |
| sum.test | 8 | 0.002149s | 0.002076s | 0.002145s | byte equality observed |
| sum_kahan.test | 1 | 0.015754s | 0.026680s | 0.015981s | byte equality observed |
| tail.test | 8 | 0.002182s | 0.002068s | 0.002202s | byte equality observed |
| tail_mean.test | 1 | 0.019925s | 0.023630s | 0.019127s | byte equality observed |
| tail_quantile.test | 1 | 0.022862s | 0.027788s | 0.021650s | byte equality observed |
| tail_variate_means.test | 7 | 0.002141s | 0.002016s | 0.001967s | byte equality observed |
| valarray.test | 7 | 0.002092s | 0.002063s | 0.002061s | byte equality observed |
| variance.test | 7 | 0.002196s | 0.002128s | 0.002087s | byte equality observed |
| vector.test | 9 | 0.002081s | 0.002019s | 0.001996s | byte equality observed |
| weighted_covariance.test | 9 | 0.002072s | 0.002027s | 0.001964s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.020514s | 0.022788s | 0.017583s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003071s | 0.004324s | 0.003028s | byte equality observed |
| weighted_mean.test | 6 | 0.002073s | 0.001998s | 0.001997s | byte equality observed |
| weighted_median.test | 1 | 0.983388s | 1.120402s | 1.000831s | byte equality observed |
| weighted_moment.test | 8 | 0.002025s | 0.002033s | 0.001932s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.130045s | 0.176471s | 0.113809s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.026455s | 0.033326s | 0.025652s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.024938s | 0.027919s | 0.023948s | byte equality observed |
| weighted_skewness.test | 4 | 0.003300s | 0.004635s | 0.003227s | byte equality observed |
| weighted_sum.test | 6 | 0.002084s | 0.002171s | 0.001963s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.008924s | 0.014243s | 0.008774s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.020338s | 0.023081s | 0.020484s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.021651s | 0.026216s | 0.021991s | byte equality observed |
| weighted_tail_variate_means.test | 4 | 0.002200s | 0.002181s | 0.002037s | byte equality observed |
| weighted_variance.test | 4 | 0.002294s | 0.002378s | 0.002188s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
