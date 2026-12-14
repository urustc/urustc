# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.643878 | 30.041111 | 24.563261 | 0.004682 | 0.004216 | 0.006061 |
| vector_options_test.test | RUN | 0.268877 | 1.251707 | 1.002405 | 0.001373 | 0.001430 | 0.001377 |
| uses_allocator_test.test | RUN | 0.045324 | 0.098607 | 0.122471 | 0.000507 | 0.000465 | 0.001242 |
| uses_allocator_construction_test.test | RUN | 0.139185 | 0.375204 | 0.441994 | 0.001304 | 0.001276 | 0.001369 |
| unsynchronized_pool_resource_test.test | RUN | 0.187705 | 1.192379 | 0.576801 | 0.001239 | 0.001279 | 0.001198 |
| tree_test.test | RUN | 0.834821 | 4.426764 | 3.371797 | 0.001197 | 0.001144 | 0.001133 |
| throw_exception_test.test | RUN | 0.099947 | 0.242727 | 0.291141 | 0.001319 | 0.001164 | 0.001349 |
| synchronized_pool_resource_test.test | RUN | 0.180768 | 1.187910 | 0.583078 | 0.001269 | 0.001229 | 0.001458 |
| string_view_compat_test.test | RUN | 0.302994 | 2.396751 | 1.141145 | 0.001209 | 0.001435 | 0.001325 |
| string_test.test | RUN | 1.398822 | 9.237267 | 6.433589 | 0.014014 | 0.012474 | 0.013412 |
| string_options_test.test | RUN | 0.249335 | 1.935728 | 1.003777 | 0.001316 | 0.001380 | 0.001430 |
| static_vector_test.test | RUN | 1.412744 | 7.582997 | 6.561015 | 0.001834 | 0.001582 | 0.001872 |
| static_vector_options_test.test | RUN | 0.176195 | 0.475806 | 0.553351 | 0.001460 | 0.001245 | 0.001510 |
| stable_vector_test.test | RUN | 3.337735 | 16.241604 | 12.883420 | 0.031731 | 0.030893 | 0.033604 |
| small_vector_test.test | RUN | 2.147392 | 11.332073 | 9.050690 | 0.002797 | 0.002538 | 0.004338 |
| small_vector_options_test.test | RUN | 0.311355 | 1.296797 | 1.176935 | 0.001437 | 0.001388 | 0.001507 |
| slist_test.test | RUN | 1.984002 | 10.121510 | 8.081618 | 0.023612 | 0.022693 | 0.022860 |
| set_test.test | RUN | 3.067208 | 19.138974 | 14.564307 | 0.014816 | 0.012866 | 0.013533 |
| segtor_test.test | RUN | 3.843734 | 20.935881 | 16.183345 | 0.696711 | 0.749573 | 0.722128 |
| segtor_options_test.test | RUN | 0.198211 | 0.583402 | 0.696402 | 0.001371 | 0.001314 | 0.001417 |
| scoped_allocator_usage_test.test | RUN | 0.709127 | 3.022077 | 2.690918 | 0.001279 | 0.001304 | 0.001336 |
| scoped_allocator_adaptor_test.test | RUN | 0.298036 | 0.819510 | 1.152114 | 0.001300 | 0.001156 | 0.001400 |
| resource_adaptor_test.test | RUN | 0.160610 | 0.491099 | 0.514223 | 0.001166 | 0.001245 | 0.001215 |
| polymorphic_allocator_test.test | RUN | 0.133849 | 0.388615 | 0.425219 | 0.001303 | 0.001405 | 0.001391 |
| pmr_vector_test.test | RUN | 0.074777 | 0.145125 | 0.208830 | 0.000574 | 0.000557 | 0.001373 |
| pmr_string_test.test | RUN | 0.148719 | 0.299249 | 0.409220 | 0.000499 | 0.000529 | 0.001208 |
| pmr_stable_vector_test.test | RUN | 0.170839 | 0.511319 | 0.608412 | 0.001161 | 0.001168 | 0.001077 |
| pmr_small_vector_test.test | RUN | 0.090093 | 0.202911 | 0.276161 | 0.001270 | 0.001276 | 0.001132 |
| pmr_slist_test.test | RUN | 0.134815 | 0.705198 | 0.614994 | 0.001287 | 0.001315 | 0.001207 |
| pmr_set_test.test | RUN | 0.145263 | 0.344356 | 0.445635 | 0.001168 | 0.001342 | 0.001293 |
| pmr_nest_test.test | RUN | 0.114368 | 0.234397 | 0.303375 | 0.001147 | 0.001348 | 0.001204 |
| pmr_map_test.test | RUN | 0.151030 | 0.355695 | 0.448866 | 0.001264 | 0.001236 | 0.001316 |
| pmr_list_test.test | RUN | 0.101836 | 0.219540 | 0.287795 | 0.001408 | 0.001148 | 0.001342 |
| pmr_hub_test.test | RUN | 0.137063 | 0.301113 | 0.363402 | 0.001168 | 0.001113 | 0.001232 |
| pmr_flat_set_test.test | RUN | 0.104661 | 0.238983 | 0.319172 | 0.001346 | 0.001482 | 0.001299 |
| pmr_flat_map_test.test | RUN | 0.133042 | 0.272398 | 0.370723 | 0.001161 | 0.001262 | 0.001131 |
| pmr_devector_test.test | RUN | 0.084518 | 0.241431 | 0.282756 | 0.001324 | 0.001222 | 0.001188 |
| pmr_deque_test.test | RUN | 0.084874 | 0.198411 | 0.287656 | 0.001230 | 0.001234 | 0.001487 |
| pair_test.test | RUN | 0.208828 | 0.469123 | 0.631509 | 0.001122 | 0.001373 | 0.001389 |
| null_iterators_test.test | RUN | 0.330567 | 0.948095 | 1.062037 | 0.001168 | 0.001194 | 0.001181 |
| node_handle_test.test | RUN | 0.147306 | 1.208605 | 0.436693 | 0.001080 | 0.001404 | 0.001214 |
| node_allocator_test.test | RUN | 2.332838 | 12.761860 | 10.217312 | 0.009527 | 0.008680 | 0.009478 |
| new_delete_resource_test.test | RUN | 0.157114 | 0.724154 | 0.603996 | 0.001627 | 0.001882 | 0.001956 |
| nest_test.test | RUN | 0.489840 | 3.422392 | 2.129456 | 0.001282 | 0.001327 | 0.001390 |
| nest_api_test.test | RUN | 0.768384 | 6.595631 | 4.023987 | 0.002342 | 0.002445 | 0.002266 |
| monotonic_buffer_resource_test.test | RUN | 0.183778 | 1.336044 | 0.614178 | 0.001264 | 0.001380 | 0.001328 |
| memory_resource_test.test | RUN | 0.105522 | 0.366800 | 0.351613 | 0.001227 | 0.001390 | 0.001208 |
| map_test.test | RUN | 4.125300 | 21.413207 | 20.855843 | 0.010850 | 0.010050 | 0.009891 |
| list_test.test | RUN | 2.135808 | 11.124705 | 8.847853 | 0.022924 | 0.021989 | 0.022386 |
| is_constructible_test.test | RUN | 0.067696 | 0.120309 | 0.187525 | 0.000521 | 0.000600 | 0.001214 |
| insert_vs_emplace_test.test | RUN | 0.215121 | 0.864386 | 1.153883 | 0.001355 | 0.001203 | 0.001320 |
| hub_uses_allocator_test.test | RUN | 0.236788 | 0.738126 | 0.780271 | 0.001328 | 0.001280 | 0.001265 |
| hub_stability_test.test | RUN | 0.535133 | 3.441452 | 2.887198 | 0.001593 | 0.001461 | 0.001519 |
| hub_sort_test.test | RUN | 0.330037 | 1.569824 | 1.416141 | 0.535749 | 0.535650 | 0.510715 |
| hub_pocxx_test.test | RUN | 0.300945 | 1.829615 | 1.004534 | 0.001311 | 0.001286 | 0.001277 |
| hub_new_extended_alignment_test.test | RUN | 0.167035 | 0.541479 | 0.546197 | 0.001319 | 0.001280 | 0.001309 |
| hub_exception_safety_test.test | RUN | 0.606784 | 4.325493 | 2.827469 | 0.065862 | 0.063031 | 0.067865 |
| hub_empty_sort_test.test | RUN | 0.187244 | 0.492457 | 0.619974 | 0.001420 | 0.001360 | 0.001236 |
| hub_api_test.test | RUN | 2.036230 | 17.339283 | 9.485783 | 0.003486 | 0.003280 | 0.003108 |
| global_resource_test.test | RUN | 0.103213 | 0.326101 | 0.327558 | 0.001407 | 0.001212 | 0.001433 |
| flat_tree_test.test | RUN | 3.910961 | 27.242826 | 18.171183 | 0.001264 | 0.001247 | 0.001234 |
| flat_set_test.test | RUN | 4.831059 | 34.594327 | 23.200391 | 0.007627 | 0.006550 | 0.007033 |
| flat_set_adaptor_test.test | RUN | 3.589987 | 30.513316 | 18.426863 | 0.007592 | 0.007149 | 0.007192 |
| flat_map_test.test | RUN | 7.813329 | 51.351924 | 38.156850 | 0.008791 | 0.007929 | 0.007689 |
| flat_map_adaptor_test.test | RUN | 4.942222 | 37.239747 | 27.056196 | 0.007853 | 0.007425 | 0.007415 |
| explicit_inst_vector_test.test | RUN | 0.782165 | 5.078419 | 3.991261 | 0.001279 | 0.001293 | 0.001212 |
| explicit_inst_string_test.test | RUN | 1.051260 | 8.983942 | 5.613074 | 0.001211 | 0.001251 | 0.001328 |
| explicit_inst_static_vector_test.test | RUN | 0.100185 | 0.321734 | 0.361277 | 0.001216 | 0.001213 | 0.001266 |
| explicit_inst_stable_vector_test.test | RUN | 0.628843 | 3.202519 | 2.489418 | 0.001288 | 0.001212 | 0.001284 |
| explicit_inst_small_vector_test.test | RUN | 0.514525 | 2.885240 | 2.362494 | 0.001282 | 0.001270 | 0.001265 |
| explicit_inst_slist_test.test | RUN | 0.397380 | 2.624490 | 1.854326 | 0.001160 | 0.001360 | 0.001270 |
| explicit_inst_set_test.test | RUN | 0.554182 | 3.003998 | 2.103866 | 0.001409 | 0.001136 | 0.001261 |
| explicit_inst_map_test.test | RUN | 0.614881 | 3.155015 | 2.355992 | 0.001220 | 0.001173 | 0.001190 |
| explicit_inst_list_test.test | RUN | 0.139227 | 0.714824 | 0.575028 | 0.001174 | 0.001252 | 0.001338 |
| explicit_inst_flat_set_test.test | RUN | 3.204600 | 22.968943 | 13.684773 | 0.001230 | 0.001270 | 0.001141 |
| explicit_inst_flat_map_test.test | RUN | 3.430817 | 24.064708 | 15.593977 | 0.001094 | 0.001293 | 0.001169 |
| explicit_inst_devector_test.test | RUN | 0.426381 | 2.816442 | 1.943221 | 0.001211 | 0.001184 | 0.001196 |
| explicit_inst_deque_test.test | RUN | 0.443282 | 3.062303 | 2.110766 | 0.001248 | 0.001237 | 0.001136 |
| devector_test.test | RUN | 6.036458 | 37.586275 | 27.388301 | 0.003236 | 0.002947 | 0.003709 |
| devector_options_test.test | RUN | 0.276337 | 1.652235 | 1.060345 | 0.001501 | 0.001432 | 0.001393 |
| deque_test.test | RUN | 4.262875 | 22.323681 | 15.185077 | 0.364532 | 0.361393 | 0.436703 |
| deque_options_test.test | RUN | 0.198992 | 0.605488 | 0.739940 | 0.001422 | 0.001174 | 0.001238 |
| copy_move_algo_test.test | RUN | 0.190214 | 0.742907 | 0.609363 | 0.001542 | 0.001539 | 0.001452 |
| common_iterator_test.test | RUN | 0.013099 | 0.035597 | 0.035955 | 0.000481 | 0.000491 | 0.001086 |
| boost_iterator_comp_test.test | RUN | 0.275626 | 0.880177 | 1.034011 | 0.001352 | 0.001202 | 0.001270 |
| allocator_traits_test.test | RUN | 0.163232 | 0.376291 | 0.447156 | 0.001269 | 0.001077 | 0.001201 |
| alloc_full_test.test | RUN | 0.184359 | 0.813022 | 0.702338 | 0.004129 | 0.004014 | 0.004092 |
| alloc_basic_test.test | RUN | 0.153719 | 0.567987 | 0.512098 | 0.001308 | 0.001400 | 0.001212 |
| adaptive_pool_test.test | RUN | 1.975881 | 9.276226 | 9.916347 | 0.013380 | 0.007974 | 0.012379 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 1.003×, 1.011× | 1.004× |
| clang | 1.074× | 1.078×, 1.070× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.009024s | 0.008282s | 0.009154s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000826s | 0.000829s | 0.000824s | byte equality observed |
| alloc_full_test.test | 7 | 0.002789s | 0.002738s | 0.002925s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000767s | 0.000780s | 0.000766s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000811s | 0.000803s | 0.000813s | byte equality observed |
| common_iterator_test.test | 10 | 0.000380s | 0.000378s | 0.000779s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001176s | 0.000918s | 0.000989s | byte equality observed |
| deque_options_test.test | 10 | 0.000853s | 0.000848s | 0.000840s | byte equality observed |
| deque_test.test | 1 | 0.373475s | 0.372476s | 0.448179s | byte equality observed |
| devector_options_test.test | 10 | 0.000906s | 0.000850s | 0.000851s | byte equality observed |
| devector_test.test | 6 | 0.002912s | 0.002825s | 0.003673s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000733s | 0.000722s | 0.000734s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000730s | 0.000713s | 0.000738s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000733s | 0.000734s | 0.000750s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000745s | 0.000733s | 0.000741s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000728s | 0.000719s | 0.000725s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000730s | 0.000718s | 0.000733s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000738s | 0.000723s | 0.000742s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000742s | 0.000723s | 0.000722s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000739s | 0.000722s | 0.000723s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000739s | 0.000727s | 0.000735s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000734s | 0.000711s | 0.000718s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000732s | 0.000719s | 0.000729s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000734s | 0.000723s | 0.000748s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005738s | 0.005409s | 0.005488s | byte equality observed |
| flat_map_test.test | 4 | 0.006246s | 0.005750s | 0.005598s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005581s | 0.005024s | 0.005417s | byte equality observed |
| flat_set_test.test | 4 | 0.005513s | 0.004866s | 0.005283s | byte equality observed |
| flat_tree_test.test | 10 | 0.000749s | 0.000744s | 0.000748s | byte equality observed |
| global_resource_test.test | 10 | 0.000765s | 0.000750s | 0.000765s | byte equality observed |
| hub_api_test.test | 8 | 0.002566s | 0.002246s | 0.002218s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000745s | 0.000726s | 0.000761s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.057892s | 0.059429s | 0.060199s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000864s | 0.000828s | 0.000857s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000859s | 0.000782s | 0.000786s | byte equality observed |
| hub_sort_test.test | 1 | 0.439333s | 0.451597s | 0.430940s | byte equality observed |
| hub_stability_test.test | 10 | 0.000966s | 0.000975s | 0.001025s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000764s | 0.000748s | 0.000765s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000767s | 0.000776s | 0.000768s | byte equality observed |
| is_constructible_test.test | 10 | 0.000360s | 0.000354s | 0.000719s | byte equality observed |
| list_test.test | 2 | 0.015678s | 0.015589s | 0.016166s | byte equality observed |
| map_test.test | 3 | 0.007720s | 0.007366s | 0.007371s | byte equality observed |
| memory_resource_test.test | 10 | 0.000791s | 0.000770s | 0.000761s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000777s | 0.000779s | 0.000767s | byte equality observed |
| nest_api_test.test | 10 | 0.001650s | 0.001643s | 0.001645s | byte equality observed |
| nest_test.test | 10 | 0.000794s | 0.000794s | 0.000779s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001172s | 0.001114s | 0.001168s | byte equality observed |
| node_allocator_test.test | 3 | 0.006703s | 0.006644s | 0.006859s | byte equality observed |
| node_handle_test.test | 10 | 0.000777s | 0.000765s | 0.000758s | byte equality observed |
| null_iterators_test.test | 10 | 0.000757s | 0.000746s | 0.000752s | byte equality observed |
| pair_test.test | 10 | 0.000753s | 0.000742s | 0.000756s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000747s | 0.000736s | 0.000737s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000752s | 0.000732s | 0.000751s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000744s | 0.000723s | 0.000752s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000744s | 0.000737s | 0.000756s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000752s | 0.000742s | 0.000727s | byte equality observed |
| pmr_list_test.test | 10 | 0.000735s | 0.000724s | 0.000740s | byte equality observed |
| pmr_map_test.test | 10 | 0.000731s | 0.000722s | 0.000737s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000748s | 0.000745s | 0.000737s | byte equality observed |
| pmr_set_test.test | 10 | 0.000748s | 0.000731s | 0.000738s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000747s | 0.000736s | 0.000735s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000734s | 0.000729s | 0.000741s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000744s | 0.000728s | 0.000737s | byte equality observed |
| pmr_string_test.test | 10 | 0.000370s | 0.000359s | 0.000763s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000360s | 0.000364s | 0.000756s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000789s | 0.000769s | 0.000750s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000778s | 0.000770s | 0.000806s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000770s | 0.000750s | 0.000810s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000773s | 0.000762s | 0.000809s | byte equality observed |
| segtor_options_test.test | 10 | 0.000818s | 0.000803s | 0.000810s | byte equality observed |
| segtor_test.test | 1 | 0.456491s | 0.465178s | 0.499368s | byte equality observed |
| set_test.test | 2 | 0.010890s | 0.009669s | 0.010461s | byte equality observed |
| slist_test.test | 2 | 0.016630s | 0.016146s | 0.016409s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000875s | 0.000828s | 0.000895s | byte equality observed |
| small_vector_test.test | 7 | 0.001715s | 0.001589s | 0.002788s | byte equality observed |
| stable_vector_test.test | 1 | 0.027782s | 0.028166s | 0.028884s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000856s | 0.000789s | 0.000856s | byte equality observed |
| static_vector_test.test | 10 | 0.001086s | 0.000988s | 0.001041s | byte equality observed |
| string_options_test.test | 10 | 0.000795s | 0.000799s | 0.000796s | byte equality observed |
| string_test.test | 3 | 0.009274s | 0.008990s | 0.009430s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000763s | 0.000764s | 0.000771s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000794s | 0.000781s | 0.000791s | byte equality observed |
| throw_exception_test.test | 10 | 0.000751s | 0.000727s | 0.000744s | byte equality observed |
| tree_test.test | 10 | 0.000731s | 0.000752s | 0.000753s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000777s | 0.000793s | 0.000783s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000720s | 0.000754s | 0.000745s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000346s | 0.000360s | 0.000727s | byte equality observed |
| vector_options_test.test | 10 | 0.000858s | 0.000861s | 0.000890s | byte equality observed |
| vector_test.test | 5 | 0.002995s | 0.002991s | 0.003975s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
