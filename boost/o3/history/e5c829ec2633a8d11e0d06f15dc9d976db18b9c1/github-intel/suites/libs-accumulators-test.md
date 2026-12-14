# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.563593 | 1.692715 | 1.885280 | 0.002400 | 0.002150 | 0.002052 |
| covariance.test | RUN | 1.122619 | 4.477001 | 4.883247 | 0.002572 | 0.002156 | 0.002288 |
| droppable.test | RUN | 0.712925 | 2.305481 | 2.518728 | 0.002114 | 0.002210 | 0.002012 |
| error_of.test | RUN | 0.783493 | 2.199276 | 2.740463 | 0.002378 | 0.002116 | 0.002016 |
| extended_p_square.test | RUN | 0.815031 | 2.889198 | 2.870090 | 0.003561 | 0.003764 | 0.003495 |
| extended_p_square_quantile.test | RUN | 1.061670 | 4.553804 | 4.049544 | 0.007046 | 0.007508 | 0.006829 |
| external_accumulator.test | RUN | 0.695597 | 2.167112 | 2.506362 | 0.002180 | 0.001969 | 0.002104 |
| external_weights.test | RUN | 0.595165 | 1.697886 | 2.028601 | 0.002097 | 0.002043 | 0.002142 |
| kurtosis.test | RUN | 0.898097 | 2.760770 | 3.305815 | 0.002809 | 0.003756 | 0.002878 |
| max.test | RUN | 0.569042 | 1.686882 | 1.850616 | 0.002315 | 0.002244 | 0.002260 |
| mean.test | RUN | 0.758386 | 2.374202 | 2.737397 | 0.002132 | 0.002227 | 0.001982 |
| median.test | RUN | 1.050615 | 4.647346 | 4.163809 | 0.102514 | 0.119612 | 0.098023 |
| min.test | RUN | 0.567327 | 1.628002 | 1.872387 | 0.002243 | 0.002192 | 0.001984 |
| moment.test | RUN | 0.663367 | 1.904484 | 2.252394 | 0.002066 | 0.002222 | 0.002157 |
| p_square_cumul_dist.test | RUN | 0.853008 | 3.323998 | 3.118455 | 0.727925 | 0.906617 | 0.715985 |
| p_square_quantile.test | RUN | 0.765123 | 2.903927 | 2.714710 | 0.021787 | 0.023669 | 0.021719 |
| reference.test | RUN | 0.632221 | 1.821674 | 2.252132 | 0.002112 | 0.002177 | 0.002025 |
| rolling_count.test | RUN | 0.675806 | 2.121023 | 2.216572 | 0.001917 | 0.001987 | 0.002190 |
| rolling_sum.test | RUN | 0.633016 | 2.160728 | 2.331052 | 0.002158 | 0.002093 | 0.002090 |
| rolling_mean.test | RUN | 0.991883 | 3.897299 | 3.812649 | 0.002277 | 0.002268 | 0.002256 |
| rolling_variance.test | RUN | 1.122299 | 4.516547 | 4.370753 | 0.002271 | 0.002254 | 0.002576 |
| rolling_moment.test | RUN | 0.800233 | 2.584569 | 2.812229 | 0.002286 | 0.002206 | 0.002396 |
| skewness.test | RUN | 0.873571 | 2.661794 | 3.312455 | 0.003037 | 0.003822 | 0.002983 |
| sum.test | RUN | 0.610671 | 1.847254 | 2.068749 | 0.002496 | 0.002234 | 0.002133 |
| sum_kahan.test | RUN | 0.651270 | 1.926818 | 2.222898 | 0.011506 | 0.019184 | 0.011414 |
| tail.test | RUN | 0.641872 | 2.724687 | 2.543991 | 0.002150 | 0.002352 | 0.002273 |
| tail_mean.test | RUN | 1.015059 | 3.117261 | 3.643254 | 0.018430 | 0.021605 | 0.018957 |
| tail_quantile.test | RUN | 0.821633 | 2.562597 | 2.802313 | 0.020332 | 0.026348 | 0.020806 |
| variance.test | RUN | 0.768003 | 2.321278 | 2.730286 | 0.002147 | 0.002306 | 0.002249 |
| vector.test | RUN | 0.820687 | 2.835404 | 3.384906 | 0.002046 | 0.002161 | 0.002227 |
| weighted_covariance.test | RUN | 1.115405 | 4.356980 | 4.972016 | 0.002106 | 0.002393 | 0.002073 |
| weighted_extended_p_square.test | RUN | 0.770422 | 2.582719 | 2.637188 | 0.017874 | 0.021420 | 0.017496 |
| weighted_kurtosis.test | RUN | 0.889856 | 2.547903 | 3.091383 | 0.003067 | 0.004547 | 0.003084 |
| weighted_mean.test | RUN | 0.746854 | 2.327739 | 2.732024 | 0.002202 | 0.002181 | 0.002182 |
| weighted_median.test | RUN | 0.993658 | 3.218861 | 3.567268 | 0.974326 | 1.041650 | 0.974903 |
| weighted_moment.test | RUN | 0.620636 | 1.700578 | 2.034970 | 0.002174 | 0.002230 | 0.001968 |
| weighted_p_square_cumul_dist.test | RUN | 0.766082 | 2.656370 | 2.442467 | 0.097971 | 0.119715 | 0.096322 |
| weighted_p_square_quantile.test | RUN | 0.716681 | 2.515141 | 2.259144 | 0.021912 | 0.026331 | 0.022232 |
| weighted_skewness.test | RUN | 0.755914 | 2.436055 | 2.906337 | 0.002623 | 0.004322 | 0.003105 |
| weighted_sum.test | RUN | 0.517592 | 1.425001 | 1.610640 | 0.002177 | 0.002223 | 0.002039 |
| weighted_sum_kahan.test | RUN | 0.554938 | 1.494709 | 1.753804 | 0.006538 | 0.010585 | 0.006645 |
| weighted_variance.test | RUN | 0.939760 | 2.785851 | 3.512244 | 0.002195 | 0.002444 | 0.002375 |
| valarray.test | RUN | 0.821760 | 2.714464 | 3.210567 | 0.002238 | 0.002049 | 0.001965 |
| tail_variate_means.test | RUN | 1.138800 | 4.408328 | 4.570389 | 0.002114 | 0.002263 | 0.002276 |
| pot_quantile.test | RUN | 1.327053 | 4.827573 | 5.339434 | 0.008907 | 0.010272 | 0.008888 |
| weighted_pot_quantile.test | RUN | 1.333259 | 4.773151 | 5.424289 | 0.022835 | 0.026093 | 0.021651 |
| weighted_tail_mean.test | RUN | 1.169534 | 3.737705 | 4.512737 | 0.019891 | 0.021609 | 0.015703 |
| weighted_tail_quantile.test | RUN | 1.151469 | 3.383805 | 4.079459 | 0.015880 | 0.017992 | 0.017144 |
| weighted_tail_variate_means.test | RUN | 1.246641 | 3.923236 | 4.730113 | 0.001472 | 0.001466 | 0.001451 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.176× | 1.186×, 1.166× | 0.989× |
| clang | 0.986× | 0.989×, 0.982× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001883s | 0.001770s | 0.001972s | byte equality observed |
| covariance.test | 1 | 0.001965s | 0.001903s | 0.001830s | byte equality observed |
| droppable.test | 1 | 0.001996s | 0.001746s | 0.001818s | byte equality observed |
| error_of.test | 1 | 0.001840s | 0.001750s | 0.001808s | byte equality observed |
| extended_p_square.test | 5 | 0.002867s | 0.002929s | 0.002787s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006078s | 0.006407s | 0.005924s | byte equality observed |
| external_accumulator.test | 8 | 0.001591s | 0.001575s | 0.001545s | byte equality observed |
| external_weights.test | 8 | 0.001541s | 0.001499s | 0.001465s | byte equality observed |
| kurtosis.test | 4 | 0.002355s | 0.003105s | 0.002296s | byte equality observed |
| max.test | 6 | 0.001620s | 0.001568s | 0.001545s | byte equality observed |
| mean.test | 7 | 0.001643s | 0.001600s | 0.001590s | byte equality observed |
| median.test | 1 | 0.099735s | 0.122316s | 0.098729s | byte equality observed |
| min.test | 9 | 0.001586s | 0.001536s | 0.001531s | byte equality observed |
| moment.test | 9 | 0.001561s | 0.001519s | 0.001502s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.643521s | 0.814114s | 0.625533s | byte equality observed |
| p_square_quantile.test | 1 | 0.021719s | 0.023856s | 0.020660s | byte equality observed |
| pot_quantile.test | 2 | 0.008399s | 0.009607s | 0.008209s | byte equality observed |
| reference.test | 9 | 0.001570s | 0.001529s | 0.001511s | byte equality observed |
| rolling_count.test | 10 | 0.001593s | 0.001537s | 0.001530s | byte equality observed |
| rolling_mean.test | 10 | 0.001669s | 0.001601s | 0.001600s | byte equality observed |
| rolling_moment.test | 10 | 0.001635s | 0.001609s | 0.001584s | byte equality observed |
| rolling_sum.test | 9 | 0.001604s | 0.001537s | 0.001551s | byte equality observed |
| rolling_variance.test | 10 | 0.001665s | 0.001622s | 0.001606s | byte equality observed |
| skewness.test | 6 | 0.002233s | 0.003117s | 0.002361s | byte equality observed |
| sum.test | 9 | 0.001567s | 0.001531s | 0.001514s | byte equality observed |
| sum_kahan.test | 2 | 0.010251s | 0.017546s | 0.010462s | byte equality observed |
| tail.test | 10 | 0.001542s | 0.001499s | 0.001506s | byte equality observed |
| tail_mean.test | 2 | 0.017698s | 0.018014s | 0.018431s | byte equality observed |
| tail_quantile.test | 1 | 0.020353s | 0.022416s | 0.020520s | byte equality observed |
| tail_variate_means.test | 10 | 0.001581s | 0.001493s | 0.001487s | byte equality observed |
| valarray.test | 10 | 0.001539s | 0.001506s | 0.001486s | byte equality observed |
| variance.test | 10 | 0.001599s | 0.001562s | 0.001524s | byte equality observed |
| vector.test | 10 | 0.001491s | 0.001490s | 0.001478s | byte equality observed |
| weighted_covariance.test | 10 | 0.001504s | 0.001502s | 0.001449s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017344s | 0.019975s | 0.015393s | byte equality observed |
| weighted_kurtosis.test | 6 | 0.002307s | 0.003593s | 0.002406s | byte equality observed |
| weighted_mean.test | 8 | 0.001501s | 0.001458s | 0.001443s | byte equality observed |
| weighted_median.test | 1 | 0.860251s | 0.939294s | 0.863126s | byte equality observed |
| weighted_moment.test | 10 | 0.001478s | 0.001425s | 0.001409s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.100177s | 0.132850s | 0.101459s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021715s | 0.026815s | 0.021747s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021767s | 0.023233s | 0.020833s | byte equality observed |
| weighted_skewness.test | 6 | 0.002287s | 0.003487s | 0.002340s | byte equality observed |
| weighted_sum.test | 10 | 0.001454s | 0.001413s | 0.001410s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005875s | 0.009426s | 0.005709s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.018612s | 0.019501s | 0.018424s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.020419s | 0.022462s | 0.018909s | byte equality observed |
| weighted_tail_variate_means.test | 10 | 0.001509s | 0.001495s | 0.001450s | byte equality observed |
| weighted_variance.test | 10 | 0.001613s | 0.001754s | 0.001621s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
