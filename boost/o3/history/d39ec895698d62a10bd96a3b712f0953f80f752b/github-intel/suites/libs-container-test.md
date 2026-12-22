# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.488524 | 29.703141 | 24.583811 | 0.004572 | 0.004451 | 0.006091 |
| vector_options_test.test | RUN | 0.290030 | 1.305913 | 0.991260 | 0.001585 | 0.001441 | 0.001367 |
| uses_allocator_test.test | RUN | 0.045906 | 0.097457 | 0.126383 | 0.000654 | 0.000506 | 0.001264 |
| uses_allocator_construction_test.test | RUN | 0.138549 | 0.378006 | 0.454046 | 0.001146 | 0.001229 | 0.001177 |
| unsynchronized_pool_resource_test.test | RUN | 0.190243 | 1.200772 | 0.586929 | 0.001563 | 0.001300 | 0.001393 |
| tree_test.test | RUN | 0.867465 | 4.378842 | 3.464732 | 0.001334 | 0.001324 | 0.001371 |
| throw_exception_test.test | RUN | 0.100600 | 0.230624 | 0.298399 | 0.001471 | 0.001269 | 0.001620 |
| synchronized_pool_resource_test.test | RUN | 0.191093 | 1.195961 | 0.584620 | 0.001469 | 0.001446 | 0.001442 |
| string_view_compat_test.test | RUN | 0.332652 | 2.434271 | 1.146534 | 0.001367 | 0.001415 | 0.001208 |
| string_test.test | RUN | 1.718719 | 9.273288 | 6.389247 | 0.013885 | 0.012708 | 0.013284 |
| string_options_test.test | RUN | 0.267253 | 1.918267 | 1.024418 | 0.001400 | 0.001204 | 0.001435 |
| static_vector_test.test | RUN | 1.561731 | 7.709816 | 6.565947 | 0.001828 | 0.001567 | 0.001824 |
| static_vector_options_test.test | RUN | 0.182489 | 0.471376 | 0.553041 | 0.001516 | 0.001202 | 0.001435 |
| stable_vector_test.test | RUN | 3.795558 | 16.487189 | 12.622866 | 0.031843 | 0.032310 | 0.033227 |
| small_vector_test.test | RUN | 2.595778 | 11.266582 | 9.242842 | 0.002925 | 0.002653 | 0.004397 |
| small_vector_options_test.test | RUN | 0.317388 | 1.317314 | 1.152155 | 0.001346 | 0.001268 | 0.001412 |
| slist_test.test | RUN | 2.182897 | 10.353001 | 8.157516 | 0.021862 | 0.022202 | 0.022823 |
| set_test.test | RUN | 3.197012 | 19.126760 | 14.506011 | 0.014972 | 0.012744 | 0.013674 |
| segtor_test.test | RUN | 4.717917 | 20.936289 | 16.398505 | 0.695814 | 0.743628 | 0.715008 |
| segtor_options_test.test | RUN | 0.219204 | 0.615233 | 0.718467 | 0.001494 | 0.001445 | 0.001461 |
| scoped_allocator_usage_test.test | RUN | 0.747808 | 3.059668 | 2.744372 | 0.001321 | 0.001368 | 0.001240 |
| scoped_allocator_adaptor_test.test | RUN | 0.348500 | 0.842697 | 1.120740 | 0.001245 | 0.001252 | 0.001232 |
| resource_adaptor_test.test | RUN | 0.161686 | 0.496856 | 0.518121 | 0.001358 | 0.001428 | 0.001190 |
| polymorphic_allocator_test.test | RUN | 0.140013 | 0.398627 | 0.428754 | 0.001266 | 0.001304 | 0.001276 |
| pmr_vector_test.test | RUN | 0.074485 | 0.144690 | 0.227369 | 0.000552 | 0.000514 | 0.001192 |
| pmr_string_test.test | RUN | 0.150963 | 0.311473 | 0.420792 | 0.000519 | 0.000513 | 0.001149 |
| pmr_stable_vector_test.test | RUN | 0.174194 | 0.514278 | 0.594561 | 0.001245 | 0.001316 | 0.001072 |
| pmr_small_vector_test.test | RUN | 0.092385 | 0.200288 | 0.278463 | 0.001299 | 0.001286 | 0.001099 |
| pmr_slist_test.test | RUN | 0.137736 | 0.704638 | 0.599769 | 0.001325 | 0.001242 | 0.001178 |
| pmr_set_test.test | RUN | 0.144447 | 0.342842 | 0.435454 | 0.001270 | 0.001280 | 0.001142 |
| pmr_nest_test.test | RUN | 0.113951 | 0.238669 | 0.308990 | 0.001387 | 0.001273 | 0.001194 |
| pmr_map_test.test | RUN | 0.152934 | 0.359058 | 0.426486 | 0.001304 | 0.001192 | 0.001160 |
| pmr_list_test.test | RUN | 0.100295 | 0.216952 | 0.289427 | 0.001425 | 0.001090 | 0.001097 |
| pmr_hub_test.test | RUN | 0.136572 | 0.298714 | 0.359323 | 0.001320 | 0.001263 | 0.001180 |
| pmr_flat_set_test.test | RUN | 0.108010 | 0.235755 | 0.307853 | 0.001211 | 0.001017 | 0.001090 |
| pmr_flat_map_test.test | RUN | 0.130715 | 0.269564 | 0.358010 | 0.001304 | 0.001166 | 0.001126 |
| pmr_devector_test.test | RUN | 0.087595 | 0.240941 | 0.272368 | 0.001318 | 0.001347 | 0.001120 |
| pmr_deque_test.test | RUN | 0.085504 | 0.198751 | 0.274733 | 0.001321 | 0.001381 | 0.001174 |
| pair_test.test | RUN | 0.219273 | 0.476812 | 0.599271 | 0.001230 | 0.001447 | 0.001247 |
| null_iterators_test.test | RUN | 0.340588 | 0.938245 | 1.026241 | 0.001410 | 0.001360 | 0.001189 |
| node_handle_test.test | RUN | 0.155470 | 1.237729 | 0.423850 | 0.001335 | 0.001437 | 0.001043 |
| node_allocator_test.test | RUN | 2.715816 | 12.807231 | 9.741130 | 0.009597 | 0.009372 | 0.008058 |
| new_delete_resource_test.test | RUN | 0.185268 | 0.722682 | 0.578434 | 0.002056 | 0.001807 | 0.001709 |
| nest_test.test | RUN | 0.498512 | 3.392075 | 2.120614 | 0.001579 | 0.001295 | 0.001258 |
| nest_api_test.test | RUN | 0.918873 | 6.551858 | 4.071911 | 0.002415 | 0.002418 | 0.002246 |
| monotonic_buffer_resource_test.test | RUN | 0.161571 | 1.308217 | 0.577895 | 0.001315 | 0.001319 | 0.001039 |
| memory_resource_test.test | RUN | 0.094885 | 0.348092 | 0.259995 | 0.001108 | 0.001079 | 0.001001 |
| map_test.test | RUN | 4.632436 | 21.307416 | 20.437072 | 0.010746 | 0.010088 | 0.009655 |
| list_test.test | RUN | 2.388112 | 10.872519 | 8.490890 | 0.021034 | 0.022464 | 0.022195 |
| is_constructible_test.test | RUN | 0.067159 | 0.127985 | 0.185349 | 0.000656 | 0.000499 | 0.001137 |
| insert_vs_emplace_test.test | RUN | 0.238716 | 0.857073 | 1.159390 | 0.001480 | 0.001287 | 0.001287 |
| hub_uses_allocator_test.test | RUN | 0.253116 | 0.734161 | 0.766019 | 0.001256 | 0.001354 | 0.001234 |
| hub_stability_test.test | RUN | 0.536068 | 3.491045 | 2.872425 | 0.001680 | 0.001573 | 0.001510 |
| hub_sort_test.test | RUN | 0.335382 | 1.559740 | 1.381860 | 0.548511 | 0.544032 | 0.503446 |
| hub_pocxx_test.test | RUN | 0.322958 | 1.854743 | 0.993846 | 0.001346 | 0.001275 | 0.001140 |
| hub_new_extended_alignment_test.test | RUN | 0.170513 | 0.552425 | 0.523860 | 0.001325 | 0.001313 | 0.001252 |
| hub_exception_safety_test.test | RUN | 0.770775 | 4.342809 | 2.929578 | 0.069291 | 0.065195 | 0.068040 |
| hub_empty_sort_test.test | RUN | 0.192567 | 0.486245 | 0.629124 | 0.001317 | 0.001251 | 0.001293 |
| hub_api_test.test | RUN | 2.371628 | 17.374005 | 9.263482 | 0.003382 | 0.003286 | 0.003062 |
| global_resource_test.test | RUN | 0.106188 | 0.334046 | 0.308493 | 0.001281 | 0.001192 | 0.001270 |
| flat_tree_test.test | RUN | 4.432419 | 27.367494 | 17.752463 | 0.001406 | 0.001269 | 0.001326 |
| flat_set_test.test | RUN | 5.362299 | 34.609321 | 22.949034 | 0.007791 | 0.006798 | 0.007075 |
| flat_set_adaptor_test.test | RUN | 4.144010 | 30.369989 | 17.721864 | 0.007790 | 0.006489 | 0.007295 |
| flat_map_test.test | RUN | 8.655165 | 51.328342 | 37.546333 | 0.008908 | 0.008017 | 0.007552 |
| flat_map_adaptor_test.test | RUN | 5.840465 | 37.129471 | 26.269311 | 0.008136 | 0.007405 | 0.007334 |
| explicit_inst_vector_test.test | RUN | 0.821514 | 5.058682 | 3.995944 | 0.001378 | 0.001190 | 0.001217 |
| explicit_inst_string_test.test | RUN | 1.165085 | 9.020417 | 5.671753 | 0.001389 | 0.001167 | 0.001285 |
| explicit_inst_static_vector_test.test | RUN | 0.099443 | 0.329738 | 0.378811 | 0.001361 | 0.001186 | 0.001276 |
| explicit_inst_stable_vector_test.test | RUN | 0.689145 | 3.197340 | 2.580954 | 0.001286 | 0.001266 | 0.001156 |
| explicit_inst_small_vector_test.test | RUN | 0.560568 | 2.893292 | 2.314354 | 0.001294 | 0.001189 | 0.001356 |
| explicit_inst_slist_test.test | RUN | 0.416826 | 2.614457 | 1.787687 | 0.001468 | 0.001200 | 0.001174 |
| explicit_inst_set_test.test | RUN | 0.594315 | 2.979758 | 2.110398 | 0.001440 | 0.001308 | 0.001323 |
| explicit_inst_map_test.test | RUN | 0.639150 | 3.137452 | 2.328403 | 0.001345 | 0.001308 | 0.001080 |
| explicit_inst_list_test.test | RUN | 0.144175 | 0.730485 | 0.593634 | 0.001508 | 0.001174 | 0.001200 |
| explicit_inst_flat_set_test.test | RUN | 3.692894 | 23.210569 | 13.498304 | 0.001283 | 0.001247 | 0.001110 |
| explicit_inst_flat_map_test.test | RUN | 4.063709 | 23.904413 | 15.146031 | 0.001346 | 0.001203 | 0.001137 |
| explicit_inst_devector_test.test | RUN | 0.479170 | 2.815833 | 1.898911 | 0.001359 | 0.001173 | 0.001203 |
| explicit_inst_deque_test.test | RUN | 0.457634 | 3.049371 | 2.042568 | 0.001322 | 0.001264 | 0.001278 |
| devector_test.test | RUN | 6.924139 | 34.479611 | 27.097328 | 0.003273 | 0.003015 | 0.003738 |
| devector_options_test.test | RUN | 0.288095 | 1.679771 | 1.099853 | 0.001720 | 0.001444 | 0.001514 |
| deque_test.test | RUN | 5.103771 | 23.891181 | 16.643910 | 0.407185 | 0.361692 | 0.437215 |
| deque_options_test.test | RUN | 0.224459 | 0.585812 | 0.736677 | 0.001394 | 0.001206 | 0.001282 |
| copy_move_algo_test.test | RUN | 0.211747 | 0.738540 | 0.690301 | 0.001800 | 0.001412 | 0.001490 |
| common_iterator_test.test | RUN | 0.013834 | 0.035617 | 0.040137 | 0.000494 | 0.000528 | 0.000822 |
| boost_iterator_comp_test.test | RUN | 0.292021 | 0.864892 | 1.027729 | 0.001374 | 0.001261 | 0.001272 |
| allocator_traits_test.test | RUN | 0.164671 | 0.370378 | 0.478346 | 0.001177 | 0.001305 | 0.001329 |
| alloc_full_test.test | RUN | 0.186035 | 0.808874 | 0.702791 | 0.004083 | 0.003976 | 0.004085 |
| alloc_basic_test.test | RUN | 0.160354 | 0.574818 | 0.507092 | 0.001394 | 0.001339 | 0.001423 |
| adaptive_pool_test.test | RUN | 2.586066 | 13.462419 | 6.634383 | 0.008894 | 0.011101 | 0.009020 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 1.014×, 1.005× | 0.999× |
| clang | 1.068× | 1.066×, 1.070× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008970s | 0.008123s | 0.009121s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000797s | 0.000815s | 0.000791s | byte equality observed |
| alloc_full_test.test | 7 | 0.002681s | 0.002668s | 0.002898s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000766s | 0.000755s | 0.000767s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000796s | 0.000784s | 0.000795s | byte equality observed |
| common_iterator_test.test | 10 | 0.000368s | 0.000369s | 0.000756s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001165s | 0.000879s | 0.000989s | byte equality observed |
| deque_options_test.test | 10 | 0.000825s | 0.000847s | 0.000833s | byte equality observed |
| deque_test.test | 1 | 0.370573s | 0.372084s | 0.445521s | byte equality observed |
| devector_options_test.test | 10 | 0.000888s | 0.000831s | 0.000846s | byte equality observed |
| devector_test.test | 5 | 0.002879s | 0.002773s | 0.003619s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000717s | 0.000710s | 0.000718s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000714s | 0.000685s | 0.000712s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000724s | 0.000713s | 0.000719s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000714s | 0.000715s | 0.000715s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000712s | 0.000689s | 0.000727s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000716s | 0.000701s | 0.000717s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000721s | 0.000694s | 0.000723s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000712s | 0.000699s | 0.000715s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000718s | 0.000694s | 0.000723s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000724s | 0.000695s | 0.000721s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000712s | 0.000698s | 0.000716s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000720s | 0.000708s | 0.000731s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000722s | 0.000697s | 0.000728s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005688s | 0.005336s | 0.005454s | byte equality observed |
| flat_map_test.test | 4 | 0.006167s | 0.005668s | 0.005572s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005550s | 0.004982s | 0.005367s | byte equality observed |
| flat_set_test.test | 4 | 0.005433s | 0.004799s | 0.005202s | byte equality observed |
| flat_tree_test.test | 10 | 0.000722s | 0.000718s | 0.000738s | byte equality observed |
| global_resource_test.test | 10 | 0.000743s | 0.000732s | 0.000758s | byte equality observed |
| hub_api_test.test | 8 | 0.002376s | 0.002211s | 0.002179s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000722s | 0.000721s | 0.000734s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.052497s | 0.055023s | 0.055180s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000776s | 0.000757s | 0.000807s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000762s | 0.000747s | 0.000776s | byte equality observed |
| hub_sort_test.test | 1 | 0.430937s | 0.438838s | 0.422449s | byte equality observed |
| hub_stability_test.test | 10 | 0.000954s | 0.000971s | 0.001020s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000751s | 0.000756s | 0.000737s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000755s | 0.000761s | 0.000787s | byte equality observed |
| is_constructible_test.test | 10 | 0.000351s | 0.000350s | 0.000742s | byte equality observed |
| list_test.test | 2 | 0.015371s | 0.015465s | 0.016330s | byte equality observed |
| map_test.test | 3 | 0.007565s | 0.007305s | 0.007283s | byte equality observed |
| memory_resource_test.test | 10 | 0.000762s | 0.000760s | 0.000770s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000752s | 0.000757s | 0.000775s | byte equality observed |
| nest_api_test.test | 10 | 0.001648s | 0.001637s | 0.001659s | byte equality observed |
| nest_test.test | 10 | 0.000760s | 0.000783s | 0.000780s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001131s | 0.001133s | 0.001161s | byte equality observed |
| node_allocator_test.test | 3 | 0.006602s | 0.006596s | 0.006766s | byte equality observed |
| node_handle_test.test | 10 | 0.000748s | 0.000765s | 0.000763s | byte equality observed |
| null_iterators_test.test | 10 | 0.000753s | 0.000740s | 0.000761s | byte equality observed |
| pair_test.test | 10 | 0.000749s | 0.000740s | 0.000754s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000713s | 0.000743s | 0.000739s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000721s | 0.000733s | 0.000744s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000735s | 0.000734s | 0.000735s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000724s | 0.000741s | 0.000718s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000720s | 0.000732s | 0.000748s | byte equality observed |
| pmr_list_test.test | 10 | 0.000724s | 0.000740s | 0.000746s | byte equality observed |
| pmr_map_test.test | 10 | 0.000707s | 0.000738s | 0.000742s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000713s | 0.000732s | 0.000748s | byte equality observed |
| pmr_set_test.test | 10 | 0.000706s | 0.000738s | 0.000741s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000707s | 0.000743s | 0.000733s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000714s | 0.000712s | 0.000737s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000722s | 0.000737s | 0.000746s | byte equality observed |
| pmr_string_test.test | 10 | 0.000356s | 0.000354s | 0.000768s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000353s | 0.000353s | 0.000796s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000763s | 0.000763s | 0.000791s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000757s | 0.000758s | 0.000822s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000767s | 0.000744s | 0.000842s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000750s | 0.000753s | 0.000826s | byte equality observed |
| segtor_options_test.test | 10 | 0.000800s | 0.000789s | 0.000827s | byte equality observed |
| segtor_test.test | 1 | 0.460229s | 0.461926s | 0.495030s | byte equality observed |
| set_test.test | 2 | 0.010734s | 0.009476s | 0.010404s | byte equality observed |
| slist_test.test | 2 | 0.016274s | 0.015943s | 0.016190s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000861s | 0.000814s | 0.000851s | byte equality observed |
| small_vector_test.test | 7 | 0.001646s | 0.001574s | 0.002747s | byte equality observed |
| stable_vector_test.test | 1 | 0.027636s | 0.027873s | 0.028673s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000794s | 0.000760s | 0.000829s | byte equality observed |
| static_vector_test.test | 10 | 0.001029s | 0.000960s | 0.001018s | byte equality observed |
| string_options_test.test | 10 | 0.000769s | 0.000773s | 0.000760s | byte equality observed |
| string_test.test | 3 | 0.009124s | 0.008915s | 0.009372s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000743s | 0.000753s | 0.000757s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000771s | 0.000787s | 0.000778s | byte equality observed |
| throw_exception_test.test | 10 | 0.000727s | 0.000727s | 0.000742s | byte equality observed |
| tree_test.test | 10 | 0.000724s | 0.000729s | 0.000725s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000773s | 0.000767s | 0.000771s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000718s | 0.000713s | 0.000743s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000347s | 0.000347s | 0.000721s | byte equality observed |
| vector_options_test.test | 10 | 0.000842s | 0.000860s | 0.000853s | byte equality observed |
| vector_test.test | 5 | 0.002862s | 0.002957s | 0.003929s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
