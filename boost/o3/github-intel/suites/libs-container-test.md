# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.169473 | 30.057284 | 25.309775 | 0.004669 | 0.004283 | 0.006136 |
| vector_options_test.test | RUN | 0.284860 | 1.277140 | 1.023245 | 0.001562 | 0.001413 | 0.001516 |
| uses_allocator_test.test | RUN | 0.044459 | 0.098442 | 0.132416 | 0.000550 | 0.000517 | 0.001408 |
| uses_allocator_construction_test.test | RUN | 0.134538 | 0.378811 | 0.430971 | 0.001256 | 0.001214 | 0.001308 |
| unsynchronized_pool_resource_test.test | RUN | 0.190431 | 1.200752 | 0.589248 | 0.001495 | 0.001311 | 0.001481 |
| tree_test.test | RUN | 0.859409 | 4.487088 | 3.554540 | 0.001397 | 0.001235 | 0.001350 |
| throw_exception_test.test | RUN | 0.101359 | 0.248482 | 0.306978 | 0.001464 | 0.001358 | 0.001450 |
| synchronized_pool_resource_test.test | RUN | 0.191383 | 1.196787 | 0.596131 | 0.001324 | 0.001461 | 0.001384 |
| string_view_compat_test.test | RUN | 0.331306 | 2.388555 | 1.170359 | 0.001490 | 0.001300 | 0.001338 |
| string_test.test | RUN | 1.632500 | 9.326085 | 6.480634 | 0.013613 | 0.012718 | 0.013338 |
| string_options_test.test | RUN | 0.272509 | 1.949153 | 1.036806 | 0.001409 | 0.001338 | 0.001333 |
| static_vector_test.test | RUN | 1.556364 | 7.823662 | 6.752784 | 0.001891 | 0.001804 | 0.001864 |
| static_vector_options_test.test | RUN | 0.180654 | 0.468958 | 0.557862 | 0.001567 | 0.001288 | 0.001673 |
| stable_vector_test.test | RUN | 3.704494 | 16.523356 | 13.258698 | 0.031897 | 0.030907 | 0.033821 |
| small_vector_test.test | RUN | 2.479394 | 11.424292 | 9.401380 | 0.003030 | 0.002619 | 0.004712 |
| small_vector_options_test.test | RUN | 0.314814 | 1.348068 | 1.203811 | 0.001559 | 0.001410 | 0.001677 |
| slist_test.test | RUN | 2.088565 | 10.334951 | 8.287062 | 0.022205 | 0.023319 | 0.022650 |
| set_test.test | RUN | 3.075635 | 19.289579 | 15.375449 | 0.014115 | 0.013024 | 0.014290 |
| segtor_test.test | RUN | 4.483953 | 21.074078 | 16.849805 | 0.694946 | 0.741577 | 0.717935 |
| segtor_options_test.test | RUN | 0.210256 | 0.587960 | 0.704521 | 0.001455 | 0.001306 | 0.001350 |
| scoped_allocator_usage_test.test | RUN | 0.717669 | 3.071356 | 2.763575 | 0.001433 | 0.001238 | 0.001563 |
| scoped_allocator_adaptor_test.test | RUN | 0.336900 | 0.850365 | 1.207598 | 0.001318 | 0.001328 | 0.001138 |
| resource_adaptor_test.test | RUN | 0.162709 | 0.511150 | 0.529432 | 0.001583 | 0.001190 | 0.001442 |
| polymorphic_allocator_test.test | RUN | 0.136913 | 0.397894 | 0.435071 | 0.001283 | 0.001214 | 0.001248 |
| pmr_vector_test.test | RUN | 0.074425 | 0.148121 | 0.231726 | 0.000575 | 0.000492 | 0.001218 |
| pmr_string_test.test | RUN | 0.145882 | 0.306896 | 0.429505 | 0.000646 | 0.000503 | 0.001315 |
| pmr_stable_vector_test.test | RUN | 0.176291 | 0.527023 | 0.634717 | 0.001432 | 0.001548 | 0.001532 |
| pmr_small_vector_test.test | RUN | 0.090526 | 0.200781 | 0.282539 | 0.001546 | 0.001161 | 0.001279 |
| pmr_slist_test.test | RUN | 0.134420 | 0.715898 | 0.630736 | 0.001524 | 0.001039 | 0.001248 |
| pmr_set_test.test | RUN | 0.143376 | 0.347434 | 0.461564 | 0.001343 | 0.001308 | 0.001631 |
| pmr_nest_test.test | RUN | 0.110011 | 0.235513 | 0.306005 | 0.001216 | 0.001255 | 0.001396 |
| pmr_map_test.test | RUN | 0.151245 | 0.350749 | 0.463254 | 0.001348 | 0.001099 | 0.001547 |
| pmr_list_test.test | RUN | 0.098267 | 0.219306 | 0.297625 | 0.001245 | 0.001352 | 0.001388 |
| pmr_hub_test.test | RUN | 0.136673 | 0.303828 | 0.373680 | 0.001288 | 0.001184 | 0.001505 |
| pmr_flat_set_test.test | RUN | 0.109260 | 0.242471 | 0.323495 | 0.000845 | 0.001299 | 0.001317 |
| pmr_flat_map_test.test | RUN | 0.131778 | 0.271959 | 0.382479 | 0.001459 | 0.001074 | 0.001441 |
| pmr_devector_test.test | RUN | 0.085109 | 0.245143 | 0.287138 | 0.001166 | 0.001150 | 0.001355 |
| pmr_deque_test.test | RUN | 0.084918 | 0.201259 | 0.286348 | 0.001404 | 0.001432 | 0.001428 |
| pair_test.test | RUN | 0.217376 | 0.474469 | 0.639880 | 0.001221 | 0.001291 | 0.001439 |
| null_iterators_test.test | RUN | 0.331873 | 0.947005 | 1.068309 | 0.001284 | 0.001426 | 0.001328 |
| node_handle_test.test | RUN | 0.151209 | 1.227870 | 0.439827 | 0.001301 | 0.001464 | 0.001449 |
| node_allocator_test.test | RUN | 2.473250 | 13.025173 | 10.494536 | 0.009401 | 0.008949 | 0.009724 |
| new_delete_resource_test.test | RUN | 0.185072 | 0.735090 | 0.604318 | 0.001920 | 0.001860 | 0.002144 |
| nest_test.test | RUN | 0.493564 | 3.416748 | 2.197612 | 0.001226 | 0.001508 | 0.001586 |
| nest_api_test.test | RUN | 0.902979 | 6.668066 | 4.218061 | 0.002493 | 0.002419 | 0.002459 |
| monotonic_buffer_resource_test.test | RUN | 0.164696 | 1.336566 | 0.617730 | 0.001328 | 0.001335 | 0.001556 |
| memory_resource_test.test | RUN | 0.095712 | 0.328604 | 0.352358 | 0.001314 | 0.001226 | 0.001101 |
| map_test.test | RUN | 4.332352 | 22.043975 | 21.595026 | 0.010961 | 0.010222 | 0.010088 |
| list_test.test | RUN | 2.285353 | 11.431055 | 9.178003 | 0.021817 | 0.022506 | 0.022709 |
| is_constructible_test.test | RUN | 0.068911 | 0.129610 | 0.190579 | 0.000643 | 0.000597 | 0.001390 |
| insert_vs_emplace_test.test | RUN | 0.225733 | 0.875860 | 1.194660 | 0.001477 | 0.001369 | 0.001568 |
| hub_uses_allocator_test.test | RUN | 0.239517 | 0.747145 | 0.824403 | 0.001222 | 0.001406 | 0.001405 |
| hub_stability_test.test | RUN | 0.532945 | 3.590095 | 3.057011 | 0.001782 | 0.001793 | 0.001664 |
| hub_sort_test.test | RUN | 0.327027 | 1.592354 | 1.407440 | 0.548221 | 0.559857 | 0.522850 |
| hub_pocxx_test.test | RUN | 0.315379 | 1.909733 | 1.036745 | 0.001250 | 0.001580 | 0.001507 |
| hub_new_extended_alignment_test.test | RUN | 0.166668 | 0.568470 | 0.543521 | 0.001371 | 0.001502 | 0.001313 |
| hub_exception_safety_test.test | RUN | 0.751585 | 4.569141 | 2.940945 | 0.069567 | 0.075527 | 0.078405 |
| hub_empty_sort_test.test | RUN | 0.183728 | 0.513772 | 0.642915 | 0.001484 | 0.001355 | 0.001314 |
| hub_api_test.test | RUN | 2.333741 | 17.770318 | 9.867783 | 0.003747 | 0.003134 | 0.003544 |
| global_resource_test.test | RUN | 0.103392 | 0.343269 | 0.331960 | 0.001349 | 0.001543 | 0.001479 |
| flat_tree_test.test | RUN | 4.140512 | 27.920691 | 18.573036 | 0.001308 | 0.001278 | 0.001351 |
| flat_set_test.test | RUN | 5.141566 | 34.921456 | 24.246254 | 0.007675 | 0.006903 | 0.007100 |
| flat_set_adaptor_test.test | RUN | 3.803942 | 30.704745 | 18.853627 | 0.007730 | 0.006887 | 0.007219 |
| flat_map_test.test | RUN | 8.182792 | 52.577105 | 39.025747 | 0.008947 | 0.008279 | 0.007988 |
| flat_map_adaptor_test.test | RUN | 5.322390 | 38.208772 | 27.484975 | 0.008241 | 0.007781 | 0.007700 |
| explicit_inst_vector_test.test | RUN | 0.799853 | 5.137554 | 4.099287 | 0.001298 | 0.001218 | 0.001231 |
| explicit_inst_string_test.test | RUN | 1.152784 | 9.094252 | 5.672346 | 0.001278 | 0.001493 | 0.001316 |
| explicit_inst_static_vector_test.test | RUN | 0.099078 | 0.324077 | 0.368112 | 0.001255 | 0.001230 | 0.001313 |
| explicit_inst_stable_vector_test.test | RUN | 0.669912 | 3.241833 | 2.536720 | 0.001326 | 0.001395 | 0.001306 |
| explicit_inst_small_vector_test.test | RUN | 0.534542 | 2.957325 | 2.392002 | 0.001270 | 0.001360 | 0.001346 |
| explicit_inst_slist_test.test | RUN | 0.409285 | 2.664013 | 1.852356 | 0.001330 | 0.001253 | 0.001188 |
| explicit_inst_set_test.test | RUN | 0.568818 | 3.086198 | 2.153933 | 0.001453 | 0.001426 | 0.001281 |
| explicit_inst_map_test.test | RUN | 0.619156 | 3.246048 | 2.333004 | 0.001318 | 0.001424 | 0.001394 |
| explicit_inst_list_test.test | RUN | 0.139726 | 0.733689 | 0.588839 | 0.001447 | 0.001379 | 0.001333 |
| explicit_inst_flat_set_test.test | RUN | 3.313149 | 23.820838 | 13.956321 | 0.001403 | 0.001423 | 0.001274 |
| explicit_inst_flat_map_test.test | RUN | 3.672846 | 24.840168 | 15.854622 | 0.001166 | 0.001462 | 0.001404 |
| explicit_inst_devector_test.test | RUN | 0.454476 | 2.929228 | 1.946125 | 0.001264 | 0.001285 | 0.001442 |
| explicit_inst_deque_test.test | RUN | 0.458351 | 3.134257 | 2.131884 | 0.001404 | 0.001528 | 0.001327 |
| devector_test.test | RUN | 6.513340 | 38.265545 | 28.232158 | 0.003343 | 0.003051 | 0.003904 |
| devector_options_test.test | RUN | 0.293217 | 1.724614 | 1.079106 | 0.001484 | 0.001465 | 0.001460 |
| deque_test.test | RUN | 4.630753 | 22.967940 | 17.281016 | 0.379786 | 0.363518 | 0.440944 |
| deque_options_test.test | RUN | 0.219970 | 0.601329 | 0.786546 | 0.001437 | 0.001432 | 0.001472 |
| copy_move_algo_test.test | RUN | 0.193846 | 0.735172 | 0.644871 | 0.001808 | 0.001431 | 0.001335 |
| common_iterator_test.test | RUN | 0.013394 | 0.035176 | 0.036062 | 0.000560 | 0.000566 | 0.001224 |
| boost_iterator_comp_test.test | RUN | 0.288337 | 0.882022 | 1.026475 | 0.001280 | 0.001294 | 0.001247 |
| allocator_traits_test.test | RUN | 0.163505 | 0.384029 | 0.455037 | 0.001456 | 0.001176 | 0.001297 |
| alloc_full_test.test | RUN | 0.182568 | 0.822346 | 0.711213 | 0.004206 | 0.004084 | 0.004076 |
| alloc_basic_test.test | RUN | 0.157366 | 0.568109 | 0.526064 | 0.001413 | 0.001517 | 0.001373 |
| adaptive_pool_test.test | RUN | 2.542779 | 9.801019 | 7.413669 | 0.012486 | 0.008190 | 0.008971 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.998×, 1.004× | 0.999× |
| clang | 1.067× | 1.064×, 1.070× | 1.009× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008979s | 0.008257s | 0.009131s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000817s | 0.000831s | 0.000816s | byte equality observed |
| alloc_full_test.test | 7 | 0.002748s | 0.002707s | 0.002895s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000781s | 0.000781s | 0.000777s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000804s | 0.000800s | 0.000778s | byte equality observed |
| common_iterator_test.test | 10 | 0.000376s | 0.000372s | 0.000785s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001179s | 0.000901s | 0.001014s | byte equality observed |
| deque_options_test.test | 10 | 0.000852s | 0.000844s | 0.000859s | byte equality observed |
| deque_test.test | 1 | 0.372825s | 0.368527s | 0.446596s | byte equality observed |
| devector_options_test.test | 10 | 0.000901s | 0.000865s | 0.000870s | byte equality observed |
| devector_test.test | 5 | 0.002973s | 0.002825s | 0.003683s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000727s | 0.000740s | 0.000734s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000705s | 0.000738s | 0.000723s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000713s | 0.000752s | 0.000729s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000731s | 0.000750s | 0.000729s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000710s | 0.000744s | 0.000711s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000718s | 0.000756s | 0.000732s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000718s | 0.000752s | 0.000749s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000710s | 0.000746s | 0.000755s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000714s | 0.000733s | 0.000734s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000727s | 0.000742s | 0.000738s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000715s | 0.000739s | 0.000737s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000719s | 0.000754s | 0.000754s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000716s | 0.000745s | 0.000757s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005746s | 0.005406s | 0.005514s | byte equality observed |
| flat_map_test.test | 4 | 0.006257s | 0.005801s | 0.005615s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005608s | 0.005082s | 0.005396s | byte equality observed |
| flat_set_test.test | 4 | 0.005526s | 0.004875s | 0.005266s | byte equality observed |
| flat_tree_test.test | 10 | 0.000747s | 0.000744s | 0.000763s | byte equality observed |
| global_resource_test.test | 10 | 0.000760s | 0.000762s | 0.000764s | byte equality observed |
| hub_api_test.test | 8 | 0.002424s | 0.002255s | 0.002229s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000745s | 0.000738s | 0.000764s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.056934s | 0.058206s | 0.059276s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000842s | 0.000831s | 0.000845s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000819s | 0.000814s | 0.000797s | byte equality observed |
| hub_sort_test.test | 1 | 0.441086s | 0.446874s | 0.425983s | byte equality observed |
| hub_stability_test.test | 10 | 0.000971s | 0.000964s | 0.001037s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000761s | 0.000754s | 0.000775s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000759s | 0.000767s | 0.000782s | byte equality observed |
| is_constructible_test.test | 10 | 0.000357s | 0.000361s | 0.000740s | byte equality observed |
| list_test.test | 2 | 0.015518s | 0.015622s | 0.016206s | byte equality observed |
| map_test.test | 3 | 0.007721s | 0.007387s | 0.007401s | byte equality observed |
| memory_resource_test.test | 10 | 0.000782s | 0.000778s | 0.000794s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000768s | 0.000775s | 0.000783s | byte equality observed |
| nest_api_test.test | 10 | 0.001660s | 0.001646s | 0.001667s | byte equality observed |
| nest_test.test | 10 | 0.000791s | 0.000810s | 0.000798s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001150s | 0.001147s | 0.001157s | byte equality observed |
| node_allocator_test.test | 3 | 0.006592s | 0.006654s | 0.006799s | byte equality observed |
| node_handle_test.test | 10 | 0.000784s | 0.000780s | 0.000771s | byte equality observed |
| null_iterators_test.test | 10 | 0.000756s | 0.000768s | 0.000764s | byte equality observed |
| pair_test.test | 10 | 0.000756s | 0.000752s | 0.000764s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000749s | 0.000746s | 0.000752s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000744s | 0.000747s | 0.000732s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000740s | 0.000737s | 0.000760s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000733s | 0.000741s | 0.000762s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000749s | 0.000759s | 0.000743s | byte equality observed |
| pmr_list_test.test | 10 | 0.000743s | 0.000737s | 0.000760s | byte equality observed |
| pmr_map_test.test | 10 | 0.000732s | 0.000754s | 0.000741s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000734s | 0.000750s | 0.000753s | byte equality observed |
| pmr_set_test.test | 10 | 0.000733s | 0.000753s | 0.000747s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000733s | 0.000744s | 0.000743s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000746s | 0.000752s | 0.000733s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000742s | 0.000755s | 0.000754s | byte equality observed |
| pmr_string_test.test | 10 | 0.000360s | 0.000366s | 0.000729s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000366s | 0.000364s | 0.000747s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000788s | 0.000775s | 0.000829s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000763s | 0.000786s | 0.000821s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000776s | 0.000767s | 0.000809s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000750s | 0.000758s | 0.000807s | byte equality observed |
| segtor_options_test.test | 10 | 0.000821s | 0.000812s | 0.000817s | byte equality observed |
| segtor_test.test | 1 | 0.459341s | 0.464643s | 0.496585s | byte equality observed |
| set_test.test | 2 | 0.011041s | 0.009652s | 0.010454s | byte equality observed |
| slist_test.test | 2 | 0.016480s | 0.016147s | 0.016343s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000877s | 0.000837s | 0.000885s | byte equality observed |
| small_vector_test.test | 7 | 0.001734s | 0.001599s | 0.002791s | byte equality observed |
| stable_vector_test.test | 1 | 0.027795s | 0.028119s | 0.028864s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000845s | 0.000816s | 0.000866s | byte equality observed |
| static_vector_test.test | 10 | 0.001065s | 0.000999s | 0.001048s | byte equality observed |
| string_options_test.test | 10 | 0.000797s | 0.000807s | 0.000791s | byte equality observed |
| string_test.test | 3 | 0.009033s | 0.009011s | 0.009416s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000777s | 0.000774s | 0.000789s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000810s | 0.000785s | 0.000786s | byte equality observed |
| throw_exception_test.test | 10 | 0.000740s | 0.000736s | 0.000759s | byte equality observed |
| tree_test.test | 10 | 0.000734s | 0.000733s | 0.000746s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000789s | 0.000785s | 0.000792s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000754s | 0.000724s | 0.000758s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000355s | 0.000350s | 0.000726s | byte equality observed |
| vector_options_test.test | 10 | 0.000863s | 0.000852s | 0.000861s | byte equality observed |
| vector_test.test | 5 | 0.002959s | 0.002991s | 0.003975s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
