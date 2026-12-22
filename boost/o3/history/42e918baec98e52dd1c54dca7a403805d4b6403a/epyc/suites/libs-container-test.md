# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.604472 | 31.679000 | 26.830482 | 0.005908 | 0.005326 | 0.007371 |
| vector_options_test.test | RUN | 0.320296 | 1.459640 | 1.138063 | 0.001952 | 0.002024 | 0.001860 |
| uses_allocator_test.test | RUN | 0.059186 | 0.122146 | 0.163291 | 0.000536 | 0.000726 | 0.001650 |
| uses_allocator_construction_test.test | RUN | 0.176816 | 0.452789 | 0.567867 | 0.001637 | 0.001607 | 0.001654 |
| unsynchronized_pool_resource_test.test | RUN | 0.225983 | 1.332430 | 0.743446 | 0.001779 | 0.001793 | 0.001655 |
| tree_test.test | RUN | 0.922105 | 4.724875 | 3.803581 | 0.001735 | 0.001757 | 0.001705 |
| throw_exception_test.test | RUN | 0.135341 | 0.285574 | 0.394775 | 0.001595 | 0.001647 | 0.001649 |
| synchronized_pool_resource_test.test | RUN | 0.234492 | 1.308816 | 0.738203 | 0.001592 | 0.001834 | 0.001785 |
| string_view_compat_test.test | RUN | 0.386216 | 2.628147 | 1.383751 | 0.001658 | 0.001831 | 0.001695 |
| string_test.test | RUN | 1.761270 | 10.020028 | 7.079089 | 0.015035 | 0.015254 | 0.015173 |
| string_options_test.test | RUN | 0.305460 | 2.151846 | 1.196939 | 0.001788 | 0.001958 | 0.001659 |
| static_vector_test.test | RUN | 1.637194 | 8.291934 | 7.268144 | 0.002330 | 0.002389 | 0.002259 |
| static_vector_options_test.test | RUN | 0.214360 | 0.577276 | 0.679277 | 0.001745 | 0.001962 | 0.001767 |
| stable_vector_test.test | RUN | 3.839142 | 17.518371 | 14.002156 | 0.030979 | 0.031789 | 0.032580 |
| small_vector_test.test | RUN | 2.685517 | 12.166726 | 10.054853 | 0.003675 | 0.003310 | 0.005125 |
| small_vector_options_test.test | RUN | 0.356363 | 1.506140 | 1.364748 | 0.001952 | 0.002194 | 0.001852 |
| slist_test.test | RUN | 2.233637 | 11.029754 | 8.974262 | 0.024514 | 0.024970 | 0.024862 |
| set_test.test | RUN | 3.299842 | 20.994436 | 16.199545 | 0.015063 | 0.013703 | 0.014947 |
| segtor_test.test | RUN | 4.692578 | 22.358057 | 18.470528 | 0.719256 | 0.646635 | 0.649304 |
| segtor_options_test.test | RUN | 0.252235 | 0.660591 | 0.879076 | 0.001804 | 0.001710 | 0.001668 |
| scoped_allocator_usage_test.test | RUN | 0.814145 | 3.459861 | 3.159605 | 0.001740 | 0.001729 | 0.001652 |
| scoped_allocator_adaptor_test.test | RUN | 0.408987 | 0.977694 | 1.408179 | 0.001777 | 0.001790 | 0.001624 |
| resource_adaptor_test.test | RUN | 0.196509 | 0.566935 | 0.645153 | 0.001591 | 0.001730 | 0.001730 |
| polymorphic_allocator_test.test | RUN | 0.169392 | 0.469322 | 0.525392 | 0.001626 | 0.001744 | 0.001532 |
| pmr_vector_test.test | RUN | 0.098835 | 0.176046 | 0.291833 | 0.000598 | 0.000773 | 0.001771 |
| pmr_string_test.test | RUN | 0.187935 | 0.361355 | 0.515413 | 0.000732 | 0.000755 | 0.001559 |
| pmr_stable_vector_test.test | RUN | 0.209818 | 0.577038 | 0.730307 | 0.001670 | 0.001698 | 0.001448 |
| pmr_small_vector_test.test | RUN | 0.112369 | 0.245032 | 0.324211 | 0.001326 | 0.001481 | 0.001606 |
| pmr_slist_test.test | RUN | 0.159335 | 0.771165 | 0.703936 | 0.001488 | 0.001734 | 0.001807 |
| pmr_set_test.test | RUN | 0.169098 | 0.421097 | 0.541789 | 0.001247 | 0.001778 | 0.001627 |
| pmr_nest_test.test | RUN | 0.138520 | 0.283257 | 0.356478 | 0.001599 | 0.001874 | 0.001608 |
| pmr_map_test.test | RUN | 0.184631 | 0.437599 | 0.489065 | 0.001636 | 0.001702 | 0.001683 |
| pmr_list_test.test | RUN | 0.120877 | 0.271519 | 0.385550 | 0.001591 | 0.001565 | 0.001682 |
| pmr_hub_test.test | RUN | 0.168123 | 0.361313 | 0.494644 | 0.001543 | 0.001698 | 0.001725 |
| pmr_flat_set_test.test | RUN | 0.130421 | 0.276393 | 0.383922 | 0.001611 | 0.001661 | 0.001652 |
| pmr_flat_map_test.test | RUN | 0.155435 | 0.333498 | 0.495752 | 0.001340 | 0.001694 | 0.001744 |
| pmr_devector_test.test | RUN | 0.104196 | 0.287467 | 0.318334 | 0.001749 | 0.001490 | 0.001461 |
| pmr_deque_test.test | RUN | 0.104580 | 0.237839 | 0.316886 | 0.001536 | 0.001790 | 0.001548 |
| pair_test.test | RUN | 0.266462 | 0.571115 | 0.771217 | 0.001767 | 0.001864 | 0.001741 |
| null_iterators_test.test | RUN | 0.406184 | 1.111859 | 1.216918 | 0.001600 | 0.001766 | 0.001642 |
| node_handle_test.test | RUN | 0.178358 | 1.352427 | 0.524015 | 0.001724 | 0.001890 | 0.001651 |
| node_allocator_test.test | RUN | 2.741575 | 13.610899 | 11.292192 | 0.010461 | 0.010248 | 0.010554 |
| new_delete_resource_test.test | RUN | 0.214677 | 0.841955 | 0.710185 | 0.002328 | 0.002590 | 0.002401 |
| nest_test.test | RUN | 0.563256 | 3.746357 | 2.396132 | 0.001656 | 0.001870 | 0.001795 |
| nest_api_test.test | RUN | 0.880107 | 7.014401 | 4.820588 | 0.002538 | 0.002396 | 0.002504 |
| monotonic_buffer_resource_test.test | RUN | 0.226208 | 1.473823 | 0.609118 | 0.001554 | 0.001802 | 0.001537 |
| memory_resource_test.test | RUN | 0.135620 | 0.438308 | 0.423767 | 0.001706 | 0.001967 | 0.001790 |
| map_test.test | RUN | 4.707867 | 23.163008 | 23.557092 | 0.011221 | 0.010587 | 0.010767 |
| list_test.test | RUN | 2.408996 | 11.877094 | 9.747944 | 0.025287 | 0.025698 | 0.025466 |
| is_constructible_test.test | RUN | 0.083166 | 0.157842 | 0.252381 | 0.000756 | 0.000818 | 0.001659 |
| insert_vs_emplace_test.test | RUN | 0.268288 | 0.931554 | 1.371979 | 0.001772 | 0.001931 | 0.001689 |
| hub_uses_allocator_test.test | RUN | 0.285681 | 0.849877 | 0.943252 | 0.001497 | 0.001665 | 0.001526 |
| hub_stability_test.test | RUN | 0.586163 | 3.753794 | 3.231612 | 0.002202 | 0.002067 | 0.001896 |
| hub_sort_test.test | RUN | 0.360774 | 1.711262 | 1.535889 | 0.537045 | 0.527245 | 0.507804 |
| hub_pocxx_test.test | RUN | 0.376576 | 2.045663 | 1.183868 | 0.001678 | 0.001833 | 0.001627 |
| hub_new_extended_alignment_test.test | RUN | 0.198669 | 0.620827 | 0.638600 | 0.001746 | 0.001809 | 0.001652 |
| hub_exception_safety_test.test | RUN | 0.805746 | 4.760104 | 3.303181 | 0.089205 | 0.089785 | 0.093026 |
| hub_empty_sort_test.test | RUN | 0.223637 | 0.576105 | 0.754760 | 0.001835 | 0.001831 | 0.001635 |
| hub_api_test.test | RUN | 2.464726 | 19.784654 | 10.089035 | 0.003874 | 0.003641 | 0.003473 |
| global_resource_test.test | RUN | 0.136950 | 0.401461 | 0.414171 | 0.001781 | 0.001932 | 0.001692 |
| flat_tree_test.test | RUN | 4.354509 | 29.411118 | 19.550844 | 0.001670 | 0.001778 | 0.001530 |
| flat_set_test.test | RUN | 5.378304 | 37.187097 | 25.815254 | 0.008125 | 0.007587 | 0.008387 |
| flat_set_adaptor_test.test | RUN | 4.128373 | 33.002933 | 19.816204 | 0.008263 | 0.007681 | 0.008252 |
| flat_map_test.test | RUN | 8.516844 | 55.346990 | 41.728591 | 0.009146 | 0.009063 | 0.008462 |
| flat_map_adaptor_test.test | RUN | 5.683335 | 40.083765 | 29.661690 | 0.008518 | 0.008198 | 0.007953 |
| explicit_inst_vector_test.test | RUN | 0.876108 | 5.567280 | 4.421458 | 0.001765 | 0.001732 | 0.001621 |
| explicit_inst_string_test.test | RUN | 1.191990 | 9.560193 | 5.807187 | 0.001558 | 0.001727 | 0.001630 |
| explicit_inst_static_vector_test.test | RUN | 0.117747 | 0.363222 | 0.440635 | 0.001639 | 0.001740 | 0.001600 |
| explicit_inst_stable_vector_test.test | RUN | 0.716309 | 3.453800 | 2.787063 | 0.001613 | 0.001804 | 0.001531 |
| explicit_inst_small_vector_test.test | RUN | 0.598768 | 3.017807 | 2.630511 | 0.001726 | 0.001820 | 0.001601 |
| explicit_inst_slist_test.test | RUN | 0.471213 | 2.799704 | 2.038850 | 0.001667 | 0.001730 | 0.001546 |
| explicit_inst_set_test.test | RUN | 0.629314 | 3.314575 | 2.392770 | 0.001681 | 0.001786 | 0.001608 |
| explicit_inst_map_test.test | RUN | 0.689038 | 3.476181 | 2.613707 | 0.001710 | 0.001786 | 0.001579 |
| explicit_inst_list_test.test | RUN | 0.159186 | 0.784569 | 0.668009 | 0.001612 | 0.001730 | 0.001361 |
| explicit_inst_flat_set_test.test | RUN | 3.633671 | 24.652600 | 15.350185 | 0.001682 | 0.001736 | 0.001677 |
| explicit_inst_flat_map_test.test | RUN | 4.083522 | 25.718046 | 17.062012 | 0.001730 | 0.001884 | 0.001472 |
| explicit_inst_devector_test.test | RUN | 0.521211 | 3.146719 | 2.095234 | 0.001710 | 0.001776 | 0.001622 |
| explicit_inst_deque_test.test | RUN | 0.518460 | 3.448317 | 2.255228 | 0.001764 | 0.001806 | 0.001650 |
| devector_test.test | RUN | 7.468038 | 41.486565 | 27.499631 | 0.003642 | 0.004270 | 0.004525 |
| devector_options_test.test | RUN | 0.328124 | 1.825169 | 1.228000 | 0.002108 | 0.002052 | 0.002000 |
| deque_test.test | RUN | 4.463306 | 21.256344 | 19.942360 | 0.412011 | 0.361218 | 0.422851 |
| deque_options_test.test | RUN | 0.256675 | 0.694754 | 0.939826 | 0.001874 | 0.001878 | 0.001784 |
| copy_move_algo_test.test | RUN | 0.241013 | 0.830359 | 0.892060 | 0.001911 | 0.002008 | 0.001792 |
| common_iterator_test.test | RUN | 0.018928 | 0.047436 | 0.050522 | 0.000659 | 0.000791 | 0.001591 |
| boost_iterator_comp_test.test | RUN | 0.338550 | 1.008631 | 1.214666 | 0.001619 | 0.001503 | 0.001684 |
| allocator_traits_test.test | RUN | 0.202185 | 0.468391 | 0.530436 | 0.001431 | 0.001612 | 0.001749 |
| alloc_full_test.test | RUN | 0.215288 | 0.894545 | 0.844331 | 0.004549 | 0.004698 | 0.004666 |
| alloc_basic_test.test | RUN | 0.182146 | 0.665270 | 0.641753 | 0.001716 | 0.001928 | 0.001782 |
| adaptive_pool_test.test | RUN | 2.569268 | 13.642302 | 11.332913 | 0.010143 | 0.009921 | 0.014254 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.937× | 0.929×, 0.946× | 0.997× |
| clang | 0.970× | 0.980×, 0.960× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.010174s | 0.009833s | 0.010264s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001028s | 0.001021s | 0.001054s | byte equality observed |
| alloc_full_test.test | 7 | 0.002980s | 0.002997s | 0.003040s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000952s | 0.000937s | 0.000953s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000988s | 0.000996s | 0.000965s | byte equality observed |
| common_iterator_test.test | 10 | 0.000472s | 0.000475s | 0.000966s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001189s | 0.001080s | 0.001106s | byte equality observed |
| deque_options_test.test | 10 | 0.001027s | 0.001029s | 0.001051s | byte equality observed |
| deque_test.test | 1 | 0.434501s | 0.394846s | 0.458317s | byte equality observed |
| devector_options_test.test | 10 | 0.001107s | 0.001062s | 0.001069s | byte equality observed |
| devector_test.test | 4 | 0.003205s | 0.003094s | 0.004250s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000909s | 0.000916s | 0.000917s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000905s | 0.000909s | 0.000909s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000909s | 0.000939s | 0.000917s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000905s | 0.000929s | 0.000916s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000905s | 0.000921s | 0.000903s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000918s | 0.000939s | 0.000910s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000921s | 0.000930s | 0.000908s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000917s | 0.000922s | 0.000910s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000919s | 0.000937s | 0.000907s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000935s | 0.000930s | 0.000909s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000910s | 0.000908s | 0.000907s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000938s | 0.000917s | 0.000915s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000922s | 0.000912s | 0.000934s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005783s | 0.005576s | 0.005723s | byte equality observed |
| flat_map_test.test | 4 | 0.006180s | 0.005977s | 0.005917s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005855s | 0.005330s | 0.005878s | byte equality observed |
| flat_set_test.test | 4 | 0.005774s | 0.005138s | 0.005772s | byte equality observed |
| flat_tree_test.test | 10 | 0.000937s | 0.000933s | 0.000950s | byte equality observed |
| global_resource_test.test | 10 | 0.000956s | 0.000956s | 0.000956s | byte equality observed |
| hub_api_test.test | 8 | 0.002427s | 0.002178s | 0.002146s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000943s | 0.000926s | 0.000937s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.067393s | 0.063019s | 0.062341s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001017s | 0.001023s | 0.000989s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001004s | 0.000989s | 0.000974s | byte equality observed |
| hub_sort_test.test | 1 | 0.434426s | 0.435367s | 0.423612s | byte equality observed |
| hub_stability_test.test | 10 | 0.001167s | 0.001177s | 0.001159s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000936s | 0.000924s | 0.000917s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000965s | 0.000967s | 0.000943s | byte equality observed |
| is_constructible_test.test | 10 | 0.000450s | 0.000451s | 0.000901s | byte equality observed |
| list_test.test | 2 | 0.017021s | 0.017357s | 0.017484s | byte equality observed |
| map_test.test | 3 | 0.007705s | 0.007756s | 0.007653s | byte equality observed |
| memory_resource_test.test | 10 | 0.000949s | 0.000944s | 0.000944s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000964s | 0.000963s | 0.000954s | byte equality observed |
| nest_api_test.test | 10 | 0.001577s | 0.001571s | 0.001597s | byte equality observed |
| nest_test.test | 10 | 0.000969s | 0.000977s | 0.000971s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001393s | 0.001418s | 0.001416s | byte equality observed |
| node_allocator_test.test | 3 | 0.007038s | 0.006959s | 0.007141s | byte equality observed |
| node_handle_test.test | 10 | 0.000957s | 0.000960s | 0.000959s | byte equality observed |
| null_iterators_test.test | 10 | 0.000945s | 0.000921s | 0.000934s | byte equality observed |
| pair_test.test | 10 | 0.000951s | 0.000933s | 0.000932s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000925s | 0.000921s | 0.000926s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000934s | 0.000920s | 0.000915s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000924s | 0.000919s | 0.000923s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000938s | 0.000920s | 0.000903s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000937s | 0.000924s | 0.000919s | byte equality observed |
| pmr_list_test.test | 10 | 0.000933s | 0.000918s | 0.000917s | byte equality observed |
| pmr_map_test.test | 10 | 0.000938s | 0.000928s | 0.000916s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000944s | 0.000928s | 0.000924s | byte equality observed |
| pmr_set_test.test | 10 | 0.000931s | 0.000929s | 0.000913s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000928s | 0.000933s | 0.000932s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000942s | 0.000936s | 0.000922s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000947s | 0.000944s | 0.000966s | byte equality observed |
| pmr_string_test.test | 10 | 0.000460s | 0.000457s | 0.000949s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000465s | 0.000453s | 0.000945s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000982s | 0.001016s | 0.000990s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001001s | 0.000996s | 0.001017s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000991s | 0.000967s | 0.000974s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000981s | 0.000996s | 0.000997s | byte equality observed |
| segtor_options_test.test | 10 | 0.001001s | 0.001006s | 0.000994s | byte equality observed |
| segtor_test.test | 1 | 0.428118s | 0.373356s | 0.371819s | byte equality observed |
| set_test.test | 2 | 0.010766s | 0.009628s | 0.010981s | byte equality observed |
| slist_test.test | 2 | 0.016914s | 0.017018s | 0.017159s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001058s | 0.001034s | 0.001016s | byte equality observed |
| small_vector_test.test | 6 | 0.002099s | 0.001908s | 0.003540s | byte equality observed |
| stable_vector_test.test | 1 | 0.025216s | 0.025437s | 0.026446s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001012s | 0.001003s | 0.001024s | byte equality observed |
| static_vector_test.test | 10 | 0.001261s | 0.001227s | 0.001272s | byte equality observed |
| string_options_test.test | 10 | 0.000993s | 0.000993s | 0.000981s | byte equality observed |
| string_test.test | 2 | 0.010907s | 0.011724s | 0.011410s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000949s | 0.000955s | 0.000968s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000995s | 0.000997s | 0.000987s | byte equality observed |
| throw_exception_test.test | 10 | 0.000935s | 0.000935s | 0.000937s | byte equality observed |
| tree_test.test | 10 | 0.000936s | 0.000924s | 0.000963s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000993s | 0.001002s | 0.000996s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000930s | 0.000931s | 0.000924s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000452s | 0.000452s | 0.000929s | byte equality observed |
| vector_options_test.test | 10 | 0.001084s | 0.001086s | 0.001098s | byte equality observed |
| vector_test.test | 4 | 0.003469s | 0.003426s | 0.005021s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
