# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.571762 | 1.698137 | 1.886123 | 0.002537 | 0.002364 | 0.002232 |
| covariance.test | RUN | 1.135841 | 4.546969 | 4.956041 | 0.002376 | 0.002233 | 0.002529 |
| droppable.test | RUN | 0.731174 | 2.361047 | 2.591072 | 0.002212 | 0.002076 | 0.002142 |
| error_of.test | RUN | 0.773902 | 2.262809 | 2.831277 | 0.001972 | 0.001967 | 0.001943 |
| extended_p_square.test | RUN | 0.843635 | 3.008907 | 2.879877 | 0.003760 | 0.003928 | 0.003606 |
| extended_p_square_quantile.test | RUN | 1.092423 | 4.669799 | 4.224953 | 0.007190 | 0.007616 | 0.006742 |
| external_accumulator.test | RUN | 0.698284 | 2.181267 | 2.471525 | 0.002219 | 0.002199 | 0.002226 |
| external_weights.test | RUN | 0.603856 | 1.702474 | 2.048297 | 0.002000 | 0.002157 | 0.001967 |
| kurtosis.test | RUN | 0.934665 | 2.887686 | 3.309825 | 0.003155 | 0.003877 | 0.003080 |
| max.test | RUN | 0.577009 | 1.645861 | 1.843039 | 0.002452 | 0.002218 | 0.002199 |
| mean.test | RUN | 0.763343 | 2.409654 | 2.731875 | 0.002430 | 0.002226 | 0.002190 |
| median.test | RUN | 1.102205 | 4.809320 | 4.249648 | 0.108497 | 0.121048 | 0.104321 |
| min.test | RUN | 0.584621 | 1.650928 | 1.874154 | 0.001973 | 0.002121 | 0.002307 |
| moment.test | RUN | 0.664812 | 1.928466 | 2.193818 | 0.002311 | 0.002050 | 0.002044 |
| p_square_cumul_dist.test | RUN | 0.852824 | 3.348685 | 3.115991 | 0.817935 | 0.905697 | 0.703764 |
| p_square_quantile.test | RUN | 0.767832 | 2.990484 | 2.724539 | 0.021036 | 0.024074 | 0.022001 |
| reference.test | RUN | 0.641539 | 1.880953 | 2.070444 | 0.001860 | 0.001862 | 0.002058 |
| rolling_count.test | RUN | 0.692469 | 2.153281 | 2.356511 | 0.002203 | 0.002168 | 0.002122 |
| rolling_sum.test | RUN | 0.677948 | 2.103299 | 2.361981 | 0.002343 | 0.002242 | 0.002139 |
| rolling_mean.test | RUN | 0.879972 | 3.948162 | 3.835771 | 0.002307 | 0.002312 | 0.002326 |
| rolling_variance.test | RUN | 1.018738 | 4.564059 | 4.361673 | 0.002487 | 0.002449 | 0.002369 |
| rolling_moment.test | RUN | 0.819127 | 2.619992 | 2.911670 | 0.002293 | 0.002244 | 0.002290 |
| skewness.test | RUN | 0.873838 | 2.657242 | 3.185545 | 0.002701 | 0.003858 | 0.002965 |
| sum.test | RUN | 0.609018 | 1.853232 | 2.118392 | 0.002266 | 0.002318 | 0.002268 |
| sum_kahan.test | RUN | 0.642640 | 2.003893 | 2.161904 | 0.011727 | 0.019262 | 0.011170 |
| tail.test | RUN | 0.712019 | 2.672447 | 2.471942 | 0.002050 | 0.002291 | 0.002141 |
| tail_mean.test | RUN | 0.992960 | 3.171479 | 3.648187 | 0.019635 | 0.021311 | 0.019908 |
| tail_quantile.test | RUN | 0.826648 | 2.607806 | 2.819713 | 0.022031 | 0.025701 | 0.021130 |
| variance.test | RUN | 0.763440 | 2.331979 | 2.732296 | 0.002090 | 0.002320 | 0.002137 |
| vector.test | RUN | 0.840678 | 2.827570 | 3.323920 | 0.002255 | 0.002182 | 0.002144 |
| weighted_covariance.test | RUN | 1.144776 | 4.486738 | 5.007854 | 0.002013 | 0.002110 | 0.002080 |
| weighted_extended_p_square.test | RUN | 0.783957 | 2.637091 | 2.586989 | 0.019793 | 0.021603 | 0.017920 |
| weighted_kurtosis.test | RUN | 0.887922 | 2.627436 | 3.151062 | 0.003190 | 0.004204 | 0.003012 |
| weighted_mean.test | RUN | 0.741962 | 2.340110 | 2.701296 | 0.002105 | 0.002129 | 0.001950 |
| weighted_median.test | RUN | 0.994178 | 3.102575 | 3.515593 | 1.003935 | 1.064561 | 0.979764 |
| weighted_moment.test | RUN | 0.609941 | 1.720841 | 2.086562 | 0.002120 | 0.002176 | 0.002077 |
| weighted_p_square_cumul_dist.test | RUN | 0.774834 | 2.680006 | 2.504706 | 0.107206 | 0.118382 | 0.096177 |
| weighted_p_square_quantile.test | RUN | 0.714883 | 2.624311 | 2.150977 | 0.020762 | 0.027077 | 0.022105 |
| weighted_skewness.test | RUN | 0.851924 | 2.206396 | 2.920373 | 0.002619 | 0.004423 | 0.002860 |
| weighted_sum.test | RUN | 0.447277 | 1.447840 | 1.641571 | 0.001862 | 0.002074 | 0.002022 |
| weighted_sum_kahan.test | RUN | 0.561666 | 1.580632 | 1.733543 | 0.006511 | 0.010177 | 0.006640 |
| weighted_variance.test | RUN | 0.953597 | 2.842839 | 3.384496 | 0.002491 | 0.002158 | 0.002301 |
| valarray.test | RUN | 0.848118 | 2.699077 | 3.222422 | 0.002322 | 0.001926 | 0.002100 |
| tail_variate_means.test | RUN | 1.171936 | 4.351558 | 4.543297 | 0.002263 | 0.002104 | 0.002205 |
| pot_quantile.test | RUN | 1.395634 | 4.876903 | 5.266374 | 0.008888 | 0.010894 | 0.009110 |
| weighted_pot_quantile.test | RUN | 1.390903 | 4.667692 | 5.292201 | 0.022971 | 0.026781 | 0.021886 |
| weighted_tail_mean.test | RUN | 1.210991 | 3.695956 | 4.430816 | 0.019677 | 0.022381 | 0.019674 |
| weighted_tail_quantile.test | RUN | 1.194859 | 3.085206 | 4.020441 | 0.015693 | 0.018079 | 0.015699 |
| weighted_tail_variate_means.test | RUN | 1.273955 | 3.969716 | 4.672175 | 0.001694 | 0.001454 | 0.001534 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.121× | 1.121×, 1.121× | 0.995× |
| clang | 0.961× | 0.958×, 0.964× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.001884s | 0.001806s | 0.001968s | byte equality observed |
| covariance.test | 1 | 0.001969s | 0.001893s | 0.001991s | byte equality observed |
| droppable.test | 1 | 0.001872s | 0.001826s | 0.001869s | byte equality observed |
| error_of.test | 1 | 0.001886s | 0.001817s | 0.001814s | byte equality observed |
| extended_p_square.test | 6 | 0.002896s | 0.003032s | 0.002756s | byte equality observed |
| extended_p_square_quantile.test | 3 | 0.006483s | 0.006545s | 0.005728s | byte equality observed |
| external_accumulator.test | 4 | 0.001592s | 0.001621s | 0.001603s | byte equality observed |
| external_weights.test | 8 | 0.001527s | 0.001512s | 0.001472s | byte equality observed |
| kurtosis.test | 6 | 0.002313s | 0.003152s | 0.002342s | byte equality observed |
| max.test | 8 | 0.001586s | 0.001563s | 0.001519s | byte equality observed |
| mean.test | 10 | 0.001599s | 0.001566s | 0.001549s | byte equality observed |
| median.test | 1 | 0.106870s | 0.112918s | 0.103459s | byte equality observed |
| min.test | 10 | 0.001584s | 0.001545s | 0.001523s | byte equality observed |
| moment.test | 9 | 0.001560s | 0.001556s | 0.001529s | byte equality observed |
| p_square_cumul_dist.test | 1 | 0.677186s | 0.790421s | 0.623274s | byte equality observed |
| p_square_quantile.test | 1 | 0.022267s | 0.023915s | 0.020669s | byte equality observed |
| pot_quantile.test | 3 | 0.008243s | 0.009513s | 0.008147s | byte equality observed |
| reference.test | 7 | 0.001552s | 0.001517s | 0.001498s | byte equality observed |
| rolling_count.test | 8 | 0.001582s | 0.001551s | 0.001579s | byte equality observed |
| rolling_mean.test | 10 | 0.001636s | 0.001627s | 0.001599s | byte equality observed |
| rolling_moment.test | 8 | 0.001619s | 0.001610s | 0.001570s | byte equality observed |
| rolling_sum.test | 10 | 0.001587s | 0.001549s | 0.001544s | byte equality observed |
| rolling_variance.test | 10 | 0.001662s | 0.001627s | 0.001604s | byte equality observed |
| skewness.test | 7 | 0.002278s | 0.003091s | 0.002304s | byte equality observed |
| sum.test | 10 | 0.001546s | 0.001520s | 0.001536s | byte equality observed |
| sum_kahan.test | 2 | 0.010566s | 0.017206s | 0.010306s | byte equality observed |
| tail.test | 9 | 0.001536s | 0.001531s | 0.001524s | byte equality observed |
| tail_mean.test | 2 | 0.017790s | 0.019224s | 0.018458s | byte equality observed |
| tail_quantile.test | 1 | 0.020084s | 0.023980s | 0.020262s | byte equality observed |
| tail_variate_means.test | 8 | 0.001636s | 0.001496s | 0.001527s | byte equality observed |
| valarray.test | 9 | 0.001514s | 0.001510s | 0.001482s | byte equality observed |
| variance.test | 8 | 0.001590s | 0.001548s | 0.001529s | byte equality observed |
| vector.test | 10 | 0.001518s | 0.001513s | 0.001508s | byte equality observed |
| weighted_covariance.test | 10 | 0.001533s | 0.001481s | 0.001471s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.017878s | 0.020384s | 0.015752s | byte equality observed |
| weighted_kurtosis.test | 6 | 0.002342s | 0.003610s | 0.002377s | byte equality observed |
| weighted_mean.test | 10 | 0.001483s | 0.001467s | 0.001435s | byte equality observed |
| weighted_median.test | 1 | 0.874009s | 0.932938s | 0.865851s | byte equality observed |
| weighted_moment.test | 10 | 0.001472s | 0.001450s | 0.001435s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.108026s | 0.143646s | 0.103757s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.021433s | 0.026984s | 0.021720s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.021102s | 0.023430s | 0.020969s | byte equality observed |
| weighted_skewness.test | 6 | 0.002231s | 0.003572s | 0.002362s | byte equality observed |
| weighted_sum.test | 10 | 0.001453s | 0.001432s | 0.001420s | byte equality observed |
| weighted_sum_kahan.test | 3 | 0.005794s | 0.009372s | 0.005711s | byte equality observed |
| weighted_tail_mean.test | 2 | 0.018024s | 0.019389s | 0.018039s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.018375s | 0.021496s | 0.019044s | byte equality observed |
| weighted_tail_variate_means.test | 10 | 0.001492s | 0.001500s | 0.001462s | byte equality observed |
| weighted_variance.test | 10 | 0.001637s | 0.001803s | 0.001607s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
