# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 5.562786 | 29.961641 | 23.682824 | 0.004430 | 0.004472 | 0.005815 |
| vector_options_test.test | RUN | 0.262855 | 1.292054 | 0.972346 | 0.001435 | 0.001557 | 0.001470 |
| uses_allocator_test.test | RUN | 0.042351 | 0.098302 | 0.116906 | 0.000520 | 0.000484 | 0.001088 |
| uses_allocator_construction_test.test | RUN | 0.131507 | 0.375934 | 0.428081 | 0.001333 | 0.001346 | 0.001136 |
| unsynchronized_pool_resource_test.test | RUN | 0.178134 | 1.213943 | 0.557852 | 0.001405 | 0.001437 | 0.001358 |
| tree_test.test | RUN | 0.811327 | 4.527554 | 3.288707 | 0.001407 | 0.001354 | 0.001184 |
| throw_exception_test.test | RUN | 0.096473 | 0.230875 | 0.287303 | 0.001245 | 0.001302 | 0.001156 |
| synchronized_pool_resource_test.test | RUN | 0.176209 | 1.185891 | 0.570118 | 0.001371 | 0.001386 | 0.001330 |
| string_view_compat_test.test | RUN | 0.298386 | 2.406299 | 1.112032 | 0.001309 | 0.001436 | 0.001304 |
| string_test.test | RUN | 1.369699 | 9.298727 | 6.248037 | 0.014084 | 0.012699 | 0.013137 |
| string_options_test.test | RUN | 0.242976 | 1.955188 | 0.982341 | 0.001167 | 0.001437 | 0.001325 |
| static_vector_test.test | RUN | 1.383973 | 7.869286 | 6.331009 | 0.001781 | 0.001724 | 0.001612 |
| static_vector_options_test.test | RUN | 0.168599 | 0.496630 | 0.545610 | 0.001368 | 0.001566 | 0.001219 |
| stable_vector_test.test | RUN | 3.191223 | 16.592367 | 12.178924 | 0.031560 | 0.032235 | 0.033062 |
| small_vector_test.test | RUN | 2.082068 | 11.396984 | 8.804376 | 0.002584 | 0.002718 | 0.004374 |
| small_vector_options_test.test | RUN | 0.295514 | 1.328847 | 1.120312 | 0.001289 | 0.001395 | 0.001341 |
| slist_test.test | RUN | 1.921280 | 10.285656 | 7.747060 | 0.022968 | 0.022696 | 0.021447 |
| set_test.test | RUN | 3.019563 | 19.300547 | 14.290776 | 0.014469 | 0.012874 | 0.013599 |
| segtor_test.test | RUN | 3.805540 | 20.743637 | 16.027563 | 0.708424 | 0.748884 | 0.709020 |
| segtor_options_test.test | RUN | 0.187108 | 0.562092 | 0.674817 | 0.001179 | 0.001456 | 0.001241 |
| scoped_allocator_usage_test.test | RUN | 0.675242 | 3.023015 | 2.624153 | 0.001128 | 0.001417 | 0.001168 |
| scoped_allocator_adaptor_test.test | RUN | 0.294706 | 0.818074 | 1.133167 | 0.001188 | 0.001249 | 0.001305 |
| resource_adaptor_test.test | RUN | 0.151166 | 0.495269 | 0.492342 | 0.001273 | 0.001395 | 0.001118 |
| polymorphic_allocator_test.test | RUN | 0.127835 | 0.397538 | 0.420092 | 0.001134 | 0.001305 | 0.001086 |
| pmr_vector_test.test | RUN | 0.070270 | 0.145681 | 0.214407 | 0.000462 | 0.000512 | 0.001111 |
| pmr_string_test.test | RUN | 0.142591 | 0.308356 | 0.412484 | 0.000502 | 0.000601 | 0.001189 |
| pmr_stable_vector_test.test | RUN | 0.162172 | 0.524829 | 0.610981 | 0.001170 | 0.001318 | 0.001062 |
| pmr_small_vector_test.test | RUN | 0.087611 | 0.202466 | 0.271644 | 0.001171 | 0.001298 | 0.001106 |
| pmr_slist_test.test | RUN | 0.123212 | 0.689194 | 0.603177 | 0.001137 | 0.001228 | 0.001242 |
| pmr_set_test.test | RUN | 0.136995 | 0.346184 | 0.427512 | 0.001261 | 0.001402 | 0.001268 |
| pmr_nest_test.test | RUN | 0.106328 | 0.237086 | 0.270508 | 0.001158 | 0.001231 | 0.001150 |
| pmr_map_test.test | RUN | 0.140117 | 0.361770 | 0.434552 | 0.001202 | 0.001171 | 0.001234 |
| pmr_list_test.test | RUN | 0.094214 | 0.221297 | 0.276628 | 0.001216 | 0.001229 | 0.001084 |
| pmr_hub_test.test | RUN | 0.128080 | 0.305125 | 0.377658 | 0.001075 | 0.001205 | 0.001195 |
| pmr_flat_set_test.test | RUN | 0.101274 | 0.239881 | 0.328062 | 0.001090 | 0.001165 | 0.001173 |
| pmr_flat_map_test.test | RUN | 0.120302 | 0.278794 | 0.350845 | 0.001175 | 0.001194 | 0.001243 |
| pmr_devector_test.test | RUN | 0.079240 | 0.242142 | 0.285059 | 0.001029 | 0.001414 | 0.001102 |
| pmr_deque_test.test | RUN | 0.078982 | 0.198097 | 0.287290 | 0.001175 | 0.001494 | 0.001156 |
| pair_test.test | RUN | 0.205081 | 0.473293 | 0.575062 | 0.001246 | 0.001427 | 0.001291 |
| null_iterators_test.test | RUN | 0.322134 | 0.946363 | 1.025385 | 0.001181 | 0.001544 | 0.001286 |
| node_handle_test.test | RUN | 0.143016 | 1.223858 | 0.397262 | 0.001124 | 0.001491 | 0.001211 |
| node_allocator_test.test | RUN | 2.308303 | 12.617054 | 9.629497 | 0.008973 | 0.009475 | 0.009013 |
| new_delete_resource_test.test | RUN | 0.178730 | 0.721020 | 0.572920 | 0.001604 | 0.001825 | 0.001701 |
| nest_test.test | RUN | 0.418760 | 3.429752 | 2.066274 | 0.001181 | 0.001348 | 0.001325 |
| nest_api_test.test | RUN | 0.782616 | 6.653013 | 4.046260 | 0.002235 | 0.002683 | 0.002298 |
| monotonic_buffer_resource_test.test | RUN | 0.155449 | 1.325782 | 0.567376 | 0.001215 | 0.001313 | 0.000988 |
| memory_resource_test.test | RUN | 0.104083 | 0.363822 | 0.256630 | 0.001176 | 0.001347 | 0.001036 |
| map_test.test | RUN | 4.016010 | 21.925309 | 20.296905 | 0.010666 | 0.010209 | 0.009947 |
| list_test.test | RUN | 2.072139 | 11.273364 | 8.429595 | 0.020798 | 0.022804 | 0.022496 |
| is_constructible_test.test | RUN | 0.064732 | 0.126414 | 0.188158 | 0.000465 | 0.000582 | 0.001129 |
| insert_vs_emplace_test.test | RUN | 0.207233 | 0.855776 | 1.114250 | 0.001360 | 0.001464 | 0.001119 |
| hub_uses_allocator_test.test | RUN | 0.226482 | 0.743857 | 0.767459 | 0.001052 | 0.001476 | 0.001159 |
| hub_stability_test.test | RUN | 0.511300 | 3.559696 | 2.834055 | 0.001495 | 0.001713 | 0.001684 |
| hub_sort_test.test | RUN | 0.318153 | 1.556655 | 1.371512 | 0.527938 | 0.546895 | 0.503623 |
| hub_pocxx_test.test | RUN | 0.295036 | 1.822420 | 0.997863 | 0.001185 | 0.001561 | 0.001236 |
| hub_new_extended_alignment_test.test | RUN | 0.158005 | 0.563841 | 0.538457 | 0.001303 | 0.001529 | 0.001250 |
| hub_exception_safety_test.test | RUN | 0.599626 | 4.477855 | 2.907308 | 0.058559 | 0.073466 | 0.063853 |
| hub_empty_sort_test.test | RUN | 0.177567 | 0.498133 | 0.628624 | 0.001182 | 0.001337 | 0.001192 |
| hub_api_test.test | RUN | 1.975668 | 18.084091 | 9.217853 | 0.003430 | 0.003403 | 0.003021 |
| global_resource_test.test | RUN | 0.094176 | 0.338942 | 0.311491 | 0.001178 | 0.001424 | 0.001385 |
| flat_tree_test.test | RUN | 3.834703 | 27.422855 | 17.512057 | 0.001215 | 0.001149 | 0.001167 |
| flat_set_test.test | RUN | 4.734889 | 34.933092 | 22.681721 | 0.007381 | 0.006743 | 0.006861 |
| flat_set_adaptor_test.test | RUN | 3.535715 | 30.819276 | 17.675072 | 0.007424 | 0.007078 | 0.007094 |
| flat_map_test.test | RUN | 7.661085 | 51.893747 | 37.322579 | 0.008568 | 0.008374 | 0.007560 |
| flat_map_adaptor_test.test | RUN | 4.815875 | 37.511912 | 26.069004 | 0.007664 | 0.007593 | 0.007470 |
| explicit_inst_vector_test.test | RUN | 0.747863 | 5.083708 | 3.877677 | 0.001121 | 0.001171 | 0.001046 |
| explicit_inst_string_test.test | RUN | 1.019205 | 9.014144 | 5.455528 | 0.001223 | 0.001400 | 0.001202 |
| explicit_inst_static_vector_test.test | RUN | 0.093464 | 0.333397 | 0.357259 | 0.001078 | 0.001380 | 0.001053 |
| explicit_inst_stable_vector_test.test | RUN | 0.597263 | 3.247984 | 2.455838 | 0.001166 | 0.001331 | 0.001051 |
| explicit_inst_small_vector_test.test | RUN | 0.506112 | 2.916622 | 2.284383 | 0.001252 | 0.001222 | 0.001076 |
| explicit_inst_slist_test.test | RUN | 0.384272 | 2.634297 | 1.787944 | 0.001131 | 0.001274 | 0.001213 |
| explicit_inst_set_test.test | RUN | 0.532194 | 3.044608 | 2.064818 | 0.001161 | 0.001416 | 0.001073 |
| explicit_inst_map_test.test | RUN | 0.579110 | 3.176181 | 2.231082 | 0.001234 | 0.001393 | 0.001175 |
| explicit_inst_list_test.test | RUN | 0.132921 | 0.731290 | 0.569496 | 0.001185 | 0.001508 | 0.001134 |
| explicit_inst_flat_set_test.test | RUN | 3.129334 | 23.283463 | 13.372179 | 0.001207 | 0.001259 | 0.001178 |
| explicit_inst_flat_map_test.test | RUN | 3.379262 | 24.444216 | 15.081555 | 0.001330 | 0.001448 | 0.001249 |
| explicit_inst_devector_test.test | RUN | 0.409590 | 2.841377 | 1.912545 | 0.001176 | 0.001384 | 0.001127 |
| explicit_inst_deque_test.test | RUN | 0.425922 | 3.102587 | 2.017157 | 0.001277 | 0.001267 | 0.001146 |
| devector_test.test | RUN | 6.104327 | 38.661464 | 27.554343 | 0.002986 | 0.003196 | 0.003725 |
| devector_options_test.test | RUN | 0.267716 | 1.700927 | 1.040165 | 0.001376 | 0.001485 | 0.001394 |
| deque_test.test | RUN | 3.652661 | 22.823059 | 14.371331 | 0.362506 | 0.367579 | 0.436254 |
| deque_options_test.test | RUN | 0.197000 | 0.578562 | 0.751506 | 0.001193 | 0.001432 | 0.001334 |
| copy_move_algo_test.test | RUN | 0.182810 | 0.744160 | 0.669412 | 0.001608 | 0.001633 | 0.001417 |
| common_iterator_test.test | RUN | 0.012460 | 0.035884 | 0.034011 | 0.000450 | 0.000634 | 0.001195 |
| boost_iterator_comp_test.test | RUN | 0.264656 | 0.887332 | 0.945727 | 0.001139 | 0.001407 | 0.001083 |
| allocator_traits_test.test | RUN | 0.147756 | 0.378255 | 0.448962 | 0.001058 | 0.001404 | 0.001316 |
| alloc_full_test.test | RUN | 0.176967 | 0.817621 | 0.709379 | 0.003886 | 0.003950 | 0.003814 |
| alloc_basic_test.test | RUN | 0.146410 | 0.566434 | 0.508945 | 0.001303 | 0.001392 | 0.001347 |
| adaptive_pool_test.test | RUN | 2.252895 | 9.498706 | 9.797084 | 0.008527 | 0.008149 | 0.012297 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.014× | 1.014×, 1.014× | 1.000× |
| clang | 1.066× | 1.065×, 1.067× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008891s | 0.008082s | 0.009106s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000806s | 0.000810s | 0.000797s | byte equality observed |
| alloc_full_test.test | 7 | 0.002661s | 0.002703s | 0.002875s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000753s | 0.000758s | 0.000748s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000793s | 0.000791s | 0.000766s | byte equality observed |
| common_iterator_test.test | 10 | 0.000366s | 0.000362s | 0.000762s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001163s | 0.000902s | 0.000995s | byte equality observed |
| deque_options_test.test | 10 | 0.000831s | 0.000841s | 0.000815s | byte equality observed |
| deque_test.test | 1 | 0.372774s | 0.370394s | 0.446538s | byte equality observed |
| devector_options_test.test | 10 | 0.000876s | 0.000832s | 0.000836s | byte equality observed |
| devector_test.test | 5 | 0.002861s | 0.002845s | 0.003623s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000706s | 0.000706s | 0.000704s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000699s | 0.000699s | 0.000698s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000715s | 0.000715s | 0.000707s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000715s | 0.000716s | 0.000702s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000700s | 0.000693s | 0.000700s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000718s | 0.000707s | 0.000698s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000705s | 0.000713s | 0.000711s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000715s | 0.000711s | 0.000700s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000707s | 0.000723s | 0.000694s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000717s | 0.000716s | 0.000701s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000693s | 0.000697s | 0.000695s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000721s | 0.000713s | 0.000701s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000710s | 0.000707s | 0.000724s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005650s | 0.005338s | 0.005418s | byte equality observed |
| flat_map_test.test | 4 | 0.006136s | 0.005697s | 0.005519s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005496s | 0.005009s | 0.005300s | byte equality observed |
| flat_set_test.test | 4 | 0.005461s | 0.004827s | 0.005183s | byte equality observed |
| flat_tree_test.test | 10 | 0.000712s | 0.000717s | 0.000748s | byte equality observed |
| global_resource_test.test | 10 | 0.000737s | 0.000758s | 0.000759s | byte equality observed |
| hub_api_test.test | 8 | 0.002541s | 0.002221s | 0.002172s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000720s | 0.000729s | 0.000738s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.050711s | 0.054478s | 0.053496s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000774s | 0.000768s | 0.000767s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000760s | 0.000760s | 0.000761s | byte equality observed |
| hub_sort_test.test | 1 | 0.428168s | 0.437100s | 0.412287s | byte equality observed |
| hub_stability_test.test | 10 | 0.000959s | 0.000967s | 0.000975s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000732s | 0.000742s | 0.000722s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000763s | 0.000766s | 0.000772s | byte equality observed |
| is_constructible_test.test | 10 | 0.000350s | 0.000344s | 0.000713s | byte equality observed |
| list_test.test | 2 | 0.015392s | 0.015412s | 0.016010s | byte equality observed |
| map_test.test | 3 | 0.007556s | 0.007284s | 0.007208s | byte equality observed |
| memory_resource_test.test | 10 | 0.000747s | 0.000747s | 0.000745s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000757s | 0.000753s | 0.000766s | byte equality observed |
| nest_api_test.test | 10 | 0.001632s | 0.001636s | 0.001643s | byte equality observed |
| nest_test.test | 10 | 0.000770s | 0.000783s | 0.000776s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001115s | 0.001082s | 0.001113s | byte equality observed |
| node_allocator_test.test | 3 | 0.006577s | 0.006594s | 0.006664s | byte equality observed |
| node_handle_test.test | 10 | 0.000752s | 0.000746s | 0.000763s | byte equality observed |
| null_iterators_test.test | 10 | 0.000743s | 0.000726s | 0.000744s | byte equality observed |
| pair_test.test | 10 | 0.000741s | 0.000743s | 0.000749s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000722s | 0.000732s | 0.000715s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000721s | 0.000725s | 0.000727s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000730s | 0.000713s | 0.000736s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000720s | 0.000730s | 0.000736s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000734s | 0.000722s | 0.000729s | byte equality observed |
| pmr_list_test.test | 10 | 0.000726s | 0.000720s | 0.000727s | byte equality observed |
| pmr_map_test.test | 10 | 0.000739s | 0.000737s | 0.000739s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000734s | 0.000747s | 0.000734s | byte equality observed |
| pmr_set_test.test | 10 | 0.000725s | 0.000737s | 0.000727s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000730s | 0.000723s | 0.000732s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000729s | 0.000721s | 0.000730s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000726s | 0.000729s | 0.000763s | byte equality observed |
| pmr_string_test.test | 10 | 0.000349s | 0.000348s | 0.000722s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000357s | 0.000357s | 0.000790s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000744s | 0.000751s | 0.000804s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000757s | 0.000758s | 0.000836s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000745s | 0.000748s | 0.000815s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000738s | 0.000744s | 0.000781s | byte equality observed |
| segtor_options_test.test | 10 | 0.000799s | 0.000789s | 0.000802s | byte equality observed |
| segtor_test.test | 1 | 0.457376s | 0.465010s | 0.499215s | byte equality observed |
| set_test.test | 2 | 0.010712s | 0.009482s | 0.010310s | byte equality observed |
| slist_test.test | 2 | 0.016133s | 0.015927s | 0.015974s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000830s | 0.000804s | 0.000820s | byte equality observed |
| small_vector_test.test | 7 | 0.001680s | 0.001566s | 0.002732s | byte equality observed |
| stable_vector_test.test | 1 | 0.027533s | 0.027870s | 0.028397s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000783s | 0.000748s | 0.000781s | byte equality observed |
| static_vector_test.test | 10 | 0.001049s | 0.000966s | 0.001009s | byte equality observed |
| string_options_test.test | 10 | 0.000772s | 0.000781s | 0.000755s | byte equality observed |
| string_test.test | 2 | 0.009140s | 0.008945s | 0.009284s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000732s | 0.000741s | 0.000734s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000773s | 0.000778s | 0.000763s | byte equality observed |
| throw_exception_test.test | 10 | 0.000719s | 0.000709s | 0.000713s | byte equality observed |
| tree_test.test | 10 | 0.000709s | 0.000696s | 0.000717s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000765s | 0.000767s | 0.000762s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000718s | 0.000702s | 0.000713s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000341s | 0.000315s | 0.000688s | byte equality observed |
| vector_options_test.test | 10 | 0.000836s | 0.000824s | 0.000834s | byte equality observed |
| vector_test.test | 5 | 0.002959s | 0.002946s | 0.003936s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
