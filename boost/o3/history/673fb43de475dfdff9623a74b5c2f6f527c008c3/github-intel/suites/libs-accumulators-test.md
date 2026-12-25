# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.873244 | 2.558385 | 2.820334 | 0.003124 | 0.003094 | 0.003075 |
| covariance.test | RUN | 1.634795 | 6.552843 | 7.390058 | 0.003088 | 0.003117 | 0.002934 |
| droppable.test | RUN | 1.049487 | 3.499396 | 3.865692 | 0.003076 | 0.003116 | 0.003076 |
| error_of.test | RUN | 1.177051 | 3.417265 | 4.280480 | 0.002839 | 0.002834 | 0.002802 |
| extended_p_square.test | RUN | 1.239354 | 4.382320 | 4.288153 | 0.004881 | 0.005147 | 0.004531 |
| extended_p_square_quantile.test | RUN | 1.561727 | 6.734169 | 6.143846 | 0.010428 | 0.010643 | 0.009286 |
| external_accumulator.test | RUN | 1.068188 | 3.268813 | 3.818648 | 0.003019 | 0.003019 | 0.002942 |
| external_weights.test | RUN | 0.907441 | 2.588450 | 3.006581 | 0.002943 | 0.002550 | 0.002738 |
| kurtosis.test | RUN | 1.353060 | 4.205521 | 5.044216 | 0.004073 | 0.004971 | 0.004229 |
| max.test | RUN | 0.859856 | 2.498067 | 2.767297 | 0.002938 | 0.003107 | 0.002895 |
| mean.test | RUN | 1.127616 | 3.577086 | 4.070891 | 0.003020 | 0.003102 | 0.002963 |
| median.test | RUN | 1.548863 | 6.889746 | 6.182708 | 0.155342 | 0.163010 | 0.137396 |
| min.test | RUN | 0.858391 | 2.474091 | 2.821726 | 0.003134 | 0.003029 | 0.002884 |
| moment.test | RUN | 0.973433 | 2.931497 | 3.295675 | 0.003122 | 0.003114 | 0.002847 |
| p_square_cumul_dist.test | RUN | 1.297559 | 4.946241 | 4.713904 | 1.091229 | 1.242067 | 0.959275 |
| p_square_quantile.test | RUN | 1.120468 | 4.490468 | 3.907801 | 0.032188 | 0.037533 | 0.029591 |
| reference.test | RUN | 0.986349 | 2.782961 | 3.230479 | 0.003098 | 0.003108 | 0.002826 |
| rolling_count.test | RUN | 1.020525 | 3.084088 | 3.420113 | 0.003075 | 0.003087 | 0.002929 |
| rolling_sum.test | RUN | 1.010187 | 3.202263 | 3.467867 | 0.003188 | 0.003072 | 0.002952 |
| rolling_mean.test | RUN | 1.377112 | 5.767175 | 5.625548 | 0.003024 | 0.003184 | 0.003110 |
| rolling_variance.test | RUN | 1.509791 | 6.593038 | 6.457718 | 0.003138 | 0.003102 | 0.003055 |
| rolling_moment.test | RUN | 1.219295 | 3.926092 | 4.283328 | 0.003212 | 0.003230 | 0.002955 |
| skewness.test | RUN | 1.317716 | 4.032903 | 4.675949 | 0.004272 | 0.004976 | 0.004203 |
| sum.test | RUN | 0.922148 | 2.775570 | 3.156317 | 0.002922 | 0.003126 | 0.002931 |
| sum_kahan.test | RUN | 1.001400 | 2.923745 | 3.263276 | 0.023676 | 0.029703 | 0.022282 |
| tail.test | RUN | 1.067389 | 4.145846 | 3.765750 | 0.002981 | 0.003110 | 0.002975 |
| tail_mean.test | RUN | 1.467046 | 4.757975 | 5.392961 | 0.023134 | 0.025335 | 0.022792 |
| tail_quantile.test | RUN | 1.205806 | 3.847687 | 4.280077 | 0.026974 | 0.029265 | 0.024767 |
| variance.test | RUN | 1.149763 | 3.512807 | 4.104610 | 0.002780 | 0.003142 | 0.002996 |
| vector.test | RUN | 1.237298 | 4.305982 | 4.965227 | 0.002905 | 0.002977 | 0.002837 |
| weighted_covariance.test | RUN | 1.693030 | 6.573960 | 7.457974 | 0.002956 | 0.003004 | 0.002746 |
| weighted_extended_p_square.test | RUN | 1.147281 | 3.903689 | 3.830548 | 0.026947 | 0.030853 | 0.023203 |
| weighted_kurtosis.test | RUN | 1.319004 | 3.944349 | 4.748924 | 0.004094 | 0.005304 | 0.004230 |
| weighted_mean.test | RUN | 1.127812 | 3.485027 | 4.107543 | 0.002747 | 0.002860 | 0.002625 |
| weighted_median.test | RUN | 1.495505 | 4.693734 | 5.289157 | 1.289813 | 1.332972 | 1.261185 |
| weighted_moment.test | RUN | 0.921673 | 2.594025 | 3.100748 | 0.002728 | 0.002940 | 0.002779 |
| weighted_p_square_cumul_dist.test | RUN | 1.143082 | 4.009794 | 3.648598 | 0.148246 | 0.162556 | 0.130916 |
| weighted_p_square_quantile.test | RUN | 1.058993 | 3.958262 | 3.431699 | 0.031359 | 0.038223 | 0.032087 |
| weighted_skewness.test | RUN | 1.293481 | 3.500078 | 4.504384 | 0.003987 | 0.005492 | 0.004385 |
| weighted_sum.test | RUN | 0.780777 | 2.194031 | 2.424923 | 0.002931 | 0.002906 | 0.002815 |
| weighted_sum_kahan.test | RUN | 0.776849 | 2.338971 | 2.620755 | 0.013245 | 0.016317 | 0.012330 |
| weighted_variance.test | RUN | 1.382119 | 4.354381 | 5.170636 | 0.003159 | 0.003182 | 0.003022 |
| valarray.test | RUN | 1.308776 | 4.042431 | 4.765466 | 0.002779 | 0.003006 | 0.002750 |
| tail_variate_means.test | RUN | 1.633096 | 6.293816 | 6.700126 | 0.002964 | 0.002945 | 0.002759 |
| pot_quantile.test | RUN | 2.013713 | 7.006783 | 7.879694 | 0.012516 | 0.013052 | 0.011880 |
| weighted_pot_quantile.test | RUN | 1.979263 | 6.680816 | 8.021921 | 0.020430 | 0.023158 | 0.029086 |
| weighted_tail_mean.test | RUN | 1.785864 | 5.507130 | 6.742841 | 0.024256 | 0.027063 | 0.023372 |
| weighted_tail_quantile.test | RUN | 1.789536 | 4.787537 | 5.865593 | 0.018301 | 0.022069 | 0.018363 |
| weighted_tail_variate_means.test | RUN | 1.885913 | 5.741456 | 6.750490 | 0.002006 | 0.001982 | 0.001961 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.087× | 1.098×, 1.075× | 0.998× |
| clang | 0.950× | 0.943×, 0.956× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002434s | 0.002297s | 0.002240s | byte equality observed |
| covariance.test | 1 | 0.002473s | 0.002315s | 0.002536s | byte equality observed |
| droppable.test | 1 | 0.002452s | 0.002433s | 0.002282s | byte equality observed |
| error_of.test | 5 | 0.002197s | 0.002100s | 0.002053s | byte equality observed |
| extended_p_square.test | 4 | 0.003934s | 0.004021s | 0.003651s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.008999s | 0.010045s | 0.008338s | byte equality observed |
| external_accumulator.test | 6 | 0.002241s | 0.002175s | 0.002111s | byte equality observed |
| external_weights.test | 7 | 0.002065s | 0.002060s | 0.001988s | byte equality observed |
| kurtosis.test | 5 | 0.003256s | 0.004056s | 0.003306s | byte equality observed |
| max.test | 6 | 0.002180s | 0.002112s | 0.002060s | byte equality observed |
| mean.test | 7 | 0.002190s | 0.002154s | 0.002117s | byte equality observed |
| median.test | 1 | 0.152841s | 0.158016s | 0.137105s | byte equality observed |
| min.test | 8 | 0.002226s | 0.002084s | 0.002093s | byte equality observed |
| moment.test | 8 | 0.002214s | 0.002126s | 0.002047s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.892597s | 1.002358s | 0.810017s | byte equality observed |
| p_square_quantile.test | 1 | 0.031441s | 0.034722s | 0.029390s | byte equality observed |
| pot_quantile.test | 2 | 0.012454s | 0.011987s | 0.012201s | byte equality observed |
| reference.test | 7 | 0.002254s | 0.002149s | 0.002146s | byte equality observed |
| rolling_count.test | 8 | 0.002271s | 0.002133s | 0.002126s | byte equality observed |
| rolling_mean.test | 8 | 0.002380s | 0.002280s | 0.002271s | byte equality observed |
| rolling_moment.test | 8 | 0.002329s | 0.002205s | 0.002233s | byte equality observed |
| rolling_sum.test | 8 | 0.002242s | 0.002138s | 0.002170s | byte equality observed |
| rolling_variance.test | 6 | 0.002360s | 0.002292s | 0.002277s | byte equality observed |
| skewness.test | 5 | 0.003427s | 0.004059s | 0.003643s | byte equality observed |
| sum.test | 7 | 0.002223s | 0.002190s | 0.002095s | byte equality observed |
| sum_kahan.test | 1 | 0.023210s | 0.028821s | 0.021556s | byte equality observed |
| tail.test | 7 | 0.002208s | 0.002125s | 0.002121s | byte equality observed |
| tail_mean.test | 1 | 0.021911s | 0.026241s | 0.022253s | byte equality observed |
| tail_quantile.test | 1 | 0.025268s | 0.030132s | 0.024493s | byte equality observed |
| tail_variate_means.test | 7 | 0.002162s | 0.002102s | 0.002093s | byte equality observed |
| valarray.test | 6 | 0.002174s | 0.002086s | 0.002091s | byte equality observed |
| variance.test | 8 | 0.002191s | 0.002123s | 0.002171s | byte equality observed |
| vector.test | 8 | 0.002108s | 0.002080s | 0.002078s | byte equality observed |
| weighted_covariance.test | 8 | 0.002126s | 0.002019s | 0.002064s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.025896s | 0.028315s | 0.024221s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.003538s | 0.004732s | 0.003746s | byte equality observed |
| weighted_mean.test | 8 | 0.002088s | 0.002075s | 0.002055s | byte equality observed |
| weighted_median.test | 1 | 1.100329s | 1.159169s | 1.083174s | byte equality observed |
| weighted_moment.test | 6 | 0.002132s | 0.001999s | 0.002006s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.149897s | 0.181998s | 0.142255s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.034049s | 0.038708s | 0.032773s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.029846s | 0.030249s | 0.028169s | byte equality observed |
| weighted_skewness.test | 4 | 0.003591s | 0.004796s | 0.003722s | byte equality observed |
| weighted_sum.test | 7 | 0.002122s | 0.002010s | 0.001986s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.012439s | 0.015407s | 0.011591s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.023191s | 0.023500s | 0.022430s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.024930s | 0.026433s | 0.024612s | byte equality observed |
| weighted_tail_variate_means.test | 8 | 0.002204s | 0.002130s | 0.002058s | byte equality observed |
| weighted_variance.test | 7 | 0.002370s | 0.002441s | 0.002346s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
