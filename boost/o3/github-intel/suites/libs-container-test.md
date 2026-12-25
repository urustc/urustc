# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 8.399225 | 41.317122 | 33.442199 | 0.006648 | 0.006599 | 0.009364 |
| vector_options_test.test | RUN | 0.388928 | 1.857922 | 1.429058 | 0.001873 | 0.001920 | 0.001806 |
| uses_allocator_test.test | RUN | 0.069548 | 0.152069 | 0.194497 | 0.000734 | 0.000928 | 0.001588 |
| uses_allocator_construction_test.test | RUN | 0.207298 | 0.579641 | 0.649284 | 0.001588 | 0.001610 | 0.001607 |
| unsynchronized_pool_resource_test.test | RUN | 0.268458 | 1.738994 | 0.855804 | 0.001750 | 0.001672 | 0.001658 |
| tree_test.test | RUN | 1.126102 | 6.111218 | 4.786433 | 0.001626 | 0.001622 | 0.001564 |
| throw_exception_test.test | RUN | 0.148945 | 0.363860 | 0.446497 | 0.001622 | 0.001425 | 0.001399 |
| synchronized_pool_resource_test.test | RUN | 0.270822 | 1.741096 | 0.868800 | 0.001810 | 0.001746 | 0.001707 |
| string_view_compat_test.test | RUN | 0.464873 | 3.454271 | 1.671962 | 0.001630 | 0.001695 | 0.001562 |
| string_test.test | RUN | 2.216334 | 13.162575 | 9.142258 | 0.018896 | 0.019317 | 0.018223 |
| string_options_test.test | RUN | 0.370785 | 2.826238 | 1.355748 | 0.001674 | 0.001724 | 0.001579 |
| static_vector_test.test | RUN | 2.107614 | 10.823126 | 9.017495 | 0.002368 | 0.002236 | 0.002280 |
| static_vector_options_test.test | RUN | 0.262593 | 0.735662 | 0.838687 | 0.001821 | 0.001700 | 0.001723 |
| stable_vector_test.test | RUN | 4.966523 | 22.476303 | 17.396160 | 0.036484 | 0.037467 | 0.039866 |
| small_vector_test.test | RUN | 3.397014 | 15.863908 | 12.615210 | 0.003942 | 0.003545 | 0.006861 |
| small_vector_options_test.test | RUN | 0.456624 | 1.902682 | 1.652864 | 0.001790 | 0.001754 | 0.001795 |
| slist_test.test | RUN | 2.925165 | 14.230657 | 11.099906 | 0.032831 | 0.032303 | 0.032937 |
| set_test.test | RUN | 4.219163 | 26.537091 | 20.321232 | 0.017710 | 0.015814 | 0.016548 |
| segtor_test.test | RUN | 6.053517 | 29.000648 | 22.248760 | 0.741738 | 0.710495 | 0.772632 |
| segtor_options_test.test | RUN | 0.302654 | 0.818352 | 0.989811 | 0.001758 | 0.001690 | 0.001671 |
| scoped_allocator_usage_test.test | RUN | 1.003050 | 4.291330 | 3.790903 | 0.001511 | 0.001689 | 0.001592 |
| scoped_allocator_adaptor_test.test | RUN | 0.500406 | 1.268070 | 1.699211 | 0.001672 | 0.001506 | 0.001534 |
| resource_adaptor_test.test | RUN | 0.241118 | 0.744494 | 0.743313 | 0.001660 | 0.001629 | 0.001610 |
| polymorphic_allocator_test.test | RUN | 0.201543 | 0.575981 | 0.614422 | 0.001448 | 0.001609 | 0.001551 |
| pmr_vector_test.test | RUN | 0.112801 | 0.227986 | 0.324768 | 0.000732 | 0.000749 | 0.001558 |
| pmr_string_test.test | RUN | 0.222825 | 0.466678 | 0.621489 | 0.000733 | 0.000787 | 0.001620 |
| pmr_stable_vector_test.test | RUN | 0.248409 | 0.752214 | 0.864957 | 0.001592 | 0.001631 | 0.001712 |
| pmr_small_vector_test.test | RUN | 0.134838 | 0.307005 | 0.398511 | 0.001631 | 0.001366 | 0.001583 |
| pmr_slist_test.test | RUN | 0.196902 | 0.997051 | 0.835035 | 0.001631 | 0.001448 | 0.001577 |
| pmr_set_test.test | RUN | 0.210297 | 0.521626 | 0.677839 | 0.001658 | 0.001620 | 0.001584 |
| pmr_nest_test.test | RUN | 0.163487 | 0.361545 | 0.405931 | 0.001597 | 0.001590 | 0.001632 |
| pmr_map_test.test | RUN | 0.218768 | 0.532816 | 0.660663 | 0.001462 | 0.001425 | 0.001576 |
| pmr_list_test.test | RUN | 0.148069 | 0.334486 | 0.440637 | 0.001374 | 0.001491 | 0.001540 |
| pmr_hub_test.test | RUN | 0.198792 | 0.455183 | 0.556828 | 0.001596 | 0.001556 | 0.001590 |
| pmr_flat_set_test.test | RUN | 0.155990 | 0.355253 | 0.481530 | 0.001631 | 0.001750 | 0.001648 |
| pmr_flat_map_test.test | RUN | 0.188314 | 0.417917 | 0.562341 | 0.001416 | 0.001654 | 0.001554 |
| pmr_devector_test.test | RUN | 0.127069 | 0.360544 | 0.422929 | 0.001511 | 0.001416 | 0.001549 |
| pmr_deque_test.test | RUN | 0.126326 | 0.299412 | 0.421174 | 0.001592 | 0.001657 | 0.001651 |
| pair_test.test | RUN | 0.312683 | 0.713956 | 0.964500 | 0.001795 | 0.001705 | 0.001684 |
| null_iterators_test.test | RUN | 0.489475 | 1.386774 | 1.594443 | 0.001648 | 0.001710 | 0.001641 |
| node_handle_test.test | RUN | 0.221038 | 1.773863 | 0.646268 | 0.001579 | 0.001726 | 0.001614 |
| node_allocator_test.test | RUN | 3.440538 | 17.778200 | 14.143315 | 0.012794 | 0.012412 | 0.011665 |
| new_delete_resource_test.test | RUN | 0.275962 | 1.069642 | 0.892297 | 0.002382 | 0.002402 | 0.002294 |
| nest_test.test | RUN | 0.666505 | 4.897809 | 3.030165 | 0.001730 | 0.001707 | 0.001682 |
| nest_api_test.test | RUN | 1.208321 | 9.322638 | 5.807279 | 0.003217 | 0.002858 | 0.002646 |
| monotonic_buffer_resource_test.test | RUN | 0.272604 | 1.904668 | 0.896674 | 0.001550 | 0.001770 | 0.001642 |
| memory_resource_test.test | RUN | 0.165853 | 0.543585 | 0.524694 | 0.001641 | 0.001579 | 0.001618 |
| map_test.test | RUN | 5.981507 | 29.815435 | 29.556065 | 0.013059 | 0.013002 | 0.012230 |
| list_test.test | RUN | 3.154199 | 15.324960 | 12.185376 | 0.030873 | 0.032056 | 0.031520 |
| is_constructible_test.test | RUN | 0.099727 | 0.189546 | 0.285343 | 0.000753 | 0.000806 | 0.001382 |
| insert_vs_emplace_test.test | RUN | 0.332225 | 1.253254 | 1.688122 | 0.001678 | 0.001632 | 0.001678 |
| hub_uses_allocator_test.test | RUN | 0.349177 | 1.071339 | 1.126289 | 0.001427 | 0.001714 | 0.001521 |
| hub_stability_test.test | RUN | 0.724858 | 4.893586 | 4.048950 | 0.002014 | 0.002084 | 0.001940 |
| hub_sort_test.test | RUN | 0.458366 | 2.226564 | 1.997713 | 0.667747 | 0.664503 | 0.620903 |
| hub_pocxx_test.test | RUN | 0.454368 | 2.658451 | 1.474715 | 0.001688 | 0.001793 | 0.001564 |
| hub_new_extended_alignment_test.test | RUN | 0.239988 | 0.799409 | 0.790230 | 0.001605 | 0.001794 | 0.001649 |
| hub_exception_safety_test.test | RUN | 1.025679 | 6.226865 | 4.136074 | 0.100434 | 0.100903 | 0.098280 |
| hub_empty_sort_test.test | RUN | 0.267374 | 0.734759 | 0.909687 | 0.001562 | 0.001689 | 0.001562 |
| hub_api_test.test | RUN | 3.126402 | 25.366331 | 13.478368 | 0.004716 | 0.004096 | 0.003972 |
| global_resource_test.test | RUN | 0.154737 | 0.509469 | 0.473486 | 0.001737 | 0.001678 | 0.001624 |
| flat_tree_test.test | RUN | 5.609084 | 38.337609 | 24.246190 | 0.001660 | 0.001670 | 0.001614 |
| flat_set_test.test | RUN | 6.937173 | 48.377796 | 32.329605 | 0.009127 | 0.008523 | 0.008819 |
| flat_set_adaptor_test.test | RUN | 5.418790 | 42.943097 | 25.559543 | 0.009343 | 0.008550 | 0.009078 |
| flat_map_test.test | RUN | 11.012559 | 71.449336 | 52.579009 | 0.010861 | 0.010124 | 0.009903 |
| flat_map_adaptor_test.test | RUN | 7.433099 | 52.158229 | 37.467402 | 0.010319 | 0.009488 | 0.009459 |
| explicit_inst_vector_test.test | RUN | 1.091109 | 7.126784 | 5.533681 | 0.001632 | 0.001636 | 0.001673 |
| explicit_inst_string_test.test | RUN | 1.522963 | 12.405280 | 7.707397 | 0.001669 | 0.001604 | 0.001594 |
| explicit_inst_static_vector_test.test | RUN | 0.143202 | 0.464760 | 0.572490 | 0.001682 | 0.001660 | 0.001622 |
| explicit_inst_stable_vector_test.test | RUN | 0.900589 | 4.490612 | 3.667743 | 0.001683 | 0.001627 | 0.001550 |
| explicit_inst_small_vector_test.test | RUN | 0.757424 | 4.070490 | 3.256093 | 0.001632 | 0.001696 | 0.001171 |
| explicit_inst_slist_test.test | RUN | 0.578547 | 3.690434 | 2.574879 | 0.001674 | 0.001683 | 0.001565 |
| explicit_inst_set_test.test | RUN | 0.795420 | 4.268820 | 2.985255 | 0.001673 | 0.001648 | 0.001635 |
| explicit_inst_map_test.test | RUN | 0.864389 | 4.481375 | 3.264009 | 0.001643 | 0.001731 | 0.001621 |
| explicit_inst_list_test.test | RUN | 0.206292 | 1.027735 | 0.841248 | 0.001613 | 0.001646 | 0.001638 |
| explicit_inst_flat_set_test.test | RUN | 4.727791 | 32.127119 | 19.449445 | 0.001680 | 0.001629 | 0.001611 |
| explicit_inst_flat_map_test.test | RUN | 5.231195 | 33.643774 | 21.627617 | 0.001654 | 0.001610 | 0.001484 |
| explicit_inst_devector_test.test | RUN | 0.620660 | 4.085018 | 2.709086 | 0.001647 | 0.001581 | 0.001524 |
| explicit_inst_deque_test.test | RUN | 0.620330 | 4.442969 | 2.928592 | 0.001606 | 0.001568 | 0.001556 |
| devector_test.test | RUN | 9.337022 | 51.988973 | 33.840306 | 0.005853 | 0.003858 | 0.005243 |
| devector_options_test.test | RUN | 0.414982 | 2.389746 | 1.544184 | 0.002007 | 0.001872 | 0.001874 |
| deque_test.test | RUN | 6.349193 | 25.814908 | 25.025153 | 0.360198 | 0.360230 | 0.453438 |
| deque_options_test.test | RUN | 0.304087 | 0.882338 | 1.119867 | 0.001794 | 0.001778 | 0.001755 |
| copy_move_algo_test.test | RUN | 0.291584 | 1.072222 | 1.052879 | 0.002159 | 0.001807 | 0.001976 |
| common_iterator_test.test | RUN | 0.019117 | 0.054422 | 0.052830 | 0.000654 | 0.000707 | 0.001120 |
| boost_iterator_comp_test.test | RUN | 0.408809 | 1.303071 | 1.460623 | 0.001779 | 0.001684 | 0.001635 |
| allocator_traits_test.test | RUN | 0.244359 | 0.580989 | 0.740051 | 0.001618 | 0.001691 | 0.001565 |
| alloc_full_test.test | RUN | 0.261334 | 1.143677 | 1.037054 | 0.005370 | 0.005769 | 0.005694 |
| alloc_basic_test.test | RUN | 0.227751 | 0.849141 | 0.793965 | 0.001776 | 0.001742 | 0.001741 |
| adaptive_pool_test.test | RUN | 2.353380 | 17.523812 | 14.447474 | 0.011505 | 0.010468 | 0.018425 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.992×, 0.994× | 1.007× |
| clang | 1.070× | 1.075×, 1.064× | 1.011× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.012102s | 0.011177s | 0.012097s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001018s | 0.000981s | 0.001018s | byte equality observed |
| alloc_full_test.test | 6 | 0.003495s | 0.003527s | 0.003686s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000925s | 0.000937s | 0.000954s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000965s | 0.000986s | 0.000980s | byte equality observed |
| common_iterator_test.test | 10 | 0.000447s | 0.000477s | 0.000928s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001382s | 0.001122s | 0.001172s | byte equality observed |
| deque_options_test.test | 10 | 0.001041s | 0.001056s | 0.001022s | byte equality observed |
| deque_test.test | 1 | 0.391579s | 0.391496s | 0.473874s | byte equality observed |
| devector_options_test.test | 10 | 0.001172s | 0.001045s | 0.001040s | byte equality observed |
| devector_test.test | 4 | 0.003549s | 0.003538s | 0.004900s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000885s | 0.000900s | 0.000921s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000884s | 0.000881s | 0.000903s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000901s | 0.000893s | 0.000904s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000903s | 0.000888s | 0.000902s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000883s | 0.000893s | 0.000915s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000903s | 0.000882s | 0.000900s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000909s | 0.000886s | 0.000893s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000899s | 0.000887s | 0.000901s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000895s | 0.000908s | 0.000904s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000902s | 0.000886s | 0.000921s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000894s | 0.000888s | 0.000884s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000889s | 0.000929s | 0.000898s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000886s | 0.000909s | 0.000900s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.006933s | 0.006575s | 0.006553s | byte equality observed |
| flat_map_test.test | 3 | 0.007564s | 0.007104s | 0.006782s | byte equality observed |
| flat_set_adaptor_test.test | 2 | 0.006736s | 0.006133s | 0.006449s | byte equality observed |
| flat_set_test.test | 3 | 0.006704s | 0.005921s | 0.006328s | byte equality observed |
| flat_tree_test.test | 10 | 0.000923s | 0.000932s | 0.000925s | byte equality observed |
| global_resource_test.test | 10 | 0.000937s | 0.000948s | 0.000938s | byte equality observed |
| hub_api_test.test | 5 | 0.002892s | 0.002543s | 0.002489s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000918s | 0.000922s | 0.000916s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.072182s | 0.072875s | 0.072556s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001006s | 0.000950s | 0.000971s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001000s | 0.000969s | 0.000934s | byte equality observed |
| hub_sort_test.test | 1 | 0.519897s | 0.530654s | 0.518058s | byte equality observed |
| hub_stability_test.test | 10 | 0.001165s | 0.001153s | 0.001171s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000923s | 0.000890s | 0.000879s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000942s | 0.000910s | 0.000893s | byte equality observed |
| is_constructible_test.test | 10 | 0.000435s | 0.000382s | 0.000891s | byte equality observed |
| list_test.test | 1 | 0.019700s | 0.019910s | 0.020126s | byte equality observed |
| map_test.test | 2 | 0.009452s | 0.009184s | 0.008978s | byte equality observed |
| memory_resource_test.test | 10 | 0.000951s | 0.000914s | 0.000900s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000956s | 0.000906s | 0.000887s | byte equality observed |
| nest_api_test.test | 10 | 0.001794s | 0.001791s | 0.001741s | byte equality observed |
| nest_test.test | 10 | 0.000972s | 0.000926s | 0.000932s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001368s | 0.001389s | 0.001369s | byte equality observed |
| node_allocator_test.test | 3 | 0.008509s | 0.008296s | 0.008477s | byte equality observed |
| node_handle_test.test | 10 | 0.000949s | 0.000959s | 0.000933s | byte equality observed |
| null_iterators_test.test | 10 | 0.000933s | 0.000918s | 0.000929s | byte equality observed |
| pair_test.test | 10 | 0.000925s | 0.000931s | 0.000919s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000910s | 0.000930s | 0.000905s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000907s | 0.000908s | 0.000907s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000910s | 0.000904s | 0.000897s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000910s | 0.000903s | 0.000891s | byte equality observed |
| pmr_hub_test.test | 9 | 0.000903s | 0.000928s | 0.000880s | byte equality observed |
| pmr_list_test.test | 10 | 0.000911s | 0.000916s | 0.000915s | byte equality observed |
| pmr_map_test.test | 10 | 0.000912s | 0.000910s | 0.000915s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000906s | 0.000936s | 0.000921s | byte equality observed |
| pmr_set_test.test | 10 | 0.000907s | 0.000929s | 0.000893s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000912s | 0.000916s | 0.000889s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000903s | 0.000911s | 0.000906s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000917s | 0.000932s | 0.000915s | byte equality observed |
| pmr_string_test.test | 10 | 0.000438s | 0.000426s | 0.000908s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000432s | 0.000425s | 0.000915s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000938s | 0.000950s | 0.000942s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000923s | 0.000934s | 0.000944s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000935s | 0.000926s | 0.000955s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000930s | 0.000927s | 0.000947s | byte equality observed |
| segtor_options_test.test | 10 | 0.000980s | 0.000982s | 0.000972s | byte equality observed |
| segtor_test.test | 1 | 0.391091s | 0.373891s | 0.415501s | byte equality observed |
| set_test.test | 2 | 0.013197s | 0.011585s | 0.012648s | byte equality observed |
| slist_test.test | 1 | 0.020610s | 0.020543s | 0.020508s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001076s | 0.001007s | 0.001047s | byte equality observed |
| small_vector_test.test | 5 | 0.002206s | 0.002001s | 0.004017s | byte equality observed |
| stable_vector_test.test | 1 | 0.031268s | 0.032138s | 0.033139s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001025s | 0.000961s | 0.001017s | byte equality observed |
| static_vector_test.test | 10 | 0.001323s | 0.001224s | 0.001322s | byte equality observed |
| string_options_test.test | 10 | 0.000980s | 0.000937s | 0.000963s | byte equality observed |
| string_test.test | 2 | 0.011844s | 0.012139s | 0.011593s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000941s | 0.000911s | 0.000928s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000969s | 0.000967s | 0.000980s | byte equality observed |
| throw_exception_test.test | 10 | 0.000900s | 0.000907s | 0.000908s | byte equality observed |
| tree_test.test | 10 | 0.000908s | 0.000909s | 0.000916s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000957s | 0.000966s | 0.000963s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000916s | 0.000918s | 0.000914s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000426s | 0.000428s | 0.000888s | byte equality observed |
| vector_options_test.test | 10 | 0.001064s | 0.001069s | 0.001062s | byte equality observed |
| vector_test.test | 3 | 0.003815s | 0.004049s | 0.005683s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
