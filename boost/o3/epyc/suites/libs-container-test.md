# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.505570 | 31.444865 | 27.313204 | 0.006235 | 0.005475 | 0.007474 |
| vector_options_test.test | RUN | 0.322342 | 1.457409 | 1.173380 | 0.002107 | 0.001840 | 0.002042 |
| uses_allocator_test.test | RUN | 0.059474 | 0.121866 | 0.162073 | 0.000777 | 0.000747 | 0.001668 |
| uses_allocator_construction_test.test | RUN | 0.177685 | 0.456754 | 0.577454 | 0.001757 | 0.001612 | 0.001662 |
| unsynchronized_pool_resource_test.test | RUN | 0.227865 | 1.292021 | 0.694338 | 0.001918 | 0.001696 | 0.001775 |
| tree_test.test | RUN | 0.928387 | 4.842246 | 3.840930 | 0.001779 | 0.001792 | 0.001672 |
| throw_exception_test.test | RUN | 0.133297 | 0.287600 | 0.343299 | 0.001683 | 0.001792 | 0.001782 |
| synchronized_pool_resource_test.test | RUN | 0.242958 | 1.327261 | 0.704336 | 0.001805 | 0.001932 | 0.001756 |
| string_view_compat_test.test | RUN | 0.384285 | 2.674167 | 1.363113 | 0.001776 | 0.001838 | 0.001718 |
| string_test.test | RUN | 1.665116 | 9.973582 | 7.375724 | 0.015400 | 0.015283 | 0.015427 |
| string_options_test.test | RUN | 0.305497 | 2.147238 | 1.215507 | 0.001776 | 0.002020 | 0.001750 |
| static_vector_test.test | RUN | 1.605699 | 8.352831 | 7.325047 | 0.002420 | 0.002374 | 0.002347 |
| static_vector_options_test.test | RUN | 0.224602 | 0.572105 | 0.699408 | 0.001914 | 0.001878 | 0.001856 |
| stable_vector_test.test | RUN | 3.719057 | 17.138732 | 14.035171 | 0.030962 | 0.031853 | 0.033351 |
| small_vector_test.test | RUN | 2.515660 | 12.226797 | 10.145709 | 0.003925 | 0.003264 | 0.005435 |
| small_vector_options_test.test | RUN | 0.385255 | 1.476531 | 1.381935 | 0.001993 | 0.001939 | 0.001893 |
| slist_test.test | RUN | 2.214086 | 10.941872 | 9.082930 | 0.024390 | 0.024230 | 0.024903 |
| set_test.test | RUN | 3.360718 | 20.508745 | 16.299434 | 0.015427 | 0.013640 | 0.014361 |
| segtor_test.test | RUN | 4.605602 | 21.953820 | 17.732195 | 0.668408 | 0.647057 | 0.649095 |
| segtor_options_test.test | RUN | 0.257783 | 0.647826 | 0.869129 | 0.001641 | 0.001956 | 0.001640 |
| scoped_allocator_usage_test.test | RUN | 0.813382 | 3.338741 | 3.170223 | 0.001744 | 0.001873 | 0.001712 |
| scoped_allocator_adaptor_test.test | RUN | 0.385712 | 0.977757 | 1.482476 | 0.001819 | 0.001760 | 0.001733 |
| resource_adaptor_test.test | RUN | 0.206274 | 0.586063 | 0.611076 | 0.001466 | 0.001854 | 0.001672 |
| polymorphic_allocator_test.test | RUN | 0.171741 | 0.468414 | 0.510140 | 0.001708 | 0.001783 | 0.001596 |
| pmr_vector_test.test | RUN | 0.095527 | 0.184778 | 0.279548 | 0.000758 | 0.000836 | 0.001608 |
| pmr_string_test.test | RUN | 0.190615 | 0.378045 | 0.541319 | 0.000595 | 0.000775 | 0.001664 |
| pmr_stable_vector_test.test | RUN | 0.200409 | 0.597168 | 0.726740 | 0.001745 | 0.001435 | 0.001734 |
| pmr_small_vector_test.test | RUN | 0.116884 | 0.251267 | 0.317878 | 0.001695 | 0.001820 | 0.001666 |
| pmr_slist_test.test | RUN | 0.159991 | 0.748637 | 0.692498 | 0.001746 | 0.001792 | 0.001480 |
| pmr_set_test.test | RUN | 0.181061 | 0.416198 | 0.548307 | 0.001801 | 0.001778 | 0.001784 |
| pmr_nest_test.test | RUN | 0.141763 | 0.289024 | 0.383249 | 0.001725 | 0.001847 | 0.001669 |
| pmr_map_test.test | RUN | 0.188645 | 0.427644 | 0.546297 | 0.001534 | 0.001806 | 0.001682 |
| pmr_list_test.test | RUN | 0.123110 | 0.267688 | 0.345773 | 0.001736 | 0.001808 | 0.001721 |
| pmr_hub_test.test | RUN | 0.177759 | 0.349370 | 0.455579 | 0.001747 | 0.001761 | 0.001705 |
| pmr_flat_set_test.test | RUN | 0.136784 | 0.273490 | 0.393227 | 0.001734 | 0.001818 | 0.001771 |
| pmr_flat_map_test.test | RUN | 0.159284 | 0.319819 | 0.459686 | 0.001635 | 0.001581 | 0.001636 |
| pmr_devector_test.test | RUN | 0.108142 | 0.280103 | 0.353668 | 0.001711 | 0.001718 | 0.001610 |
| pmr_deque_test.test | RUN | 0.108703 | 0.229321 | 0.356138 | 0.001749 | 0.001817 | 0.001658 |
| pair_test.test | RUN | 0.272524 | 0.540782 | 0.802191 | 0.001748 | 0.001785 | 0.001805 |
| null_iterators_test.test | RUN | 0.409248 | 1.073212 | 1.309751 | 0.001768 | 0.001778 | 0.001794 |
| node_handle_test.test | RUN | 0.179636 | 1.333486 | 0.549572 | 0.001868 | 0.001956 | 0.001427 |
| node_allocator_test.test | RUN | 2.560454 | 13.571341 | 11.144055 | 0.010264 | 0.010436 | 0.010481 |
| new_delete_resource_test.test | RUN | 0.228776 | 0.817536 | 0.753718 | 0.002595 | 0.002505 | 0.001915 |
| nest_test.test | RUN | 0.536001 | 3.702682 | 2.519465 | 0.001892 | 0.001853 | 0.001822 |
| nest_api_test.test | RUN | 0.953099 | 7.098761 | 4.927279 | 0.002674 | 0.002600 | 0.002667 |
| monotonic_buffer_resource_test.test | RUN | 0.236989 | 1.464639 | 0.745240 | 0.001615 | 0.001812 | 0.001710 |
| memory_resource_test.test | RUN | 0.146816 | 0.424178 | 0.424554 | 0.001702 | 0.001780 | 0.001515 |
| map_test.test | RUN | 4.722412 | 23.186048 | 23.823907 | 0.011355 | 0.010919 | 0.009502 |
| list_test.test | RUN | 2.396090 | 11.955366 | 9.876520 | 0.024497 | 0.025509 | 0.024664 |
| is_constructible_test.test | RUN | 0.084037 | 0.157102 | 0.253507 | 0.000766 | 0.000831 | 0.001780 |
| insert_vs_emplace_test.test | RUN | 0.266752 | 0.968006 | 1.310416 | 0.001850 | 0.001748 | 0.001770 |
| hub_uses_allocator_test.test | RUN | 0.282961 | 0.771374 | 0.977207 | 0.001874 | 0.001849 | 0.001761 |
| hub_stability_test.test | RUN | 0.577950 | 3.796951 | 3.320023 | 0.002146 | 0.002208 | 0.001944 |
| hub_sort_test.test | RUN | 0.370548 | 1.704702 | 1.574679 | 0.527163 | 0.525926 | 0.504900 |
| hub_pocxx_test.test | RUN | 0.368910 | 2.052603 | 1.195577 | 0.001756 | 0.001890 | 0.001488 |
| hub_new_extended_alignment_test.test | RUN | 0.202059 | 0.635812 | 0.649539 | 0.001818 | 0.001833 | 0.001467 |
| hub_exception_safety_test.test | RUN | 0.760382 | 4.700803 | 3.399115 | 0.091088 | 0.085539 | 0.086737 |
| hub_empty_sort_test.test | RUN | 0.225194 | 0.570229 | 0.726529 | 0.001791 | 0.001815 | 0.001660 |
| hub_api_test.test | RUN | 2.456023 | 19.964259 | 10.891108 | 0.003948 | 0.003746 | 0.003564 |
| global_resource_test.test | RUN | 0.131668 | 0.402384 | 0.390235 | 0.001807 | 0.001697 | 0.001624 |
| flat_tree_test.test | RUN | 4.432118 | 29.608565 | 19.463741 | 0.001691 | 0.001870 | 0.001733 |
| flat_set_test.test | RUN | 5.356786 | 37.290370 | 25.522828 | 0.008382 | 0.007410 | 0.008102 |
| flat_set_adaptor_test.test | RUN | 4.081804 | 33.644426 | 20.494732 | 0.007984 | 0.007832 | 0.008476 |
| flat_map_test.test | RUN | 8.572311 | 55.368959 | 42.573993 | 0.009182 | 0.008854 | 0.008410 |
| flat_map_adaptor_test.test | RUN | 5.732589 | 40.149756 | 30.433209 | 0.007859 | 0.008065 | 0.008341 |
| explicit_inst_vector_test.test | RUN | 0.892847 | 5.387462 | 4.424106 | 0.001776 | 0.001774 | 0.001649 |
| explicit_inst_string_test.test | RUN | 1.192970 | 9.603551 | 5.904812 | 0.001790 | 0.001718 | 0.001724 |
| explicit_inst_static_vector_test.test | RUN | 0.120209 | 0.376378 | 0.439661 | 0.001737 | 0.001625 | 0.001582 |
| explicit_inst_stable_vector_test.test | RUN | 0.730775 | 3.508364 | 2.848987 | 0.001592 | 0.001772 | 0.001558 |
| explicit_inst_small_vector_test.test | RUN | 0.610741 | 3.169200 | 2.674572 | 0.001773 | 0.001850 | 0.001708 |
| explicit_inst_slist_test.test | RUN | 0.480593 | 2.862912 | 2.053186 | 0.001846 | 0.001873 | 0.001682 |
| explicit_inst_set_test.test | RUN | 0.648796 | 3.312656 | 2.462043 | 0.001832 | 0.001837 | 0.001694 |
| explicit_inst_map_test.test | RUN | 0.701029 | 3.511191 | 2.646769 | 0.001768 | 0.001859 | 0.001731 |
| explicit_inst_list_test.test | RUN | 0.171014 | 0.800201 | 0.669532 | 0.001800 | 0.001771 | 0.001708 |
| explicit_inst_flat_set_test.test | RUN | 3.691971 | 24.520392 | 15.256787 | 0.001748 | 0.001802 | 0.001755 |
| explicit_inst_flat_map_test.test | RUN | 4.066670 | 25.450945 | 17.452385 | 0.001776 | 0.001696 | 0.001692 |
| explicit_inst_devector_test.test | RUN | 0.488208 | 3.012506 | 2.249324 | 0.001797 | 0.001845 | 0.001696 |
| explicit_inst_deque_test.test | RUN | 0.513710 | 3.362855 | 2.372165 | 0.001802 | 0.001741 | 0.001661 |
| devector_test.test | RUN | 7.281241 | 37.838776 | 27.495912 | 0.003858 | 0.003609 | 0.004623 |
| devector_options_test.test | RUN | 0.345548 | 1.834983 | 1.240002 | 0.002106 | 0.001972 | 0.002010 |
| deque_test.test | RUN | 4.435523 | 25.118592 | 19.834442 | 0.408491 | 0.362648 | 0.422313 |
| deque_options_test.test | RUN | 0.245891 | 0.714883 | 0.861852 | 0.001428 | 0.001864 | 0.001787 |
| copy_move_algo_test.test | RUN | 0.235339 | 0.840436 | 0.797366 | 0.002001 | 0.001646 | 0.001894 |
| common_iterator_test.test | RUN | 0.019458 | 0.042929 | 0.044979 | 0.000649 | 0.000714 | 0.001466 |
| boost_iterator_comp_test.test | RUN | 0.345737 | 1.004833 | 1.230357 | 0.001529 | 0.001778 | 0.001814 |
| allocator_traits_test.test | RUN | 0.209764 | 0.458900 | 0.625756 | 0.001654 | 0.001710 | 0.001920 |
| alloc_full_test.test | RUN | 0.219984 | 0.881727 | 0.852503 | 0.004598 | 0.004987 | 0.004814 |
| alloc_basic_test.test | RUN | 0.187883 | 0.662911 | 0.633897 | 0.001517 | 0.001896 | 0.001944 |
| adaptive_pool_test.test | RUN | 2.538175 | 14.470388 | 11.209435 | 0.010185 | 0.013443 | 0.014870 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.946× | 0.936×, 0.955× | 0.991× |
| clang | 0.983× | 0.990×, 0.976× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.010177s | 0.009754s | 0.010344s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001042s | 0.001039s | 0.001064s | byte equality observed |
| alloc_full_test.test | 7 | 0.003027s | 0.002956s | 0.003059s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000959s | 0.000951s | 0.000965s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000999s | 0.001006s | 0.000993s | byte equality observed |
| common_iterator_test.test | 10 | 0.000473s | 0.000465s | 0.000963s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001218s | 0.001111s | 0.001101s | byte equality observed |
| deque_options_test.test | 10 | 0.001027s | 0.001013s | 0.001038s | byte equality observed |
| deque_test.test | 1 | 0.435931s | 0.395821s | 0.450202s | byte equality observed |
| devector_options_test.test | 10 | 0.001123s | 0.001071s | 0.001053s | byte equality observed |
| devector_test.test | 5 | 0.003284s | 0.003104s | 0.004243s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000934s | 0.000927s | 0.000922s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000908s | 0.000909s | 0.000922s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000914s | 0.000926s | 0.000923s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000915s | 0.000923s | 0.000924s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000913s | 0.000911s | 0.000904s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000922s | 0.000922s | 0.000932s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000937s | 0.000924s | 0.000928s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000925s | 0.000931s | 0.000932s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000931s | 0.000936s | 0.000942s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000939s | 0.000932s | 0.000930s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000916s | 0.000914s | 0.000915s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000929s | 0.000944s | 0.000946s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000919s | 0.000926s | 0.000936s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.005807s | 0.005600s | 0.005749s | byte equality observed |
| flat_map_test.test | 4 | 0.006239s | 0.005981s | 0.005933s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005891s | 0.005338s | 0.005892s | byte equality observed |
| flat_set_test.test | 4 | 0.005716s | 0.005127s | 0.005788s | byte equality observed |
| flat_tree_test.test | 10 | 0.000956s | 0.000925s | 0.000934s | byte equality observed |
| global_resource_test.test | 10 | 0.000967s | 0.000961s | 0.000977s | byte equality observed |
| hub_api_test.test | 8 | 0.002419s | 0.002160s | 0.002223s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000931s | 0.000938s | 0.000939s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.066586s | 0.064602s | 0.066016s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000997s | 0.000995s | 0.000993s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000997s | 0.000982s | 0.001017s | byte equality observed |
| hub_sort_test.test | 1 | 0.438493s | 0.437276s | 0.423992s | byte equality observed |
| hub_stability_test.test | 10 | 0.001169s | 0.001174s | 0.001174s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000940s | 0.000941s | 0.000943s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000979s | 0.000956s | 0.001005s | byte equality observed |
| is_constructible_test.test | 10 | 0.000456s | 0.000438s | 0.000927s | byte equality observed |
| list_test.test | 2 | 0.017000s | 0.017449s | 0.017580s | byte equality observed |
| map_test.test | 3 | 0.007774s | 0.007757s | 0.007744s | byte equality observed |
| memory_resource_test.test | 10 | 0.000960s | 0.000964s | 0.000950s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000968s | 0.000946s | 0.000955s | byte equality observed |
| nest_api_test.test | 10 | 0.001568s | 0.001574s | 0.001597s | byte equality observed |
| nest_test.test | 10 | 0.000971s | 0.001015s | 0.000974s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001402s | 0.001384s | 0.001418s | byte equality observed |
| node_allocator_test.test | 3 | 0.007061s | 0.006980s | 0.007427s | byte equality observed |
| node_handle_test.test | 10 | 0.000956s | 0.000956s | 0.000975s | byte equality observed |
| null_iterators_test.test | 10 | 0.000947s | 0.000917s | 0.000941s | byte equality observed |
| pair_test.test | 10 | 0.000938s | 0.000940s | 0.000955s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000924s | 0.000932s | 0.000919s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000917s | 0.000921s | 0.000909s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000925s | 0.000910s | 0.000938s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000919s | 0.000959s | 0.000931s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000925s | 0.000946s | 0.000933s | byte equality observed |
| pmr_list_test.test | 10 | 0.000935s | 0.000977s | 0.000928s | byte equality observed |
| pmr_map_test.test | 10 | 0.000934s | 0.000945s | 0.000935s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000931s | 0.000936s | 0.000955s | byte equality observed |
| pmr_set_test.test | 10 | 0.000947s | 0.000995s | 0.000926s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000948s | 0.000935s | 0.000943s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000943s | 0.000949s | 0.000948s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000983s | 0.000990s | 0.000951s | byte equality observed |
| pmr_string_test.test | 10 | 0.000468s | 0.000467s | 0.000953s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000465s | 0.000474s | 0.000939s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001010s | 0.001019s | 0.000960s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001017s | 0.000991s | 0.001019s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001001s | 0.000989s | 0.001019s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001016s | 0.001002s | 0.000986s | byte equality observed |
| segtor_options_test.test | 10 | 0.001010s | 0.000998s | 0.001029s | byte equality observed |
| segtor_test.test | 1 | 0.403643s | 0.372873s | 0.369208s | byte equality observed |
| set_test.test | 2 | 0.010801s | 0.009644s | 0.011033s | byte equality observed |
| slist_test.test | 2 | 0.016942s | 0.017045s | 0.017036s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001085s | 0.001032s | 0.001049s | byte equality observed |
| small_vector_test.test | 6 | 0.002124s | 0.001944s | 0.003564s | byte equality observed |
| stable_vector_test.test | 1 | 0.025295s | 0.025419s | 0.026413s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001031s | 0.000988s | 0.001038s | byte equality observed |
| static_vector_test.test | 10 | 0.001289s | 0.001198s | 0.001271s | byte equality observed |
| string_options_test.test | 10 | 0.000995s | 0.000980s | 0.000992s | byte equality observed |
| string_test.test | 2 | 0.010940s | 0.012025s | 0.011569s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000973s | 0.000954s | 0.000971s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001007s | 0.001036s | 0.001007s | byte equality observed |
| throw_exception_test.test | 10 | 0.000932s | 0.000950s | 0.000967s | byte equality observed |
| tree_test.test | 10 | 0.000940s | 0.000959s | 0.000923s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000997s | 0.000994s | 0.001013s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000943s | 0.000931s | 0.000939s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000455s | 0.000435s | 0.000932s | byte equality observed |
| vector_options_test.test | 10 | 0.001086s | 0.001054s | 0.001075s | byte equality observed |
| vector_test.test | 4 | 0.003494s | 0.003539s | 0.004860s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
