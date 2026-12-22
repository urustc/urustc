# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 8.600549 | 41.943054 | 39.145232 | 0.007485 | 0.006742 | 0.009844 |
| vector_options_test.test | RUN | 0.464756 | 1.977308 | 1.759402 | 0.002346 | 0.002178 | 0.002226 |
| uses_allocator_test.test | RUN | 0.084855 | 0.168037 | 0.242701 | 0.000906 | 0.000859 | 0.002050 |
| uses_allocator_construction_test.test | RUN | 0.249871 | 0.625943 | 0.877190 | 0.001925 | 0.002000 | 0.002054 |
| unsynchronized_pool_resource_test.test | RUN | 0.325712 | 1.847183 | 1.160549 | 0.002084 | 0.002058 | 0.002220 |
| tree_test.test | RUN | 1.269101 | 6.396105 | 5.737298 | 0.001873 | 0.001956 | 0.001820 |
| throw_exception_test.test | RUN | 0.156681 | 0.348285 | 0.603600 | 0.002058 | 0.001957 | 0.002106 |
| synchronized_pool_resource_test.test | RUN | 0.303825 | 1.817441 | 1.135351 | 0.001940 | 0.002190 | 0.002168 |
| string_view_compat_test.test | RUN | 0.516913 | 3.596966 | 2.182683 | 0.001958 | 0.002132 | 0.002146 |
| string_test.test | RUN | 2.356089 | 13.498160 | 10.948247 | 0.022106 | 0.021884 | 0.022232 |
| string_options_test.test | RUN | 0.402888 | 2.961002 | 1.646430 | 0.002188 | 0.002232 | 0.002214 |
| static_vector_test.test | RUN | 2.157522 | 11.178583 | 10.754025 | 0.002796 | 0.002744 | 0.002817 |
| static_vector_options_test.test | RUN | 0.296903 | 0.780252 | 1.057268 | 0.002234 | 0.002266 | 0.002133 |
| stable_vector_test.test | RUN | 4.908917 | 22.582578 | 20.076095 | 0.039554 | 0.036574 | 0.038952 |
| small_vector_test.test | RUN | 3.477580 | 16.042761 | 14.470512 | 0.004590 | 0.003916 | 0.007121 |
| small_vector_options_test.test | RUN | 0.495171 | 2.005117 | 2.039012 | 0.002303 | 0.002291 | 0.001842 |
| slist_test.test | RUN | 2.955691 | 14.355046 | 13.026668 | 0.032374 | 0.034115 | 0.033095 |
| set_test.test | RUN | 4.429967 | 27.357542 | 23.559547 | 0.020241 | 0.017416 | 0.019667 |
| segtor_test.test | RUN | 6.271895 | 29.522887 | 25.990132 | 1.047414 | 0.907502 | 0.897142 |
| segtor_options_test.test | RUN | 0.373618 | 0.869817 | 1.232414 | 0.001964 | 0.002092 | 0.002106 |
| scoped_allocator_usage_test.test | RUN | 1.094886 | 4.451993 | 4.563789 | 0.001890 | 0.002008 | 0.001877 |
| scoped_allocator_adaptor_test.test | RUN | 0.607228 | 1.313370 | 2.247275 | 0.002052 | 0.001846 | 0.002070 |
| resource_adaptor_test.test | RUN | 0.262885 | 0.809934 | 0.951541 | 0.001940 | 0.002087 | 0.002047 |
| polymorphic_allocator_test.test | RUN | 0.221348 | 0.636404 | 0.826884 | 0.001746 | 0.001923 | 0.002090 |
| pmr_vector_test.test | RUN | 0.127752 | 0.253129 | 0.419097 | 0.000702 | 0.000855 | 0.001806 |
| pmr_string_test.test | RUN | 0.252783 | 0.532489 | 0.835216 | 0.000826 | 0.000870 | 0.002026 |
| pmr_stable_vector_test.test | RUN | 0.256751 | 0.802211 | 1.052701 | 0.001774 | 0.002076 | 0.001770 |
| pmr_small_vector_test.test | RUN | 0.149555 | 0.334179 | 0.534171 | 0.001776 | 0.001914 | 0.002007 |
| pmr_slist_test.test | RUN | 0.207275 | 1.043394 | 0.994778 | 0.001848 | 0.002175 | 0.001886 |
| pmr_set_test.test | RUN | 0.230331 | 0.562255 | 0.851845 | 0.001764 | 0.001747 | 0.002007 |
| pmr_nest_test.test | RUN | 0.179839 | 0.403061 | 0.506188 | 0.001710 | 0.001914 | 0.001827 |
| pmr_map_test.test | RUN | 0.240242 | 0.586100 | 0.779438 | 0.001780 | 0.002014 | 0.002004 |
| pmr_list_test.test | RUN | 0.167414 | 0.374305 | 0.537450 | 0.001792 | 0.002028 | 0.001842 |
| pmr_hub_test.test | RUN | 0.230690 | 0.486505 | 0.740624 | 0.001658 | 0.002178 | 0.001526 |
| pmr_flat_set_test.test | RUN | 0.179480 | 0.392682 | 0.642130 | 0.001896 | 0.001779 | 0.001638 |
| pmr_flat_map_test.test | RUN | 0.215812 | 0.443910 | 0.724905 | 0.001794 | 0.001991 | 0.002025 |
| pmr_devector_test.test | RUN | 0.136122 | 0.384765 | 0.555863 | 0.001692 | 0.001836 | 0.001588 |
| pmr_deque_test.test | RUN | 0.142596 | 0.314646 | 0.527142 | 0.002046 | 0.001826 | 0.002054 |
| pair_test.test | RUN | 0.361409 | 0.806323 | 1.229072 | 0.001949 | 0.002129 | 0.002068 |
| null_iterators_test.test | RUN | 0.526841 | 1.485405 | 2.015098 | 0.002076 | 0.001981 | 0.002054 |
| node_handle_test.test | RUN | 0.244007 | 1.828951 | 0.842352 | 0.002056 | 0.002140 | 0.002114 |
| node_allocator_test.test | RUN | 3.636966 | 17.628730 | 16.331623 | 0.013322 | 0.013488 | 0.014046 |
| new_delete_resource_test.test | RUN | 0.270375 | 1.115350 | 1.152844 | 0.002564 | 0.003106 | 0.002974 |
| nest_test.test | RUN | 0.742369 | 4.853180 | 3.458800 | 0.002080 | 0.002044 | 0.001818 |
| nest_api_test.test | RUN | 1.172988 | 9.436594 | 7.099241 | 0.003232 | 0.003145 | 0.002907 |
| monotonic_buffer_resource_test.test | RUN | 0.311391 | 1.969551 | 0.968862 | 0.001795 | 0.002218 | 0.001876 |
| memory_resource_test.test | RUN | 0.184456 | 0.515029 | 0.642535 | 0.001855 | 0.001796 | 0.001774 |
| map_test.test | RUN | 6.243040 | 29.934117 | 33.892758 | 0.014581 | 0.013439 | 0.014028 |
| list_test.test | RUN | 3.262832 | 15.571447 | 14.319023 | 0.033658 | 0.034274 | 0.033817 |
| is_constructible_test.test | RUN | 0.111334 | 0.218394 | 0.370443 | 0.000886 | 0.000934 | 0.002096 |
| insert_vs_emplace_test.test | RUN | 0.360912 | 1.342315 | 1.993433 | 0.002025 | 0.002086 | 0.002137 |
| hub_uses_allocator_test.test | RUN | 0.379014 | 1.116657 | 1.473624 | 0.002088 | 0.001878 | 0.001982 |
| hub_stability_test.test | RUN | 0.784287 | 5.058848 | 4.792374 | 0.002547 | 0.002346 | 0.002451 |
| hub_sort_test.test | RUN | 0.476754 | 2.317486 | 2.318037 | 0.643152 | 0.629496 | 0.619470 |
| hub_pocxx_test.test | RUN | 0.490057 | 2.685470 | 1.765478 | 0.002054 | 0.001938 | 0.001842 |
| hub_new_extended_alignment_test.test | RUN | 0.272986 | 0.821590 | 0.970145 | 0.002197 | 0.001766 | 0.001961 |
| hub_exception_safety_test.test | RUN | 1.112633 | 6.284470 | 4.640468 | 0.109046 | 0.116671 | 0.115411 |
| hub_empty_sort_test.test | RUN | 0.293814 | 0.747646 | 1.189707 | 0.002090 | 0.001851 | 0.001906 |
| hub_api_test.test | RUN | 3.233901 | 25.481017 | 14.895913 | 0.004756 | 0.004485 | 0.004206 |
| global_resource_test.test | RUN | 0.174296 | 0.522263 | 0.644862 | 0.001908 | 0.002052 | 0.002089 |
| flat_tree_test.test | RUN | 5.737080 | 38.447968 | 27.548329 | 0.002009 | 0.002046 | 0.002098 |
| flat_set_test.test | RUN | 7.031038 | 48.954865 | 36.183261 | 0.010555 | 0.009955 | 0.010551 |
| flat_set_adaptor_test.test | RUN | 5.431330 | 42.708864 | 28.172233 | 0.010764 | 0.010327 | 0.010751 |
| flat_map_test.test | RUN | 11.107336 | 71.491127 | 59.127710 | 0.011718 | 0.011222 | 0.010823 |
| flat_map_adaptor_test.test | RUN | 7.386063 | 52.476693 | 42.541461 | 0.010856 | 0.010797 | 0.010448 |
| explicit_inst_vector_test.test | RUN | 1.162140 | 7.349714 | 6.354191 | 0.001965 | 0.002023 | 0.002089 |
| explicit_inst_string_test.test | RUN | 1.573207 | 12.825030 | 8.525184 | 0.002018 | 0.002148 | 0.002072 |
| explicit_inst_static_vector_test.test | RUN | 0.162075 | 0.491379 | 0.658773 | 0.001894 | 0.002008 | 0.001959 |
| explicit_inst_stable_vector_test.test | RUN | 0.985542 | 4.636438 | 4.162185 | 0.001890 | 0.001952 | 0.001996 |
| explicit_inst_small_vector_test.test | RUN | 0.855424 | 4.180407 | 3.847988 | 0.002050 | 0.002077 | 0.001925 |
| explicit_inst_slist_test.test | RUN | 0.652074 | 3.769669 | 2.896905 | 0.002015 | 0.002062 | 0.001944 |
| explicit_inst_set_test.test | RUN | 0.865031 | 4.455193 | 3.650576 | 0.001938 | 0.002050 | 0.001972 |
| explicit_inst_map_test.test | RUN | 0.906090 | 4.592342 | 3.937547 | 0.002052 | 0.002136 | 0.001926 |
| explicit_inst_list_test.test | RUN | 0.218241 | 1.058855 | 0.965918 | 0.001870 | 0.001998 | 0.001827 |
| explicit_inst_flat_set_test.test | RUN | 4.743461 | 32.579181 | 21.233427 | 0.001989 | 0.002140 | 0.001879 |
| explicit_inst_flat_map_test.test | RUN | 5.286256 | 33.996201 | 24.234928 | 0.001951 | 0.002149 | 0.002107 |
| explicit_inst_devector_test.test | RUN | 0.677435 | 4.168304 | 3.208774 | 0.001900 | 0.002034 | 0.002122 |
| explicit_inst_deque_test.test | RUN | 0.691146 | 4.470904 | 3.500010 | 0.001964 | 0.001948 | 0.001863 |
| devector_test.test | RUN | 8.818390 | 51.100959 | 37.384311 | 0.004310 | 0.004273 | 0.005239 |
| devector_options_test.test | RUN | 0.430580 | 2.516750 | 1.814479 | 0.002491 | 0.002244 | 0.002124 |
| deque_test.test | RUN | 6.603600 | 31.054101 | 27.646409 | 0.778751 | 0.429456 | 0.542663 |
| deque_options_test.test | RUN | 0.353596 | 0.957179 | 1.419148 | 0.002174 | 0.002009 | 0.002147 |
| copy_move_algo_test.test | RUN | 0.325581 | 1.158215 | 1.293686 | 0.002172 | 0.002148 | 0.002060 |
| common_iterator_test.test | RUN | 0.025377 | 0.057688 | 0.065579 | 0.000742 | 0.000902 | 0.001741 |
| boost_iterator_comp_test.test | RUN | 0.465343 | 1.394824 | 1.818977 | 0.001968 | 0.002106 | 0.002058 |
| allocator_traits_test.test | RUN | 0.281493 | 0.608807 | 0.771220 | 0.001990 | 0.001920 | 0.002103 |
| alloc_full_test.test | RUN | 0.295991 | 1.241779 | 1.187285 | 0.006174 | 0.006271 | 0.006174 |
| alloc_basic_test.test | RUN | 0.249338 | 0.924329 | 0.956060 | 0.002223 | 0.002256 | 0.002072 |
| adaptive_pool_test.test | RUN | 3.475618 | 18.525146 | 16.240228 | 0.018785 | 0.017476 | 0.018994 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.975× | 0.978×, 0.972× | 1.021× |
| clang | 1.026× | 1.023×, 1.028× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.013349s | 0.012021s | 0.013601s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001227s | 0.001246s | 0.001277s | byte equality observed |
| alloc_full_test.test | 6 | 0.003836s | 0.003801s | 0.003943s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001162s | 0.001163s | 0.001156s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001234s | 0.001215s | 0.001198s | byte equality observed |
| common_iterator_test.test | 10 | 0.000580s | 0.000591s | 0.001235s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001443s | 0.001324s | 0.001361s | byte equality observed |
| deque_options_test.test | 10 | 0.001294s | 0.001271s | 0.001251s | byte equality observed |
| deque_test.test | 1 | 0.472027s | 0.480803s | 0.603019s | byte equality observed |
| devector_options_test.test | 10 | 0.001405s | 0.001274s | 0.001279s | byte equality observed |
| devector_test.test | 4 | 0.003699s | 0.003586s | 0.004899s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.001096s | 0.001106s | 0.001116s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.001090s | 0.001086s | 0.001130s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.001121s | 0.001104s | 0.001124s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.001115s | 0.001099s | 0.001121s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.001101s | 0.001084s | 0.001105s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.001099s | 0.001090s | 0.001116s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.001126s | 0.001095s | 0.001094s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.001128s | 0.001092s | 0.001107s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.001126s | 0.001094s | 0.001109s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.001110s | 0.001096s | 0.001108s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.001109s | 0.001086s | 0.001097s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.001119s | 0.001082s | 0.001108s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.001128s | 0.001083s | 0.001108s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.006982s | 0.006783s | 0.006872s | byte equality observed |
| flat_map_test.test | 3 | 0.007509s | 0.007292s | 0.007213s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007230s | 0.006513s | 0.007193s | byte equality observed |
| flat_set_test.test | 3 | 0.006977s | 0.006301s | 0.007121s | byte equality observed |
| flat_tree_test.test | 10 | 0.001128s | 0.001134s | 0.001148s | byte equality observed |
| global_resource_test.test | 10 | 0.001151s | 0.001145s | 0.001156s | byte equality observed |
| hub_api_test.test | 7 | 0.003013s | 0.002732s | 0.002682s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.001117s | 0.001111s | 0.001123s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.074480s | 0.081834s | 0.075676s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001275s | 0.001234s | 0.001155s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001233s | 0.001180s | 0.001128s | byte equality observed |
| hub_sort_test.test | 1 | 0.523313s | 0.522035s | 0.492977s | byte equality observed |
| hub_stability_test.test | 10 | 0.001384s | 0.001375s | 0.001520s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.001125s | 0.001106s | 0.001160s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001153s | 0.001133s | 0.001158s | byte equality observed |
| is_constructible_test.test | 10 | 0.000562s | 0.000514s | 0.001122s | byte equality observed |
| list_test.test | 1 | 0.021563s | 0.021228s | 0.021367s | byte equality observed |
| map_test.test | 2 | 0.009488s | 0.009518s | 0.009439s | byte equality observed |
| memory_resource_test.test | 10 | 0.001169s | 0.001161s | 0.001206s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001152s | 0.001136s | 0.001186s | byte equality observed |
| nest_api_test.test | 9 | 0.001923s | 0.001949s | 0.002024s | byte equality observed |
| nest_test.test | 10 | 0.001179s | 0.001165s | 0.001208s | byte equality observed |
| new_delete_resource_test.test | 9 | 0.001710s | 0.001695s | 0.001742s | byte equality observed |
| node_allocator_test.test | 3 | 0.008898s | 0.008823s | 0.008888s | byte equality observed |
| node_handle_test.test | 10 | 0.001171s | 0.001186s | 0.001191s | byte equality observed |
| null_iterators_test.test | 10 | 0.001153s | 0.001104s | 0.001151s | byte equality observed |
| pair_test.test | 10 | 0.001133s | 0.001102s | 0.001161s | byte equality observed |
| pmr_deque_test.test | 10 | 0.001127s | 0.001108s | 0.001126s | byte equality observed |
| pmr_devector_test.test | 10 | 0.001113s | 0.001103s | 0.001139s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.001117s | 0.001098s | 0.001134s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.001130s | 0.001116s | 0.001148s | byte equality observed |
| pmr_hub_test.test | 10 | 0.001119s | 0.001133s | 0.001144s | byte equality observed |
| pmr_list_test.test | 10 | 0.001113s | 0.001118s | 0.001135s | byte equality observed |
| pmr_map_test.test | 10 | 0.001124s | 0.001124s | 0.001132s | byte equality observed |
| pmr_nest_test.test | 10 | 0.001127s | 0.001133s | 0.001166s | byte equality observed |
| pmr_set_test.test | 10 | 0.001122s | 0.001132s | 0.001211s | byte equality observed |
| pmr_slist_test.test | 10 | 0.001109s | 0.001118s | 0.001216s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.001118s | 0.001114s | 0.001239s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.001139s | 0.001134s | 0.001214s | byte equality observed |
| pmr_string_test.test | 10 | 0.000553s | 0.000565s | 0.001199s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000559s | 0.000561s | 0.001190s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001212s | 0.001239s | 0.001226s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001163s | 0.001154s | 0.001258s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001197s | 0.001180s | 0.001220s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001229s | 0.001236s | 0.001200s | byte equality observed |
| segtor_options_test.test | 10 | 0.001199s | 0.001199s | 0.001205s | byte equality observed |
| segtor_test.test | 1 | 0.501511s | 0.453449s | 0.435897s | byte equality observed |
| set_test.test | 2 | 0.013251s | 0.011751s | 0.013374s | byte equality observed |
| slist_test.test | 1 | 0.020522s | 0.020361s | 0.020588s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001315s | 0.001265s | 0.001282s | byte equality observed |
| small_vector_test.test | 5 | 0.002425s | 0.002238s | 0.004142s | byte equality observed |
| stable_vector_test.test | 1 | 0.029125s | 0.029602s | 0.030897s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001234s | 0.001218s | 0.001279s | byte equality observed |
| static_vector_test.test | 10 | 0.001516s | 0.001449s | 0.001503s | byte equality observed |
| string_options_test.test | 10 | 0.001169s | 0.001185s | 0.001187s | byte equality observed |
| string_test.test | 2 | 0.014518s | 0.015494s | 0.015006s | byte equality observed |
| string_view_compat_test.test | 10 | 0.001123s | 0.001169s | 0.001170s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001176s | 0.001186s | 0.001196s | byte equality observed |
| throw_exception_test.test | 10 | 0.001106s | 0.001107s | 0.001127s | byte equality observed |
| tree_test.test | 10 | 0.001110s | 0.001122s | 0.001112s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001193s | 0.001171s | 0.001190s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.001103s | 0.001114s | 0.001121s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000537s | 0.000551s | 0.001089s | byte equality observed |
| vector_options_test.test | 10 | 0.001285s | 0.001305s | 0.001302s | byte equality observed |
| vector_test.test | 4 | 0.003923s | 0.003898s | 0.005575s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
