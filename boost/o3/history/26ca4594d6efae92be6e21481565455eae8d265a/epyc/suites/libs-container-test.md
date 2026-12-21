# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 8.589784 | 44.067436 | 38.476090 | 0.007044 | 0.006201 | 0.009685 |
| vector_options_test.test | RUN | 0.458904 | 2.081637 | 1.776930 | 0.002048 | 0.002266 | 0.002874 |
| uses_allocator_test.test | RUN | 0.084769 | 0.178728 | 0.245257 | 0.000720 | 0.000944 | 0.002022 |
| uses_allocator_construction_test.test | RUN | 0.262509 | 0.666646 | 0.875994 | 0.001904 | 0.002009 | 0.002072 |
| unsynchronized_pool_resource_test.test | RUN | 0.332618 | 1.904880 | 1.070054 | 0.002101 | 0.002284 | 0.002200 |
| tree_test.test | RUN | 1.253261 | 6.543854 | 5.759528 | 0.001896 | 0.002125 | 0.001961 |
| throw_exception_test.test | RUN | 0.157051 | 0.396734 | 0.545463 | 0.001925 | 0.002087 | 0.002212 |
| synchronized_pool_resource_test.test | RUN | 0.307093 | 1.890753 | 1.084733 | 0.001996 | 0.002365 | 0.002282 |
| string_view_compat_test.test | RUN | 0.536314 | 3.729009 | 2.093840 | 0.002062 | 0.002130 | 0.002110 |
| string_test.test | RUN | 2.350968 | 14.197210 | 10.313776 | 0.022338 | 0.021937 | 0.022426 |
| string_options_test.test | RUN | 0.414730 | 3.167567 | 1.809512 | 0.002200 | 0.002441 | 0.002057 |
| static_vector_test.test | RUN | 2.198820 | 11.653277 | 10.609399 | 0.002746 | 0.002667 | 0.002674 |
| static_vector_options_test.test | RUN | 0.299960 | 0.832104 | 1.059175 | 0.002228 | 0.002210 | 0.002230 |
| stable_vector_test.test | RUN | 5.023275 | 23.695184 | 19.891044 | 0.036674 | 0.036923 | 0.039227 |
| small_vector_test.test | RUN | 3.496052 | 17.040426 | 14.392891 | 0.004520 | 0.004041 | 0.006920 |
| small_vector_options_test.test | RUN | 0.488644 | 2.081482 | 2.061044 | 0.002143 | 0.002336 | 0.001946 |
| slist_test.test | RUN | 2.934572 | 15.258804 | 12.872146 | 0.034001 | 0.029462 | 0.033820 |
| set_test.test | RUN | 4.394105 | 29.184833 | 23.312583 | 0.017432 | 0.018434 | 0.019192 |
| segtor_test.test | RUN | 6.225695 | 30.441366 | 26.117692 | 1.111433 | 0.889017 | 0.897196 |
| segtor_options_test.test | RUN | 0.354803 | 0.929678 | 1.357658 | 0.002224 | 0.002360 | 0.002241 |
| scoped_allocator_usage_test.test | RUN | 1.084584 | 4.737623 | 4.580174 | 0.001824 | 0.002068 | 0.001804 |
| scoped_allocator_adaptor_test.test | RUN | 0.565968 | 1.291056 | 2.195668 | 0.002036 | 0.002159 | 0.002066 |
| resource_adaptor_test.test | RUN | 0.274231 | 0.831908 | 0.950430 | 0.001952 | 0.002134 | 0.001458 |
| polymorphic_allocator_test.test | RUN | 0.225546 | 0.669827 | 0.798381 | 0.001898 | 0.002240 | 0.001786 |
| pmr_vector_test.test | RUN | 0.131793 | 0.267824 | 0.443830 | 0.000768 | 0.000896 | 0.001920 |
| pmr_string_test.test | RUN | 0.241625 | 0.562253 | 0.790991 | 0.000730 | 0.001070 | 0.001868 |
| pmr_stable_vector_test.test | RUN | 0.280026 | 0.850277 | 1.087995 | 0.001621 | 0.002350 | 0.001788 |
| pmr_small_vector_test.test | RUN | 0.159792 | 0.358277 | 0.514648 | 0.001959 | 0.002278 | 0.001883 |
| pmr_slist_test.test | RUN | 0.220693 | 1.065489 | 1.038543 | 0.001933 | 0.002210 | 0.001569 |
| pmr_set_test.test | RUN | 0.242583 | 0.595482 | 0.837393 | 0.001715 | 0.002144 | 0.001517 |
| pmr_nest_test.test | RUN | 0.181543 | 0.393279 | 0.527768 | 0.002015 | 0.002236 | 0.002034 |
| pmr_map_test.test | RUN | 0.250034 | 0.584171 | 0.782102 | 0.002036 | 0.002185 | 0.001809 |
| pmr_list_test.test | RUN | 0.170756 | 0.364090 | 0.606817 | 0.001666 | 0.002130 | 0.001929 |
| pmr_hub_test.test | RUN | 0.229812 | 0.505329 | 0.768178 | 0.001921 | 0.001974 | 0.001774 |
| pmr_flat_set_test.test | RUN | 0.176221 | 0.403699 | 0.655616 | 0.001816 | 0.001962 | 0.001982 |
| pmr_flat_map_test.test | RUN | 0.217119 | 0.460306 | 0.655060 | 0.001865 | 0.002037 | 0.001897 |
| pmr_devector_test.test | RUN | 0.144066 | 0.397430 | 0.529425 | 0.001840 | 0.001799 | 0.001976 |
| pmr_deque_test.test | RUN | 0.139933 | 0.330861 | 0.493533 | 0.001764 | 0.002083 | 0.001764 |
| pair_test.test | RUN | 0.354790 | 0.801906 | 1.067542 | 0.001585 | 0.002068 | 0.001790 |
| null_iterators_test.test | RUN | 0.518951 | 1.525408 | 2.002750 | 0.001887 | 0.002070 | 0.002028 |
| node_handle_test.test | RUN | 0.250865 | 1.941561 | 0.773832 | 0.001613 | 0.002270 | 0.002166 |
| node_allocator_test.test | RUN | 3.608488 | 18.834481 | 16.202104 | 0.013186 | 0.013735 | 0.013468 |
| new_delete_resource_test.test | RUN | 0.309428 | 1.162319 | 1.156530 | 0.003007 | 0.002968 | 0.002938 |
| nest_test.test | RUN | 0.620812 | 5.191979 | 3.484740 | 0.001910 | 0.002284 | 0.001844 |
| nest_api_test.test | RUN | 1.268029 | 9.984434 | 7.101786 | 0.003216 | 0.003201 | 0.002768 |
| monotonic_buffer_resource_test.test | RUN | 0.259182 | 2.140239 | 0.933415 | 0.002068 | 0.002063 | 0.002049 |
| memory_resource_test.test | RUN | 0.185342 | 0.524419 | 0.614245 | 0.001950 | 0.002250 | 0.002110 |
| map_test.test | RUN | 6.118706 | 31.426209 | 33.863860 | 0.014595 | 0.014317 | 0.013982 |
| list_test.test | RUN | 3.303612 | 16.167743 | 14.155069 | 0.033526 | 0.034108 | 0.034869 |
| is_constructible_test.test | RUN | 0.121682 | 0.214711 | 0.393976 | 0.000835 | 0.000912 | 0.001946 |
| insert_vs_emplace_test.test | RUN | 0.381441 | 1.394654 | 2.016903 | 0.002140 | 0.002026 | 0.002163 |
| hub_uses_allocator_test.test | RUN | 0.388354 | 1.159546 | 1.421526 | 0.001967 | 0.002052 | 0.001934 |
| hub_stability_test.test | RUN | 0.772902 | 5.266392 | 4.869172 | 0.002464 | 0.002493 | 0.002607 |
| hub_sort_test.test | RUN | 0.504484 | 2.416170 | 2.440970 | 0.639180 | 0.640819 | 0.622510 |
| hub_pocxx_test.test | RUN | 0.471328 | 2.877393 | 1.768120 | 0.002034 | 0.002038 | 0.001952 |
| hub_new_extended_alignment_test.test | RUN | 0.265715 | 0.895569 | 0.983456 | 0.001968 | 0.002146 | 0.001987 |
| hub_exception_safety_test.test | RUN | 1.097586 | 6.727148 | 4.800796 | 0.110785 | 0.113965 | 0.115204 |
| hub_empty_sort_test.test | RUN | 0.323479 | 0.804465 | 1.209036 | 0.002024 | 0.002045 | 0.001636 |
| hub_api_test.test | RUN | 3.170870 | 27.472514 | 14.547833 | 0.004690 | 0.004653 | 0.004169 |
| global_resource_test.test | RUN | 0.177812 | 0.550885 | 0.634363 | 0.002078 | 0.002230 | 0.002114 |
| flat_tree_test.test | RUN | 5.815931 | 39.877826 | 28.095426 | 0.001964 | 0.001975 | 0.001928 |
| flat_set_test.test | RUN | 7.000747 | 51.319732 | 36.203564 | 0.010813 | 0.009823 | 0.010700 |
| flat_set_adaptor_test.test | RUN | 5.390746 | 45.100791 | 28.727180 | 0.011074 | 0.010104 | 0.010371 |
| flat_map_test.test | RUN | 11.017026 | 76.538654 | 59.029165 | 0.012005 | 0.011822 | 0.010926 |
| flat_map_adaptor_test.test | RUN | 7.356309 | 56.046015 | 42.071995 | 0.010640 | 0.010614 | 0.010680 |
| explicit_inst_vector_test.test | RUN | 1.150704 | 7.691609 | 6.335480 | 0.001936 | 0.002241 | 0.002016 |
| explicit_inst_string_test.test | RUN | 1.594926 | 13.171160 | 8.451988 | 0.002170 | 0.002103 | 0.002056 |
| explicit_inst_static_vector_test.test | RUN | 0.164641 | 0.506324 | 0.673618 | 0.002098 | 0.002226 | 0.001857 |
| explicit_inst_stable_vector_test.test | RUN | 0.974664 | 4.761139 | 3.915109 | 0.001908 | 0.002076 | 0.001918 |
| explicit_inst_small_vector_test.test | RUN | 0.831372 | 4.305212 | 3.635815 | 0.002148 | 0.002184 | 0.001708 |
| explicit_inst_slist_test.test | RUN | 0.642796 | 3.893431 | 3.011664 | 0.002127 | 0.002265 | 0.001842 |
| explicit_inst_set_test.test | RUN | 0.873771 | 4.694356 | 3.619593 | 0.001888 | 0.002029 | 0.001952 |
| explicit_inst_map_test.test | RUN | 0.942688 | 4.848292 | 3.883728 | 0.001844 | 0.002228 | 0.002008 |
| explicit_inst_list_test.test | RUN | 0.229194 | 1.079824 | 1.019246 | 0.001826 | 0.001904 | 0.002009 |
| explicit_inst_flat_set_test.test | RUN | 4.773066 | 34.587321 | 22.107287 | 0.002008 | 0.002128 | 0.002056 |
| explicit_inst_flat_map_test.test | RUN | 5.249055 | 35.804136 | 24.452471 | 0.002056 | 0.001946 | 0.001989 |
| explicit_inst_devector_test.test | RUN | 0.679793 | 4.386288 | 3.211348 | 0.002179 | 0.002062 | 0.001978 |
| explicit_inst_deque_test.test | RUN | 0.669168 | 4.761366 | 3.423189 | 0.002001 | 0.002126 | 0.001817 |
| devector_test.test | RUN | 8.794721 | 56.069134 | 40.510111 | 0.004068 | 0.004463 | 0.004965 |
| devector_options_test.test | RUN | 0.477144 | 2.733774 | 1.822703 | 0.002562 | 0.002324 | 0.002212 |
| deque_test.test | RUN | 6.637644 | 30.407085 | 25.165844 | 0.632657 | 0.442705 | 0.536328 |
| deque_options_test.test | RUN | 0.349770 | 0.995870 | 1.419324 | 0.002012 | 0.001974 | 0.002104 |
| copy_move_algo_test.test | RUN | 0.319791 | 1.251736 | 1.208956 | 0.002200 | 0.002526 | 0.001969 |
| common_iterator_test.test | RUN | 0.024400 | 0.064381 | 0.067917 | 0.000843 | 0.000970 | 0.002082 |
| boost_iterator_comp_test.test | RUN | 0.461375 | 1.435456 | 1.850786 | 0.002210 | 0.002106 | 0.002006 |
| allocator_traits_test.test | RUN | 0.277244 | 0.665582 | 0.935209 | 0.001943 | 0.002062 | 0.001962 |
| alloc_full_test.test | RUN | 0.286559 | 1.281821 | 1.183378 | 0.005667 | 0.006044 | 0.006306 |
| alloc_basic_test.test | RUN | 0.249101 | 0.885809 | 0.964302 | 0.001867 | 0.002280 | 0.002090 |
| adaptive_pool_test.test | RUN | 3.399430 | 15.946558 | 10.022865 | 0.018264 | 0.011898 | 0.012433 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.951× | 0.941×, 0.960× | 0.975× |
| clang | 1.004× | 1.012×, 0.997× | 0.970× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.013312s | 0.011692s | 0.013899s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001268s | 0.001246s | 0.001229s | byte equality observed |
| alloc_full_test.test | 6 | 0.003819s | 0.003678s | 0.003957s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001154s | 0.001141s | 0.001145s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001222s | 0.001195s | 0.001177s | byte equality observed |
| common_iterator_test.test | 10 | 0.000587s | 0.000597s | 0.001218s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001429s | 0.001316s | 0.001361s | byte equality observed |
| deque_options_test.test | 10 | 0.001254s | 0.001263s | 0.001250s | byte equality observed |
| deque_test.test | 1 | 0.469145s | 0.467453s | 0.585600s | byte equality observed |
| devector_options_test.test | 10 | 0.001397s | 0.001300s | 0.001287s | byte equality observed |
| devector_test.test | 4 | 0.003690s | 0.003588s | 0.004852s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.001134s | 0.001134s | 0.001109s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.001124s | 0.001116s | 0.001111s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.001127s | 0.001119s | 0.001097s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.001125s | 0.001119s | 0.001112s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.001110s | 0.001114s | 0.001109s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.001128s | 0.001129s | 0.001118s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.001122s | 0.001128s | 0.001116s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.001126s | 0.001105s | 0.001119s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.001123s | 0.001109s | 0.001110s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.001116s | 0.001119s | 0.001124s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.001107s | 0.001096s | 0.001127s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.001130s | 0.001112s | 0.001118s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.001140s | 0.001134s | 0.001111s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.006975s | 0.006740s | 0.006844s | byte equality observed |
| flat_map_test.test | 3 | 0.007494s | 0.007267s | 0.007103s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007087s | 0.006468s | 0.007149s | byte equality observed |
| flat_set_test.test | 3 | 0.007000s | 0.006251s | 0.006974s | byte equality observed |
| flat_tree_test.test | 10 | 0.001124s | 0.001126s | 0.001130s | byte equality observed |
| global_resource_test.test | 10 | 0.001155s | 0.001143s | 0.001164s | byte equality observed |
| hub_api_test.test | 7 | 0.003008s | 0.002728s | 0.002671s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.001132s | 0.001119s | 0.001136s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.076095s | 0.082639s | 0.077147s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001283s | 0.001284s | 0.001182s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001214s | 0.001265s | 0.001161s | byte equality observed |
| hub_sort_test.test | 1 | 0.523721s | 0.524574s | 0.498405s | byte equality observed |
| hub_stability_test.test | 10 | 0.001392s | 0.001381s | 0.001467s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.001129s | 0.001110s | 0.001120s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001159s | 0.001154s | 0.001180s | byte equality observed |
| is_constructible_test.test | 10 | 0.000542s | 0.000537s | 0.001105s | byte equality observed |
| list_test.test | 1 | 0.021391s | 0.021083s | 0.021545s | byte equality observed |
| map_test.test | 2 | 0.009523s | 0.009421s | 0.009408s | byte equality observed |
| memory_resource_test.test | 10 | 0.001144s | 0.001152s | 0.001172s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001161s | 0.001140s | 0.001166s | byte equality observed |
| nest_api_test.test | 9 | 0.001952s | 0.001924s | 0.001988s | byte equality observed |
| nest_test.test | 10 | 0.001178s | 0.001153s | 0.001168s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001666s | 0.001685s | 0.001700s | byte equality observed |
| node_allocator_test.test | 2 | 0.008746s | 0.008685s | 0.008886s | byte equality observed |
| node_handle_test.test | 10 | 0.001141s | 0.001138s | 0.001137s | byte equality observed |
| null_iterators_test.test | 10 | 0.001124s | 0.001111s | 0.001133s | byte equality observed |
| pair_test.test | 10 | 0.001122s | 0.001103s | 0.001126s | byte equality observed |
| pmr_deque_test.test | 10 | 0.001112s | 0.001089s | 0.001100s | byte equality observed |
| pmr_devector_test.test | 10 | 0.001108s | 0.001085s | 0.001101s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.001119s | 0.001093s | 0.001093s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.001130s | 0.001077s | 0.001108s | byte equality observed |
| pmr_hub_test.test | 10 | 0.001114s | 0.001079s | 0.001102s | byte equality observed |
| pmr_list_test.test | 10 | 0.001107s | 0.001088s | 0.001098s | byte equality observed |
| pmr_map_test.test | 10 | 0.001131s | 0.001078s | 0.001098s | byte equality observed |
| pmr_nest_test.test | 10 | 0.001122s | 0.001099s | 0.001100s | byte equality observed |
| pmr_set_test.test | 10 | 0.001114s | 0.001085s | 0.001109s | byte equality observed |
| pmr_slist_test.test | 10 | 0.001121s | 0.001094s | 0.001110s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.001107s | 0.001092s | 0.001169s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.001136s | 0.001107s | 0.001227s | byte equality observed |
| pmr_string_test.test | 10 | 0.000554s | 0.000547s | 0.001183s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000549s | 0.000541s | 0.001281s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001181s | 0.001159s | 0.001164s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001144s | 0.001139s | 0.001218s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001184s | 0.001125s | 0.001211s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001219s | 0.001174s | 0.001261s | byte equality observed |
| segtor_options_test.test | 10 | 0.001235s | 0.001222s | 0.001219s | byte equality observed |
| segtor_test.test | 1 | 0.540613s | 0.446844s | 0.449198s | byte equality observed |
| set_test.test | 2 | 0.013247s | 0.011785s | 0.013202s | byte equality observed |
| slist_test.test | 1 | 0.020450s | 0.020370s | 0.020493s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001300s | 0.001269s | 0.001262s | byte equality observed |
| small_vector_test.test | 5 | 0.002423s | 0.002216s | 0.004090s | byte equality observed |
| stable_vector_test.test | 1 | 0.029205s | 0.029843s | 0.030852s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001241s | 0.001195s | 0.001210s | byte equality observed |
| static_vector_test.test | 10 | 0.001515s | 0.001471s | 0.001520s | byte equality observed |
| string_options_test.test | 10 | 0.001178s | 0.001198s | 0.001168s | byte equality observed |
| string_test.test | 2 | 0.014557s | 0.015547s | 0.014842s | byte equality observed |
| string_view_compat_test.test | 10 | 0.001146s | 0.001160s | 0.001119s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001193s | 0.001207s | 0.001202s | byte equality observed |
| throw_exception_test.test | 10 | 0.001128s | 0.001127s | 0.001119s | byte equality observed |
| tree_test.test | 10 | 0.001115s | 0.001128s | 0.001111s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001193s | 0.001199s | 0.001183s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.001129s | 0.001131s | 0.001123s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000550s | 0.000553s | 0.001090s | byte equality observed |
| vector_options_test.test | 10 | 0.001309s | 0.001322s | 0.001274s | byte equality observed |
| vector_test.test | 4 | 0.004094s | 0.003870s | 0.005534s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
