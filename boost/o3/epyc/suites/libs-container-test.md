# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.496569 | 31.945959 | 27.535081 | 0.005577 | 0.005373 | 0.007638 |
| vector_options_test.test | RUN | 0.319088 | 1.476607 | 1.259217 | 0.001985 | 0.001956 | 0.002048 |
| uses_allocator_test.test | RUN | 0.061954 | 0.122119 | 0.164340 | 0.000743 | 0.000761 | 0.001865 |
| uses_allocator_construction_test.test | RUN | 0.180156 | 0.460306 | 0.524941 | 0.001659 | 0.001528 | 0.001812 |
| unsynchronized_pool_resource_test.test | RUN | 0.227782 | 1.319987 | 0.716681 | 0.001776 | 0.001898 | 0.001974 |
| tree_test.test | RUN | 0.924755 | 4.838986 | 3.964188 | 0.001553 | 0.001927 | 0.001449 |
| throw_exception_test.test | RUN | 0.116508 | 0.285297 | 0.403596 | 0.001602 | 0.001790 | 0.001789 |
| synchronized_pool_resource_test.test | RUN | 0.219550 | 1.341484 | 0.757609 | 0.001716 | 0.001972 | 0.001954 |
| string_view_compat_test.test | RUN | 0.367123 | 2.719167 | 1.407428 | 0.001712 | 0.001900 | 0.001774 |
| string_test.test | RUN | 1.449513 | 10.223298 | 7.354185 | 0.015633 | 0.015118 | 0.015373 |
| string_options_test.test | RUN | 0.291759 | 2.110941 | 1.203808 | 0.001818 | 0.001707 | 0.001718 |
| static_vector_test.test | RUN | 1.475415 | 8.482728 | 7.528689 | 0.002302 | 0.002316 | 0.002344 |
| static_vector_options_test.test | RUN | 0.211817 | 0.536358 | 0.712503 | 0.001907 | 0.001858 | 0.001983 |
| stable_vector_test.test | RUN | 3.228098 | 17.475705 | 14.396671 | 0.030877 | 0.031458 | 0.032697 |
| small_vector_test.test | RUN | 2.225657 | 12.127272 | 10.262542 | 0.003424 | 0.003255 | 0.005412 |
| small_vector_options_test.test | RUN | 0.351714 | 1.487890 | 1.375382 | 0.001826 | 0.002073 | 0.001893 |
| slist_test.test | RUN | 1.990306 | 10.864646 | 9.334973 | 0.025341 | 0.025188 | 0.024894 |
| set_test.test | RUN | 3.085929 | 20.572039 | 16.868365 | 0.014994 | 0.013940 | 0.015267 |
| segtor_test.test | RUN | 3.829309 | 22.193754 | 18.405941 | 0.611631 | 0.643697 | 0.633112 |
| segtor_options_test.test | RUN | 0.239529 | 0.637850 | 0.861365 | 0.001687 | 0.001782 | 0.001662 |
| scoped_allocator_usage_test.test | RUN | 0.768663 | 3.333765 | 3.204382 | 0.001680 | 0.001760 | 0.001740 |
| scoped_allocator_adaptor_test.test | RUN | 0.377317 | 1.007301 | 1.483127 | 0.001841 | 0.001694 | 0.001457 |
| resource_adaptor_test.test | RUN | 0.196297 | 0.579579 | 0.620072 | 0.001684 | 0.001496 | 0.001729 |
| polymorphic_allocator_test.test | RUN | 0.165733 | 0.471071 | 0.544392 | 0.001498 | 0.001587 | 0.001717 |
| pmr_vector_test.test | RUN | 0.095055 | 0.185363 | 0.250468 | 0.000681 | 0.000788 | 0.001751 |
| pmr_string_test.test | RUN | 0.186990 | 0.380819 | 0.532347 | 0.000779 | 0.000779 | 0.001740 |
| pmr_stable_vector_test.test | RUN | 0.193620 | 0.601990 | 0.714611 | 0.001688 | 0.001818 | 0.001431 |
| pmr_small_vector_test.test | RUN | 0.110682 | 0.246874 | 0.361959 | 0.001678 | 0.001800 | 0.001608 |
| pmr_slist_test.test | RUN | 0.149226 | 0.756009 | 0.715949 | 0.001701 | 0.001743 | 0.001684 |
| pmr_set_test.test | RUN | 0.173608 | 0.415468 | 0.572077 | 0.001726 | 0.001881 | 0.001607 |
| pmr_nest_test.test | RUN | 0.137451 | 0.279354 | 0.401543 | 0.001545 | 0.001821 | 0.001833 |
| pmr_map_test.test | RUN | 0.176327 | 0.433002 | 0.568224 | 0.001772 | 0.001882 | 0.001744 |
| pmr_list_test.test | RUN | 0.121614 | 0.261600 | 0.344746 | 0.001598 | 0.001845 | 0.001615 |
| pmr_hub_test.test | RUN | 0.171108 | 0.361185 | 0.454057 | 0.001644 | 0.001770 | 0.001854 |
| pmr_flat_set_test.test | RUN | 0.129414 | 0.286493 | 0.388320 | 0.001659 | 0.001666 | 0.001766 |
| pmr_flat_map_test.test | RUN | 0.141619 | 0.319817 | 0.442565 | 0.001590 | 0.001698 | 0.001625 |
| pmr_devector_test.test | RUN | 0.105117 | 0.287327 | 0.328095 | 0.001463 | 0.001501 | 0.001624 |
| pmr_deque_test.test | RUN | 0.102245 | 0.232823 | 0.354719 | 0.001491 | 0.001764 | 0.001775 |
| pair_test.test | RUN | 0.251385 | 0.562652 | 0.729075 | 0.001639 | 0.001784 | 0.001646 |
| null_iterators_test.test | RUN | 0.401518 | 1.108000 | 1.309035 | 0.001727 | 0.001894 | 0.001738 |
| node_handle_test.test | RUN | 0.163633 | 1.315640 | 0.483918 | 0.001470 | 0.001815 | 0.001846 |
| node_allocator_test.test | RUN | 2.325835 | 13.524494 | 11.373198 | 0.010454 | 0.010635 | 0.010496 |
| new_delete_resource_test.test | RUN | 0.214418 | 0.803581 | 0.717432 | 0.002412 | 0.002527 | 0.002457 |
| nest_test.test | RUN | 0.510624 | 3.578789 | 2.397617 | 0.001698 | 0.002001 | 0.001621 |
| nest_api_test.test | RUN | 0.839689 | 6.930875 | 4.804710 | 0.002636 | 0.002597 | 0.002614 |
| monotonic_buffer_resource_test.test | RUN | 0.227158 | 1.448471 | 0.638824 | 0.001676 | 0.001869 | 0.001765 |
| memory_resource_test.test | RUN | 0.135296 | 0.421428 | 0.415877 | 0.001708 | 0.001747 | 0.001828 |
| map_test.test | RUN | 4.148516 | 23.032258 | 24.239564 | 0.011328 | 0.011137 | 0.011053 |
| list_test.test | RUN | 2.136959 | 11.914434 | 10.024520 | 0.025067 | 0.022853 | 0.025570 |
| is_constructible_test.test | RUN | 0.088858 | 0.166818 | 0.254271 | 0.000745 | 0.000779 | 0.001700 |
| insert_vs_emplace_test.test | RUN | 0.252914 | 0.962497 | 1.351581 | 0.001806 | 0.002024 | 0.001812 |
| hub_uses_allocator_test.test | RUN | 0.283241 | 0.801538 | 0.993126 | 0.001658 | 0.001866 | 0.001592 |
| hub_stability_test.test | RUN | 0.554459 | 3.809133 | 3.239967 | 0.001874 | 0.002182 | 0.002119 |
| hub_sort_test.test | RUN | 0.352544 | 1.729012 | 1.601799 | 0.520344 | 0.519173 | 0.504863 |
| hub_pocxx_test.test | RUN | 0.305191 | 1.983626 | 1.193059 | 0.001597 | 0.001900 | 0.001711 |
| hub_new_extended_alignment_test.test | RUN | 0.195627 | 0.615509 | 0.652885 | 0.001719 | 0.001784 | 0.001788 |
| hub_exception_safety_test.test | RUN | 0.636491 | 4.718159 | 3.459488 | 0.093504 | 0.090912 | 0.090838 |
| hub_empty_sort_test.test | RUN | 0.226676 | 0.560521 | 0.727583 | 0.001688 | 0.001844 | 0.001610 |
| hub_api_test.test | RUN | 2.101500 | 19.463812 | 11.063186 | 0.004036 | 0.003761 | 0.003570 |
| global_resource_test.test | RUN | 0.128955 | 0.401667 | 0.388599 | 0.001620 | 0.002015 | 0.001769 |
| flat_tree_test.test | RUN | 3.929934 | 28.934332 | 19.717563 | 0.001672 | 0.001828 | 0.001680 |
| flat_set_test.test | RUN | 4.726990 | 36.444238 | 26.303603 | 0.008571 | 0.006919 | 0.008116 |
| flat_set_adaptor_test.test | RUN | 3.541389 | 32.430267 | 20.529727 | 0.008454 | 0.007713 | 0.008536 |
| flat_map_test.test | RUN | 7.289720 | 54.298820 | 42.918636 | 0.009079 | 0.008892 | 0.008660 |
| flat_map_adaptor_test.test | RUN | 4.876598 | 39.346817 | 30.489442 | 0.008654 | 0.008006 | 0.008024 |
| explicit_inst_vector_test.test | RUN | 0.805447 | 5.373430 | 4.481194 | 0.001662 | 0.001706 | 0.001706 |
| explicit_inst_string_test.test | RUN | 1.092380 | 9.437347 | 6.106766 | 0.001774 | 0.001832 | 0.001762 |
| explicit_inst_static_vector_test.test | RUN | 0.118915 | 0.364009 | 0.457134 | 0.001641 | 0.001820 | 0.001519 |
| explicit_inst_stable_vector_test.test | RUN | 0.655353 | 3.447259 | 2.754408 | 0.001647 | 0.001926 | 0.001715 |
| explicit_inst_small_vector_test.test | RUN | 0.558265 | 3.064529 | 2.701987 | 0.001716 | 0.001716 | 0.001718 |
| explicit_inst_slist_test.test | RUN | 0.441308 | 2.781730 | 1.981878 | 0.001763 | 0.001755 | 0.001691 |
| explicit_inst_set_test.test | RUN | 0.611606 | 3.294731 | 2.482859 | 0.001754 | 0.001758 | 0.001753 |
| explicit_inst_map_test.test | RUN | 0.668338 | 3.422936 | 2.688299 | 0.001604 | 0.001781 | 0.001419 |
| explicit_inst_list_test.test | RUN | 0.154686 | 0.788494 | 0.674307 | 0.001678 | 0.001538 | 0.001686 |
| explicit_inst_flat_set_test.test | RUN | 3.196779 | 24.123493 | 15.317136 | 0.001657 | 0.001624 | 0.001844 |
| explicit_inst_flat_map_test.test | RUN | 3.443858 | 25.222487 | 17.393077 | 0.001608 | 0.001878 | 0.001712 |
| explicit_inst_devector_test.test | RUN | 0.472092 | 3.057197 | 2.187372 | 0.001733 | 0.001735 | 0.001671 |
| explicit_inst_deque_test.test | RUN | 0.477231 | 3.379719 | 2.378421 | 0.001691 | 0.001714 | 0.001581 |
| devector_test.test | RUN | 5.761674 | 40.805788 | 27.742435 | 0.003638 | 0.003458 | 0.004642 |
| devector_options_test.test | RUN | 0.324792 | 1.797896 | 1.246041 | 0.002116 | 0.001934 | 0.001893 |
| deque_test.test | RUN | 4.216192 | 20.507210 | 20.202905 | 0.667561 | 0.380415 | 0.427656 |
| deque_options_test.test | RUN | 0.247434 | 0.677408 | 0.964322 | 0.001802 | 0.001726 | 0.001947 |
| copy_move_algo_test.test | RUN | 0.227365 | 0.815333 | 0.906223 | 0.001974 | 0.001971 | 0.001582 |
| common_iterator_test.test | RUN | 0.018570 | 0.048137 | 0.048822 | 0.000730 | 0.000774 | 0.001720 |
| boost_iterator_comp_test.test | RUN | 0.340170 | 0.976168 | 1.094652 | 0.001776 | 0.001788 | 0.001710 |
| allocator_traits_test.test | RUN | 0.204054 | 0.459293 | 0.618219 | 0.001796 | 0.001714 | 0.001632 |
| alloc_full_test.test | RUN | 0.214916 | 0.894086 | 0.815026 | 0.004725 | 0.004578 | 0.004593 |
| alloc_basic_test.test | RUN | 0.179360 | 0.660591 | 0.600312 | 0.001692 | 0.001925 | 0.001865 |
| adaptive_pool_test.test | RUN | 2.272698 | 13.798795 | 11.672993 | 0.010117 | 0.009648 | 0.014577 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.975× | 0.979×, 0.972× | 0.997× |
| clang | 1.015× | 1.023×, 1.008× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.010225s | 0.009806s | 0.010280s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001053s | 0.001025s | 0.001038s | byte equality observed |
| alloc_full_test.test | 7 | 0.002978s | 0.002988s | 0.003052s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000954s | 0.000952s | 0.000944s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000991s | 0.000995s | 0.000969s | byte equality observed |
| common_iterator_test.test | 10 | 0.000474s | 0.000471s | 0.000939s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001200s | 0.001084s | 0.001096s | byte equality observed |
| deque_options_test.test | 10 | 0.001025s | 0.001020s | 0.001012s | byte equality observed |
| deque_test.test | 1 | 0.416321s | 0.394910s | 0.461210s | byte equality observed |
| devector_options_test.test | 10 | 0.001119s | 0.001064s | 0.001067s | byte equality observed |
| devector_test.test | 5 | 0.003166s | 0.003092s | 0.004246s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000927s | 0.000923s | 0.000923s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000913s | 0.000915s | 0.000915s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000936s | 0.000917s | 0.000934s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000931s | 0.000932s | 0.000921s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000919s | 0.000923s | 0.000919s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000929s | 0.000930s | 0.000913s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000930s | 0.000924s | 0.000922s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000943s | 0.000938s | 0.000931s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000931s | 0.000927s | 0.000920s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000926s | 0.000930s | 0.000927s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000909s | 0.000912s | 0.000912s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000921s | 0.000929s | 0.000929s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000919s | 0.000918s | 0.000924s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005857s | 0.005568s | 0.005737s | byte equality observed |
| flat_map_test.test | 4 | 0.006242s | 0.005965s | 0.005909s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005843s | 0.005324s | 0.005870s | byte equality observed |
| flat_set_test.test | 4 | 0.005830s | 0.005114s | 0.005801s | byte equality observed |
| flat_tree_test.test | 10 | 0.000948s | 0.000926s | 0.000921s | byte equality observed |
| global_resource_test.test | 10 | 0.000964s | 0.000959s | 0.000975s | byte equality observed |
| hub_api_test.test | 7 | 0.002630s | 0.002173s | 0.002132s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000937s | 0.000940s | 0.000937s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.068119s | 0.062535s | 0.061384s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001064s | 0.001053s | 0.000989s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000990s | 0.001034s | 0.000962s | byte equality observed |
| hub_sort_test.test | 1 | 0.434867s | 0.434800s | 0.427281s | byte equality observed |
| hub_stability_test.test | 10 | 0.001176s | 0.001157s | 0.001173s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000941s | 0.000935s | 0.000912s | byte equality observed |
| insert_vs_emplace_test.test | 6 | 0.000965s | 0.000956s | 0.000944s | byte equality observed |
| is_constructible_test.test | 10 | 0.000448s | 0.000441s | 0.000885s | byte equality observed |
| list_test.test | 2 | 0.017138s | 0.017332s | 0.017585s | byte equality observed |
| map_test.test | 3 | 0.007624s | 0.007720s | 0.007696s | byte equality observed |
| memory_resource_test.test | 10 | 0.000963s | 0.000939s | 0.000935s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000961s | 0.000975s | 0.000930s | byte equality observed |
| nest_api_test.test | 10 | 0.001558s | 0.001590s | 0.001575s | byte equality observed |
| nest_test.test | 10 | 0.000973s | 0.001016s | 0.000953s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001425s | 0.001431s | 0.001385s | byte equality observed |
| node_allocator_test.test | 3 | 0.007118s | 0.007089s | 0.007106s | byte equality observed |
| node_handle_test.test | 10 | 0.000976s | 0.000962s | 0.000918s | byte equality observed |
| null_iterators_test.test | 10 | 0.000958s | 0.000944s | 0.000911s | byte equality observed |
| pair_test.test | 10 | 0.000952s | 0.000938s | 0.000906s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000930s | 0.000929s | 0.000901s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000943s | 0.000927s | 0.000897s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000937s | 0.000927s | 0.000897s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000946s | 0.000924s | 0.000901s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000923s | 0.000927s | 0.000891s | byte equality observed |
| pmr_list_test.test | 10 | 0.000930s | 0.000926s | 0.000897s | byte equality observed |
| pmr_map_test.test | 10 | 0.000932s | 0.000951s | 0.000907s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000923s | 0.000926s | 0.000921s | byte equality observed |
| pmr_set_test.test | 10 | 0.000950s | 0.000930s | 0.000919s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000944s | 0.000931s | 0.000906s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000929s | 0.000942s | 0.000899s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000944s | 0.000938s | 0.000910s | byte equality observed |
| pmr_string_test.test | 10 | 0.000456s | 0.000453s | 0.000943s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000454s | 0.000453s | 0.000959s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000973s | 0.000987s | 0.000956s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000983s | 0.001001s | 0.000959s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000985s | 0.001015s | 0.001006s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000997s | 0.000990s | 0.000971s | byte equality observed |
| segtor_options_test.test | 10 | 0.001004s | 0.000999s | 0.000980s | byte equality observed |
| segtor_test.test | 1 | 0.381686s | 0.374485s | 0.368961s | byte equality observed |
| set_test.test | 2 | 0.010877s | 0.009634s | 0.010963s | byte equality observed |
| slist_test.test | 2 | 0.016813s | 0.016907s | 0.017093s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001037s | 0.001030s | 0.001034s | byte equality observed |
| small_vector_test.test | 6 | 0.002039s | 0.001900s | 0.003542s | byte equality observed |
| stable_vector_test.test | 1 | 0.025166s | 0.025406s | 0.026436s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001005s | 0.000992s | 0.001029s | byte equality observed |
| static_vector_test.test | 10 | 0.001269s | 0.001257s | 0.001276s | byte equality observed |
| string_options_test.test | 10 | 0.000978s | 0.000986s | 0.000991s | byte equality observed |
| string_test.test | 2 | 0.011114s | 0.011870s | 0.011442s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000923s | 0.000955s | 0.000949s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000976s | 0.001017s | 0.001002s | byte equality observed |
| throw_exception_test.test | 10 | 0.000912s | 0.000923s | 0.000933s | byte equality observed |
| tree_test.test | 10 | 0.000913s | 0.000933s | 0.000925s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000979s | 0.000990s | 0.000991s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000941s | 0.000942s | 0.000928s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000444s | 0.000443s | 0.000917s | byte equality observed |
| vector_options_test.test | 10 | 0.001080s | 0.001065s | 0.001075s | byte equality observed |
| vector_test.test | 4 | 0.003414s | 0.003409s | 0.004838s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
