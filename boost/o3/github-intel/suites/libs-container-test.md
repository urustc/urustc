# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.402050 | 29.604155 | 23.554514 | 0.004369 | 0.004023 | 0.005922 |
| vector_options_test.test | RUN | 0.288229 | 1.253541 | 0.968673 | 0.001276 | 0.001343 | 0.001313 |
| uses_allocator_test.test | RUN | 0.044734 | 0.098419 | 0.117722 | 0.000455 | 0.000472 | 0.001086 |
| uses_allocator_construction_test.test | RUN | 0.136621 | 0.374829 | 0.432382 | 0.001049 | 0.001190 | 0.000994 |
| unsynchronized_pool_resource_test.test | RUN | 0.192125 | 1.201131 | 0.584496 | 0.001135 | 0.001382 | 0.001266 |
| tree_test.test | RUN | 0.844204 | 4.418564 | 3.326868 | 0.001108 | 0.001163 | 0.001094 |
| throw_exception_test.test | RUN | 0.102356 | 0.240488 | 0.286443 | 0.001056 | 0.001197 | 0.000998 |
| synchronized_pool_resource_test.test | RUN | 0.184757 | 1.173969 | 0.581289 | 0.001142 | 0.001240 | 0.001285 |
| string_view_compat_test.test | RUN | 0.318073 | 2.385897 | 1.101938 | 0.001211 | 0.001214 | 0.001116 |
| string_test.test | RUN | 1.696339 | 9.242184 | 6.149568 | 0.013698 | 0.012591 | 0.013164 |
| string_options_test.test | RUN | 0.268547 | 1.903238 | 0.988362 | 0.001161 | 0.001344 | 0.001137 |
| static_vector_test.test | RUN | 1.548865 | 7.694719 | 6.301851 | 0.001636 | 0.001624 | 0.001738 |
| static_vector_options_test.test | RUN | 0.175984 | 0.464519 | 0.533970 | 0.001298 | 0.001350 | 0.001178 |
| stable_vector_test.test | RUN | 3.817602 | 16.340762 | 12.298189 | 0.031445 | 0.031979 | 0.033341 |
| small_vector_test.test | RUN | 2.547057 | 11.149715 | 8.717221 | 0.002768 | 0.002512 | 0.004077 |
| small_vector_options_test.test | RUN | 0.315580 | 1.302610 | 1.135475 | 0.001435 | 0.001280 | 0.001245 |
| slist_test.test | RUN | 2.168037 | 10.116319 | 7.807625 | 0.021914 | 0.022731 | 0.022529 |
| set_test.test | RUN | 3.159742 | 18.966305 | 13.919834 | 0.014604 | 0.012721 | 0.013440 |
| segtor_test.test | RUN | 4.734377 | 20.714128 | 15.746346 | 0.762641 | 0.754787 | 0.724545 |
| segtor_options_test.test | RUN | 0.205550 | 0.559605 | 0.689130 | 0.001292 | 0.001308 | 0.001335 |
| scoped_allocator_usage_test.test | RUN | 0.727804 | 2.988084 | 2.667337 | 0.001203 | 0.001218 | 0.001244 |
| scoped_allocator_adaptor_test.test | RUN | 0.335673 | 0.817799 | 1.099044 | 0.001189 | 0.001190 | 0.001239 |
| resource_adaptor_test.test | RUN | 0.159893 | 0.480421 | 0.498987 | 0.001277 | 0.001275 | 0.001333 |
| polymorphic_allocator_test.test | RUN | 0.131671 | 0.388122 | 0.412931 | 0.001367 | 0.001268 | 0.001149 |
| pmr_vector_test.test | RUN | 0.072025 | 0.145941 | 0.217591 | 0.000485 | 0.000513 | 0.001058 |
| pmr_string_test.test | RUN | 0.143238 | 0.305884 | 0.406409 | 0.000474 | 0.000480 | 0.001187 |
| pmr_stable_vector_test.test | RUN | 0.172735 | 0.509104 | 0.600777 | 0.000963 | 0.001228 | 0.001100 |
| pmr_small_vector_test.test | RUN | 0.087303 | 0.201805 | 0.261300 | 0.001116 | 0.001224 | 0.001038 |
| pmr_slist_test.test | RUN | 0.132638 | 0.684530 | 0.612327 | 0.001214 | 0.001240 | 0.001123 |
| pmr_set_test.test | RUN | 0.139709 | 0.338120 | 0.444209 | 0.001113 | 0.001284 | 0.000974 |
| pmr_nest_test.test | RUN | 0.108115 | 0.235887 | 0.296970 | 0.001130 | 0.001284 | 0.001052 |
| pmr_map_test.test | RUN | 0.146137 | 0.355242 | 0.435505 | 0.001144 | 0.001115 | 0.001117 |
| pmr_list_test.test | RUN | 0.096746 | 0.215396 | 0.279714 | 0.001620 | 0.001143 | 0.001134 |
| pmr_hub_test.test | RUN | 0.138079 | 0.300302 | 0.355650 | 0.001168 | 0.001294 | 0.001097 |
| pmr_flat_set_test.test | RUN | 0.107717 | 0.232498 | 0.309693 | 0.001093 | 0.001111 | 0.001035 |
| pmr_flat_map_test.test | RUN | 0.124079 | 0.272263 | 0.362393 | 0.001253 | 0.001178 | 0.001136 |
| pmr_devector_test.test | RUN | 0.083694 | 0.237936 | 0.268508 | 0.000895 | 0.001166 | 0.001053 |
| pmr_deque_test.test | RUN | 0.082564 | 0.194488 | 0.272957 | 0.001101 | 0.001282 | 0.001085 |
| pair_test.test | RUN | 0.211332 | 0.472818 | 0.604215 | 0.001169 | 0.001304 | 0.001127 |
| null_iterators_test.test | RUN | 0.329858 | 0.927927 | 1.024570 | 0.001123 | 0.001223 | 0.001007 |
| node_handle_test.test | RUN | 0.154994 | 1.202040 | 0.428972 | 0.001250 | 0.001294 | 0.001031 |
| node_allocator_test.test | RUN | 2.561868 | 12.776152 | 9.604687 | 0.009067 | 0.008884 | 0.009117 |
| new_delete_resource_test.test | RUN | 0.179375 | 0.704373 | 0.585074 | 0.001660 | 0.001776 | 0.001628 |
| nest_test.test | RUN | 0.499030 | 3.390030 | 2.097408 | 0.001336 | 0.001330 | 0.001278 |
| nest_api_test.test | RUN | 0.907488 | 6.431266 | 4.065522 | 0.002424 | 0.002397 | 0.002287 |
| monotonic_buffer_resource_test.test | RUN | 0.185889 | 1.317402 | 0.598078 | 0.001240 | 0.001201 | 0.001204 |
| memory_resource_test.test | RUN | 0.103903 | 0.360861 | 0.334200 | 0.001236 | 0.001219 | 0.001078 |
| map_test.test | RUN | 4.564192 | 21.818778 | 20.125584 | 0.010671 | 0.009832 | 0.009759 |
| list_test.test | RUN | 2.384062 | 11.073336 | 8.390715 | 0.022185 | 0.022287 | 0.021842 |
| is_constructible_test.test | RUN | 0.064931 | 0.126088 | 0.182445 | 0.000476 | 0.000491 | 0.001053 |
| insert_vs_emplace_test.test | RUN | 0.228980 | 0.846767 | 1.126152 | 0.001571 | 0.001315 | 0.001122 |
| hub_uses_allocator_test.test | RUN | 0.244090 | 0.723648 | 0.782982 | 0.001353 | 0.001179 | 0.001166 |
| hub_stability_test.test | RUN | 0.523093 | 3.455499 | 2.873906 | 0.001451 | 0.001504 | 0.001120 |
| hub_sort_test.test | RUN | 0.324121 | 1.568800 | 1.343343 | 0.527959 | 0.533469 | 0.507942 |
| hub_pocxx_test.test | RUN | 0.286912 | 1.806629 | 0.983275 | 0.001305 | 0.001251 | 0.001097 |
| hub_new_extended_alignment_test.test | RUN | 0.165437 | 0.540902 | 0.516249 | 0.001322 | 0.001455 | 0.001077 |
| hub_exception_safety_test.test | RUN | 0.770112 | 4.371581 | 2.778977 | 0.065327 | 0.068744 | 0.058841 |
| hub_empty_sort_test.test | RUN | 0.182046 | 0.491201 | 0.599451 | 0.001210 | 0.001285 | 0.001198 |
| hub_api_test.test | RUN | 2.378014 | 17.718033 | 9.049035 | 0.003497 | 0.003265 | 0.002889 |
| global_resource_test.test | RUN | 0.105371 | 0.340522 | 0.311195 | 0.001236 | 0.001298 | 0.001188 |
| flat_tree_test.test | RUN | 4.312328 | 27.630743 | 17.481245 | 0.001173 | 0.001276 | 0.001212 |
| flat_set_test.test | RUN | 5.343029 | 34.679800 | 22.625147 | 0.007645 | 0.006764 | 0.006770 |
| flat_set_adaptor_test.test | RUN | 4.094799 | 30.419458 | 17.612916 | 0.007723 | 0.006757 | 0.007155 |
| flat_map_test.test | RUN | 8.556324 | 51.597975 | 37.119737 | 0.008636 | 0.008137 | 0.007400 |
| flat_map_adaptor_test.test | RUN | 5.682222 | 37.661794 | 26.110558 | 0.007756 | 0.007515 | 0.007413 |
| explicit_inst_vector_test.test | RUN | 0.811177 | 5.079295 | 3.969664 | 0.001329 | 0.001284 | 0.001219 |
| explicit_inst_string_test.test | RUN | 1.141483 | 9.075257 | 5.443352 | 0.001204 | 0.001316 | 0.001188 |
| explicit_inst_static_vector_test.test | RUN | 0.096945 | 0.331988 | 0.356625 | 0.001222 | 0.001346 | 0.001228 |
| explicit_inst_stable_vector_test.test | RUN | 0.681334 | 3.206160 | 2.534271 | 0.001233 | 0.001201 | 0.001155 |
| explicit_inst_small_vector_test.test | RUN | 0.545320 | 2.914527 | 2.296520 | 0.001130 | 0.001220 | 0.001055 |
| explicit_inst_slist_test.test | RUN | 0.406614 | 2.636786 | 1.791507 | 0.001226 | 0.001183 | 0.001122 |
| explicit_inst_set_test.test | RUN | 0.566158 | 3.009839 | 2.067707 | 0.001178 | 0.001192 | 0.001219 |
| explicit_inst_map_test.test | RUN | 0.612336 | 3.141025 | 2.272495 | 0.001156 | 0.001156 | 0.001158 |
| explicit_inst_list_test.test | RUN | 0.139559 | 0.718609 | 0.578352 | 0.001204 | 0.001281 | 0.001133 |
| explicit_inst_flat_set_test.test | RUN | 3.619186 | 22.809485 | 13.275885 | 0.001223 | 0.001204 | 0.001046 |
| explicit_inst_flat_map_test.test | RUN | 4.007143 | 24.011703 | 15.128118 | 0.001129 | 0.001231 | 0.001132 |
| explicit_inst_devector_test.test | RUN | 0.467915 | 2.828251 | 1.913096 | 0.001206 | 0.001303 | 0.001050 |
| explicit_inst_deque_test.test | RUN | 0.456487 | 3.034126 | 2.079328 | 0.001260 | 0.001161 | 0.001082 |
| devector_test.test | RUN | 7.325104 | 38.477361 | 27.176734 | 0.003023 | 0.003049 | 0.003618 |
| devector_options_test.test | RUN | 0.287462 | 1.661875 | 1.042384 | 0.001657 | 0.001536 | 0.001380 |
| deque_test.test | RUN | 4.242390 | 19.429029 | 14.079495 | 0.363468 | 0.364383 | 0.440657 |
| deque_options_test.test | RUN | 0.211278 | 0.604623 | 0.750358 | 0.001243 | 0.001210 | 0.001176 |
| copy_move_algo_test.test | RUN | 0.202652 | 0.723295 | 0.638784 | 0.001535 | 0.001330 | 0.001448 |
| common_iterator_test.test | RUN | 0.013421 | 0.035023 | 0.035716 | 0.000487 | 0.000519 | 0.001104 |
| boost_iterator_comp_test.test | RUN | 0.279355 | 0.880881 | 1.007565 | 0.001130 | 0.001311 | 0.001074 |
| allocator_traits_test.test | RUN | 0.158701 | 0.375784 | 0.445274 | 0.001298 | 0.001237 | 0.001094 |
| alloc_full_test.test | RUN | 0.180887 | 0.800096 | 0.714834 | 0.004013 | 0.003960 | 0.004129 |
| alloc_basic_test.test | RUN | 0.151091 | 0.575110 | 0.506443 | 0.001195 | 0.001410 | 0.001222 |
| adaptive_pool_test.test | RUN | 2.569098 | 12.948363 | 9.683919 | 0.008409 | 0.007960 | 0.008574 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 1.007×, 1.007× | 0.995× |
| clang | 1.061× | 1.061×, 1.061× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008908s | 0.008136s | 0.009177s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000801s | 0.000806s | 0.000792s | byte equality observed |
| alloc_full_test.test | 8 | 0.002703s | 0.002723s | 0.002859s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000763s | 0.000755s | 0.000765s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000776s | 0.000772s | 0.000775s | byte equality observed |
| common_iterator_test.test | 10 | 0.000364s | 0.000366s | 0.000765s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001169s | 0.000886s | 0.001007s | byte equality observed |
| deque_options_test.test | 10 | 0.000824s | 0.000829s | 0.000809s | byte equality observed |
| deque_test.test | 1 | 0.370103s | 0.372854s | 0.444951s | byte equality observed |
| devector_options_test.test | 10 | 0.000878s | 0.000834s | 0.000837s | byte equality observed |
| devector_test.test | 5 | 0.002887s | 0.002807s | 0.003624s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000710s | 0.000709s | 0.000715s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000706s | 0.000708s | 0.000716s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000716s | 0.000718s | 0.000715s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000714s | 0.000725s | 0.000724s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000705s | 0.000715s | 0.000704s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000708s | 0.000714s | 0.000723s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000717s | 0.000723s | 0.000712s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000710s | 0.000707s | 0.000723s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000717s | 0.000715s | 0.000718s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000715s | 0.000730s | 0.000715s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000696s | 0.000701s | 0.000711s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000710s | 0.000721s | 0.000714s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000713s | 0.000716s | 0.000717s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005703s | 0.005340s | 0.005397s | byte equality observed |
| flat_map_test.test | 4 | 0.006186s | 0.005716s | 0.005509s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005558s | 0.005020s | 0.005292s | byte equality observed |
| flat_set_test.test | 4 | 0.005433s | 0.004840s | 0.005182s | byte equality observed |
| flat_tree_test.test | 10 | 0.000716s | 0.000719s | 0.000716s | byte equality observed |
| global_resource_test.test | 10 | 0.000749s | 0.000762s | 0.000739s | byte equality observed |
| hub_api_test.test | 8 | 0.002383s | 0.002234s | 0.002154s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000736s | 0.000733s | 0.000721s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.049195s | 0.052103s | 0.049790s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000737s | 0.000741s | 0.000754s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000764s | 0.000756s | 0.000761s | byte equality observed |
| hub_sort_test.test | 1 | 0.428589s | 0.437900s | 0.409614s | byte equality observed |
| hub_stability_test.test | 10 | 0.000950s | 0.000939s | 0.000961s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000732s | 0.000740s | 0.000724s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000749s | 0.000740s | 0.000763s | byte equality observed |
| is_constructible_test.test | 10 | 0.000323s | 0.000329s | 0.000721s | byte equality observed |
| list_test.test | 2 | 0.015446s | 0.015430s | 0.015985s | byte equality observed |
| map_test.test | 3 | 0.007572s | 0.007305s | 0.007220s | byte equality observed |
| memory_resource_test.test | 10 | 0.000726s | 0.000732s | 0.000736s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000759s | 0.000751s | 0.000759s | byte equality observed |
| nest_api_test.test | 10 | 0.001655s | 0.001622s | 0.001641s | byte equality observed |
| nest_test.test | 10 | 0.000765s | 0.000761s | 0.000777s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001107s | 0.001091s | 0.001107s | byte equality observed |
| node_allocator_test.test | 3 | 0.006622s | 0.006553s | 0.006706s | byte equality observed |
| node_handle_test.test | 10 | 0.000734s | 0.000742s | 0.000743s | byte equality observed |
| null_iterators_test.test | 10 | 0.000734s | 0.000740s | 0.000762s | byte equality observed |
| pair_test.test | 10 | 0.000741s | 0.000727s | 0.000750s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000705s | 0.000715s | 0.000735s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000708s | 0.000723s | 0.000738s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000732s | 0.000724s | 0.000728s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000724s | 0.000720s | 0.000739s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000741s | 0.000730s | 0.000749s | byte equality observed |
| pmr_list_test.test | 10 | 0.000717s | 0.000738s | 0.000746s | byte equality observed |
| pmr_map_test.test | 10 | 0.000728s | 0.000729s | 0.000739s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000738s | 0.000738s | 0.000751s | byte equality observed |
| pmr_set_test.test | 10 | 0.000729s | 0.000729s | 0.000744s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000726s | 0.000723s | 0.000741s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000740s | 0.000723s | 0.000755s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000736s | 0.000731s | 0.000751s | byte equality observed |
| pmr_string_test.test | 10 | 0.000354s | 0.000342s | 0.000784s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000353s | 0.000350s | 0.000774s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000767s | 0.000750s | 0.000789s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000762s | 0.000761s | 0.000784s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000754s | 0.000747s | 0.000784s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000746s | 0.000735s | 0.000779s | byte equality observed |
| segtor_options_test.test | 10 | 0.000801s | 0.000771s | 0.000816s | byte equality observed |
| segtor_test.test | 1 | 0.462258s | 0.463074s | 0.496395s | byte equality observed |
| set_test.test | 2 | 0.010653s | 0.009463s | 0.010297s | byte equality observed |
| slist_test.test | 2 | 0.016223s | 0.015951s | 0.015959s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000829s | 0.000812s | 0.000807s | byte equality observed |
| small_vector_test.test | 7 | 0.001643s | 0.001584s | 0.002730s | byte equality observed |
| stable_vector_test.test | 1 | 0.027558s | 0.028000s | 0.028501s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000778s | 0.000761s | 0.000795s | byte equality observed |
| static_vector_test.test | 10 | 0.001027s | 0.000971s | 0.001014s | byte equality observed |
| string_options_test.test | 10 | 0.000757s | 0.000781s | 0.000774s | byte equality observed |
| string_test.test | 3 | 0.009152s | 0.008959s | 0.009288s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000730s | 0.000741s | 0.000734s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000759s | 0.000766s | 0.000766s | byte equality observed |
| throw_exception_test.test | 10 | 0.000715s | 0.000732s | 0.000710s | byte equality observed |
| tree_test.test | 10 | 0.000718s | 0.000726s | 0.000723s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000769s | 0.000776s | 0.000776s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000726s | 0.000716s | 0.000718s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000341s | 0.000352s | 0.000702s | byte equality observed |
| vector_options_test.test | 10 | 0.000836s | 0.000840s | 0.000834s | byte equality observed |
| vector_test.test | 5 | 0.002832s | 0.002945s | 0.003907s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
