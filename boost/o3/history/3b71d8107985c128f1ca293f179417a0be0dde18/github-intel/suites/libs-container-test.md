# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.549141 | 29.126327 | 23.865227 | 0.004397 | 0.004116 | 0.005656 |
| vector_options_test.test | RUN | 0.259145 | 1.248457 | 1.000170 | 0.001268 | 0.001458 | 0.001193 |
| uses_allocator_test.test | RUN | 0.042183 | 0.094737 | 0.127782 | 0.000422 | 0.000492 | 0.001286 |
| uses_allocator_construction_test.test | RUN | 0.129432 | 0.371226 | 0.419097 | 0.001036 | 0.001180 | 0.001094 |
| unsynchronized_pool_resource_test.test | RUN | 0.174774 | 1.193565 | 0.563088 | 0.001085 | 0.001204 | 0.001069 |
| tree_test.test | RUN | 0.799727 | 4.414192 | 3.396322 | 0.001030 | 0.001271 | 0.001086 |
| throw_exception_test.test | RUN | 0.094136 | 0.247855 | 0.293851 | 0.001212 | 0.001181 | 0.001083 |
| synchronized_pool_resource_test.test | RUN | 0.172857 | 1.192086 | 0.572323 | 0.001037 | 0.001290 | 0.001227 |
| string_view_compat_test.test | RUN | 0.292796 | 2.377223 | 1.125035 | 0.001002 | 0.001183 | 0.001124 |
| string_test.test | RUN | 1.361001 | 9.181324 | 6.279723 | 0.013850 | 0.012518 | 0.013043 |
| string_options_test.test | RUN | 0.244456 | 1.907997 | 0.912846 | 0.001142 | 0.001390 | 0.001315 |
| static_vector_test.test | RUN | 1.378980 | 7.652408 | 6.325843 | 0.001666 | 0.001603 | 0.001538 |
| static_vector_options_test.test | RUN | 0.167754 | 0.471068 | 0.544051 | 0.001245 | 0.001292 | 0.001200 |
| stable_vector_test.test | RUN | 3.235548 | 16.044757 | 12.294969 | 0.031349 | 0.032285 | 0.032899 |
| small_vector_test.test | RUN | 2.097516 | 11.103682 | 8.768013 | 0.002724 | 0.002423 | 0.003520 |
| small_vector_options_test.test | RUN | 0.297966 | 1.294762 | 1.146521 | 0.001349 | 0.001373 | 0.001277 |
| slist_test.test | RUN | 1.925788 | 9.955881 | 7.757634 | 0.022441 | 0.023049 | 0.022858 |
| set_test.test | RUN | 2.973207 | 18.561178 | 14.242241 | 0.014688 | 0.012553 | 0.013333 |
| segtor_test.test | RUN | 3.764871 | 20.315512 | 15.916261 | 0.729589 | 0.736380 | 0.719656 |
| segtor_options_test.test | RUN | 0.189539 | 0.566632 | 0.679746 | 0.001173 | 0.001353 | 0.001350 |
| scoped_allocator_usage_test.test | RUN | 0.685375 | 2.915092 | 2.593798 | 0.001146 | 0.001210 | 0.001155 |
| scoped_allocator_adaptor_test.test | RUN | 0.291916 | 0.807563 | 1.127176 | 0.001259 | 0.001164 | 0.001294 |
| resource_adaptor_test.test | RUN | 0.152068 | 0.492084 | 0.493658 | 0.001106 | 0.001337 | 0.001169 |
| polymorphic_allocator_test.test | RUN | 0.124865 | 0.379979 | 0.416570 | 0.001143 | 0.001126 | 0.001076 |
| pmr_vector_test.test | RUN | 0.072489 | 0.140256 | 0.211148 | 0.000385 | 0.000486 | 0.001076 |
| pmr_string_test.test | RUN | 0.142650 | 0.293284 | 0.395288 | 0.000481 | 0.000508 | 0.001081 |
| pmr_stable_vector_test.test | RUN | 0.163581 | 0.502224 | 0.580002 | 0.001119 | 0.001091 | 0.001119 |
| pmr_small_vector_test.test | RUN | 0.085476 | 0.193341 | 0.271169 | 0.001395 | 0.001215 | 0.001141 |
| pmr_slist_test.test | RUN | 0.130224 | 0.692715 | 0.578522 | 0.001199 | 0.001107 | 0.001051 |
| pmr_set_test.test | RUN | 0.140285 | 0.332934 | 0.431589 | 0.001095 | 0.001103 | 0.001057 |
| pmr_nest_test.test | RUN | 0.106419 | 0.227465 | 0.291037 | 0.001246 | 0.001140 | 0.001229 |
| pmr_map_test.test | RUN | 0.144880 | 0.342116 | 0.414441 | 0.001238 | 0.001179 | 0.001031 |
| pmr_list_test.test | RUN | 0.092683 | 0.212496 | 0.300579 | 0.001148 | 0.001046 | 0.001080 |
| pmr_hub_test.test | RUN | 0.131315 | 0.292226 | 0.363586 | 0.001202 | 0.001103 | 0.001026 |
| pmr_flat_set_test.test | RUN | 0.101674 | 0.230611 | 0.323097 | 0.001253 | 0.001273 | 0.001065 |
| pmr_flat_map_test.test | RUN | 0.123842 | 0.262243 | 0.364525 | 0.001135 | 0.001067 | 0.001114 |
| pmr_devector_test.test | RUN | 0.080386 | 0.239585 | 0.285373 | 0.001077 | 0.001033 | 0.001072 |
| pmr_deque_test.test | RUN | 0.078111 | 0.191127 | 0.266801 | 0.001082 | 0.001255 | 0.001040 |
| pair_test.test | RUN | 0.205095 | 0.452739 | 0.596283 | 0.001228 | 0.001193 | 0.001125 |
| null_iterators_test.test | RUN | 0.321670 | 0.903174 | 0.969200 | 0.001259 | 0.001348 | 0.001101 |
| node_handle_test.test | RUN | 0.141588 | 1.199093 | 0.420056 | 0.001193 | 0.001324 | 0.001158 |
| node_allocator_test.test | RUN | 2.183096 | 12.385007 | 9.667448 | 0.009308 | 0.008751 | 0.008905 |
| new_delete_resource_test.test | RUN | 0.174326 | 0.706853 | 0.568893 | 0.001623 | 0.001757 | 0.001629 |
| nest_test.test | RUN | 0.469901 | 3.325920 | 2.042660 | 0.001215 | 0.001173 | 0.001249 |
| nest_api_test.test | RUN | 0.786867 | 6.393877 | 4.054950 | 0.002298 | 0.002414 | 0.002350 |
| monotonic_buffer_resource_test.test | RUN | 0.172854 | 1.299542 | 0.570062 | 0.001166 | 0.001238 | 0.001082 |
| memory_resource_test.test | RUN | 0.103137 | 0.344412 | 0.257484 | 0.001219 | 0.001057 | 0.000984 |
| map_test.test | RUN | 4.065411 | 20.901304 | 20.086277 | 0.010695 | 0.010102 | 0.009753 |
| list_test.test | RUN | 2.054311 | 10.738292 | 8.281701 | 0.021682 | 0.022657 | 0.022204 |
| is_constructible_test.test | RUN | 0.067173 | 0.124668 | 0.190720 | 0.000533 | 0.000497 | 0.001136 |
| insert_vs_emplace_test.test | RUN | 0.206607 | 0.838619 | 1.119806 | 0.001230 | 0.001188 | 0.001113 |
| hub_uses_allocator_test.test | RUN | 0.227855 | 0.716655 | 0.774953 | 0.001107 | 0.001179 | 0.001222 |
| hub_stability_test.test | RUN | 0.514185 | 3.400562 | 2.838013 | 0.001362 | 0.001466 | 0.001460 |
| hub_sort_test.test | RUN | 0.325692 | 1.539135 | 1.382337 | 0.522215 | 0.538160 | 0.499494 |
| hub_pocxx_test.test | RUN | 0.291129 | 1.825241 | 0.991440 | 0.001367 | 0.001216 | 0.001136 |
| hub_new_extended_alignment_test.test | RUN | 0.155615 | 0.538868 | 0.525643 | 0.001207 | 0.001293 | 0.001112 |
| hub_exception_safety_test.test | RUN | 0.591162 | 4.330702 | 2.878449 | 0.058608 | 0.060616 | 0.058696 |
| hub_empty_sort_test.test | RUN | 0.179412 | 0.484791 | 0.596302 | 0.001057 | 0.001251 | 0.001158 |
| hub_api_test.test | RUN | 1.951841 | 16.995143 | 9.229714 | 0.003462 | 0.003106 | 0.003114 |
| global_resource_test.test | RUN | 0.095555 | 0.331703 | 0.308755 | 0.001170 | 0.001314 | 0.001107 |
| flat_tree_test.test | RUN | 3.771379 | 26.928230 | 17.622263 | 0.001202 | 0.001276 | 0.001118 |
| flat_set_test.test | RUN | 4.757565 | 33.767295 | 22.892425 | 0.007316 | 0.006699 | 0.006956 |
| flat_set_adaptor_test.test | RUN | 3.517423 | 29.652950 | 17.685097 | 0.007556 | 0.006841 | 0.007085 |
| flat_map_test.test | RUN | 7.629203 | 50.235813 | 37.693532 | 0.008549 | 0.007822 | 0.007515 |
| flat_map_adaptor_test.test | RUN | 4.795276 | 36.357387 | 26.324140 | 0.007752 | 0.007287 | 0.007303 |
| explicit_inst_vector_test.test | RUN | 0.745867 | 4.946242 | 3.968774 | 0.001132 | 0.001125 | 0.001157 |
| explicit_inst_string_test.test | RUN | 1.015363 | 8.788050 | 5.512808 | 0.001110 | 0.001104 | 0.001170 |
| explicit_inst_static_vector_test.test | RUN | 0.091043 | 0.319558 | 0.353571 | 0.001150 | 0.001101 | 0.001101 |
| explicit_inst_stable_vector_test.test | RUN | 0.617520 | 3.135480 | 2.528361 | 0.001134 | 0.001237 | 0.001240 |
| explicit_inst_small_vector_test.test | RUN | 0.513992 | 2.825576 | 2.283937 | 0.001008 | 0.001179 | 0.001185 |
| explicit_inst_slist_test.test | RUN | 0.379039 | 2.587556 | 1.802139 | 0.001211 | 0.001130 | 0.001114 |
| explicit_inst_set_test.test | RUN | 0.533249 | 2.938648 | 2.097007 | 0.001145 | 0.001169 | 0.001103 |
| explicit_inst_map_test.test | RUN | 0.582133 | 3.065358 | 2.265999 | 0.001258 | 0.001204 | 0.001033 |
| explicit_inst_list_test.test | RUN | 0.128247 | 0.708394 | 0.567961 | 0.001053 | 0.001140 | 0.001224 |
| explicit_inst_flat_set_test.test | RUN | 3.110825 | 22.228665 | 13.294842 | 0.001107 | 0.001281 | 0.001102 |
| explicit_inst_flat_map_test.test | RUN | 3.389078 | 23.454274 | 15.008578 | 0.001150 | 0.001131 | 0.001242 |
| explicit_inst_devector_test.test | RUN | 0.415542 | 2.803108 | 1.918499 | 0.001134 | 0.001221 | 0.001211 |
| explicit_inst_deque_test.test | RUN | 0.421190 | 3.002565 | 2.071337 | 0.001215 | 0.001270 | 0.001045 |
| devector_test.test | RUN | 6.122366 | 36.473156 | 24.603321 | 0.002997 | 0.002886 | 0.003864 |
| devector_options_test.test | RUN | 0.260161 | 1.686396 | 1.041136 | 0.001476 | 0.001364 | 0.001367 |
| deque_test.test | RUN | 3.621099 | 21.952712 | 17.451814 | 0.362341 | 0.359926 | 0.435068 |
| deque_options_test.test | RUN | 0.191894 | 0.585431 | 0.751246 | 0.001197 | 0.001268 | 0.001185 |
| copy_move_algo_test.test | RUN | 0.178066 | 0.728309 | 0.691190 | 0.001525 | 0.001316 | 0.001395 |
| common_iterator_test.test | RUN | 0.012278 | 0.035459 | 0.034863 | 0.000491 | 0.000475 | 0.001050 |
| boost_iterator_comp_test.test | RUN | 0.256786 | 0.847746 | 0.905690 | 0.001102 | 0.001273 | 0.001153 |
| allocator_traits_test.test | RUN | 0.150609 | 0.365649 | 0.471691 | 0.001193 | 0.001143 | 0.001261 |
| alloc_full_test.test | RUN | 0.173750 | 0.793882 | 0.668239 | 0.003808 | 0.003808 | 0.003916 |
| alloc_basic_test.test | RUN | 0.147954 | 0.559167 | 0.506127 | 0.001152 | 0.001267 | 0.001216 |
| adaptive_pool_test.test | RUN | 2.162447 | 8.968951 | 9.896594 | 0.008408 | 0.007744 | 0.012117 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 1.007×, 1.012× | 1.002× |
| clang | 1.066× | 1.068×, 1.065× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.009005s | 0.008083s | 0.009057s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000787s | 0.000814s | 0.000780s | byte equality observed |
| alloc_full_test.test | 8 | 0.002682s | 0.002683s | 0.002827s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000765s | 0.000756s | 0.000759s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000778s | 0.000771s | 0.000753s | byte equality observed |
| common_iterator_test.test | 10 | 0.000364s | 0.000363s | 0.000756s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001153s | 0.000911s | 0.000997s | byte equality observed |
| deque_options_test.test | 10 | 0.000823s | 0.000826s | 0.000782s | byte equality observed |
| deque_test.test | 1 | 0.370209s | 0.371406s | 0.442861s | byte equality observed |
| devector_options_test.test | 10 | 0.000878s | 0.000819s | 0.000829s | byte equality observed |
| devector_test.test | 5 | 0.002864s | 0.002771s | 0.003576s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000710s | 0.000721s | 0.000707s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000701s | 0.000703s | 0.000704s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000718s | 0.000711s | 0.000726s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000717s | 0.000722s | 0.000725s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000712s | 0.000708s | 0.000704s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000715s | 0.000718s | 0.000711s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000708s | 0.000712s | 0.000724s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000717s | 0.000692s | 0.000711s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000707s | 0.000698s | 0.000702s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000712s | 0.000698s | 0.000700s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000701s | 0.000677s | 0.000705s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000703s | 0.000699s | 0.000713s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000714s | 0.000692s | 0.000734s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005613s | 0.005308s | 0.005372s | byte equality observed |
| flat_map_test.test | 4 | 0.006117s | 0.005671s | 0.005460s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005471s | 0.004946s | 0.005270s | byte equality observed |
| flat_set_test.test | 4 | 0.005424s | 0.004778s | 0.005134s | byte equality observed |
| flat_tree_test.test | 10 | 0.000717s | 0.000688s | 0.000719s | byte equality observed |
| global_resource_test.test | 10 | 0.000742s | 0.000724s | 0.000738s | byte equality observed |
| hub_api_test.test | 8 | 0.002520s | 0.002206s | 0.002134s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000723s | 0.000700s | 0.000727s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.049416s | 0.052167s | 0.048790s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000732s | 0.000714s | 0.000726s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000752s | 0.000745s | 0.000742s | byte equality observed |
| hub_sort_test.test | 1 | 0.421812s | 0.431392s | 0.405945s | byte equality observed |
| hub_stability_test.test | 10 | 0.000954s | 0.000966s | 0.000951s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000730s | 0.000741s | 0.000750s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000764s | 0.000770s | 0.000752s | byte equality observed |
| is_constructible_test.test | 10 | 0.000348s | 0.000353s | 0.000704s | byte equality observed |
| list_test.test | 2 | 0.015296s | 0.015368s | 0.015759s | byte equality observed |
| map_test.test | 3 | 0.007517s | 0.007284s | 0.007161s | byte equality observed |
| memory_resource_test.test | 10 | 0.000750s | 0.000752s | 0.000733s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000758s | 0.000758s | 0.000764s | byte equality observed |
| nest_api_test.test | 10 | 0.001624s | 0.001630s | 0.001632s | byte equality observed |
| nest_test.test | 10 | 0.000783s | 0.000786s | 0.000780s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001110s | 0.001100s | 0.001081s | byte equality observed |
| node_allocator_test.test | 3 | 0.006545s | 0.006535s | 0.006587s | byte equality observed |
| node_handle_test.test | 10 | 0.000761s | 0.000743s | 0.000745s | byte equality observed |
| null_iterators_test.test | 10 | 0.000747s | 0.000750s | 0.000747s | byte equality observed |
| pair_test.test | 10 | 0.000747s | 0.000744s | 0.000736s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000719s | 0.000723s | 0.000727s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000734s | 0.000745s | 0.000725s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000741s | 0.000739s | 0.000715s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000736s | 0.000738s | 0.000724s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000720s | 0.000752s | 0.000729s | byte equality observed |
| pmr_list_test.test | 10 | 0.000723s | 0.000748s | 0.000728s | byte equality observed |
| pmr_map_test.test | 10 | 0.000729s | 0.000743s | 0.000734s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000725s | 0.000720s | 0.000739s | byte equality observed |
| pmr_set_test.test | 10 | 0.000730s | 0.000730s | 0.000730s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000726s | 0.000716s | 0.000716s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000719s | 0.000727s | 0.000713s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000735s | 0.000728s | 0.000748s | byte equality observed |
| pmr_string_test.test | 10 | 0.000353s | 0.000337s | 0.000761s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000355s | 0.000354s | 0.000792s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000742s | 0.000751s | 0.000775s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000758s | 0.000751s | 0.000788s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000752s | 0.000757s | 0.000778s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000760s | 0.000739s | 0.000828s | byte equality observed |
| segtor_options_test.test | 10 | 0.000791s | 0.000790s | 0.000804s | byte equality observed |
| segtor_test.test | 1 | 0.455479s | 0.464232s | 0.493075s | byte equality observed |
| set_test.test | 2 | 0.010605s | 0.009409s | 0.010239s | byte equality observed |
| slist_test.test | 2 | 0.016000s | 0.015805s | 0.015784s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000812s | 0.000790s | 0.000779s | byte equality observed |
| small_vector_test.test | 7 | 0.001659s | 0.001558s | 0.002729s | byte equality observed |
| stable_vector_test.test | 1 | 0.027453s | 0.027786s | 0.028240s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000782s | 0.000749s | 0.000753s | byte equality observed |
| static_vector_test.test | 10 | 0.001049s | 0.000960s | 0.001012s | byte equality observed |
| string_options_test.test | 10 | 0.000762s | 0.000762s | 0.000754s | byte equality observed |
| string_test.test | 3 | 0.009114s | 0.008874s | 0.009232s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000731s | 0.000754s | 0.000736s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000766s | 0.000763s | 0.000770s | byte equality observed |
| throw_exception_test.test | 10 | 0.000732s | 0.000717s | 0.000726s | byte equality observed |
| tree_test.test | 10 | 0.000724s | 0.000708s | 0.000713s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000756s | 0.000741s | 0.000775s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000730s | 0.000711s | 0.000733s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000344s | 0.000344s | 0.000706s | byte equality observed |
| vector_options_test.test | 10 | 0.000848s | 0.000828s | 0.000819s | byte equality observed |
| vector_test.test | 5 | 0.002934s | 0.002938s | 0.003862s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
