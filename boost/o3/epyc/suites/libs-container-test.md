# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 8.243865 | 42.450717 | 38.673751 | 0.007490 | 0.005730 | 0.009545 |
| vector_options_test.test | RUN | 0.461518 | 1.966720 | 1.712344 | 0.002154 | 0.002169 | 0.002285 |
| uses_allocator_test.test | RUN | 0.085774 | 0.169462 | 0.251578 | 0.000812 | 0.000878 | 0.001946 |
| uses_allocator_construction_test.test | RUN | 0.247196 | 0.627115 | 0.878234 | 0.001842 | 0.001784 | 0.002038 |
| unsynchronized_pool_resource_test.test | RUN | 0.325848 | 1.791836 | 1.124027 | 0.002036 | 0.002131 | 0.001800 |
| tree_test.test | RUN | 1.252357 | 6.294555 | 5.550688 | 0.001962 | 0.001949 | 0.001798 |
| throw_exception_test.test | RUN | 0.152505 | 0.388284 | 0.545789 | 0.001920 | 0.001873 | 0.002019 |
| synchronized_pool_resource_test.test | RUN | 0.300276 | 1.819272 | 1.081300 | 0.002010 | 0.002142 | 0.002154 |
| string_view_compat_test.test | RUN | 0.519912 | 3.728499 | 2.074957 | 0.002086 | 0.002306 | 0.002092 |
| string_test.test | RUN | 2.319703 | 13.683538 | 10.603086 | 0.021991 | 0.020612 | 0.022392 |
| string_options_test.test | RUN | 0.426285 | 2.809514 | 1.839923 | 0.001956 | 0.002395 | 0.001788 |
| static_vector_test.test | RUN | 2.122529 | 11.293099 | 10.311058 | 0.002618 | 0.002815 | 0.002743 |
| static_vector_options_test.test | RUN | 0.288006 | 0.792925 | 1.034300 | 0.002198 | 0.002218 | 0.002134 |
| stable_vector_test.test | RUN | 4.879658 | 23.012794 | 19.678010 | 0.036315 | 0.037187 | 0.038786 |
| small_vector_test.test | RUN | 3.304304 | 16.373467 | 14.092370 | 0.004344 | 0.003356 | 0.007011 |
| small_vector_options_test.test | RUN | 0.487725 | 1.990085 | 2.004145 | 0.002135 | 0.002254 | 0.002192 |
| slist_test.test | RUN | 2.908931 | 14.444638 | 12.880196 | 0.032120 | 0.033924 | 0.033536 |
| set_test.test | RUN | 4.290217 | 27.541951 | 22.841187 | 0.019681 | 0.018570 | 0.019706 |
| segtor_test.test | RUN | 6.019316 | 30.004989 | 25.085792 | 0.996441 | 0.914376 | 0.910348 |
| segtor_options_test.test | RUN | 0.344163 | 0.939156 | 1.271270 | 0.002130 | 0.001953 | 0.001832 |
| scoped_allocator_usage_test.test | RUN | 1.047057 | 4.476568 | 4.570297 | 0.001922 | 0.001910 | 0.001874 |
| scoped_allocator_adaptor_test.test | RUN | 0.575028 | 1.302500 | 2.146637 | 0.001932 | 0.001862 | 0.001948 |
| resource_adaptor_test.test | RUN | 0.266055 | 0.802589 | 0.920661 | 0.002012 | 0.002006 | 0.001749 |
| polymorphic_allocator_test.test | RUN | 0.230741 | 0.648040 | 0.796892 | 0.001924 | 0.001776 | 0.001820 |
| pmr_vector_test.test | RUN | 0.123713 | 0.261392 | 0.426001 | 0.000820 | 0.000961 | 0.001551 |
| pmr_string_test.test | RUN | 0.242303 | 0.535978 | 0.820380 | 0.000750 | 0.001014 | 0.001922 |
| pmr_stable_vector_test.test | RUN | 0.265424 | 0.827554 | 1.065782 | 0.001871 | 0.002064 | 0.001940 |
| pmr_small_vector_test.test | RUN | 0.148838 | 0.341887 | 0.490798 | 0.001938 | 0.001968 | 0.001970 |
| pmr_slist_test.test | RUN | 0.210395 | 1.053035 | 1.032448 | 0.001831 | 0.001909 | 0.001905 |
| pmr_set_test.test | RUN | 0.230969 | 0.573977 | 0.826769 | 0.001765 | 0.002056 | 0.002010 |
| pmr_nest_test.test | RUN | 0.184577 | 0.357483 | 0.588143 | 0.001913 | 0.001954 | 0.001942 |
| pmr_map_test.test | RUN | 0.243548 | 0.579011 | 0.847942 | 0.001754 | 0.001863 | 0.001942 |
| pmr_list_test.test | RUN | 0.160941 | 0.364285 | 0.527149 | 0.001796 | 0.001984 | 0.001996 |
| pmr_hub_test.test | RUN | 0.229435 | 0.488227 | 0.711422 | 0.001855 | 0.001972 | 0.001657 |
| pmr_flat_set_test.test | RUN | 0.176955 | 0.389192 | 0.605832 | 0.001994 | 0.001940 | 0.001896 |
| pmr_flat_map_test.test | RUN | 0.208527 | 0.463798 | 0.714637 | 0.001846 | 0.001636 | 0.001707 |
| pmr_devector_test.test | RUN | 0.145352 | 0.386988 | 0.538015 | 0.001745 | 0.001934 | 0.001748 |
| pmr_deque_test.test | RUN | 0.139627 | 0.315002 | 0.544099 | 0.001862 | 0.001991 | 0.002001 |
| pair_test.test | RUN | 0.349191 | 0.802093 | 1.186794 | 0.001808 | 0.002310 | 0.001970 |
| null_iterators_test.test | RUN | 0.560182 | 1.527875 | 1.993391 | 0.001686 | 0.002054 | 0.002004 |
| node_handle_test.test | RUN | 0.223821 | 1.810628 | 0.781574 | 0.001838 | 0.001952 | 0.001930 |
| node_allocator_test.test | RUN | 3.481917 | 18.082993 | 15.854954 | 0.012554 | 0.013636 | 0.013307 |
| new_delete_resource_test.test | RUN | 0.308028 | 1.092837 | 1.043021 | 0.002886 | 0.002723 | 0.002732 |
| nest_test.test | RUN | 0.608362 | 4.850635 | 3.435656 | 0.001751 | 0.002240 | 0.001790 |
| nest_api_test.test | RUN | 1.237312 | 9.539982 | 6.878619 | 0.003118 | 0.003102 | 0.003037 |
| monotonic_buffer_resource_test.test | RUN | 0.299847 | 2.012094 | 1.072947 | 0.002000 | 0.002058 | 0.002100 |
| memory_resource_test.test | RUN | 0.184266 | 0.586552 | 0.674240 | 0.001871 | 0.002042 | 0.002073 |
| map_test.test | RUN | 6.052073 | 30.472239 | 33.805932 | 0.013830 | 0.014856 | 0.014021 |
| list_test.test | RUN | 3.236504 | 15.649034 | 13.746474 | 0.033234 | 0.033528 | 0.035182 |
| is_constructible_test.test | RUN | 0.111666 | 0.239434 | 0.402450 | 0.000879 | 0.000841 | 0.001892 |
| insert_vs_emplace_test.test | RUN | 0.354204 | 1.338530 | 1.940375 | 0.001955 | 0.002120 | 0.002049 |
| hub_uses_allocator_test.test | RUN | 0.367134 | 1.118687 | 1.440258 | 0.001746 | 0.002180 | 0.001731 |
| hub_stability_test.test | RUN | 0.772758 | 5.110192 | 4.835549 | 0.002145 | 0.002465 | 0.002134 |
| hub_sort_test.test | RUN | 0.506142 | 2.387835 | 2.404075 | 0.637538 | 0.637868 | 0.615945 |
| hub_pocxx_test.test | RUN | 0.430798 | 2.738367 | 1.717397 | 0.002103 | 0.002004 | 0.001776 |
| hub_new_extended_alignment_test.test | RUN | 0.272549 | 0.843843 | 1.038323 | 0.001887 | 0.001974 | 0.001751 |
| hub_exception_safety_test.test | RUN | 1.030149 | 6.510951 | 4.677251 | 0.106550 | 0.111064 | 0.112380 |
| hub_empty_sort_test.test | RUN | 0.301601 | 0.803214 | 1.185518 | 0.001966 | 0.002282 | 0.001947 |
| hub_api_test.test | RUN | 3.076146 | 25.484515 | 14.820493 | 0.004658 | 0.004272 | 0.004343 |
| global_resource_test.test | RUN | 0.174312 | 0.534893 | 0.622860 | 0.001860 | 0.002020 | 0.002028 |
| flat_tree_test.test | RUN | 5.536750 | 38.210909 | 27.358794 | 0.001822 | 0.001818 | 0.001960 |
| flat_set_test.test | RUN | 6.780029 | 48.543735 | 35.713495 | 0.010667 | 0.013030 | 0.010654 |
| flat_set_adaptor_test.test | RUN | 5.337722 | 42.650743 | 28.211975 | 0.010956 | 0.009746 | 0.010791 |
| flat_map_test.test | RUN | 10.816572 | 71.946686 | 59.427446 | 0.011773 | 0.011499 | 0.011323 |
| flat_map_adaptor_test.test | RUN | 7.223276 | 52.544892 | 42.420876 | 0.010627 | 0.010404 | 0.010388 |
| explicit_inst_vector_test.test | RUN | 1.111230 | 7.312180 | 6.173361 | 0.001831 | 0.001878 | 0.001953 |
| explicit_inst_string_test.test | RUN | 1.532880 | 12.676626 | 8.714123 | 0.001896 | 0.002040 | 0.001932 |
| explicit_inst_static_vector_test.test | RUN | 0.152327 | 0.482849 | 0.703559 | 0.001896 | 0.002093 | 0.001937 |
| explicit_inst_stable_vector_test.test | RUN | 0.901199 | 4.625531 | 4.248434 | 0.001718 | 0.001982 | 0.001938 |
| explicit_inst_small_vector_test.test | RUN | 0.778997 | 4.171334 | 3.810897 | 0.001818 | 0.002052 | 0.001982 |
| explicit_inst_slist_test.test | RUN | 0.604342 | 3.725360 | 2.918392 | 0.001850 | 0.001855 | 0.001936 |
| explicit_inst_set_test.test | RUN | 0.804562 | 4.324984 | 3.575753 | 0.001951 | 0.001944 | 0.001778 |
| explicit_inst_map_test.test | RUN | 0.879348 | 4.514236 | 3.833216 | 0.001863 | 0.001837 | 0.001874 |
| explicit_inst_list_test.test | RUN | 0.210861 | 1.041570 | 0.969737 | 0.001876 | 0.002036 | 0.001827 |
| explicit_inst_flat_set_test.test | RUN | 4.514865 | 32.560425 | 21.356843 | 0.001886 | 0.002013 | 0.001891 |
| explicit_inst_flat_map_test.test | RUN | 5.051504 | 33.350211 | 23.943610 | 0.001845 | 0.002000 | 0.001900 |
| explicit_inst_devector_test.test | RUN | 0.653058 | 4.142830 | 3.058001 | 0.001856 | 0.001914 | 0.001813 |
| explicit_inst_deque_test.test | RUN | 0.661921 | 4.411495 | 3.328589 | 0.001975 | 0.001953 | 0.002032 |
| devector_test.test | RUN | 9.125784 | 51.417744 | 42.887640 | 0.004136 | 0.003881 | 0.005106 |
| devector_options_test.test | RUN | 0.464380 | 2.498629 | 2.020369 | 0.002542 | 0.002254 | 0.002356 |
| deque_test.test | RUN | 6.175149 | 30.545498 | 21.664607 | 0.421871 | 0.432777 | 0.540168 |
| deque_options_test.test | RUN | 0.325899 | 0.963177 | 1.442995 | 0.001976 | 0.002040 | 0.002138 |
| copy_move_algo_test.test | RUN | 0.311222 | 1.130973 | 1.361339 | 0.002163 | 0.002020 | 0.002298 |
| common_iterator_test.test | RUN | 0.023880 | 0.054787 | 0.058589 | 0.000705 | 0.000696 | 0.002108 |
| boost_iterator_comp_test.test | RUN | 0.452577 | 1.360348 | 1.864918 | 0.001886 | 0.002042 | 0.001821 |
| allocator_traits_test.test | RUN | 0.273573 | 0.629822 | 0.966484 | 0.001815 | 0.001854 | 0.002032 |
| alloc_full_test.test | RUN | 0.294058 | 1.247201 | 1.260435 | 0.005862 | 0.006142 | 0.005958 |
| alloc_basic_test.test | RUN | 0.253860 | 0.920133 | 0.924376 | 0.001970 | 0.002288 | 0.002166 |
| adaptive_pool_test.test | RUN | 2.285341 | 12.346158 | 16.124536 | 0.012519 | 0.011438 | 0.012416 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.972× | 0.982×, 0.963× | 0.999× |
| clang | 1.040× | 1.039×, 1.041× | 1.015× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.012985s | 0.011604s | 0.013500s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001231s | 0.001228s | 0.001204s | byte equality observed |
| alloc_full_test.test | 6 | 0.003819s | 0.003805s | 0.003890s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001117s | 0.001154s | 0.001130s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001179s | 0.001208s | 0.001158s | byte equality observed |
| common_iterator_test.test | 10 | 0.000580s | 0.000577s | 0.001180s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001412s | 0.001332s | 0.001339s | byte equality observed |
| deque_options_test.test | 10 | 0.001228s | 0.001294s | 0.001222s | byte equality observed |
| deque_test.test | 1 | 0.477688s | 0.483984s | 0.586597s | byte equality observed |
| devector_options_test.test | 10 | 0.001363s | 0.001250s | 0.001242s | byte equality observed |
| devector_test.test | 4 | 0.003615s | 0.003531s | 0.004786s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.001089s | 0.001093s | 0.001070s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.001076s | 0.001080s | 0.001066s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.001087s | 0.001107s | 0.001066s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.001086s | 0.001086s | 0.001087s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.001075s | 0.001080s | 0.001077s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.001108s | 0.001089s | 0.001084s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.001095s | 0.001086s | 0.001085s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.001091s | 0.001091s | 0.001085s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.001132s | 0.001089s | 0.001081s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.001097s | 0.001101s | 0.001103s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.001066s | 0.001077s | 0.001084s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.001106s | 0.001085s | 0.001098s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.001097s | 0.001083s | 0.001104s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.006958s | 0.006713s | 0.006777s | byte equality observed |
| flat_map_test.test | 3 | 0.007415s | 0.007198s | 0.007018s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007074s | 0.006411s | 0.007022s | byte equality observed |
| flat_set_test.test | 3 | 0.006923s | 0.006199s | 0.006897s | byte equality observed |
| flat_tree_test.test | 10 | 0.001120s | 0.001095s | 0.001107s | byte equality observed |
| global_resource_test.test | 10 | 0.001141s | 0.001126s | 0.001139s | byte equality observed |
| hub_api_test.test | 7 | 0.002973s | 0.002681s | 0.002645s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.001105s | 0.001101s | 0.001109s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.074038s | 0.081525s | 0.074260s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001250s | 0.001197s | 0.001179s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001174s | 0.001264s | 0.001150s | byte equality observed |
| hub_sort_test.test | 1 | 0.520310s | 0.512334s | 0.492887s | byte equality observed |
| hub_stability_test.test | 10 | 0.001365s | 0.001408s | 0.001422s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.001120s | 0.001129s | 0.001116s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001150s | 0.001165s | 0.001140s | byte equality observed |
| is_constructible_test.test | 10 | 0.000554s | 0.000545s | 0.001091s | byte equality observed |
| list_test.test | 1 | 0.021193s | 0.021021s | 0.021230s | byte equality observed |
| map_test.test | 2 | 0.009324s | 0.009323s | 0.009145s | byte equality observed |
| memory_resource_test.test | 10 | 0.001127s | 0.001125s | 0.001134s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001143s | 0.001147s | 0.001169s | byte equality observed |
| nest_api_test.test | 9 | 0.001904s | 0.001950s | 0.001956s | byte equality observed |
| nest_test.test | 10 | 0.001159s | 0.001179s | 0.001152s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001666s | 0.001674s | 0.001677s | byte equality observed |
| node_allocator_test.test | 3 | 0.008663s | 0.008576s | 0.009188s | byte equality observed |
| node_handle_test.test | 10 | 0.001129s | 0.001125s | 0.001124s | byte equality observed |
| null_iterators_test.test | 10 | 0.001137s | 0.001092s | 0.001124s | byte equality observed |
| pair_test.test | 10 | 0.001106s | 0.001094s | 0.001116s | byte equality observed |
| pmr_deque_test.test | 10 | 0.001112s | 0.001087s | 0.001093s | byte equality observed |
| pmr_devector_test.test | 10 | 0.001097s | 0.001084s | 0.001101s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.001091s | 0.001081s | 0.001114s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.001102s | 0.001097s | 0.001108s | byte equality observed |
| pmr_hub_test.test | 10 | 0.001100s | 0.001095s | 0.001097s | byte equality observed |
| pmr_list_test.test | 10 | 0.001096s | 0.001089s | 0.001125s | byte equality observed |
| pmr_map_test.test | 10 | 0.001092s | 0.001103s | 0.001099s | byte equality observed |
| pmr_nest_test.test | 10 | 0.001090s | 0.001106s | 0.001136s | byte equality observed |
| pmr_set_test.test | 10 | 0.001092s | 0.001112s | 0.001153s | byte equality observed |
| pmr_slist_test.test | 10 | 0.001107s | 0.001099s | 0.001192s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.001115s | 0.001097s | 0.001183s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.001122s | 0.001116s | 0.001222s | byte equality observed |
| pmr_string_test.test | 10 | 0.000543s | 0.000553s | 0.001218s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000536s | 0.000557s | 0.001220s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001181s | 0.001174s | 0.001221s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001118s | 0.001186s | 0.001257s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001179s | 0.001179s | 0.001220s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001217s | 0.001204s | 0.001203s | byte equality observed |
| segtor_options_test.test | 10 | 0.001194s | 0.001253s | 0.001208s | byte equality observed |
| segtor_test.test | 1 | 0.481463s | 0.441688s | 0.453912s | byte equality observed |
| set_test.test | 2 | 0.013100s | 0.011709s | 0.013175s | byte equality observed |
| slist_test.test | 1 | 0.020243s | 0.020113s | 0.020172s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001280s | 0.001246s | 0.001230s | byte equality observed |
| small_vector_test.test | 5 | 0.002411s | 0.002197s | 0.004073s | byte equality observed |
| stable_vector_test.test | 1 | 0.029110s | 0.029448s | 0.030643s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001214s | 0.001154s | 0.001209s | byte equality observed |
| static_vector_test.test | 10 | 0.001523s | 0.001449s | 0.001514s | byte equality observed |
| string_options_test.test | 10 | 0.001182s | 0.001182s | 0.001153s | byte equality observed |
| string_test.test | 2 | 0.014355s | 0.015255s | 0.014719s | byte equality observed |
| string_view_compat_test.test | 10 | 0.001131s | 0.001126s | 0.001124s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001188s | 0.001183s | 0.001178s | byte equality observed |
| throw_exception_test.test | 10 | 0.001115s | 0.001108s | 0.001097s | byte equality observed |
| tree_test.test | 10 | 0.001117s | 0.001100s | 0.001091s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001180s | 0.001186s | 0.001166s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.001113s | 0.001104s | 0.001095s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000544s | 0.000546s | 0.001078s | byte equality observed |
| vector_options_test.test | 10 | 0.001288s | 0.001252s | 0.001253s | byte equality observed |
| vector_test.test | 4 | 0.003909s | 0.003808s | 0.005485s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
