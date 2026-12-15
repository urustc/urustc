# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.750536 | 31.032173 | 26.960234 | 0.006036 | 0.005661 | 0.007480 |
| vector_options_test.test | RUN | 0.304348 | 1.438690 | 1.167143 | 0.002056 | 0.002032 | 0.002038 |
| uses_allocator_test.test | RUN | 0.059723 | 0.126035 | 0.166133 | 0.000677 | 0.000744 | 0.001728 |
| uses_allocator_construction_test.test | RUN | 0.174433 | 0.453422 | 0.572798 | 0.001640 | 0.001736 | 0.001768 |
| unsynchronized_pool_resource_test.test | RUN | 0.221573 | 1.308941 | 0.754276 | 0.001606 | 0.001802 | 0.001933 |
| tree_test.test | RUN | 0.891995 | 4.712970 | 3.885490 | 0.001675 | 0.001741 | 0.001749 |
| throw_exception_test.test | RUN | 0.132418 | 0.282627 | 0.395530 | 0.001341 | 0.001629 | 0.001691 |
| synchronized_pool_resource_test.test | RUN | 0.225461 | 1.298735 | 0.744679 | 0.001464 | 0.001836 | 0.001856 |
| string_view_compat_test.test | RUN | 0.367164 | 2.611889 | 1.396937 | 0.001695 | 0.001773 | 0.001887 |
| string_test.test | RUN | 1.464382 | 9.956331 | 7.187192 | 0.015574 | 0.015083 | 0.015496 |
| string_options_test.test | RUN | 0.289036 | 2.064326 | 1.215777 | 0.001812 | 0.001910 | 0.001773 |
| static_vector_test.test | RUN | 1.489103 | 8.271547 | 7.363115 | 0.002286 | 0.002089 | 0.002245 |
| static_vector_options_test.test | RUN | 0.213562 | 0.548471 | 0.699572 | 0.001805 | 0.001959 | 0.001930 |
| stable_vector_test.test | RUN | 3.275266 | 16.976413 | 14.301535 | 0.031523 | 0.031628 | 0.032663 |
| small_vector_test.test | RUN | 2.216164 | 11.916839 | 10.064435 | 0.003656 | 0.003219 | 0.005512 |
| small_vector_options_test.test | RUN | 0.350314 | 1.437635 | 1.380220 | 0.001891 | 0.001822 | 0.001825 |
| slist_test.test | RUN | 2.022189 | 10.660062 | 9.082852 | 0.025377 | 0.024992 | 0.025076 |
| set_test.test | RUN | 3.161583 | 20.146369 | 16.277476 | 0.015303 | 0.013965 | 0.015111 |
| segtor_test.test | RUN | 3.854137 | 21.786770 | 18.362385 | 0.608016 | 0.659998 | 0.662879 |
| segtor_options_test.test | RUN | 0.251837 | 0.637755 | 0.860655 | 0.001589 | 0.001942 | 0.001630 |
| scoped_allocator_usage_test.test | RUN | 0.786801 | 3.319203 | 3.163261 | 0.001667 | 0.001689 | 0.001698 |
| scoped_allocator_adaptor_test.test | RUN | 0.375083 | 0.973052 | 1.463261 | 0.001744 | 0.001700 | 0.001731 |
| resource_adaptor_test.test | RUN | 0.197460 | 0.561823 | 0.608973 | 0.001316 | 0.001351 | 0.001736 |
| polymorphic_allocator_test.test | RUN | 0.166591 | 0.462199 | 0.504749 | 0.001645 | 0.001694 | 0.001628 |
| pmr_vector_test.test | RUN | 0.094099 | 0.170690 | 0.294790 | 0.000583 | 0.000753 | 0.001717 |
| pmr_string_test.test | RUN | 0.189033 | 0.359646 | 0.505678 | 0.000702 | 0.000743 | 0.001580 |
| pmr_stable_vector_test.test | RUN | 0.198656 | 0.567260 | 0.729991 | 0.001744 | 0.001615 | 0.001729 |
| pmr_small_vector_test.test | RUN | 0.110818 | 0.246547 | 0.329436 | 0.001780 | 0.001518 | 0.001734 |
| pmr_slist_test.test | RUN | 0.153771 | 0.749537 | 0.671853 | 0.001643 | 0.001749 | 0.001460 |
| pmr_set_test.test | RUN | 0.176153 | 0.410671 | 0.569100 | 0.001508 | 0.001789 | 0.001569 |
| pmr_nest_test.test | RUN | 0.133078 | 0.269419 | 0.359874 | 0.001436 | 0.001780 | 0.001734 |
| pmr_map_test.test | RUN | 0.183719 | 0.405811 | 0.496276 | 0.001591 | 0.001672 | 0.001738 |
| pmr_list_test.test | RUN | 0.121985 | 0.255670 | 0.393356 | 0.001653 | 0.001591 | 0.001795 |
| pmr_hub_test.test | RUN | 0.172308 | 0.351403 | 0.487859 | 0.001654 | 0.001562 | 0.001761 |
| pmr_flat_set_test.test | RUN | 0.131713 | 0.280350 | 0.380465 | 0.001574 | 0.001456 | 0.001788 |
| pmr_flat_map_test.test | RUN | 0.161318 | 0.318364 | 0.500164 | 0.001457 | 0.001395 | 0.001544 |
| pmr_devector_test.test | RUN | 0.103620 | 0.277292 | 0.322352 | 0.001454 | 0.001680 | 0.001424 |
| pmr_deque_test.test | RUN | 0.105399 | 0.231285 | 0.335888 | 0.001564 | 0.001897 | 0.001782 |
| pair_test.test | RUN | 0.246833 | 0.558675 | 0.711763 | 0.001691 | 0.001780 | 0.001568 |
| null_iterators_test.test | RUN | 0.387607 | 1.057115 | 1.303721 | 0.001341 | 0.001695 | 0.001763 |
| node_handle_test.test | RUN | 0.163788 | 1.314525 | 0.509360 | 0.001372 | 0.001776 | 0.001742 |
| node_allocator_test.test | RUN | 2.405459 | 13.093836 | 11.250976 | 0.010390 | 0.009396 | 0.010563 |
| new_delete_resource_test.test | RUN | 0.221601 | 0.812263 | 0.709797 | 0.002487 | 0.002517 | 0.002444 |
| nest_test.test | RUN | 0.524872 | 3.687304 | 2.548674 | 0.001786 | 0.001780 | 0.001429 |
| nest_api_test.test | RUN | 0.877545 | 6.957393 | 4.816921 | 0.002582 | 0.002578 | 0.002514 |
| monotonic_buffer_resource_test.test | RUN | 0.224846 | 1.420975 | 0.757743 | 0.001512 | 0.001771 | 0.001789 |
| memory_resource_test.test | RUN | 0.135614 | 0.415534 | 0.429516 | 0.001394 | 0.001753 | 0.001661 |
| map_test.test | RUN | 4.276217 | 22.662726 | 23.479280 | 0.010998 | 0.010230 | 0.009719 |
| list_test.test | RUN | 2.148342 | 11.591011 | 9.718214 | 0.023985 | 0.025650 | 0.025400 |
| is_constructible_test.test | RUN | 0.084694 | 0.153918 | 0.251586 | 0.000756 | 0.000688 | 0.001685 |
| insert_vs_emplace_test.test | RUN | 0.260317 | 0.938832 | 1.375616 | 0.001788 | 0.001700 | 0.001760 |
| hub_uses_allocator_test.test | RUN | 0.284083 | 0.829674 | 1.010450 | 0.001786 | 0.001779 | 0.001698 |
| hub_stability_test.test | RUN | 0.584673 | 3.642923 | 3.159295 | 0.002022 | 0.002108 | 0.001932 |
| hub_sort_test.test | RUN | 0.359336 | 1.696677 | 1.548627 | 0.522628 | 0.527090 | 0.507065 |
| hub_pocxx_test.test | RUN | 0.355390 | 1.931372 | 1.200157 | 0.001707 | 0.001789 | 0.001790 |
| hub_new_extended_alignment_test.test | RUN | 0.202641 | 0.622768 | 0.624636 | 0.001842 | 0.001649 | 0.001577 |
| hub_exception_safety_test.test | RUN | 0.659569 | 4.572997 | 3.311602 | 0.096530 | 0.090345 | 0.093462 |
| hub_empty_sort_test.test | RUN | 0.221776 | 0.571870 | 0.803039 | 0.001778 | 0.001731 | 0.001585 |
| hub_api_test.test | RUN | 2.121155 | 18.583528 | 10.101516 | 0.003953 | 0.003574 | 0.003546 |
| global_resource_test.test | RUN | 0.137128 | 0.389503 | 0.413678 | 0.001615 | 0.001812 | 0.001753 |
| flat_tree_test.test | RUN | 3.899672 | 28.608007 | 19.564293 | 0.001749 | 0.001682 | 0.001640 |
| flat_set_test.test | RUN | 4.846284 | 36.132553 | 25.618167 | 0.008172 | 0.006450 | 0.007866 |
| flat_set_adaptor_test.test | RUN | 3.597025 | 31.888201 | 20.035533 | 0.008470 | 0.007754 | 0.008331 |
| flat_map_test.test | RUN | 7.720763 | 53.866105 | 41.985197 | 0.009182 | 0.008874 | 0.008365 |
| flat_map_adaptor_test.test | RUN | 4.861034 | 39.301684 | 30.005550 | 0.008182 | 0.008178 | 0.008430 |
| explicit_inst_vector_test.test | RUN | 0.838174 | 5.302874 | 4.369469 | 0.001670 | 0.001672 | 0.001637 |
| explicit_inst_string_test.test | RUN | 1.119076 | 9.455357 | 5.819917 | 0.001927 | 0.001778 | 0.001707 |
| explicit_inst_static_vector_test.test | RUN | 0.116901 | 0.357108 | 0.442222 | 0.001623 | 0.001714 | 0.001648 |
| explicit_inst_stable_vector_test.test | RUN | 0.663356 | 3.352764 | 2.849642 | 0.001718 | 0.001834 | 0.001600 |
| explicit_inst_small_vector_test.test | RUN | 0.571903 | 3.077326 | 2.612529 | 0.001719 | 0.001753 | 0.001622 |
| explicit_inst_slist_test.test | RUN | 0.454911 | 2.748448 | 1.952623 | 0.001740 | 0.001716 | 0.001699 |
| explicit_inst_set_test.test | RUN | 0.616514 | 3.271702 | 2.455807 | 0.001616 | 0.001782 | 0.001710 |
| explicit_inst_map_test.test | RUN | 0.667180 | 3.426417 | 2.609772 | 0.001593 | 0.001727 | 0.001600 |
| explicit_inst_list_test.test | RUN | 0.156549 | 0.781079 | 0.669811 | 0.001449 | 0.001711 | 0.001566 |
| explicit_inst_flat_set_test.test | RUN | 3.176582 | 24.166926 | 15.188321 | 0.001824 | 0.001734 | 0.001718 |
| explicit_inst_flat_map_test.test | RUN | 3.448864 | 25.386401 | 16.811851 | 0.001750 | 0.001735 | 0.001686 |
| explicit_inst_devector_test.test | RUN | 0.468568 | 3.081379 | 2.180957 | 0.001632 | 0.001712 | 0.001698 |
| explicit_inst_deque_test.test | RUN | 0.490787 | 3.270765 | 2.273322 | 0.001752 | 0.001824 | 0.001677 |
| devector_test.test | RUN | 5.834377 | 40.448839 | 30.538625 | 0.004433 | 0.003469 | 0.004578 |
| devector_options_test.test | RUN | 0.314272 | 1.763655 | 1.216230 | 0.002062 | 0.002174 | 0.001896 |
| deque_test.test | RUN | 4.270115 | 20.809343 | 15.835486 | 0.593140 | 0.375798 | 0.453068 |
| deque_options_test.test | RUN | 0.248875 | 0.690571 | 0.944685 | 0.001742 | 0.001812 | 0.001869 |
| copy_move_algo_test.test | RUN | 0.230178 | 0.772475 | 0.893302 | 0.001858 | 0.001942 | 0.001849 |
| common_iterator_test.test | RUN | 0.018953 | 0.047008 | 0.050349 | 0.000704 | 0.000618 | 0.001775 |
| boost_iterator_comp_test.test | RUN | 0.335614 | 0.955786 | 1.272454 | 0.001658 | 0.001807 | 0.001508 |
| allocator_traits_test.test | RUN | 0.200755 | 0.453970 | 0.561622 | 0.001680 | 0.001661 | 0.001603 |
| alloc_full_test.test | RUN | 0.216749 | 0.906813 | 0.720526 | 0.004927 | 0.004866 | 0.004558 |
| alloc_basic_test.test | RUN | 0.183652 | 0.662167 | 0.615730 | 0.001781 | 0.001732 | 0.001782 |
| adaptive_pool_test.test | RUN | 2.327570 | 13.411232 | 11.360482 | 0.010031 | 0.009643 | 0.010325 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.980× | 0.964×, 0.995× | 0.996× |
| clang | 1.029× | 1.019×, 1.038× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.010471s | 0.009577s | 0.010683s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001049s | 0.001053s | 0.001032s | byte equality observed |
| alloc_full_test.test | 7 | 0.003008s | 0.002919s | 0.003058s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000955s | 0.000962s | 0.000972s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001004s | 0.000997s | 0.001002s | byte equality observed |
| common_iterator_test.test | 10 | 0.000470s | 0.000471s | 0.000974s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001198s | 0.001077s | 0.001176s | byte equality observed |
| deque_options_test.test | 10 | 0.001060s | 0.001005s | 0.001040s | byte equality observed |
| deque_test.test | 1 | 0.421548s | 0.394141s | 0.470541s | byte equality observed |
| devector_options_test.test | 10 | 0.001125s | 0.001072s | 0.001076s | byte equality observed |
| devector_test.test | 5 | 0.003170s | 0.003075s | 0.004249s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000917s | 0.000941s | 0.000905s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000918s | 0.000924s | 0.000905s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000919s | 0.000934s | 0.000901s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000908s | 0.000930s | 0.000909s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000899s | 0.000918s | 0.000903s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000934s | 0.000926s | 0.000906s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000919s | 0.000930s | 0.000902s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000922s | 0.000918s | 0.000921s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000911s | 0.000934s | 0.000913s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000933s | 0.000933s | 0.000906s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000908s | 0.000919s | 0.000899s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000935s | 0.000929s | 0.000910s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000933s | 0.000922s | 0.000906s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005811s | 0.005572s | 0.005697s | byte equality observed |
| flat_map_test.test | 4 | 0.006295s | 0.005955s | 0.005898s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005873s | 0.005350s | 0.005883s | byte equality observed |
| flat_set_test.test | 4 | 0.005818s | 0.005132s | 0.005771s | byte equality observed |
| flat_tree_test.test | 10 | 0.000941s | 0.000950s | 0.000913s | byte equality observed |
| global_resource_test.test | 10 | 0.000969s | 0.000963s | 0.000962s | byte equality observed |
| hub_api_test.test | 8 | 0.002641s | 0.002265s | 0.002141s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000954s | 0.000946s | 0.000947s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.069812s | 0.063099s | 0.064574s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001050s | 0.001036s | 0.000995s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000991s | 0.000996s | 0.000972s | byte equality observed |
| hub_sort_test.test | 1 | 0.433233s | 0.431914s | 0.423767s | byte equality observed |
| hub_stability_test.test | 10 | 0.001185s | 0.001191s | 0.001205s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000958s | 0.000965s | 0.000944s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000970s | 0.000972s | 0.000977s | byte equality observed |
| is_constructible_test.test | 10 | 0.000462s | 0.000451s | 0.000945s | byte equality observed |
| list_test.test | 2 | 0.017267s | 0.017273s | 0.017716s | byte equality observed |
| map_test.test | 3 | 0.007740s | 0.007670s | 0.007816s | byte equality observed |
| memory_resource_test.test | 10 | 0.000955s | 0.000956s | 0.000983s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000971s | 0.000970s | 0.000971s | byte equality observed |
| nest_api_test.test | 10 | 0.001577s | 0.001594s | 0.001609s | byte equality observed |
| nest_test.test | 10 | 0.000978s | 0.000988s | 0.000986s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001409s | 0.001395s | 0.001408s | byte equality observed |
| node_allocator_test.test | 3 | 0.007112s | 0.007036s | 0.007109s | byte equality observed |
| node_handle_test.test | 10 | 0.000957s | 0.000968s | 0.000964s | byte equality observed |
| null_iterators_test.test | 10 | 0.000950s | 0.000967s | 0.000948s | byte equality observed |
| pair_test.test | 10 | 0.000947s | 0.000935s | 0.000984s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000943s | 0.000940s | 0.000932s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000935s | 0.000940s | 0.000933s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000933s | 0.000931s | 0.000946s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000928s | 0.000928s | 0.000949s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000933s | 0.000950s | 0.000937s | byte equality observed |
| pmr_list_test.test | 10 | 0.000945s | 0.000947s | 0.000947s | byte equality observed |
| pmr_map_test.test | 10 | 0.000936s | 0.000936s | 0.000955s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000935s | 0.000935s | 0.000944s | byte equality observed |
| pmr_set_test.test | 10 | 0.000932s | 0.000942s | 0.000945s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000947s | 0.000949s | 0.000940s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000946s | 0.000953s | 0.000941s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000974s | 0.000937s | 0.000977s | byte equality observed |
| pmr_string_test.test | 10 | 0.000476s | 0.000458s | 0.000968s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000478s | 0.000459s | 0.000972s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001006s | 0.001001s | 0.001013s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000988s | 0.001018s | 0.001024s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001014s | 0.001014s | 0.001000s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000995s | 0.000972s | 0.001019s | byte equality observed |
| segtor_options_test.test | 10 | 0.001013s | 0.001004s | 0.001036s | byte equality observed |
| segtor_test.test | 1 | 0.382005s | 0.386211s | 0.382327s | byte equality observed |
| set_test.test | 2 | 0.010965s | 0.009647s | 0.011009s | byte equality observed |
| slist_test.test | 2 | 0.016879s | 0.017134s | 0.017396s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001049s | 0.001051s | 0.001037s | byte equality observed |
| small_vector_test.test | 6 | 0.002053s | 0.001913s | 0.003550s | byte equality observed |
| stable_vector_test.test | 1 | 0.025222s | 0.025473s | 0.026430s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001026s | 0.000977s | 0.001032s | byte equality observed |
| static_vector_test.test | 10 | 0.001288s | 0.001201s | 0.001258s | byte equality observed |
| string_options_test.test | 10 | 0.000996s | 0.000977s | 0.000985s | byte equality observed |
| string_test.test | 2 | 0.010970s | 0.011927s | 0.011404s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000954s | 0.000950s | 0.000966s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000996s | 0.000993s | 0.001033s | byte equality observed |
| throw_exception_test.test | 10 | 0.000944s | 0.000921s | 0.000933s | byte equality observed |
| tree_test.test | 10 | 0.000932s | 0.000932s | 0.000944s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000993s | 0.000997s | 0.001000s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000932s | 0.000945s | 0.000938s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000455s | 0.000460s | 0.000914s | byte equality observed |
| vector_options_test.test | 10 | 0.001089s | 0.001068s | 0.001068s | byte equality observed |
| vector_test.test | 4 | 0.003506s | 0.003418s | 0.004960s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
