# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.534018 | 31.476449 | 27.620624 | 0.005934 | 0.005238 | 0.007483 |
| vector_options_test.test | RUN | 0.337586 | 1.464622 | 1.258255 | 0.001835 | 0.001893 | 0.001949 |
| uses_allocator_test.test | RUN | 0.061563 | 0.125412 | 0.162318 | 0.000618 | 0.000786 | 0.001704 |
| uses_allocator_construction_test.test | RUN | 0.184744 | 0.458664 | 0.522986 | 0.001639 | 0.001706 | 0.001850 |
| unsynchronized_pool_resource_test.test | RUN | 0.230683 | 1.320858 | 0.707065 | 0.001475 | 0.001781 | 0.001836 |
| tree_test.test | RUN | 0.924397 | 4.806736 | 3.899999 | 0.001566 | 0.001837 | 0.001618 |
| throw_exception_test.test | RUN | 0.138192 | 0.284725 | 0.401716 | 0.001594 | 0.001485 | 0.001464 |
| synchronized_pool_resource_test.test | RUN | 0.234490 | 1.319601 | 0.747235 | 0.001577 | 0.001955 | 0.001649 |
| string_view_compat_test.test | RUN | 0.402797 | 2.630579 | 1.453388 | 0.001650 | 0.001960 | 0.001852 |
| string_test.test | RUN | 1.785964 | 10.136512 | 7.322279 | 0.015267 | 0.015309 | 0.015353 |
| string_options_test.test | RUN | 0.307079 | 2.093607 | 1.205654 | 0.001831 | 0.001788 | 0.001502 |
| static_vector_test.test | RUN | 1.624693 | 8.437172 | 7.448235 | 0.002327 | 0.002380 | 0.002265 |
| static_vector_options_test.test | RUN | 0.224063 | 0.539934 | 0.715599 | 0.001859 | 0.001936 | 0.001912 |
| stable_vector_test.test | RUN | 3.816360 | 17.179785 | 13.996276 | 0.031085 | 0.031837 | 0.031617 |
| small_vector_test.test | RUN | 2.662033 | 11.971972 | 10.071245 | 0.003954 | 0.003190 | 0.005496 |
| small_vector_options_test.test | RUN | 0.377995 | 1.480370 | 1.398426 | 0.002016 | 0.001944 | 0.001722 |
| slist_test.test | RUN | 2.233639 | 10.646126 | 9.100696 | 0.024400 | 0.025167 | 0.024504 |
| set_test.test | RUN | 3.336957 | 20.330375 | 16.867810 | 0.015271 | 0.013736 | 0.015056 |
| segtor_test.test | RUN | 4.717262 | 21.918957 | 18.449063 | 0.780652 | 0.642834 | 0.648750 |
| segtor_options_test.test | RUN | 0.250054 | 0.666009 | 0.825127 | 0.001868 | 0.001754 | 0.001827 |
| scoped_allocator_usage_test.test | RUN | 0.831029 | 3.273596 | 3.154119 | 0.001577 | 0.001759 | 0.001642 |
| scoped_allocator_adaptor_test.test | RUN | 0.420990 | 0.968145 | 1.463183 | 0.001741 | 0.001697 | 0.001629 |
| resource_adaptor_test.test | RUN | 0.203336 | 0.569156 | 0.633873 | 0.001532 | 0.001726 | 0.001682 |
| polymorphic_allocator_test.test | RUN | 0.171330 | 0.467054 | 0.518415 | 0.001638 | 0.001352 | 0.001831 |
| pmr_vector_test.test | RUN | 0.096434 | 0.173114 | 0.296777 | 0.000714 | 0.000817 | 0.001504 |
| pmr_string_test.test | RUN | 0.187579 | 0.360365 | 0.527750 | 0.000754 | 0.000836 | 0.001658 |
| pmr_stable_vector_test.test | RUN | 0.202404 | 0.582463 | 0.721324 | 0.001714 | 0.001659 | 0.001736 |
| pmr_small_vector_test.test | RUN | 0.112783 | 0.253782 | 0.326331 | 0.001556 | 0.001628 | 0.001723 |
| pmr_slist_test.test | RUN | 0.159022 | 0.748622 | 0.710281 | 0.001728 | 0.001816 | 0.001644 |
| pmr_set_test.test | RUN | 0.176415 | 0.418186 | 0.570788 | 0.001502 | 0.001739 | 0.001633 |
| pmr_nest_test.test | RUN | 0.137115 | 0.272144 | 0.407528 | 0.001765 | 0.001738 | 0.001686 |
| pmr_map_test.test | RUN | 0.182469 | 0.405306 | 0.565630 | 0.001510 | 0.001620 | 0.001406 |
| pmr_list_test.test | RUN | 0.122165 | 0.255323 | 0.394274 | 0.001602 | 0.001633 | 0.001702 |
| pmr_hub_test.test | RUN | 0.176447 | 0.351257 | 0.480823 | 0.001492 | 0.001532 | 0.001555 |
| pmr_flat_set_test.test | RUN | 0.130946 | 0.281486 | 0.430403 | 0.001717 | 0.001594 | 0.001621 |
| pmr_flat_map_test.test | RUN | 0.159633 | 0.324378 | 0.437719 | 0.001523 | 0.001667 | 0.001584 |
| pmr_devector_test.test | RUN | 0.106089 | 0.276820 | 0.342111 | 0.001612 | 0.001477 | 0.001603 |
| pmr_deque_test.test | RUN | 0.106202 | 0.235633 | 0.309588 | 0.001510 | 0.001433 | 0.001620 |
| pair_test.test | RUN | 0.272553 | 0.558300 | 0.785497 | 0.001731 | 0.001787 | 0.001751 |
| null_iterators_test.test | RUN | 0.411249 | 1.092959 | 1.213507 | 0.001676 | 0.001787 | 0.001476 |
| node_handle_test.test | RUN | 0.184381 | 1.331062 | 0.533436 | 0.001727 | 0.001904 | 0.001698 |
| node_allocator_test.test | RUN | 2.628981 | 13.518254 | 11.448423 | 0.010590 | 0.010007 | 0.010507 |
| new_delete_resource_test.test | RUN | 0.217879 | 0.836562 | 0.710460 | 0.002490 | 0.002222 | 0.002361 |
| nest_test.test | RUN | 0.545577 | 3.720071 | 2.392462 | 0.001726 | 0.001785 | 0.001591 |
| nest_api_test.test | RUN | 0.952083 | 7.013154 | 4.927356 | 0.002715 | 0.002519 | 0.002521 |
| monotonic_buffer_resource_test.test | RUN | 0.228778 | 1.447523 | 0.590262 | 0.001615 | 0.001773 | 0.001778 |
| memory_resource_test.test | RUN | 0.140193 | 0.396626 | 0.401147 | 0.001740 | 0.001570 | 0.001691 |
| map_test.test | RUN | 4.705755 | 22.705242 | 24.365350 | 0.011410 | 0.010996 | 0.010787 |
| list_test.test | RUN | 2.445218 | 11.575039 | 9.945331 | 0.028511 | 0.025737 | 0.026094 |
| is_constructible_test.test | RUN | 0.091069 | 0.154259 | 0.260481 | 0.000812 | 0.000758 | 0.001635 |
| insert_vs_emplace_test.test | RUN | 0.273177 | 0.946969 | 1.347398 | 0.001804 | 0.001868 | 0.001838 |
| hub_uses_allocator_test.test | RUN | 0.297029 | 0.809592 | 0.896164 | 0.001733 | 0.001828 | 0.001678 |
| hub_stability_test.test | RUN | 0.586712 | 3.683309 | 3.326777 | 0.001820 | 0.002135 | 0.002046 |
| hub_sort_test.test | RUN | 0.362253 | 1.681675 | 1.600682 | 0.553486 | 0.525918 | 0.505807 |
| hub_pocxx_test.test | RUN | 0.367430 | 1.985619 | 1.191627 | 0.001704 | 0.001844 | 0.001810 |
| hub_new_extended_alignment_test.test | RUN | 0.204523 | 0.604315 | 0.647283 | 0.001690 | 0.001763 | 0.001630 |
| hub_exception_safety_test.test | RUN | 0.808422 | 4.647985 | 3.407583 | 0.093664 | 0.087786 | 0.095294 |
| hub_empty_sort_test.test | RUN | 0.221987 | 0.557420 | 0.749471 | 0.001600 | 0.001814 | 0.001716 |
| hub_api_test.test | RUN | 2.468261 | 18.538573 | 10.900456 | 0.003954 | 0.003519 | 0.003418 |
| global_resource_test.test | RUN | 0.132750 | 0.362184 | 0.392761 | 0.001742 | 0.001809 | 0.001830 |
| flat_tree_test.test | RUN | 4.346875 | 28.659928 | 19.593113 | 0.001780 | 0.001763 | 0.001636 |
| flat_set_test.test | RUN | 5.360604 | 35.911266 | 26.007791 | 0.008125 | 0.007294 | 0.008322 |
| flat_set_adaptor_test.test | RUN | 4.142202 | 32.112298 | 20.685413 | 0.008064 | 0.007725 | 0.008385 |
| flat_map_test.test | RUN | 8.599013 | 53.643964 | 43.352160 | 0.008871 | 0.008725 | 0.008248 |
| flat_map_adaptor_test.test | RUN | 5.771961 | 39.280181 | 30.642448 | 0.008622 | 0.008178 | 0.008038 |
| explicit_inst_vector_test.test | RUN | 0.891324 | 5.289188 | 4.557577 | 0.001747 | 0.001802 | 0.001748 |
| explicit_inst_string_test.test | RUN | 1.212926 | 9.500765 | 5.988925 | 0.001708 | 0.001732 | 0.001703 |
| explicit_inst_static_vector_test.test | RUN | 0.123492 | 0.361611 | 0.456827 | 0.001622 | 0.001791 | 0.001725 |
| explicit_inst_stable_vector_test.test | RUN | 0.734038 | 3.477544 | 2.861573 | 0.001516 | 0.001756 | 0.001785 |
| explicit_inst_small_vector_test.test | RUN | 0.627043 | 3.109916 | 2.718621 | 0.001585 | 0.001682 | 0.001698 |
| explicit_inst_slist_test.test | RUN | 0.481548 | 2.808903 | 2.105116 | 0.001729 | 0.001766 | 0.001885 |
| explicit_inst_set_test.test | RUN | 0.643263 | 3.278667 | 2.514936 | 0.001715 | 0.001754 | 0.001898 |
| explicit_inst_map_test.test | RUN | 0.714650 | 3.418948 | 2.775796 | 0.001794 | 0.001827 | 0.001763 |
| explicit_inst_list_test.test | RUN | 0.171675 | 0.783912 | 0.693935 | 0.001749 | 0.001765 | 0.001880 |
| explicit_inst_flat_set_test.test | RUN | 3.696858 | 24.032832 | 15.877166 | 0.001762 | 0.001816 | 0.001802 |
| explicit_inst_flat_map_test.test | RUN | 4.079593 | 25.185684 | 17.712157 | 0.001719 | 0.001778 | 0.001630 |
| explicit_inst_devector_test.test | RUN | 0.494373 | 3.097502 | 2.201444 | 0.001711 | 0.001714 | 0.001652 |
| explicit_inst_deque_test.test | RUN | 0.514038 | 3.288856 | 2.361471 | 0.001727 | 0.001814 | 0.001573 |
| devector_test.test | RUN | 7.473513 | 37.430638 | 31.618103 | 0.003864 | 0.003610 | 0.004762 |
| devector_options_test.test | RUN | 0.333275 | 1.864824 | 1.380691 | 0.002138 | 0.002078 | 0.001934 |
| deque_test.test | RUN | 5.004501 | 25.054661 | 19.645658 | 0.408535 | 0.360378 | 0.427288 |
| deque_options_test.test | RUN | 0.263430 | 0.712310 | 0.909935 | 0.001877 | 0.001869 | 0.001816 |
| copy_move_algo_test.test | RUN | 0.247617 | 0.796738 | 0.849734 | 0.001900 | 0.002002 | 0.001613 |
| common_iterator_test.test | RUN | 0.025061 | 0.047854 | 0.048841 | 0.000612 | 0.000784 | 0.001749 |
| boost_iterator_comp_test.test | RUN | 0.346431 | 1.013398 | 1.258808 | 0.001735 | 0.001738 | 0.001750 |
| allocator_traits_test.test | RUN | 0.208170 | 0.453467 | 0.636003 | 0.001742 | 0.001802 | 0.001844 |
| alloc_full_test.test | RUN | 0.222527 | 0.870737 | 0.854485 | 0.004893 | 0.004845 | 0.005015 |
| alloc_basic_test.test | RUN | 0.189342 | 0.653924 | 0.658042 | 0.001909 | 0.001904 | 0.001851 |
| adaptive_pool_test.test | RUN | 1.924110 | 14.194380 | 7.861414 | 0.014840 | 0.013422 | 0.010534 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.928× | 0.922×, 0.933× | 0.996× |
| clang | 0.961× | 0.960×, 0.962× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.010306s | 0.009631s | 0.010403s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001043s | 0.001050s | 0.001060s | byte equality observed |
| alloc_full_test.test | 7 | 0.003001s | 0.003056s | 0.003081s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000956s | 0.000982s | 0.000950s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000996s | 0.000993s | 0.000980s | byte equality observed |
| common_iterator_test.test | 10 | 0.000479s | 0.000473s | 0.000981s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001215s | 0.001085s | 0.001132s | byte equality observed |
| deque_options_test.test | 10 | 0.001046s | 0.001023s | 0.001032s | byte equality observed |
| deque_test.test | 1 | 0.425973s | 0.395751s | 0.453488s | byte equality observed |
| devector_options_test.test | 10 | 0.001144s | 0.001080s | 0.001070s | byte equality observed |
| devector_test.test | 5 | 0.003305s | 0.003166s | 0.004299s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000955s | 0.000937s | 0.000938s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000925s | 0.000932s | 0.000923s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000927s | 0.000932s | 0.000929s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000930s | 0.000945s | 0.000949s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000926s | 0.000936s | 0.000925s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000934s | 0.000932s | 0.000944s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000942s | 0.000947s | 0.000929s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000929s | 0.000944s | 0.000937s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000943s | 0.000950s | 0.000928s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000935s | 0.000960s | 0.000935s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000922s | 0.000937s | 0.000920s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000935s | 0.000944s | 0.000942s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000943s | 0.000935s | 0.000941s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005925s | 0.005683s | 0.005756s | byte equality observed |
| flat_map_test.test | 4 | 0.006338s | 0.006154s | 0.005996s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005973s | 0.005552s | 0.006029s | byte equality observed |
| flat_set_test.test | 4 | 0.005929s | 0.005350s | 0.005998s | byte equality observed |
| flat_tree_test.test | 10 | 0.000979s | 0.001004s | 0.000956s | byte equality observed |
| global_resource_test.test | 10 | 0.000972s | 0.001003s | 0.000980s | byte equality observed |
| hub_api_test.test | 8 | 0.002439s | 0.002241s | 0.002163s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000950s | 0.000969s | 0.000970s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.073167s | 0.067309s | 0.067448s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000985s | 0.001048s | 0.001028s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000997s | 0.000977s | 0.000978s | byte equality observed |
| hub_sort_test.test | 1 | 0.439283s | 0.435653s | 0.425152s | byte equality observed |
| hub_stability_test.test | 10 | 0.001191s | 0.001205s | 0.001157s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000931s | 0.000949s | 0.000928s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000957s | 0.000961s | 0.000955s | byte equality observed |
| is_constructible_test.test | 10 | 0.000452s | 0.000446s | 0.000908s | byte equality observed |
| list_test.test | 2 | 0.017289s | 0.017656s | 0.017717s | byte equality observed |
| map_test.test | 3 | 0.007927s | 0.007891s | 0.007850s | byte equality observed |
| memory_resource_test.test | 10 | 0.000979s | 0.000997s | 0.001000s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000970s | 0.000958s | 0.000961s | byte equality observed |
| nest_api_test.test | 10 | 0.001573s | 0.001602s | 0.001623s | byte equality observed |
| nest_test.test | 10 | 0.000975s | 0.000999s | 0.001012s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001420s | 0.001441s | 0.001436s | byte equality observed |
| node_allocator_test.test | 3 | 0.007151s | 0.007171s | 0.007267s | byte equality observed |
| node_handle_test.test | 10 | 0.000980s | 0.001013s | 0.000960s | byte equality observed |
| null_iterators_test.test | 10 | 0.000954s | 0.000974s | 0.000955s | byte equality observed |
| pair_test.test | 10 | 0.000966s | 0.000953s | 0.000939s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000927s | 0.000965s | 0.000941s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000936s | 0.000960s | 0.000926s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000943s | 0.000944s | 0.000934s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000940s | 0.000959s | 0.000933s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000948s | 0.000986s | 0.000959s | byte equality observed |
| pmr_list_test.test | 10 | 0.000933s | 0.000957s | 0.000931s | byte equality observed |
| pmr_map_test.test | 10 | 0.000937s | 0.001004s | 0.000946s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000943s | 0.000954s | 0.000956s | byte equality observed |
| pmr_set_test.test | 10 | 0.000938s | 0.000954s | 0.000972s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000936s | 0.000955s | 0.000939s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000933s | 0.000954s | 0.000958s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000954s | 0.000962s | 0.000966s | byte equality observed |
| pmr_string_test.test | 10 | 0.000477s | 0.000473s | 0.000980s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000482s | 0.000476s | 0.000994s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000998s | 0.001019s | 0.000997s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001001s | 0.000995s | 0.000979s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000984s | 0.000974s | 0.000998s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001005s | 0.000993s | 0.000984s | byte equality observed |
| segtor_options_test.test | 10 | 0.001019s | 0.001003s | 0.001022s | byte equality observed |
| segtor_test.test | 1 | 0.446053s | 0.380192s | 0.370038s | byte equality observed |
| set_test.test | 2 | 0.010809s | 0.009637s | 0.011111s | byte equality observed |
| slist_test.test | 2 | 0.017043s | 0.017143s | 0.017104s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001116s | 0.001081s | 0.001069s | byte equality observed |
| small_vector_test.test | 6 | 0.002132s | 0.001927s | 0.003648s | byte equality observed |
| stable_vector_test.test | 1 | 0.025292s | 0.025461s | 0.026511s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001068s | 0.001066s | 0.001090s | byte equality observed |
| static_vector_test.test | 10 | 0.001284s | 0.001232s | 0.001289s | byte equality observed |
| string_options_test.test | 10 | 0.001007s | 0.000995s | 0.000997s | byte equality observed |
| string_test.test | 2 | 0.010946s | 0.011936s | 0.011472s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000989s | 0.000985s | 0.000988s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001004s | 0.001028s | 0.001053s | byte equality observed |
| throw_exception_test.test | 10 | 0.000934s | 0.000973s | 0.000968s | byte equality observed |
| tree_test.test | 10 | 0.000930s | 0.000935s | 0.000930s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001001s | 0.001003s | 0.001034s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000941s | 0.000942s | 0.000944s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000445s | 0.000449s | 0.000933s | byte equality observed |
| vector_options_test.test | 10 | 0.001106s | 0.001130s | 0.001097s | byte equality observed |
| vector_test.test | 4 | 0.003495s | 0.003483s | 0.004972s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
