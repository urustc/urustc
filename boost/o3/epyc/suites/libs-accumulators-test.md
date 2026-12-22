# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.691905 | 1.992594 | 2.322097 | 0.003336 | 0.003364 | 0.003252 |
| covariance.test | RUN | 1.425329 | 5.144966 | 6.176497 | 0.003474 | 0.003375 | 0.003338 |
| droppable.test | RUN | 0.909658 | 2.700412 | 3.186508 | 0.003437 | 0.003406 | 0.003503 |
| error_of.test | RUN | 0.935319 | 2.672138 | 3.472931 | 0.003031 | 0.003213 | 0.003176 |
| extended_p_square.test | RUN | 1.057273 | 3.393734 | 3.593724 | 0.004953 | 0.005228 | 0.004660 |
| extended_p_square_quantile.test | RUN | 1.340164 | 5.264102 | 5.033813 | 0.009006 | 0.009404 | 0.007985 |
| external_accumulator.test | RUN | 0.864524 | 2.542351 | 3.109234 | 0.003470 | 0.003423 | 0.003394 |
| external_weights.test | RUN | 0.772275 | 2.026286 | 2.480365 | 0.003152 | 0.003189 | 0.003131 |
| kurtosis.test | RUN | 1.176488 | 3.241223 | 4.116810 | 0.004256 | 0.005208 | 0.004390 |
| max.test | RUN | 0.729500 | 1.959370 | 2.356708 | 0.003155 | 0.003481 | 0.003290 |
| mean.test | RUN | 0.955577 | 2.765630 | 3.388323 | 0.003413 | 0.003261 | 0.003102 |
| median.test | RUN | 1.335139 | 5.431452 | 5.168905 | 0.126317 | 0.131831 | 0.112171 |
| min.test | RUN | 0.715635 | 1.993928 | 2.306520 | 0.003111 | 0.003487 | 0.003376 |
| moment.test | RUN | 0.839967 | 2.224784 | 2.816584 | 0.003076 | 0.003313 | 0.003029 |
| p_square_cumul_dist.test | RUN | 1.099190 | 3.825915 | 3.806066 | 0.901775 | 1.040665 | 0.812457 |
| p_square_quantile.test | RUN | 0.966363 | 3.312741 | 3.275426 | 0.026782 | 0.027066 | 0.024967 |
| reference.test | RUN | 0.820449 | 2.193158 | 2.742174 | 0.003300 | 0.003046 | 0.003272 |
| rolling_count.test | RUN | 0.847463 | 2.427673 | 2.590609 | 0.003134 | 0.003284 | 0.003018 |
| rolling_sum.test | RUN | 0.843494 | 2.414300 | 2.848517 | 0.003320 | 0.003038 | 0.003292 |
| rolling_mean.test | RUN | 1.186761 | 4.503759 | 4.676735 | 0.003377 | 0.003160 | 0.003421 |
| rolling_variance.test | RUN | 1.282333 | 5.193248 | 5.383205 | 0.003374 | 0.003399 | 0.003500 |
| rolling_moment.test | RUN | 1.051364 | 2.984920 | 3.493837 | 0.003570 | 0.003448 | 0.003721 |
| skewness.test | RUN | 1.122777 | 3.102297 | 3.943345 | 0.004490 | 0.004947 | 0.004320 |
| sum.test | RUN | 0.758983 | 2.130109 | 2.526596 | 0.003431 | 0.003488 | 0.003382 |
| sum_kahan.test | RUN | 0.842523 | 2.276596 | 2.747914 | 0.016921 | 0.027766 | 0.017024 |
| tail.test | RUN | 0.889967 | 3.118715 | 3.074823 | 0.003203 | 0.003459 | 0.003393 |
| tail_mean.test | RUN | 1.220026 | 3.612362 | 4.521566 | 0.021826 | 0.026301 | 0.022248 |
| tail_quantile.test | RUN | 1.028315 | 2.969586 | 3.454579 | 0.023849 | 0.032072 | 0.023917 |
| variance.test | RUN | 0.967550 | 2.735271 | 3.393023 | 0.002998 | 0.003404 | 0.003300 |
| vector.test | RUN | 1.040743 | 3.312080 | 4.113322 | 0.003152 | 0.003210 | 0.003166 |
| weighted_covariance.test | RUN | 1.429699 | 5.051109 | 6.250989 | 0.003137 | 0.003348 | 0.002993 |
| weighted_extended_p_square.test | RUN | 0.946468 | 3.099331 | 3.208763 | 0.022312 | 0.025206 | 0.020022 |
| weighted_kurtosis.test | RUN | 1.147143 | 3.175736 | 3.912042 | 0.004294 | 0.005402 | 0.004112 |
| weighted_mean.test | RUN | 0.929339 | 2.686832 | 3.429147 | 0.002562 | 0.003052 | 0.003037 |
| weighted_median.test | RUN | 1.241341 | 3.675856 | 4.453392 | 1.067435 | 1.190764 | 1.094379 |
| weighted_moment.test | RUN | 0.752521 | 1.991295 | 2.581324 | 0.003125 | 0.003179 | 0.003127 |
| weighted_p_square_cumul_dist.test | RUN | 0.934864 | 3.110550 | 2.926691 | 0.121163 | 0.187109 | 0.109968 |
| weighted_p_square_quantile.test | RUN | 0.914053 | 2.953523 | 2.908631 | 0.027033 | 0.034263 | 0.026125 |
| weighted_skewness.test | RUN | 0.970228 | 2.873576 | 3.766063 | 0.003778 | 0.005491 | 0.003879 |
| weighted_sum.test | RUN | 0.656372 | 1.728459 | 2.023293 | 0.002812 | 0.003110 | 0.003211 |
| weighted_sum_kahan.test | RUN | 0.690356 | 1.757426 | 2.160389 | 0.009690 | 0.015126 | 0.010169 |
| weighted_variance.test | RUN | 1.200191 | 3.360871 | 4.354637 | 0.003353 | 0.003564 | 0.003303 |
| valarray.test | RUN | 1.097907 | 3.128324 | 4.085860 | 0.003034 | 0.003221 | 0.002827 |
| tail_variate_means.test | RUN | 1.368496 | 5.018497 | 5.591219 | 0.003042 | 0.003260 | 0.003154 |
| pot_quantile.test | RUN | 1.655205 | 5.576214 | 6.674368 | 0.011354 | 0.012958 | 0.010842 |
| weighted_pot_quantile.test | RUN | 1.710589 | 5.502432 | 6.762165 | 0.019913 | 0.031031 | 0.025114 |
| weighted_tail_mean.test | RUN | 1.507841 | 4.336831 | 5.723044 | 0.020778 | 0.028366 | 0.022458 |
| weighted_tail_quantile.test | RUN | 1.505969 | 4.096193 | 4.923150 | 0.018693 | 0.022731 | 0.019545 |
| weighted_tail_variate_means.test | RUN | 1.697439 | 4.811044 | 5.789166 | 0.002308 | 0.002347 | 0.002180 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.176× | 1.173×, 1.179× | 1.002× |
| clang | 0.974× | 0.975×, 0.974× | 1.018× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002574s | 0.002583s | 0.002621s | byte equality observed |
| covariance.test | 1 | 0.002654s | 0.002593s | 0.002580s | byte equality observed |
| droppable.test | 1 | 0.002664s | 0.002610s | 0.002645s | byte equality observed |
| error_of.test | 1 | 0.002497s | 0.002488s | 0.002447s | byte equality observed |
| extended_p_square.test | 4 | 0.003650s | 0.003787s | 0.003429s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.007418s | 0.008049s | 0.006740s | byte equality observed |
| external_accumulator.test | 5 | 0.002207s | 0.002151s | 0.002166s | byte equality observed |
| external_weights.test | 8 | 0.002055s | 0.001986s | 0.002007s | byte equality observed |
| kurtosis.test | 5 | 0.003158s | 0.003787s | 0.003155s | byte equality observed |
| max.test | 7 | 0.002142s | 0.002093s | 0.002095s | byte equality observed |
| mean.test | 6 | 0.002177s | 0.002131s | 0.002139s | byte equality observed |
| median.test | 1 | 0.123979s | 0.134576s | 0.115732s | byte equality observed |
| min.test | 8 | 0.002145s | 0.002060s | 0.002104s | byte equality observed |
| moment.test | 7 | 0.002159s | 0.002083s | 0.002078s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.809805s | 0.998912s | 0.772166s | byte equality observed |
| p_square_quantile.test | 1 | 0.027460s | 0.026835s | 0.023667s | byte equality observed |
| pot_quantile.test | 2 | 0.010124s | 0.011420s | 0.009724s | byte equality observed |
| reference.test | 8 | 0.002196s | 0.002129s | 0.002157s | byte equality observed |
| rolling_count.test | 9 | 0.002166s | 0.002068s | 0.002132s | byte equality observed |
| rolling_mean.test | 8 | 0.002248s | 0.002204s | 0.002232s | byte equality observed |
| rolling_moment.test | 8 | 0.002274s | 0.002191s | 0.002233s | byte equality observed |
| rolling_sum.test | 7 | 0.002178s | 0.002111s | 0.002096s | byte equality observed |
| rolling_variance.test | 5 | 0.002280s | 0.002196s | 0.002218s | byte equality observed |
| skewness.test | 4 | 0.003072s | 0.003799s | 0.003203s | byte equality observed |
| sum.test | 8 | 0.002135s | 0.002051s | 0.002077s | byte equality observed |
| sum_kahan.test | 1 | 0.015708s | 0.026572s | 0.015675s | byte equality observed |
| tail.test | 7 | 0.002116s | 0.002053s | 0.002090s | byte equality observed |
| tail_mean.test | 1 | 0.019727s | 0.023178s | 0.020360s | byte equality observed |
| tail_quantile.test | 1 | 0.022622s | 0.027005s | 0.021905s | byte equality observed |
| tail_variate_means.test | 7 | 0.002105s | 0.001966s | 0.002053s | byte equality observed |
| valarray.test | 8 | 0.002045s | 0.001983s | 0.001976s | byte equality observed |
| variance.test | 8 | 0.002173s | 0.002071s | 0.002113s | byte equality observed |
| vector.test | 9 | 0.002042s | 0.001966s | 0.001967s | byte equality observed |
| weighted_covariance.test | 9 | 0.002045s | 0.001984s | 0.001982s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.020618s | 0.023569s | 0.020023s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.003224s | 0.004261s | 0.002975s | byte equality observed |
| weighted_mean.test | 8 | 0.002017s | 0.001936s | 0.001971s | byte equality observed |
| weighted_median.test | 1 | 0.985087s | 1.114272s | 1.010722s | byte equality observed |
| weighted_moment.test | 9 | 0.001997s | 0.001899s | 0.001925s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.133355s | 0.174104s | 0.113400s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.026841s | 0.033991s | 0.025714s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.024835s | 0.027512s | 0.023913s | byte equality observed |
| weighted_skewness.test | 5 | 0.003158s | 0.004292s | 0.003123s | byte equality observed |
| weighted_sum.test | 9 | 0.002000s | 0.001930s | 0.001937s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.008790s | 0.013925s | 0.008774s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.019958s | 0.022526s | 0.020126s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.021600s | 0.025532s | 0.021860s | byte equality observed |
| weighted_tail_variate_means.test | 6 | 0.002065s | 0.001946s | 0.002037s | byte equality observed |
| weighted_variance.test | 5 | 0.002221s | 0.002303s | 0.002140s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
