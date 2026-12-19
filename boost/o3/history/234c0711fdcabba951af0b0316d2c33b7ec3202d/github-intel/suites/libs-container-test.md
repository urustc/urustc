# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.441861 | 30.224784 | 24.512240 | 0.004557 | 0.003905 | 0.006311 |
| vector_options_test.test | RUN | 0.260625 | 1.319155 | 0.978864 | 0.001334 | 0.001708 | 0.001444 |
| uses_allocator_test.test | RUN | 0.044801 | 0.099072 | 0.124861 | 0.000476 | 0.000659 | 0.001387 |
| uses_allocator_construction_test.test | RUN | 0.137965 | 0.382881 | 0.447158 | 0.001215 | 0.001386 | 0.001342 |
| unsynchronized_pool_resource_test.test | RUN | 0.186408 | 1.223823 | 0.594725 | 0.001212 | 0.001452 | 0.001438 |
| tree_test.test | RUN | 0.818810 | 4.639213 | 3.423747 | 0.001213 | 0.001333 | 0.001325 |
| throw_exception_test.test | RUN | 0.101310 | 0.246003 | 0.297526 | 0.001232 | 0.001444 | 0.001409 |
| synchronized_pool_resource_test.test | RUN | 0.179954 | 1.211542 | 0.583878 | 0.001322 | 0.001627 | 0.001507 |
| string_view_compat_test.test | RUN | 0.298580 | 2.433917 | 1.116892 | 0.001148 | 0.001632 | 0.001489 |
| string_test.test | RUN | 1.357281 | 9.404579 | 6.248459 | 0.014155 | 0.012751 | 0.013553 |
| string_options_test.test | RUN | 0.242143 | 1.979178 | 1.001846 | 0.001304 | 0.001637 | 0.001381 |
| static_vector_test.test | RUN | 1.398669 | 7.866769 | 6.482471 | 0.001806 | 0.001785 | 0.001668 |
| static_vector_options_test.test | RUN | 0.169828 | 0.498245 | 0.543000 | 0.001339 | 0.001616 | 0.001407 |
| stable_vector_test.test | RUN | 3.184891 | 16.493302 | 12.794065 | 0.030818 | 0.032140 | 0.033449 |
| small_vector_test.test | RUN | 2.093975 | 11.367449 | 9.014637 | 0.002751 | 0.002637 | 0.004388 |
| small_vector_options_test.test | RUN | 0.300716 | 1.307529 | 1.154506 | 0.001356 | 0.001352 | 0.001496 |
| slist_test.test | RUN | 1.899568 | 10.237375 | 7.992083 | 0.023657 | 0.021789 | 0.021951 |
| set_test.test | RUN | 2.934989 | 19.029230 | 14.693452 | 0.013778 | 0.013094 | 0.012738 |
| segtor_test.test | RUN | 3.811044 | 20.891830 | 16.456225 | 0.699986 | 0.751980 | 0.717377 |
| segtor_options_test.test | RUN | 0.201845 | 0.570587 | 0.709609 | 0.001329 | 0.001578 | 0.001429 |
| scoped_allocator_usage_test.test | RUN | 0.699664 | 2.968525 | 2.687920 | 0.001349 | 0.001146 | 0.001158 |
| scoped_allocator_adaptor_test.test | RUN | 0.298780 | 0.831605 | 1.141566 | 0.001266 | 0.001284 | 0.001197 |
| resource_adaptor_test.test | RUN | 0.161037 | 0.490882 | 0.512264 | 0.001352 | 0.001247 | 0.001436 |
| polymorphic_allocator_test.test | RUN | 0.130542 | 0.389536 | 0.426678 | 0.001158 | 0.001245 | 0.001146 |
| pmr_vector_test.test | RUN | 0.073624 | 0.146496 | 0.222590 | 0.000469 | 0.000510 | 0.001309 |
| pmr_string_test.test | RUN | 0.142278 | 0.309116 | 0.411817 | 0.000489 | 0.000543 | 0.001324 |
| pmr_stable_vector_test.test | RUN | 0.166759 | 0.521863 | 0.608758 | 0.001200 | 0.001399 | 0.001242 |
| pmr_small_vector_test.test | RUN | 0.086961 | 0.201056 | 0.270778 | 0.001134 | 0.001264 | 0.001162 |
| pmr_slist_test.test | RUN | 0.129115 | 0.693658 | 0.601817 | 0.001284 | 0.001257 | 0.001229 |
| pmr_set_test.test | RUN | 0.140295 | 0.342481 | 0.439714 | 0.001212 | 0.001295 | 0.001265 |
| pmr_nest_test.test | RUN | 0.105111 | 0.237280 | 0.299904 | 0.001383 | 0.001361 | 0.001298 |
| pmr_map_test.test | RUN | 0.147079 | 0.358217 | 0.433354 | 0.001214 | 0.001204 | 0.001271 |
| pmr_list_test.test | RUN | 0.094548 | 0.217465 | 0.301034 | 0.001063 | 0.001289 | 0.001202 |
| pmr_hub_test.test | RUN | 0.133045 | 0.299423 | 0.387503 | 0.000908 | 0.001133 | 0.001226 |
| pmr_flat_set_test.test | RUN | 0.104404 | 0.234660 | 0.330542 | 0.001359 | 0.001184 | 0.001205 |
| pmr_flat_map_test.test | RUN | 0.122695 | 0.273393 | 0.360949 | 0.000920 | 0.001211 | 0.001299 |
| pmr_devector_test.test | RUN | 0.082095 | 0.240696 | 0.289362 | 0.001300 | 0.001102 | 0.001370 |
| pmr_deque_test.test | RUN | 0.081897 | 0.201482 | 0.292335 | 0.001155 | 0.001400 | 0.001279 |
| pair_test.test | RUN | 0.201550 | 0.473562 | 0.586157 | 0.001342 | 0.001186 | 0.001247 |
| null_iterators_test.test | RUN | 0.319794 | 0.928186 | 1.035592 | 0.001078 | 0.001192 | 0.001271 |
| node_handle_test.test | RUN | 0.141768 | 1.200078 | 0.402159 | 0.001173 | 0.001305 | 0.001438 |
| node_allocator_test.test | RUN | 2.258740 | 12.740377 | 10.156417 | 0.008580 | 0.009057 | 0.009340 |
| new_delete_resource_test.test | RUN | 0.182188 | 0.716730 | 0.577115 | 0.001646 | 0.001864 | 0.001873 |
| nest_test.test | RUN | 0.437997 | 3.409349 | 2.088565 | 0.001250 | 0.001260 | 0.001563 |
| nest_api_test.test | RUN | 0.747507 | 6.428596 | 4.225922 | 0.002354 | 0.002343 | 0.002324 |
| monotonic_buffer_resource_test.test | RUN | 0.180030 | 1.321214 | 0.588721 | 0.001236 | 0.001518 | 0.001127 |
| memory_resource_test.test | RUN | 0.106059 | 0.362283 | 0.269475 | 0.001227 | 0.001191 | 0.001172 |
| map_test.test | RUN | 4.040086 | 21.542303 | 20.724603 | 0.010543 | 0.010168 | 0.009067 |
| list_test.test | RUN | 2.071851 | 11.049416 | 8.631943 | 0.021552 | 0.023210 | 0.022473 |
| is_constructible_test.test | RUN | 0.066653 | 0.126467 | 0.194341 | 0.000496 | 0.000488 | 0.001193 |
| insert_vs_emplace_test.test | RUN | 0.205716 | 0.868356 | 1.139073 | 0.001448 | 0.001394 | 0.001588 |
| hub_uses_allocator_test.test | RUN | 0.235118 | 0.740581 | 0.794392 | 0.001157 | 0.001354 | 0.001279 |
| hub_stability_test.test | RUN | 0.498524 | 3.477752 | 2.918441 | 0.001526 | 0.001682 | 0.001593 |
| hub_sort_test.test | RUN | 0.312581 | 1.568113 | 1.415790 | 0.531289 | 0.549433 | 0.509398 |
| hub_pocxx_test.test | RUN | 0.274713 | 1.837887 | 1.008176 | 0.001301 | 0.001375 | 0.001257 |
| hub_new_extended_alignment_test.test | RUN | 0.158854 | 0.552207 | 0.544350 | 0.001148 | 0.001280 | 0.001284 |
| hub_exception_safety_test.test | RUN | 0.577142 | 4.394192 | 2.942134 | 0.064423 | 0.070494 | 0.068494 |
| hub_empty_sort_test.test | RUN | 0.183110 | 0.478856 | 0.633403 | 0.001198 | 0.001214 | 0.001289 |
| hub_api_test.test | RUN | 2.016778 | 17.508694 | 9.173069 | 0.003525 | 0.003512 | 0.003230 |
| global_resource_test.test | RUN | 0.101837 | 0.331878 | 0.326249 | 0.001248 | 0.001425 | 0.001384 |
| flat_tree_test.test | RUN | 3.813101 | 27.328759 | 18.068482 | 0.001246 | 0.001238 | 0.001435 |
| flat_set_test.test | RUN | 4.645609 | 34.258599 | 23.437647 | 0.007312 | 0.006708 | 0.007143 |
| flat_set_adaptor_test.test | RUN | 3.527980 | 30.189495 | 18.253419 | 0.007377 | 0.007132 | 0.007480 |
| flat_map_test.test | RUN | 7.295808 | 51.353617 | 38.343869 | 0.008527 | 0.008024 | 0.007814 |
| flat_map_adaptor_test.test | RUN | 4.852386 | 37.267379 | 27.008107 | 0.007823 | 0.007476 | 0.007637 |
| explicit_inst_vector_test.test | RUN | 0.723663 | 4.989595 | 3.972974 | 0.001264 | 0.001198 | 0.001236 |
| explicit_inst_string_test.test | RUN | 1.029504 | 8.903749 | 5.655152 | 0.001215 | 0.001376 | 0.001317 |
| explicit_inst_static_vector_test.test | RUN | 0.096254 | 0.317941 | 0.379396 | 0.001211 | 0.001174 | 0.001276 |
| explicit_inst_stable_vector_test.test | RUN | 0.617644 | 3.202215 | 2.471302 | 0.001174 | 0.001271 | 0.001203 |
| explicit_inst_small_vector_test.test | RUN | 0.503310 | 2.852035 | 2.302520 | 0.001131 | 0.001265 | 0.001459 |
| explicit_inst_slist_test.test | RUN | 0.392023 | 2.621698 | 1.809487 | 0.001314 | 0.001282 | 0.001327 |
| explicit_inst_set_test.test | RUN | 0.544331 | 3.003818 | 2.111113 | 0.001174 | 0.001266 | 0.001493 |
| explicit_inst_map_test.test | RUN | 0.591429 | 3.152328 | 2.337780 | 0.001245 | 0.001159 | 0.001351 |
| explicit_inst_list_test.test | RUN | 0.135802 | 0.723594 | 0.582187 | 0.001171 | 0.001310 | 0.001202 |
| explicit_inst_flat_set_test.test | RUN | 3.186104 | 22.797254 | 13.893454 | 0.001391 | 0.001204 | 0.001118 |
| explicit_inst_flat_map_test.test | RUN | 3.460229 | 24.005398 | 15.390509 | 0.001386 | 0.001372 | 0.001153 |
| explicit_inst_devector_test.test | RUN | 0.427137 | 2.794950 | 1.936625 | 0.001227 | 0.001292 | 0.001368 |
| explicit_inst_deque_test.test | RUN | 0.424927 | 3.055486 | 2.061481 | 0.001284 | 0.001165 | 0.001324 |
| devector_test.test | RUN | 5.742372 | 38.095003 | 28.198109 | 0.003292 | 0.003029 | 0.003779 |
| devector_options_test.test | RUN | 0.261958 | 1.669309 | 1.050512 | 0.001592 | 0.001447 | 0.001598 |
| deque_test.test | RUN | 4.193686 | 19.410906 | 14.499844 | 0.514342 | 0.361082 | 0.436843 |
| deque_options_test.test | RUN | 0.204997 | 0.608537 | 0.727579 | 0.001367 | 0.001252 | 0.001341 |
| copy_move_algo_test.test | RUN | 0.192905 | 0.697155 | 0.662344 | 0.001594 | 0.001568 | 0.001542 |
| common_iterator_test.test | RUN | 0.013466 | 0.035268 | 0.036912 | 0.000527 | 0.000558 | 0.001077 |
| boost_iterator_comp_test.test | RUN | 0.272577 | 0.879194 | 1.009565 | 0.001226 | 0.001319 | 0.001274 |
| allocator_traits_test.test | RUN | 0.156645 | 0.371091 | 0.398162 | 0.001196 | 0.001304 | 0.001348 |
| alloc_full_test.test | RUN | 0.180898 | 0.807359 | 0.679630 | 0.004102 | 0.003901 | 0.004072 |
| alloc_basic_test.test | RUN | 0.151220 | 0.574206 | 0.501359 | 0.001235 | 0.001400 | 0.001402 |
| adaptive_pool_test.test | RUN | 2.258848 | 12.831195 | 9.994779 | 0.012484 | 0.007919 | 0.012280 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.016× | 1.020×, 1.012× | 1.012× |
| clang | 1.069× | 1.069×, 1.070× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008960s | 0.008188s | 0.009179s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000794s | 0.000815s | 0.000785s | byte equality observed |
| alloc_full_test.test | 7 | 0.002738s | 0.002692s | 0.002841s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000754s | 0.000754s | 0.000765s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000782s | 0.000790s | 0.000794s | byte equality observed |
| common_iterator_test.test | 10 | 0.000365s | 0.000362s | 0.000769s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001156s | 0.000887s | 0.000986s | byte equality observed |
| deque_options_test.test | 10 | 0.000828s | 0.000815s | 0.000815s | byte equality observed |
| deque_test.test | 1 | 0.372885s | 0.373744s | 0.446330s | byte equality observed |
| devector_options_test.test | 10 | 0.000873s | 0.000817s | 0.000834s | byte equality observed |
| devector_test.test | 5 | 0.002880s | 0.002776s | 0.003669s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000704s | 0.000694s | 0.000716s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000695s | 0.000678s | 0.000700s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000704s | 0.000691s | 0.000699s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000693s | 0.000694s | 0.000710s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000691s | 0.000682s | 0.000706s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000707s | 0.000683s | 0.000727s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000700s | 0.000679s | 0.000716s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000708s | 0.000682s | 0.000716s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000701s | 0.000681s | 0.000738s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000712s | 0.000682s | 0.000730s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000698s | 0.000686s | 0.000715s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000716s | 0.000683s | 0.000719s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000697s | 0.000690s | 0.000723s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005630s | 0.005308s | 0.005448s | byte equality observed |
| flat_map_test.test | 4 | 0.006091s | 0.005678s | 0.005582s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005514s | 0.004968s | 0.005333s | byte equality observed |
| flat_set_test.test | 4 | 0.005460s | 0.004802s | 0.005203s | byte equality observed |
| flat_tree_test.test | 10 | 0.000715s | 0.000693s | 0.000733s | byte equality observed |
| global_resource_test.test | 10 | 0.000733s | 0.000717s | 0.000745s | byte equality observed |
| hub_api_test.test | 8 | 0.002527s | 0.002207s | 0.002165s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000719s | 0.000709s | 0.000734s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.052657s | 0.055372s | 0.058050s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000794s | 0.000776s | 0.000833s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000759s | 0.000745s | 0.000759s | byte equality observed |
| hub_sort_test.test | 1 | 0.430369s | 0.438838s | 0.420788s | byte equality observed |
| hub_stability_test.test | 10 | 0.000948s | 0.000972s | 0.001002s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000723s | 0.000724s | 0.000766s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000759s | 0.000764s | 0.000765s | byte equality observed |
| is_constructible_test.test | 10 | 0.000348s | 0.000344s | 0.000717s | byte equality observed |
| list_test.test | 2 | 0.015423s | 0.015426s | 0.016168s | byte equality observed |
| map_test.test | 3 | 0.007505s | 0.007291s | 0.007299s | byte equality observed |
| memory_resource_test.test | 10 | 0.000757s | 0.000731s | 0.000760s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000758s | 0.000759s | 0.000767s | byte equality observed |
| nest_api_test.test | 10 | 0.001624s | 0.001613s | 0.001657s | byte equality observed |
| nest_test.test | 10 | 0.000762s | 0.000781s | 0.000788s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001132s | 0.001100s | 0.001125s | byte equality observed |
| node_allocator_test.test | 3 | 0.006634s | 0.006533s | 0.006783s | byte equality observed |
| node_handle_test.test | 10 | 0.000762s | 0.000742s | 0.000755s | byte equality observed |
| null_iterators_test.test | 10 | 0.000752s | 0.000743s | 0.000733s | byte equality observed |
| pair_test.test | 10 | 0.000739s | 0.000719s | 0.000746s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000728s | 0.000717s | 0.000743s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000729s | 0.000725s | 0.000732s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000736s | 0.000714s | 0.000740s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000730s | 0.000711s | 0.000739s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000729s | 0.000728s | 0.000729s | byte equality observed |
| pmr_list_test.test | 10 | 0.000725s | 0.000731s | 0.000730s | byte equality observed |
| pmr_map_test.test | 10 | 0.000739s | 0.000713s | 0.000731s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000737s | 0.000736s | 0.000745s | byte equality observed |
| pmr_set_test.test | 10 | 0.000736s | 0.000712s | 0.000737s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000723s | 0.000713s | 0.000745s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000734s | 0.000724s | 0.000738s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000737s | 0.000713s | 0.000752s | byte equality observed |
| pmr_string_test.test | 10 | 0.000354s | 0.000349s | 0.000741s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000350s | 0.000350s | 0.000751s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000759s | 0.000745s | 0.000783s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000750s | 0.000750s | 0.000830s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000751s | 0.000749s | 0.000795s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000758s | 0.000753s | 0.000803s | byte equality observed |
| segtor_options_test.test | 10 | 0.000796s | 0.000792s | 0.000802s | byte equality observed |
| segtor_test.test | 1 | 0.455995s | 0.466059s | 0.494786s | byte equality observed |
| set_test.test | 2 | 0.010769s | 0.009490s | 0.010397s | byte equality observed |
| slist_test.test | 2 | 0.016213s | 0.015933s | 0.016240s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000844s | 0.000782s | 0.000865s | byte equality observed |
| small_vector_test.test | 7 | 0.001683s | 0.001552s | 0.002766s | byte equality observed |
| stable_vector_test.test | 1 | 0.027611s | 0.027858s | 0.028805s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000817s | 0.000730s | 0.000836s | byte equality observed |
| static_vector_test.test | 10 | 0.001050s | 0.000946s | 0.001027s | byte equality observed |
| string_options_test.test | 10 | 0.000781s | 0.000760s | 0.000780s | byte equality observed |
| string_test.test | 3 | 0.009201s | 0.008899s | 0.009364s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000746s | 0.000724s | 0.000760s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000768s | 0.000756s | 0.000783s | byte equality observed |
| throw_exception_test.test | 10 | 0.000720s | 0.000707s | 0.000717s | byte equality observed |
| tree_test.test | 10 | 0.000722s | 0.000697s | 0.000710s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000761s | 0.000748s | 0.000762s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000714s | 0.000703s | 0.000714s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000344s | 0.000340s | 0.000705s | byte equality observed |
| vector_options_test.test | 10 | 0.000839s | 0.000828s | 0.000842s | byte equality observed |
| vector_test.test | 5 | 0.002946s | 0.002935s | 0.003940s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
