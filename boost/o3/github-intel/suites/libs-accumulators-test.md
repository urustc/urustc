# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.560543 | 1.683870 | 1.853092 | 0.002467 | 0.002326 | 0.002011 |
| covariance.test | RUN | 1.128152 | 4.512578 | 4.727885 | 0.002185 | 0.002372 | 0.002032 |
| droppable.test | RUN | 0.711922 | 2.306943 | 2.540515 | 0.002336 | 0.002403 | 0.001846 |
| error_of.test | RUN | 0.782876 | 2.240664 | 2.666752 | 0.001957 | 0.002213 | 0.001732 |
| extended_p_square.test | RUN | 0.821517 | 2.947078 | 2.820566 | 0.003591 | 0.003901 | 0.003227 |
| extended_p_square_quantile.test | RUN | 1.076136 | 4.639273 | 4.043999 | 0.006854 | 0.007842 | 0.006695 |
| external_accumulator.test | RUN | 0.702642 | 2.213510 | 2.472357 | 0.002258 | 0.002282 | 0.001942 |
| external_weights.test | RUN | 0.606238 | 1.709681 | 1.932170 | 0.001966 | 0.002205 | 0.001794 |
| kurtosis.test | RUN | 0.909632 | 2.820093 | 3.221222 | 0.002991 | 0.003773 | 0.002871 |
| max.test | RUN | 0.570783 | 1.685572 | 1.896013 | 0.002455 | 0.002383 | 0.001937 |
| mean.test | RUN | 0.767845 | 2.402434 | 2.672968 | 0.002122 | 0.002380 | 0.001977 |
| median.test | RUN | 1.065367 | 4.771063 | 4.070789 | 0.105089 | 0.117296 | 0.104069 |
| min.test | RUN | 0.579122 | 1.707761 | 1.785928 | 0.001880 | 0.002346 | 0.001820 |
| moment.test | RUN | 0.649511 | 1.896979 | 2.166618 | 0.002237 | 0.002437 | 0.001854 |
| p_square_cumul_dist.test | RUN | 0.869226 | 3.372701 | 3.039750 | 0.731167 | 0.901737 | 0.701941 |
| p_square_quantile.test | RUN | 0.767033 | 2.979236 | 2.627871 | 0.022825 | 0.024215 | 0.020727 |
| reference.test | RUN | 0.658138 | 1.879275 | 2.147952 | 0.002310 | 0.002311 | 0.001663 |
| rolling_count.test | RUN | 0.664644 | 2.179296 | 2.137183 | 0.001967 | 0.002263 | 0.001726 |
| rolling_sum.test | RUN | 0.682856 | 2.038028 | 2.230974 | 0.002272 | 0.002295 | 0.001946 |
| rolling_mean.test | RUN | 0.954227 | 3.921193 | 3.678014 | 0.002232 | 0.002095 | 0.002074 |
| rolling_variance.test | RUN | 1.130784 | 4.545057 | 4.197552 | 0.002651 | 0.002333 | 0.002133 |
| rolling_moment.test | RUN | 0.836178 | 2.635569 | 2.738548 | 0.002395 | 0.002279 | 0.002074 |
| skewness.test | RUN | 0.880079 | 2.704106 | 3.060991 | 0.003133 | 0.004043 | 0.002806 |
| sum.test | RUN | 0.610269 | 1.868853 | 2.049276 | 0.002263 | 0.002291 | 0.002041 |
| sum_kahan.test | RUN | 0.670417 | 1.981182 | 2.148404 | 0.011296 | 0.018738 | 0.011119 |
| tail.test | RUN | 0.713306 | 2.754083 | 2.403012 | 0.002125 | 0.002236 | 0.002005 |
| tail_mean.test | RUN | 1.003095 | 3.177473 | 3.466180 | 0.019919 | 0.021187 | 0.018246 |
| tail_quantile.test | RUN | 0.812771 | 2.613325 | 2.715501 | 0.021850 | 0.025284 | 0.020808 |
| variance.test | RUN | 0.770306 | 2.363851 | 2.700744 | 0.002256 | 0.002300 | 0.002070 |
| vector.test | RUN | 0.834931 | 2.838909 | 3.278309 | 0.002345 | 0.002248 | 0.001962 |
| weighted_covariance.test | RUN | 1.118932 | 4.432865 | 4.827497 | 0.002146 | 0.002200 | 0.001730 |
| weighted_extended_p_square.test | RUN | 0.770040 | 2.616922 | 2.495099 | 0.018201 | 0.021621 | 0.016681 |
| weighted_kurtosis.test | RUN | 0.897651 | 2.605779 | 3.041431 | 0.003220 | 0.004162 | 0.002824 |
| weighted_mean.test | RUN | 0.744952 | 2.298692 | 2.670648 | 0.002106 | 0.002207 | 0.002050 |
| weighted_median.test | RUN | 0.993761 | 3.195981 | 3.401640 | 0.980870 | 1.059605 | 0.971018 |
| weighted_moment.test | RUN | 0.612585 | 1.708657 | 1.975627 | 0.002234 | 0.002156 | 0.001752 |
| weighted_p_square_cumul_dist.test | RUN | 0.765399 | 2.639481 | 2.436352 | 0.098058 | 0.143787 | 0.095950 |
| weighted_p_square_quantile.test | RUN | 0.717954 | 2.620220 | 2.225469 | 0.022854 | 0.026073 | 0.021748 |
| weighted_skewness.test | RUN | 0.756378 | 2.516573 | 2.613076 | 0.003138 | 0.004404 | 0.002606 |
| weighted_sum.test | RUN | 0.512239 | 1.447838 | 1.619925 | 0.002171 | 0.002390 | 0.001805 |
| weighted_sum_kahan.test | RUN | 0.555631 | 1.517363 | 1.658263 | 0.006727 | 0.010583 | 0.006266 |
| weighted_variance.test | RUN | 0.903265 | 2.868696 | 3.309681 | 0.002469 | 0.002553 | 0.002080 |
| valarray.test | RUN | 0.882791 | 2.729151 | 3.086063 | 0.002224 | 0.002014 | 0.001706 |
| tail_variate_means.test | RUN | 1.149830 | 4.416738 | 4.311841 | 0.001985 | 0.002191 | 0.001928 |
| pot_quantile.test | RUN | 1.383529 | 4.856331 | 5.123779 | 0.009073 | 0.010718 | 0.008045 |
| weighted_pot_quantile.test | RUN | 1.372942 | 4.772489 | 5.212382 | 0.016985 | 0.027529 | 0.022066 |
| weighted_tail_mean.test | RUN | 1.204833 | 3.740600 | 4.367139 | 0.019843 | 0.023646 | 0.019476 |
| weighted_tail_quantile.test | RUN | 1.181723 | 3.396371 | 3.948299 | 0.020588 | 0.017834 | 0.015258 |
| weighted_tail_variate_means.test | RUN | 1.313215 | 3.943564 | 4.433705 | 0.001510 | 0.001493 | 0.001344 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.177× | 1.185×, 1.168× | 1.011× |
| clang | 0.991× | 0.989×, 0.994× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001871s | 0.001729s | 0.001874s | byte equality observed |
| covariance.test | 1 | 0.001919s | 0.001897s | 0.001884s | byte equality observed |
| droppable.test | 1 | 0.001936s | 0.001900s | 0.001860s | byte equality observed |
| error_of.test | 1 | 0.001880s | 0.001875s | 0.001775s | byte equality observed |
| extended_p_square.test | 4 | 0.002856s | 0.002943s | 0.002762s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006115s | 0.006557s | 0.005803s | byte equality observed |
| external_accumulator.test | 8 | 0.001561s | 0.001566s | 0.001515s | byte equality observed |
| external_weights.test | 8 | 0.001511s | 0.001500s | 0.001471s | byte equality observed |
| kurtosis.test | 6 | 0.002302s | 0.003051s | 0.002327s | byte equality observed |
| max.test | 5 | 0.001593s | 0.001568s | 0.001529s | byte equality observed |
| mean.test | 7 | 0.001612s | 0.001541s | 0.001562s | byte equality observed |
| median.test | 1 | 0.098976s | 0.130566s | 0.098523s | byte equality observed |
| min.test | 9 | 0.001566s | 0.001503s | 0.001531s | byte equality observed |
| moment.test | 8 | 0.001564s | 0.001514s | 0.001538s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.624450s | 0.804618s | 0.611334s | byte equality observed |
| p_square_quantile.test | 1 | 0.021542s | 0.022571s | 0.020486s | byte equality observed |
| pot_quantile.test | 3 | 0.008346s | 0.009652s | 0.008086s | byte equality observed |
| reference.test | 5 | 0.001549s | 0.001534s | 0.001519s | byte equality observed |
| rolling_count.test | 10 | 0.001583s | 0.001521s | 0.001511s | byte equality observed |
| rolling_mean.test | 10 | 0.001655s | 0.001585s | 0.001595s | byte equality observed |
| rolling_moment.test | 10 | 0.001617s | 0.001576s | 0.001572s | byte equality observed |
| rolling_sum.test | 10 | 0.001589s | 0.001548s | 0.001536s | byte equality observed |
| rolling_variance.test | 7 | 0.001669s | 0.001626s | 0.001596s | byte equality observed |
| skewness.test | 5 | 0.002299s | 0.003050s | 0.002277s | byte equality observed |
| sum.test | 7 | 0.001579s | 0.001507s | 0.001519s | byte equality observed |
| sum_kahan.test | 2 | 0.010409s | 0.017516s | 0.010085s | byte equality observed |
| tail.test | 10 | 0.001536s | 0.001477s | 0.001522s | byte equality observed |
| tail_mean.test | 2 | 0.017626s | 0.017777s | 0.017996s | byte equality observed |
| tail_quantile.test | 1 | 0.020327s | 0.021840s | 0.019679s | byte equality observed |
| tail_variate_means.test | 10 | 0.001563s | 0.001513s | 0.001520s | byte equality observed |
| valarray.test | 10 | 0.001524s | 0.001500s | 0.001462s | byte equality observed |
| variance.test | 8 | 0.001594s | 0.001522s | 0.001526s | byte equality observed |
| vector.test | 10 | 0.001517s | 0.001499s | 0.001419s | byte equality observed |
| weighted_covariance.test | 8 | 0.001509s | 0.001468s | 0.001434s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.016982s | 0.019834s | 0.016128s | byte equality observed |
| weighted_kurtosis.test | 3 | 0.002347s | 0.003495s | 0.002301s | byte equality observed |
| weighted_mean.test | 10 | 0.001483s | 0.001455s | 0.001440s | byte equality observed |
| weighted_median.test | 1 | 0.852371s | 0.913782s | 0.855433s | byte equality observed |
| weighted_moment.test | 10 | 0.001482s | 0.001442s | 0.001418s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.100986s | 0.143649s | 0.100460s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021668s | 0.026310s | 0.021401s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021420s | 0.023144s | 0.020561s | byte equality observed |
| weighted_skewness.test | 6 | 0.002256s | 0.003475s | 0.002304s | byte equality observed |
| weighted_sum.test | 8 | 0.001450s | 0.001411s | 0.001389s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005722s | 0.009283s | 0.005640s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.018408s | 0.019162s | 0.018067s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.019225s | 0.021205s | 0.018621s | byte equality observed |
| weighted_tail_variate_means.test | 8 | 0.001511s | 0.001462s | 0.001432s | byte equality observed |
| weighted_variance.test | 10 | 0.001618s | 0.001775s | 0.001576s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
