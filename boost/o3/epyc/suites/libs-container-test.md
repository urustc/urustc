# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 7.572125 | 42.518589 | 37.891144 | 0.007036 | 0.006545 | 0.009753 |
| vector_options_test.test | RUN | 0.443703 | 1.962692 | 1.830707 | 0.002356 | 0.002169 | 0.002491 |
| uses_allocator_test.test | RUN | 0.085894 | 0.174211 | 0.249115 | 0.000877 | 0.000839 | 0.002078 |
| uses_allocator_construction_test.test | RUN | 0.250524 | 0.645378 | 0.786602 | 0.001936 | 0.002036 | 0.002216 |
| unsynchronized_pool_resource_test.test | RUN | 0.322744 | 1.842057 | 1.076943 | 0.001912 | 0.001883 | 0.002261 |
| tree_test.test | RUN | 1.211045 | 6.332563 | 5.688635 | 0.001906 | 0.002044 | 0.001924 |
| throw_exception_test.test | RUN | 0.177578 | 0.369011 | 0.601666 | 0.001961 | 0.001941 | 0.001967 |
| synchronized_pool_resource_test.test | RUN | 0.319639 | 1.866809 | 1.166709 | 0.002154 | 0.002240 | 0.002384 |
| string_view_compat_test.test | RUN | 0.507842 | 3.680534 | 2.172381 | 0.002058 | 0.002119 | 0.002078 |
| string_test.test | RUN | 1.994177 | 13.589985 | 10.609299 | 0.023819 | 0.021492 | 0.022063 |
| string_options_test.test | RUN | 0.401065 | 2.955530 | 1.790411 | 0.002047 | 0.002007 | 0.001651 |
| static_vector_test.test | RUN | 2.001842 | 11.072743 | 10.821762 | 0.002896 | 0.002774 | 0.002770 |
| static_vector_options_test.test | RUN | 0.290831 | 0.799883 | 1.060570 | 0.002063 | 0.002323 | 0.002169 |
| stable_vector_test.test | RUN | 4.309299 | 22.622152 | 19.658980 | 0.036531 | 0.037050 | 0.039004 |
| small_vector_test.test | RUN | 2.923063 | 16.017543 | 14.776909 | 0.004270 | 0.003986 | 0.007289 |
| small_vector_options_test.test | RUN | 0.490625 | 2.023987 | 2.023564 | 0.002183 | 0.002304 | 0.002254 |
| slist_test.test | RUN | 2.799693 | 14.392384 | 12.965063 | 0.033483 | 0.033820 | 0.033742 |
| set_test.test | RUN | 4.224780 | 27.229734 | 23.603987 | 0.020011 | 0.018377 | 0.019423 |
| segtor_test.test | RUN | 5.035051 | 29.436668 | 25.762178 | 0.863167 | 0.912272 | 0.902178 |
| segtor_options_test.test | RUN | 0.321497 | 0.851416 | 1.312008 | 0.001984 | 0.002180 | 0.001799 |
| scoped_allocator_usage_test.test | RUN | 1.072691 | 4.525799 | 4.757613 | 0.001721 | 0.001907 | 0.002000 |
| scoped_allocator_adaptor_test.test | RUN | 0.542824 | 1.326865 | 2.157767 | 0.002014 | 0.001899 | 0.002009 |
| resource_adaptor_test.test | RUN | 0.266570 | 0.791700 | 0.957780 | 0.001998 | 0.002132 | 0.001914 |
| polymorphic_allocator_test.test | RUN | 0.229103 | 0.636823 | 0.838625 | 0.001723 | 0.001888 | 0.002007 |
| pmr_vector_test.test | RUN | 0.131798 | 0.261051 | 0.454657 | 0.000679 | 0.000907 | 0.001927 |
| pmr_string_test.test | RUN | 0.259508 | 0.540966 | 0.850374 | 0.000855 | 0.000856 | 0.001915 |
| pmr_stable_vector_test.test | RUN | 0.266689 | 0.804899 | 1.039573 | 0.001829 | 0.001938 | 0.001988 |
| pmr_small_vector_test.test | RUN | 0.156219 | 0.343903 | 0.546776 | 0.002004 | 0.001987 | 0.002058 |
| pmr_slist_test.test | RUN | 0.210805 | 1.035539 | 0.977000 | 0.002016 | 0.002168 | 0.001990 |
| pmr_set_test.test | RUN | 0.228998 | 0.552042 | 0.863147 | 0.001784 | 0.001771 | 0.002062 |
| pmr_nest_test.test | RUN | 0.187969 | 0.399629 | 0.543538 | 0.002058 | 0.002020 | 0.001850 |
| pmr_map_test.test | RUN | 0.244530 | 0.582624 | 0.805243 | 0.001862 | 0.001875 | 0.002088 |
| pmr_list_test.test | RUN | 0.166624 | 0.373818 | 0.517277 | 0.001686 | 0.002116 | 0.001847 |
| pmr_hub_test.test | RUN | 0.228949 | 0.519945 | 0.765705 | 0.001815 | 0.001808 | 0.001609 |
| pmr_flat_set_test.test | RUN | 0.176606 | 0.384620 | 0.652898 | 0.002000 | 0.001712 | 0.002106 |
| pmr_flat_map_test.test | RUN | 0.184123 | 0.437763 | 0.726265 | 0.001763 | 0.002142 | 0.001616 |
| pmr_devector_test.test | RUN | 0.142352 | 0.389566 | 0.561018 | 0.001860 | 0.001735 | 0.001735 |
| pmr_deque_test.test | RUN | 0.136432 | 0.302020 | 0.556252 | 0.001900 | 0.001971 | 0.002208 |
| pair_test.test | RUN | 0.300032 | 0.787385 | 1.218770 | 0.002022 | 0.001986 | 0.001718 |
| null_iterators_test.test | RUN | 0.547719 | 1.490343 | 2.045293 | 0.002084 | 0.001964 | 0.002086 |
| node_handle_test.test | RUN | 0.241891 | 1.838605 | 0.859974 | 0.001805 | 0.002008 | 0.002112 |
| node_allocator_test.test | RUN | 3.189766 | 17.728306 | 16.188954 | 0.012829 | 0.013319 | 0.013676 |
| new_delete_resource_test.test | RUN | 0.308609 | 1.131211 | 1.175489 | 0.002986 | 0.002931 | 0.002711 |
| nest_test.test | RUN | 0.716412 | 4.879621 | 3.482048 | 0.001625 | 0.002020 | 0.001774 |
| nest_api_test.test | RUN | 1.166766 | 9.306984 | 6.842803 | 0.003087 | 0.003227 | 0.003176 |
| monotonic_buffer_resource_test.test | RUN | 0.306252 | 1.982694 | 1.059198 | 0.002074 | 0.002208 | 0.001902 |
| memory_resource_test.test | RUN | 0.182318 | 0.578722 | 0.687254 | 0.002043 | 0.001960 | 0.001827 |
| map_test.test | RUN | 5.680058 | 30.272856 | 34.405885 | 0.014033 | 0.014331 | 0.014120 |
| list_test.test | RUN | 2.967449 | 15.495809 | 14.082177 | 0.033201 | 0.029943 | 0.033950 |
| is_constructible_test.test | RUN | 0.109191 | 0.206820 | 0.330997 | 0.000855 | 0.000901 | 0.002023 |
| insert_vs_emplace_test.test | RUN | 0.323938 | 1.309443 | 2.082383 | 0.002146 | 0.002304 | 0.001912 |
| hub_uses_allocator_test.test | RUN | 0.366892 | 1.111991 | 1.451552 | 0.001738 | 0.002251 | 0.001956 |
| hub_stability_test.test | RUN | 0.796235 | 5.036803 | 4.679929 | 0.002204 | 0.002450 | 0.002491 |
| hub_sort_test.test | RUN | 0.518301 | 2.371474 | 2.374299 | 0.633388 | 0.632886 | 0.609564 |
| hub_pocxx_test.test | RUN | 0.423994 | 2.715123 | 1.807163 | 0.002005 | 0.002196 | 0.002052 |
| hub_new_extended_alignment_test.test | RUN | 0.263395 | 0.833297 | 0.999869 | 0.001978 | 0.002010 | 0.001728 |
| hub_exception_safety_test.test | RUN | 0.897370 | 6.472326 | 4.979441 | 0.112701 | 0.114891 | 0.117747 |
| hub_empty_sort_test.test | RUN | 0.319496 | 0.763608 | 1.214384 | 0.002031 | 0.001964 | 0.002116 |
| hub_api_test.test | RUN | 2.760820 | 25.545054 | 14.776596 | 0.004872 | 0.004449 | 0.004149 |
| global_resource_test.test | RUN | 0.176347 | 0.537938 | 0.621174 | 0.001946 | 0.002016 | 0.002066 |
| flat_tree_test.test | RUN | 5.148291 | 38.373683 | 28.547641 | 0.001962 | 0.001880 | 0.002004 |
| flat_set_test.test | RUN | 6.481870 | 49.099859 | 35.860230 | 0.010778 | 0.009246 | 0.010152 |
| flat_set_adaptor_test.test | RUN | 4.778020 | 43.599604 | 28.562884 | 0.010682 | 0.009725 | 0.010866 |
| flat_map_test.test | RUN | 10.157514 | 72.869751 | 59.217465 | 0.011862 | 0.011533 | 0.011072 |
| flat_map_adaptor_test.test | RUN | 6.459945 | 53.186578 | 43.006115 | 0.010286 | 0.010221 | 0.010588 |
| explicit_inst_vector_test.test | RUN | 1.087068 | 7.378589 | 6.305026 | 0.001855 | 0.002008 | 0.002030 |
| explicit_inst_string_test.test | RUN | 1.470416 | 12.613338 | 8.908965 | 0.001900 | 0.001954 | 0.001727 |
| explicit_inst_static_vector_test.test | RUN | 0.155865 | 0.495948 | 0.717810 | 0.001928 | 0.002014 | 0.002026 |
| explicit_inst_stable_vector_test.test | RUN | 0.883224 | 4.557077 | 4.242378 | 0.002076 | 0.002145 | 0.001843 |
| explicit_inst_small_vector_test.test | RUN | 0.773532 | 4.150775 | 3.857198 | 0.001970 | 0.002030 | 0.001938 |
| explicit_inst_slist_test.test | RUN | 0.599283 | 3.783376 | 3.132834 | 0.001973 | 0.002104 | 0.002014 |
| explicit_inst_set_test.test | RUN | 0.818776 | 4.440533 | 3.625272 | 0.001938 | 0.002082 | 0.002038 |
| explicit_inst_map_test.test | RUN | 0.903392 | 4.578242 | 3.972304 | 0.001855 | 0.002030 | 0.001930 |
| explicit_inst_list_test.test | RUN | 0.208833 | 1.041309 | 1.011846 | 0.001941 | 0.002025 | 0.001884 |
| explicit_inst_flat_set_test.test | RUN | 4.192874 | 32.542214 | 21.451534 | 0.001944 | 0.002067 | 0.001914 |
| explicit_inst_flat_map_test.test | RUN | 4.592823 | 33.942194 | 24.633339 | 0.002209 | 0.002000 | 0.001864 |
| explicit_inst_devector_test.test | RUN | 0.623123 | 4.225064 | 3.243529 | 0.001957 | 0.001961 | 0.002009 |
| explicit_inst_deque_test.test | RUN | 0.662500 | 4.476788 | 3.387406 | 0.002125 | 0.001973 | 0.001986 |
| devector_test.test | RUN | 8.182240 | 52.412001 | 37.560628 | 0.004210 | 0.004126 | 0.005002 |
| devector_options_test.test | RUN | 0.404044 | 2.577236 | 1.819033 | 0.002256 | 0.002370 | 0.002446 |
| deque_test.test | RUN | 5.241444 | 31.099856 | 28.054786 | 0.424887 | 0.428013 | 0.536789 |
| deque_options_test.test | RUN | 0.335189 | 0.888652 | 1.426109 | 0.002053 | 0.002130 | 0.002330 |
| copy_move_algo_test.test | RUN | 0.302361 | 1.157580 | 1.362120 | 0.002254 | 0.002294 | 0.001803 |
| common_iterator_test.test | RUN | 0.024535 | 0.063213 | 0.053160 | 0.000852 | 0.000855 | 0.001601 |
| boost_iterator_comp_test.test | RUN | 0.458035 | 1.411158 | 1.936549 | 0.001853 | 0.002058 | 0.002125 |
| allocator_traits_test.test | RUN | 0.285175 | 0.643194 | 0.885590 | 0.001738 | 0.001822 | 0.002066 |
| alloc_full_test.test | RUN | 0.292696 | 1.221728 | 1.302112 | 0.006125 | 0.006321 | 0.005415 |
| alloc_basic_test.test | RUN | 0.249388 | 0.923442 | 0.973138 | 0.001806 | 0.002112 | 0.002244 |
| adaptive_pool_test.test | RUN | 2.523868 | 12.920223 | 16.501085 | 0.012561 | 0.011619 | 0.019580 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.998×, 1.005× | 1.004× |
| clang | 1.058× | 1.055×, 1.061× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.013397s | 0.011980s | 0.013354s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001236s | 0.001246s | 0.001244s | byte equality observed |
| alloc_full_test.test | 6 | 0.003763s | 0.003697s | 0.003897s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001160s | 0.001141s | 0.001144s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001228s | 0.001259s | 0.001165s | byte equality observed |
| common_iterator_test.test | 10 | 0.000571s | 0.000569s | 0.001217s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001390s | 0.001337s | 0.001384s | byte equality observed |
| deque_options_test.test | 10 | 0.001289s | 0.001379s | 0.001224s | byte equality observed |
| deque_test.test | 1 | 0.464875s | 0.471802s | 0.585871s | byte equality observed |
| devector_options_test.test | 10 | 0.001384s | 0.001284s | 0.001271s | byte equality observed |
| devector_test.test | 4 | 0.003621s | 0.003568s | 0.004802s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.001111s | 0.001128s | 0.001092s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.001106s | 0.001107s | 0.001084s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.001116s | 0.001125s | 0.001079s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.001109s | 0.001126s | 0.001083s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.001103s | 0.001106s | 0.001076s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.001118s | 0.001115s | 0.001104s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.001105s | 0.001130s | 0.001083s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.001101s | 0.001116s | 0.001095s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.001117s | 0.001112s | 0.001101s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.001118s | 0.001119s | 0.001105s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.001096s | 0.001109s | 0.001094s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.001112s | 0.001127s | 0.001102s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.001110s | 0.001113s | 0.001113s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.007047s | 0.006741s | 0.006876s | byte equality observed |
| flat_map_test.test | 3 | 0.007563s | 0.007203s | 0.007013s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007124s | 0.006419s | 0.007032s | byte equality observed |
| flat_set_test.test | 3 | 0.007055s | 0.006233s | 0.006861s | byte equality observed |
| flat_tree_test.test | 10 | 0.001122s | 0.001122s | 0.001101s | byte equality observed |
| global_resource_test.test | 10 | 0.001151s | 0.001135s | 0.001131s | byte equality observed |
| hub_api_test.test | 6 | 0.003260s | 0.002668s | 0.002637s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.001124s | 0.001111s | 0.001100s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.073916s | 0.078704s | 0.074973s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001227s | 0.001220s | 0.001168s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001192s | 0.001232s | 0.001165s | byte equality observed |
| hub_sort_test.test | 1 | 0.515610s | 0.506321s | 0.490101s | byte equality observed |
| hub_stability_test.test | 10 | 0.001381s | 0.001411s | 0.001427s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.001116s | 0.001111s | 0.001150s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001169s | 0.001159s | 0.001192s | byte equality observed |
| is_constructible_test.test | 10 | 0.000550s | 0.000551s | 0.001106s | byte equality observed |
| list_test.test | 1 | 0.021336s | 0.021100s | 0.021258s | byte equality observed |
| map_test.test | 3 | 0.009425s | 0.009376s | 0.009182s | byte equality observed |
| memory_resource_test.test | 10 | 0.001140s | 0.001147s | 0.001153s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001155s | 0.001149s | 0.001158s | byte equality observed |
| nest_api_test.test | 10 | 0.001932s | 0.001953s | 0.002010s | byte equality observed |
| nest_test.test | 10 | 0.001173s | 0.001173s | 0.001177s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001667s | 0.001665s | 0.001678s | byte equality observed |
| node_allocator_test.test | 3 | 0.008749s | 0.008424s | 0.008629s | byte equality observed |
| node_handle_test.test | 10 | 0.001155s | 0.001153s | 0.001142s | byte equality observed |
| null_iterators_test.test | 10 | 0.001140s | 0.001125s | 0.001130s | byte equality observed |
| pair_test.test | 10 | 0.001126s | 0.001132s | 0.001135s | byte equality observed |
| pmr_deque_test.test | 10 | 0.001125s | 0.001115s | 0.001122s | byte equality observed |
| pmr_devector_test.test | 10 | 0.001113s | 0.001136s | 0.001146s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.001141s | 0.001115s | 0.001124s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.001133s | 0.001107s | 0.001120s | byte equality observed |
| pmr_hub_test.test | 10 | 0.001113s | 0.001114s | 0.001131s | byte equality observed |
| pmr_list_test.test | 10 | 0.001124s | 0.001109s | 0.001139s | byte equality observed |
| pmr_map_test.test | 10 | 0.001112s | 0.001118s | 0.001145s | byte equality observed |
| pmr_nest_test.test | 10 | 0.001137s | 0.001124s | 0.001211s | byte equality observed |
| pmr_set_test.test | 10 | 0.001123s | 0.001126s | 0.001164s | byte equality observed |
| pmr_slist_test.test | 10 | 0.001116s | 0.001118s | 0.001172s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.001113s | 0.001126s | 0.001204s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.001117s | 0.001135s | 0.001186s | byte equality observed |
| pmr_string_test.test | 10 | 0.000564s | 0.000562s | 0.001151s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000557s | 0.000554s | 0.001217s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001172s | 0.001156s | 0.001210s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001223s | 0.001187s | 0.001267s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001247s | 0.001214s | 0.001192s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001247s | 0.001205s | 0.001248s | byte equality observed |
| segtor_options_test.test | 10 | 0.001205s | 0.001221s | 0.001186s | byte equality observed |
| segtor_test.test | 1 | 0.451475s | 0.453735s | 0.462620s | byte equality observed |
| set_test.test | 2 | 0.013346s | 0.011709s | 0.013184s | byte equality observed |
| slist_test.test | 1 | 0.020282s | 0.020185s | 0.020326s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001256s | 0.001213s | 0.001199s | byte equality observed |
| small_vector_test.test | 5 | 0.002384s | 0.002177s | 0.004046s | byte equality observed |
| stable_vector_test.test | 1 | 0.029239s | 0.029591s | 0.030699s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001206s | 0.001171s | 0.001187s | byte equality observed |
| static_vector_test.test | 10 | 0.001540s | 0.001468s | 0.001495s | byte equality observed |
| string_options_test.test | 10 | 0.001195s | 0.001181s | 0.001157s | byte equality observed |
| string_test.test | 2 | 0.014915s | 0.015341s | 0.014896s | byte equality observed |
| string_view_compat_test.test | 10 | 0.001136s | 0.001124s | 0.001116s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001195s | 0.001177s | 0.001164s | byte equality observed |
| throw_exception_test.test | 10 | 0.001117s | 0.001101s | 0.001092s | byte equality observed |
| tree_test.test | 10 | 0.001138s | 0.001106s | 0.001097s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001197s | 0.001170s | 0.001160s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.001126s | 0.001102s | 0.001092s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000549s | 0.000528s | 0.001069s | byte equality observed |
| vector_options_test.test | 10 | 0.001285s | 0.001258s | 0.001249s | byte equality observed |
| vector_test.test | 4 | 0.003902s | 0.003814s | 0.005484s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
