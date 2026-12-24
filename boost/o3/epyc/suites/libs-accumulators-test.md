# libs/accumulators/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| count.test | RUN | 0.891655 | 2.521232 | 2.951440 | 0.004166 | 0.004186 | 0.004036 |
| covariance.test | RUN | 1.764887 | 6.403989 | 7.743372 | 0.004235 | 0.004008 | 0.004049 |
| droppable.test | RUN | 1.095812 | 3.417169 | 4.077382 | 0.004250 | 0.004318 | 0.003944 |
| error_of.test | RUN | 1.228152 | 3.352440 | 4.453987 | 0.003774 | 0.003589 | 0.003846 |
| extended_p_square.test | RUN | 1.273034 | 4.252541 | 4.449571 | 0.006129 | 0.006338 | 0.005778 |
| extended_p_square_quantile.test | RUN | 1.622937 | 6.579954 | 6.435952 | 0.011103 | 0.011569 | 0.010100 |
| external_accumulator.test | RUN | 1.084971 | 3.221791 | 3.935976 | 0.004178 | 0.004228 | 0.004417 |
| external_weights.test | RUN | 0.980252 | 2.549033 | 3.202800 | 0.003598 | 0.003730 | 0.003691 |
| kurtosis.test | RUN | 1.484059 | 4.170443 | 5.209740 | 0.005401 | 0.006438 | 0.005449 |
| max.test | RUN | 0.948729 | 2.521016 | 2.989722 | 0.003954 | 0.004368 | 0.004143 |
| mean.test | RUN | 1.201862 | 3.562792 | 4.335293 | 0.004438 | 0.004046 | 0.003901 |
| median.test | RUN | 1.632725 | 6.785736 | 6.493695 | 0.167092 | 0.172264 | 0.145438 |
| min.test | RUN | 0.913486 | 2.408879 | 2.944475 | 0.004017 | 0.004250 | 0.004015 |
| moment.test | RUN | 1.022826 | 2.906480 | 3.527910 | 0.004155 | 0.003854 | 0.004012 |
| p_square_cumul_dist.test | RUN | 1.341808 | 4.752009 | 4.920211 | 1.162981 | 1.343861 | 1.052221 |
| p_square_quantile.test | RUN | 1.200732 | 4.302605 | 4.171239 | 0.036056 | 0.034974 | 0.031688 |
| reference.test | RUN | 1.028786 | 2.716528 | 3.565458 | 0.003892 | 0.003899 | 0.003676 |
| rolling_count.test | RUN | 1.032282 | 3.068435 | 3.405596 | 0.003736 | 0.004016 | 0.004176 |
| rolling_sum.test | RUN | 1.065833 | 3.078721 | 3.632710 | 0.003905 | 0.003851 | 0.004026 |
| rolling_mean.test | RUN | 1.437132 | 5.661611 | 5.955705 | 0.004046 | 0.004226 | 0.004056 |
| rolling_variance.test | RUN | 1.559988 | 6.467218 | 6.806373 | 0.004282 | 0.004138 | 0.004487 |
| rolling_moment.test | RUN | 1.317623 | 3.803338 | 4.513143 | 0.004375 | 0.004334 | 0.004158 |
| skewness.test | RUN | 1.387866 | 3.910667 | 5.026822 | 0.005075 | 0.006112 | 0.005457 |
| sum.test | RUN | 0.960003 | 2.706039 | 3.337926 | 0.004134 | 0.004278 | 0.004126 |
| sum_kahan.test | RUN | 1.034856 | 2.832856 | 3.481742 | 0.021424 | 0.035809 | 0.021932 |
| tail.test | RUN | 1.110172 | 4.014657 | 3.918785 | 0.004104 | 0.004212 | 0.003878 |
| tail_mean.test | RUN | 1.548867 | 4.574477 | 5.815515 | 0.027451 | 0.036311 | 0.028085 |
| tail_quantile.test | RUN | 1.267649 | 3.779329 | 4.524990 | 0.030919 | 0.041074 | 0.030401 |
| variance.test | RUN | 1.212581 | 3.391668 | 4.407837 | 0.004221 | 0.004207 | 0.004095 |
| vector.test | RUN | 1.328483 | 4.165269 | 5.260498 | 0.003891 | 0.004080 | 0.003944 |
| weighted_covariance.test | RUN | 1.755035 | 6.369841 | 7.911504 | 0.003522 | 0.004049 | 0.003719 |
| weighted_extended_p_square.test | RUN | 1.203425 | 3.856956 | 4.040652 | 0.028007 | 0.032504 | 0.025519 |
| weighted_kurtosis.test | RUN | 1.430301 | 3.837962 | 5.037681 | 0.005055 | 0.006730 | 0.005243 |
| weighted_mean.test | RUN | 1.230532 | 3.431247 | 4.365746 | 0.003742 | 0.003746 | 0.003734 |
| weighted_median.test | RUN | 1.573662 | 4.537734 | 5.685529 | 1.380767 | 1.525830 | 1.432944 |
| weighted_moment.test | RUN | 0.965416 | 2.580485 | 3.285757 | 0.003889 | 0.004024 | 0.003731 |
| weighted_p_square_cumul_dist.test | RUN | 1.251843 | 3.879168 | 3.642232 | 0.167684 | 0.178014 | 0.143048 |
| weighted_p_square_quantile.test | RUN | 1.135617 | 3.784541 | 3.737153 | 0.034843 | 0.040562 | 0.035989 |
| weighted_skewness.test | RUN | 1.346819 | 3.427350 | 4.796885 | 0.004891 | 0.006703 | 0.005149 |
| weighted_sum.test | RUN | 0.844212 | 2.128042 | 2.579406 | 0.003384 | 0.003863 | 0.003921 |
| weighted_sum_kahan.test | RUN | 0.776835 | 2.295457 | 2.781349 | 0.012175 | 0.019362 | 0.012875 |
| weighted_variance.test | RUN | 1.489812 | 4.232677 | 5.549221 | 0.004103 | 0.004247 | 0.004169 |
| valarray.test | RUN | 1.347198 | 4.008079 | 5.105574 | 0.003961 | 0.003735 | 0.003851 |
| tail_variate_means.test | RUN | 1.724315 | 6.200098 | 7.145507 | 0.003805 | 0.003756 | 0.003942 |
| pot_quantile.test | RUN | 2.117867 | 6.969184 | 8.465253 | 0.014221 | 0.015452 | 0.014101 |
| weighted_pot_quantile.test | RUN | 2.152950 | 6.971281 | 8.572215 | 0.032133 | 0.029351 | 0.033224 |
| weighted_tail_mean.test | RUN | 1.894818 | 5.448739 | 7.185099 | 0.027348 | 0.033496 | 0.028914 |
| weighted_tail_quantile.test | RUN | 1.934902 | 5.216992 | 6.323723 | 0.024058 | 0.028465 | 0.024877 |
| weighted_tail_variate_means.test | RUN | 2.096435 | 5.847817 | 7.171050 | 0.002930 | 0.002873 | 0.002743 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.178× | 1.179×, 1.177× | 1.003× |
| clang | 0.974× | 0.971×, 0.976× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| count.test | 1 | 0.003173s | 0.003214s | 0.003305s | byte equality observed |
| covariance.test | 1 | 0.003280s | 0.003281s | 0.003191s | byte equality observed |
| droppable.test | 1 | 0.003235s | 0.003277s | 0.003159s | byte equality observed |
| error_of.test | 1 | 0.003142s | 0.003156s | 0.002987s | byte equality observed |
| extended_p_square.test | 3 | 0.004842s | 0.005026s | 0.004576s | byte equality observed |
| extended_p_square_quantile.test | 2 | 0.010023s | 0.010774s | 0.008947s | byte equality observed |
| external_accumulator.test | 4 | 0.002879s | 0.002899s | 0.002809s | byte equality observed |
| external_weights.test | 5 | 0.002690s | 0.002605s | 0.002626s | byte equality observed |
| kurtosis.test | 4 | 0.004169s | 0.004972s | 0.004090s | byte equality observed |
| max.test | 5 | 0.002812s | 0.002770s | 0.002809s | byte equality observed |
| mean.test | 5 | 0.002871s | 0.002762s | 0.002810s | byte equality observed |
| median.test | 1 | 0.164298s | 0.192344s | 0.145525s | byte equality observed |
| min.test | 5 | 0.002812s | 0.002715s | 0.002746s | byte equality observed |
| moment.test | 5 | 0.002803s | 0.002740s | 0.002749s | byte equality observed |
| p_square_cumul_dist.test | 1 | 1.027596s | 1.259768s | 0.956273s | byte equality observed |
| p_square_quantile.test | 1 | 0.035251s | 0.032888s | 0.031003s | byte equality observed |
| pot_quantile.test | 2 | 0.012971s | 0.014753s | 0.012500s | byte equality observed |
| reference.test | 6 | 0.002830s | 0.002754s | 0.002807s | byte equality observed |
| rolling_count.test | 6 | 0.002806s | 0.002718s | 0.002720s | byte equality observed |
| rolling_mean.test | 6 | 0.002921s | 0.002823s | 0.002852s | byte equality observed |
| rolling_moment.test | 7 | 0.002951s | 0.002845s | 0.002845s | byte equality observed |
| rolling_sum.test | 6 | 0.002814s | 0.002714s | 0.002708s | byte equality observed |
| rolling_variance.test | 6 | 0.002923s | 0.002835s | 0.002871s | byte equality observed |
| skewness.test | 4 | 0.004107s | 0.004997s | 0.004079s | byte equality observed |
| sum.test | 6 | 0.002798s | 0.002665s | 0.002730s | byte equality observed |
| sum_kahan.test | 1 | 0.020518s | 0.034311s | 0.020127s | byte equality observed |
| tail.test | 6 | 0.002797s | 0.002566s | 0.002801s | byte equality observed |
| tail_mean.test | 1 | 0.026168s | 0.032113s | 0.026342s | byte equality observed |
| tail_quantile.test | 1 | 0.030114s | 0.037216s | 0.029023s | byte equality observed |
| tail_variate_means.test | 7 | 0.002717s | 0.002516s | 0.002576s | byte equality observed |
| valarray.test | 7 | 0.002708s | 0.002618s | 0.002646s | byte equality observed |
| variance.test | 6 | 0.002845s | 0.002759s | 0.002756s | byte equality observed |
| vector.test | 7 | 0.002655s | 0.002644s | 0.002624s | byte equality observed |
| weighted_covariance.test | 7 | 0.002662s | 0.002584s | 0.002605s | byte equality observed |
| weighted_extended_p_square.test | 1 | 0.026856s | 0.032398s | 0.025556s | byte equality observed |
| weighted_kurtosis.test | 4 | 0.004185s | 0.005520s | 0.003957s | byte equality observed |
| weighted_mean.test | 6 | 0.002655s | 0.002588s | 0.002535s | byte equality observed |
| weighted_median.test | 1 | 1.266606s | 1.445554s | 1.300852s | byte equality observed |
| weighted_moment.test | 7 | 0.002596s | 0.002535s | 0.002536s | byte equality observed |
| weighted_p_square_cumul_dist.test | 1 | 0.167088s | 0.203632s | 0.150437s | byte equality observed |
| weighted_p_square_quantile.test | 1 | 0.033625s | 0.041937s | 0.034437s | byte equality observed |
| weighted_pot_quantile.test | 1 | 0.031469s | 0.034712s | 0.030082s | byte equality observed |
| weighted_skewness.test | 4 | 0.004115s | 0.005550s | 0.003987s | byte equality observed |
| weighted_sum.test | 7 | 0.002572s | 0.002512s | 0.002475s | byte equality observed |
| weighted_sum_kahan.test | 2 | 0.011362s | 0.018012s | 0.011216s | byte equality observed |
| weighted_tail_mean.test | 1 | 0.025592s | 0.030557s | 0.026322s | byte equality observed |
| weighted_tail_quantile.test | 1 | 0.027998s | 0.034797s | 0.027896s | byte equality observed |
| weighted_tail_variate_means.test | 6 | 0.002645s | 0.002561s | 0.002529s | byte equality observed |
| weighted_variance.test | 5 | 0.002907s | 0.003033s | 0.002799s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
