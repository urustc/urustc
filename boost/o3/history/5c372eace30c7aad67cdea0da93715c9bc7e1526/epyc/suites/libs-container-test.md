# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.359371 | 27.258843 | 22.216936 | 0.004712 | 0.004488 | 0.005868 |
| vector_options_test.test | RUN | 0.278509 | 1.211161 | 0.867685 | 0.001767 | 0.001962 | 0.001892 |
| uses_allocator_test.test | RUN | 0.047534 | 0.096243 | 0.113564 | 0.000594 | 0.000803 | 0.001690 |
| uses_allocator_construction_test.test | RUN | 0.139575 | 0.362659 | 0.396697 | 0.001447 | 0.001652 | 0.001657 |
| unsynchronized_pool_resource_test.test | RUN | 0.192395 | 1.111757 | 0.529255 | 0.001448 | 0.001580 | 0.001287 |
| tree_test.test | RUN | 0.780678 | 4.104826 | 3.105386 | 0.001194 | 0.001771 | 0.001616 |
| throw_exception_test.test | RUN | 0.108876 | 0.210927 | 0.261886 | 0.001613 | 0.001783 | 0.001643 |
| synchronized_pool_resource_test.test | RUN | 0.188615 | 1.057619 | 0.523612 | 0.001647 | 0.001793 | 0.001792 |
| string_view_compat_test.test | RUN | 0.322067 | 2.158990 | 0.985617 | 0.001684 | 0.001754 | 0.001604 |
| string_test.test | RUN | 1.482194 | 8.417923 | 5.897078 | 0.012428 | 0.012122 | 0.011868 |
| string_options_test.test | RUN | 0.249119 | 1.778131 | 0.798903 | 0.001954 | 0.002003 | 0.001705 |
| static_vector_test.test | RUN | 1.346625 | 7.059381 | 5.981818 | 0.002269 | 0.002104 | 0.002108 |
| static_vector_options_test.test | RUN | 0.189390 | 0.476040 | 0.507333 | 0.001694 | 0.002011 | 0.001826 |
| stable_vector_test.test | RUN | 3.261767 | 14.982168 | 11.518783 | 0.025262 | 0.025514 | 0.025610 |
| small_vector_test.test | RUN | 2.201441 | 10.629852 | 8.280996 | 0.003176 | 0.002886 | 0.004546 |
| small_vector_options_test.test | RUN | 0.308213 | 1.222671 | 1.048192 | 0.001872 | 0.001919 | 0.001788 |
| slist_test.test | RUN | 1.832354 | 9.512824 | 7.325678 | 0.019703 | 0.019900 | 0.019546 |
| set_test.test | RUN | 2.717785 | 17.866376 | 13.199023 | 0.013339 | 0.011762 | 0.012459 |
| segtor_test.test | RUN | 3.832123 | 19.203125 | 14.826825 | 0.506027 | 0.423324 | 0.414850 |
| segtor_options_test.test | RUN | 0.220153 | 0.543316 | 0.610246 | 0.001940 | 0.001844 | 0.001672 |
| scoped_allocator_usage_test.test | RUN | 0.679720 | 2.979329 | 2.415760 | 0.001859 | 0.001809 | 0.001668 |
| scoped_allocator_adaptor_test.test | RUN | 0.332250 | 0.795399 | 0.996303 | 0.001861 | 0.001746 | 0.001675 |
| resource_adaptor_test.test | RUN | 0.180830 | 0.471583 | 0.442200 | 0.001912 | 0.001841 | 0.001770 |
| polymorphic_allocator_test.test | RUN | 0.143348 | 0.421080 | 0.360353 | 0.001807 | 0.001542 | 0.001520 |
| pmr_vector_test.test | RUN | 0.080860 | 0.148831 | 0.191820 | 0.000788 | 0.000745 | 0.001355 |
| pmr_string_test.test | RUN | 0.163479 | 0.307079 | 0.361412 | 0.000791 | 0.000793 | 0.001644 |
| pmr_stable_vector_test.test | RUN | 0.174505 | 0.502362 | 0.526867 | 0.001482 | 0.001667 | 0.001666 |
| pmr_small_vector_test.test | RUN | 0.095817 | 0.203255 | 0.234699 | 0.001765 | 0.001808 | 0.001654 |
| pmr_slist_test.test | RUN | 0.130729 | 0.686206 | 0.532126 | 0.001719 | 0.001624 | 0.002725 |
| pmr_set_test.test | RUN | 0.144000 | 0.352902 | 0.398230 | 0.001702 | 0.001780 | 0.001764 |
| pmr_nest_test.test | RUN | 0.119229 | 0.241580 | 0.269809 | 0.001519 | 0.001675 | 0.001712 |
| pmr_map_test.test | RUN | 0.150039 | 0.343444 | 0.403970 | 0.001714 | 0.001701 | 0.001819 |
| pmr_list_test.test | RUN | 0.096043 | 0.223555 | 0.277816 | 0.001512 | 0.001732 | 0.001590 |
| pmr_hub_test.test | RUN | 0.143004 | 0.284620 | 0.327998 | 0.001665 | 0.001677 | 0.001685 |
| pmr_flat_set_test.test | RUN | 0.110175 | 0.227570 | 0.310010 | 0.001694 | 0.001701 | 0.001632 |
| pmr_flat_map_test.test | RUN | 0.128827 | 0.263860 | 0.319113 | 0.001540 | 0.001583 | 0.001612 |
| pmr_devector_test.test | RUN | 0.088237 | 0.231389 | 0.265826 | 0.001482 | 0.001568 | 0.001600 |
| pmr_deque_test.test | RUN | 0.085852 | 0.188943 | 0.241119 | 0.001614 | 0.001804 | 0.001362 |
| pair_test.test | RUN | 0.220726 | 0.474493 | 0.568649 | 0.001748 | 0.002032 | 0.001685 |
| null_iterators_test.test | RUN | 0.328212 | 0.956700 | 0.867805 | 0.001524 | 0.001911 | 0.001478 |
| node_handle_test.test | RUN | 0.141899 | 1.095056 | 0.395404 | 0.001538 | 0.001788 | 0.003174 |
| node_allocator_test.test | RUN | 2.157039 | 11.673430 | 9.133681 | 0.008498 | 0.008381 | 0.008706 |
| new_delete_resource_test.test | RUN | 0.178379 | 0.673094 | 0.521768 | 0.002389 | 0.002440 | 0.002356 |
| nest_test.test | RUN | 0.455335 | 3.024281 | 1.927185 | 0.001579 | 0.001798 | 0.001749 |
| nest_api_test.test | RUN | 0.820955 | 6.012156 | 3.850395 | 0.002506 | 0.002546 | 0.002514 |
| monotonic_buffer_resource_test.test | RUN | 0.190979 | 1.237432 | 0.550151 | 0.001755 | 0.001637 | 0.001749 |
| memory_resource_test.test | RUN | 0.114244 | 0.331761 | 0.316308 | 0.001737 | 0.001726 | 0.001775 |
| map_test.test | RUN | 3.777090 | 20.117583 | 18.604142 | 0.013133 | 0.009955 | 0.009140 |
| list_test.test | RUN | 1.996393 | 10.243286 | 7.920797 | 0.019530 | 0.019450 | 0.019575 |
| is_constructible_test.test | RUN | 0.070816 | 0.120516 | 0.171870 | 0.000780 | 0.000864 | 0.001584 |
| insert_vs_emplace_test.test | RUN | 0.216061 | 0.791486 | 1.020267 | 0.001964 | 0.001798 | 0.001699 |
| hub_uses_allocator_test.test | RUN | 0.250980 | 0.697264 | 0.643652 | 0.001656 | 0.001641 | 0.001719 |
| hub_stability_test.test | RUN | 0.493448 | 3.362808 | 2.703656 | 0.001899 | 0.001911 | 0.001868 |
| hub_sort_test.test | RUN | 0.307525 | 1.523866 | 1.321895 | 0.478728 | 0.480821 | 0.454434 |
| hub_pocxx_test.test | RUN | 0.284731 | 1.707871 | 0.899588 | 0.001566 | 0.001896 | 0.001695 |
| hub_new_extended_alignment_test.test | RUN | 0.166400 | 0.504023 | 0.506766 | 0.001662 | 0.001706 | 0.001614 |
| hub_exception_safety_test.test | RUN | 0.682312 | 3.932257 | 2.697534 | 0.076882 | 0.077219 | 0.081605 |
| hub_empty_sort_test.test | RUN | 0.178785 | 0.483689 | 0.591497 | 0.001658 | 0.001741 | 0.001587 |
| hub_api_test.test | RUN | 2.203309 | 16.657434 | 8.298520 | 0.003665 | 0.003193 | 0.003117 |
| global_resource_test.test | RUN | 0.108648 | 0.309938 | 0.306918 | 0.001684 | 0.001875 | 0.001730 |
| flat_tree_test.test | RUN | 3.699088 | 24.715663 | 16.306228 | 0.001730 | 0.001642 | 0.001639 |
| flat_set_test.test | RUN | 4.500288 | 30.338282 | 20.995495 | 0.007578 | 0.006307 | 0.006889 |
| flat_set_adaptor_test.test | RUN | 3.294483 | 26.368807 | 16.395749 | 0.007306 | 0.006532 | 0.006591 |
| flat_map_test.test | RUN | 6.946086 | 45.953511 | 34.750288 | 0.008320 | 0.007907 | 0.007662 |
| flat_map_adaptor_test.test | RUN | 4.609883 | 33.256501 | 24.398686 | 0.007545 | 0.007297 | 0.007166 |
| explicit_inst_vector_test.test | RUN | 0.713109 | 4.528672 | 3.664987 | 0.001698 | 0.001662 | 0.001644 |
| explicit_inst_string_test.test | RUN | 1.035083 | 8.014557 | 5.092398 | 0.001312 | 0.001730 | 0.001890 |
| explicit_inst_static_vector_test.test | RUN | 0.095892 | 0.288882 | 0.343862 | 0.001699 | 0.001591 | 0.001628 |
| explicit_inst_stable_vector_test.test | RUN | 0.638818 | 2.857268 | 2.178922 | 0.001697 | 0.001822 | 0.001688 |
| explicit_inst_small_vector_test.test | RUN | 0.513250 | 2.601829 | 2.121941 | 0.001354 | 0.001707 | 0.001836 |
| explicit_inst_slist_test.test | RUN | 0.408436 | 2.463984 | 1.654995 | 0.001304 | 0.001830 | 0.001543 |
| explicit_inst_set_test.test | RUN | 0.531660 | 2.925748 | 1.847686 | 0.001721 | 0.001706 | 0.001640 |
| explicit_inst_map_test.test | RUN | 0.575407 | 3.014972 | 2.053903 | 0.001465 | 0.001760 | 0.001648 |
| explicit_inst_list_test.test | RUN | 0.138204 | 0.672510 | 0.518809 | 0.001760 | 0.001616 | 0.001585 |
| explicit_inst_flat_set_test.test | RUN | 2.916006 | 20.855899 | 12.924274 | 0.001646 | 0.001726 | 0.001700 |
| explicit_inst_flat_map_test.test | RUN | 3.236070 | 21.785223 | 14.272024 | 0.001840 | 0.001588 | 0.001744 |
| explicit_inst_devector_test.test | RUN | 0.402276 | 2.685731 | 1.715622 | 0.002582 | 0.001814 | 0.001660 |
| explicit_inst_deque_test.test | RUN | 0.478229 | 2.845234 | 1.926032 | 0.001776 | 0.001661 | 0.001651 |
| devector_test.test | RUN | 6.107479 | 34.294767 | 24.952107 | 0.003235 | 0.003008 | 0.004001 |
| devector_options_test.test | RUN | 0.283812 | 1.569202 | 0.988445 | 0.001982 | 0.002084 | 0.001887 |
| deque_test.test | RUN | 4.050207 | 20.095106 | 14.240011 | 0.346802 | 0.314601 | 0.319542 |
| deque_options_test.test | RUN | 0.220306 | 0.586188 | 0.677481 | 0.001825 | 0.001784 | 0.001769 |
| copy_move_algo_test.test | RUN | 0.188501 | 0.669688 | 0.534994 | 0.001763 | 0.001847 | 0.001826 |
| common_iterator_test.test | RUN | 0.015984 | 0.038545 | 0.038425 | 0.000547 | 0.000763 | 0.001572 |
| boost_iterator_comp_test.test | RUN | 0.278169 | 0.799381 | 0.951802 | 0.001780 | 0.001852 | 0.001676 |
| allocator_traits_test.test | RUN | 0.163062 | 0.353627 | 0.364925 | 0.001482 | 0.001702 | 0.001720 |
| alloc_full_test.test | RUN | 0.206701 | 0.739728 | 0.688063 | 0.004099 | 0.003966 | 0.003792 |
| alloc_basic_test.test | RUN | 0.190442 | 0.535148 | 0.501117 | 0.001869 | 0.001839 | 0.001653 |
| adaptive_pool_test.test | RUN | 1.588832 | 8.664776 | 8.315147 | 0.007928 | 0.007542 | 0.011044 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.977× | 0.977×, 0.977× | 0.970× |
| clang | 0.937×† | 0.899×, 0.975× | 0.983× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008125s | 0.007727s | 0.007812s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000959s | 0.001036s | 0.000922s | byte equality observed |
| alloc_full_test.test | 8 | 0.002671s | 0.002763s | 0.002661s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000912s | 0.000942s | 0.000862s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000928s | 0.000967s | 0.000868s | byte equality observed |
| common_iterator_test.test | 10 | 0.000432s | 0.000452s | 0.000855s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001083s | 0.001040s | 0.000984s | byte equality observed |
| deque_options_test.test | 10 | 0.000961s | 0.001007s | 0.000914s | byte equality observed |
| deque_test.test | 1 | 0.371365s | 0.354103s | 0.344661s | byte equality observed |
| devector_options_test.test | 10 | 0.001037s | 0.001089s | 0.000980s | byte equality observed |
| devector_test.test | 5 | 0.002790s | 0.003247s | 0.003471s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000886s | 0.001018s | 0.000827s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000863s | 0.000902s | 0.000823s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000886s | 0.000920s | 0.000838s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000862s | 0.000921s | 0.000844s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000857s | 0.000902s | 0.000806s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000890s | 0.000887s | 0.000829s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000875s | 0.000915s | 0.000828s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000869s | 0.000917s | 0.000831s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000856s | 0.000906s | 0.000840s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000852s | 0.000891s | 0.000858s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000838s | 0.000899s | 0.000849s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000858s | 0.000892s | 0.000857s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000849s | 0.000882s | 0.000836s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005091s | 0.005142s | 0.004745s | byte equality observed |
| flat_map_test.test | 4 | 0.005419s | 0.005621s | 0.004814s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.004726s | 0.004751s | 0.004555s | byte equality observed |
| flat_set_test.test | 4 | 0.004955s | 0.004764s | 0.004591s | byte equality observed |
| flat_tree_test.test | 10 | 0.000996s | 0.001012s | 0.000839s | byte equality observed |
| global_resource_test.test | 10 | 0.000919s | 0.000985s | 0.000865s | byte equality observed |
| hub_api_test.test | 9 | 0.002118s | 0.002128s | 0.001974s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000896s | 0.000953s | 0.000850s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.062329s | 0.062557s | 0.058406s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001006s | 0.001045s | 0.000927s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000925s | 0.000983s | 0.000899s | byte equality observed |
| hub_sort_test.test | 1 | 0.419268s | 0.445735s | 0.394681s | byte equality observed |
| hub_stability_test.test | 10 | 0.001068s | 0.001292s | 0.001073s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000886s | 0.000930s | 0.000869s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000910s | 0.000928s | 0.000877s | byte equality observed |
| is_constructible_test.test | 10 | 0.000421s | 0.000409s | 0.000826s | byte equality observed |
| list_test.test | 2 | 0.013479s | 0.013898s | 0.013043s | byte equality observed |
| map_test.test | 2 | 0.006755s | 0.007100s | 0.006209s | byte equality observed |
| memory_resource_test.test | 10 | 0.000875s | 0.001129s | 0.000872s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000884s | 0.000973s | 0.000865s | byte equality observed |
| nest_api_test.test | 10 | 0.001437s | 0.001548s | 0.001419s | byte equality observed |
| nest_test.test | 10 | 0.000935s | 0.000970s | 0.000903s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001317s | 0.001415s | 0.001306s | byte equality observed |
| node_allocator_test.test | 4 | 0.006018s | 0.006637s | 0.005840s | byte equality observed |
| node_handle_test.test | 10 | 0.000920s | 0.001133s | 0.000901s | byte equality observed |
| null_iterators_test.test | 10 | 0.000876s | 0.000942s | 0.000870s | byte equality observed |
| pair_test.test | 9 | 0.000859s | 0.000938s | 0.000848s | byte equality observed |
| pmr_deque_test.test | 7 | 0.000849s | 0.000912s | 0.000846s | byte equality observed |
| pmr_devector_test.test | 8 | 0.000851s | 0.000915s | 0.000841s | byte equality observed |
| pmr_flat_map_test.test | 8 | 0.000848s | 0.000895s | 0.000861s | byte equality observed |
| pmr_flat_set_test.test | 6 | 0.000864s | 0.000881s | 0.000839s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000864s | 0.000894s | 0.000840s | byte equality observed |
| pmr_list_test.test | 10 | 0.000863s | 0.000901s | 0.000841s | byte equality observed |
| pmr_map_test.test | 9 | 0.000876s | 0.000895s | 0.000855s | byte equality observed |
| pmr_nest_test.test | 9 | 0.000866s | 0.000918s | 0.000845s | byte equality observed |
| pmr_set_test.test | 8 | 0.000888s | 0.000895s | 0.000831s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000862s | 0.000882s | 0.000845s | byte equality observed |
| pmr_small_vector_test.test | 9 | 0.000857s | 0.000888s | 0.000841s | byte equality observed |
| pmr_stable_vector_test.test | 9 | 0.000870s | 0.000891s | 0.000849s | byte equality observed |
| pmr_string_test.test | 10 | 0.000425s | 0.000450s | 0.000834s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000419s | 0.000446s | 0.000846s | byte equality observed |
| polymorphic_allocator_test.test | 9 | 0.000946s | 0.001058s | 0.000896s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000930s | 0.000978s | 0.000909s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000892s | 0.000944s | 0.000872s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000903s | 0.000940s | 0.000884s | byte equality observed |
| segtor_options_test.test | 10 | 0.000939s | 0.000972s | 0.000922s | byte equality observed |
| segtor_test.test | 1 | 0.309646s | 0.286500s | 0.272081s | byte equality observed |
| set_test.test | 3 | 0.008803s | 0.008363s | 0.009350s | byte equality observed |
| slist_test.test | 2 | 0.013309s | 0.014358s | 0.013038s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001018s | 0.001186s | 0.000944s | byte equality observed |
| small_vector_test.test | 6 | 0.001727s | 0.001741s | 0.002683s | byte equality observed |
| stable_vector_test.test | 1 | 0.021185s | 0.022348s | 0.021568s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000976s | 0.001111s | 0.000919s | byte equality observed |
| static_vector_test.test | 10 | 0.001167s | 0.001218s | 0.001133s | byte equality observed |
| string_options_test.test | 10 | 0.000926s | 0.001012s | 0.000884s | byte equality observed |
| string_test.test | 3 | 0.008243s | 0.009269s | 0.008437s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000905s | 0.001090s | 0.000868s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000943s | 0.001006s | 0.000920s | byte equality observed |
| throw_exception_test.test | 10 | 0.000892s | 0.000964s | 0.000855s | byte equality observed |
| tree_test.test | 10 | 0.000887s | 0.000911s | 0.000855s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000957s | 0.000994s | 0.000933s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000902s | 0.000978s | 0.000867s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000428s | 0.000457s | 0.000853s | byte equality observed |
| vector_options_test.test | 10 | 0.001069s | 0.001052s | 0.001006s | byte equality observed |
| vector_test.test | 5 | 0.002971s | 0.003260s | 0.003949s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
