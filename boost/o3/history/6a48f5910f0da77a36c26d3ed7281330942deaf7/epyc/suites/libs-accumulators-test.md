# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.974470 | 2.763330 | 3.592262 | 0.004235 | 0.004230 | 0.004198 |
| covariance.test | RUN | 1.853792 | 6.933919 | 9.038672 | 0.004234 | 0.003886 | 0.004342 |
| droppable.test | RUN | 1.192541 | 3.572224 | 4.878864 | 0.003988 | 0.004298 | 0.004067 |
| error_of.test | RUN | 1.296293 | 3.611825 | 5.136826 | 0.003643 | 0.004013 | 0.004008 |
| extended_p_square.test | RUN | 1.410176 | 4.583698 | 5.419320 | 0.005841 | 0.006313 | 0.005672 |
| extended_p_square_quantile.test | RUN | 1.755243 | 7.098923 | 7.577399 | 0.012257 | 0.012101 | 0.011078 |
| external_accumulator.test | RUN | 1.187926 | 3.532700 | 4.619725 | 0.003932 | 0.004258 | 0.004340 |
| external_weights.test | RUN | 1.008172 | 2.665857 | 3.747128 | 0.003674 | 0.003660 | 0.003547 |
| kurtosis.test | RUN | 1.605719 | 4.453013 | 6.221191 | 0.005403 | 0.006468 | 0.005596 |
| max.test | RUN | 0.967068 | 2.646445 | 3.550246 | 0.004063 | 0.003696 | 0.003869 |
| mean.test | RUN | 1.307495 | 3.765151 | 5.141211 | 0.003936 | 0.003826 | 0.004114 |
| median.test | RUN | 1.793501 | 7.196232 | 7.558645 | 0.171041 | 0.167780 | 0.148061 |
| min.test | RUN | 0.998900 | 2.715520 | 3.477451 | 0.003876 | 0.004171 | 0.004480 |
| moment.test | RUN | 1.149199 | 2.999311 | 4.185776 | 0.003858 | 0.004212 | 0.003679 |
| p_square_cumul_dist.test | RUN | 1.473238 | 5.221891 | 5.688479 | 1.185244 | 1.290422 | 1.062004 |
| p_square_quantile.test | RUN | 1.305376 | 4.616932 | 4.965217 | 0.034522 | 0.039472 | 0.033627 |
| reference.test | RUN | 1.186820 | 3.075568 | 4.147679 | 0.003933 | 0.003898 | 0.004297 |
| rolling_count.test | RUN | 1.135738 | 3.178327 | 4.011571 | 0.003690 | 0.003558 | 0.003842 |
| rolling_sum.test | RUN | 1.038166 | 3.279048 | 4.147281 | 0.003887 | 0.003823 | 0.004064 |
| rolling_mean.test | RUN | 1.578868 | 6.067292 | 6.782833 | 0.003868 | 0.003909 | 0.004355 |
| rolling_variance.test | RUN | 1.706079 | 6.922849 | 7.879350 | 0.004162 | 0.004005 | 0.004365 |
| rolling_moment.test | RUN | 1.373964 | 4.044480 | 5.230915 | 0.004254 | 0.004104 | 0.004375 |
| skewness.test | RUN | 1.484987 | 4.214603 | 5.919495 | 0.005544 | 0.005862 | 0.005988 |
| sum.test | RUN | 1.037145 | 2.900486 | 3.722589 | 0.004132 | 0.003988 | 0.004032 |
| sum_kahan.test | RUN | 1.126265 | 3.084676 | 4.067032 | 0.019686 | 0.031128 | 0.019747 |
| tail.test | RUN | 1.228022 | 4.322286 | 4.592380 | 0.003865 | 0.004220 | 0.004133 |
| tail_mean.test | RUN | 1.669460 | 4.999093 | 6.694690 | 0.026358 | 0.034641 | 0.027739 |
| tail_quantile.test | RUN | 1.426776 | 4.034234 | 5.261462 | 0.033736 | 0.038580 | 0.030985 |
| variance.test | RUN | 1.294763 | 3.680187 | 4.987802 | 0.004265 | 0.003942 | 0.004320 |
| vector.test | RUN | 1.430991 | 4.351847 | 6.127452 | 0.003971 | 0.003981 | 0.004011 |
| weighted_covariance.test | RUN | 1.894732 | 6.686532 | 9.332850 | 0.003389 | 0.003639 | 0.003649 |
| weighted_extended_p_square.test | RUN | 1.313903 | 4.136349 | 4.806519 | 0.031274 | 0.032446 | 0.025632 |
| weighted_kurtosis.test | RUN | 1.486116 | 4.099652 | 5.805011 | 0.005613 | 0.006595 | 0.005248 |
| weighted_mean.test | RUN | 1.280142 | 3.651708 | 5.113896 | 0.003360 | 0.004060 | 0.003990 |
| weighted_median.test | RUN | 1.629857 | 4.838695 | 6.748508 | 1.295549 | 1.375384 | 1.287434 |
| weighted_moment.test | RUN | 1.053345 | 2.778790 | 3.905191 | 0.003978 | 0.003834 | 0.003743 |
| weighted_p_square_cumul_dist.test | RUN | 1.257711 | 4.266358 | 4.592053 | 0.162579 | 0.167216 | 0.138324 |
| weighted_p_square_quantile.test | RUN | 1.190579 | 4.003476 | 4.352112 | 0.037207 | 0.040007 | 0.035766 |
| weighted_skewness.test | RUN | 1.441630 | 3.938698 | 5.672067 | 0.004968 | 0.006937 | 0.005410 |
| weighted_sum.test | RUN | 0.927447 | 2.300339 | 3.032666 | 0.003281 | 0.003552 | 0.003294 |
| weighted_sum_kahan.test | RUN | 0.818371 | 2.448930 | 3.334521 | 0.011180 | 0.017248 | 0.011246 |
| weighted_variance.test | RUN | 1.616494 | 4.605159 | 6.406867 | 0.004092 | 0.004330 | 0.004152 |
| valarray.test | RUN | 1.443517 | 4.289565 | 6.055835 | 0.003791 | 0.003627 | 0.003873 |
| tail_variate_means.test | RUN | 1.871286 | 6.642004 | 8.182472 | 0.003779 | 0.003948 | 0.003861 |
| pot_quantile.test | RUN | 2.266310 | 7.505622 | 9.990686 | 0.014118 | 0.014523 | 0.013691 |
| weighted_pot_quantile.test | RUN | 2.339701 | 7.436297 | 9.940287 | 0.034158 | 0.041084 | 0.033783 |
| weighted_tail_mean.test | RUN | 2.042626 | 5.782637 | 8.456374 | 0.027218 | 0.034017 | 0.029442 |
| weighted_tail_quantile.test | RUN | 2.084461 | 5.409820 | 7.667764 | 0.021843 | 0.028620 | 0.022918 |
| weighted_tail_variate_means.test | RUN | 2.216392 | 5.769304 | 8.356741 | 0.002828 | 0.002730 | 0.002572 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.138× | 1.133×, 1.143× | 1.015× |
| clang | 0.957× | 0.960×, 0.953× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.002954s | 0.002985s | 0.002932s | byte equality observed |
| covariance.test | 1 | 0.003093s | 0.002955s | 0.003048s | byte equality observed |
| droppable.test | 1 | 0.003093s | 0.002840s | 0.002999s | byte equality observed |
| error_of.test | 1 | 0.002836s | 0.002968s | 0.002832s | byte equality observed |
| extended_p_square.test | 4 | 0.004699s | 0.004768s | 0.004411s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.010440s | 0.010492s | 0.009459s | byte equality observed |
| external_accumulator.test | 5 | 0.002772s | 0.002758s | 0.002672s | byte equality observed |
| external_weights.test | 4 | 0.002555s | 0.002572s | 0.002481s | byte equality observed |
| kurtosis.test | 4 | 0.004116s | 0.004840s | 0.004141s | byte equality observed |
| max.test | 6 | 0.002701s | 0.002659s | 0.002609s | byte equality observed |
| mean.test | 5 | 0.002680s | 0.002712s | 0.002719s | byte equality observed |
| median.test | 1 | 0.166203s | 0.171535s | 0.141849s | byte equality observed |
| min.test | 5 | 0.002678s | 0.002598s | 0.002652s | byte equality observed |
| moment.test | 6 | 0.002641s | 0.002661s | 0.002588s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.973184s | 1.165694s | 0.910301s | byte equality observed |
| p_square_quantile.test | 1 | 0.033840s | 0.034947s | 0.031053s | byte equality observed |
| pot_quantile.test | 2 | 0.012556s | 0.013702s | 0.012033s | byte equality observed |
| reference.test | 7 | 0.002641s | 0.002699s | 0.002573s | byte equality observed |
| rolling_count.test | 7 | 0.002603s | 0.002618s | 0.002566s | byte equality observed |
| rolling_mean.test | 7 | 0.002709s | 0.002710s | 0.002654s | byte equality observed |
| rolling_moment.test | 7 | 0.002727s | 0.002712s | 0.002657s | byte equality observed |
| rolling_sum.test | 7 | 0.002613s | 0.002536s | 0.002659s | byte equality observed |
| rolling_variance.test | 6 | 0.002731s | 0.002741s | 0.002713s | byte equality observed |
| skewness.test | 4 | 0.003929s | 0.004722s | 0.003931s | byte equality observed |
| sum.test | 6 | 0.002671s | 0.002631s | 0.002556s | byte equality observed |
| sum_kahan.test | 1 | 0.018185s | 0.030046s | 0.018410s | byte equality observed |
| tail.test | 6 | 0.002615s | 0.002492s | 0.002671s | byte equality observed |
| tail_mean.test | 1 | 0.024595s | 0.028585s | 0.024791s | byte equality observed |
| tail_quantile.test | 1 | 0.029990s | 0.038278s | 0.027708s | byte equality observed |
| tail_variate_means.test | 7 | 0.002578s | 0.002467s | 0.002593s | byte equality observed |
| valarray.test | 7 | 0.002641s | 0.002458s | 0.002478s | byte equality observed |
| variance.test | 7 | 0.002763s | 0.002692s | 0.002600s | byte equality observed |
| vector.test | 7 | 0.002602s | 0.002587s | 0.002544s | byte equality observed |
| weighted_covariance.test | 7 | 0.002608s | 0.002550s | 0.002441s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.027877s | 0.031406s | 0.024374s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.004048s | 0.005135s | 0.003949s | byte equality observed |
| weighted_mean.test | 6 | 0.002503s | 0.002457s | 0.002455s | byte equality observed |
| weighted_median.test | 1 | 1.144894s | 1.254711s | 1.138444s | byte equality observed |
| weighted_moment.test | 7 | 0.002467s | 0.002389s | 0.002380s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.158883s | 0.198612s | 0.139798s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.034944s | 0.039197s | 0.032245s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.030129s | 0.032376s | 0.028854s | byte equality observed |
| weighted_skewness.test | 4 | 0.003975s | 0.005236s | 0.003825s | byte equality observed |
| weighted_sum.test | 7 | 0.002436s | 0.002389s | 0.002355s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.010256s | 0.015941s | 0.010019s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.023644s | 0.027861s | 0.024286s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.026017s | 0.032726s | 0.026493s | byte equality observed |
| weighted_tail_variate_means.test | 7 | 0.002584s | 0.002434s | 0.002463s | byte equality observed |
| weighted_variance.test | 6 | 0.002775s | 0.002883s | 0.002694s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
