# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.537235 | 32.736139 | 27.609409 | 0.005934 | 0.005303 | 0.007611 |
| vector_options_test.test | RUN | 0.347570 | 1.490517 | 1.192206 | 0.001928 | 0.002068 | 0.002122 |
| uses_allocator_test.test | RUN | 0.063784 | 0.128093 | 0.164911 | 0.000668 | 0.000862 | 0.001745 |
| uses_allocator_construction_test.test | RUN | 0.187573 | 0.471074 | 0.593072 | 0.001718 | 0.001866 | 0.001774 |
| unsynchronized_pool_resource_test.test | RUN | 0.243399 | 1.266840 | 0.702936 | 0.001808 | 0.001748 | 0.001872 |
| tree_test.test | RUN | 0.956977 | 4.873895 | 3.959577 | 0.001422 | 0.001806 | 0.001688 |
| throw_exception_test.test | RUN | 0.121142 | 0.287976 | 0.350729 | 0.001833 | 0.001882 | 0.001756 |
| synchronized_pool_resource_test.test | RUN | 0.231242 | 1.390222 | 0.718777 | 0.001385 | 0.001925 | 0.001874 |
| string_view_compat_test.test | RUN | 0.397865 | 2.705199 | 1.408385 | 0.001764 | 0.001793 | 0.001754 |
| string_test.test | RUN | 1.780097 | 10.323556 | 7.647068 | 0.014822 | 0.015396 | 0.015484 |
| string_options_test.test | RUN | 0.310452 | 2.219599 | 1.245330 | 0.001964 | 0.002091 | 0.001846 |
| static_vector_test.test | RUN | 1.662095 | 8.779588 | 7.552709 | 0.002410 | 0.002411 | 0.002495 |
| static_vector_options_test.test | RUN | 0.233752 | 0.583310 | 0.713711 | 0.001794 | 0.001977 | 0.001880 |
| stable_vector_test.test | RUN | 3.878593 | 18.073513 | 14.347736 | 0.031371 | 0.031914 | 0.033297 |
| small_vector_test.test | RUN | 2.704897 | 12.834024 | 10.311516 | 0.003882 | 0.003444 | 0.005451 |
| small_vector_options_test.test | RUN | 0.374734 | 1.565611 | 1.400115 | 0.002050 | 0.002020 | 0.001960 |
| slist_test.test | RUN | 2.248115 | 11.497807 | 9.065529 | 0.024300 | 0.025106 | 0.025007 |
| set_test.test | RUN | 3.370461 | 21.518050 | 17.306739 | 0.014858 | 0.013594 | 0.014533 |
| segtor_test.test | RUN | 4.779620 | 23.039288 | 18.757986 | 0.726618 | 0.634800 | 0.661500 |
| segtor_options_test.test | RUN | 0.253680 | 0.666720 | 0.888241 | 0.001952 | 0.001972 | 0.001855 |
| scoped_allocator_usage_test.test | RUN | 0.844738 | 3.545017 | 3.230346 | 0.001642 | 0.001711 | 0.001654 |
| scoped_allocator_adaptor_test.test | RUN | 0.434611 | 1.004649 | 1.489360 | 0.001808 | 0.001659 | 0.003807 |
| resource_adaptor_test.test | RUN | 0.206010 | 0.618822 | 0.683343 | 0.001616 | 0.001807 | 0.001815 |
| polymorphic_allocator_test.test | RUN | 0.179686 | 0.535950 | 0.556966 | 0.001818 | 0.001905 | 0.001537 |
| pmr_vector_test.test | RUN | 0.097231 | 0.192580 | 0.274799 | 0.000822 | 0.000839 | 0.001600 |
| pmr_string_test.test | RUN | 0.200547 | 0.399047 | 0.555133 | 0.000815 | 0.000806 | 0.001675 |
| pmr_stable_vector_test.test | RUN | 0.208596 | 0.617727 | 0.713665 | 0.001742 | 0.001574 | 0.001742 |
| pmr_small_vector_test.test | RUN | 0.117644 | 0.253299 | 0.323741 | 0.001598 | 0.001632 | 0.001751 |
| pmr_slist_test.test | RUN | 0.164574 | 0.790091 | 0.724909 | 0.001529 | 0.001812 | 0.001726 |
| pmr_set_test.test | RUN | 0.176889 | 0.428278 | 0.557122 | 0.001828 | 0.001873 | 0.001584 |
| pmr_nest_test.test | RUN | 0.144011 | 0.298166 | 0.349706 | 0.001603 | 0.001617 | 0.001736 |
| pmr_map_test.test | RUN | 0.186658 | 0.439098 | 0.530612 | 0.001502 | 0.002014 | 0.001712 |
| pmr_list_test.test | RUN | 0.125786 | 0.274524 | 0.403190 | 0.001658 | 0.001649 | 0.001731 |
| pmr_hub_test.test | RUN | 0.176422 | 0.386284 | 0.508480 | 0.001806 | 0.002988 | 0.001740 |
| pmr_flat_set_test.test | RUN | 0.136241 | 0.288194 | 0.430658 | 0.001491 | 0.001861 | 0.001732 |
| pmr_flat_map_test.test | RUN | 0.165994 | 0.362794 | 0.439458 | 0.001797 | 0.001555 | 0.001658 |
| pmr_devector_test.test | RUN | 0.108797 | 0.302156 | 0.375842 | 0.001720 | 0.001791 | 0.001661 |
| pmr_deque_test.test | RUN | 0.109097 | 0.240223 | 0.335934 | 0.001534 | 0.001901 | 0.001860 |
| pair_test.test | RUN | 0.274332 | 0.559889 | 0.796608 | 0.001627 | 0.001888 | 0.001611 |
| null_iterators_test.test | RUN | 0.416021 | 1.150921 | 1.203916 | 0.001741 | 0.001817 | 0.001718 |
| node_handle_test.test | RUN | 0.189716 | 1.356259 | 0.528566 | 0.001821 | 0.001898 | 0.001646 |
| node_allocator_test.test | RUN | 2.748276 | 13.994994 | 11.685062 | 0.010682 | 0.010200 | 0.010464 |
| new_delete_resource_test.test | RUN | 0.230364 | 0.831503 | 0.720203 | 0.002475 | 0.002532 | 0.002575 |
| nest_test.test | RUN | 0.502716 | 3.791006 | 2.453658 | 0.001926 | 0.002130 | 0.001903 |
| nest_api_test.test | RUN | 0.992134 | 7.325517 | 4.877382 | 0.002700 | 0.002836 | 0.002709 |
| monotonic_buffer_resource_test.test | RUN | 0.233828 | 1.493825 | 0.746946 | 0.001915 | 0.001881 | 0.001768 |
| memory_resource_test.test | RUN | 0.139694 | 0.435803 | 0.448649 | 0.001794 | 0.001702 | 0.001721 |
| map_test.test | RUN | 4.813328 | 23.957574 | 24.265531 | 0.010974 | 0.010502 | 0.010862 |
| list_test.test | RUN | 2.501101 | 12.429083 | 9.925122 | 0.024473 | 0.022860 | 0.024829 |
| is_constructible_test.test | RUN | 0.086753 | 0.166298 | 0.264583 | 0.000795 | 0.000717 | 0.001714 |
| insert_vs_emplace_test.test | RUN | 0.278245 | 1.042141 | 1.335930 | 0.001934 | 0.001998 | 0.001847 |
| hub_uses_allocator_test.test | RUN | 0.300460 | 0.862342 | 1.004034 | 0.001844 | 0.001933 | 0.001871 |
| hub_stability_test.test | RUN | 0.601762 | 3.990559 | 3.394827 | 0.001713 | 0.002244 | 0.002119 |
| hub_sort_test.test | RUN | 0.371492 | 1.758074 | 1.699096 | 0.533080 | 0.534200 | 0.506023 |
| hub_pocxx_test.test | RUN | 0.374906 | 2.113494 | 1.220199 | 0.001668 | 0.001914 | 0.001834 |
| hub_new_extended_alignment_test.test | RUN | 0.206951 | 0.631691 | 0.648612 | 0.002276 | 0.001841 | 0.001653 |
| hub_exception_safety_test.test | RUN | 0.809204 | 4.911963 | 3.481414 | 0.099384 | 0.089425 | 0.099515 |
| hub_empty_sort_test.test | RUN | 0.230523 | 0.587763 | 0.810473 | 0.001827 | 0.001920 | 0.001830 |
| hub_api_test.test | RUN | 2.574867 | 20.606848 | 10.615183 | 0.004017 | 0.003711 | 0.003565 |
| global_resource_test.test | RUN | 0.136281 | 0.403723 | 0.413541 | 0.001794 | 0.001904 | 0.001774 |
| flat_tree_test.test | RUN | 4.413792 | 29.886813 | 20.372719 | 0.001830 | 0.001800 | 0.001768 |
| flat_set_test.test | RUN | 5.452417 | 38.811823 | 26.334050 | 0.008114 | 0.007613 | 0.008033 |
| flat_set_adaptor_test.test | RUN | 4.196055 | 34.202594 | 20.659144 | 0.008626 | 0.007800 | 0.008121 |
| flat_map_test.test | RUN | 8.637872 | 56.908759 | 42.871011 | 0.009192 | 0.008761 | 0.008727 |
| flat_map_adaptor_test.test | RUN | 5.840553 | 41.451310 | 30.439403 | 0.008495 | 0.008403 | 0.007996 |
| explicit_inst_vector_test.test | RUN | 0.895918 | 5.669719 | 4.738286 | 0.001798 | 0.001882 | 0.001772 |
| explicit_inst_string_test.test | RUN | 1.212643 | 9.899159 | 6.259394 | 0.001796 | 0.001882 | 0.001471 |
| explicit_inst_static_vector_test.test | RUN | 0.124763 | 0.374477 | 0.480583 | 0.001824 | 0.001852 | 0.001731 |
| explicit_inst_stable_vector_test.test | RUN | 0.748181 | 3.576192 | 2.727568 | 0.001540 | 0.001834 | 0.001753 |
| explicit_inst_small_vector_test.test | RUN | 0.627541 | 3.188774 | 2.651941 | 0.001792 | 0.001820 | 0.001748 |
| explicit_inst_slist_test.test | RUN | 0.487283 | 2.893770 | 2.089102 | 0.001802 | 0.001788 | 0.001734 |
| explicit_inst_set_test.test | RUN | 0.663178 | 3.366422 | 2.533650 | 0.001780 | 0.001917 | 0.001718 |
| explicit_inst_map_test.test | RUN | 0.713980 | 3.581442 | 2.729018 | 0.001814 | 0.001913 | 0.001658 |
| explicit_inst_list_test.test | RUN | 0.172400 | 0.824323 | 0.678297 | 0.001802 | 0.001920 | 0.001712 |
| explicit_inst_flat_set_test.test | RUN | 3.736510 | 25.771373 | 15.693917 | 0.001818 | 0.001964 | 0.001942 |
| explicit_inst_flat_map_test.test | RUN | 4.098232 | 26.534126 | 17.563512 | 0.001731 | 0.001968 | 0.001612 |
| explicit_inst_devector_test.test | RUN | 0.502301 | 3.158935 | 2.129904 | 0.001818 | 0.001500 | 0.001764 |
| explicit_inst_deque_test.test | RUN | 0.515496 | 3.456565 | 2.340524 | 0.001784 | 0.002156 | 0.001798 |
| devector_test.test | RUN | 7.110518 | 42.060397 | 28.506478 | 0.003788 | 0.003734 | 0.004659 |
| devector_options_test.test | RUN | 0.354443 | 1.889916 | 1.256730 | 0.002222 | 0.002124 | 0.002002 |
| deque_test.test | RUN | 5.202917 | 24.091352 | 20.332674 | 0.422804 | 0.391684 | 0.421341 |
| deque_options_test.test | RUN | 0.256308 | 0.749298 | 0.964100 | 0.001972 | 0.001933 | 0.001796 |
| copy_move_algo_test.test | RUN | 0.247998 | 0.849783 | 0.750472 | 0.002072 | 0.001961 | 0.001731 |
| common_iterator_test.test | RUN | 0.020504 | 0.046384 | 0.039143 | 0.000754 | 0.000801 | 0.001519 |
| boost_iterator_comp_test.test | RUN | 0.358502 | 1.016716 | 1.163630 | 0.001816 | 0.001748 | 0.001788 |
| allocator_traits_test.test | RUN | 0.219109 | 0.480531 | 0.570515 | 0.001425 | 0.001684 | 0.001930 |
| alloc_full_test.test | RUN | 0.219210 | 0.936999 | 0.868056 | 0.004502 | 0.004973 | 0.004858 |
| alloc_basic_test.test | RUN | 0.189448 | 0.705570 | 0.660696 | 0.001504 | 0.001880 | 0.001908 |
| adaptive_pool_test.test | RUN | 2.526541 | 14.788721 | 11.671033 | 0.014995 | 0.011015 | 0.014547 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.936× | 0.934×, 0.937× | 1.003× |
| clang | 0.967× | 0.962×, 0.972× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.010413s | 0.009912s | 0.010401s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001048s | 0.001059s | 0.001042s | byte equality observed |
| alloc_full_test.test | 7 | 0.003067s | 0.003034s | 0.003141s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000966s | 0.000985s | 0.000978s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001043s | 0.001025s | 0.000999s | byte equality observed |
| common_iterator_test.test | 10 | 0.000473s | 0.000475s | 0.000983s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001204s | 0.001149s | 0.001116s | byte equality observed |
| deque_options_test.test | 10 | 0.001055s | 0.001056s | 0.001007s | byte equality observed |
| deque_test.test | 1 | 0.429808s | 0.398792s | 0.461982s | byte equality observed |
| devector_options_test.test | 10 | 0.001172s | 0.001095s | 0.001112s | byte equality observed |
| devector_test.test | 5 | 0.003260s | 0.003128s | 0.004712s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000961s | 0.000920s | 0.000944s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000930s | 0.000912s | 0.000920s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000953s | 0.000923s | 0.000934s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000939s | 0.000927s | 0.000955s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000926s | 0.000912s | 0.000947s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000943s | 0.000917s | 0.000942s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000934s | 0.000929s | 0.000938s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000938s | 0.000921s | 0.000947s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000936s | 0.000919s | 0.000936s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000935s | 0.000920s | 0.000945s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000929s | 0.000903s | 0.000926s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000932s | 0.000932s | 0.000934s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000938s | 0.000926s | 0.000934s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005853s | 0.005642s | 0.005848s | byte equality observed |
| flat_map_test.test | 4 | 0.006422s | 0.006121s | 0.006012s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.006147s | 0.005456s | 0.005975s | byte equality observed |
| flat_set_test.test | 4 | 0.005959s | 0.005231s | 0.006003s | byte equality observed |
| flat_tree_test.test | 10 | 0.000971s | 0.000940s | 0.000962s | byte equality observed |
| global_resource_test.test | 10 | 0.001000s | 0.000983s | 0.000983s | byte equality observed |
| hub_api_test.test | 8 | 0.002497s | 0.002203s | 0.002257s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000977s | 0.000938s | 0.000960s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.074731s | 0.067862s | 0.070603s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000994s | 0.001030s | 0.000999s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001015s | 0.001025s | 0.001035s | byte equality observed |
| hub_sort_test.test | 1 | 0.443275s | 0.436827s | 0.434692s | byte equality observed |
| hub_stability_test.test | 9 | 0.001280s | 0.001246s | 0.001201s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000967s | 0.001006s | 0.000960s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000991s | 0.001010s | 0.001002s | byte equality observed |
| is_constructible_test.test | 10 | 0.000458s | 0.000472s | 0.000925s | byte equality observed |
| list_test.test | 1 | 0.017490s | 0.017669s | 0.017730s | byte equality observed |
| map_test.test | 2 | 0.008082s | 0.008081s | 0.008011s | byte equality observed |
| memory_resource_test.test | 8 | 0.001015s | 0.001038s | 0.000986s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001005s | 0.000980s | 0.000967s | byte equality observed |
| nest_api_test.test | 10 | 0.001587s | 0.001646s | 0.001642s | byte equality observed |
| nest_test.test | 10 | 0.000998s | 0.001015s | 0.001038s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001452s | 0.001458s | 0.001444s | byte equality observed |
| node_allocator_test.test | 3 | 0.007358s | 0.007236s | 0.007508s | byte equality observed |
| node_handle_test.test | 10 | 0.000999s | 0.000997s | 0.001008s | byte equality observed |
| null_iterators_test.test | 10 | 0.000974s | 0.000956s | 0.000959s | byte equality observed |
| pair_test.test | 10 | 0.000960s | 0.000971s | 0.000948s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000958s | 0.000957s | 0.000928s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000940s | 0.000942s | 0.000944s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000962s | 0.000971s | 0.000931s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000942s | 0.000954s | 0.000940s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000948s | 0.000954s | 0.000935s | byte equality observed |
| pmr_list_test.test | 10 | 0.000978s | 0.000941s | 0.000947s | byte equality observed |
| pmr_map_test.test | 10 | 0.000966s | 0.000964s | 0.000964s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000961s | 0.000975s | 0.000940s | byte equality observed |
| pmr_set_test.test | 10 | 0.000987s | 0.000970s | 0.000950s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000979s | 0.000998s | 0.000963s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000980s | 0.000956s | 0.000958s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000993s | 0.000983s | 0.000997s | byte equality observed |
| pmr_string_test.test | 10 | 0.000478s | 0.000476s | 0.000982s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000482s | 0.000484s | 0.000974s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001066s | 0.001023s | 0.001024s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001006s | 0.000980s | 0.001014s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001000s | 0.001006s | 0.000989s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001022s | 0.001031s | 0.000948s | byte equality observed |
| segtor_options_test.test | 10 | 0.001034s | 0.001034s | 0.001030s | byte equality observed |
| segtor_test.test | 1 | 0.430231s | 0.371903s | 0.361125s | byte equality observed |
| set_test.test | 2 | 0.010957s | 0.009772s | 0.011244s | byte equality observed |
| slist_test.test | 2 | 0.017414s | 0.017380s | 0.017216s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001164s | 0.001079s | 0.001073s | byte equality observed |
| small_vector_test.test | 6 | 0.002199s | 0.001939s | 0.003613s | byte equality observed |
| stable_vector_test.test | 1 | 0.025406s | 0.025606s | 0.026616s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001070s | 0.001025s | 0.001074s | byte equality observed |
| static_vector_test.test | 10 | 0.001306s | 0.001254s | 0.001325s | byte equality observed |
| string_options_test.test | 10 | 0.001014s | 0.000999s | 0.001008s | byte equality observed |
| string_test.test | 2 | 0.011095s | 0.011926s | 0.011664s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000994s | 0.000972s | 0.000969s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001036s | 0.001024s | 0.001075s | byte equality observed |
| throw_exception_test.test | 10 | 0.000954s | 0.000963s | 0.000968s | byte equality observed |
| tree_test.test | 10 | 0.000945s | 0.000933s | 0.000914s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000999s | 0.001016s | 0.001037s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000948s | 0.000959s | 0.000973s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000451s | 0.000459s | 0.000955s | byte equality observed |
| vector_options_test.test | 10 | 0.001112s | 0.001092s | 0.001128s | byte equality observed |
| vector_test.test | 4 | 0.003615s | 0.003507s | 0.005343s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
