# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.486823 | 29.512093 | 23.209535 | 0.004268 | 0.004005 | 0.005668 |
| vector_options_test.test | RUN | 0.286409 | 1.248147 | 0.957372 | 0.001523 | 0.001348 | 0.001216 |
| uses_allocator_test.test | RUN | 0.044183 | 0.098518 | 0.118162 | 0.000448 | 0.000505 | 0.001061 |
| uses_allocator_construction_test.test | RUN | 0.137619 | 0.380385 | 0.433317 | 0.001230 | 0.001144 | 0.001107 |
| unsynchronized_pool_resource_test.test | RUN | 0.189521 | 1.207982 | 0.564402 | 0.001445 | 0.001398 | 0.001166 |
| tree_test.test | RUN | 0.851469 | 4.375682 | 3.359310 | 0.001234 | 0.001183 | 0.001188 |
| throw_exception_test.test | RUN | 0.097454 | 0.245645 | 0.294980 | 0.001210 | 0.001258 | 0.001071 |
| synchronized_pool_resource_test.test | RUN | 0.185892 | 1.201645 | 0.574771 | 0.001195 | 0.001416 | 0.001192 |
| string_view_compat_test.test | RUN | 0.328995 | 2.350631 | 1.110155 | 0.001447 | 0.001182 | 0.001311 |
| string_test.test | RUN | 1.692081 | 9.242023 | 6.032189 | 0.013773 | 0.012743 | 0.013257 |
| string_options_test.test | RUN | 0.263629 | 1.923341 | 0.997447 | 0.001165 | 0.001400 | 0.001167 |
| static_vector_test.test | RUN | 1.559134 | 7.656402 | 6.324911 | 0.001770 | 0.001563 | 0.001644 |
| static_vector_options_test.test | RUN | 0.179251 | 0.485417 | 0.540366 | 0.001450 | 0.001347 | 0.001302 |
| stable_vector_test.test | RUN | 3.795960 | 16.116445 | 12.269808 | 0.032152 | 0.032339 | 0.032940 |
| small_vector_test.test | RUN | 2.582234 | 11.237663 | 8.567987 | 0.002972 | 0.002435 | 0.004265 |
| small_vector_options_test.test | RUN | 0.312516 | 1.284746 | 1.131800 | 0.001476 | 0.001438 | 0.001338 |
| slist_test.test | RUN | 2.178211 | 10.019132 | 7.782881 | 0.022267 | 0.022972 | 0.022515 |
| set_test.test | RUN | 3.158298 | 18.576527 | 13.767721 | 0.013507 | 0.012710 | 0.013367 |
| segtor_test.test | RUN | 4.695511 | 20.566168 | 15.654359 | 0.703389 | 0.762865 | 0.716178 |
| segtor_options_test.test | RUN | 0.217435 | 0.584807 | 0.684273 | 0.001265 | 0.001271 | 0.001222 |
| scoped_allocator_usage_test.test | RUN | 0.745629 | 2.923873 | 2.647865 | 0.001230 | 0.001556 | 0.001179 |
| scoped_allocator_adaptor_test.test | RUN | 0.337693 | 0.812188 | 1.078686 | 0.001392 | 0.001298 | 0.001117 |
| resource_adaptor_test.test | RUN | 0.166385 | 0.503047 | 0.501784 | 0.001271 | 0.001369 | 0.001028 |
| polymorphic_allocator_test.test | RUN | 0.134147 | 0.385259 | 0.399862 | 0.001259 | 0.001204 | 0.001028 |
| pmr_vector_test.test | RUN | 0.074916 | 0.141857 | 0.214888 | 0.000485 | 0.000423 | 0.001015 |
| pmr_string_test.test | RUN | 0.147816 | 0.302967 | 0.399911 | 0.000514 | 0.000490 | 0.001081 |
| pmr_stable_vector_test.test | RUN | 0.173760 | 0.502660 | 0.592943 | 0.001244 | 0.001263 | 0.001028 |
| pmr_small_vector_test.test | RUN | 0.091446 | 0.193871 | 0.261879 | 0.001137 | 0.001094 | 0.000990 |
| pmr_slist_test.test | RUN | 0.135448 | 0.687629 | 0.599750 | 0.001226 | 0.001255 | 0.001136 |
| pmr_set_test.test | RUN | 0.142313 | 0.336394 | 0.400405 | 0.001295 | 0.001089 | 0.001025 |
| pmr_nest_test.test | RUN | 0.108067 | 0.227050 | 0.293297 | 0.001219 | 0.001192 | 0.001132 |
| pmr_map_test.test | RUN | 0.147039 | 0.348344 | 0.426743 | 0.001227 | 0.001287 | 0.001040 |
| pmr_list_test.test | RUN | 0.098648 | 0.212675 | 0.274432 | 0.001254 | 0.001177 | 0.001121 |
| pmr_hub_test.test | RUN | 0.137556 | 0.297969 | 0.348256 | 0.001206 | 0.001241 | 0.001080 |
| pmr_flat_set_test.test | RUN | 0.105997 | 0.234707 | 0.308554 | 0.001241 | 0.001085 | 0.001155 |
| pmr_flat_map_test.test | RUN | 0.133062 | 0.261245 | 0.359496 | 0.001224 | 0.001057 | 0.001058 |
| pmr_devector_test.test | RUN | 0.086764 | 0.238648 | 0.273146 | 0.001217 | 0.001151 | 0.001065 |
| pmr_deque_test.test | RUN | 0.082075 | 0.191973 | 0.272691 | 0.001094 | 0.001231 | 0.001172 |
| pair_test.test | RUN | 0.215919 | 0.470619 | 0.601130 | 0.001240 | 0.001298 | 0.001077 |
| null_iterators_test.test | RUN | 0.334800 | 0.898070 | 1.013909 | 0.001235 | 0.001218 | 0.001084 |
| node_handle_test.test | RUN | 0.154369 | 1.204908 | 0.419712 | 0.001353 | 0.001271 | 0.001220 |
| node_allocator_test.test | RUN | 2.696537 | 12.435928 | 9.532111 | 0.009262 | 0.008613 | 0.009404 |
| new_delete_resource_test.test | RUN | 0.185823 | 0.710056 | 0.579440 | 0.001766 | 0.001714 | 0.001471 |
| nest_test.test | RUN | 0.491706 | 3.404443 | 2.070437 | 0.001280 | 0.001197 | 0.001306 |
| nest_api_test.test | RUN | 0.919698 | 6.370714 | 4.001817 | 0.002416 | 0.002311 | 0.002150 |
| monotonic_buffer_resource_test.test | RUN | 0.187981 | 1.291111 | 0.591227 | 0.001104 | 0.001211 | 0.001211 |
| memory_resource_test.test | RUN | 0.093403 | 0.352397 | 0.338822 | 0.001028 | 0.001227 | 0.001162 |
| map_test.test | RUN | 4.556172 | 21.195724 | 19.854527 | 0.010622 | 0.010011 | 0.009708 |
| list_test.test | RUN | 2.319354 | 11.042556 | 8.377914 | 0.021824 | 0.021972 | 0.022124 |
| is_constructible_test.test | RUN | 0.067717 | 0.129701 | 0.181179 | 0.000529 | 0.000509 | 0.000991 |
| insert_vs_emplace_test.test | RUN | 0.229064 | 0.854106 | 1.116876 | 0.001319 | 0.001248 | 0.001169 |
| hub_uses_allocator_test.test | RUN | 0.238122 | 0.707866 | 0.775873 | 0.001212 | 0.001246 | 0.001258 |
| hub_stability_test.test | RUN | 0.525023 | 3.454077 | 2.827109 | 0.001529 | 0.001564 | 0.001325 |
| hub_sort_test.test | RUN | 0.327260 | 1.552160 | 1.340009 | 0.544269 | 0.531479 | 0.506646 |
| hub_pocxx_test.test | RUN | 0.316450 | 1.790508 | 0.973266 | 0.001171 | 0.001179 | 0.001072 |
| hub_new_extended_alignment_test.test | RUN | 0.165881 | 0.541855 | 0.518471 | 0.001224 | 0.001278 | 0.001043 |
| hub_exception_safety_test.test | RUN | 0.765445 | 4.375163 | 2.846375 | 0.065969 | 0.062294 | 0.061841 |
| hub_empty_sort_test.test | RUN | 0.187369 | 0.481201 | 0.611011 | 0.001160 | 0.001193 | 0.001059 |
| hub_api_test.test | RUN | 2.364810 | 17.056179 | 9.042303 | 0.003494 | 0.003312 | 0.003040 |
| global_resource_test.test | RUN | 0.105047 | 0.331889 | 0.304806 | 0.001264 | 0.001346 | 0.001063 |
| flat_tree_test.test | RUN | 4.353816 | 27.107196 | 17.402098 | 0.001203 | 0.001332 | 0.001271 |
| flat_set_test.test | RUN | 5.272324 | 33.912542 | 22.256631 | 0.007479 | 0.006786 | 0.006781 |
| flat_set_adaptor_test.test | RUN | 4.160566 | 30.012076 | 17.235726 | 0.007707 | 0.006858 | 0.006992 |
| flat_map_test.test | RUN | 8.565137 | 50.848651 | 36.512135 | 0.008898 | 0.008172 | 0.007060 |
| flat_map_adaptor_test.test | RUN | 5.739527 | 36.679013 | 25.387060 | 0.007917 | 0.007412 | 0.007331 |
| explicit_inst_vector_test.test | RUN | 0.808158 | 5.011142 | 3.903787 | 0.001141 | 0.001141 | 0.001241 |
| explicit_inst_string_test.test | RUN | 1.145998 | 8.886895 | 5.530187 | 0.001261 | 0.001225 | 0.001053 |
| explicit_inst_static_vector_test.test | RUN | 0.095415 | 0.324541 | 0.375505 | 0.001188 | 0.001208 | 0.001125 |
| explicit_inst_stable_vector_test.test | RUN | 0.661378 | 3.191501 | 2.506256 | 0.001260 | 0.001220 | 0.001259 |
| explicit_inst_small_vector_test.test | RUN | 0.557121 | 2.893545 | 2.250648 | 0.001275 | 0.001218 | 0.001157 |
| explicit_inst_slist_test.test | RUN | 0.413833 | 2.581966 | 1.744096 | 0.001216 | 0.001282 | 0.001245 |
| explicit_inst_set_test.test | RUN | 0.571872 | 2.939560 | 2.041367 | 0.001157 | 0.001282 | 0.001186 |
| explicit_inst_map_test.test | RUN | 0.619753 | 3.125432 | 2.240587 | 0.001164 | 0.001248 | 0.001185 |
| explicit_inst_list_test.test | RUN | 0.137911 | 0.717057 | 0.572494 | 0.001212 | 0.001269 | 0.001054 |
| explicit_inst_flat_set_test.test | RUN | 3.628203 | 22.804970 | 13.141043 | 0.001306 | 0.001217 | 0.001232 |
| explicit_inst_flat_map_test.test | RUN | 4.018773 | 23.978661 | 14.738952 | 0.001282 | 0.001219 | 0.001206 |
| explicit_inst_devector_test.test | RUN | 0.475582 | 2.826149 | 1.883469 | 0.001163 | 0.001361 | 0.001204 |
| explicit_inst_deque_test.test | RUN | 0.457556 | 3.026995 | 2.022336 | 0.001242 | 0.001290 | 0.001059 |
| devector_test.test | RUN | 6.851904 | 37.821277 | 26.638800 | 0.003137 | 0.002876 | 0.003744 |
| devector_options_test.test | RUN | 0.291972 | 1.661425 | 1.089703 | 0.001620 | 0.001412 | 0.001410 |
| deque_test.test | RUN | 4.828752 | 19.423638 | 16.352270 | 0.407681 | 0.364621 | 0.436547 |
| deque_options_test.test | RUN | 0.212737 | 0.597937 | 0.720353 | 0.001335 | 0.001328 | 0.001144 |
| copy_move_algo_test.test | RUN | 0.201468 | 0.717865 | 0.647243 | 0.001553 | 0.001403 | 0.001427 |
| common_iterator_test.test | RUN | 0.013447 | 0.036345 | 0.035897 | 0.000470 | 0.000486 | 0.001204 |
| boost_iterator_comp_test.test | RUN | 0.283776 | 0.856086 | 0.993073 | 0.001221 | 0.001394 | 0.001216 |
| allocator_traits_test.test | RUN | 0.159486 | 0.373827 | 0.465547 | 0.001151 | 0.001277 | 0.001258 |
| alloc_full_test.test | RUN | 0.182587 | 0.820978 | 0.692530 | 0.003989 | 0.003718 | 0.003881 |
| alloc_basic_test.test | RUN | 0.158268 | 0.567580 | 0.509423 | 0.001312 | 0.001250 | 0.001125 |
| adaptive_pool_test.test | RUN | 2.664564 | 12.469043 | 6.386379 | 0.012424 | 0.007790 | 0.008578 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.014× | 1.012×, 1.015× | 0.994× |
| clang | 1.074× | 1.067×, 1.081× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008837s | 0.008297s | 0.009250s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000818s | 0.000794s | 0.000785s | byte equality observed |
| alloc_full_test.test | 7 | 0.002694s | 0.002666s | 0.002861s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000765s | 0.000759s | 0.000762s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000789s | 0.000781s | 0.000802s | byte equality observed |
| common_iterator_test.test | 10 | 0.000368s | 0.000360s | 0.000759s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001161s | 0.000878s | 0.000992s | byte equality observed |
| deque_options_test.test | 10 | 0.000821s | 0.000824s | 0.000825s | byte equality observed |
| deque_test.test | 1 | 0.372214s | 0.373742s | 0.446249s | byte equality observed |
| devector_options_test.test | 10 | 0.000871s | 0.000825s | 0.000832s | byte equality observed |
| devector_test.test | 5 | 0.002853s | 0.002796s | 0.003585s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000711s | 0.000710s | 0.000695s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000714s | 0.000709s | 0.000691s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000705s | 0.000719s | 0.000692s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000711s | 0.000725s | 0.000694s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000702s | 0.000709s | 0.000692s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000697s | 0.000719s | 0.000693s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000712s | 0.000719s | 0.000700s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000712s | 0.000709s | 0.000695s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000709s | 0.000706s | 0.000703s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000714s | 0.000713s | 0.000713s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000698s | 0.000703s | 0.000702s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000717s | 0.000709s | 0.000732s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000718s | 0.000692s | 0.000741s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005670s | 0.005346s | 0.005397s | byte equality observed |
| flat_map_test.test | 4 | 0.006162s | 0.005706s | 0.005492s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005537s | 0.005004s | 0.005325s | byte equality observed |
| flat_set_test.test | 4 | 0.005413s | 0.004826s | 0.005173s | byte equality observed |
| flat_tree_test.test | 10 | 0.000719s | 0.000711s | 0.000723s | byte equality observed |
| global_resource_test.test | 10 | 0.000746s | 0.000743s | 0.000749s | byte equality observed |
| hub_api_test.test | 8 | 0.002376s | 0.002236s | 0.002163s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000732s | 0.000715s | 0.000740s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.050311s | 0.054439s | 0.052429s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000772s | 0.000767s | 0.000792s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000767s | 0.000758s | 0.000766s | byte equality observed |
| hub_sort_test.test | 1 | 0.429010s | 0.440213s | 0.414671s | byte equality observed |
| hub_stability_test.test | 10 | 0.000949s | 0.000951s | 0.000985s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000738s | 0.000737s | 0.000743s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000761s | 0.000759s | 0.000771s | byte equality observed |
| is_constructible_test.test | 10 | 0.000349s | 0.000353s | 0.000716s | byte equality observed |
| list_test.test | 2 | 0.015411s | 0.015525s | 0.016054s | byte equality observed |
| map_test.test | 3 | 0.007560s | 0.007317s | 0.007270s | byte equality observed |
| memory_resource_test.test | 10 | 0.000751s | 0.000743s | 0.000757s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000749s | 0.000752s | 0.000765s | byte equality observed |
| nest_api_test.test | 10 | 0.001629s | 0.001628s | 0.001657s | byte equality observed |
| nest_test.test | 10 | 0.000753s | 0.000770s | 0.000775s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001109s | 0.001105s | 0.001116s | byte equality observed |
| node_allocator_test.test | 3 | 0.006556s | 0.006595s | 0.006720s | byte equality observed |
| node_handle_test.test | 10 | 0.000754s | 0.000736s | 0.000741s | byte equality observed |
| null_iterators_test.test | 10 | 0.000736s | 0.000744s | 0.000747s | byte equality observed |
| pair_test.test | 10 | 0.000741s | 0.000738s | 0.000737s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000727s | 0.000730s | 0.000722s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000728s | 0.000718s | 0.000741s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000722s | 0.000712s | 0.000730s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000719s | 0.000717s | 0.000728s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000713s | 0.000739s | 0.000742s | byte equality observed |
| pmr_list_test.test | 10 | 0.000725s | 0.000731s | 0.000729s | byte equality observed |
| pmr_map_test.test | 10 | 0.000719s | 0.000735s | 0.000726s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000728s | 0.000743s | 0.000727s | byte equality observed |
| pmr_set_test.test | 10 | 0.000734s | 0.000735s | 0.000718s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000711s | 0.000740s | 0.000734s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000723s | 0.000722s | 0.000751s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000735s | 0.000742s | 0.000757s | byte equality observed |
| pmr_string_test.test | 10 | 0.000353s | 0.000360s | 0.000756s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000354s | 0.000351s | 0.000787s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000748s | 0.000743s | 0.000788s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000746s | 0.000755s | 0.000791s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000763s | 0.000739s | 0.000780s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000747s | 0.000740s | 0.000839s | byte equality observed |
| segtor_options_test.test | 10 | 0.000792s | 0.000777s | 0.000819s | byte equality observed |
| segtor_test.test | 1 | 0.459180s | 0.469089s | 0.497057s | byte equality observed |
| set_test.test | 2 | 0.010718s | 0.009495s | 0.010297s | byte equality observed |
| slist_test.test | 2 | 0.016155s | 0.015931s | 0.016069s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000854s | 0.000803s | 0.000828s | byte equality observed |
| small_vector_test.test | 7 | 0.001644s | 0.001572s | 0.002726s | byte equality observed |
| stable_vector_test.test | 1 | 0.027530s | 0.027929s | 0.028392s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000785s | 0.000742s | 0.000788s | byte equality observed |
| static_vector_test.test | 10 | 0.001034s | 0.000972s | 0.001014s | byte equality observed |
| string_options_test.test | 10 | 0.000783s | 0.000772s | 0.000756s | byte equality observed |
| string_test.test | 3 | 0.009131s | 0.008939s | 0.009260s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000748s | 0.000742s | 0.000715s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000758s | 0.000768s | 0.000755s | byte equality observed |
| throw_exception_test.test | 10 | 0.000729s | 0.000722s | 0.000716s | byte equality observed |
| tree_test.test | 10 | 0.000718s | 0.000720s | 0.000707s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000768s | 0.000764s | 0.000741s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000725s | 0.000716s | 0.000734s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000340s | 0.000320s | 0.000707s | byte equality observed |
| vector_options_test.test | 10 | 0.000847s | 0.000826s | 0.000841s | byte equality observed |
| vector_test.test | 5 | 0.002853s | 0.002962s | 0.003939s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
