# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.673415 | 29.635936 | 23.413537 | 0.004468 | 0.004523 | 0.005812 |
| vector_options_test.test | RUN | 0.269535 | 1.246206 | 0.974955 | 0.001471 | 0.001373 | 0.001160 |
| uses_allocator_test.test | RUN | 0.044535 | 0.096298 | 0.122305 | 0.000549 | 0.000479 | 0.001028 |
| uses_allocator_construction_test.test | RUN | 0.139071 | 0.373720 | 0.407353 | 0.001233 | 0.001170 | 0.001067 |
| unsynchronized_pool_resource_test.test | RUN | 0.186551 | 1.189461 | 0.553589 | 0.001277 | 0.001333 | 0.001092 |
| tree_test.test | RUN | 0.823062 | 4.407642 | 3.352608 | 0.001476 | 0.001270 | 0.001075 |
| throw_exception_test.test | RUN | 0.099960 | 0.244968 | 0.290659 | 0.001177 | 0.001284 | 0.000891 |
| synchronized_pool_resource_test.test | RUN | 0.179099 | 1.191336 | 0.565110 | 0.001283 | 0.001243 | 0.001229 |
| string_view_compat_test.test | RUN | 0.265854 | 2.365668 | 1.117199 | 0.001323 | 0.001216 | 0.001082 |
| string_test.test | RUN | 1.278286 | 9.237926 | 6.185720 | 0.013550 | 0.012547 | 0.013102 |
| string_options_test.test | RUN | 0.254228 | 1.928439 | 0.913671 | 0.001334 | 0.001363 | 0.001128 |
| static_vector_test.test | RUN | 1.417061 | 7.703970 | 6.170551 | 0.001714 | 0.001540 | 0.001552 |
| static_vector_options_test.test | RUN | 0.170358 | 0.489067 | 0.533131 | 0.001217 | 0.001267 | 0.001171 |
| stable_vector_test.test | RUN | 3.279447 | 16.162571 | 11.962241 | 0.032198 | 0.032261 | 0.033005 |
| small_vector_test.test | RUN | 2.129462 | 11.260180 | 8.562055 | 0.002790 | 0.002590 | 0.003897 |
| small_vector_options_test.test | RUN | 0.307473 | 1.294993 | 1.127061 | 0.001358 | 0.001265 | 0.001231 |
| slist_test.test | RUN | 1.992818 | 10.150309 | 7.618473 | 0.023016 | 0.021761 | 0.022728 |
| set_test.test | RUN | 3.080045 | 18.895721 | 13.973721 | 0.013613 | 0.012905 | 0.013388 |
| segtor_test.test | RUN | 3.882991 | 20.745947 | 15.540856 | 0.717584 | 0.762761 | 0.713300 |
| segtor_options_test.test | RUN | 0.196673 | 0.565295 | 0.672534 | 0.001285 | 0.001421 | 0.001270 |
| scoped_allocator_usage_test.test | RUN | 0.709220 | 2.992963 | 2.557205 | 0.001290 | 0.001191 | 0.001030 |
| scoped_allocator_adaptor_test.test | RUN | 0.310167 | 0.826711 | 1.113063 | 0.001211 | 0.001306 | 0.000902 |
| resource_adaptor_test.test | RUN | 0.162783 | 0.485965 | 0.489099 | 0.001236 | 0.001225 | 0.001198 |
| polymorphic_allocator_test.test | RUN | 0.135110 | 0.389189 | 0.407615 | 0.001367 | 0.001330 | 0.001009 |
| pmr_vector_test.test | RUN | 0.074519 | 0.144294 | 0.208387 | 0.000491 | 0.000477 | 0.001070 |
| pmr_string_test.test | RUN | 0.146512 | 0.302535 | 0.391598 | 0.000566 | 0.000486 | 0.001074 |
| pmr_stable_vector_test.test | RUN | 0.168931 | 0.510584 | 0.581750 | 0.001246 | 0.001194 | 0.001034 |
| pmr_small_vector_test.test | RUN | 0.090250 | 0.201181 | 0.272024 | 0.001214 | 0.001230 | 0.000951 |
| pmr_slist_test.test | RUN | 0.132925 | 0.694449 | 0.595484 | 0.001127 | 0.001172 | 0.001071 |
| pmr_set_test.test | RUN | 0.144578 | 0.343849 | 0.424938 | 0.001164 | 0.001315 | 0.001190 |
| pmr_nest_test.test | RUN | 0.110242 | 0.224943 | 0.289723 | 0.001141 | 0.001332 | 0.001253 |
| pmr_map_test.test | RUN | 0.151627 | 0.354850 | 0.433389 | 0.001216 | 0.001192 | 0.001059 |
| pmr_list_test.test | RUN | 0.099282 | 0.214143 | 0.277071 | 0.001277 | 0.001097 | 0.001060 |
| pmr_hub_test.test | RUN | 0.140092 | 0.302146 | 0.351334 | 0.001208 | 0.001099 | 0.001247 |
| pmr_flat_set_test.test | RUN | 0.106929 | 0.233633 | 0.306062 | 0.001170 | 0.001252 | 0.001057 |
| pmr_flat_map_test.test | RUN | 0.129806 | 0.271845 | 0.357476 | 0.001386 | 0.001336 | 0.001086 |
| pmr_devector_test.test | RUN | 0.085223 | 0.239391 | 0.275107 | 0.001171 | 0.001069 | 0.001185 |
| pmr_deque_test.test | RUN | 0.083114 | 0.197099 | 0.272175 | 0.001144 | 0.001375 | 0.001207 |
| pair_test.test | RUN | 0.208397 | 0.473386 | 0.596985 | 0.001213 | 0.001177 | 0.001123 |
| null_iterators_test.test | RUN | 0.338792 | 0.929958 | 1.008855 | 0.001350 | 0.001413 | 0.001052 |
| node_handle_test.test | RUN | 0.146463 | 1.217949 | 0.420255 | 0.001352 | 0.001436 | 0.001113 |
| node_allocator_test.test | RUN | 2.234440 | 12.722576 | 9.626298 | 0.009236 | 0.009288 | 0.008908 |
| new_delete_resource_test.test | RUN | 0.175812 | 0.720119 | 0.574728 | 0.001900 | 0.001854 | 0.001717 |
| nest_test.test | RUN | 0.487695 | 3.413124 | 2.064283 | 0.001205 | 0.001366 | 0.001363 |
| nest_api_test.test | RUN | 0.810869 | 6.394454 | 3.893083 | 0.002454 | 0.002308 | 0.002294 |
| monotonic_buffer_resource_test.test | RUN | 0.183080 | 1.302523 | 0.596290 | 0.001307 | 0.001318 | 0.001093 |
| memory_resource_test.test | RUN | 0.106253 | 0.362994 | 0.343068 | 0.001365 | 0.001316 | 0.001102 |
| map_test.test | RUN | 4.203416 | 21.672071 | 19.687038 | 0.010875 | 0.010318 | 0.009740 |
| list_test.test | RUN | 2.143045 | 11.118515 | 8.377375 | 0.022714 | 0.022396 | 0.021876 |
| is_constructible_test.test | RUN | 0.064977 | 0.127375 | 0.187293 | 0.000516 | 0.000497 | 0.001160 |
| insert_vs_emplace_test.test | RUN | 0.218582 | 0.854157 | 1.106431 | 0.001389 | 0.001332 | 0.001147 |
| hub_uses_allocator_test.test | RUN | 0.237955 | 0.707388 | 0.778898 | 0.001174 | 0.001270 | 0.001223 |
| hub_stability_test.test | RUN | 0.525516 | 3.503949 | 2.863618 | 0.001726 | 0.001557 | 0.001331 |
| hub_sort_test.test | RUN | 0.334760 | 1.569022 | 1.325427 | 0.528482 | 0.534782 | 0.505920 |
| hub_pocxx_test.test | RUN | 0.290934 | 1.806589 | 0.981125 | 0.001216 | 0.001276 | 0.001066 |
| hub_new_extended_alignment_test.test | RUN | 0.166994 | 0.542698 | 0.505603 | 0.001381 | 0.001175 | 0.001043 |
| hub_exception_safety_test.test | RUN | 0.616707 | 4.370715 | 2.719299 | 0.069368 | 0.070953 | 0.057336 |
| hub_empty_sort_test.test | RUN | 0.190036 | 0.493083 | 0.610717 | 0.001448 | 0.001284 | 0.001145 |
| hub_api_test.test | RUN | 2.051466 | 17.681164 | 9.086431 | 0.003697 | 0.003289 | 0.003040 |
| global_resource_test.test | RUN | 0.103239 | 0.331862 | 0.312620 | 0.001307 | 0.001310 | 0.001133 |
| flat_tree_test.test | RUN | 3.927500 | 27.367227 | 17.338852 | 0.001388 | 0.001278 | 0.001157 |
| flat_set_test.test | RUN | 4.877110 | 34.260428 | 22.324620 | 0.007717 | 0.006559 | 0.006837 |
| flat_set_adaptor_test.test | RUN | 3.630587 | 30.164997 | 17.332294 | 0.007603 | 0.006780 | 0.006898 |
| flat_map_test.test | RUN | 7.797880 | 51.544168 | 36.359475 | 0.008652 | 0.007904 | 0.007457 |
| flat_map_adaptor_test.test | RUN | 4.938230 | 37.290384 | 25.186341 | 0.008086 | 0.007498 | 0.007145 |
| explicit_inst_vector_test.test | RUN | 0.788136 | 5.008215 | 3.949785 | 0.001171 | 0.001191 | 0.001243 |
| explicit_inst_string_test.test | RUN | 1.058530 | 8.934083 | 5.576633 | 0.001360 | 0.001302 | 0.001022 |
| explicit_inst_static_vector_test.test | RUN | 0.097143 | 0.319276 | 0.375625 | 0.001300 | 0.001297 | 0.001087 |
| explicit_inst_stable_vector_test.test | RUN | 0.623905 | 3.187703 | 2.548015 | 0.001348 | 0.001298 | 0.000969 |
| explicit_inst_small_vector_test.test | RUN | 0.519061 | 2.830903 | 2.269729 | 0.001223 | 0.001179 | 0.001223 |
| explicit_inst_slist_test.test | RUN | 0.397982 | 2.615627 | 1.752812 | 0.001191 | 0.001166 | 0.001085 |
| explicit_inst_set_test.test | RUN | 0.553877 | 2.994764 | 2.054149 | 0.001276 | 0.001181 | 0.001081 |
| explicit_inst_map_test.test | RUN | 0.612306 | 3.102545 | 2.274603 | 0.001423 | 0.001320 | 0.001100 |
| explicit_inst_list_test.test | RUN | 0.141534 | 0.719861 | 0.579391 | 0.001321 | 0.001096 | 0.001037 |
| explicit_inst_flat_set_test.test | RUN | 3.224314 | 22.674328 | 13.302106 | 0.001278 | 0.001226 | 0.001068 |
| explicit_inst_flat_map_test.test | RUN | 3.474330 | 23.926568 | 14.829178 | 0.001183 | 0.001208 | 0.001079 |
| explicit_inst_devector_test.test | RUN | 0.426311 | 2.833786 | 1.846186 | 0.001150 | 0.001284 | 0.001165 |
| explicit_inst_deque_test.test | RUN | 0.438396 | 3.107797 | 1.985155 | 0.001396 | 0.001245 | 0.001097 |
| devector_test.test | RUN | 6.241711 | 37.341714 | 26.361037 | 0.003094 | 0.003060 | 0.003652 |
| devector_options_test.test | RUN | 0.275557 | 1.670640 | 1.071257 | 0.001530 | 0.001386 | 0.001426 |
| deque_test.test | RUN | 3.842755 | 22.113005 | 16.341637 | 0.364445 | 0.360419 | 0.435057 |
| deque_options_test.test | RUN | 0.205107 | 0.598869 | 0.719890 | 0.001234 | 0.001358 | 0.001170 |
| copy_move_algo_test.test | RUN | 0.190225 | 0.705484 | 0.653675 | 0.001653 | 0.001279 | 0.001282 |
| common_iterator_test.test | RUN | 0.013365 | 0.036057 | 0.036216 | 0.000479 | 0.000474 | 0.001183 |
| boost_iterator_comp_test.test | RUN | 0.275969 | 0.865901 | 1.000561 | 0.001139 | 0.001374 | 0.001230 |
| allocator_traits_test.test | RUN | 0.157985 | 0.380549 | 0.458117 | 0.001191 | 0.001449 | 0.001072 |
| alloc_full_test.test | RUN | 0.182667 | 0.815004 | 0.685909 | 0.003870 | 0.004109 | 0.003870 |
| alloc_basic_test.test | RUN | 0.152700 | 0.568137 | 0.500330 | 0.001287 | 0.001222 | 0.001174 |
| adaptive_pool_test.test | RUN | 2.280762 | 9.182019 | 6.488780 | 0.008777 | 0.007912 | 0.008547 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004× | 1.001×, 1.006× | 0.994× |
| clang | 1.057× | 1.048×, 1.065× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008967s | 0.008164s | 0.008986s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000771s | 0.000793s | 0.000777s | byte equality observed |
| alloc_full_test.test | 8 | 0.002681s | 0.002654s | 0.002832s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000759s | 0.000751s | 0.000751s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000779s | 0.000758s | 0.000772s | byte equality observed |
| common_iterator_test.test | 10 | 0.000361s | 0.000359s | 0.000749s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001150s | 0.000885s | 0.000980s | byte equality observed |
| deque_options_test.test | 10 | 0.000820s | 0.000818s | 0.000793s | byte equality observed |
| deque_test.test | 1 | 0.373354s | 0.370927s | 0.444084s | byte equality observed |
| devector_options_test.test | 10 | 0.000863s | 0.000809s | 0.000813s | byte equality observed |
| devector_test.test | 6 | 0.002833s | 0.002756s | 0.003568s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000689s | 0.000693s | 0.000686s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000677s | 0.000686s | 0.000674s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000688s | 0.000694s | 0.000679s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000700s | 0.000704s | 0.000695s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000684s | 0.000696s | 0.000680s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000688s | 0.000704s | 0.000689s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000690s | 0.000702s | 0.000686s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000700s | 0.000696s | 0.000681s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000700s | 0.000699s | 0.000685s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000701s | 0.000699s | 0.000684s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000687s | 0.000705s | 0.000686s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000699s | 0.000697s | 0.000710s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000700s | 0.000703s | 0.000695s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005611s | 0.005284s | 0.005357s | byte equality observed |
| flat_map_test.test | 4 | 0.006089s | 0.005663s | 0.005454s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005450s | 0.004947s | 0.005267s | byte equality observed |
| flat_set_test.test | 4 | 0.005407s | 0.004774s | 0.005133s | byte equality observed |
| flat_tree_test.test | 10 | 0.000692s | 0.000700s | 0.000702s | byte equality observed |
| global_resource_test.test | 10 | 0.000724s | 0.000739s | 0.000731s | byte equality observed |
| hub_api_test.test | 8 | 0.002500s | 0.002210s | 0.002141s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000699s | 0.000707s | 0.000707s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.049785s | 0.051575s | 0.049731s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000734s | 0.000730s | 0.000713s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000743s | 0.000743s | 0.000725s | byte equality observed |
| hub_sort_test.test | 1 | 0.422604s | 0.429525s | 0.407425s | byte equality observed |
| hub_stability_test.test | 10 | 0.000954s | 0.000954s | 0.000951s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000731s | 0.000731s | 0.000728s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000748s | 0.000744s | 0.000749s | byte equality observed |
| is_constructible_test.test | 10 | 0.000344s | 0.000345s | 0.000705s | byte equality observed |
| list_test.test | 2 | 0.015282s | 0.015358s | 0.015839s | byte equality observed |
| map_test.test | 3 | 0.007512s | 0.007272s | 0.007156s | byte equality observed |
| memory_resource_test.test | 10 | 0.000737s | 0.000750s | 0.000729s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000741s | 0.000760s | 0.000740s | byte equality observed |
| nest_api_test.test | 10 | 0.001607s | 0.001631s | 0.001623s | byte equality observed |
| nest_test.test | 10 | 0.000765s | 0.000774s | 0.000771s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001104s | 0.001092s | 0.001093s | byte equality observed |
| node_allocator_test.test | 3 | 0.006549s | 0.006564s | 0.006620s | byte equality observed |
| node_handle_test.test | 10 | 0.000746s | 0.000749s | 0.000749s | byte equality observed |
| null_iterators_test.test | 10 | 0.000731s | 0.000721s | 0.000725s | byte equality observed |
| pair_test.test | 10 | 0.000734s | 0.000725s | 0.000724s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000717s | 0.000733s | 0.000711s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000714s | 0.000719s | 0.000716s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000712s | 0.000712s | 0.000731s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000718s | 0.000715s | 0.000721s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000717s | 0.000717s | 0.000719s | byte equality observed |
| pmr_list_test.test | 10 | 0.000710s | 0.000719s | 0.000721s | byte equality observed |
| pmr_map_test.test | 10 | 0.000719s | 0.000724s | 0.000727s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000715s | 0.000718s | 0.000727s | byte equality observed |
| pmr_set_test.test | 10 | 0.000720s | 0.000718s | 0.000722s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000718s | 0.000715s | 0.000724s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000726s | 0.000689s | 0.000734s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000720s | 0.000701s | 0.000773s | byte equality observed |
| pmr_string_test.test | 10 | 0.000349s | 0.000320s | 0.000733s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000351s | 0.000314s | 0.000768s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000736s | 0.000731s | 0.000759s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000743s | 0.000732s | 0.000807s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000747s | 0.000710s | 0.000829s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000747s | 0.000722s | 0.000808s | byte equality observed |
| segtor_options_test.test | 10 | 0.000795s | 0.000757s | 0.000795s | byte equality observed |
| segtor_test.test | 1 | 0.463575s | 0.465132s | 0.498398s | byte equality observed |
| set_test.test | 2 | 0.010586s | 0.009399s | 0.010239s | byte equality observed |
| slist_test.test | 2 | 0.015988s | 0.015776s | 0.015843s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000795s | 0.000796s | 0.000799s | byte equality observed |
| small_vector_test.test | 8 | 0.001650s | 0.001540s | 0.002699s | byte equality observed |
| stable_vector_test.test | 1 | 0.027404s | 0.027762s | 0.028231s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000760s | 0.000747s | 0.000752s | byte equality observed |
| static_vector_test.test | 10 | 0.001031s | 0.000959s | 0.000992s | byte equality observed |
| string_options_test.test | 10 | 0.000744s | 0.000757s | 0.000748s | byte equality observed |
| string_test.test | 3 | 0.009086s | 0.008852s | 0.009197s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000710s | 0.000729s | 0.000708s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000745s | 0.000753s | 0.000737s | byte equality observed |
| throw_exception_test.test | 10 | 0.000691s | 0.000707s | 0.000690s | byte equality observed |
| tree_test.test | 10 | 0.000684s | 0.000699s | 0.000696s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000744s | 0.000749s | 0.000745s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000689s | 0.000694s | 0.000705s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000299s | 0.000313s | 0.000672s | byte equality observed |
| vector_options_test.test | 10 | 0.000815s | 0.000809s | 0.000811s | byte equality observed |
| vector_test.test | 5 | 0.002909s | 0.002912s | 0.003878s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
