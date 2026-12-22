# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 7.268422 | 33.905770 | 27.311432 | 0.005356 | 0.005211 | 0.006294 |
| vector_options_test.test | RUN | 0.326883 | 1.436204 | 1.090016 | 0.001873 | 0.001974 | 0.001910 |
| uses_allocator_test.test | RUN | 0.053790 | 0.112716 | 0.136929 | 0.000803 | 0.000686 | 0.001489 |
| uses_allocator_construction_test.test | RUN | 0.163555 | 0.438494 | 0.493964 | 0.001802 | 0.001670 | 0.001592 |
| unsynchronized_pool_resource_test.test | RUN | 0.213332 | 1.361269 | 0.632343 | 0.001800 | 0.001684 | 0.001651 |
| tree_test.test | RUN | 0.969117 | 4.962121 | 3.848229 | 0.001796 | 0.001705 | 0.001427 |
| throw_exception_test.test | RUN | 0.112898 | 0.277241 | 0.321121 | 0.001488 | 0.001692 | 0.001520 |
| synchronized_pool_resource_test.test | RUN | 0.214200 | 1.354295 | 0.638340 | 0.001774 | 0.001872 | 0.001676 |
| string_view_compat_test.test | RUN | 0.373196 | 2.750106 | 1.243680 | 0.001448 | 0.001828 | 0.001406 |
| string_test.test | RUN | 1.892311 | 10.745532 | 7.226757 | 0.015190 | 0.014351 | 0.014853 |
| string_options_test.test | RUN | 0.300835 | 2.180136 | 1.020811 | 0.001744 | 0.001816 | 0.001572 |
| static_vector_test.test | RUN | 1.781471 | 8.770445 | 7.288967 | 0.002233 | 0.002092 | 0.002008 |
| static_vector_options_test.test | RUN | 0.208226 | 0.564763 | 0.611065 | 0.001695 | 0.001712 | 0.001720 |
| stable_vector_test.test | RUN | 4.258253 | 18.799841 | 14.152197 | 0.035228 | 0.035537 | 0.036605 |
| small_vector_test.test | RUN | 2.868289 | 12.849353 | 9.998180 | 0.003269 | 0.003056 | 0.004900 |
| small_vector_options_test.test | RUN | 0.374250 | 1.507562 | 1.282129 | 0.001816 | 0.001840 | 0.001484 |
| slist_test.test | RUN | 2.468329 | 11.642465 | 8.981216 | 0.024572 | 0.025487 | 0.025319 |
| set_test.test | RUN | 3.569705 | 21.853675 | 16.409224 | 0.015364 | 0.014259 | 0.015081 |
| segtor_test.test | RUN | 5.320147 | 23.677296 | 18.086348 | 0.515387 | 0.501901 | 0.496990 |
| segtor_options_test.test | RUN | 0.244795 | 0.667651 | 0.760372 | 0.001526 | 0.001818 | 0.001706 |
| scoped_allocator_usage_test.test | RUN | 0.881105 | 3.515461 | 2.931043 | 0.001561 | 0.001622 | 0.001425 |
| scoped_allocator_adaptor_test.test | RUN | 0.405172 | 0.976292 | 1.258584 | 0.001722 | 0.001577 | 0.001583 |
| resource_adaptor_test.test | RUN | 0.189451 | 0.570123 | 0.552274 | 0.001505 | 0.001648 | 0.001546 |
| polymorphic_allocator_test.test | RUN | 0.162697 | 0.444011 | 0.459399 | 0.001382 | 0.001424 | 0.001412 |
| pmr_vector_test.test | RUN | 0.084459 | 0.167373 | 0.236934 | 0.000590 | 0.000599 | 0.001626 |
| pmr_string_test.test | RUN | 0.169777 | 0.348760 | 0.443258 | 0.000628 | 0.000746 | 0.001626 |
| pmr_stable_vector_test.test | RUN | 0.200606 | 0.589407 | 0.671398 | 0.001455 | 0.001643 | 0.001581 |
| pmr_small_vector_test.test | RUN | 0.102326 | 0.228850 | 0.310342 | 0.001354 | 0.001338 | 0.001286 |
| pmr_slist_test.test | RUN | 0.155084 | 0.782227 | 0.665661 | 0.001592 | 0.001456 | 0.001289 |
| pmr_set_test.test | RUN | 0.167035 | 0.394084 | 0.482811 | 0.001400 | 0.001618 | 0.001522 |
| pmr_nest_test.test | RUN | 0.126100 | 0.265736 | 0.329472 | 0.001179 | 0.001570 | 0.001475 |
| pmr_map_test.test | RUN | 0.172967 | 0.408633 | 0.492940 | 0.001470 | 0.001466 | 0.001366 |
| pmr_list_test.test | RUN | 0.111273 | 0.244189 | 0.313214 | 0.001522 | 0.001349 | 0.001380 |
| pmr_hub_test.test | RUN | 0.153888 | 0.339736 | 0.395621 | 0.001429 | 0.001362 | 0.001466 |
| pmr_flat_set_test.test | RUN | 0.122570 | 0.270923 | 0.345231 | 0.001703 | 0.001684 | 0.001427 |
| pmr_flat_map_test.test | RUN | 0.140919 | 0.306896 | 0.407768 | 0.001487 | 0.001433 | 0.001595 |
| pmr_devector_test.test | RUN | 0.096333 | 0.269854 | 0.306247 | 0.001365 | 0.001400 | 0.001538 |
| pmr_deque_test.test | RUN | 0.098316 | 0.225544 | 0.305791 | 0.001734 | 0.001701 | 0.001530 |
| pair_test.test | RUN | 0.246818 | 0.542578 | 0.700744 | 0.001650 | 0.001656 | 0.001557 |
| null_iterators_test.test | RUN | 0.386836 | 1.101794 | 1.152816 | 0.001665 | 0.001754 | 0.001389 |
| node_handle_test.test | RUN | 0.171401 | 1.351937 | 0.444671 | 0.001451 | 0.001744 | 0.001369 |
| node_allocator_test.test | RUN | 2.979620 | 14.484653 | 11.091233 | 0.011005 | 0.010166 | 0.010435 |
| new_delete_resource_test.test | RUN | 0.207330 | 0.812773 | 0.630270 | 0.002202 | 0.002290 | 0.002160 |
| nest_test.test | RUN | 0.563813 | 3.846718 | 2.323012 | 0.001712 | 0.001751 | 0.001600 |
| nest_api_test.test | RUN | 0.959639 | 7.386749 | 4.690778 | 0.002664 | 0.002837 | 0.002755 |
| monotonic_buffer_resource_test.test | RUN | 0.213486 | 1.482973 | 0.645427 | 0.001750 | 0.001718 | 0.001637 |
| memory_resource_test.test | RUN | 0.122786 | 0.411972 | 0.386485 | 0.001235 | 0.001401 | 0.001636 |
| map_test.test | RUN | 5.174242 | 24.397713 | 23.629349 | 0.011682 | 0.011413 | 0.009950 |
| list_test.test | RUN | 2.632976 | 12.718752 | 9.809771 | 0.024346 | 0.024732 | 0.024475 |
| is_constructible_test.test | RUN | 0.075167 | 0.150715 | 0.195463 | 0.000791 | 0.000700 | 0.001504 |
| insert_vs_emplace_test.test | RUN | 0.273508 | 0.957448 | 1.317792 | 0.001750 | 0.001568 | 0.001585 |
| hub_uses_allocator_test.test | RUN | 0.281009 | 0.823712 | 0.902988 | 0.001584 | 0.001747 | 0.001463 |
| hub_stability_test.test | RUN | 0.594040 | 3.965648 | 3.220682 | 0.001908 | 0.002096 | 0.002028 |
| hub_sort_test.test | RUN | 0.371011 | 1.739183 | 1.495262 | 0.606387 | 0.605257 | 0.566417 |
| hub_pocxx_test.test | RUN | 0.362158 | 2.023113 | 1.111260 | 0.001553 | 0.001878 | 0.001404 |
| hub_new_extended_alignment_test.test | RUN | 0.190714 | 0.624548 | 0.586985 | 0.001566 | 0.001575 | 0.001480 |
| hub_exception_safety_test.test | RUN | 0.876877 | 5.012632 | 3.195250 | 0.091332 | 0.089855 | 0.096799 |
| hub_empty_sort_test.test | RUN | 0.216858 | 0.572199 | 0.692637 | 0.001713 | 0.001700 | 0.001587 |
| hub_api_test.test | RUN | 2.708771 | 20.612937 | 10.443007 | 0.004254 | 0.004008 | 0.003723 |
| global_resource_test.test | RUN | 0.121267 | 0.389007 | 0.379806 | 0.001719 | 0.001906 | 0.001618 |
| flat_tree_test.test | RUN | 4.879062 | 31.244837 | 19.852544 | 0.001681 | 0.001580 | 0.001472 |
| flat_set_test.test | RUN | 5.948509 | 39.336061 | 25.896327 | 0.008484 | 0.007589 | 0.007887 |
| flat_set_adaptor_test.test | RUN | 4.599423 | 34.789828 | 20.508733 | 0.008548 | 0.006990 | 0.007752 |
| flat_map_test.test | RUN | 9.582615 | 58.367364 | 42.195574 | 0.009867 | 0.009138 | 0.008607 |
| flat_map_adaptor_test.test | RUN | 6.370134 | 42.507904 | 30.008641 | 0.008952 | 0.008690 | 0.008434 |
| explicit_inst_vector_test.test | RUN | 0.902954 | 5.781087 | 4.464141 | 0.001716 | 0.001567 | 0.001488 |
| explicit_inst_string_test.test | RUN | 1.279644 | 10.143174 | 6.089360 | 0.001627 | 0.001655 | 0.001544 |
| explicit_inst_static_vector_test.test | RUN | 0.110187 | 0.370601 | 0.409781 | 0.001477 | 0.001573 | 0.001574 |
| explicit_inst_stable_vector_test.test | RUN | 0.737492 | 3.703613 | 2.799958 | 0.001450 | 0.001612 | 0.001616 |
| explicit_inst_small_vector_test.test | RUN | 0.619615 | 3.213187 | 2.569393 | 0.001306 | 0.001634 | 0.001549 |
| explicit_inst_slist_test.test | RUN | 0.464461 | 2.990902 | 1.994252 | 0.001654 | 0.001610 | 0.001468 |
| explicit_inst_set_test.test | RUN | 0.653279 | 3.408195 | 2.361094 | 0.001577 | 0.001614 | 0.001456 |
| explicit_inst_map_test.test | RUN | 0.716462 | 3.546002 | 2.531268 | 0.001575 | 0.001504 | 0.001418 |
| explicit_inst_list_test.test | RUN | 0.159256 | 0.813909 | 0.641932 | 0.001532 | 0.001488 | 0.001479 |
| explicit_inst_flat_set_test.test | RUN | 4.084108 | 26.170476 | 15.108561 | 0.001617 | 0.001736 | 0.001608 |
| explicit_inst_flat_map_test.test | RUN | 4.512966 | 27.254350 | 17.279706 | 0.001644 | 0.001690 | 0.001412 |
| explicit_inst_devector_test.test | RUN | 0.528961 | 3.219802 | 2.128075 | 0.001442 | 0.001503 | 0.001496 |
| explicit_inst_deque_test.test | RUN | 0.517791 | 3.482248 | 2.320928 | 0.001638 | 0.001525 | 0.001586 |
| devector_test.test | RUN | 8.385533 | 43.238198 | 32.016148 | 0.003797 | 0.003523 | 0.004433 |
| devector_options_test.test | RUN | 0.341437 | 1.890766 | 1.170877 | 0.002053 | 0.001681 | 0.001649 |
| deque_test.test | RUN | 4.898007 | 21.848196 | 16.495226 | 0.393126 | 0.392392 | 0.474557 |
| deque_options_test.test | RUN | 0.244424 | 0.678470 | 0.839775 | 0.001636 | 0.001632 | 0.001590 |
| copy_move_algo_test.test | RUN | 0.239028 | 0.814411 | 0.711782 | 0.001873 | 0.001640 | 0.001808 |
| common_iterator_test.test | RUN | 0.015621 | 0.040349 | 0.039646 | 0.000676 | 0.000631 | 0.001355 |
| boost_iterator_comp_test.test | RUN | 0.327508 | 0.988430 | 1.084718 | 0.001409 | 0.001698 | 0.001505 |
| allocator_traits_test.test | RUN | 0.188778 | 0.426085 | 0.504748 | 0.001530 | 0.001652 | 0.001639 |
| alloc_full_test.test | RUN | 0.213226 | 0.940940 | 0.787312 | 0.004920 | 0.004360 | 0.004447 |
| alloc_basic_test.test | RUN | 0.179260 | 0.662487 | 0.601639 | 0.001642 | 0.001564 | 0.001664 |
| adaptive_pool_test.test | RUN | 2.964014 | 14.599672 | 11.342841 | 0.010037 | 0.009011 | 0.011825 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 0.993×, 1.017× | 0.995× |
| clang | 1.075× | 1.077×, 1.074× | 0.991× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.010469s | 0.009271s | 0.010387s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000892s | 0.000921s | 0.000895s | byte equality observed |
| alloc_full_test.test | 7 | 0.002951s | 0.002986s | 0.003125s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000854s | 0.000849s | 0.000884s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000890s | 0.000896s | 0.000877s | byte equality observed |
| common_iterator_test.test | 10 | 0.000407s | 0.000401s | 0.000864s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001279s | 0.000988s | 0.001112s | byte equality observed |
| deque_options_test.test | 10 | 0.000937s | 0.000923s | 0.000906s | byte equality observed |
| deque_test.test | 1 | 0.405350s | 0.403916s | 0.490831s | byte equality observed |
| devector_options_test.test | 10 | 0.000973s | 0.000950s | 0.000931s | byte equality observed |
| devector_test.test | 5 | 0.003170s | 0.003084s | 0.003968s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000794s | 0.000831s | 0.000813s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000797s | 0.000816s | 0.000811s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000807s | 0.000820s | 0.000815s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000797s | 0.000830s | 0.000831s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000787s | 0.000813s | 0.000801s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000795s | 0.000827s | 0.000813s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000816s | 0.000835s | 0.000799s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000822s | 0.000814s | 0.000807s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000808s | 0.000813s | 0.000805s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000808s | 0.000823s | 0.000803s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000794s | 0.000807s | 0.000795s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000809s | 0.000819s | 0.000829s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000810s | 0.000839s | 0.000807s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.006244s | 0.005893s | 0.005910s | byte equality observed |
| flat_map_test.test | 3 | 0.006760s | 0.006287s | 0.006063s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.006070s | 0.005470s | 0.005819s | byte equality observed |
| flat_set_test.test | 4 | 0.005974s | 0.005285s | 0.005688s | byte equality observed |
| flat_tree_test.test | 10 | 0.000828s | 0.000831s | 0.000832s | byte equality observed |
| global_resource_test.test | 10 | 0.000850s | 0.000867s | 0.000854s | byte equality observed |
| hub_api_test.test | 7 | 0.002621s | 0.002477s | 0.002403s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000832s | 0.000842s | 0.000838s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.063892s | 0.065736s | 0.065869s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000947s | 0.000931s | 0.000953s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000945s | 0.000956s | 0.000878s | byte equality observed |
| hub_sort_test.test | 1 | 0.479096s | 0.495842s | 0.458593s | byte equality observed |
| hub_stability_test.test | 10 | 0.001076s | 0.001070s | 0.001106s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000845s | 0.000840s | 0.000834s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000866s | 0.000849s | 0.000842s | byte equality observed |
| is_constructible_test.test | 10 | 0.000395s | 0.000377s | 0.000814s | byte equality observed |
| list_test.test | 2 | 0.017487s | 0.017603s | 0.018018s | byte equality observed |
| map_test.test | 3 | 0.008439s | 0.008031s | 0.007886s | byte equality observed |
| memory_resource_test.test | 10 | 0.000865s | 0.000850s | 0.000847s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000870s | 0.000861s | 0.000878s | byte equality observed |
| nest_api_test.test | 10 | 0.001836s | 0.001809s | 0.001857s | byte equality observed |
| nest_test.test | 10 | 0.000871s | 0.000877s | 0.000896s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001276s | 0.001289s | 0.001281s | byte equality observed |
| node_allocator_test.test | 3 | 0.007424s | 0.007345s | 0.007605s | byte equality observed |
| node_handle_test.test | 10 | 0.000864s | 0.000846s | 0.000858s | byte equality observed |
| null_iterators_test.test | 10 | 0.000861s | 0.000836s | 0.000855s | byte equality observed |
| pair_test.test | 10 | 0.000844s | 0.000836s | 0.000845s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000828s | 0.000828s | 0.000860s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000831s | 0.000843s | 0.000828s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000829s | 0.000822s | 0.000841s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000830s | 0.000837s | 0.000834s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000828s | 0.000826s | 0.000831s | byte equality observed |
| pmr_list_test.test | 10 | 0.000826s | 0.000817s | 0.000826s | byte equality observed |
| pmr_map_test.test | 10 | 0.000820s | 0.000819s | 0.000843s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000828s | 0.000844s | 0.000826s | byte equality observed |
| pmr_set_test.test | 10 | 0.000820s | 0.000816s | 0.000835s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000827s | 0.000820s | 0.000838s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000822s | 0.000808s | 0.000840s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000835s | 0.000830s | 0.000881s | byte equality observed |
| pmr_string_test.test | 10 | 0.000402s | 0.000380s | 0.000889s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000399s | 0.000386s | 0.000855s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000867s | 0.000839s | 0.000894s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000840s | 0.000827s | 0.000891s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000842s | 0.000793s | 0.000904s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000912s | 0.000802s | 0.000882s | byte equality observed |
| segtor_options_test.test | 10 | 0.000916s | 0.000864s | 0.000892s | byte equality observed |
| segtor_test.test | 1 | 0.311758s | 0.314143s | 0.348121s | byte equality observed |
| set_test.test | 2 | 0.011594s | 0.010391s | 0.011264s | byte equality observed |
| slist_test.test | 2 | 0.018429s | 0.018211s | 0.018232s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000968s | 0.000948s | 0.000954s | byte equality observed |
| small_vector_test.test | 6 | 0.001831s | 0.001770s | 0.003041s | byte equality observed |
| stable_vector_test.test | 1 | 0.030009s | 0.030536s | 0.030962s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000934s | 0.000922s | 0.000929s | byte equality observed |
| static_vector_test.test | 10 | 0.001176s | 0.001103s | 0.001146s | byte equality observed |
| string_options_test.test | 10 | 0.000877s | 0.000880s | 0.000872s | byte equality observed |
| string_test.test | 2 | 0.010002s | 0.009784s | 0.010180s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000845s | 0.000879s | 0.000848s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000885s | 0.000888s | 0.000884s | byte equality observed |
| throw_exception_test.test | 10 | 0.000823s | 0.000827s | 0.000829s | byte equality observed |
| tree_test.test | 10 | 0.000814s | 0.000822s | 0.000835s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000880s | 0.000883s | 0.000882s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000832s | 0.000821s | 0.000832s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000382s | 0.000379s | 0.000826s | byte equality observed |
| vector_options_test.test | 7 | 0.000972s | 0.000953s | 0.000977s | byte equality observed |
| vector_test.test | 5 | 0.003287s | 0.003279s | 0.004376s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
