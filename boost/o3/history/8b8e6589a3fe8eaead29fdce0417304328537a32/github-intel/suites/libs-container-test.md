# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.049037 | 29.492763 | 24.053401 | 0.004687 | 0.004273 | 0.005688 |
| vector_options_test.test | RUN | 0.270554 | 1.283739 | 0.981027 | 0.001444 | 0.001386 | 0.001293 |
| uses_allocator_test.test | RUN | 0.044447 | 0.094993 | 0.127128 | 0.000495 | 0.000517 | 0.001296 |
| uses_allocator_construction_test.test | RUN | 0.131965 | 0.370368 | 0.416465 | 0.001186 | 0.001427 | 0.001243 |
| unsynchronized_pool_resource_test.test | RUN | 0.182415 | 1.186996 | 0.564841 | 0.001254 | 0.001321 | 0.001179 |
| tree_test.test | RUN | 0.823924 | 4.417748 | 3.407455 | 0.001125 | 0.001233 | 0.001288 |
| throw_exception_test.test | RUN | 0.098915 | 0.233174 | 0.296674 | 0.001284 | 0.001340 | 0.001130 |
| synchronized_pool_resource_test.test | RUN | 0.182488 | 1.190214 | 0.578887 | 0.001199 | 0.001222 | 0.001209 |
| string_view_compat_test.test | RUN | 0.322047 | 2.364918 | 1.139212 | 0.001208 | 0.001252 | 0.001216 |
| string_test.test | RUN | 1.596171 | 9.153003 | 6.236975 | 0.012897 | 0.012541 | 0.013079 |
| string_options_test.test | RUN | 0.268938 | 1.933848 | 0.902424 | 0.001533 | 0.001419 | 0.001389 |
| static_vector_test.test | RUN | 1.528053 | 7.645370 | 6.337157 | 0.001723 | 0.001577 | 0.001767 |
| static_vector_options_test.test | RUN | 0.175436 | 0.486066 | 0.537615 | 0.001313 | 0.001298 | 0.001197 |
| stable_vector_test.test | RUN | 3.681242 | 16.144822 | 12.497378 | 0.032229 | 0.032090 | 0.033704 |
| small_vector_test.test | RUN | 2.452860 | 11.161485 | 8.834925 | 0.002940 | 0.002440 | 0.004344 |
| small_vector_options_test.test | RUN | 0.307917 | 1.298510 | 1.134428 | 0.001497 | 0.001321 | 0.001286 |
| slist_test.test | RUN | 2.069081 | 10.090628 | 7.820874 | 0.022931 | 0.021826 | 0.022400 |
| set_test.test | RUN | 2.965426 | 18.835595 | 14.275213 | 0.014178 | 0.012781 | 0.013746 |
| segtor_test.test | RUN | 4.375760 | 20.688745 | 15.894365 | 0.762211 | 0.750899 | 0.713470 |
| segtor_options_test.test | RUN | 0.208104 | 0.560590 | 0.683489 | 0.001277 | 0.001313 | 0.001193 |
| scoped_allocator_usage_test.test | RUN | 0.709516 | 2.956600 | 2.614319 | 0.001323 | 0.001167 | 0.001053 |
| scoped_allocator_adaptor_test.test | RUN | 0.333703 | 0.824444 | 1.127098 | 0.001346 | 0.001267 | 0.000991 |
| resource_adaptor_test.test | RUN | 0.162434 | 0.488867 | 0.492072 | 0.001238 | 0.001279 | 0.001235 |
| polymorphic_allocator_test.test | RUN | 0.134093 | 0.389051 | 0.415660 | 0.001242 | 0.001187 | 0.001172 |
| pmr_vector_test.test | RUN | 0.073253 | 0.143439 | 0.211346 | 0.000479 | 0.000504 | 0.001110 |
| pmr_string_test.test | RUN | 0.144202 | 0.305519 | 0.398484 | 0.000492 | 0.000476 | 0.001131 |
| pmr_stable_vector_test.test | RUN | 0.172550 | 0.511463 | 0.597610 | 0.001142 | 0.001170 | 0.001178 |
| pmr_small_vector_test.test | RUN | 0.087929 | 0.199461 | 0.281900 | 0.001146 | 0.001180 | 0.001243 |
| pmr_slist_test.test | RUN | 0.132595 | 0.700030 | 0.595495 | 0.001360 | 0.001308 | 0.001305 |
| pmr_set_test.test | RUN | 0.140842 | 0.338638 | 0.432015 | 0.001164 | 0.001206 | 0.001164 |
| pmr_nest_test.test | RUN | 0.107081 | 0.229145 | 0.285233 | 0.001265 | 0.001223 | 0.001373 |
| pmr_map_test.test | RUN | 0.149468 | 0.353778 | 0.429239 | 0.001171 | 0.001105 | 0.001122 |
| pmr_list_test.test | RUN | 0.095447 | 0.218288 | 0.297685 | 0.001147 | 0.001218 | 0.001113 |
| pmr_hub_test.test | RUN | 0.131516 | 0.298727 | 0.358206 | 0.001194 | 0.001115 | 0.001237 |
| pmr_flat_set_test.test | RUN | 0.101844 | 0.233736 | 0.300453 | 0.001274 | 0.001165 | 0.001055 |
| pmr_flat_map_test.test | RUN | 0.121895 | 0.267567 | 0.363275 | 0.001395 | 0.001298 | 0.001228 |
| pmr_devector_test.test | RUN | 0.082241 | 0.239590 | 0.275214 | 0.001158 | 0.001241 | 0.001139 |
| pmr_deque_test.test | RUN | 0.083986 | 0.198881 | 0.283254 | 0.001149 | 0.001309 | 0.001137 |
| pair_test.test | RUN | 0.207793 | 0.463787 | 0.601991 | 0.001388 | 0.001167 | 0.001312 |
| null_iterators_test.test | RUN | 0.330498 | 0.909209 | 1.038281 | 0.001262 | 0.001150 | 0.001255 |
| node_handle_test.test | RUN | 0.148580 | 1.200593 | 0.424798 | 0.001339 | 0.001339 | 0.001391 |
| node_allocator_test.test | RUN | 2.308985 | 12.594336 | 9.889478 | 0.009391 | 0.009027 | 0.009396 |
| new_delete_resource_test.test | RUN | 0.176667 | 0.718787 | 0.588212 | 0.001747 | 0.001743 | 0.001766 |
| nest_test.test | RUN | 0.490663 | 3.437307 | 2.100505 | 0.001316 | 0.001407 | 0.001201 |
| nest_api_test.test | RUN | 0.875317 | 6.616870 | 4.091292 | 0.002262 | 0.002475 | 0.002381 |
| monotonic_buffer_resource_test.test | RUN | 0.187220 | 1.300296 | 0.536790 | 0.001273 | 0.001225 | 0.001106 |
| memory_resource_test.test | RUN | 0.106694 | 0.362650 | 0.262562 | 0.001262 | 0.001252 | 0.001370 |
| map_test.test | RUN | 4.203179 | 21.529979 | 20.385072 | 0.010737 | 0.010048 | 0.009903 |
| list_test.test | RUN | 2.255604 | 10.923368 | 8.444378 | 0.021856 | 0.021888 | 0.022393 |
| is_constructible_test.test | RUN | 0.063252 | 0.128902 | 0.191694 | 0.000483 | 0.000560 | 0.001212 |
| insert_vs_emplace_test.test | RUN | 0.222329 | 0.850677 | 1.134178 | 0.001374 | 0.001219 | 0.001444 |
| hub_uses_allocator_test.test | RUN | 0.242264 | 0.723477 | 0.779737 | 0.001121 | 0.001250 | 0.001197 |
| hub_stability_test.test | RUN | 0.514255 | 3.411538 | 2.894579 | 0.001614 | 0.001678 | 0.001489 |
| hub_sort_test.test | RUN | 0.318490 | 1.550755 | 1.387992 | 0.540202 | 0.541036 | 0.502103 |
| hub_pocxx_test.test | RUN | 0.306291 | 1.822675 | 0.996137 | 0.001214 | 0.001342 | 0.001252 |
| hub_new_extended_alignment_test.test | RUN | 0.159151 | 0.546721 | 0.544857 | 0.001191 | 0.001226 | 0.001295 |
| hub_exception_safety_test.test | RUN | 0.731156 | 4.302546 | 2.897932 | 0.070169 | 0.064134 | 0.062365 |
| hub_empty_sort_test.test | RUN | 0.183347 | 0.491820 | 0.634367 | 0.001256 | 0.001184 | 0.001396 |
| hub_api_test.test | RUN | 2.264266 | 17.136997 | 9.015075 | 0.003485 | 0.003180 | 0.003058 |
| global_resource_test.test | RUN | 0.100432 | 0.332127 | 0.327453 | 0.001223 | 0.001293 | 0.001237 |
| flat_tree_test.test | RUN | 4.064079 | 27.095523 | 17.786708 | 0.001295 | 0.001264 | 0.001138 |
| flat_set_test.test | RUN | 5.020103 | 33.896288 | 22.938320 | 0.007550 | 0.006325 | 0.007078 |
| flat_set_adaptor_test.test | RUN | 3.728430 | 29.934878 | 17.828963 | 0.007714 | 0.006942 | 0.007197 |
| flat_map_test.test | RUN | 8.009633 | 51.171414 | 37.857149 | 0.008629 | 0.008038 | 0.007719 |
| flat_map_adaptor_test.test | RUN | 5.256438 | 37.156728 | 26.605978 | 0.007922 | 0.007653 | 0.007470 |
| explicit_inst_vector_test.test | RUN | 0.771284 | 4.980159 | 3.942822 | 0.001278 | 0.001193 | 0.001248 |
| explicit_inst_string_test.test | RUN | 1.136437 | 8.903827 | 5.489918 | 0.001180 | 0.001352 | 0.001390 |
| explicit_inst_static_vector_test.test | RUN | 0.095276 | 0.314600 | 0.372302 | 0.001244 | 0.001258 | 0.001393 |
| explicit_inst_stable_vector_test.test | RUN | 0.654541 | 3.150759 | 2.556432 | 0.001188 | 0.001260 | 0.001226 |
| explicit_inst_small_vector_test.test | RUN | 0.520398 | 2.900392 | 2.352951 | 0.001503 | 0.001191 | 0.001168 |
| explicit_inst_slist_test.test | RUN | 0.397204 | 2.590030 | 1.756502 | 0.001204 | 0.001173 | 0.001265 |
| explicit_inst_set_test.test | RUN | 0.550944 | 2.994276 | 2.126335 | 0.001152 | 0.001277 | 0.001259 |
| explicit_inst_map_test.test | RUN | 0.597192 | 3.159566 | 2.318482 | 0.001247 | 0.001288 | 0.001246 |
| explicit_inst_list_test.test | RUN | 0.134873 | 0.713353 | 0.588119 | 0.001242 | 0.001242 | 0.001264 |
| explicit_inst_flat_set_test.test | RUN | 3.268855 | 22.891180 | 13.850900 | 0.001258 | 0.001255 | 0.001220 |
| explicit_inst_flat_map_test.test | RUN | 3.622744 | 23.845601 | 15.388827 | 0.001241 | 0.001338 | 0.001221 |
| explicit_inst_devector_test.test | RUN | 0.446160 | 2.832291 | 1.902677 | 0.001361 | 0.001209 | 0.001178 |
| explicit_inst_deque_test.test | RUN | 0.449459 | 3.055692 | 2.034583 | 0.001237 | 0.001240 | 0.001165 |
| devector_test.test | RUN | 6.440242 | 34.610122 | 27.586202 | 0.003240 | 0.002946 | 0.003710 |
| devector_options_test.test | RUN | 0.290169 | 1.676204 | 1.052844 | 0.001417 | 0.001416 | 0.001245 |
| deque_test.test | RUN | 4.557640 | 23.590951 | 16.814158 | 0.362431 | 0.361432 | 0.440413 |
| deque_options_test.test | RUN | 0.218206 | 0.608833 | 0.744706 | 0.001326 | 0.001209 | 0.001415 |
| copy_move_algo_test.test | RUN | 0.198336 | 0.742010 | 0.697955 | 0.001604 | 0.001482 | 0.001521 |
| common_iterator_test.test | RUN | 0.013783 | 0.036012 | 0.038278 | 0.000607 | 0.000567 | 0.001284 |
| boost_iterator_comp_test.test | RUN | 0.280205 | 0.863529 | 0.920933 | 0.001118 | 0.001281 | 0.001360 |
| allocator_traits_test.test | RUN | 0.160158 | 0.374715 | 0.488876 | 0.001329 | 0.001290 | 0.001213 |
| alloc_full_test.test | RUN | 0.179364 | 0.807491 | 0.661393 | 0.003709 | 0.004201 | 0.004262 |
| alloc_basic_test.test | RUN | 0.154985 | 0.571779 | 0.527478 | 0.001447 | 0.001312 | 0.001478 |
| adaptive_pool_test.test | RUN | 2.296382 | 13.513250 | 6.771699 | 0.011685 | 0.011254 | 0.008851 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 1.011×, 1.007× | 0.996× |
| clang | 1.064× | 1.057×, 1.070× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008888s | 0.008154s | 0.008989s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000786s | 0.000808s | 0.000808s | byte equality observed |
| alloc_full_test.test | 8 | 0.002653s | 0.002673s | 0.002854s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000764s | 0.000751s | 0.000752s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000770s | 0.000760s | 0.000777s | byte equality observed |
| common_iterator_test.test | 10 | 0.000363s | 0.000358s | 0.000773s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001140s | 0.000913s | 0.000973s | byte equality observed |
| deque_options_test.test | 10 | 0.000830s | 0.000806s | 0.000804s | byte equality observed |
| deque_test.test | 1 | 0.370565s | 0.372903s | 0.446954s | byte equality observed |
| devector_options_test.test | 10 | 0.000871s | 0.000823s | 0.000815s | byte equality observed |
| devector_test.test | 6 | 0.002885s | 0.002763s | 0.003596s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000705s | 0.000694s | 0.000692s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000697s | 0.000680s | 0.000688s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000693s | 0.000694s | 0.000691s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000697s | 0.000687s | 0.000700s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000691s | 0.000690s | 0.000682s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000705s | 0.000686s | 0.000688s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000694s | 0.000688s | 0.000706s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000694s | 0.000699s | 0.000708s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000694s | 0.000706s | 0.000701s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000699s | 0.000709s | 0.000704s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000709s | 0.000690s | 0.000691s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000701s | 0.000714s | 0.000689s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000710s | 0.000703s | 0.000686s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005664s | 0.005318s | 0.005394s | byte equality observed |
| flat_map_test.test | 4 | 0.006132s | 0.005673s | 0.005504s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005524s | 0.004972s | 0.005308s | byte equality observed |
| flat_set_test.test | 4 | 0.005425s | 0.004810s | 0.005165s | byte equality observed |
| flat_tree_test.test | 10 | 0.000708s | 0.000716s | 0.000712s | byte equality observed |
| global_resource_test.test | 10 | 0.000742s | 0.000741s | 0.000728s | byte equality observed |
| hub_api_test.test | 8 | 0.002371s | 0.002216s | 0.002151s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000715s | 0.000712s | 0.000703s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.050307s | 0.052687s | 0.054561s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000776s | 0.000744s | 0.000787s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000760s | 0.000754s | 0.000749s | byte equality observed |
| hub_sort_test.test | 1 | 0.429696s | 0.437596s | 0.411691s | byte equality observed |
| hub_stability_test.test | 10 | 0.000948s | 0.000952s | 0.001017s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000742s | 0.000745s | 0.000758s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000725s | 0.000749s | 0.000761s | byte equality observed |
| is_constructible_test.test | 10 | 0.000340s | 0.000344s | 0.000718s | byte equality observed |
| list_test.test | 2 | 0.015294s | 0.015437s | 0.015939s | byte equality observed |
| map_test.test | 3 | 0.007546s | 0.007295s | 0.007211s | byte equality observed |
| memory_resource_test.test | 10 | 0.000742s | 0.000734s | 0.000747s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000751s | 0.000749s | 0.000760s | byte equality observed |
| nest_api_test.test | 10 | 0.001629s | 0.001628s | 0.001640s | byte equality observed |
| nest_test.test | 10 | 0.000750s | 0.000781s | 0.000776s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001096s | 0.001125s | 0.001128s | byte equality observed |
| node_allocator_test.test | 3 | 0.006519s | 0.006567s | 0.006671s | byte equality observed |
| node_handle_test.test | 10 | 0.000737s | 0.000743s | 0.000749s | byte equality observed |
| null_iterators_test.test | 10 | 0.000737s | 0.000719s | 0.000740s | byte equality observed |
| pair_test.test | 10 | 0.000730s | 0.000746s | 0.000748s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000721s | 0.000715s | 0.000731s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000724s | 0.000727s | 0.000717s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000704s | 0.000703s | 0.000734s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000708s | 0.000716s | 0.000731s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000717s | 0.000730s | 0.000738s | byte equality observed |
| pmr_list_test.test | 10 | 0.000719s | 0.000719s | 0.000736s | byte equality observed |
| pmr_map_test.test | 10 | 0.000714s | 0.000722s | 0.000722s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000721s | 0.000729s | 0.000736s | byte equality observed |
| pmr_set_test.test | 10 | 0.000714s | 0.000720s | 0.000721s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000717s | 0.000712s | 0.000731s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000720s | 0.000724s | 0.000716s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000722s | 0.000731s | 0.000733s | byte equality observed |
| pmr_string_test.test | 10 | 0.000352s | 0.000349s | 0.000778s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000353s | 0.000352s | 0.000791s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000753s | 0.000750s | 0.000811s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000735s | 0.000754s | 0.000787s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000751s | 0.000739s | 0.000810s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000730s | 0.000750s | 0.000791s | byte equality observed |
| segtor_options_test.test | 10 | 0.000786s | 0.000782s | 0.000802s | byte equality observed |
| segtor_test.test | 1 | 0.461269s | 0.461547s | 0.494015s | byte equality observed |
| set_test.test | 2 | 0.010793s | 0.009549s | 0.010308s | byte equality observed |
| slist_test.test | 2 | 0.016123s | 0.015889s | 0.015925s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000819s | 0.000798s | 0.000819s | byte equality observed |
| small_vector_test.test | 7 | 0.001686s | 0.001559s | 0.002742s | byte equality observed |
| stable_vector_test.test | 1 | 0.027561s | 0.027966s | 0.028480s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000788s | 0.000744s | 0.000805s | byte equality observed |
| static_vector_test.test | 10 | 0.001027s | 0.000966s | 0.001006s | byte equality observed |
| string_options_test.test | 10 | 0.000776s | 0.000777s | 0.000762s | byte equality observed |
| string_test.test | 3 | 0.008908s | 0.008913s | 0.009265s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000746s | 0.000731s | 0.000740s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000765s | 0.000758s | 0.000763s | byte equality observed |
| throw_exception_test.test | 10 | 0.000724s | 0.000720s | 0.000721s | byte equality observed |
| tree_test.test | 10 | 0.000718s | 0.000722s | 0.000705s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000762s | 0.000771s | 0.000757s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000725s | 0.000720s | 0.000728s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000341s | 0.000339s | 0.000709s | byte equality observed |
| vector_options_test.test | 10 | 0.000842s | 0.000825s | 0.000821s | byte equality observed |
| vector_test.test | 5 | 0.002885s | 0.002941s | 0.003910s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
