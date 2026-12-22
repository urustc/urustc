# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.452490 | 31.053709 | 26.843437 | 0.005934 | 0.005185 | 0.007429 |
| vector_options_test.test | RUN | 0.328809 | 1.428760 | 1.172376 | 0.001852 | 0.001895 | 0.001981 |
| uses_allocator_test.test | RUN | 0.058672 | 0.123231 | 0.167969 | 0.000697 | 0.000756 | 0.001700 |
| uses_allocator_construction_test.test | RUN | 0.181639 | 0.449967 | 0.576039 | 0.001699 | 0.001508 | 0.001641 |
| unsynchronized_pool_resource_test.test | RUN | 0.231475 | 1.289468 | 0.755683 | 0.001706 | 0.001677 | 0.001665 |
| tree_test.test | RUN | 0.906138 | 4.747395 | 3.842293 | 0.001635 | 0.001649 | 0.001685 |
| throw_exception_test.test | RUN | 0.130555 | 0.288540 | 0.400076 | 0.001448 | 0.001736 | 0.001748 |
| synchronized_pool_resource_test.test | RUN | 0.236221 | 1.314049 | 0.743719 | 0.001569 | 0.001894 | 0.001808 |
| string_view_compat_test.test | RUN | 0.399572 | 2.649779 | 1.385693 | 0.001812 | 0.001808 | 0.001756 |
| string_test.test | RUN | 1.764271 | 9.916307 | 7.234255 | 0.015185 | 0.015095 | 0.015374 |
| string_options_test.test | RUN | 0.305992 | 2.133622 | 1.198176 | 0.001883 | 0.001892 | 0.001735 |
| static_vector_test.test | RUN | 1.607748 | 8.260520 | 7.232986 | 0.002490 | 0.002289 | 0.002224 |
| static_vector_options_test.test | RUN | 0.219735 | 0.564224 | 0.686545 | 0.001757 | 0.001790 | 0.001772 |
| stable_vector_test.test | RUN | 3.761824 | 17.034761 | 13.863199 | 0.030615 | 0.032124 | 0.033186 |
| small_vector_test.test | RUN | 2.617964 | 11.848170 | 10.312790 | 0.003538 | 0.003150 | 0.005326 |
| small_vector_options_test.test | RUN | 0.374588 | 1.437994 | 1.372461 | 0.001880 | 0.001934 | 0.001902 |
| slist_test.test | RUN | 2.215127 | 10.641790 | 9.127687 | 0.024484 | 0.024986 | 0.024365 |
| set_test.test | RUN | 3.269514 | 20.090677 | 16.201482 | 0.014892 | 0.013377 | 0.015057 |
| segtor_test.test | RUN | 4.691427 | 21.619260 | 18.232330 | 0.780911 | 0.648042 | 0.663000 |
| segtor_options_test.test | RUN | 0.247559 | 0.622764 | 0.895924 | 0.001856 | 0.001839 | 0.001781 |
| scoped_allocator_usage_test.test | RUN | 0.823633 | 3.387325 | 3.108214 | 0.001584 | 0.001789 | 0.001658 |
| scoped_allocator_adaptor_test.test | RUN | 0.418935 | 0.915662 | 1.405914 | 0.001752 | 0.001798 | 0.001579 |
| resource_adaptor_test.test | RUN | 0.197438 | 0.578732 | 0.647093 | 0.001618 | 0.001767 | 0.001632 |
| polymorphic_allocator_test.test | RUN | 0.170266 | 0.455007 | 0.523640 | 0.001502 | 0.001799 | 0.001450 |
| pmr_vector_test.test | RUN | 0.092982 | 0.173352 | 0.291479 | 0.000750 | 0.000753 | 0.001637 |
| pmr_string_test.test | RUN | 0.189639 | 0.359290 | 0.504805 | 0.000726 | 0.000780 | 0.001574 |
| pmr_stable_vector_test.test | RUN | 0.200444 | 0.579884 | 0.699416 | 0.001568 | 0.001707 | 0.001634 |
| pmr_small_vector_test.test | RUN | 0.111792 | 0.239712 | 0.348919 | 0.001482 | 0.001497 | 0.001664 |
| pmr_slist_test.test | RUN | 0.155121 | 0.751274 | 0.707364 | 0.001590 | 0.001736 | 0.001535 |
| pmr_set_test.test | RUN | 0.170605 | 0.412783 | 0.482379 | 0.001448 | 0.001786 | 0.001665 |
| pmr_nest_test.test | RUN | 0.137622 | 0.275284 | 0.406158 | 0.001664 | 0.001812 | 0.001666 |
| pmr_map_test.test | RUN | 0.180869 | 0.409417 | 0.560927 | 0.001519 | 0.001646 | 0.001716 |
| pmr_list_test.test | RUN | 0.120679 | 0.259831 | 0.314540 | 0.001450 | 0.001511 | 0.001684 |
| pmr_hub_test.test | RUN | 0.168851 | 0.354470 | 0.441144 | 0.001542 | 0.001645 | 0.001553 |
| pmr_flat_set_test.test | RUN | 0.128954 | 0.274032 | 0.423596 | 0.001636 | 0.001652 | 0.001714 |
| pmr_flat_map_test.test | RUN | 0.158094 | 0.319220 | 0.428743 | 0.001484 | 0.001550 | 0.001567 |
| pmr_devector_test.test | RUN | 0.105507 | 0.275549 | 0.370613 | 0.001560 | 0.001436 | 0.001612 |
| pmr_deque_test.test | RUN | 0.105928 | 0.229288 | 0.302312 | 0.001588 | 0.001814 | 0.001530 |
| pair_test.test | RUN | 0.265798 | 0.548591 | 0.779207 | 0.001738 | 0.001748 | 0.001796 |
| null_iterators_test.test | RUN | 0.409513 | 1.061110 | 1.231185 | 0.001744 | 0.001748 | 0.001542 |
| node_handle_test.test | RUN | 0.183607 | 1.304510 | 0.525414 | 0.001789 | 0.001863 | 0.001738 |
| node_allocator_test.test | RUN | 2.701429 | 13.311413 | 11.078749 | 0.010527 | 0.010143 | 0.010293 |
| new_delete_resource_test.test | RUN | 0.206784 | 0.825964 | 0.718190 | 0.002206 | 0.002484 | 0.002362 |
| nest_test.test | RUN | 0.543584 | 3.658632 | 2.466844 | 0.001598 | 0.001841 | 0.001774 |
| nest_api_test.test | RUN | 0.889012 | 6.879584 | 4.869491 | 0.002491 | 0.002698 | 0.002665 |
| monotonic_buffer_resource_test.test | RUN | 0.225514 | 1.429331 | 0.743932 | 0.001584 | 0.001795 | 0.001745 |
| memory_resource_test.test | RUN | 0.139862 | 0.397153 | 0.433732 | 0.001775 | 0.001675 | 0.001633 |
| map_test.test | RUN | 4.617566 | 22.770470 | 23.743615 | 0.010715 | 0.011053 | 0.010831 |
| list_test.test | RUN | 2.400430 | 11.560330 | 9.849948 | 0.025053 | 0.022700 | 0.026469 |
| is_constructible_test.test | RUN | 0.083046 | 0.153265 | 0.256603 | 0.000796 | 0.000787 | 0.001644 |
| insert_vs_emplace_test.test | RUN | 0.275120 | 0.950043 | 1.329364 | 0.001821 | 0.001758 | 0.001742 |
| hub_uses_allocator_test.test | RUN | 0.289529 | 0.807837 | 0.978596 | 0.001610 | 0.001841 | 0.001670 |
| hub_stability_test.test | RUN | 0.581976 | 3.724289 | 3.291221 | 0.002018 | 0.002217 | 0.002159 |
| hub_sort_test.test | RUN | 0.362978 | 1.694237 | 1.545544 | 0.532668 | 0.521167 | 0.511187 |
| hub_pocxx_test.test | RUN | 0.365497 | 1.909260 | 1.182591 | 0.001830 | 0.001890 | 0.001681 |
| hub_new_extended_alignment_test.test | RUN | 0.208957 | 0.619060 | 0.640439 | 0.001837 | 0.001722 | 0.001680 |
| hub_exception_safety_test.test | RUN | 0.825725 | 4.577915 | 3.166973 | 0.089982 | 0.089712 | 0.091731 |
| hub_empty_sort_test.test | RUN | 0.227045 | 0.570014 | 0.732873 | 0.001791 | 0.001650 | 0.001682 |
| hub_api_test.test | RUN | 2.477089 | 18.808932 | 10.652967 | 0.003786 | 0.003453 | 0.003415 |
| global_resource_test.test | RUN | 0.132555 | 0.384515 | 0.420141 | 0.001751 | 0.001783 | 0.001807 |
| flat_tree_test.test | RUN | 4.360514 | 28.622526 | 19.497093 | 0.001652 | 0.001668 | 0.001665 |
| flat_set_test.test | RUN | 5.294390 | 36.035479 | 25.159785 | 0.008219 | 0.007158 | 0.007978 |
| flat_set_adaptor_test.test | RUN | 4.120605 | 31.980178 | 20.037977 | 0.008367 | 0.007969 | 0.008508 |
| flat_map_test.test | RUN | 8.432959 | 53.943140 | 41.767098 | 0.009204 | 0.008904 | 0.008397 |
| flat_map_adaptor_test.test | RUN | 5.646950 | 39.334825 | 29.430284 | 0.008327 | 0.008081 | 0.008088 |
| explicit_inst_vector_test.test | RUN | 0.861040 | 5.406294 | 4.411362 | 0.001759 | 0.001736 | 0.001599 |
| explicit_inst_string_test.test | RUN | 1.196381 | 9.342364 | 6.184212 | 0.001706 | 0.001709 | 0.001725 |
| explicit_inst_static_vector_test.test | RUN | 0.113170 | 0.356696 | 0.476728 | 0.001659 | 0.001676 | 0.001354 |
| explicit_inst_stable_vector_test.test | RUN | 0.695214 | 3.369882 | 2.961058 | 0.001609 | 0.001760 | 0.001724 |
| explicit_inst_small_vector_test.test | RUN | 0.599499 | 3.085389 | 2.645224 | 0.001712 | 0.001760 | 0.001752 |
| explicit_inst_slist_test.test | RUN | 0.461591 | 2.779477 | 2.111921 | 0.001666 | 0.001736 | 0.001724 |
| explicit_inst_set_test.test | RUN | 0.623527 | 3.225079 | 2.449645 | 0.001690 | 0.001703 | 0.001692 |
| explicit_inst_map_test.test | RUN | 0.678005 | 3.360329 | 2.702583 | 0.001653 | 0.001775 | 0.001586 |
| explicit_inst_list_test.test | RUN | 0.160372 | 0.774218 | 0.702482 | 0.001640 | 0.001603 | 0.001612 |
| explicit_inst_flat_set_test.test | RUN | 3.574476 | 23.939382 | 15.120106 | 0.001694 | 0.001751 | 0.001567 |
| explicit_inst_flat_map_test.test | RUN | 4.006951 | 25.184668 | 17.052132 | 0.001760 | 0.001742 | 0.001705 |
| explicit_inst_devector_test.test | RUN | 0.507060 | 3.057190 | 2.147132 | 0.001650 | 0.001658 | 0.001681 |
| explicit_inst_deque_test.test | RUN | 0.510678 | 3.285168 | 2.369056 | 0.001731 | 0.001578 | 0.001659 |
| devector_test.test | RUN | 7.267515 | 40.955216 | 30.727689 | 0.003766 | 0.003455 | 0.004565 |
| devector_options_test.test | RUN | 0.326112 | 1.842720 | 1.225799 | 0.002018 | 0.002028 | 0.001873 |
| deque_test.test | RUN | 4.514627 | 20.380956 | 16.355302 | 0.407446 | 0.377353 | 0.433694 |
| deque_options_test.test | RUN | 0.257541 | 0.672750 | 0.869561 | 0.001820 | 0.001820 | 0.001635 |
| copy_move_algo_test.test | RUN | 0.242275 | 0.810944 | 0.785173 | 0.001930 | 0.001806 | 0.001814 |
| common_iterator_test.test | RUN | 0.018908 | 0.046283 | 0.043657 | 0.000673 | 0.000677 | 0.001626 |
| boost_iterator_comp_test.test | RUN | 0.338706 | 0.975140 | 1.255920 | 0.001625 | 0.001804 | 0.001740 |
| allocator_traits_test.test | RUN | 0.204985 | 0.450659 | 0.633744 | 0.001707 | 0.001808 | 0.001729 |
| alloc_full_test.test | RUN | 0.216967 | 0.899729 | 0.849376 | 0.004672 | 0.004889 | 0.004773 |
| alloc_basic_test.test | RUN | 0.184958 | 0.650404 | 0.611334 | 0.001612 | 0.001820 | 0.001872 |
| adaptive_pool_test.test | RUN | 2.593192 | 13.695575 | 10.727901 | 0.010096 | 0.009613 | 0.014840 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.940× | 0.933×, 0.948× | 0.994× |
| clang | 0.974× | 0.969×, 0.978× | 0.991× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.010288s | 0.009952s | 0.010566s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001035s | 0.001036s | 0.001021s | byte equality observed |
| alloc_full_test.test | 7 | 0.003002s | 0.002994s | 0.003046s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000953s | 0.000958s | 0.000946s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000998s | 0.001001s | 0.000996s | byte equality observed |
| common_iterator_test.test | 10 | 0.000466s | 0.000473s | 0.000976s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001209s | 0.001100s | 0.001115s | byte equality observed |
| deque_options_test.test | 10 | 0.001036s | 0.001033s | 0.001010s | byte equality observed |
| deque_test.test | 1 | 0.435536s | 0.401729s | 0.463368s | byte equality observed |
| devector_options_test.test | 10 | 0.001145s | 0.001057s | 0.001065s | byte equality observed |
| devector_test.test | 5 | 0.003193s | 0.003101s | 0.004274s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000930s | 0.000918s | 0.000928s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000913s | 0.000908s | 0.000918s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000936s | 0.000920s | 0.000915s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000923s | 0.000916s | 0.000926s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000915s | 0.000898s | 0.000932s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000925s | 0.000909s | 0.000922s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000943s | 0.000906s | 0.000922s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000918s | 0.000902s | 0.000920s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000930s | 0.000907s | 0.000927s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000936s | 0.000928s | 0.000927s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000912s | 0.000937s | 0.000917s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000940s | 0.000912s | 0.000933s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000931s | 0.000912s | 0.000934s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005785s | 0.005579s | 0.005750s | byte equality observed |
| flat_map_test.test | 3 | 0.006255s | 0.006002s | 0.005947s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.005906s | 0.005370s | 0.005898s | byte equality observed |
| flat_set_test.test | 4 | 0.005821s | 0.005158s | 0.005788s | byte equality observed |
| flat_tree_test.test | 10 | 0.000953s | 0.000934s | 0.000934s | byte equality observed |
| global_resource_test.test | 10 | 0.000977s | 0.000947s | 0.000938s | byte equality observed |
| hub_api_test.test | 8 | 0.002425s | 0.002212s | 0.002120s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000942s | 0.000930s | 0.000923s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.066906s | 0.064541s | 0.062830s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001011s | 0.001016s | 0.000987s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000992s | 0.000995s | 0.000955s | byte equality observed |
| hub_sort_test.test | 1 | 0.436794s | 0.436854s | 0.422126s | byte equality observed |
| hub_stability_test.test | 10 | 0.001178s | 0.001171s | 0.001178s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000944s | 0.000929s | 0.000929s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000978s | 0.000976s | 0.000950s | byte equality observed |
| is_constructible_test.test | 10 | 0.000454s | 0.000454s | 0.000903s | byte equality observed |
| list_test.test | 2 | 0.017341s | 0.017630s | 0.017673s | byte equality observed |
| map_test.test | 3 | 0.007766s | 0.007756s | 0.007664s | byte equality observed |
| memory_resource_test.test | 10 | 0.000988s | 0.000962s | 0.000936s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000978s | 0.000968s | 0.000946s | byte equality observed |
| nest_api_test.test | 10 | 0.001570s | 0.001588s | 0.001607s | byte equality observed |
| nest_test.test | 10 | 0.000972s | 0.001019s | 0.000977s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001420s | 0.001418s | 0.001412s | byte equality observed |
| node_allocator_test.test | 3 | 0.007077s | 0.007163s | 0.007162s | byte equality observed |
| node_handle_test.test | 10 | 0.000968s | 0.000956s | 0.000954s | byte equality observed |
| null_iterators_test.test | 10 | 0.000950s | 0.000946s | 0.000956s | byte equality observed |
| pair_test.test | 10 | 0.000939s | 0.000945s | 0.000935s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000924s | 0.000925s | 0.000941s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000943s | 0.000946s | 0.000929s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000934s | 0.000943s | 0.000937s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000943s | 0.000922s | 0.000918s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000934s | 0.000927s | 0.000944s | byte equality observed |
| pmr_list_test.test | 10 | 0.000933s | 0.000936s | 0.000917s | byte equality observed |
| pmr_map_test.test | 10 | 0.000937s | 0.000930s | 0.000917s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000941s | 0.000935s | 0.000924s | byte equality observed |
| pmr_set_test.test | 10 | 0.000945s | 0.000942s | 0.000943s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000941s | 0.000936s | 0.000937s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000947s | 0.000946s | 0.000934s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000986s | 0.000945s | 0.000952s | byte equality observed |
| pmr_string_test.test | 10 | 0.000461s | 0.000483s | 0.000971s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000466s | 0.000453s | 0.000958s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001001s | 0.000982s | 0.000984s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000973s | 0.000968s | 0.000972s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001004s | 0.000980s | 0.000992s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000981s | 0.000988s | 0.000994s | byte equality observed |
| segtor_options_test.test | 10 | 0.001000s | 0.000963s | 0.000999s | byte equality observed |
| segtor_test.test | 1 | 0.442738s | 0.381727s | 0.378116s | byte equality observed |
| set_test.test | 2 | 0.010799s | 0.009625s | 0.011014s | byte equality observed |
| slist_test.test | 2 | 0.016985s | 0.017079s | 0.016977s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001081s | 0.001029s | 0.001028s | byte equality observed |
| small_vector_test.test | 6 | 0.002096s | 0.001899s | 0.003542s | byte equality observed |
| stable_vector_test.test | 1 | 0.025263s | 0.025450s | 0.026418s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001030s | 0.000993s | 0.001015s | byte equality observed |
| static_vector_test.test | 10 | 0.001280s | 0.001199s | 0.001272s | byte equality observed |
| string_options_test.test | 10 | 0.000997s | 0.000979s | 0.000986s | byte equality observed |
| string_test.test | 2 | 0.010915s | 0.011694s | 0.011424s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000965s | 0.000947s | 0.000958s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001004s | 0.000984s | 0.000991s | byte equality observed |
| throw_exception_test.test | 10 | 0.000932s | 0.000917s | 0.000926s | byte equality observed |
| tree_test.test | 10 | 0.000932s | 0.000913s | 0.000925s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001001s | 0.001007s | 0.000978s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000941s | 0.000930s | 0.000934s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000456s | 0.000450s | 0.000918s | byte equality observed |
| vector_options_test.test | 10 | 0.001086s | 0.001061s | 0.001062s | byte equality observed |
| vector_test.test | 4 | 0.003489s | 0.003403s | 0.005038s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
