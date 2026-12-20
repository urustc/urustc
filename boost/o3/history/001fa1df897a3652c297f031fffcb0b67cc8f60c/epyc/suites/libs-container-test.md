# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 8.579354 | 43.596850 | 39.788586 | 0.007374 | 0.006432 | 0.009634 |
| vector_options_test.test | RUN | 0.479003 | 2.052936 | 1.868463 | 0.002509 | 0.002193 | 0.002481 |
| uses_allocator_test.test | RUN | 0.087631 | 0.172992 | 0.251589 | 0.000708 | 0.000891 | 0.002088 |
| uses_allocator_construction_test.test | RUN | 0.262913 | 0.653959 | 0.820775 | 0.001972 | 0.001642 | 0.002148 |
| unsynchronized_pool_resource_test.test | RUN | 0.330998 | 1.875608 | 1.015729 | 0.002293 | 0.002258 | 0.002174 |
| tree_test.test | RUN | 1.282539 | 6.564727 | 5.922279 | 0.002007 | 0.002261 | 0.002185 |
| throw_exception_test.test | RUN | 0.190251 | 0.402819 | 0.547810 | 0.001942 | 0.002246 | 0.002222 |
| synchronized_pool_resource_test.test | RUN | 0.334453 | 1.922038 | 1.137986 | 0.002181 | 0.002326 | 0.002080 |
| string_view_compat_test.test | RUN | 0.552670 | 3.842158 | 2.236047 | 0.001858 | 0.002158 | 0.002144 |
| string_test.test | RUN | 2.267495 | 13.956923 | 10.890516 | 0.022117 | 0.021195 | 0.022805 |
| string_options_test.test | RUN | 0.416037 | 3.018288 | 1.833061 | 0.002266 | 0.002290 | 0.001938 |
| static_vector_test.test | RUN | 2.187975 | 11.535679 | 10.917276 | 0.002749 | 0.002931 | 0.002875 |
| static_vector_options_test.test | RUN | 0.305972 | 0.817184 | 1.103036 | 0.002282 | 0.001953 | 0.002271 |
| stable_vector_test.test | RUN | 4.845433 | 23.461050 | 20.240350 | 0.035746 | 0.037115 | 0.039120 |
| small_vector_test.test | RUN | 3.447549 | 16.564615 | 14.598669 | 0.004528 | 0.004098 | 0.007271 |
| small_vector_options_test.test | RUN | 0.527466 | 2.037679 | 2.098362 | 0.002792 | 0.002212 | 0.001972 |
| slist_test.test | RUN | 2.995366 | 14.895035 | 13.267617 | 0.033661 | 0.033806 | 0.034223 |
| set_test.test | RUN | 4.467431 | 28.384392 | 23.938028 | 0.019898 | 0.018619 | 0.019758 |
| segtor_test.test | RUN | 6.145356 | 30.926570 | 26.101986 | 0.940088 | 0.906806 | 0.891581 |
| segtor_options_test.test | RUN | 0.345804 | 0.896637 | 1.296925 | 0.002289 | 0.002244 | 0.002059 |
| scoped_allocator_usage_test.test | RUN | 1.141609 | 4.678469 | 4.722299 | 0.002152 | 0.002106 | 0.002143 |
| scoped_allocator_adaptor_test.test | RUN | 0.544511 | 1.293173 | 2.219884 | 0.002168 | 0.002126 | 0.002148 |
| resource_adaptor_test.test | RUN | 0.279310 | 0.827550 | 0.975569 | 0.002010 | 0.002084 | 0.002349 |
| polymorphic_allocator_test.test | RUN | 0.247443 | 0.664578 | 0.795043 | 0.002141 | 0.002074 | 0.002106 |
| pmr_vector_test.test | RUN | 0.127239 | 0.264327 | 0.443447 | 0.000890 | 0.001040 | 0.001940 |
| pmr_string_test.test | RUN | 0.271346 | 0.544397 | 0.824419 | 0.000968 | 0.000919 | 0.002016 |
| pmr_stable_vector_test.test | RUN | 0.276528 | 0.843046 | 1.095683 | 0.001956 | 0.002054 | 0.002152 |
| pmr_small_vector_test.test | RUN | 0.163279 | 0.345023 | 0.553280 | 0.002079 | 0.001958 | 0.002207 |
| pmr_slist_test.test | RUN | 0.214411 | 1.066413 | 1.064428 | 0.001547 | 0.002108 | 0.001820 |
| pmr_set_test.test | RUN | 0.242135 | 0.583385 | 0.878334 | 0.001952 | 0.002157 | 0.001987 |
| pmr_nest_test.test | RUN | 0.200313 | 0.408662 | 0.618030 | 0.001873 | 0.002066 | 0.002071 |
| pmr_map_test.test | RUN | 0.259108 | 0.609513 | 0.874200 | 0.002011 | 0.002172 | 0.002279 |
| pmr_list_test.test | RUN | 0.169788 | 0.364857 | 0.553113 | 0.001918 | 0.002041 | 0.002084 |
| pmr_hub_test.test | RUN | 0.237650 | 0.529937 | 0.724103 | 0.002074 | 0.002174 | 0.002081 |
| pmr_flat_set_test.test | RUN | 0.192649 | 0.398851 | 0.615741 | 0.001846 | 0.002006 | 0.002152 |
| pmr_flat_map_test.test | RUN | 0.227668 | 0.460507 | 0.723279 | 0.002117 | 0.001894 | 0.001745 |
| pmr_devector_test.test | RUN | 0.141996 | 0.383754 | 0.527625 | 0.001611 | 0.001859 | 0.002086 |
| pmr_deque_test.test | RUN | 0.150784 | 0.322960 | 0.544032 | 0.001896 | 0.002209 | 0.002120 |
| pair_test.test | RUN | 0.371466 | 0.825738 | 1.246218 | 0.002086 | 0.002172 | 0.002258 |
| null_iterators_test.test | RUN | 0.558757 | 1.534765 | 2.081436 | 0.002199 | 0.001981 | 0.002064 |
| node_handle_test.test | RUN | 0.253516 | 1.896807 | 0.851744 | 0.002082 | 0.002154 | 0.002198 |
| node_allocator_test.test | RUN | 3.439401 | 18.170566 | 16.620630 | 0.013704 | 0.011956 | 0.013336 |
| new_delete_resource_test.test | RUN | 0.315213 | 1.140875 | 1.075481 | 0.003022 | 0.002995 | 0.002774 |
| nest_test.test | RUN | 0.752223 | 5.097722 | 3.798741 | 0.001939 | 0.002274 | 0.002139 |
| nest_api_test.test | RUN | 1.282904 | 9.583431 | 7.001440 | 0.003815 | 0.003427 | 0.003330 |
| monotonic_buffer_resource_test.test | RUN | 0.323831 | 2.049726 | 1.150974 | 0.002440 | 0.002142 | 0.002062 |
| memory_resource_test.test | RUN | 0.197688 | 0.581775 | 0.663189 | 0.002188 | 0.002252 | 0.002122 |
| map_test.test | RUN | 6.318747 | 30.995335 | 35.273129 | 0.014362 | 0.013501 | 0.014321 |
| list_test.test | RUN | 3.297474 | 15.965338 | 14.474401 | 0.033423 | 0.033047 | 0.035121 |
| is_constructible_test.test | RUN | 0.127722 | 0.229013 | 0.403056 | 0.001027 | 0.000867 | 0.002134 |
| insert_vs_emplace_test.test | RUN | 0.383590 | 1.361601 | 2.190596 | 0.002200 | 0.002257 | 0.002093 |
| hub_uses_allocator_test.test | RUN | 0.424323 | 1.171632 | 1.554469 | 0.002072 | 0.002197 | 0.002218 |
| hub_stability_test.test | RUN | 0.815169 | 5.171471 | 4.883250 | 0.002594 | 0.002508 | 0.002410 |
| hub_sort_test.test | RUN | 0.523178 | 2.410218 | 2.390046 | 0.650294 | 0.633149 | 0.614806 |
| hub_pocxx_test.test | RUN | 0.484119 | 2.814775 | 1.841195 | 0.001909 | 0.002242 | 0.001922 |
| hub_new_extended_alignment_test.test | RUN | 0.288279 | 0.844233 | 0.952116 | 0.002002 | 0.002029 | 0.002187 |
| hub_exception_safety_test.test | RUN | 1.035479 | 6.554437 | 5.100369 | 0.115507 | 0.117961 | 0.109286 |
| hub_empty_sort_test.test | RUN | 0.323852 | 0.815973 | 1.137649 | 0.002282 | 0.002212 | 0.002220 |
| hub_api_test.test | RUN | 3.345046 | 26.874791 | 16.264422 | 0.004808 | 0.004782 | 0.004615 |
| global_resource_test.test | RUN | 0.186894 | 0.547575 | 0.599961 | 0.002130 | 0.002272 | 0.002355 |
| flat_tree_test.test | RUN | 5.761363 | 39.814699 | 28.471334 | 0.002082 | 0.001948 | 0.002195 |
| flat_set_test.test | RUN | 7.087803 | 50.496598 | 37.711536 | 0.010968 | 0.010020 | 0.010525 |
| flat_set_adaptor_test.test | RUN | 5.405571 | 44.898431 | 29.675847 | 0.010698 | 0.010126 | 0.010879 |
| flat_map_test.test | RUN | 11.224802 | 75.381057 | 61.269506 | 0.011879 | 0.011831 | 0.011300 |
| flat_map_adaptor_test.test | RUN | 7.533194 | 55.241402 | 43.517935 | 0.010870 | 0.010601 | 0.010692 |
| explicit_inst_vector_test.test | RUN | 1.183952 | 7.411950 | 6.591509 | 0.002174 | 0.001842 | 0.002058 |
| explicit_inst_string_test.test | RUN | 1.621217 | 13.065239 | 8.753544 | 0.002014 | 0.002108 | 0.001731 |
| explicit_inst_static_vector_test.test | RUN | 0.173337 | 0.475888 | 0.674562 | 0.002016 | 0.002065 | 0.002054 |
| explicit_inst_stable_vector_test.test | RUN | 0.982013 | 4.732437 | 4.170221 | 0.002152 | 0.002160 | 0.002014 |
| explicit_inst_small_vector_test.test | RUN | 0.826553 | 4.280788 | 3.992085 | 0.002188 | 0.002229 | 0.001992 |
| explicit_inst_slist_test.test | RUN | 0.671719 | 3.859464 | 3.068904 | 0.002230 | 0.001975 | 0.001967 |
| explicit_inst_set_test.test | RUN | 0.895247 | 4.398752 | 3.645232 | 0.002214 | 0.002125 | 0.001979 |
| explicit_inst_map_test.test | RUN | 0.973690 | 4.680433 | 3.992559 | 0.001968 | 0.001933 | 0.002129 |
| explicit_inst_list_test.test | RUN | 0.236159 | 1.079556 | 1.009193 | 0.002140 | 0.002158 | 0.001970 |
| explicit_inst_flat_set_test.test | RUN | 4.835567 | 33.794540 | 22.476321 | 0.002090 | 0.002197 | 0.001992 |
| explicit_inst_flat_map_test.test | RUN | 5.338338 | 34.939763 | 25.873034 | 0.002100 | 0.001712 | 0.002068 |
| explicit_inst_devector_test.test | RUN | 0.691839 | 4.291376 | 3.296629 | 0.002118 | 0.002048 | 0.002088 |
| explicit_inst_deque_test.test | RUN | 0.707165 | 4.576273 | 3.542908 | 0.002118 | 0.002149 | 0.001930 |
| devector_test.test | RUN | 9.307769 | 49.400414 | 43.380069 | 0.004206 | 0.004192 | 0.005392 |
| devector_options_test.test | RUN | 0.433650 | 2.537719 | 1.891051 | 0.002562 | 0.002227 | 0.002406 |
| deque_test.test | RUN | 5.571117 | 34.179512 | 26.889653 | 0.425767 | 0.426638 | 0.547192 |
| deque_options_test.test | RUN | 0.357626 | 0.993604 | 1.461219 | 0.002038 | 0.002372 | 0.002062 |
| copy_move_algo_test.test | RUN | 0.331622 | 1.155087 | 1.235269 | 0.002383 | 0.002347 | 0.002230 |
| common_iterator_test.test | RUN | 0.025827 | 0.063523 | 0.062243 | 0.000908 | 0.000956 | 0.002072 |
| boost_iterator_comp_test.test | RUN | 0.480380 | 1.412823 | 1.882950 | 0.002085 | 0.002115 | 0.002176 |
| allocator_traits_test.test | RUN | 0.288174 | 0.645054 | 0.979384 | 0.002066 | 0.002126 | 0.002142 |
| alloc_full_test.test | RUN | 0.303110 | 1.287761 | 1.259548 | 0.006127 | 0.006325 | 0.006433 |
| alloc_basic_test.test | RUN | 0.259000 | 0.893488 | 1.008399 | 0.002064 | 0.002226 | 0.002298 |
| adaptive_pool_test.test | RUN | 3.178896 | 19.704038 | 10.598389 | 0.013128 | 0.016938 | 0.019805 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.973× | 0.978×, 0.967× | 0.994× |
| clang | 1.026× | 1.034×, 1.017× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.013806s | 0.012181s | 0.013685s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001270s | 0.001299s | 0.001258s | byte equality observed |
| alloc_full_test.test | 6 | 0.003870s | 0.003872s | 0.003961s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001191s | 0.001191s | 0.001171s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001236s | 0.001244s | 0.001200s | byte equality observed |
| common_iterator_test.test | 10 | 0.000593s | 0.000597s | 0.001238s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001440s | 0.001402s | 0.001393s | byte equality observed |
| deque_options_test.test | 10 | 0.001279s | 0.001255s | 0.001272s | byte equality observed |
| deque_test.test | 1 | 0.482090s | 0.479033s | 0.585671s | byte equality observed |
| devector_options_test.test | 10 | 0.001421s | 0.001341s | 0.001274s | byte equality observed |
| devector_test.test | 4 | 0.003804s | 0.003723s | 0.004963s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.001157s | 0.001128s | 0.001158s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.001125s | 0.001110s | 0.001109s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.001126s | 0.001146s | 0.001109s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.001133s | 0.001127s | 0.001110s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.001118s | 0.001104s | 0.001115s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.001126s | 0.001117s | 0.001150s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.001129s | 0.001115s | 0.001180s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.001132s | 0.001111s | 0.001143s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.001130s | 0.001120s | 0.001125s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.001120s | 0.001128s | 0.001131s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.001103s | 0.001121s | 0.001108s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.001112s | 0.001136s | 0.001142s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.001121s | 0.001134s | 0.001135s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.007162s | 0.006865s | 0.007061s | byte equality observed |
| flat_map_test.test | 3 | 0.007714s | 0.007549s | 0.007403s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007404s | 0.006764s | 0.007362s | byte equality observed |
| flat_set_test.test | 3 | 0.007219s | 0.006445s | 0.007223s | byte equality observed |
| flat_tree_test.test | 10 | 0.001182s | 0.001194s | 0.001195s | byte equality observed |
| global_resource_test.test | 10 | 0.001165s | 0.001191s | 0.001174s | byte equality observed |
| hub_api_test.test | 6 | 0.003084s | 0.002787s | 0.002695s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.001164s | 0.001155s | 0.001153s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.078395s | 0.083202s | 0.077919s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001255s | 0.001273s | 0.001187s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001259s | 0.001257s | 0.001163s | byte equality observed |
| hub_sort_test.test | 1 | 0.528628s | 0.521079s | 0.500045s | byte equality observed |
| hub_stability_test.test | 10 | 0.001409s | 0.001438s | 0.001516s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.001134s | 0.001130s | 0.001174s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001176s | 0.001185s | 0.001189s | byte equality observed |
| is_constructible_test.test | 10 | 0.000554s | 0.000559s | 0.001122s | byte equality observed |
| list_test.test | 1 | 0.021598s | 0.021140s | 0.021559s | byte equality observed |
| map_test.test | 2 | 0.009694s | 0.009703s | 0.009504s | byte equality observed |
| memory_resource_test.test | 10 | 0.001205s | 0.001228s | 0.001229s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001167s | 0.001192s | 0.001183s | byte equality observed |
| nest_api_test.test | 9 | 0.001966s | 0.001993s | 0.002034s | byte equality observed |
| nest_test.test | 10 | 0.001196s | 0.001195s | 0.001216s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001760s | 0.001742s | 0.001763s | byte equality observed |
| node_allocator_test.test | 3 | 0.009317s | 0.008823s | 0.009130s | byte equality observed |
| node_handle_test.test | 10 | 0.001193s | 0.001220s | 0.001249s | byte equality observed |
| null_iterators_test.test | 10 | 0.001162s | 0.001157s | 0.001173s | byte equality observed |
| pair_test.test | 10 | 0.001163s | 0.001139s | 0.001154s | byte equality observed |
| pmr_deque_test.test | 10 | 0.001132s | 0.001125s | 0.001156s | byte equality observed |
| pmr_devector_test.test | 10 | 0.001133s | 0.001123s | 0.001148s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.001124s | 0.001149s | 0.001140s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.001131s | 0.001156s | 0.001138s | byte equality observed |
| pmr_hub_test.test | 10 | 0.001154s | 0.001124s | 0.001143s | byte equality observed |
| pmr_list_test.test | 10 | 0.001134s | 0.001136s | 0.001144s | byte equality observed |
| pmr_map_test.test | 10 | 0.001144s | 0.001125s | 0.001143s | byte equality observed |
| pmr_nest_test.test | 10 | 0.001135s | 0.001154s | 0.001136s | byte equality observed |
| pmr_set_test.test | 10 | 0.001139s | 0.001127s | 0.001149s | byte equality observed |
| pmr_slist_test.test | 10 | 0.001129s | 0.001121s | 0.001193s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.001134s | 0.001120s | 0.001230s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.001141s | 0.001140s | 0.001234s | byte equality observed |
| pmr_string_test.test | 10 | 0.000564s | 0.000563s | 0.001210s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000566s | 0.000554s | 0.001251s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001224s | 0.001247s | 0.001164s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001178s | 0.001187s | 0.001260s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001231s | 0.001239s | 0.001249s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001263s | 0.001241s | 0.001218s | byte equality observed |
| segtor_options_test.test | 10 | 0.001223s | 0.001225s | 0.001251s | byte equality observed |
| segtor_test.test | 1 | 0.488163s | 0.449445s | 0.444793s | byte equality observed |
| set_test.test | 2 | 0.013440s | 0.013065s | 0.013487s | byte equality observed |
| slist_test.test | 1 | 0.020745s | 0.020699s | 0.020849s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001401s | 0.001327s | 0.001356s | byte equality observed |
| small_vector_test.test | 5 | 0.002526s | 0.002442s | 0.004221s | byte equality observed |
| stable_vector_test.test | 1 | 0.029508s | 0.030044s | 0.031187s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001307s | 0.001286s | 0.001301s | byte equality observed |
| static_vector_test.test | 10 | 0.001539s | 0.001494s | 0.001550s | byte equality observed |
| string_options_test.test | 10 | 0.001198s | 0.001214s | 0.001191s | byte equality observed |
| string_test.test | 2 | 0.014746s | 0.015479s | 0.015114s | byte equality observed |
| string_view_compat_test.test | 10 | 0.001213s | 0.001221s | 0.001202s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001227s | 0.001242s | 0.001211s | byte equality observed |
| throw_exception_test.test | 10 | 0.001133s | 0.001142s | 0.001107s | byte equality observed |
| tree_test.test | 10 | 0.001126s | 0.001167s | 0.001104s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001198s | 0.001255s | 0.001192s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.001119s | 0.001134s | 0.001119s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000556s | 0.000564s | 0.001095s | byte equality observed |
| vector_options_test.test | 10 | 0.001381s | 0.001343s | 0.001294s | byte equality observed |
| vector_test.test | 4 | 0.004025s | 0.003920s | 0.005692s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
