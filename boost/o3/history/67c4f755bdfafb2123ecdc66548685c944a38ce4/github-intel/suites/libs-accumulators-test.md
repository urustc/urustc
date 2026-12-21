# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.578599 | 1.669386 | 1.856109 | 0.002411 | 0.002235 | 0.002051 |
| covariance.test | RUN | 1.162301 | 4.412721 | 4.925496 | 0.002640 | 0.002026 | 0.001995 |
| droppable.test | RUN | 0.715102 | 2.285651 | 2.502338 | 0.002244 | 0.002162 | 0.002164 |
| error_of.test | RUN | 0.795664 | 2.223996 | 2.741197 | 0.001968 | 0.002037 | 0.001848 |
| extended_p_square.test | RUN | 0.861960 | 2.889962 | 2.853515 | 0.003588 | 0.003727 | 0.003330 |
| extended_p_square_quantile.test | RUN | 1.093699 | 4.553512 | 4.128885 | 0.006988 | 0.007429 | 0.006738 |
| external_accumulator.test | RUN | 0.675390 | 2.127209 | 2.449661 | 0.002515 | 0.002287 | 0.001991 |
| external_weights.test | RUN | 0.620795 | 1.714410 | 2.018658 | 0.002118 | 0.002180 | 0.002085 |
| kurtosis.test | RUN | 0.940660 | 2.788493 | 3.289935 | 0.003326 | 0.004061 | 0.002868 |
| max.test | RUN | 0.577716 | 1.642585 | 1.849388 | 0.002438 | 0.002114 | 0.002091 |
| mean.test | RUN | 0.782857 | 2.373780 | 2.728297 | 0.002446 | 0.002237 | 0.002081 |
| median.test | RUN | 1.110326 | 4.718352 | 4.165259 | 0.115914 | 0.120272 | 0.103995 |
| min.test | RUN | 0.581933 | 1.688947 | 1.871421 | 0.002279 | 0.002112 | 0.002073 |
| moment.test | RUN | 0.663878 | 1.890369 | 2.243853 | 0.002410 | 0.002145 | 0.002103 |
| p_square_cumul_dist.test | RUN | 0.889199 | 3.331111 | 3.087133 | 0.796011 | 0.906327 | 0.718002 |
| p_square_quantile.test | RUN | 0.775163 | 2.924318 | 2.579918 | 0.022124 | 0.023982 | 0.020780 |
| reference.test | RUN | 0.645565 | 1.875489 | 2.134297 | 0.001934 | 0.002142 | 0.002024 |
| rolling_count.test | RUN | 0.671186 | 2.149754 | 2.231975 | 0.002030 | 0.001984 | 0.002355 |
| rolling_sum.test | RUN | 0.692576 | 2.140166 | 2.101364 | 0.002421 | 0.002047 | 0.002038 |
| rolling_mean.test | RUN | 0.958890 | 3.842143 | 3.744721 | 0.002414 | 0.002314 | 0.002162 |
| rolling_variance.test | RUN | 0.987115 | 4.521479 | 4.231927 | 0.002402 | 0.002372 | 0.002137 |
| rolling_moment.test | RUN | 0.836405 | 2.596540 | 2.804855 | 0.002339 | 0.002347 | 0.002124 |
| skewness.test | RUN | 0.884163 | 2.643752 | 3.135872 | 0.002740 | 0.003740 | 0.002909 |
| sum.test | RUN | 0.620919 | 1.810213 | 2.053589 | 0.002112 | 0.002375 | 0.002004 |
| sum_kahan.test | RUN | 0.658266 | 1.936169 | 2.182051 | 0.011172 | 0.018254 | 0.011306 |
| tail.test | RUN | 0.720452 | 2.690190 | 2.454092 | 0.002303 | 0.002249 | 0.001978 |
| tail_mean.test | RUN | 1.005214 | 3.126494 | 3.548443 | 0.019355 | 0.021348 | 0.018087 |
| tail_quantile.test | RUN | 0.834280 | 2.601565 | 2.773472 | 0.021886 | 0.024403 | 0.021016 |
| variance.test | RUN | 0.773732 | 2.290737 | 2.722070 | 0.002155 | 0.002371 | 0.002088 |
| vector.test | RUN | 0.870873 | 2.833839 | 3.290912 | 0.002058 | 0.002147 | 0.002075 |
| weighted_covariance.test | RUN | 1.161462 | 4.429962 | 4.950663 | 0.002104 | 0.002117 | 0.001995 |
| weighted_extended_p_square.test | RUN | 0.779809 | 2.613089 | 2.550744 | 0.017931 | 0.021092 | 0.017519 |
| weighted_kurtosis.test | RUN | 0.903260 | 2.526952 | 3.076110 | 0.002911 | 0.004221 | 0.002911 |
| weighted_mean.test | RUN | 0.758219 | 2.261297 | 2.700502 | 0.002066 | 0.002198 | 0.001997 |
| weighted_median.test | RUN | 0.995189 | 3.125765 | 3.455516 | 0.992509 | 1.041118 | 0.973141 |
| weighted_moment.test | RUN | 0.626980 | 1.680203 | 2.044931 | 0.002309 | 0.001987 | 0.002076 |
| weighted_p_square_cumul_dist.test | RUN | 0.780933 | 2.625760 | 2.486587 | 0.106175 | 0.117865 | 0.096655 |
| weighted_p_square_quantile.test | RUN | 0.728400 | 2.462649 | 2.266830 | 0.021465 | 0.026064 | 0.022253 |
| weighted_skewness.test | RUN | 0.850069 | 2.464014 | 2.700108 | 0.003210 | 0.004258 | 0.003063 |
| weighted_sum.test | RUN | 0.445308 | 1.437414 | 1.625501 | 0.001955 | 0.002202 | 0.002099 |
| weighted_sum_kahan.test | RUN | 0.568288 | 1.542443 | 1.736206 | 0.006723 | 0.010243 | 0.006567 |
| weighted_variance.test | RUN | 0.903504 | 2.819467 | 3.446583 | 0.002461 | 0.002259 | 0.002186 |
| valarray.test | RUN | 0.874995 | 2.697309 | 3.169113 | 0.002310 | 0.002056 | 0.002048 |
| tail_variate_means.test | RUN | 1.145798 | 4.310536 | 4.460128 | 0.002189 | 0.002218 | 0.002009 |
| pot_quantile.test | RUN | 1.371503 | 4.795216 | 5.243390 | 0.008993 | 0.010739 | 0.008544 |
| weighted_pot_quantile.test | RUN | 1.374945 | 4.457077 | 5.335123 | 0.022933 | 0.018688 | 0.021516 |
| weighted_tail_mean.test | RUN | 1.199657 | 3.702472 | 4.525664 | 0.019563 | 0.022244 | 0.015393 |
| weighted_tail_quantile.test | RUN | 1.178630 | 3.228143 | 3.949954 | 0.016204 | 0.018075 | 0.015395 |
| weighted_tail_variate_means.test | RUN | 1.305698 | 3.953159 | 4.646691 | 0.001596 | 0.001425 | 0.001415 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.128× | 1.128×, 1.127× | 1.003× |
| clang | 0.954× | 0.950×, 0.958× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001892s | 0.002072s | 0.001754s | byte equality observed |
| covariance.test | 1 | 0.001868s | 0.001917s | 0.001801s | byte equality observed |
| droppable.test | 1 | 0.001841s | 0.001765s | 0.001740s | byte equality observed |
| error_of.test | 1 | 0.001791s | 0.001710s | 0.001739s | byte equality observed |
| extended_p_square.test | 6 | 0.002932s | 0.002982s | 0.002736s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006317s | 0.006666s | 0.005795s | byte equality observed |
| external_accumulator.test | 7 | 0.001587s | 0.001546s | 0.001561s | byte equality observed |
| external_weights.test | 5 | 0.001524s | 0.001504s | 0.001479s | byte equality observed |
| kurtosis.test | 6 | 0.002304s | 0.003045s | 0.002317s | byte equality observed |
| max.test | 7 | 0.001574s | 0.001536s | 0.001552s | byte equality observed |
| mean.test | 5 | 0.001592s | 0.001573s | 0.001577s | byte equality observed |
| median.test | 1 | 0.110247s | 0.118904s | 0.096446s | byte equality observed |
| min.test | 7 | 0.001576s | 0.001542s | 0.001514s | byte equality observed |
| moment.test | 5 | 0.001547s | 0.001575s | 0.001557s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.672357s | 0.804391s | 0.618353s | byte equality observed |
| p_square_quantile.test | 1 | 0.022387s | 0.023707s | 0.020631s | byte equality observed |
| pot_quantile.test | 2 | 0.008206s | 0.009604s | 0.008150s | byte equality observed |
| reference.test | 9 | 0.001532s | 0.001528s | 0.001499s | byte equality observed |
| rolling_count.test | 10 | 0.001577s | 0.001538s | 0.001537s | byte equality observed |
| rolling_mean.test | 10 | 0.001636s | 0.001630s | 0.001589s | byte equality observed |
| rolling_moment.test | 10 | 0.001617s | 0.001572s | 0.001578s | byte equality observed |
| rolling_sum.test | 10 | 0.001570s | 0.001547s | 0.001529s | byte equality observed |
| rolling_variance.test | 10 | 0.001636s | 0.001623s | 0.001617s | byte equality observed |
| skewness.test | 6 | 0.002275s | 0.003098s | 0.002345s | byte equality observed |
| sum.test | 10 | 0.001536s | 0.001505s | 0.001525s | byte equality observed |
| sum_kahan.test | 2 | 0.010506s | 0.017493s | 0.010618s | byte equality observed |
| tail.test | 10 | 0.001537s | 0.001486s | 0.001505s | byte equality observed |
| tail_mean.test | 2 | 0.017973s | 0.017731s | 0.018819s | byte equality observed |
| tail_quantile.test | 1 | 0.020302s | 0.021976s | 0.021058s | byte equality observed |
| tail_variate_means.test | 9 | 0.001524s | 0.001525s | 0.001469s | byte equality observed |
| valarray.test | 10 | 0.001517s | 0.001472s | 0.001460s | byte equality observed |
| variance.test | 10 | 0.001579s | 0.001543s | 0.001555s | byte equality observed |
| vector.test | 10 | 0.001502s | 0.001502s | 0.001453s | byte equality observed |
| weighted_covariance.test | 10 | 0.001516s | 0.001471s | 0.001456s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017729s | 0.021066s | 0.016434s | byte equality observed |
| weighted_kurtosis.test | 5 | 0.002354s | 0.003572s | 0.002308s | byte equality observed |
| weighted_mean.test | 10 | 0.001477s | 0.001473s | 0.001436s | byte equality observed |
| weighted_median.test | 1 | 0.867986s | 0.922514s | 0.856195s | byte equality observed |
| weighted_moment.test | 8 | 0.001469s | 0.001444s | 0.001428s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.109655s | 0.131112s | 0.100908s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021729s | 0.026733s | 0.021493s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021091s | 0.023225s | 0.020635s | byte equality observed |
| weighted_skewness.test | 5 | 0.002242s | 0.003495s | 0.002315s | byte equality observed |
| weighted_sum.test | 9 | 0.001444s | 0.001420s | 0.001381s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.005750s | 0.009306s | 0.005660s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.017905s | 0.019619s | 0.018184s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.018511s | 0.022458s | 0.018871s | byte equality observed |
| weighted_tail_variate_means.test | 9 | 0.001483s | 0.001486s | 0.001457s | byte equality observed |
| weighted_variance.test | 8 | 0.001625s | 0.001754s | 0.001594s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
