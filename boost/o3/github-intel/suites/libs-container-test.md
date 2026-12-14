# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.682831 | 30.267392 | 24.556379 | 0.004766 | 0.004489 | 0.005923 |
| vector_options_test.test | RUN | 0.269388 | 1.285838 | 0.979283 | 0.001379 | 0.001540 | 0.001379 |
| uses_allocator_test.test | RUN | 0.046103 | 0.099456 | 0.123849 | 0.000492 | 0.000515 | 0.001307 |
| uses_allocator_construction_test.test | RUN | 0.142034 | 0.383583 | 0.442153 | 0.001205 | 0.001342 | 0.001271 |
| unsynchronized_pool_resource_test.test | RUN | 0.188676 | 1.218550 | 0.565301 | 0.001260 | 0.001622 | 0.001301 |
| tree_test.test | RUN | 0.844682 | 4.515451 | 3.356356 | 0.001513 | 0.001261 | 0.001269 |
| throw_exception_test.test | RUN | 0.101965 | 0.242825 | 0.285150 | 0.001310 | 0.001254 | 0.001369 |
| synchronized_pool_resource_test.test | RUN | 0.189177 | 1.205198 | 0.579020 | 0.001310 | 0.001491 | 0.001358 |
| string_view_compat_test.test | RUN | 0.315759 | 2.441075 | 1.119215 | 0.001247 | 0.001394 | 0.001120 |
| string_test.test | RUN | 1.417491 | 9.463669 | 6.401465 | 0.013141 | 0.013132 | 0.013428 |
| string_options_test.test | RUN | 0.261150 | 1.962098 | 0.993262 | 0.001633 | 0.001487 | 0.001387 |
| static_vector_test.test | RUN | 1.443667 | 7.936709 | 6.452984 | 0.001980 | 0.001842 | 0.001788 |
| static_vector_options_test.test | RUN | 0.176238 | 0.499913 | 0.553306 | 0.001201 | 0.001545 | 0.001222 |
| stable_vector_test.test | RUN | 3.339552 | 16.641049 | 12.673038 | 0.031753 | 0.032226 | 0.033269 |
| small_vector_test.test | RUN | 2.149152 | 11.640641 | 9.080484 | 0.002986 | 0.002816 | 0.004644 |
| small_vector_options_test.test | RUN | 0.316285 | 1.357942 | 1.118704 | 0.001498 | 0.001568 | 0.001324 |
| slist_test.test | RUN | 2.021923 | 10.417668 | 8.033095 | 0.024209 | 0.022006 | 0.022229 |
| set_test.test | RUN | 3.098503 | 19.262514 | 14.486058 | 0.014915 | 0.012815 | 0.013754 |
| segtor_test.test | RUN | 3.876184 | 21.198832 | 16.083898 | 0.681722 | 0.751036 | 0.726185 |
| segtor_options_test.test | RUN | 0.199609 | 0.568144 | 0.677866 | 0.001334 | 0.001392 | 0.001209 |
| scoped_allocator_usage_test.test | RUN | 0.730589 | 3.094770 | 2.632868 | 0.001333 | 0.001376 | 0.001153 |
| scoped_allocator_adaptor_test.test | RUN | 0.308507 | 0.844279 | 1.134287 | 0.001347 | 0.001466 | 0.001130 |
| resource_adaptor_test.test | RUN | 0.163777 | 0.497599 | 0.501815 | 0.001328 | 0.001489 | 0.001335 |
| polymorphic_allocator_test.test | RUN | 0.137842 | 0.399586 | 0.417279 | 0.001207 | 0.001200 | 0.000879 |
| pmr_vector_test.test | RUN | 0.074676 | 0.148944 | 0.208878 | 0.000520 | 0.000530 | 0.001262 |
| pmr_string_test.test | RUN | 0.146857 | 0.311535 | 0.399262 | 0.000606 | 0.000554 | 0.001203 |
| pmr_stable_vector_test.test | RUN | 0.171698 | 0.519631 | 0.594519 | 0.001274 | 0.001386 | 0.000816 |
| pmr_small_vector_test.test | RUN | 0.091372 | 0.204658 | 0.280897 | 0.001251 | 0.001191 | 0.001230 |
| pmr_slist_test.test | RUN | 0.136000 | 0.714120 | 0.597440 | 0.001304 | 0.001192 | 0.001129 |
| pmr_set_test.test | RUN | 0.148071 | 0.345239 | 0.432443 | 0.001220 | 0.001190 | 0.001191 |
| pmr_nest_test.test | RUN | 0.110135 | 0.233937 | 0.286595 | 0.001055 | 0.001263 | 0.001278 |
| pmr_map_test.test | RUN | 0.153960 | 0.356698 | 0.442182 | 0.001142 | 0.001141 | 0.001197 |
| pmr_list_test.test | RUN | 0.098223 | 0.218629 | 0.286901 | 0.001167 | 0.001132 | 0.000908 |
| pmr_hub_test.test | RUN | 0.136809 | 0.306166 | 0.361152 | 0.001245 | 0.001125 | 0.001148 |
| pmr_flat_set_test.test | RUN | 0.107247 | 0.240831 | 0.316160 | 0.001125 | 0.001241 | 0.001131 |
| pmr_flat_map_test.test | RUN | 0.129179 | 0.277458 | 0.374364 | 0.001270 | 0.001136 | 0.001179 |
| pmr_devector_test.test | RUN | 0.085047 | 0.240900 | 0.280145 | 0.001305 | 0.001184 | 0.001121 |
| pmr_deque_test.test | RUN | 0.084003 | 0.205624 | 0.286145 | 0.001234 | 0.001322 | 0.001166 |
| pair_test.test | RUN | 0.210535 | 0.488470 | 0.608516 | 0.001286 | 0.001435 | 0.001315 |
| null_iterators_test.test | RUN | 0.305367 | 0.950810 | 1.038144 | 0.001160 | 0.001373 | 0.001220 |
| node_handle_test.test | RUN | 0.148792 | 1.208270 | 0.425463 | 0.001341 | 0.001398 | 0.001354 |
| node_allocator_test.test | RUN | 2.342120 | 12.798258 | 9.939054 | 0.009544 | 0.009738 | 0.009598 |
| new_delete_resource_test.test | RUN | 0.178749 | 0.718958 | 0.585123 | 0.002100 | 0.002030 | 0.001647 |
| nest_test.test | RUN | 0.463108 | 3.458588 | 2.078431 | 0.001390 | 0.001433 | 0.001260 |
| nest_api_test.test | RUN | 0.822737 | 6.621476 | 3.962667 | 0.002556 | 0.002521 | 0.002237 |
| monotonic_buffer_resource_test.test | RUN | 0.186134 | 1.315187 | 0.600616 | 0.001324 | 0.001447 | 0.001278 |
| memory_resource_test.test | RUN | 0.107256 | 0.364943 | 0.342444 | 0.001506 | 0.001327 | 0.001182 |
| map_test.test | RUN | 4.166150 | 21.894623 | 20.573058 | 0.010887 | 0.010493 | 0.009882 |
| list_test.test | RUN | 2.138818 | 11.259457 | 8.565943 | 0.021247 | 0.022723 | 0.022405 |
| is_constructible_test.test | RUN | 0.069736 | 0.129949 | 0.187694 | 0.000622 | 0.000536 | 0.001078 |
| insert_vs_emplace_test.test | RUN | 0.208957 | 0.847076 | 1.146596 | 0.001314 | 0.001429 | 0.001284 |
| hub_uses_allocator_test.test | RUN | 0.236429 | 0.735328 | 0.772872 | 0.001393 | 0.001333 | 0.001268 |
| hub_stability_test.test | RUN | 0.533861 | 3.479671 | 2.915059 | 0.001660 | 0.001555 | 0.001575 |
| hub_sort_test.test | RUN | 0.334581 | 1.566044 | 1.404904 | 0.542588 | 0.544708 | 0.510895 |
| hub_pocxx_test.test | RUN | 0.310231 | 1.858498 | 0.994991 | 0.001247 | 0.001382 | 0.001242 |
| hub_new_extended_alignment_test.test | RUN | 0.163628 | 0.534184 | 0.543730 | 0.001364 | 0.001220 | 0.001259 |
| hub_exception_safety_test.test | RUN | 0.611235 | 4.429809 | 2.933846 | 0.070255 | 0.072877 | 0.063346 |
| hub_empty_sort_test.test | RUN | 0.187570 | 0.508293 | 0.644523 | 0.001317 | 0.001382 | 0.001219 |
| hub_api_test.test | RUN | 2.040141 | 17.730367 | 9.111684 | 0.003689 | 0.003438 | 0.003123 |
| global_resource_test.test | RUN | 0.102739 | 0.342564 | 0.328485 | 0.001409 | 0.001528 | 0.001210 |
| flat_tree_test.test | RUN | 3.903752 | 27.967348 | 18.074853 | 0.001376 | 0.001351 | 0.001347 |
| flat_set_test.test | RUN | 4.896032 | 34.944804 | 23.016409 | 0.007553 | 0.006666 | 0.007040 |
| flat_set_adaptor_test.test | RUN | 3.598219 | 30.765756 | 18.026914 | 0.007702 | 0.007132 | 0.007201 |
| flat_map_test.test | RUN | 7.859285 | 52.645439 | 37.267788 | 0.008924 | 0.008112 | 0.007778 |
| flat_map_adaptor_test.test | RUN | 4.939120 | 38.081662 | 25.953761 | 0.008193 | 0.007616 | 0.007343 |
| explicit_inst_vector_test.test | RUN | 0.790053 | 5.078370 | 4.041187 | 0.001286 | 0.001278 | 0.001272 |
| explicit_inst_string_test.test | RUN | 1.056543 | 9.093623 | 5.690014 | 0.001232 | 0.001337 | 0.001260 |
| explicit_inst_static_vector_test.test | RUN | 0.097738 | 0.318014 | 0.377223 | 0.001293 | 0.001338 | 0.001169 |
| explicit_inst_stable_vector_test.test | RUN | 0.630539 | 3.216317 | 2.570196 | 0.001246 | 0.001450 | 0.001159 |
| explicit_inst_small_vector_test.test | RUN | 0.524183 | 2.863200 | 2.291771 | 0.001309 | 0.001400 | 0.001131 |
| explicit_inst_slist_test.test | RUN | 0.398749 | 2.640015 | 1.785354 | 0.001376 | 0.001450 | 0.001282 |
| explicit_inst_set_test.test | RUN | 0.556615 | 3.065798 | 2.076571 | 0.001339 | 0.001374 | 0.001098 |
| explicit_inst_map_test.test | RUN | 0.615125 | 3.196777 | 2.295111 | 0.001308 | 0.001160 | 0.001080 |
| explicit_inst_list_test.test | RUN | 0.138144 | 0.717779 | 0.575278 | 0.001334 | 0.001202 | 0.001064 |
| explicit_inst_flat_set_test.test | RUN | 3.199018 | 23.276637 | 13.617088 | 0.001256 | 0.001470 | 0.001190 |
| explicit_inst_flat_map_test.test | RUN | 3.473709 | 24.582990 | 15.107229 | 0.001256 | 0.001413 | 0.001103 |
| explicit_inst_devector_test.test | RUN | 0.431108 | 2.853442 | 1.880368 | 0.001357 | 0.001320 | 0.001073 |
| explicit_inst_deque_test.test | RUN | 0.439725 | 3.149326 | 2.034328 | 0.001236 | 0.001300 | 0.001126 |
| devector_test.test | RUN | 6.361109 | 36.801257 | 25.206798 | 0.003331 | 0.003198 | 0.003817 |
| devector_options_test.test | RUN | 0.271335 | 1.701529 | 1.107397 | 0.001565 | 0.001582 | 0.001372 |
| deque_test.test | RUN | 3.680853 | 23.031589 | 17.741099 | 0.363148 | 0.363714 | 0.443443 |
| deque_options_test.test | RUN | 0.205154 | 0.629051 | 0.760141 | 0.001265 | 0.001434 | 0.001304 |
| copy_move_algo_test.test | RUN | 0.193475 | 0.741091 | 0.698326 | 0.001691 | 0.001418 | 0.001414 |
| common_iterator_test.test | RUN | 0.013371 | 0.038453 | 0.036380 | 0.000547 | 0.000530 | 0.001132 |
| boost_iterator_comp_test.test | RUN | 0.278490 | 0.891869 | 0.975620 | 0.001292 | 0.001362 | 0.001300 |
| allocator_traits_test.test | RUN | 0.160343 | 0.387996 | 0.469818 | 0.001323 | 0.001278 | 0.001380 |
| alloc_full_test.test | RUN | 0.184676 | 0.836160 | 0.703775 | 0.004180 | 0.004096 | 0.004040 |
| alloc_basic_test.test | RUN | 0.155913 | 0.578020 | 0.522555 | 0.001318 | 0.001300 | 0.001228 |
| adaptive_pool_test.test | RUN | 2.286711 | 13.429020 | 10.004335 | 0.008787 | 0.012066 | 0.012385 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.022× | 1.028×, 1.016× | 0.998× |
| clang | 1.073× | 1.069×, 1.078× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.009065s | 0.008388s | 0.009042s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000799s | 0.000796s | 0.000814s | byte equality observed |
| alloc_full_test.test | 7 | 0.002722s | 0.002723s | 0.002884s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000755s | 0.000767s | 0.000762s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000781s | 0.000775s | 0.000796s | byte equality observed |
| common_iterator_test.test | 10 | 0.000368s | 0.000371s | 0.000765s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001161s | 0.000921s | 0.000992s | byte equality observed |
| deque_options_test.test | 10 | 0.000831s | 0.000832s | 0.000812s | byte equality observed |
| deque_test.test | 1 | 0.371706s | 0.373109s | 0.446903s | byte equality observed |
| devector_options_test.test | 10 | 0.000884s | 0.000838s | 0.000834s | byte equality observed |
| devector_test.test | 5 | 0.002897s | 0.002803s | 0.003618s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000711s | 0.000719s | 0.000708s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000709s | 0.000706s | 0.000701s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000706s | 0.000721s | 0.000697s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000719s | 0.000710s | 0.000694s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000709s | 0.000683s | 0.000703s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000718s | 0.000700s | 0.000709s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000723s | 0.000710s | 0.000711s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000717s | 0.000691s | 0.000742s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000718s | 0.000698s | 0.000739s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000720s | 0.000705s | 0.000708s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000707s | 0.000690s | 0.000698s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000708s | 0.000715s | 0.000718s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000718s | 0.000707s | 0.000719s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005688s | 0.005393s | 0.005454s | byte equality observed |
| flat_map_test.test | 4 | 0.006198s | 0.005744s | 0.005524s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005543s | 0.005049s | 0.005367s | byte equality observed |
| flat_set_test.test | 3 | 0.005486s | 0.004866s | 0.005264s | byte equality observed |
| flat_tree_test.test | 10 | 0.000719s | 0.000723s | 0.000742s | byte equality observed |
| global_resource_test.test | 10 | 0.000747s | 0.000762s | 0.000761s | byte equality observed |
| hub_api_test.test | 8 | 0.002545s | 0.002256s | 0.002184s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000737s | 0.000732s | 0.000726s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.053344s | 0.058303s | 0.056723s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000805s | 0.000804s | 0.000815s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000768s | 0.000762s | 0.000754s | byte equality observed |
| hub_sort_test.test | 1 | 0.431333s | 0.447833s | 0.419408s | byte equality observed |
| hub_stability_test.test | 10 | 0.000959s | 0.000960s | 0.001001s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000742s | 0.000742s | 0.000750s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000752s | 0.000745s | 0.000750s | byte equality observed |
| is_constructible_test.test | 10 | 0.000350s | 0.000320s | 0.000714s | byte equality observed |
| list_test.test | 2 | 0.015471s | 0.015621s | 0.016078s | byte equality observed |
| map_test.test | 3 | 0.007631s | 0.007384s | 0.007268s | byte equality observed |
| memory_resource_test.test | 10 | 0.000756s | 0.000754s | 0.000767s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000754s | 0.000764s | 0.000757s | byte equality observed |
| nest_api_test.test | 10 | 0.001630s | 0.001662s | 0.001651s | byte equality observed |
| nest_test.test | 10 | 0.000764s | 0.000783s | 0.000784s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001119s | 0.001129s | 0.001124s | byte equality observed |
| node_allocator_test.test | 3 | 0.006624s | 0.006671s | 0.006692s | byte equality observed |
| node_handle_test.test | 10 | 0.000765s | 0.000757s | 0.000771s | byte equality observed |
| null_iterators_test.test | 10 | 0.000755s | 0.000736s | 0.000737s | byte equality observed |
| pair_test.test | 10 | 0.000754s | 0.000752s | 0.000753s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000723s | 0.000740s | 0.000716s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000729s | 0.000734s | 0.000731s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000736s | 0.000730s | 0.000731s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000723s | 0.000723s | 0.000735s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000731s | 0.000734s | 0.000730s | byte equality observed |
| pmr_list_test.test | 10 | 0.000740s | 0.000743s | 0.000712s | byte equality observed |
| pmr_map_test.test | 10 | 0.000734s | 0.000736s | 0.000720s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000741s | 0.000741s | 0.000713s | byte equality observed |
| pmr_set_test.test | 10 | 0.000734s | 0.000741s | 0.000718s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000712s | 0.000728s | 0.000704s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000726s | 0.000742s | 0.000712s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000741s | 0.000753s | 0.000715s | byte equality observed |
| pmr_string_test.test | 10 | 0.000351s | 0.000361s | 0.000733s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000363s | 0.000351s | 0.000787s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000761s | 0.000777s | 0.000766s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000763s | 0.000759s | 0.000810s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000755s | 0.000752s | 0.000781s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000759s | 0.000760s | 0.000807s | byte equality observed |
| segtor_options_test.test | 10 | 0.000797s | 0.000798s | 0.000820s | byte equality observed |
| segtor_test.test | 1 | 0.456714s | 0.465848s | 0.499807s | byte equality observed |
| set_test.test | 2 | 0.010774s | 0.009628s | 0.010352s | byte equality observed |
| slist_test.test | 2 | 0.016330s | 0.016181s | 0.016157s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000846s | 0.000824s | 0.000848s | byte equality observed |
| small_vector_test.test | 7 | 0.001693s | 0.001606s | 0.002771s | byte equality observed |
| stable_vector_test.test | 1 | 0.027707s | 0.028170s | 0.028676s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000816s | 0.000780s | 0.000818s | byte equality observed |
| static_vector_test.test | 10 | 0.001059s | 0.000963s | 0.001025s | byte equality observed |
| string_options_test.test | 10 | 0.000763s | 0.000769s | 0.000769s | byte equality observed |
| string_test.test | 3 | 0.009204s | 0.008954s | 0.009344s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000734s | 0.000729s | 0.000734s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000768s | 0.000758s | 0.000779s | byte equality observed |
| throw_exception_test.test | 10 | 0.000721s | 0.000709s | 0.000713s | byte equality observed |
| tree_test.test | 10 | 0.000715s | 0.000717s | 0.000717s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000767s | 0.000772s | 0.000772s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000712s | 0.000721s | 0.000735s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000343s | 0.000349s | 0.000706s | byte equality observed |
| vector_options_test.test | 10 | 0.000843s | 0.000828s | 0.000834s | byte equality observed |
| vector_test.test | 5 | 0.002959s | 0.002977s | 0.003947s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
