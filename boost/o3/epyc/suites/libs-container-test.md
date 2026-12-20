# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 8.303598 | 42.723656 | 39.276199 | 0.007410 | 0.006252 | 0.009828 |
| vector_options_test.test | RUN | 0.437450 | 2.036090 | 1.767504 | 0.002210 | 0.002246 | 0.002444 |
| uses_allocator_test.test | RUN | 0.081641 | 0.173560 | 0.252341 | 0.000847 | 0.000736 | 0.002164 |
| uses_allocator_construction_test.test | RUN | 0.247954 | 0.637852 | 0.875862 | 0.002102 | 0.001794 | 0.001909 |
| unsynchronized_pool_resource_test.test | RUN | 0.310866 | 1.853162 | 1.162125 | 0.001834 | 0.002252 | 0.002179 |
| tree_test.test | RUN | 1.245157 | 6.406807 | 5.757561 | 0.001798 | 0.002078 | 0.002072 |
| throw_exception_test.test | RUN | 0.185958 | 0.394313 | 0.612338 | 0.001786 | 0.001889 | 0.002074 |
| synchronized_pool_resource_test.test | RUN | 0.307515 | 1.857734 | 1.157706 | 0.001894 | 0.002182 | 0.002176 |
| string_view_compat_test.test | RUN | 0.515626 | 3.655625 | 2.235794 | 0.001895 | 0.002152 | 0.002052 |
| string_test.test | RUN | 2.213073 | 13.712978 | 11.065960 | 0.021949 | 0.021931 | 0.022504 |
| string_options_test.test | RUN | 0.407997 | 3.023982 | 1.677105 | 0.001876 | 0.002026 | 0.001947 |
| static_vector_test.test | RUN | 2.114777 | 11.165684 | 10.617045 | 0.002554 | 0.002782 | 0.002732 |
| static_vector_options_test.test | RUN | 0.289849 | 0.781986 | 1.085622 | 0.002120 | 0.002158 | 0.002145 |
| stable_vector_test.test | RUN | 4.845527 | 22.966816 | 20.548717 | 0.036590 | 0.036865 | 0.038873 |
| small_vector_test.test | RUN | 3.353713 | 16.253851 | 14.641874 | 0.004556 | 0.003876 | 0.007163 |
| small_vector_options_test.test | RUN | 0.476380 | 2.011169 | 2.053493 | 0.002161 | 0.002266 | 0.002110 |
| slist_test.test | RUN | 2.896841 | 14.619415 | 13.021418 | 0.032263 | 0.032758 | 0.032985 |
| set_test.test | RUN | 4.276390 | 27.483421 | 24.157489 | 0.020284 | 0.018299 | 0.019699 |
| segtor_test.test | RUN | 5.902604 | 29.911417 | 26.445698 | 0.968246 | 0.901818 | 0.904492 |
| segtor_options_test.test | RUN | 0.323305 | 0.903803 | 1.232598 | 0.001776 | 0.002154 | 0.002038 |
| scoped_allocator_usage_test.test | RUN | 1.075483 | 4.421515 | 4.654623 | 0.001968 | 0.002139 | 0.002142 |
| scoped_allocator_adaptor_test.test | RUN | 0.518530 | 1.326675 | 2.195525 | 0.002027 | 0.001946 | 0.002023 |
| resource_adaptor_test.test | RUN | 0.267556 | 0.797589 | 0.975037 | 0.001720 | 0.002053 | 0.002048 |
| polymorphic_allocator_test.test | RUN | 0.228927 | 0.621109 | 0.792217 | 0.001780 | 0.001964 | 0.002138 |
| pmr_vector_test.test | RUN | 0.128755 | 0.241122 | 0.455685 | 0.000713 | 0.000837 | 0.001839 |
| pmr_string_test.test | RUN | 0.251418 | 0.506785 | 0.838923 | 0.000800 | 0.000904 | 0.001911 |
| pmr_stable_vector_test.test | RUN | 0.266776 | 0.805867 | 1.105753 | 0.001931 | 0.001978 | 0.001964 |
| pmr_small_vector_test.test | RUN | 0.143506 | 0.327523 | 0.553209 | 0.002012 | 0.001923 | 0.001800 |
| pmr_slist_test.test | RUN | 0.213962 | 1.034697 | 1.063587 | 0.001712 | 0.002066 | 0.001805 |
| pmr_set_test.test | RUN | 0.239913 | 0.585573 | 0.859181 | 0.001879 | 0.002038 | 0.001868 |
| pmr_nest_test.test | RUN | 0.188836 | 0.385772 | 0.636047 | 0.001950 | 0.001869 | 0.002080 |
| pmr_map_test.test | RUN | 0.238751 | 0.569535 | 0.777021 | 0.001372 | 0.001722 | 0.002022 |
| pmr_list_test.test | RUN | 0.167316 | 0.358752 | 0.564950 | 0.002138 | 0.001898 | 0.002090 |
| pmr_hub_test.test | RUN | 0.225322 | 0.495860 | 0.711839 | 0.001766 | 0.002094 | 0.002226 |
| pmr_flat_set_test.test | RUN | 0.178761 | 0.396129 | 0.596347 | 0.001780 | 0.001767 | 0.002024 |
| pmr_flat_map_test.test | RUN | 0.215330 | 0.464275 | 0.715462 | 0.001804 | 0.001896 | 0.001793 |
| pmr_devector_test.test | RUN | 0.143454 | 0.379797 | 0.519075 | 0.001888 | 0.001900 | 0.002086 |
| pmr_deque_test.test | RUN | 0.138595 | 0.324798 | 0.524777 | 0.001764 | 0.001964 | 0.002017 |
| pair_test.test | RUN | 0.354863 | 0.758905 | 1.192431 | 0.001884 | 0.002039 | 0.001936 |
| null_iterators_test.test | RUN | 0.559425 | 1.537760 | 1.828535 | 0.001755 | 0.001942 | 0.001948 |
| node_handle_test.test | RUN | 0.232666 | 1.823618 | 0.810499 | 0.001694 | 0.002018 | 0.001845 |
| node_allocator_test.test | RUN | 3.457983 | 17.768628 | 16.220212 | 0.013292 | 0.013216 | 0.013739 |
| new_delete_resource_test.test | RUN | 0.297911 | 1.146965 | 1.107931 | 0.002998 | 0.003055 | 0.002896 |
| nest_test.test | RUN | 0.656318 | 5.114401 | 3.724370 | 0.001768 | 0.002048 | 0.002126 |
| nest_api_test.test | RUN | 1.239320 | 9.564640 | 7.121731 | 0.003150 | 0.003201 | 0.003151 |
| monotonic_buffer_resource_test.test | RUN | 0.298408 | 1.989720 | 0.893744 | 0.002078 | 0.002156 | 0.001730 |
| memory_resource_test.test | RUN | 0.188395 | 0.581162 | 0.672239 | 0.001910 | 0.001978 | 0.002090 |
| map_test.test | RUN | 6.143617 | 30.503800 | 34.876574 | 0.014901 | 0.014779 | 0.013770 |
| list_test.test | RUN | 3.181989 | 15.713992 | 14.247305 | 0.031754 | 0.033851 | 0.035544 |
| is_constructible_test.test | RUN | 0.127716 | 0.239267 | 0.402809 | 0.000948 | 0.000634 | 0.002074 |
| insert_vs_emplace_test.test | RUN | 0.353533 | 1.335252 | 2.019771 | 0.002019 | 0.002596 | 0.001933 |
| hub_uses_allocator_test.test | RUN | 0.393139 | 1.137288 | 1.434202 | 0.001698 | 0.001805 | 0.001829 |
| hub_stability_test.test | RUN | 0.785519 | 5.053516 | 4.750189 | 0.002494 | 0.002466 | 0.002252 |
| hub_sort_test.test | RUN | 0.480405 | 2.376573 | 2.392667 | 0.638160 | 0.641157 | 0.611896 |
| hub_pocxx_test.test | RUN | 0.483748 | 2.738461 | 1.805647 | 0.002007 | 0.001874 | 0.001960 |
| hub_new_extended_alignment_test.test | RUN | 0.274058 | 0.831587 | 0.977947 | 0.002027 | 0.001885 | 0.001992 |
| hub_exception_safety_test.test | RUN | 1.036217 | 6.287254 | 5.000206 | 0.111528 | 0.119141 | 0.115839 |
| hub_empty_sort_test.test | RUN | 0.292227 | 0.793916 | 1.101148 | 0.001942 | 0.001953 | 0.001999 |
| hub_api_test.test | RUN | 3.183029 | 26.165317 | 14.977008 | 0.004820 | 0.004461 | 0.004169 |
| global_resource_test.test | RUN | 0.172406 | 0.537375 | 0.640569 | 0.001954 | 0.001990 | 0.001992 |
| flat_tree_test.test | RUN | 5.634005 | 38.681013 | 28.290855 | 0.001892 | 0.001981 | 0.001712 |
| flat_set_test.test | RUN | 6.910342 | 49.308954 | 36.972163 | 0.010723 | 0.009024 | 0.010488 |
| flat_set_adaptor_test.test | RUN | 5.319282 | 44.274275 | 29.170582 | 0.011168 | 0.009668 | 0.010817 |
| flat_map_test.test | RUN | 11.099671 | 72.656711 | 60.439049 | 0.011633 | 0.011798 | 0.011803 |
| flat_map_adaptor_test.test | RUN | 7.448176 | 53.673457 | 43.069618 | 0.010553 | 0.010789 | 0.010825 |
| explicit_inst_vector_test.test | RUN | 1.147937 | 7.265935 | 6.607875 | 0.001924 | 0.001964 | 0.002090 |
| explicit_inst_string_test.test | RUN | 1.567256 | 12.720186 | 9.100442 | 0.001945 | 0.001918 | 0.001864 |
| explicit_inst_static_vector_test.test | RUN | 0.158309 | 0.497345 | 0.726276 | 0.001932 | 0.002086 | 0.002085 |
| explicit_inst_stable_vector_test.test | RUN | 0.943548 | 4.673849 | 4.341955 | 0.001954 | 0.002062 | 0.001688 |
| explicit_inst_small_vector_test.test | RUN | 0.773735 | 4.151889 | 3.843299 | 0.001926 | 0.001971 | 0.002050 |
| explicit_inst_slist_test.test | RUN | 0.622700 | 3.803551 | 3.129971 | 0.001926 | 0.001984 | 0.001948 |
| explicit_inst_set_test.test | RUN | 0.829284 | 4.448813 | 3.675347 | 0.001953 | 0.002031 | 0.002033 |
| explicit_inst_map_test.test | RUN | 0.915746 | 4.646043 | 3.933458 | 0.001923 | 0.002086 | 0.001968 |
| explicit_inst_list_test.test | RUN | 0.215829 | 1.088374 | 1.004067 | 0.001942 | 0.002168 | 0.001772 |
| explicit_inst_flat_set_test.test | RUN | 4.687201 | 33.397366 | 21.965411 | 0.001940 | 0.001958 | 0.001904 |
| explicit_inst_flat_map_test.test | RUN | 5.214411 | 34.404583 | 24.543468 | 0.001975 | 0.002012 | 0.001938 |
| explicit_inst_devector_test.test | RUN | 0.660835 | 4.211518 | 3.310098 | 0.002020 | 0.002084 | 0.001935 |
| explicit_inst_deque_test.test | RUN | 0.679018 | 4.533520 | 3.397569 | 0.001909 | 0.002037 | 0.001916 |
| devector_test.test | RUN | 8.921668 | 52.815925 | 43.265061 | 0.004298 | 0.004102 | 0.005016 |
| devector_options_test.test | RUN | 0.422307 | 2.524928 | 1.861635 | 0.002493 | 0.002196 | 0.002228 |
| deque_test.test | RUN | 6.250331 | 31.830592 | 23.073770 | 0.421982 | 0.430395 | 0.549347 |
| deque_options_test.test | RUN | 0.339820 | 0.932485 | 1.442575 | 0.002171 | 0.002075 | 0.002174 |
| copy_move_algo_test.test | RUN | 0.329222 | 1.149090 | 1.369758 | 0.002364 | 0.002327 | 0.002295 |
| common_iterator_test.test | RUN | 0.024957 | 0.063633 | 0.065497 | 0.000823 | 0.000975 | 0.001763 |
| boost_iterator_comp_test.test | RUN | 0.461283 | 1.421559 | 1.729492 | 0.001792 | 0.002010 | 0.002137 |
| allocator_traits_test.test | RUN | 0.275812 | 0.641328 | 1.000361 | 0.001810 | 0.002038 | 0.002130 |
| alloc_full_test.test | RUN | 0.297695 | 1.270994 | 1.256834 | 0.005976 | 0.006331 | 0.006223 |
| alloc_basic_test.test | RUN | 0.252950 | 0.924414 | 0.969120 | 0.002091 | 0.002253 | 0.002248 |
| adaptive_pool_test.test | RUN | 2.259643 | 13.226972 | 16.467367 | 0.012721 | 0.011480 | 0.012285 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.985×, 0.990× | 1.050× |
| clang | 1.027× | 1.030×, 1.024× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.013368s | 0.012275s | 0.013518s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001244s | 0.001220s | 0.001271s | byte equality observed |
| alloc_full_test.test | 6 | 0.003708s | 0.003818s | 0.003871s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001163s | 0.001166s | 0.001188s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001213s | 0.001248s | 0.001214s | byte equality observed |
| common_iterator_test.test | 10 | 0.000582s | 0.000591s | 0.001211s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001408s | 0.001322s | 0.001337s | byte equality observed |
| deque_options_test.test | 10 | 0.001267s | 0.001289s | 0.001295s | byte equality observed |
| deque_test.test | 1 | 0.475233s | 0.474181s | 0.580199s | byte equality observed |
| devector_options_test.test | 10 | 0.001385s | 0.001267s | 0.001289s | byte equality observed |
| devector_test.test | 4 | 0.003635s | 0.003550s | 0.004823s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.001099s | 0.001122s | 0.001104s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.001093s | 0.001100s | 0.001114s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.001111s | 0.001108s | 0.001107s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.001102s | 0.001108s | 0.001114s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.001101s | 0.001084s | 0.001143s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.001106s | 0.001098s | 0.001119s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.001103s | 0.001119s | 0.001101s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.001112s | 0.001102s | 0.001104s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.001118s | 0.001119s | 0.001099s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.001108s | 0.001109s | 0.001101s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.001095s | 0.001089s | 0.001105s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.001114s | 0.001112s | 0.001137s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.001115s | 0.001112s | 0.001116s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.007060s | 0.006804s | 0.006896s | byte equality observed |
| flat_map_test.test | 3 | 0.007530s | 0.007337s | 0.007175s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007228s | 0.006545s | 0.007074s | byte equality observed |
| flat_set_test.test | 3 | 0.007044s | 0.006240s | 0.006946s | byte equality observed |
| flat_tree_test.test | 10 | 0.001138s | 0.001143s | 0.001119s | byte equality observed |
| global_resource_test.test | 10 | 0.001153s | 0.001175s | 0.001156s | byte equality observed |
| hub_api_test.test | 6 | 0.003046s | 0.002724s | 0.002719s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.001135s | 0.001144s | 0.001120s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.075714s | 0.080267s | 0.072821s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001186s | 0.001273s | 0.001165s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001177s | 0.001208s | 0.001164s | byte equality observed |
| hub_sort_test.test | 1 | 0.521587s | 0.513843s | 0.495771s | byte equality observed |
| hub_stability_test.test | 10 | 0.001381s | 0.001380s | 0.001424s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.001122s | 0.001117s | 0.001135s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001157s | 0.001163s | 0.001172s | byte equality observed |
| is_constructible_test.test | 10 | 0.000533s | 0.000546s | 0.001105s | byte equality observed |
| list_test.test | 1 | 0.021392s | 0.020881s | 0.021401s | byte equality observed |
| map_test.test | 2 | 0.009511s | 0.009512s | 0.009392s | byte equality observed |
| memory_resource_test.test | 10 | 0.001129s | 0.001189s | 0.001145s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001132s | 0.001197s | 0.001141s | byte equality observed |
| nest_api_test.test | 9 | 0.001926s | 0.001966s | 0.001966s | byte equality observed |
| nest_test.test | 10 | 0.001171s | 0.001194s | 0.001165s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001675s | 0.001702s | 0.001681s | byte equality observed |
| node_allocator_test.test | 3 | 0.008925s | 0.008676s | 0.009277s | byte equality observed |
| node_handle_test.test | 10 | 0.001157s | 0.001174s | 0.001150s | byte equality observed |
| null_iterators_test.test | 10 | 0.001119s | 0.001136s | 0.001118s | byte equality observed |
| pair_test.test | 10 | 0.001115s | 0.001122s | 0.001124s | byte equality observed |
| pmr_deque_test.test | 10 | 0.001100s | 0.001114s | 0.001115s | byte equality observed |
| pmr_devector_test.test | 10 | 0.001107s | 0.001122s | 0.001122s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.001112s | 0.001115s | 0.001097s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.001092s | 0.001104s | 0.001116s | byte equality observed |
| pmr_hub_test.test | 10 | 0.001100s | 0.001112s | 0.001120s | byte equality observed |
| pmr_list_test.test | 10 | 0.001093s | 0.001098s | 0.001094s | byte equality observed |
| pmr_map_test.test | 10 | 0.001100s | 0.001110s | 0.001088s | byte equality observed |
| pmr_nest_test.test | 10 | 0.001095s | 0.001104s | 0.001087s | byte equality observed |
| pmr_set_test.test | 10 | 0.001106s | 0.001101s | 0.001133s | byte equality observed |
| pmr_slist_test.test | 10 | 0.001123s | 0.001124s | 0.001219s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.001092s | 0.001103s | 0.001193s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.001111s | 0.001114s | 0.001157s | byte equality observed |
| pmr_string_test.test | 10 | 0.000550s | 0.000567s | 0.001162s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000550s | 0.000555s | 0.001239s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001163s | 0.001168s | 0.001218s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001153s | 0.001152s | 0.001234s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001204s | 0.001185s | 0.001247s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001211s | 0.001273s | 0.001204s | byte equality observed |
| segtor_options_test.test | 10 | 0.001202s | 0.001204s | 0.001224s | byte equality observed |
| segtor_test.test | 1 | 0.484346s | 0.468173s | 0.450651s | byte equality observed |
| set_test.test | 2 | 0.013251s | 0.011772s | 0.013083s | byte equality observed |
| slist_test.test | 1 | 0.020303s | 0.020289s | 0.020195s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001270s | 0.001218s | 0.001207s | byte equality observed |
| small_vector_test.test | 5 | 0.002401s | 0.002169s | 0.004042s | byte equality observed |
| stable_vector_test.test | 1 | 0.029082s | 0.029421s | 0.030556s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001222s | 0.001139s | 0.001178s | byte equality observed |
| static_vector_test.test | 10 | 0.001518s | 0.001416s | 0.001472s | byte equality observed |
| string_options_test.test | 10 | 0.001174s | 0.001147s | 0.001143s | byte equality observed |
| string_test.test | 2 | 0.014498s | 0.015397s | 0.014761s | byte equality observed |
| string_view_compat_test.test | 10 | 0.001130s | 0.001104s | 0.001117s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001198s | 0.001157s | 0.001173s | byte equality observed |
| throw_exception_test.test | 10 | 0.001111s | 0.001083s | 0.001106s | byte equality observed |
| tree_test.test | 10 | 0.001125s | 0.001093s | 0.001093s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001200s | 0.001185s | 0.001177s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.001115s | 0.001088s | 0.001125s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000544s | 0.000516s | 0.001086s | byte equality observed |
| vector_options_test.test | 10 | 0.001304s | 0.001248s | 0.001268s | byte equality observed |
| vector_test.test | 4 | 0.003952s | 0.003830s | 0.005539s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
