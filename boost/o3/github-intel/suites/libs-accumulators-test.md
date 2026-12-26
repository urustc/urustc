# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.565760 | 1.763949 | 1.916550 | 0.002449 | 0.002315 | 0.002251 |
| covariance.test | RUN | 1.115992 | 4.645953 | 4.969464 | 0.002142 | 0.002443 | 0.002362 |
| droppable.test | RUN | 0.715996 | 2.394414 | 2.708065 | 0.002074 | 0.002260 | 0.002194 |
| error_of.test | RUN | 0.764024 | 2.337514 | 2.830536 | 0.001880 | 0.002143 | 0.002203 |
| extended_p_square.test | RUN | 0.822285 | 3.010385 | 2.923040 | 0.003763 | 0.003985 | 0.003466 |
| extended_p_square_quantile.test | RUN | 1.059206 | 4.747405 | 4.273904 | 0.006882 | 0.007919 | 0.006415 |
| external_accumulator.test | RUN | 0.680452 | 2.282074 | 2.533981 | 0.002396 | 0.002472 | 0.002003 |
| external_weights.test | RUN | 0.604769 | 1.708046 | 2.067089 | 0.002013 | 0.002283 | 0.001876 |
| kurtosis.test | RUN | 0.910982 | 2.913795 | 3.412787 | 0.002969 | 0.003812 | 0.003041 |
| max.test | RUN | 0.563198 | 1.738206 | 1.882155 | 0.002179 | 0.002256 | 0.002162 |
| mean.test | RUN | 0.742742 | 2.436242 | 2.864554 | 0.002129 | 0.002561 | 0.002120 |
| median.test | RUN | 1.052121 | 4.966316 | 4.369540 | 0.115257 | 0.118790 | 0.107577 |
| min.test | RUN | 0.576597 | 1.727667 | 1.945060 | 0.002029 | 0.002307 | 0.002076 |
| moment.test | RUN | 0.662546 | 1.985845 | 2.263303 | 0.002144 | 0.002433 | 0.002144 |
| p_square_cumul_dist.test | RUN | 0.876825 | 3.470857 | 3.272949 | 0.808188 | 0.905869 | 0.721531 |
| p_square_quantile.test | RUN | 0.760718 | 3.055250 | 2.691210 | 0.021906 | 0.024218 | 0.021964 |
| reference.test | RUN | 0.642393 | 1.924987 | 2.303812 | 0.002165 | 0.002208 | 0.002100 |
| rolling_count.test | RUN | 0.656152 | 2.200731 | 2.357755 | 0.002047 | 0.002455 | 0.002324 |
| rolling_sum.test | RUN | 0.675771 | 2.100610 | 2.214952 | 0.002391 | 0.002472 | 0.002258 |
| rolling_mean.test | RUN | 0.869933 | 4.021168 | 3.860062 | 0.002417 | 0.002707 | 0.002419 |
| rolling_variance.test | RUN | 1.018230 | 4.665783 | 4.361819 | 0.002257 | 0.002400 | 0.002355 |
| rolling_moment.test | RUN | 0.821113 | 2.670827 | 2.933448 | 0.002389 | 0.002366 | 0.002483 |
| skewness.test | RUN | 0.861037 | 2.756597 | 3.185157 | 0.002833 | 0.004064 | 0.002863 |
| sum.test | RUN | 0.621200 | 1.910015 | 2.109339 | 0.002520 | 0.002379 | 0.002156 |
| sum_kahan.test | RUN | 0.659125 | 2.013597 | 2.191769 | 0.011007 | 0.018811 | 0.011442 |
| tail.test | RUN | 0.717642 | 2.829157 | 2.513599 | 0.002118 | 0.002383 | 0.002147 |
| tail_mean.test | RUN | 0.989394 | 3.278773 | 3.666961 | 0.019564 | 0.021703 | 0.019177 |
| tail_quantile.test | RUN | 0.803734 | 2.659529 | 2.870246 | 0.020561 | 0.025202 | 0.020949 |
| variance.test | RUN | 0.759776 | 2.428521 | 2.848059 | 0.002333 | 0.002294 | 0.002325 |
| vector.test | RUN | 0.855989 | 2.973575 | 3.388494 | 0.002208 | 0.002442 | 0.002161 |
| weighted_covariance.test | RUN | 1.128988 | 4.625596 | 5.094478 | 0.002000 | 0.002340 | 0.002262 |
| weighted_extended_p_square.test | RUN | 0.775195 | 2.652579 | 2.647517 | 0.019892 | 0.021626 | 0.017570 |
| weighted_kurtosis.test | RUN | 0.884300 | 2.608567 | 3.211382 | 0.002992 | 0.004586 | 0.003318 |
| weighted_mean.test | RUN | 0.750307 | 2.379819 | 2.794953 | 0.002230 | 0.002058 | 0.002067 |
| weighted_median.test | RUN | 0.975056 | 3.252468 | 3.683234 | 1.001472 | 1.057939 | 0.986452 |
| weighted_moment.test | RUN | 0.603466 | 1.761988 | 2.126661 | 0.002269 | 0.002265 | 0.002147 |
| weighted_p_square_cumul_dist.test | RUN | 0.765711 | 2.565255 | 2.579937 | 0.109564 | 0.135259 | 0.098604 |
| weighted_p_square_quantile.test | RUN | 0.714662 | 2.680439 | 2.212543 | 0.021826 | 0.027452 | 0.022028 |
| weighted_skewness.test | RUN | 0.837606 | 2.572632 | 3.102963 | 0.002578 | 0.004304 | 0.002869 |
| weighted_sum.test | RUN | 0.443367 | 1.494527 | 1.654462 | 0.002112 | 0.002106 | 0.002286 |
| weighted_sum_kahan.test | RUN | 0.555225 | 1.589277 | 1.775863 | 0.006728 | 0.010231 | 0.006758 |
| weighted_variance.test | RUN | 0.941909 | 2.907560 | 3.560773 | 0.002212 | 0.002588 | 0.002406 |
| valarray.test | RUN | 0.845793 | 2.766083 | 3.285275 | 0.002282 | 0.002202 | 0.002238 |
| tail_variate_means.test | RUN | 1.123695 | 4.469910 | 4.626678 | 0.002132 | 0.002032 | 0.002264 |
| pot_quantile.test | RUN | 1.358173 | 4.943688 | 5.493607 | 0.009005 | 0.010865 | 0.008668 |
| weighted_pot_quantile.test | RUN | 1.352428 | 4.636712 | 5.502467 | 0.023082 | 0.026552 | 0.022707 |
| weighted_tail_mean.test | RUN | 1.187966 | 3.767417 | 4.656354 | 0.020021 | 0.021871 | 0.019784 |
| weighted_tail_quantile.test | RUN | 1.199332 | 3.209367 | 4.171242 | 0.015288 | 0.018165 | 0.015749 |
| weighted_tail_variate_means.test | RUN | 1.272298 | 4.098600 | 4.890419 | 0.001460 | 0.001622 | 0.001548 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.119× | 1.116×, 1.122× | 1.008× |
| clang | 0.954× | 0.950×, 0.958× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001832s | 0.001850s | 0.001820s | byte equality observed |
| covariance.test | 1 | 0.001989s | 0.001755s | 0.001824s | byte equality observed |
| droppable.test | 1 | 0.002020s | 0.001804s | 0.001811s | byte equality observed |
| error_of.test | 7 | 0.001579s | 0.001564s | 0.001529s | byte equality observed |
| extended_p_square.test | 5 | 0.002960s | 0.003029s | 0.002815s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006382s | 0.006465s | 0.005787s | byte equality observed |
| external_accumulator.test | 6 | 0.001621s | 0.001567s | 0.001571s | byte equality observed |
| external_weights.test | 4 | 0.001557s | 0.001559s | 0.001483s | byte equality observed |
| kurtosis.test | 6 | 0.002300s | 0.003053s | 0.002354s | byte equality observed |
| max.test | 8 | 0.001591s | 0.001578s | 0.001564s | byte equality observed |
| mean.test | 7 | 0.001647s | 0.001622s | 0.001559s | byte equality observed |
| median.test | 1 | 0.109315s | 0.113472s | 0.095233s | byte equality observed |
| min.test | 10 | 0.001585s | 0.001554s | 0.001535s | byte equality observed |
| moment.test | 8 | 0.001602s | 0.001580s | 0.001559s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.679783s | 0.785993s | 0.620197s | byte equality observed |
| p_square_quantile.test | 1 | 0.022323s | 0.023950s | 0.020670s | byte equality observed |
| pot_quantile.test | 3 | 0.008232s | 0.009567s | 0.008075s | byte equality observed |
| reference.test | 8 | 0.001578s | 0.001546s | 0.001506s | byte equality observed |
| rolling_count.test | 10 | 0.001601s | 0.001586s | 0.001545s | byte equality observed |
| rolling_mean.test | 8 | 0.001668s | 0.001673s | 0.001616s | byte equality observed |
| rolling_moment.test | 9 | 0.001653s | 0.001634s | 0.001593s | byte equality observed |
| rolling_sum.test | 10 | 0.001608s | 0.001552s | 0.001557s | byte equality observed |
| rolling_variance.test | 9 | 0.001678s | 0.001649s | 0.001618s | byte equality observed |
| skewness.test | 6 | 0.002290s | 0.003144s | 0.002359s | byte equality observed |
| sum.test | 9 | 0.001568s | 0.001522s | 0.001544s | byte equality observed |
| sum_kahan.test | 2 | 0.010468s | 0.017727s | 0.010426s | byte equality observed |
| tail.test | 10 | 0.001546s | 0.001522s | 0.001510s | byte equality observed |
| tail_mean.test | 2 | 0.018093s | 0.017981s | 0.018321s | byte equality observed |
| tail_quantile.test | 1 | 0.020204s | 0.021408s | 0.020290s | byte equality observed |
| tail_variate_means.test | 10 | 0.001607s | 0.001542s | 0.001534s | byte equality observed |
| valarray.test | 10 | 0.001538s | 0.001540s | 0.001487s | byte equality observed |
| variance.test | 10 | 0.001585s | 0.001613s | 0.001564s | byte equality observed |
| vector.test | 10 | 0.001549s | 0.001533s | 0.001512s | byte equality observed |
| weighted_covariance.test | 10 | 0.001527s | 0.001502s | 0.001465s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017959s | 0.022242s | 0.016422s | byte equality observed |
| weighted_kurtosis.test | 6 | 0.002391s | 0.003559s | 0.002432s | byte equality observed |
| weighted_mean.test | 10 | 0.001519s | 0.001489s | 0.001472s | byte equality observed |
| weighted_median.test | 1 | 0.873819s | 0.936604s | 0.857855s | byte equality observed |
| weighted_moment.test | 10 | 0.001484s | 0.001479s | 0.001434s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.107147s | 0.143455s | 0.102051s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021691s | 0.027058s | 0.021510s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021192s | 0.023809s | 0.020828s | byte equality observed |
| weighted_skewness.test | 5 | 0.002280s | 0.003659s | 0.002357s | byte equality observed |
| weighted_sum.test | 10 | 0.001467s | 0.001474s | 0.001420s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005737s | 0.009385s | 0.005687s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.018479s | 0.019415s | 0.018319s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.019423s | 0.021587s | 0.018545s | byte equality observed |
| weighted_tail_variate_means.test | 10 | 0.001543s | 0.001522s | 0.001447s | byte equality observed |
| weighted_variance.test | 9 | 0.001635s | 0.001841s | 0.001626s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
