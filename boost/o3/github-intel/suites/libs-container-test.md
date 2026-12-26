# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 8.398160 | 40.232810 | 33.025511 | 0.006837 | 0.006092 | 0.008443 |
| vector_options_test.test | RUN | 0.388595 | 1.704148 | 1.153847 | 0.001875 | 0.001986 | 0.001820 |
| uses_allocator_test.test | RUN | 0.064603 | 0.143585 | 0.168444 | 0.000724 | 0.000765 | 0.001577 |
| uses_allocator_construction_test.test | RUN | 0.194771 | 0.534718 | 0.606062 | 0.001595 | 0.001762 | 0.001708 |
| unsynchronized_pool_resource_test.test | RUN | 0.256835 | 1.635891 | 0.768390 | 0.001589 | 0.001950 | 0.001785 |
| tree_test.test | RUN | 1.134693 | 6.071165 | 4.659070 | 0.001574 | 0.001694 | 0.001689 |
| throw_exception_test.test | RUN | 0.135503 | 0.350338 | 0.403339 | 0.001577 | 0.001686 | 0.001620 |
| synchronized_pool_resource_test.test | RUN | 0.255822 | 1.643093 | 0.793493 | 0.001516 | 0.001862 | 0.001799 |
| string_view_compat_test.test | RUN | 0.450234 | 3.292743 | 1.553891 | 0.001544 | 0.001754 | 0.001684 |
| string_test.test | RUN | 2.286989 | 12.703658 | 8.769850 | 0.018600 | 0.016791 | 0.018124 |
| string_options_test.test | RUN | 0.367700 | 2.705540 | 1.263207 | 0.001878 | 0.001802 | 0.001758 |
| static_vector_test.test | RUN | 2.123496 | 10.570588 | 8.858921 | 0.002570 | 0.002373 | 0.002331 |
| static_vector_options_test.test | RUN | 0.246962 | 0.693172 | 0.770282 | 0.001882 | 0.001847 | 0.001834 |
| stable_vector_test.test | RUN | 5.116856 | 22.051200 | 17.017837 | 0.041847 | 0.042464 | 0.043394 |
| small_vector_test.test | RUN | 3.426899 | 15.378905 | 12.276961 | 0.003869 | 0.003573 | 0.006083 |
| small_vector_options_test.test | RUN | 0.435299 | 1.834290 | 1.588204 | 0.001954 | 0.001884 | 0.001912 |
| slist_test.test | RUN | 2.940914 | 13.828016 | 10.878038 | 0.030901 | 0.030468 | 0.029853 |
| set_test.test | RUN | 4.287830 | 25.776349 | 19.774222 | 0.019266 | 0.017082 | 0.017689 |
| segtor_test.test | RUN | 6.313420 | 28.175041 | 22.006448 | 0.706575 | 0.652386 | 0.715466 |
| segtor_options_test.test | RUN | 0.291233 | 0.814595 | 0.964918 | 0.001894 | 0.001845 | 0.001713 |
| scoped_allocator_usage_test.test | RUN | 1.012242 | 4.168002 | 3.641479 | 0.001827 | 0.001775 | 0.001691 |
| scoped_allocator_adaptor_test.test | RUN | 0.468541 | 1.136542 | 1.589864 | 0.001789 | 0.001681 | 0.001618 |
| resource_adaptor_test.test | RUN | 0.228953 | 0.683905 | 0.664250 | 0.001546 | 0.001666 | 0.001788 |
| polymorphic_allocator_test.test | RUN | 0.192845 | 0.559324 | 0.554659 | 0.001530 | 0.001684 | 0.001476 |
| pmr_vector_test.test | RUN | 0.106079 | 0.208831 | 0.296702 | 0.000669 | 0.000796 | 0.001714 |
| pmr_string_test.test | RUN | 0.205004 | 0.444093 | 0.547285 | 0.000765 | 0.000820 | 0.001663 |
| pmr_stable_vector_test.test | RUN | 0.241491 | 0.731813 | 0.844155 | 0.001478 | 0.001557 | 0.001654 |
| pmr_small_vector_test.test | RUN | 0.124925 | 0.285596 | 0.367169 | 0.001586 | 0.001670 | 0.001598 |
| pmr_slist_test.test | RUN | 0.188332 | 0.982386 | 0.802586 | 0.001731 | 0.001569 | 0.001473 |
| pmr_set_test.test | RUN | 0.201368 | 0.486097 | 0.601981 | 0.001448 | 0.001712 | 0.001544 |
| pmr_nest_test.test | RUN | 0.152843 | 0.319274 | 0.405517 | 0.001539 | 0.001786 | 0.001675 |
| pmr_map_test.test | RUN | 0.207259 | 0.504734 | 0.563411 | 0.001723 | 0.001424 | 0.001627 |
| pmr_list_test.test | RUN | 0.135303 | 0.310961 | 0.418252 | 0.001514 | 0.001670 | 0.001680 |
| pmr_hub_test.test | RUN | 0.191616 | 0.423362 | 0.497332 | 0.001769 | 0.001478 | 0.001656 |
| pmr_flat_set_test.test | RUN | 0.149226 | 0.335478 | 0.458404 | 0.001836 | 0.001765 | 0.001666 |
| pmr_flat_map_test.test | RUN | 0.177405 | 0.388650 | 0.512030 | 0.001582 | 0.001462 | 0.001636 |
| pmr_devector_test.test | RUN | 0.119138 | 0.336492 | 0.397537 | 0.001514 | 0.001592 | 0.001664 |
| pmr_deque_test.test | RUN | 0.120101 | 0.278998 | 0.364566 | 0.001672 | 0.001722 | 0.001675 |
| pair_test.test | RUN | 0.293535 | 0.664317 | 0.852341 | 0.001688 | 0.001696 | 0.001631 |
| null_iterators_test.test | RUN | 0.452041 | 1.301098 | 1.441396 | 0.001594 | 0.001806 | 0.001584 |
| node_handle_test.test | RUN | 0.214150 | 1.647529 | 0.593854 | 0.001854 | 0.001822 | 0.001577 |
| node_allocator_test.test | RUN | 3.552491 | 17.265289 | 13.723012 | 0.012631 | 0.012036 | 0.012516 |
| new_delete_resource_test.test | RUN | 0.253359 | 1.014639 | 0.803530 | 0.002552 | 0.002652 | 0.002466 |
| nest_test.test | RUN | 0.676771 | 4.741753 | 2.891884 | 0.001767 | 0.001828 | 0.001780 |
| nest_api_test.test | RUN | 1.236551 | 8.995168 | 5.655375 | 0.003117 | 0.003014 | 0.003045 |
| monotonic_buffer_resource_test.test | RUN | 0.235699 | 1.791317 | 0.814272 | 0.001695 | 0.001740 | 0.001793 |
| memory_resource_test.test | RUN | 0.136812 | 0.508292 | 0.472958 | 0.001749 | 0.001654 | 0.001755 |
| map_test.test | RUN | 6.086105 | 29.173503 | 28.482036 | 0.014610 | 0.013490 | 0.013668 |
| list_test.test | RUN | 3.144130 | 15.106146 | 11.775571 | 0.030224 | 0.029891 | 0.030402 |
| is_constructible_test.test | RUN | 0.093728 | 0.187574 | 0.254587 | 0.000763 | 0.000777 | 0.001620 |
| insert_vs_emplace_test.test | RUN | 0.322404 | 1.181515 | 1.612144 | 0.001730 | 0.001853 | 0.001696 |
| hub_uses_allocator_test.test | RUN | 0.332049 | 1.016408 | 0.999644 | 0.001662 | 0.001742 | 0.001692 |
| hub_stability_test.test | RUN | 0.713320 | 4.799165 | 3.929888 | 0.002046 | 0.002185 | 0.002170 |
| hub_sort_test.test | RUN | 0.444729 | 2.175373 | 1.883778 | 0.741978 | 0.731950 | 0.706431 |
| hub_pocxx_test.test | RUN | 0.437101 | 2.495289 | 1.376235 | 0.001664 | 0.001850 | 0.001707 |
| hub_new_extended_alignment_test.test | RUN | 0.230235 | 0.760134 | 0.728195 | 0.001801 | 0.001861 | 0.001584 |
| hub_exception_safety_test.test | RUN | 1.038190 | 6.021282 | 4.006428 | 0.098158 | 0.102759 | 0.100732 |
| hub_empty_sort_test.test | RUN | 0.256477 | 0.686951 | 0.875007 | 0.001708 | 0.001795 | 0.001633 |
| hub_api_test.test | RUN | 3.153031 | 23.996397 | 12.539196 | 0.004702 | 0.004421 | 0.004040 |
| global_resource_test.test | RUN | 0.145647 | 0.472947 | 0.447854 | 0.001719 | 0.001938 | 0.001748 |
| flat_tree_test.test | RUN | 5.831014 | 37.323662 | 24.492345 | 0.001866 | 0.001732 | 0.001620 |
| flat_set_test.test | RUN | 7.041922 | 46.715111 | 31.598563 | 0.010343 | 0.008507 | 0.009368 |
| flat_set_adaptor_test.test | RUN | 5.548555 | 41.546398 | 24.484682 | 0.010538 | 0.009571 | 0.010048 |
| flat_map_test.test | RUN | 11.429500 | 70.072059 | 51.936816 | 0.011979 | 0.011122 | 0.010333 |
| flat_map_adaptor_test.test | RUN | 7.714893 | 50.967607 | 36.728109 | 0.010818 | 0.010116 | 0.010381 |
| explicit_inst_vector_test.test | RUN | 1.088836 | 7.006471 | 5.440988 | 0.001642 | 0.001736 | 0.001595 |
| explicit_inst_string_test.test | RUN | 1.550949 | 12.295775 | 7.525817 | 0.001683 | 0.001662 | 0.001644 |
| explicit_inst_static_vector_test.test | RUN | 0.135043 | 0.441441 | 0.511221 | 0.001667 | 0.001679 | 0.001620 |
| explicit_inst_stable_vector_test.test | RUN | 0.900339 | 4.446375 | 3.466796 | 0.001518 | 0.001616 | 0.001625 |
| explicit_inst_small_vector_test.test | RUN | 0.732938 | 3.966454 | 3.200481 | 0.001596 | 0.001648 | 0.001643 |
| explicit_inst_slist_test.test | RUN | 0.557484 | 3.605020 | 2.421591 | 0.001633 | 0.001771 | 0.001736 |
| explicit_inst_set_test.test | RUN | 0.775149 | 4.188633 | 2.882153 | 0.001634 | 0.001694 | 0.001630 |
| explicit_inst_map_test.test | RUN | 0.840428 | 4.367505 | 3.132185 | 0.001640 | 0.001724 | 0.001730 |
| explicit_inst_list_test.test | RUN | 0.191352 | 1.004321 | 0.788112 | 0.001636 | 0.001492 | 0.001509 |
| explicit_inst_flat_set_test.test | RUN | 4.825210 | 31.398882 | 18.637282 | 0.001679 | 0.001631 | 0.001652 |
| explicit_inst_flat_map_test.test | RUN | 5.374863 | 33.035417 | 21.030071 | 0.001611 | 0.001607 | 0.001584 |
| explicit_inst_devector_test.test | RUN | 0.635701 | 3.986547 | 2.650537 | 0.001698 | 0.001685 | 0.001687 |
| explicit_inst_deque_test.test | RUN | 0.620328 | 4.234512 | 2.841519 | 0.001670 | 0.001814 | 0.001618 |
| devector_test.test | RUN | 8.776802 | 51.091493 | 36.054405 | 0.004314 | 0.004153 | 0.006153 |
| devector_options_test.test | RUN | 0.390920 | 2.308714 | 1.448378 | 0.002090 | 0.002018 | 0.001912 |
| deque_test.test | RUN | 6.657527 | 25.817427 | 22.324647 | 0.502549 | 0.411764 | 0.516088 |
| deque_options_test.test | RUN | 0.294817 | 0.802620 | 1.049014 | 0.001786 | 0.001814 | 0.001822 |
| copy_move_algo_test.test | RUN | 0.280160 | 1.036928 | 0.965524 | 0.002323 | 0.001834 | 0.001996 |
| common_iterator_test.test | RUN | 0.019186 | 0.051176 | 0.048797 | 0.000696 | 0.000779 | 0.001442 |
| boost_iterator_comp_test.test | RUN | 0.393654 | 1.192610 | 1.396028 | 0.001580 | 0.001783 | 0.001713 |
| allocator_traits_test.test | RUN | 0.226877 | 0.525886 | 0.573516 | 0.001738 | 0.001696 | 0.001588 |
| alloc_full_test.test | RUN | 0.253476 | 1.121272 | 0.935135 | 0.005388 | 0.005190 | 0.005316 |
| alloc_basic_test.test | RUN | 0.215165 | 0.799532 | 0.689744 | 0.001667 | 0.001839 | 0.001815 |
| adaptive_pool_test.test | RUN | 3.550869 | 17.091576 | 9.175434 | 0.011506 | 0.010658 | 0.011584 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.980× | 0.981×, 0.979× | 1.006× |
| clang | 1.063× | 1.057×, 1.070× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.012088s | 0.011491s | 0.012793s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001090s | 0.001074s | 0.001062s | byte equality observed |
| alloc_full_test.test | 6 | 0.003567s | 0.003694s | 0.003808s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001013s | 0.001000s | 0.001010s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001030s | 0.001076s | 0.001061s | byte equality observed |
| common_iterator_test.test | 10 | 0.000486s | 0.000486s | 0.001035s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001564s | 0.001221s | 0.001319s | byte equality observed |
| deque_options_test.test | 10 | 0.001092s | 0.001084s | 0.001073s | byte equality observed |
| deque_test.test | 1 | 0.446991s | 0.436896s | 0.543033s | byte equality observed |
| devector_options_test.test | 10 | 0.001205s | 0.001110s | 0.001122s | byte equality observed |
| devector_test.test | 4 | 0.003960s | 0.003760s | 0.005524s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000973s | 0.000960s | 0.000965s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000943s | 0.000948s | 0.000934s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000943s | 0.000957s | 0.000928s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000943s | 0.000968s | 0.000923s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000918s | 0.000952s | 0.000916s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000941s | 0.000964s | 0.000929s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000943s | 0.000959s | 0.000927s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000940s | 0.000959s | 0.000927s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000941s | 0.000968s | 0.000922s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000922s | 0.000969s | 0.000917s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000903s | 0.000935s | 0.000917s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000916s | 0.000960s | 0.000935s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000935s | 0.000955s | 0.000931s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.007661s | 0.007279s | 0.007265s | byte equality observed |
| flat_map_test.test | 3 | 0.008433s | 0.007895s | 0.007472s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007602s | 0.006882s | 0.007187s | byte equality observed |
| flat_set_test.test | 3 | 0.007461s | 0.006651s | 0.007014s | byte equality observed |
| flat_tree_test.test | 10 | 0.000957s | 0.000990s | 0.000964s | byte equality observed |
| global_resource_test.test | 10 | 0.000969s | 0.001041s | 0.000993s | byte equality observed |
| hub_api_test.test | 6 | 0.003044s | 0.002828s | 0.002737s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000954s | 0.000991s | 0.000968s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.074211s | 0.076314s | 0.073781s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001030s | 0.001093s | 0.001054s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001066s | 0.001073s | 0.000995s | byte equality observed |
| hub_sort_test.test | 1 | 0.593012s | 0.608834s | 0.584658s | byte equality observed |
| hub_stability_test.test | 10 | 0.001296s | 0.001269s | 0.001356s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.001007s | 0.000977s | 0.000987s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001044s | 0.001009s | 0.001001s | byte equality observed |
| is_constructible_test.test | 10 | 0.000471s | 0.000445s | 0.000928s | byte equality observed |
| list_test.test | 1 | 0.020751s | 0.020747s | 0.021270s | byte equality observed |
| map_test.test | 2 | 0.010568s | 0.010079s | 0.009903s | byte equality observed |
| memory_resource_test.test | 10 | 0.001042s | 0.001011s | 0.001000s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001015s | 0.000992s | 0.001020s | byte equality observed |
| nest_api_test.test | 9 | 0.002078s | 0.002034s | 0.002053s | byte equality observed |
| nest_test.test | 10 | 0.001047s | 0.001021s | 0.001016s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001509s | 0.001512s | 0.001523s | byte equality observed |
| node_allocator_test.test | 2 | 0.008923s | 0.008919s | 0.009040s | byte equality observed |
| node_handle_test.test | 10 | 0.001032s | 0.001006s | 0.001029s | byte equality observed |
| null_iterators_test.test | 10 | 0.001014s | 0.000956s | 0.000990s | byte equality observed |
| pair_test.test | 10 | 0.001003s | 0.000968s | 0.001010s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000965s | 0.000948s | 0.000990s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000962s | 0.000952s | 0.000964s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000961s | 0.000937s | 0.000969s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000969s | 0.000926s | 0.000977s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000962s | 0.000942s | 0.000987s | byte equality observed |
| pmr_list_test.test | 10 | 0.000960s | 0.000941s | 0.000988s | byte equality observed |
| pmr_map_test.test | 10 | 0.000964s | 0.000954s | 0.000975s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000968s | 0.000960s | 0.000966s | byte equality observed |
| pmr_set_test.test | 10 | 0.000967s | 0.000971s | 0.000957s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000956s | 0.000964s | 0.000972s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000952s | 0.000962s | 0.000954s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000963s | 0.000976s | 0.000953s | byte equality observed |
| pmr_string_test.test | 10 | 0.000459s | 0.000466s | 0.000952s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000456s | 0.000453s | 0.000955s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001031s | 0.001034s | 0.001021s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001009s | 0.000966s | 0.001035s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001001s | 0.000964s | 0.001054s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000989s | 0.000981s | 0.001073s | byte equality observed |
| segtor_options_test.test | 10 | 0.001047s | 0.001029s | 0.001059s | byte equality observed |
| segtor_test.test | 1 | 0.434483s | 0.397070s | 0.450923s | byte equality observed |
| set_test.test | 2 | 0.014664s | 0.012969s | 0.014052s | byte equality observed |
| slist_test.test | 1 | 0.021459s | 0.021368s | 0.021268s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001155s | 0.001142s | 0.001131s | byte equality observed |
| small_vector_test.test | 5 | 0.002405s | 0.002119s | 0.004515s | byte equality observed |
| stable_vector_test.test | 1 | 0.035856s | 0.036442s | 0.038004s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001097s | 0.001048s | 0.001125s | byte equality observed |
| static_vector_test.test | 10 | 0.001362s | 0.001306s | 0.001354s | byte equality observed |
| string_options_test.test | 10 | 0.001012s | 0.001030s | 0.001048s | byte equality observed |
| string_test.test | 2 | 0.013409s | 0.012387s | 0.013238s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000990s | 0.001012s | 0.000997s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001019s | 0.001024s | 0.001063s | byte equality observed |
| throw_exception_test.test | 10 | 0.000956s | 0.000943s | 0.000981s | byte equality observed |
| tree_test.test | 10 | 0.000939s | 0.000951s | 0.000949s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001008s | 0.001019s | 0.001023s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000932s | 0.000946s | 0.000976s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000436s | 0.000405s | 0.000953s | byte equality observed |
| vector_options_test.test | 10 | 0.001136s | 0.001130s | 0.001120s | byte equality observed |
| vector_test.test | 3 | 0.004126s | 0.004069s | 0.006281s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
