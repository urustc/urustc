# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.965239 | 2.775091 | 3.548766 | 0.004400 | 0.004257 | 0.004230 |
| covariance.test | RUN | 1.848929 | 6.689731 | 9.143590 | 0.003921 | 0.003821 | 0.004047 |
| droppable.test | RUN | 1.192236 | 3.725168 | 4.735761 | 0.004470 | 0.004437 | 0.004307 |
| error_of.test | RUN | 1.308105 | 3.595637 | 5.155857 | 0.003624 | 0.003611 | 0.003947 |
| extended_p_square.test | RUN | 1.407103 | 4.617324 | 5.374643 | 0.005731 | 0.005908 | 0.006104 |
| extended_p_square_quantile.test | RUN | 1.791241 | 6.978886 | 7.487900 | 0.011058 | 0.011914 | 0.010625 |
| external_accumulator.test | RUN | 1.176591 | 3.416618 | 4.583310 | 0.004053 | 0.003728 | 0.004756 |
| external_weights.test | RUN | 1.037358 | 2.782382 | 3.715275 | 0.003604 | 0.003564 | 0.004012 |
| kurtosis.test | RUN | 1.613231 | 4.326372 | 6.166480 | 0.005256 | 0.006448 | 0.005548 |
| max.test | RUN | 1.023089 | 2.733497 | 3.501793 | 0.003684 | 0.004313 | 0.004118 |
| mean.test | RUN | 1.291869 | 3.690820 | 5.074187 | 0.004358 | 0.004317 | 0.003736 |
| median.test | RUN | 1.789882 | 7.211510 | 7.495410 | 0.147634 | 0.163667 | 0.148006 |
| min.test | RUN | 0.968432 | 2.619683 | 3.454871 | 0.003775 | 0.003823 | 0.004001 |
| moment.test | RUN | 1.103750 | 3.077318 | 4.100678 | 0.003871 | 0.003823 | 0.003920 |
| p_square_cumul_dist.test | RUN | 1.445173 | 5.200555 | 5.819520 | 1.049678 | 1.283656 | 1.067634 |
| p_square_quantile.test | RUN | 1.245817 | 4.596140 | 4.889731 | 0.035344 | 0.039442 | 0.032654 |
| reference.test | RUN | 1.165243 | 3.065430 | 4.180555 | 0.003952 | 0.003966 | 0.004165 |
| rolling_count.test | RUN | 1.177830 | 3.125507 | 4.238058 | 0.003584 | 0.004270 | 0.004258 |
| rolling_sum.test | RUN | 1.144349 | 3.340236 | 4.032941 | 0.004242 | 0.004196 | 0.003900 |
| rolling_mean.test | RUN | 1.633331 | 6.060888 | 6.855781 | 0.004148 | 0.003801 | 0.004352 |
| rolling_variance.test | RUN | 1.800696 | 6.869176 | 7.875587 | 0.004146 | 0.004061 | 0.004000 |
| rolling_moment.test | RUN | 1.379408 | 4.163111 | 5.136289 | 0.004222 | 0.004236 | 0.004341 |
| skewness.test | RUN | 1.498828 | 4.225297 | 5.983491 | 0.005738 | 0.006600 | 0.005616 |
| sum.test | RUN | 1.004830 | 2.885637 | 3.743275 | 0.004087 | 0.004241 | 0.004384 |
| sum_kahan.test | RUN | 1.147018 | 3.089239 | 4.082181 | 0.019729 | 0.031118 | 0.019877 |
| tail.test | RUN | 1.160318 | 4.380955 | 4.617234 | 0.004008 | 0.004236 | 0.003961 |
| tail_mean.test | RUN | 1.692757 | 5.035890 | 6.594210 | 0.025202 | 0.037978 | 0.029266 |
| tail_quantile.test | RUN | 1.344952 | 4.128391 | 5.271777 | 0.029739 | 0.038598 | 0.029834 |
| variance.test | RUN | 1.337396 | 3.660323 | 5.148288 | 0.003869 | 0.004486 | 0.004405 |
| vector.test | RUN | 1.368456 | 4.469803 | 5.906947 | 0.003856 | 0.004658 | 0.004109 |
| weighted_covariance.test | RUN | 1.819222 | 6.645206 | 9.230568 | 0.003656 | 0.004040 | 0.003748 |
| weighted_extended_p_square.test | RUN | 1.287141 | 4.086458 | 4.815168 | 0.029821 | 0.032444 | 0.027052 |
| weighted_kurtosis.test | RUN | 1.492778 | 4.148200 | 5.898415 | 0.005386 | 0.006435 | 0.005427 |
| weighted_mean.test | RUN | 1.259917 | 3.605269 | 5.069465 | 0.003509 | 0.003823 | 0.004077 |
| weighted_median.test | RUN | 1.664360 | 4.903929 | 6.535590 | 1.281879 | 1.380486 | 1.287330 |
| weighted_moment.test | RUN | 1.059327 | 2.653435 | 3.921802 | 0.003495 | 0.003913 | 0.003738 |
| weighted_p_square_cumul_dist.test | RUN | 1.270509 | 4.229741 | 4.608102 | 0.138386 | 0.165688 | 0.138722 |
| weighted_p_square_quantile.test | RUN | 1.230174 | 4.116568 | 4.155506 | 0.036281 | 0.040857 | 0.035760 |
| weighted_skewness.test | RUN | 1.424505 | 3.775985 | 5.474700 | 0.005130 | 0.006343 | 0.005016 |
| weighted_sum.test | RUN | 0.771308 | 2.304893 | 3.049025 | 0.003317 | 0.003392 | 0.004015 |
| weighted_sum_kahan.test | RUN | 0.960553 | 2.418659 | 3.300150 | 0.011292 | 0.017272 | 0.011346 |
| weighted_variance.test | RUN | 1.592086 | 4.522077 | 6.249786 | 0.004404 | 0.004316 | 0.004228 |
| valarray.test | RUN | 1.447743 | 4.282011 | 6.021266 | 0.004042 | 0.004164 | 0.003651 |
| tail_variate_means.test | RUN | 1.875042 | 6.501414 | 8.110096 | 0.003728 | 0.003929 | 0.003735 |
| pot_quantile.test | RUN | 2.247119 | 7.392902 | 9.970682 | 0.014460 | 0.014219 | 0.013770 |
| weighted_pot_quantile.test | RUN | 2.342509 | 7.272525 | 10.008266 | 0.034083 | 0.042649 | 0.034467 |
| weighted_tail_mean.test | RUN | 1.924679 | 5.779850 | 8.334767 | 0.028231 | 0.037550 | 0.021841 |
| weighted_tail_quantile.test | RUN | 1.974925 | 5.201393 | 7.371285 | 0.022734 | 0.030772 | 0.022942 |
| weighted_tail_variate_means.test | RUN | 2.192602 | 5.829694 | 8.177886 | 0.002651 | 0.002745 | 0.002628 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.185× | 1.186×, 1.185× | 1.005× |
| clang | 0.997× | 0.996×, 0.999× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.003005s | 0.002980s | 0.003036s | byte equality observed |
| covariance.test | 1 | 0.003055s | 0.003053s | 0.003050s | byte equality observed |
| droppable.test | 1 | 0.003084s | 0.003002s | 0.002956s | byte equality observed |
| error_of.test | 5 | 0.002665s | 0.002588s | 0.002553s | byte equality observed |
| extended_p_square.test | 4 | 0.004592s | 0.004662s | 0.004321s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.009417s | 0.010381s | 0.009423s | byte equality observed |
| external_accumulator.test | 5 | 0.002791s | 0.002727s | 0.002739s | byte equality observed |
| external_weights.test | 4 | 0.002645s | 0.002518s | 0.002501s | byte equality observed |
| kurtosis.test | 4 | 0.004062s | 0.004773s | 0.004084s | byte equality observed |
| max.test | 5 | 0.002792s | 0.002667s | 0.002713s | byte equality observed |
| mean.test | 6 | 0.002741s | 0.002656s | 0.002665s | byte equality observed |
| median.test | 1 | 0.142440s | 0.165902s | 0.141885s | byte equality observed |
| min.test | 6 | 0.002666s | 0.002588s | 0.002570s | byte equality observed |
| moment.test | 6 | 0.002658s | 0.002553s | 0.002608s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.904330s | 1.175061s | 0.904981s | byte equality observed |
| p_square_quantile.test | 1 | 0.034510s | 0.034899s | 0.030820s | byte equality observed |
| pot_quantile.test | 2 | 0.012353s | 0.013604s | 0.011931s | byte equality observed |
| reference.test | 7 | 0.002702s | 0.002610s | 0.002576s | byte equality observed |
| rolling_count.test | 7 | 0.002744s | 0.002564s | 0.002541s | byte equality observed |
| rolling_mean.test | 7 | 0.002827s | 0.002687s | 0.002624s | byte equality observed |
| rolling_moment.test | 7 | 0.002900s | 0.002645s | 0.002659s | byte equality observed |
| rolling_sum.test | 7 | 0.002710s | 0.002547s | 0.002586s | byte equality observed |
| rolling_variance.test | 7 | 0.002893s | 0.002672s | 0.002752s | byte equality observed |
| skewness.test | 4 | 0.004009s | 0.004702s | 0.003971s | byte equality observed |
| sum.test | 4 | 0.002614s | 0.002597s | 0.002467s | byte equality observed |
| sum_kahan.test | 1 | 0.018194s | 0.029764s | 0.018307s | byte equality observed |
| tail.test | 7 | 0.002660s | 0.002492s | 0.002531s | byte equality observed |
| tail_mean.test | 1 | 0.023876s | 0.028309s | 0.025778s | byte equality observed |
| tail_quantile.test | 1 | 0.027415s | 0.036113s | 0.029062s | byte equality observed |
| tail_variate_means.test | 7 | 0.002560s | 0.002452s | 0.002531s | byte equality observed |
| valarray.test | 7 | 0.002550s | 0.002435s | 0.002438s | byte equality observed |
| variance.test | 7 | 0.002700s | 0.002598s | 0.002629s | byte equality observed |
| vector.test | 7 | 0.002523s | 0.002481s | 0.002430s | byte equality observed |
| weighted_covariance.test | 7 | 0.002575s | 0.002543s | 0.002439s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.026978s | 0.030684s | 0.024800s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.004040s | 0.005145s | 0.003897s | byte equality observed |
| weighted_mean.test | 6 | 0.002512s | 0.002385s | 0.002404s | byte equality observed |
| weighted_median.test | 1 | 1.139534s | 1.257224s | 1.141386s | byte equality observed |
| weighted_moment.test | 7 | 0.002430s | 0.002351s | 0.002373s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.140764s | 0.192053s | 0.141616s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.033991s | 0.039181s | 0.032831s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.030448s | 0.032221s | 0.029044s | byte equality observed |
| weighted_skewness.test | 4 | 0.003944s | 0.005066s | 0.003785s | byte equality observed |
| weighted_sum.test | 8 | 0.002442s | 0.002356s | 0.002334s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.010160s | 0.015803s | 0.010009s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.023891s | 0.027427s | 0.024085s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.026409s | 0.031842s | 0.026121s | byte equality observed |
| weighted_tail_variate_means.test | 7 | 0.002502s | 0.002402s | 0.002392s | byte equality observed |
| weighted_variance.test | 7 | 0.002705s | 0.002805s | 0.002640s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
