# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 4.281964 | 24.692866 | 21.374427 | 0.004112 | 0.004545 | 0.005856 |
| vector_options_test.test | RUN | 0.239947 | 1.109896 | 0.833122 | 0.001647 | 0.001793 | 0.001670 |
| uses_allocator_test.test | RUN | 0.045544 | 0.094042 | 0.111205 | 0.000665 | 0.000525 | 0.001430 |
| uses_allocator_construction_test.test | RUN | 0.131827 | 0.322978 | 0.386432 | 0.001498 | 0.001466 | 0.001510 |
| unsynchronized_pool_resource_test.test | RUN | 0.171759 | 0.966735 | 0.516843 | 0.001443 | 0.001680 | 0.001470 |
| tree_test.test | RUN | 0.708925 | 3.762921 | 2.884762 | 0.001217 | 0.001686 | 0.001486 |
| throw_exception_test.test | RUN | 0.098534 | 0.213268 | 0.259454 | 0.001391 | 0.001505 | 0.001473 |
| synchronized_pool_resource_test.test | RUN | 0.190710 | 0.973127 | 0.525828 | 0.001436 | 0.001660 | 0.001705 |
| string_view_compat_test.test | RUN | 0.276781 | 2.002753 | 0.990305 | 0.001424 | 0.001636 | 0.001590 |
| string_test.test | RUN | 1.125070 | 7.849888 | 5.677952 | 0.011850 | 0.011892 | 0.012498 |
| string_options_test.test | RUN | 0.221239 | 1.672887 | 0.884300 | 0.001616 | 0.001732 | 0.001586 |
| static_vector_test.test | RUN | 1.114842 | 6.378063 | 5.782083 | 0.002036 | 0.001978 | 0.001809 |
| static_vector_options_test.test | RUN | 0.161956 | 0.425391 | 0.489180 | 0.001521 | 0.001530 | 0.001666 |
| stable_vector_test.test | RUN | 2.539531 | 13.763908 | 11.044019 | 0.022607 | 0.026320 | 0.026143 |
| small_vector_test.test | RUN | 1.720026 | 9.498087 | 8.030877 | 0.002798 | 0.002771 | 0.004221 |
| small_vector_options_test.test | RUN | 0.267975 | 1.157507 | 0.972206 | 0.001694 | 0.001668 | 0.001626 |
| slist_test.test | RUN | 1.572420 | 8.526324 | 7.065819 | 0.018211 | 0.019692 | 0.019256 |
| set_test.test | RUN | 2.404079 | 16.035556 | 12.663488 | 0.012138 | 0.011348 | 0.013534 |
| segtor_test.test | RUN | 3.056384 | 17.582678 | 14.560154 | 0.393027 | 0.441308 | 0.416970 |
| segtor_options_test.test | RUN | 0.173880 | 0.529488 | 0.616996 | 0.001575 | 0.001745 | 0.001552 |
| scoped_allocator_usage_test.test | RUN | 0.586733 | 2.583286 | 2.424479 | 0.001411 | 0.001670 | 0.001535 |
| scoped_allocator_adaptor_test.test | RUN | 0.282891 | 0.726340 | 1.004799 | 0.001267 | 0.001605 | 0.001525 |
| resource_adaptor_test.test | RUN | 0.145901 | 0.429759 | 0.456232 | 0.001456 | 0.001553 | 0.001509 |
| polymorphic_allocator_test.test | RUN | 0.121599 | 0.346031 | 0.389900 | 0.001439 | 0.001608 | 0.001443 |
| pmr_vector_test.test | RUN | 0.068194 | 0.129841 | 0.202255 | 0.000656 | 0.000690 | 0.001424 |
| pmr_string_test.test | RUN | 0.135726 | 0.274114 | 0.396531 | 0.000723 | 0.001203 | 0.001460 |
| pmr_stable_vector_test.test | RUN | 0.147383 | 0.480833 | 0.566946 | 0.001717 | 0.001452 | 0.001494 |
| pmr_small_vector_test.test | RUN | 0.082645 | 0.182069 | 0.245577 | 0.001296 | 0.001269 | 0.001546 |
| pmr_slist_test.test | RUN | 0.118003 | 0.594631 | 0.507083 | 0.001589 | 0.001490 | 0.001553 |
| pmr_set_test.test | RUN | 0.125876 | 0.299877 | 0.382094 | 0.001126 | 0.001578 | 0.001486 |
| pmr_nest_test.test | RUN | 0.099701 | 0.214258 | 0.247555 | 0.001349 | 0.001483 | 0.001444 |
| pmr_map_test.test | RUN | 0.127375 | 0.310981 | 0.378883 | 0.001430 | 0.001251 | 0.001495 |
| pmr_list_test.test | RUN | 0.088629 | 0.197573 | 0.267562 | 0.001245 | 0.002068 | 0.001525 |
| pmr_hub_test.test | RUN | 0.128373 | 0.261681 | 0.321301 | 0.001275 | 0.001319 | 0.001447 |
| pmr_flat_set_test.test | RUN | 0.101347 | 0.207614 | 0.292385 | 0.001442 | 0.001455 | 0.001496 |
| pmr_flat_map_test.test | RUN | 0.118791 | 0.246021 | 0.296704 | 0.001193 | 0.001455 | 0.001427 |
| pmr_devector_test.test | RUN | 0.079314 | 0.214768 | 0.249180 | 0.001164 | 0.001181 | 0.001539 |
| pmr_deque_test.test | RUN | 0.072875 | 0.173756 | 0.234047 | 0.001418 | 0.001607 | 0.001459 |
| pair_test.test | RUN | 0.183860 | 0.408277 | 0.531139 | 0.001607 | 0.001633 | 0.001537 |
| null_iterators_test.test | RUN | 0.295898 | 0.854944 | 0.865120 | 0.001530 | 0.001612 | 0.001522 |
| node_handle_test.test | RUN | 0.141406 | 1.033419 | 0.374640 | 0.001462 | 0.001646 | 0.001366 |
| node_allocator_test.test | RUN | 1.823674 | 10.776373 | 8.756274 | 0.008385 | 0.008358 | 0.008049 |
| new_delete_resource_test.test | RUN | 0.161920 | 0.629727 | 0.511870 | 0.002262 | 0.002244 | 0.004080 |
| nest_test.test | RUN | 0.398657 | 2.960618 | 1.875430 | 0.001494 | 0.001689 | 0.001639 |
| nest_api_test.test | RUN | 0.653268 | 5.627790 | 3.652314 | 0.001948 | 0.002180 | 0.002354 |
| monotonic_buffer_resource_test.test | RUN | 0.173066 | 1.122730 | 0.543455 | 0.001217 | 0.001612 | 0.001348 |
| memory_resource_test.test | RUN | 0.104265 | 0.321500 | 0.294615 | 0.001399 | 0.001562 | 0.001567 |
| map_test.test | RUN | 3.241366 | 18.614102 | 18.130673 | 0.008865 | 0.009177 | 0.009221 |
| list_test.test | RUN | 1.667488 | 9.388568 | 7.587278 | 0.018493 | 0.019975 | 0.019599 |
| is_constructible_test.test | RUN | 0.061366 | 0.115152 | 0.171251 | 0.000667 | 0.000733 | 0.001577 |
| insert_vs_emplace_test.test | RUN | 0.185098 | 0.732018 | 0.931752 | 0.001649 | 0.001737 | 0.001655 |
| hub_uses_allocator_test.test | RUN | 0.224163 | 0.627074 | 0.708322 | 0.001414 | 0.001592 | 0.001674 |
| hub_stability_test.test | RUN | 0.422517 | 2.925833 | 2.563684 | 0.001640 | 0.001851 | 0.001450 |
| hub_sort_test.test | RUN | 0.278905 | 1.344301 | 1.193774 | 0.449125 | 0.458129 | 0.457856 |
| hub_pocxx_test.test | RUN | 0.252589 | 1.496824 | 0.894828 | 0.001463 | 0.001537 | 0.001411 |
| hub_new_extended_alignment_test.test | RUN | 0.148276 | 0.482548 | 0.473028 | 0.001568 | 0.001499 | 0.001373 |
| hub_exception_safety_test.test | RUN | 0.495731 | 3.707903 | 2.546651 | 0.067761 | 0.077043 | 0.073099 |
| hub_empty_sort_test.test | RUN | 0.169247 | 0.437851 | 0.543381 | 0.001482 | 0.001622 | 0.001529 |
| hub_api_test.test | RUN | 1.666643 | 14.830796 | 8.172009 | 0.003136 | 0.003235 | 0.003069 |
| global_resource_test.test | RUN | 0.098519 | 0.306609 | 0.278150 | 0.001708 | 0.001720 | 0.001551 |
| flat_tree_test.test | RUN | 3.117581 | 23.511347 | 15.633423 | 0.001540 | 0.001619 | 0.001567 |
| flat_set_test.test | RUN | 3.723138 | 28.970080 | 20.465913 | 0.007019 | 0.006493 | 0.006524 |
| flat_set_adaptor_test.test | RUN | 2.835652 | 25.175303 | 15.885885 | 0.006645 | 0.006527 | 0.006758 |
| flat_map_test.test | RUN | 5.922925 | 43.716706 | 33.375377 | 0.007585 | 0.007278 | 0.007068 |
| flat_map_adaptor_test.test | RUN | 3.963138 | 31.802660 | 23.189194 | 0.007960 | 0.007091 | 0.006748 |
| explicit_inst_vector_test.test | RUN | 0.596492 | 4.469808 | 3.484261 | 0.001396 | 0.001564 | 0.001488 |
| explicit_inst_string_test.test | RUN | 0.876653 | 7.879379 | 5.002881 | 0.001429 | 0.001550 | 0.001484 |
| explicit_inst_static_vector_test.test | RUN | 0.091440 | 0.284081 | 0.331794 | 0.001394 | 0.001601 | 0.001515 |
| explicit_inst_stable_vector_test.test | RUN | 0.570810 | 2.791184 | 2.286565 | 0.001394 | 0.001575 | 0.001257 |
| explicit_inst_small_vector_test.test | RUN | 0.420030 | 2.552299 | 2.028439 | 0.001720 | 0.001640 | 0.001512 |
| explicit_inst_slist_test.test | RUN | 0.375885 | 2.323503 | 1.571606 | 0.001838 | 0.001610 | 0.001586 |
| explicit_inst_set_test.test | RUN | 0.516326 | 2.656377 | 1.799896 | 0.001476 | 0.001534 | 0.001469 |
| explicit_inst_map_test.test | RUN | 0.549164 | 2.784898 | 2.002503 | 0.001444 | 0.001547 | 0.001436 |
| explicit_inst_list_test.test | RUN | 0.126750 | 0.619885 | 0.503719 | 0.001363 | 0.001566 | 0.001334 |
| explicit_inst_flat_set_test.test | RUN | 2.609803 | 19.320476 | 12.203442 | 0.001604 | 0.002762 | 0.001561 |
| explicit_inst_flat_map_test.test | RUN | 2.829887 | 20.041790 | 13.403341 | 0.001497 | 0.001567 | 0.001576 |
| explicit_inst_devector_test.test | RUN | 0.353314 | 2.405226 | 1.675938 | 0.001491 | 0.001543 | 0.001483 |
| explicit_inst_deque_test.test | RUN | 0.374722 | 2.562833 | 1.789455 | 0.001400 | 0.001544 | 0.001415 |
| devector_test.test | RUN | 4.935804 | 29.687276 | 21.763946 | 0.002794 | 0.003054 | 0.003770 |
| devector_options_test.test | RUN | 0.238745 | 1.392057 | 0.948822 | 0.001943 | 0.001854 | 0.001739 |
| deque_test.test | RUN | 2.981715 | 20.012410 | 15.852957 | 0.287307 | 0.312922 | 0.311283 |
| deque_options_test.test | RUN | 0.193646 | 0.533425 | 0.670947 | 0.001576 | 0.001621 | 0.001499 |
| copy_move_algo_test.test | RUN | 0.179159 | 0.616187 | 0.568411 | 0.001531 | 0.001779 | 0.001676 |
| common_iterator_test.test | RUN | 0.015925 | 0.037828 | 0.040186 | 0.000624 | 0.000712 | 0.001344 |
| boost_iterator_comp_test.test | RUN | 0.255263 | 0.723368 | 0.882863 | 0.001442 | 0.001559 | 0.001590 |
| allocator_traits_test.test | RUN | 0.152682 | 0.347606 | 0.404315 | 0.001435 | 0.001327 | 0.001581 |
| alloc_full_test.test | RUN | 0.165797 | 0.713836 | 0.617611 | 0.003779 | 0.003800 | 0.003762 |
| alloc_basic_test.test | RUN | 0.143373 | 0.486811 | 0.453103 | 0.001488 | 0.001576 | 0.001590 |
| adaptive_pool_test.test | RUN | 1.729530 | 11.322680 | 8.779517 | 0.007147 | 0.010422 | 0.011411 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.021× | 1.028×, 1.015× | 1.025× |
| clang | 1.037× | 1.029×, 1.046× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.007493s | 0.007001s | 0.007716s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000924s | 0.000918s | 0.000899s | byte equality observed |
| alloc_full_test.test | 8 | 0.002530s | 0.002556s | 0.002683s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000837s | 0.000869s | 0.000843s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000860s | 0.000884s | 0.000856s | byte equality observed |
| common_iterator_test.test | 10 | 0.000416s | 0.000420s | 0.000848s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001028s | 0.000958s | 0.000941s | byte equality observed |
| deque_options_test.test | 10 | 0.000933s | 0.000935s | 0.000884s | byte equality observed |
| deque_test.test | 1 | 0.303361s | 0.338106s | 0.340026s | byte equality observed |
| devector_options_test.test | 10 | 0.000981s | 0.000953s | 0.000952s | byte equality observed |
| devector_test.test | 6 | 0.002627s | 0.002707s | 0.003426s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000820s | 0.000833s | 0.000823s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000830s | 0.000823s | 0.000823s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000838s | 0.000816s | 0.000823s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000851s | 0.000821s | 0.000818s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000842s | 0.000809s | 0.000808s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000859s | 0.000827s | 0.000833s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000837s | 0.000814s | 0.000823s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000843s | 0.000813s | 0.000824s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000830s | 0.000811s | 0.000803s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000827s | 0.000811s | 0.000827s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000814s | 0.000794s | 0.000813s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000831s | 0.000796s | 0.000821s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000826s | 0.000798s | 0.000832s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.004864s | 0.004485s | 0.004683s | byte equality observed |
| flat_map_test.test | 4 | 0.005224s | 0.005025s | 0.004797s | byte equality observed |
| flat_set_adaptor_test.test | 5 | 0.004610s | 0.004111s | 0.004483s | byte equality observed |
| flat_set_test.test | 5 | 0.004652s | 0.004125s | 0.004424s | byte equality observed |
| flat_tree_test.test | 10 | 0.000824s | 0.000808s | 0.000831s | byte equality observed |
| global_resource_test.test | 10 | 0.000854s | 0.000828s | 0.000871s | byte equality observed |
| hub_api_test.test | 9 | 0.002195s | 0.001863s | 0.001876s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000856s | 0.000810s | 0.000831s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.055490s | 0.055053s | 0.054498s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000868s | 0.000882s | 0.000893s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000889s | 0.000892s | 0.000903s | byte equality observed |
| hub_sort_test.test | 1 | 0.412915s | 0.404341s | 0.393377s | byte equality observed |
| hub_stability_test.test | 10 | 0.001099s | 0.001043s | 0.001066s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000840s | 0.000832s | 0.000820s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000873s | 0.000864s | 0.000836s | byte equality observed |
| is_constructible_test.test | 10 | 0.000405s | 0.000388s | 0.000802s | byte equality observed |
| list_test.test | 2 | 0.012968s | 0.012917s | 0.013057s | byte equality observed |
| map_test.test | 3 | 0.006303s | 0.006156s | 0.006139s | byte equality observed |
| memory_resource_test.test | 10 | 0.000864s | 0.000824s | 0.000833s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000874s | 0.000837s | 0.000853s | byte equality observed |
| nest_api_test.test | 10 | 0.001401s | 0.001392s | 0.001410s | byte equality observed |
| nest_test.test | 10 | 0.000883s | 0.000867s | 0.000865s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001275s | 0.001251s | 0.001259s | byte equality observed |
| node_allocator_test.test | 4 | 0.005738s | 0.005505s | 0.005743s | byte equality observed |
| node_handle_test.test | 10 | 0.000842s | 0.000829s | 0.000851s | byte equality observed |
| null_iterators_test.test | 10 | 0.000843s | 0.000809s | 0.000847s | byte equality observed |
| pair_test.test | 10 | 0.000839s | 0.000803s | 0.000822s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000832s | 0.000799s | 0.000812s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000848s | 0.000794s | 0.000820s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000852s | 0.000792s | 0.000827s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000831s | 0.000790s | 0.000820s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000831s | 0.000812s | 0.000839s | byte equality observed |
| pmr_list_test.test | 10 | 0.000829s | 0.000825s | 0.000832s | byte equality observed |
| pmr_map_test.test | 10 | 0.000848s | 0.000810s | 0.000819s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000836s | 0.000832s | 0.000828s | byte equality observed |
| pmr_set_test.test | 10 | 0.000847s | 0.000830s | 0.000832s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000851s | 0.000840s | 0.000828s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000831s | 0.000825s | 0.000816s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000855s | 0.000831s | 0.000804s | byte equality observed |
| pmr_string_test.test | 10 | 0.000410s | 0.000410s | 0.000828s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000410s | 0.000410s | 0.000825s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000855s | 0.000855s | 0.000860s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000886s | 0.000843s | 0.000880s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000869s | 0.000881s | 0.000891s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000874s | 0.000879s | 0.000880s | byte equality observed |
| segtor_options_test.test | 10 | 0.000888s | 0.000883s | 0.000899s | byte equality observed |
| segtor_test.test | 1 | 0.259928s | 0.274689s | 0.270458s | byte equality observed |
| set_test.test | 3 | 0.008370s | 0.007626s | 0.008482s | byte equality observed |
| slist_test.test | 2 | 0.012714s | 0.012727s | 0.012969s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000906s | 0.000902s | 0.000890s | byte equality observed |
| small_vector_test.test | 7 | 0.001599s | 0.001549s | 0.002665s | byte equality observed |
| stable_vector_test.test | 1 | 0.020610s | 0.021101s | 0.021780s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000882s | 0.000853s | 0.000885s | byte equality observed |
| static_vector_test.test | 10 | 0.001128s | 0.001044s | 0.001088s | byte equality observed |
| string_options_test.test | 10 | 0.000859s | 0.000884s | 0.000859s | byte equality observed |
| string_test.test | 2 | 0.007971s | 0.008329s | 0.008252s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000829s | 0.000853s | 0.000846s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000894s | 0.000895s | 0.000912s | byte equality observed |
| throw_exception_test.test | 10 | 0.000820s | 0.000826s | 0.000841s | byte equality observed |
| tree_test.test | 10 | 0.000840s | 0.000789s | 0.000830s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000883s | 0.000874s | 0.000907s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000862s | 0.000798s | 0.000831s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000411s | 0.000384s | 0.000819s | byte equality observed |
| vector_options_test.test | 10 | 0.000982s | 0.000927s | 0.000968s | byte equality observed |
| vector_test.test | 5 | 0.002856s | 0.002864s | 0.003865s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50497786039).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
