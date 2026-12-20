# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 8.038802 | 37.081588 | 31.909150 | 0.006003 | 0.005678 | 0.008118 |
| vector_options_test.test | RUN | 0.355221 | 1.621306 | 1.270574 | 0.001571 | 0.001621 | 0.001740 |
| uses_allocator_test.test | RUN | 0.056359 | 0.126613 | 0.161850 | 0.000657 | 0.000494 | 0.001532 |
| uses_allocator_construction_test.test | RUN | 0.176658 | 0.500820 | 0.580593 | 0.001358 | 0.001513 | 0.001493 |
| unsynchronized_pool_resource_test.test | RUN | 0.241105 | 1.512517 | 0.781635 | 0.001524 | 0.001464 | 0.001599 |
| tree_test.test | RUN | 1.063127 | 5.567444 | 4.474859 | 0.001397 | 0.001459 | 0.001415 |
| throw_exception_test.test | RUN | 0.123717 | 0.303248 | 0.393116 | 0.001409 | 0.001369 | 0.001513 |
| synchronized_pool_resource_test.test | RUN | 0.237138 | 1.504895 | 0.766921 | 0.001674 | 0.001516 | 0.001676 |
| string_view_compat_test.test | RUN | 0.412585 | 3.081260 | 1.511327 | 0.001475 | 0.001426 | 0.001504 |
| string_test.test | RUN | 2.157994 | 11.751284 | 8.379081 | 0.016486 | 0.016397 | 0.018079 |
| string_options_test.test | RUN | 0.328738 | 2.504273 | 1.205280 | 0.001583 | 0.001560 | 0.001643 |
| static_vector_test.test | RUN | 1.968442 | 9.643345 | 8.475512 | 0.001978 | 0.001883 | 0.002270 |
| static_vector_options_test.test | RUN | 0.222977 | 0.627689 | 0.734759 | 0.001520 | 0.001611 | 0.001752 |
| stable_vector_test.test | RUN | 4.802605 | 20.228761 | 16.365364 | 0.038582 | 0.039090 | 0.042897 |
| small_vector_test.test | RUN | 3.235405 | 14.068610 | 11.768718 | 0.003694 | 0.003479 | 0.005986 |
| small_vector_options_test.test | RUN | 0.386476 | 1.683822 | 1.531118 | 0.001689 | 0.001606 | 0.001738 |
| slist_test.test | RUN | 2.754569 | 12.713192 | 10.394545 | 0.030112 | 0.029838 | 0.028993 |
| set_test.test | RUN | 3.926181 | 23.584058 | 18.820240 | 0.018259 | 0.016386 | 0.017871 |
| segtor_test.test | RUN | 5.965697 | 26.085686 | 21.116981 | 0.738915 | 0.627233 | 0.704862 |
| segtor_options_test.test | RUN | 0.277718 | 0.743350 | 0.901383 | 0.001538 | 0.001703 | 0.001516 |
| scoped_allocator_usage_test.test | RUN | 0.949123 | 3.821038 | 3.461097 | 0.001626 | 0.001610 | 0.001718 |
| scoped_allocator_adaptor_test.test | RUN | 0.426420 | 1.052835 | 1.479328 | 0.001489 | 0.001433 | 0.001303 |
| resource_adaptor_test.test | RUN | 0.208096 | 0.652021 | 0.659772 | 0.001556 | 0.001607 | 0.001616 |
| polymorphic_allocator_test.test | RUN | 0.178139 | 0.497919 | 0.548789 | 0.001645 | 0.001610 | 0.001371 |
| pmr_vector_test.test | RUN | 0.099262 | 0.200720 | 0.289111 | 0.000678 | 0.000574 | 0.001471 |
| pmr_string_test.test | RUN | 0.191239 | 0.396006 | 0.535301 | 0.000631 | 0.000627 | 0.001625 |
| pmr_stable_vector_test.test | RUN | 0.227775 | 0.658177 | 0.779174 | 0.001416 | 0.001351 | 0.001354 |
| pmr_small_vector_test.test | RUN | 0.116878 | 0.266919 | 0.370667 | 0.001313 | 0.001455 | 0.001295 |
| pmr_slist_test.test | RUN | 0.169224 | 0.907164 | 0.791477 | 0.001350 | 0.001393 | 0.001409 |
| pmr_set_test.test | RUN | 0.181861 | 0.446088 | 0.582633 | 0.001528 | 0.001507 | 0.001604 |
| pmr_nest_test.test | RUN | 0.137842 | 0.308962 | 0.390215 | 0.001395 | 0.001387 | 0.001496 |
| pmr_map_test.test | RUN | 0.193903 | 0.470037 | 0.581727 | 0.001391 | 0.001309 | 0.001385 |
| pmr_list_test.test | RUN | 0.125735 | 0.285127 | 0.364393 | 0.001384 | 0.001512 | 0.001597 |
| pmr_hub_test.test | RUN | 0.167895 | 0.394448 | 0.470532 | 0.001123 | 0.001290 | 0.001531 |
| pmr_flat_set_test.test | RUN | 0.130438 | 0.307115 | 0.423870 | 0.001192 | 0.001419 | 0.001542 |
| pmr_flat_map_test.test | RUN | 0.160297 | 0.364320 | 0.478442 | 0.001413 | 0.001338 | 0.001551 |
| pmr_devector_test.test | RUN | 0.107657 | 0.321328 | 0.374289 | 0.001357 | 0.001269 | 0.001476 |
| pmr_deque_test.test | RUN | 0.105772 | 0.261770 | 0.382223 | 0.001373 | 0.001600 | 0.001457 |
| pair_test.test | RUN | 0.270901 | 0.614746 | 0.760776 | 0.001490 | 0.001612 | 0.001558 |
| null_iterators_test.test | RUN | 0.424136 | 1.202056 | 1.367873 | 0.001462 | 0.001617 | 0.001532 |
| node_handle_test.test | RUN | 0.199135 | 1.531707 | 0.529804 | 0.001581 | 0.001570 | 0.001483 |
| node_allocator_test.test | RUN | 3.312771 | 16.057127 | 13.031744 | 0.010689 | 0.011449 | 0.011949 |
| new_delete_resource_test.test | RUN | 0.233998 | 0.938254 | 0.757955 | 0.002194 | 0.002274 | 0.002260 |
| nest_test.test | RUN | 0.640073 | 4.413202 | 2.721273 | 0.001515 | 0.001569 | 0.001568 |
| nest_api_test.test | RUN | 1.162667 | 8.447662 | 5.447499 | 0.002580 | 0.002845 | 0.002841 |
| monotonic_buffer_resource_test.test | RUN | 0.241982 | 1.680239 | 0.754855 | 0.001640 | 0.001604 | 0.001366 |
| memory_resource_test.test | RUN | 0.143691 | 0.467350 | 0.357951 | 0.001313 | 0.001433 | 0.001368 |
| map_test.test | RUN | 5.734324 | 27.292340 | 27.219883 | 0.013811 | 0.013804 | 0.012944 |
| list_test.test | RUN | 3.018302 | 13.971324 | 11.271537 | 0.028693 | 0.027906 | 0.028739 |
| is_constructible_test.test | RUN | 0.084856 | 0.172200 | 0.248753 | 0.000575 | 0.000601 | 0.001445 |
| insert_vs_emplace_test.test | RUN | 0.298860 | 1.096233 | 1.495853 | 0.001427 | 0.001510 | 0.001626 |
| hub_uses_allocator_test.test | RUN | 0.309945 | 0.929619 | 0.988750 | 0.001450 | 0.001554 | 0.001442 |
| hub_stability_test.test | RUN | 0.673851 | 4.426767 | 3.772752 | 0.001812 | 0.001835 | 0.001859 |
| hub_sort_test.test | RUN | 0.436225 | 2.037068 | 1.825429 | 0.667887 | 0.684198 | 0.672072 |
| hub_pocxx_test.test | RUN | 0.378511 | 2.349455 | 1.307628 | 0.001359 | 0.001632 | 0.001553 |
| hub_new_extended_alignment_test.test | RUN | 0.207388 | 0.713984 | 0.704672 | 0.001365 | 0.001618 | 0.001563 |
| hub_exception_safety_test.test | RUN | 0.976944 | 5.667208 | 3.848563 | 0.081027 | 0.086715 | 0.088452 |
| hub_empty_sort_test.test | RUN | 0.242390 | 0.658202 | 0.841895 | 0.001648 | 0.001661 | 0.001552 |
| hub_api_test.test | RUN | 2.885620 | 22.059454 | 11.895621 | 0.004253 | 0.004017 | 0.003694 |
| global_resource_test.test | RUN | 0.130639 | 0.445805 | 0.433319 | 0.001471 | 0.001580 | 0.001605 |
| flat_tree_test.test | RUN | 5.480693 | 35.517235 | 23.399942 | 0.001384 | 0.001397 | 0.001483 |
| flat_set_test.test | RUN | 6.640665 | 44.181030 | 30.267571 | 0.009117 | 0.008505 | 0.009291 |
| flat_set_adaptor_test.test | RUN | 5.171537 | 39.076101 | 23.436361 | 0.009530 | 0.009259 | 0.010035 |
| flat_map_test.test | RUN | 10.593714 | 66.279506 | 49.105642 | 0.010328 | 0.009907 | 0.010046 |
| flat_map_adaptor_test.test | RUN | 7.176011 | 48.282979 | 34.658248 | 0.009528 | 0.009953 | 0.009818 |
| explicit_inst_vector_test.test | RUN | 1.046254 | 6.651089 | 5.278925 | 0.001405 | 0.001467 | 0.001640 |
| explicit_inst_string_test.test | RUN | 1.466771 | 11.627840 | 7.364261 | 0.001420 | 0.001508 | 0.001458 |
| explicit_inst_static_vector_test.test | RUN | 0.127763 | 0.418192 | 0.488349 | 0.001375 | 0.001548 | 0.001513 |
| explicit_inst_stable_vector_test.test | RUN | 0.855133 | 4.183927 | 3.340044 | 0.001506 | 0.001477 | 0.001301 |
| explicit_inst_small_vector_test.test | RUN | 0.704913 | 3.737067 | 3.048696 | 0.001226 | 0.001464 | 0.001524 |
| explicit_inst_slist_test.test | RUN | 0.530936 | 3.422583 | 2.400056 | 0.001394 | 0.001546 | 0.001497 |
| explicit_inst_set_test.test | RUN | 0.735526 | 3.927161 | 2.720473 | 0.001512 | 0.001584 | 0.001426 |
| explicit_inst_map_test.test | RUN | 0.806097 | 4.143814 | 2.994146 | 0.001408 | 0.001732 | 0.001536 |
| explicit_inst_list_test.test | RUN | 0.189540 | 0.958866 | 0.774754 | 0.001536 | 0.001692 | 0.001516 |
| explicit_inst_flat_set_test.test | RUN | 4.674841 | 29.879327 | 18.055583 | 0.001419 | 0.001568 | 0.001515 |
| explicit_inst_flat_map_test.test | RUN | 5.094346 | 31.005549 | 20.032559 | 0.001393 | 0.001429 | 0.001574 |
| explicit_inst_devector_test.test | RUN | 0.623656 | 3.708127 | 2.498302 | 0.001235 | 0.001500 | 0.001575 |
| explicit_inst_deque_test.test | RUN | 0.602061 | 4.009553 | 2.661629 | 0.001401 | 0.001549 | 0.001476 |
| devector_test.test | RUN | 9.153374 | 43.099953 | 32.116810 | 0.003868 | 0.003712 | 0.005513 |
| devector_options_test.test | RUN | 0.370795 | 2.189457 | 1.399435 | 0.001939 | 0.001823 | 0.001849 |
| deque_test.test | RUN | 5.579688 | 30.499033 | 23.332813 | 0.709148 | 0.426935 | 0.507270 |
| deque_options_test.test | RUN | 0.268722 | 0.772588 | 1.006759 | 0.001416 | 0.001621 | 0.001687 |
| copy_move_algo_test.test | RUN | 0.261448 | 0.971585 | 0.931520 | 0.001915 | 0.001722 | 0.001733 |
| common_iterator_test.test | RUN | 0.017610 | 0.048966 | 0.044214 | 0.000550 | 0.000637 | 0.001377 |
| boost_iterator_comp_test.test | RUN | 0.361493 | 1.134054 | 1.286470 | 0.001470 | 0.001519 | 0.001585 |
| allocator_traits_test.test | RUN | 0.209548 | 0.503190 | 0.638015 | 0.001368 | 0.001502 | 0.001706 |
| alloc_full_test.test | RUN | 0.239281 | 1.065891 | 0.946644 | 0.004981 | 0.004842 | 0.005061 |
| alloc_basic_test.test | RUN | 0.199337 | 0.752140 | 0.689219 | 0.001575 | 0.001616 | 0.001702 |
| adaptive_pool_test.test | RUN | 3.011793 | 17.398282 | 13.253440 | 0.010638 | 0.014823 | 0.016898 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.956× | 0.945×, 0.967× | 0.993× |
| clang | 1.058× | 1.059×, 1.057× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.011446s | 0.010624s | 0.011758s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001021s | 0.000971s | 0.001023s | byte equality observed |
| alloc_full_test.test | 6 | 0.003399s | 0.003324s | 0.003647s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000965s | 0.000942s | 0.000941s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000976s | 0.000976s | 0.001044s | byte equality observed |
| common_iterator_test.test | 10 | 0.000457s | 0.000444s | 0.000996s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001454s | 0.001142s | 0.001265s | byte equality observed |
| deque_options_test.test | 10 | 0.001027s | 0.001017s | 0.001062s | byte equality observed |
| deque_test.test | 1 | 0.422542s | 0.425175s | 0.521591s | byte equality observed |
| devector_options_test.test | 10 | 0.001117s | 0.001058s | 0.001052s | byte equality observed |
| devector_test.test | 4 | 0.003794s | 0.003626s | 0.005400s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000899s | 0.000874s | 0.000897s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000892s | 0.000872s | 0.000910s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000922s | 0.000896s | 0.000904s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000915s | 0.000886s | 0.000906s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000924s | 0.000887s | 0.000896s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000909s | 0.000894s | 0.000914s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000909s | 0.000889s | 0.000906s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000898s | 0.000878s | 0.000897s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000906s | 0.000851s | 0.000903s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000905s | 0.000876s | 0.000898s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000893s | 0.000876s | 0.000899s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000910s | 0.000892s | 0.000893s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000918s | 0.000859s | 0.000880s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.007346s | 0.006768s | 0.006929s | byte equality observed |
| flat_map_test.test | 3 | 0.007960s | 0.007338s | 0.007078s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007203s | 0.006268s | 0.006751s | byte equality observed |
| flat_set_test.test | 3 | 0.007050s | 0.006150s | 0.006608s | byte equality observed |
| flat_tree_test.test | 10 | 0.000941s | 0.000847s | 0.000925s | byte equality observed |
| global_resource_test.test | 10 | 0.000969s | 0.000900s | 0.000943s | byte equality observed |
| hub_api_test.test | 5 | 0.002892s | 0.002624s | 0.002585s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000928s | 0.000887s | 0.000919s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.061879s | 0.064629s | 0.065764s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001035s | 0.000935s | 0.000992s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001036s | 0.000947s | 0.000973s | byte equality observed |
| hub_sort_test.test | 1 | 0.556102s | 0.556791s | 0.544302s | byte equality observed |
| hub_stability_test.test | 10 | 0.001195s | 0.001168s | 0.001242s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000925s | 0.000896s | 0.000940s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000951s | 0.000973s | 0.000975s | byte equality observed |
| is_constructible_test.test | 10 | 0.000426s | 0.000418s | 0.000917s | byte equality observed |
| list_test.test | 1 | 0.019624s | 0.019657s | 0.020457s | byte equality observed |
| map_test.test | 2 | 0.009873s | 0.009682s | 0.009233s | byte equality observed |
| memory_resource_test.test | 10 | 0.000935s | 0.000964s | 0.000937s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000953s | 0.000984s | 0.000968s | byte equality observed |
| nest_api_test.test | 9 | 0.001910s | 0.001956s | 0.001939s | byte equality observed |
| nest_test.test | 10 | 0.000968s | 0.000936s | 0.001014s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001400s | 0.001348s | 0.001419s | byte equality observed |
| node_allocator_test.test | 3 | 0.008266s | 0.008195s | 0.008334s | byte equality observed |
| node_handle_test.test | 10 | 0.000927s | 0.000925s | 0.000966s | byte equality observed |
| null_iterators_test.test | 10 | 0.000932s | 0.000889s | 0.000916s | byte equality observed |
| pair_test.test | 10 | 0.000924s | 0.000898s | 0.000925s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000895s | 0.000870s | 0.000901s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000921s | 0.000898s | 0.000930s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000926s | 0.000870s | 0.000941s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000898s | 0.000853s | 0.000927s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000920s | 0.000844s | 0.000917s | byte equality observed |
| pmr_list_test.test | 10 | 0.000902s | 0.000850s | 0.000934s | byte equality observed |
| pmr_map_test.test | 10 | 0.000893s | 0.000853s | 0.000917s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000888s | 0.000858s | 0.000901s | byte equality observed |
| pmr_set_test.test | 10 | 0.000902s | 0.000855s | 0.000899s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000909s | 0.000852s | 0.000914s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000890s | 0.000848s | 0.000925s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000921s | 0.000875s | 0.000942s | byte equality observed |
| pmr_string_test.test | 10 | 0.000425s | 0.000400s | 0.000906s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000430s | 0.000405s | 0.000935s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000935s | 0.000890s | 0.000955s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000940s | 0.000901s | 0.000952s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000933s | 0.000902s | 0.000958s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000928s | 0.000933s | 0.001027s | byte equality observed |
| segtor_options_test.test | 10 | 0.000968s | 0.001015s | 0.001009s | byte equality observed |
| segtor_test.test | 1 | 0.428727s | 0.371186s | 0.433016s | byte equality observed |
| set_test.test | 2 | 0.013672s | 0.011953s | 0.013318s | byte equality observed |
| slist_test.test | 1 | 0.020027s | 0.019923s | 0.020144s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001103s | 0.001011s | 0.001045s | byte equality observed |
| small_vector_test.test | 4 | 0.002211s | 0.001959s | 0.004336s | byte equality observed |
| stable_vector_test.test | 1 | 0.033939s | 0.034586s | 0.037019s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001026s | 0.000921s | 0.001014s | byte equality observed |
| static_vector_test.test | 10 | 0.001327s | 0.001178s | 0.001311s | byte equality observed |
| string_options_test.test | 10 | 0.000992s | 0.000953s | 0.000959s | byte equality observed |
| string_test.test | 2 | 0.012995s | 0.011846s | 0.012646s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000938s | 0.000902s | 0.000946s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000989s | 0.000947s | 0.001008s | byte equality observed |
| throw_exception_test.test | 10 | 0.000908s | 0.000882s | 0.000940s | byte equality observed |
| tree_test.test | 10 | 0.000905s | 0.000875s | 0.000933s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000969s | 0.000966s | 0.001003s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000904s | 0.000879s | 0.000940s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000400s | 0.000404s | 0.000909s | byte equality observed |
| vector_options_test.test | 10 | 0.001081s | 0.001010s | 0.001080s | byte equality observed |
| vector_test.test | 4 | 0.003875s | 0.003656s | 0.005931s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
