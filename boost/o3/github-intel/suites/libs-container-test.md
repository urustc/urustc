# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.270844 | 29.497583 | 23.767498 | 0.004121 | 0.004361 | 0.005857 |
| vector_options_test.test | RUN | 0.273117 | 1.278025 | 0.960494 | 0.001360 | 0.001397 | 0.001266 |
| uses_allocator_test.test | RUN | 0.041875 | 0.097896 | 0.121367 | 0.000464 | 0.000509 | 0.001126 |
| uses_allocator_construction_test.test | RUN | 0.134245 | 0.372083 | 0.433819 | 0.001116 | 0.001360 | 0.001096 |
| unsynchronized_pool_resource_test.test | RUN | 0.181261 | 1.185726 | 0.578195 | 0.001091 | 0.001372 | 0.001331 |
| tree_test.test | RUN | 0.813205 | 4.382991 | 3.393409 | 0.001035 | 0.001343 | 0.001083 |
| throw_exception_test.test | RUN | 0.094571 | 0.247157 | 0.289459 | 0.001009 | 0.001293 | 0.001194 |
| synchronized_pool_resource_test.test | RUN | 0.179509 | 1.175830 | 0.571312 | 0.001060 | 0.001388 | 0.001293 |
| string_view_compat_test.test | RUN | 0.312240 | 2.367511 | 1.123242 | 0.001040 | 0.001260 | 0.001177 |
| string_test.test | RUN | 1.642182 | 9.089912 | 6.272430 | 0.013577 | 0.012668 | 0.013179 |
| string_options_test.test | RUN | 0.253614 | 1.922579 | 0.905078 | 0.000814 | 0.001420 | 0.001269 |
| static_vector_test.test | RUN | 1.517940 | 7.640748 | 6.207416 | 0.001616 | 0.001794 | 0.001613 |
| static_vector_options_test.test | RUN | 0.169443 | 0.490065 | 0.537313 | 0.001215 | 0.001380 | 0.001218 |
| stable_vector_test.test | RUN | 3.693250 | 16.253536 | 12.184564 | 0.031462 | 0.032249 | 0.033097 |
| small_vector_test.test | RUN | 2.486164 | 11.341889 | 8.688752 | 0.002696 | 0.002587 | 0.004031 |
| small_vector_options_test.test | RUN | 0.302712 | 1.313761 | 1.135120 | 0.001387 | 0.001458 | 0.001304 |
| slist_test.test | RUN | 2.126499 | 10.257681 | 7.602142 | 0.021794 | 0.022842 | 0.022973 |
| set_test.test | RUN | 3.077300 | 18.906369 | 14.233521 | 0.014585 | 0.012848 | 0.013443 |
| segtor_test.test | RUN | 4.612219 | 20.688528 | 15.995308 | 0.756039 | 0.760349 | 0.721319 |
| segtor_options_test.test | RUN | 0.203938 | 0.558115 | 0.671618 | 0.001349 | 0.001459 | 0.001400 |
| scoped_allocator_usage_test.test | RUN | 0.698014 | 3.000539 | 2.597657 | 0.001329 | 0.001279 | 0.001103 |
| scoped_allocator_adaptor_test.test | RUN | 0.334823 | 0.814204 | 1.098313 | 0.001188 | 0.001288 | 0.001269 |
| resource_adaptor_test.test | RUN | 0.160238 | 0.482260 | 0.508927 | 0.001231 | 0.001330 | 0.001347 |
| polymorphic_allocator_test.test | RUN | 0.132981 | 0.395569 | 0.425882 | 0.001250 | 0.001330 | 0.001114 |
| pmr_vector_test.test | RUN | 0.072695 | 0.144365 | 0.199418 | 0.000478 | 0.000504 | 0.001181 |
| pmr_string_test.test | RUN | 0.142835 | 0.306291 | 0.414747 | 0.000496 | 0.000488 | 0.001168 |
| pmr_stable_vector_test.test | RUN | 0.169585 | 0.514645 | 0.572497 | 0.001189 | 0.001179 | 0.001202 |
| pmr_small_vector_test.test | RUN | 0.085928 | 0.199547 | 0.272245 | 0.001241 | 0.001244 | 0.001121 |
| pmr_slist_test.test | RUN | 0.127677 | 0.708494 | 0.583201 | 0.001342 | 0.001183 | 0.001064 |
| pmr_set_test.test | RUN | 0.134560 | 0.338936 | 0.430211 | 0.001210 | 0.001206 | 0.001218 |
| pmr_nest_test.test | RUN | 0.105158 | 0.234352 | 0.282619 | 0.001229 | 0.001308 | 0.001242 |
| pmr_map_test.test | RUN | 0.144462 | 0.346969 | 0.418200 | 0.001138 | 0.001060 | 0.001236 |
| pmr_list_test.test | RUN | 0.084590 | 0.217406 | 0.299417 | 0.001189 | 0.001271 | 0.001175 |
| pmr_hub_test.test | RUN | 0.134497 | 0.300016 | 0.369046 | 0.001030 | 0.001193 | 0.001033 |
| pmr_flat_set_test.test | RUN | 0.104646 | 0.236177 | 0.326112 | 0.001269 | 0.001346 | 0.001080 |
| pmr_flat_map_test.test | RUN | 0.125014 | 0.272533 | 0.356865 | 0.001231 | 0.001248 | 0.001109 |
| pmr_devector_test.test | RUN | 0.082022 | 0.239890 | 0.286385 | 0.001184 | 0.001223 | 0.001129 |
| pmr_deque_test.test | RUN | 0.078060 | 0.196868 | 0.261605 | 0.001194 | 0.001213 | 0.001176 |
| pair_test.test | RUN | 0.204560 | 0.467439 | 0.594307 | 0.001270 | 0.001219 | 0.001152 |
| null_iterators_test.test | RUN | 0.318354 | 0.939536 | 0.977559 | 0.001314 | 0.001428 | 0.001110 |
| node_handle_test.test | RUN | 0.147862 | 1.214809 | 0.422098 | 0.001170 | 0.001324 | 0.001105 |
| node_allocator_test.test | RUN | 2.518810 | 12.678720 | 9.723857 | 0.008974 | 0.008674 | 0.009158 |
| new_delete_resource_test.test | RUN | 0.173146 | 0.719654 | 0.564257 | 0.001704 | 0.001833 | 0.001797 |
| nest_test.test | RUN | 0.489435 | 3.409010 | 2.053001 | 0.001309 | 0.001490 | 0.001412 |
| nest_api_test.test | RUN | 0.881401 | 6.376223 | 4.089680 | 0.002229 | 0.002355 | 0.002210 |
| monotonic_buffer_resource_test.test | RUN | 0.184881 | 1.300470 | 0.573528 | 0.001124 | 0.001275 | 0.001015 |
| memory_resource_test.test | RUN | 0.103891 | 0.356091 | 0.259357 | 0.001109 | 0.001192 | 0.001007 |
| map_test.test | RUN | 4.473259 | 21.405820 | 20.180481 | 0.010622 | 0.009978 | 0.009761 |
| list_test.test | RUN | 2.338093 | 10.904389 | 8.337459 | 0.022642 | 0.022105 | 0.022412 |
| is_constructible_test.test | RUN | 0.064325 | 0.116418 | 0.189135 | 0.000504 | 0.000519 | 0.001258 |
| insert_vs_emplace_test.test | RUN | 0.227670 | 0.856608 | 1.108719 | 0.001354 | 0.001185 | 0.001250 |
| hub_uses_allocator_test.test | RUN | 0.235993 | 0.699936 | 0.774305 | 0.001229 | 0.001235 | 0.001199 |
| hub_stability_test.test | RUN | 0.512697 | 3.452061 | 2.844380 | 0.001604 | 0.001588 | 0.001461 |
| hub_sort_test.test | RUN | 0.322326 | 1.540257 | 1.375172 | 0.526659 | 0.534448 | 0.503196 |
| hub_pocxx_test.test | RUN | 0.285918 | 1.799338 | 1.009314 | 0.001129 | 0.001224 | 0.001314 |
| hub_new_extended_alignment_test.test | RUN | 0.157038 | 0.541120 | 0.531874 | 0.001216 | 0.001156 | 0.001168 |
| hub_exception_safety_test.test | RUN | 0.743948 | 4.350733 | 2.885317 | 0.057498 | 0.062944 | 0.065402 |
| hub_empty_sort_test.test | RUN | 0.183634 | 0.485842 | 0.599079 | 0.001180 | 0.001323 | 0.001107 |
| hub_api_test.test | RUN | 2.265529 | 17.304278 | 9.296236 | 0.003462 | 0.003445 | 0.003138 |
| global_resource_test.test | RUN | 0.100103 | 0.326630 | 0.312575 | 0.001187 | 0.001291 | 0.001298 |
| flat_tree_test.test | RUN | 4.267753 | 27.130650 | 17.559970 | 0.001204 | 0.001203 | 0.001277 |
| flat_set_test.test | RUN | 5.197048 | 33.770127 | 22.695386 | 0.007317 | 0.006015 | 0.006794 |
| flat_set_adaptor_test.test | RUN | 4.047301 | 30.062263 | 17.529535 | 0.007623 | 0.006843 | 0.007099 |
| flat_map_test.test | RUN | 8.310264 | 50.996245 | 37.079714 | 0.007685 | 0.008024 | 0.007497 |
| flat_map_adaptor_test.test | RUN | 5.638942 | 36.795421 | 26.003255 | 0.007663 | 0.007473 | 0.007526 |
| explicit_inst_vector_test.test | RUN | 0.786179 | 4.963351 | 3.872978 | 0.001119 | 0.001313 | 0.001179 |
| explicit_inst_string_test.test | RUN | 1.111313 | 8.987226 | 5.446474 | 0.001216 | 0.001284 | 0.001119 |
| explicit_inst_static_vector_test.test | RUN | 0.090138 | 0.319307 | 0.361646 | 0.001129 | 0.001259 | 0.001243 |
| explicit_inst_stable_vector_test.test | RUN | 0.641753 | 3.213327 | 2.466454 | 0.001612 | 0.001338 | 0.000986 |
| explicit_inst_small_vector_test.test | RUN | 0.522963 | 2.873395 | 2.278337 | 0.001081 | 0.001505 | 0.001226 |
| explicit_inst_slist_test.test | RUN | 0.394665 | 2.604402 | 1.768424 | 0.001130 | 0.001240 | 0.001323 |
| explicit_inst_set_test.test | RUN | 0.545121 | 2.990141 | 2.037991 | 0.001122 | 0.001339 | 0.001099 |
| explicit_inst_map_test.test | RUN | 0.604253 | 3.140134 | 2.241202 | 0.001300 | 0.001276 | 0.001112 |
| explicit_inst_list_test.test | RUN | 0.141737 | 0.714543 | 0.557983 | 0.001119 | 0.001397 | 0.001073 |
| explicit_inst_flat_set_test.test | RUN | 3.606305 | 22.610136 | 13.247506 | 0.001182 | 0.001298 | 0.001212 |
| explicit_inst_flat_map_test.test | RUN | 3.925787 | 23.575681 | 14.945398 | 0.001354 | 0.001154 | 0.001235 |
| explicit_inst_devector_test.test | RUN | 0.462364 | 2.806155 | 1.914886 | 0.001154 | 0.001202 | 0.001174 |
| explicit_inst_deque_test.test | RUN | 0.444587 | 2.990626 | 2.065197 | 0.001075 | 0.001200 | 0.001147 |
| devector_test.test | RUN | 6.498323 | 37.040809 | 24.878892 | 0.002986 | 0.003018 | 0.003668 |
| devector_options_test.test | RUN | 0.281219 | 1.662357 | 1.039489 | 0.001560 | 0.001372 | 0.001272 |
| deque_test.test | RUN | 4.963174 | 21.926699 | 17.094316 | 0.409460 | 0.363330 | 0.436597 |
| deque_options_test.test | RUN | 0.202273 | 0.597596 | 0.721187 | 0.001149 | 0.001304 | 0.001268 |
| copy_move_algo_test.test | RUN | 0.196487 | 0.717372 | 0.613096 | 0.001569 | 0.001385 | 0.001310 |
| common_iterator_test.test | RUN | 0.013151 | 0.034158 | 0.036397 | 0.000450 | 0.000470 | 0.001128 |
| boost_iterator_comp_test.test | RUN | 0.276702 | 0.857333 | 1.015054 | 0.001199 | 0.001203 | 0.001219 |
| allocator_traits_test.test | RUN | 0.154883 | 0.372930 | 0.457283 | 0.001093 | 0.001155 | 0.001281 |
| alloc_full_test.test | RUN | 0.175502 | 0.789964 | 0.691418 | 0.003099 | 0.003868 | 0.003886 |
| alloc_basic_test.test | RUN | 0.150204 | 0.564518 | 0.508215 | 0.001212 | 0.001321 | 0.001237 |
| adaptive_pool_test.test | RUN | 2.621289 | 9.091127 | 9.515633 | 0.008361 | 0.007814 | 0.012346 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.012× | 1.018×, 1.005× | 1.007× |
| clang | 1.063× | 1.075×, 1.052× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008830s | 0.008219s | 0.009005s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000803s | 0.000799s | 0.000814s | byte equality observed |
| alloc_full_test.test | 7 | 0.002678s | 0.002661s | 0.002811s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000767s | 0.000753s | 0.000768s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000772s | 0.000778s | 0.000780s | byte equality observed |
| common_iterator_test.test | 10 | 0.000362s | 0.000366s | 0.000760s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001153s | 0.000885s | 0.000977s | byte equality observed |
| deque_options_test.test | 10 | 0.000831s | 0.000840s | 0.000823s | byte equality observed |
| deque_test.test | 1 | 0.370394s | 0.371915s | 0.444591s | byte equality observed |
| devector_options_test.test | 10 | 0.000877s | 0.000827s | 0.000825s | byte equality observed |
| devector_test.test | 5 | 0.002861s | 0.002774s | 0.003601s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000716s | 0.000712s | 0.000701s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000690s | 0.000708s | 0.000692s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000708s | 0.000717s | 0.000705s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000715s | 0.000702s | 0.000691s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000702s | 0.000711s | 0.000692s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000705s | 0.000718s | 0.000710s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000717s | 0.000698s | 0.000694s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000714s | 0.000702s | 0.000705s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000709s | 0.000706s | 0.000722s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000713s | 0.000704s | 0.000714s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000697s | 0.000706s | 0.000705s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000710s | 0.000720s | 0.000704s | byte equality observed |
| explicit_inst_vector_test.test | 5 | 0.000706s | 0.000723s | 0.000695s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005701s | 0.005340s | 0.005389s | byte equality observed |
| flat_map_test.test | 4 | 0.006158s | 0.005703s | 0.005504s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005565s | 0.005012s | 0.005302s | byte equality observed |
| flat_set_test.test | 4 | 0.005455s | 0.004834s | 0.005183s | byte equality observed |
| flat_tree_test.test | 10 | 0.000707s | 0.000732s | 0.000716s | byte equality observed |
| global_resource_test.test | 10 | 0.000741s | 0.000748s | 0.000742s | byte equality observed |
| hub_api_test.test | 8 | 0.002375s | 0.002208s | 0.002154s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000721s | 0.000731s | 0.000733s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.052966s | 0.055909s | 0.053921s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000788s | 0.000786s | 0.000793s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000764s | 0.000751s | 0.000761s | byte equality observed |
| hub_sort_test.test | 1 | 0.432642s | 0.443276s | 0.413797s | byte equality observed |
| hub_stability_test.test | 10 | 0.000950s | 0.000964s | 0.001012s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000733s | 0.000730s | 0.000746s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000756s | 0.000767s | 0.000764s | byte equality observed |
| is_constructible_test.test | 10 | 0.000352s | 0.000347s | 0.000704s | byte equality observed |
| list_test.test | 2 | 0.015383s | 0.015578s | 0.015915s | byte equality observed |
| map_test.test | 3 | 0.007575s | 0.007289s | 0.007238s | byte equality observed |
| memory_resource_test.test | 10 | 0.000749s | 0.000739s | 0.000764s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000755s | 0.000765s | 0.000761s | byte equality observed |
| nest_api_test.test | 10 | 0.001645s | 0.001642s | 0.001637s | byte equality observed |
| nest_test.test | 10 | 0.000757s | 0.000781s | 0.000772s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001126s | 0.001104s | 0.001112s | byte equality observed |
| node_allocator_test.test | 3 | 0.006603s | 0.006623s | 0.006757s | byte equality observed |
| node_handle_test.test | 10 | 0.000759s | 0.000754s | 0.000734s | byte equality observed |
| null_iterators_test.test | 10 | 0.000726s | 0.000751s | 0.000721s | byte equality observed |
| pair_test.test | 10 | 0.000752s | 0.000735s | 0.000735s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000723s | 0.000727s | 0.000714s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000725s | 0.000740s | 0.000716s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000699s | 0.000737s | 0.000714s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000696s | 0.000720s | 0.000742s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000698s | 0.000721s | 0.000740s | byte equality observed |
| pmr_list_test.test | 10 | 0.000706s | 0.000724s | 0.000719s | byte equality observed |
| pmr_map_test.test | 10 | 0.000708s | 0.000734s | 0.000722s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000733s | 0.000714s | 0.000717s | byte equality observed |
| pmr_set_test.test | 10 | 0.000721s | 0.000709s | 0.000732s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000717s | 0.000737s | 0.000716s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000721s | 0.000725s | 0.000744s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000714s | 0.000734s | 0.000770s | byte equality observed |
| pmr_string_test.test | 10 | 0.000350s | 0.000346s | 0.000785s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000347s | 0.000360s | 0.000781s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000744s | 0.000762s | 0.000795s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000749s | 0.000746s | 0.000785s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000744s | 0.000733s | 0.000777s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000747s | 0.000731s | 0.000781s | byte equality observed |
| segtor_options_test.test | 10 | 0.000789s | 0.000774s | 0.000785s | byte equality observed |
| segtor_test.test | 1 | 0.457086s | 0.462234s | 0.498177s | byte equality observed |
| set_test.test | 2 | 0.010684s | 0.009509s | 0.010238s | byte equality observed |
| slist_test.test | 2 | 0.016169s | 0.015953s | 0.015939s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000863s | 0.000820s | 0.000799s | byte equality observed |
| small_vector_test.test | 7 | 0.001649s | 0.001577s | 0.002704s | byte equality observed |
| stable_vector_test.test | 1 | 0.027493s | 0.028001s | 0.028379s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000799s | 0.000754s | 0.000762s | byte equality observed |
| static_vector_test.test | 10 | 0.001031s | 0.000975s | 0.000994s | byte equality observed |
| string_options_test.test | 10 | 0.000762s | 0.000769s | 0.000749s | byte equality observed |
| string_test.test | 3 | 0.009129s | 0.008914s | 0.009240s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000757s | 0.000742s | 0.000724s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000766s | 0.000771s | 0.000750s | byte equality observed |
| throw_exception_test.test | 10 | 0.000715s | 0.000709s | 0.000700s | byte equality observed |
| tree_test.test | 10 | 0.000723s | 0.000717s | 0.000689s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000764s | 0.000763s | 0.000768s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000717s | 0.000727s | 0.000708s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000346s | 0.000347s | 0.000685s | byte equality observed |
| vector_options_test.test | 10 | 0.000849s | 0.000836s | 0.000818s | byte equality observed |
| vector_test.test | 5 | 0.002844s | 0.002954s | 0.003886s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
