# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 7.319073 | 42.722005 | 39.052811 | 0.006686 | 0.006531 | 0.009518 |
| vector_options_test.test | RUN | 0.432506 | 1.944820 | 1.744994 | 0.002076 | 0.002312 | 0.002362 |
| uses_allocator_test.test | RUN | 0.081120 | 0.168590 | 0.239398 | 0.000781 | 0.000897 | 0.001943 |
| uses_allocator_construction_test.test | RUN | 0.259481 | 0.636843 | 0.886831 | 0.001830 | 0.002008 | 0.001910 |
| unsynchronized_pool_resource_test.test | RUN | 0.320676 | 1.843209 | 1.056137 | 0.001912 | 0.002050 | 0.002314 |
| tree_test.test | RUN | 1.236287 | 6.357009 | 5.664971 | 0.001800 | 0.001966 | 0.002080 |
| throw_exception_test.test | RUN | 0.152591 | 0.390360 | 0.543615 | 0.001673 | 0.001740 | 0.002094 |
| synchronized_pool_resource_test.test | RUN | 0.292348 | 1.830931 | 1.055726 | 0.001940 | 0.002296 | 0.002301 |
| string_view_compat_test.test | RUN | 0.495831 | 3.580947 | 2.098542 | 0.002026 | 0.002226 | 0.002244 |
| string_test.test | RUN | 1.948873 | 13.660651 | 10.873897 | 0.023320 | 0.021763 | 0.022578 |
| string_options_test.test | RUN | 0.399463 | 2.956330 | 1.859972 | 0.002062 | 0.002246 | 0.002216 |
| static_vector_test.test | RUN | 1.990611 | 11.231241 | 10.512674 | 0.002890 | 0.002890 | 0.002844 |
| static_vector_options_test.test | RUN | 0.289748 | 0.787348 | 1.085334 | 0.002151 | 0.002217 | 0.002163 |
| stable_vector_test.test | RUN | 4.241383 | 22.608376 | 20.143914 | 0.037354 | 0.037061 | 0.038909 |
| small_vector_test.test | RUN | 2.888945 | 15.853322 | 14.551859 | 0.003735 | 0.004112 | 0.007148 |
| small_vector_options_test.test | RUN | 0.485261 | 2.015612 | 2.054081 | 0.002218 | 0.002280 | 0.002272 |
| slist_test.test | RUN | 2.675609 | 14.535652 | 12.909364 | 0.033755 | 0.033760 | 0.032914 |
| set_test.test | RUN | 4.197628 | 27.256503 | 23.627639 | 0.020571 | 0.017725 | 0.019830 |
| segtor_test.test | RUN | 5.172484 | 29.828328 | 26.440840 | 0.873673 | 0.924963 | 0.898170 |
| segtor_options_test.test | RUN | 0.313317 | 0.844754 | 1.362727 | 0.001927 | 0.002012 | 0.002427 |
| scoped_allocator_usage_test.test | RUN | 1.048788 | 4.506097 | 4.605359 | 0.002252 | 0.002060 | 0.002046 |
| scoped_allocator_adaptor_test.test | RUN | 0.535278 | 1.309191 | 2.143501 | 0.002078 | 0.002266 | 0.001939 |
| resource_adaptor_test.test | RUN | 0.269278 | 0.796633 | 0.991647 | 0.002112 | 0.002184 | 0.001876 |
| polymorphic_allocator_test.test | RUN | 0.216447 | 0.623969 | 0.778702 | 0.001924 | 0.002086 | 0.001914 |
| pmr_vector_test.test | RUN | 0.122712 | 0.258091 | 0.439725 | 0.000884 | 0.000843 | 0.002060 |
| pmr_string_test.test | RUN | 0.247610 | 0.538864 | 0.817759 | 0.000818 | 0.000929 | 0.001955 |
| pmr_stable_vector_test.test | RUN | 0.256520 | 0.808467 | 1.092280 | 0.002158 | 0.002210 | 0.001788 |
| pmr_small_vector_test.test | RUN | 0.145065 | 0.337212 | 0.558546 | 0.001751 | 0.002058 | 0.002076 |
| pmr_slist_test.test | RUN | 0.205256 | 1.013292 | 1.036354 | 0.001889 | 0.002100 | 0.001568 |
| pmr_set_test.test | RUN | 0.229820 | 0.577361 | 0.832350 | 0.001653 | 0.002001 | 0.001679 |
| pmr_nest_test.test | RUN | 0.184347 | 0.401988 | 0.624424 | 0.001736 | 0.002088 | 0.002088 |
| pmr_map_test.test | RUN | 0.236815 | 0.596493 | 0.799734 | 0.001934 | 0.002073 | 0.001996 |
| pmr_list_test.test | RUN | 0.168577 | 0.366064 | 0.589136 | 0.001968 | 0.001977 | 0.002059 |
| pmr_hub_test.test | RUN | 0.232126 | 0.513884 | 0.762795 | 0.002022 | 0.002110 | 0.002070 |
| pmr_flat_set_test.test | RUN | 0.181542 | 0.383931 | 0.580945 | 0.001972 | 0.001943 | 0.001918 |
| pmr_flat_map_test.test | RUN | 0.209509 | 0.443128 | 0.744996 | 0.001865 | 0.002036 | 0.001901 |
| pmr_devector_test.test | RUN | 0.120425 | 0.387442 | 0.479435 | 0.001776 | 0.002135 | 0.002048 |
| pmr_deque_test.test | RUN | 0.138787 | 0.326631 | 0.476255 | 0.001740 | 0.002044 | 0.001868 |
| pair_test.test | RUN | 0.343058 | 0.756801 | 1.178451 | 0.001814 | 0.002058 | 0.002183 |
| null_iterators_test.test | RUN | 0.537263 | 1.478816 | 1.873081 | 0.002010 | 0.001944 | 0.001914 |
| node_handle_test.test | RUN | 0.209338 | 1.840595 | 0.803613 | 0.001764 | 0.002099 | 0.001975 |
| node_allocator_test.test | RUN | 3.103403 | 17.559157 | 16.273861 | 0.013371 | 0.013421 | 0.013669 |
| new_delete_resource_test.test | RUN | 0.300034 | 1.115279 | 1.075539 | 0.002791 | 0.002985 | 0.002848 |
| nest_test.test | RUN | 0.684952 | 4.957464 | 3.495912 | 0.001898 | 0.002053 | 0.001908 |
| nest_api_test.test | RUN | 1.132514 | 9.673058 | 7.203591 | 0.003180 | 0.002882 | 0.003210 |
| monotonic_buffer_resource_test.test | RUN | 0.300701 | 1.996947 | 0.879777 | 0.002077 | 0.002066 | 0.001564 |
| memory_resource_test.test | RUN | 0.185744 | 0.579336 | 0.656660 | 0.001946 | 0.002078 | 0.002034 |
| map_test.test | RUN | 5.514173 | 30.517438 | 34.593752 | 0.014366 | 0.014305 | 0.013897 |
| list_test.test | RUN | 2.819700 | 15.817487 | 14.260579 | 0.034396 | 0.034156 | 0.033819 |
| is_constructible_test.test | RUN | 0.122987 | 0.214643 | 0.399168 | 0.000963 | 0.000884 | 0.002031 |
| insert_vs_emplace_test.test | RUN | 0.352289 | 1.329491 | 2.087821 | 0.002146 | 0.001682 | 0.001949 |
| hub_uses_allocator_test.test | RUN | 0.366018 | 1.152687 | 1.497340 | 0.001932 | 0.001657 | 0.001968 |
| hub_stability_test.test | RUN | 0.720905 | 5.108794 | 4.887850 | 0.002388 | 0.002590 | 0.002569 |
| hub_sort_test.test | RUN | 0.475092 | 2.355384 | 2.328070 | 0.639419 | 0.641181 | 0.628696 |
| hub_pocxx_test.test | RUN | 0.442564 | 2.706262 | 1.823785 | 0.001894 | 0.002081 | 0.001695 |
| hub_new_extended_alignment_test.test | RUN | 0.263679 | 0.829257 | 0.996592 | 0.002451 | 0.002158 | 0.002188 |
| hub_exception_safety_test.test | RUN | 0.871968 | 6.304100 | 4.637839 | 0.102666 | 0.114698 | 0.112723 |
| hub_empty_sort_test.test | RUN | 0.291474 | 0.760962 | 1.224147 | 0.002252 | 0.002107 | 0.002290 |
| hub_api_test.test | RUN | 2.774159 | 26.324437 | 15.591426 | 0.004861 | 0.004630 | 0.004554 |
| global_resource_test.test | RUN | 0.171919 | 0.530169 | 0.655369 | 0.001794 | 0.002202 | 0.002236 |
| flat_tree_test.test | RUN | 5.108158 | 38.525385 | 27.642019 | 0.001901 | 0.002216 | 0.001953 |
| flat_set_test.test | RUN | 6.150368 | 49.077744 | 36.756812 | 0.011122 | 0.009838 | 0.010491 |
| flat_set_adaptor_test.test | RUN | 4.644128 | 43.451524 | 28.600841 | 0.010840 | 0.010254 | 0.010673 |
| flat_map_test.test | RUN | 9.528316 | 73.295385 | 59.715994 | 0.011582 | 0.010701 | 0.011463 |
| flat_map_adaptor_test.test | RUN | 6.360909 | 53.699121 | 42.747655 | 0.010764 | 0.010211 | 0.010610 |
| explicit_inst_vector_test.test | RUN | 1.053728 | 7.283735 | 6.305490 | 0.001857 | 0.002276 | 0.001957 |
| explicit_inst_string_test.test | RUN | 1.431241 | 12.886254 | 8.594226 | 0.001952 | 0.002031 | 0.001791 |
| explicit_inst_static_vector_test.test | RUN | 0.154763 | 0.499190 | 0.680396 | 0.001880 | 0.002161 | 0.001799 |
| explicit_inst_stable_vector_test.test | RUN | 0.864029 | 4.801367 | 3.904221 | 0.002033 | 0.002044 | 0.002163 |
| explicit_inst_small_vector_test.test | RUN | 0.757550 | 4.199644 | 3.807486 | 0.002016 | 0.002112 | 0.002098 |
| explicit_inst_slist_test.test | RUN | 0.585985 | 3.794179 | 2.940580 | 0.001904 | 0.002138 | 0.002124 |
| explicit_inst_set_test.test | RUN | 0.798443 | 4.340850 | 3.619723 | 0.001920 | 0.001872 | 0.001857 |
| explicit_inst_map_test.test | RUN | 0.883849 | 4.545929 | 3.878299 | 0.001789 | 0.002124 | 0.001925 |
| explicit_inst_list_test.test | RUN | 0.216765 | 1.050560 | 0.960213 | 0.001716 | 0.001852 | 0.001950 |
| explicit_inst_flat_set_test.test | RUN | 4.258936 | 32.669278 | 20.996291 | 0.001996 | 0.002026 | 0.002124 |
| explicit_inst_flat_map_test.test | RUN | 4.636651 | 34.116891 | 24.318902 | 0.001888 | 0.002084 | 0.002093 |
| explicit_inst_devector_test.test | RUN | 0.612950 | 4.208682 | 3.221413 | 0.001904 | 0.002080 | 0.001962 |
| explicit_inst_deque_test.test | RUN | 0.628818 | 4.669839 | 3.445008 | 0.001652 | 0.001972 | 0.002164 |
| devector_test.test | RUN | 7.535859 | 54.190658 | 41.357346 | 0.004120 | 0.004053 | 0.005216 |
| devector_options_test.test | RUN | 0.396695 | 2.611319 | 2.055524 | 0.002396 | 0.002338 | 0.002280 |
| deque_test.test | RUN | 5.537959 | 26.433934 | 26.313076 | 0.914081 | 0.426840 | 0.538630 |
| deque_options_test.test | RUN | 0.316870 | 0.964533 | 1.390039 | 0.002098 | 0.002156 | 0.002135 |
| copy_move_algo_test.test | RUN | 0.308151 | 1.139972 | 1.327875 | 0.002198 | 0.002133 | 0.002064 |
| common_iterator_test.test | RUN | 0.026170 | 0.060042 | 0.068957 | 0.000840 | 0.000771 | 0.001888 |
| boost_iterator_comp_test.test | RUN | 0.440560 | 1.357580 | 1.970932 | 0.001821 | 0.002122 | 0.001933 |
| allocator_traits_test.test | RUN | 0.271401 | 0.613488 | 0.808001 | 0.001961 | 0.002148 | 0.001844 |
| alloc_full_test.test | RUN | 0.278901 | 1.247150 | 1.254992 | 0.005881 | 0.006082 | 0.006261 |
| alloc_basic_test.test | RUN | 0.237565 | 0.907133 | 0.925433 | 0.002014 | 0.002286 | 0.002244 |
| adaptive_pool_test.test | RUN | 2.644355 | 18.576664 | 10.878689 | 0.012253 | 0.011564 | 0.012733 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.017×, 0.994× | 0.991× |
| clang | 1.058× | 1.054×, 1.062× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.013382s | 0.012109s | 0.013504s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001258s | 0.001239s | 0.001246s | byte equality observed |
| alloc_full_test.test | 6 | 0.003804s | 0.003698s | 0.003949s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001175s | 0.001167s | 0.001138s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001243s | 0.001226s | 0.001170s | byte equality observed |
| common_iterator_test.test | 10 | 0.000585s | 0.000595s | 0.001235s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001442s | 0.001331s | 0.001368s | byte equality observed |
| deque_options_test.test | 10 | 0.001257s | 0.001349s | 0.001276s | byte equality observed |
| deque_test.test | 1 | 0.465861s | 0.468233s | 0.598720s | byte equality observed |
| devector_options_test.test | 10 | 0.001395s | 0.001298s | 0.001293s | byte equality observed |
| devector_test.test | 4 | 0.003703s | 0.003625s | 0.004867s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.001125s | 0.001119s | 0.001098s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.001106s | 0.001099s | 0.001092s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.001122s | 0.001124s | 0.001096s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.001115s | 0.001118s | 0.001086s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.001100s | 0.001100s | 0.001075s | byte equality observed |
| explicit_inst_map_test.test | 9 | 0.001125s | 0.001129s | 0.001075s | byte equality observed |
| explicit_inst_set_test.test | 8 | 0.001114s | 0.001111s | 0.001108s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.001118s | 0.001108s | 0.001082s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.001120s | 0.001109s | 0.001092s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.001127s | 0.001120s | 0.001090s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.001105s | 0.001090s | 0.001086s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.001126s | 0.001118s | 0.001101s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.001117s | 0.001101s | 0.001125s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.007117s | 0.006783s | 0.006790s | byte equality observed |
| flat_map_test.test | 3 | 0.007827s | 0.007332s | 0.007043s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007325s | 0.006500s | 0.007055s | byte equality observed |
| flat_set_test.test | 3 | 0.007330s | 0.006530s | 0.006989s | byte equality observed |
| flat_tree_test.test | 10 | 0.001215s | 0.001135s | 0.001131s | byte equality observed |
| global_resource_test.test | 10 | 0.001149s | 0.001148s | 0.001163s | byte equality observed |
| hub_api_test.test | 6 | 0.003298s | 0.002708s | 0.002788s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.001134s | 0.001133s | 0.001138s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.080106s | 0.083396s | 0.078032s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001268s | 0.001322s | 0.001159s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001203s | 0.001216s | 0.001147s | byte equality observed |
| hub_sort_test.test | 1 | 0.524747s | 0.523213s | 0.494681s | byte equality observed |
| hub_stability_test.test | 9 | 0.001406s | 0.001388s | 0.001560s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.001140s | 0.001132s | 0.001150s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001161s | 0.001150s | 0.001175s | byte equality observed |
| is_constructible_test.test | 10 | 0.000543s | 0.000544s | 0.001101s | byte equality observed |
| list_test.test | 1 | 0.021564s | 0.020999s | 0.021449s | byte equality observed |
| map_test.test | 2 | 0.009605s | 0.009485s | 0.009538s | byte equality observed |
| memory_resource_test.test | 10 | 0.001188s | 0.001142s | 0.001166s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001154s | 0.001151s | 0.001150s | byte equality observed |
| nest_api_test.test | 9 | 0.001945s | 0.001998s | 0.001978s | byte equality observed |
| nest_test.test | 10 | 0.001180s | 0.001219s | 0.001193s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001724s | 0.001784s | 0.001718s | byte equality observed |
| node_allocator_test.test | 3 | 0.009058s | 0.008979s | 0.009014s | byte equality observed |
| node_handle_test.test | 10 | 0.001205s | 0.001186s | 0.001206s | byte equality observed |
| null_iterators_test.test | 10 | 0.001169s | 0.001122s | 0.001163s | byte equality observed |
| pair_test.test | 10 | 0.001154s | 0.001134s | 0.001184s | byte equality observed |
| pmr_deque_test.test | 10 | 0.001131s | 0.001148s | 0.001147s | byte equality observed |
| pmr_devector_test.test | 10 | 0.001141s | 0.001139s | 0.001147s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.001143s | 0.001138s | 0.001158s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.001127s | 0.001144s | 0.001142s | byte equality observed |
| pmr_hub_test.test | 10 | 0.001119s | 0.001129s | 0.001113s | byte equality observed |
| pmr_list_test.test | 10 | 0.001150s | 0.001139s | 0.001147s | byte equality observed |
| pmr_map_test.test | 10 | 0.001142s | 0.001158s | 0.001162s | byte equality observed |
| pmr_nest_test.test | 10 | 0.001129s | 0.001141s | 0.001132s | byte equality observed |
| pmr_set_test.test | 10 | 0.001121s | 0.001122s | 0.001203s | byte equality observed |
| pmr_slist_test.test | 10 | 0.001135s | 0.001123s | 0.001204s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.001143s | 0.001115s | 0.001221s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.001148s | 0.001147s | 0.001162s | byte equality observed |
| pmr_string_test.test | 10 | 0.000568s | 0.000558s | 0.001165s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000565s | 0.000556s | 0.001190s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001226s | 0.001239s | 0.001206s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001192s | 0.001127s | 0.001244s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001203s | 0.001231s | 0.001219s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001274s | 0.001214s | 0.001248s | byte equality observed |
| segtor_options_test.test | 10 | 0.001238s | 0.001192s | 0.001201s | byte equality observed |
| segtor_test.test | 1 | 0.453291s | 0.465682s | 0.455166s | byte equality observed |
| set_test.test | 2 | 0.013506s | 0.011801s | 0.013218s | byte equality observed |
| slist_test.test | 1 | 0.020702s | 0.020252s | 0.020370s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001325s | 0.001233s | 0.001219s | byte equality observed |
| small_vector_test.test | 5 | 0.002396s | 0.002204s | 0.004085s | byte equality observed |
| stable_vector_test.test | 1 | 0.029393s | 0.029603s | 0.031027s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001253s | 0.001173s | 0.001218s | byte equality observed |
| static_vector_test.test | 10 | 0.001559s | 0.001470s | 0.001521s | byte equality observed |
| string_options_test.test | 10 | 0.001204s | 0.001179s | 0.001169s | byte equality observed |
| string_test.test | 2 | 0.015077s | 0.015517s | 0.015098s | byte equality observed |
| string_view_compat_test.test | 10 | 0.001206s | 0.001201s | 0.001168s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001195s | 0.001234s | 0.001232s | byte equality observed |
| throw_exception_test.test | 10 | 0.001111s | 0.001115s | 0.001141s | byte equality observed |
| tree_test.test | 10 | 0.001119s | 0.001149s | 0.001171s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001199s | 0.001214s | 0.001214s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.001114s | 0.001112s | 0.001118s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000555s | 0.000553s | 0.001100s | byte equality observed |
| vector_options_test.test | 10 | 0.001335s | 0.001338s | 0.001291s | byte equality observed |
| vector_test.test | 4 | 0.003862s | 0.003887s | 0.005516s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
