# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.351004 | 29.376455 | 23.611833 | 0.004374 | 0.004457 | 0.005813 |
| vector_options_test.test | RUN | 0.279960 | 1.240473 | 0.976860 | 0.001320 | 0.001327 | 0.001261 |
| uses_allocator_test.test | RUN | 0.042731 | 0.097174 | 0.126958 | 0.000487 | 0.000463 | 0.001179 |
| uses_allocator_construction_test.test | RUN | 0.131116 | 0.375191 | 0.409839 | 0.001153 | 0.001159 | 0.001154 |
| unsynchronized_pool_resource_test.test | RUN | 0.185996 | 1.192814 | 0.562026 | 0.001190 | 0.001194 | 0.001258 |
| tree_test.test | RUN | 0.832802 | 4.381477 | 3.386675 | 0.001072 | 0.001339 | 0.001091 |
| throw_exception_test.test | RUN | 0.098910 | 0.238806 | 0.293588 | 0.001078 | 0.001126 | 0.001133 |
| synchronized_pool_resource_test.test | RUN | 0.179072 | 1.191393 | 0.576064 | 0.001204 | 0.001246 | 0.001301 |
| string_view_compat_test.test | RUN | 0.316435 | 2.379495 | 1.118368 | 0.001199 | 0.001376 | 0.001105 |
| string_test.test | RUN | 1.670423 | 9.195286 | 6.273817 | 0.013169 | 0.012512 | 0.012966 |
| string_options_test.test | RUN | 0.258851 | 1.907086 | 0.904698 | 0.001218 | 0.001359 | 0.001258 |
| static_vector_test.test | RUN | 1.534148 | 7.660373 | 6.268622 | 0.001648 | 0.001688 | 0.001540 |
| static_vector_options_test.test | RUN | 0.173753 | 0.466675 | 0.538603 | 0.001315 | 0.001233 | 0.001226 |
| stable_vector_test.test | RUN | 3.748530 | 16.050171 | 12.095520 | 0.031512 | 0.031997 | 0.032950 |
| small_vector_test.test | RUN | 2.520683 | 11.125662 | 8.741412 | 0.002573 | 0.002602 | 0.004198 |
| small_vector_options_test.test | RUN | 0.307355 | 1.285015 | 1.110584 | 0.001356 | 0.001299 | 0.001231 |
| slist_test.test | RUN | 2.153709 | 10.044063 | 7.757364 | 0.021476 | 0.023342 | 0.022207 |
| set_test.test | RUN | 3.099557 | 18.660206 | 14.100904 | 0.013967 | 0.012587 | 0.013605 |
| segtor_test.test | RUN | 4.659476 | 20.441384 | 15.851769 | 0.708756 | 0.763068 | 0.718894 |
| segtor_options_test.test | RUN | 0.204451 | 0.577595 | 0.697804 | 0.001354 | 0.001264 | 0.001280 |
| scoped_allocator_usage_test.test | RUN | 0.717709 | 2.962581 | 2.637159 | 0.001207 | 0.001320 | 0.001080 |
| scoped_allocator_adaptor_test.test | RUN | 0.336901 | 0.816440 | 1.095602 | 0.001197 | 0.001331 | 0.001066 |
| resource_adaptor_test.test | RUN | 0.157548 | 0.497966 | 0.502371 | 0.001175 | 0.001154 | 0.001235 |
| polymorphic_allocator_test.test | RUN | 0.135268 | 0.380151 | 0.422226 | 0.001364 | 0.001201 | 0.001064 |
| pmr_vector_test.test | RUN | 0.071449 | 0.145410 | 0.196635 | 0.000461 | 0.000394 | 0.001171 |
| pmr_string_test.test | RUN | 0.143494 | 0.299632 | 0.414485 | 0.000494 | 0.000509 | 0.001198 |
| pmr_stable_vector_test.test | RUN | 0.171010 | 0.509396 | 0.571808 | 0.001183 | 0.001328 | 0.001083 |
| pmr_small_vector_test.test | RUN | 0.086443 | 0.195078 | 0.265899 | 0.001200 | 0.001103 | 0.001050 |
| pmr_slist_test.test | RUN | 0.131559 | 0.696053 | 0.581633 | 0.001166 | 0.001083 | 0.001167 |
| pmr_set_test.test | RUN | 0.137538 | 0.340842 | 0.427291 | 0.001067 | 0.001223 | 0.001023 |
| pmr_nest_test.test | RUN | 0.104602 | 0.228497 | 0.270000 | 0.001166 | 0.001073 | 0.001218 |
| pmr_map_test.test | RUN | 0.150861 | 0.343025 | 0.428530 | 0.001298 | 0.001101 | 0.001078 |
| pmr_list_test.test | RUN | 0.093232 | 0.214771 | 0.274256 | 0.001080 | 0.001395 | 0.001059 |
| pmr_hub_test.test | RUN | 0.128397 | 0.294855 | 0.372360 | 0.001207 | 0.001115 | 0.001222 |
| pmr_flat_set_test.test | RUN | 0.101050 | 0.234880 | 0.327353 | 0.001176 | 0.001228 | 0.001143 |
| pmr_flat_map_test.test | RUN | 0.123234 | 0.266981 | 0.366886 | 0.001175 | 0.001063 | 0.001145 |
| pmr_devector_test.test | RUN | 0.085324 | 0.239781 | 0.274442 | 0.001292 | 0.001182 | 0.001050 |
| pmr_deque_test.test | RUN | 0.079805 | 0.194218 | 0.283373 | 0.001223 | 0.001219 | 0.001155 |
| pair_test.test | RUN | 0.202960 | 0.456529 | 0.598929 | 0.001536 | 0.001319 | 0.001187 |
| null_iterators_test.test | RUN | 0.321262 | 0.919435 | 1.021551 | 0.001236 | 0.001308 | 0.001100 |
| node_handle_test.test | RUN | 0.148400 | 1.208393 | 0.399020 | 0.001191 | 0.001320 | 0.001193 |
| node_allocator_test.test | RUN | 2.647223 | 12.508872 | 9.498636 | 0.009250 | 0.008848 | 0.009156 |
| new_delete_resource_test.test | RUN | 0.179328 | 0.704802 | 0.561759 | 0.001783 | 0.001794 | 0.001505 |
| nest_test.test | RUN | 0.493679 | 3.335736 | 2.024177 | 0.001278 | 0.001171 | 0.001202 |
| nest_api_test.test | RUN | 0.878323 | 6.336327 | 4.003726 | 0.002136 | 0.002469 | 0.002160 |
| monotonic_buffer_resource_test.test | RUN | 0.183830 | 1.303318 | 0.536578 | 0.001204 | 0.001296 | 0.000977 |
| memory_resource_test.test | RUN | 0.102560 | 0.358520 | 0.254746 | 0.001215 | 0.001167 | 0.001160 |
| map_test.test | RUN | 4.458038 | 21.168510 | 19.836885 | 0.010467 | 0.010252 | 0.009803 |
| list_test.test | RUN | 2.290481 | 10.919556 | 8.239572 | 0.022209 | 0.022402 | 0.022693 |
| is_constructible_test.test | RUN | 0.065344 | 0.126935 | 0.184677 | 0.000507 | 0.000496 | 0.001037 |
| insert_vs_emplace_test.test | RUN | 0.224576 | 0.851588 | 1.094623 | 0.001247 | 0.001325 | 0.001133 |
| hub_uses_allocator_test.test | RUN | 0.232070 | 0.684817 | 0.754986 | 0.001156 | 0.001183 | 0.001168 |
| hub_stability_test.test | RUN | 0.515466 | 3.444615 | 2.786671 | 0.001546 | 0.001440 | 0.001329 |
| hub_sort_test.test | RUN | 0.320247 | 1.550155 | 1.367064 | 0.536863 | 0.532192 | 0.498845 |
| hub_pocxx_test.test | RUN | 0.307437 | 1.782852 | 0.996209 | 0.001181 | 0.001362 | 0.001182 |
| hub_new_extended_alignment_test.test | RUN | 0.161944 | 0.537091 | 0.525115 | 0.001329 | 0.001298 | 0.001176 |
| hub_exception_safety_test.test | RUN | 0.760368 | 4.337462 | 2.859364 | 0.060083 | 0.063306 | 0.063309 |
| hub_empty_sort_test.test | RUN | 0.178871 | 0.486680 | 0.594094 | 0.001163 | 0.001207 | 0.001211 |
| hub_api_test.test | RUN | 2.301835 | 17.038732 | 9.140116 | 0.003403 | 0.003256 | 0.002962 |
| global_resource_test.test | RUN | 0.101147 | 0.333009 | 0.308908 | 0.001243 | 0.001202 | 0.001223 |
| flat_tree_test.test | RUN | 4.309969 | 27.008089 | 17.353704 | 0.001174 | 0.001272 | 0.001070 |
| flat_set_test.test | RUN | 5.211679 | 34.172126 | 22.493552 | 0.007297 | 0.006270 | 0.006868 |
| flat_set_adaptor_test.test | RUN | 4.069943 | 30.000475 | 17.459358 | 0.007440 | 0.006811 | 0.007221 |
| flat_map_test.test | RUN | 8.415207 | 50.763376 | 36.465151 | 0.008555 | 0.008059 | 0.007439 |
| flat_map_adaptor_test.test | RUN | 5.676455 | 36.980051 | 25.515811 | 0.007695 | 0.007401 | 0.007168 |
| explicit_inst_vector_test.test | RUN | 0.791394 | 5.009227 | 3.944675 | 0.001125 | 0.001173 | 0.001135 |
| explicit_inst_string_test.test | RUN | 1.113616 | 8.810259 | 5.588250 | 0.001486 | 0.001146 | 0.001276 |
| explicit_inst_static_vector_test.test | RUN | 0.093040 | 0.317523 | 0.369564 | 0.001159 | 0.001156 | 0.001087 |
| explicit_inst_stable_vector_test.test | RUN | 0.657398 | 3.157579 | 2.523551 | 0.001153 | 0.001177 | 0.001041 |
| explicit_inst_small_vector_test.test | RUN | 0.536687 | 2.888109 | 2.290615 | 0.001184 | 0.001223 | 0.001277 |
| explicit_inst_slist_test.test | RUN | 0.396413 | 2.589560 | 1.766277 | 0.001205 | 0.001317 | 0.001160 |
| explicit_inst_set_test.test | RUN | 0.554267 | 2.959373 | 2.067857 | 0.001111 | 0.001206 | 0.001279 |
| explicit_inst_map_test.test | RUN | 0.600414 | 3.118079 | 2.287562 | 0.001207 | 0.001237 | 0.001166 |
| explicit_inst_list_test.test | RUN | 0.135153 | 0.712151 | 0.580700 | 0.001128 | 0.001352 | 0.001119 |
| explicit_inst_flat_set_test.test | RUN | 3.592264 | 22.811532 | 13.254905 | 0.001151 | 0.001329 | 0.001107 |
| explicit_inst_flat_map_test.test | RUN | 3.923840 | 23.745116 | 14.813171 | 0.001101 | 0.001279 | 0.001089 |
| explicit_inst_devector_test.test | RUN | 0.458897 | 2.805241 | 1.858101 | 0.001088 | 0.001235 | 0.001130 |
| explicit_inst_deque_test.test | RUN | 0.446390 | 3.038206 | 2.019195 | 0.001141 | 0.001284 | 0.001171 |
| devector_test.test | RUN | 7.172329 | 34.061284 | 26.173094 | 0.003040 | 0.002971 | 0.003680 |
| devector_options_test.test | RUN | 0.283580 | 1.665098 | 1.093992 | 0.001509 | 0.001418 | 0.001340 |
| deque_test.test | RUN | 4.654047 | 23.522310 | 16.062496 | 0.359636 | 0.359971 | 0.435212 |
| deque_options_test.test | RUN | 0.208506 | 0.605423 | 0.717866 | 0.001224 | 0.001226 | 0.001231 |
| copy_move_algo_test.test | RUN | 0.195207 | 0.700722 | 0.652020 | 0.001536 | 0.001331 | 0.001255 |
| common_iterator_test.test | RUN | 0.012981 | 0.035253 | 0.034647 | 0.000490 | 0.000491 | 0.000970 |
| boost_iterator_comp_test.test | RUN | 0.273016 | 0.860995 | 0.999608 | 0.001153 | 0.001235 | 0.001072 |
| allocator_traits_test.test | RUN | 0.152144 | 0.371801 | 0.455796 | 0.001199 | 0.001171 | 0.001214 |
| alloc_full_test.test | RUN | 0.174307 | 0.804378 | 0.692936 | 0.003965 | 0.003964 | 0.003916 |
| alloc_basic_test.test | RUN | 0.152285 | 0.565604 | 0.496104 | 0.001246 | 0.001278 | 0.001160 |
| adaptive_pool_test.test | RUN | 1.969909 | 13.432795 | 6.441307 | 0.008514 | 0.011581 | 0.008568 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.026× | 1.009×, 1.044× | 1.003× |
| clang | 1.063× | 1.076×, 1.051× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008758s | 0.008256s | 0.009068s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000810s | 0.000808s | 0.000779s | byte equality observed |
| alloc_full_test.test | 6 | 0.002680s | 0.002813s | 0.002849s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000752s | 0.000766s | 0.000753s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000781s | 0.000777s | 0.000763s | byte equality observed |
| common_iterator_test.test | 10 | 0.000367s | 0.000367s | 0.000752s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001159s | 0.000910s | 0.000989s | byte equality observed |
| deque_options_test.test | 10 | 0.000827s | 0.000811s | 0.000817s | byte equality observed |
| deque_test.test | 1 | 0.370623s | 0.371401s | 0.444074s | byte equality observed |
| devector_options_test.test | 10 | 0.000867s | 0.000831s | 0.000808s | byte equality observed |
| devector_test.test | 5 | 0.002850s | 0.002789s | 0.003594s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000701s | 0.000698s | 0.000682s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000695s | 0.000696s | 0.000677s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000698s | 0.000702s | 0.000686s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000699s | 0.000699s | 0.000685s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000686s | 0.000690s | 0.000686s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000694s | 0.000706s | 0.000691s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000700s | 0.000701s | 0.000712s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000699s | 0.000697s | 0.000706s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000696s | 0.000691s | 0.000698s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000700s | 0.000700s | 0.000700s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000685s | 0.000690s | 0.000687s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000708s | 0.000699s | 0.000696s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000698s | 0.000698s | 0.000701s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005648s | 0.005312s | 0.005384s | byte equality observed |
| flat_map_test.test | 3 | 0.006155s | 0.005693s | 0.005506s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005504s | 0.004971s | 0.005280s | byte equality observed |
| flat_set_test.test | 4 | 0.005414s | 0.004789s | 0.005143s | byte equality observed |
| flat_tree_test.test | 10 | 0.000707s | 0.000700s | 0.000713s | byte equality observed |
| global_resource_test.test | 10 | 0.000751s | 0.000746s | 0.000748s | byte equality observed |
| hub_api_test.test | 8 | 0.002355s | 0.002214s | 0.002142s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000707s | 0.000718s | 0.000728s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.049289s | 0.053906s | 0.049777s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000741s | 0.000758s | 0.000758s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000743s | 0.000750s | 0.000756s | byte equality observed |
| hub_sort_test.test | 1 | 0.424057s | 0.436561s | 0.406403s | byte equality observed |
| hub_stability_test.test | 10 | 0.000947s | 0.000957s | 0.000958s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000722s | 0.000742s | 0.000752s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000738s | 0.000763s | 0.000754s | byte equality observed |
| is_constructible_test.test | 10 | 0.000344s | 0.000342s | 0.000697s | byte equality observed |
| list_test.test | 2 | 0.015361s | 0.015533s | 0.016111s | byte equality observed |
| map_test.test | 3 | 0.007525s | 0.007603s | 0.007167s | byte equality observed |
| memory_resource_test.test | 10 | 0.000742s | 0.000757s | 0.000744s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000738s | 0.000754s | 0.000755s | byte equality observed |
| nest_api_test.test | 10 | 0.001623s | 0.001632s | 0.001636s | byte equality observed |
| nest_test.test | 10 | 0.000765s | 0.000778s | 0.000767s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001095s | 0.001109s | 0.001103s | byte equality observed |
| node_allocator_test.test | 3 | 0.006526s | 0.006569s | 0.006638s | byte equality observed |
| node_handle_test.test | 10 | 0.000751s | 0.000744s | 0.000732s | byte equality observed |
| null_iterators_test.test | 10 | 0.000747s | 0.000737s | 0.000745s | byte equality observed |
| pair_test.test | 10 | 0.000747s | 0.000738s | 0.000741s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000722s | 0.000705s | 0.000711s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000739s | 0.000723s | 0.000719s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000723s | 0.000728s | 0.000728s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000715s | 0.000704s | 0.000740s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000706s | 0.000716s | 0.000700s | byte equality observed |
| pmr_list_test.test | 10 | 0.000706s | 0.000736s | 0.000701s | byte equality observed |
| pmr_map_test.test | 10 | 0.000722s | 0.000725s | 0.000702s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000728s | 0.000719s | 0.000709s | byte equality observed |
| pmr_set_test.test | 10 | 0.000721s | 0.000720s | 0.000705s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000717s | 0.000731s | 0.000703s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000709s | 0.000727s | 0.000772s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000721s | 0.000743s | 0.000751s | byte equality observed |
| pmr_string_test.test | 10 | 0.000349s | 0.000350s | 0.000768s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000348s | 0.000343s | 0.000777s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000739s | 0.000769s | 0.000811s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000732s | 0.000751s | 0.000810s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000739s | 0.000742s | 0.000777s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000742s | 0.000731s | 0.000816s | byte equality observed |
| segtor_options_test.test | 10 | 0.000778s | 0.000788s | 0.000773s | byte equality observed |
| segtor_test.test | 1 | 0.457581s | 0.469433s | 0.496584s | byte equality observed |
| set_test.test | 2 | 0.010609s | 0.009401s | 0.010281s | byte equality observed |
| slist_test.test | 2 | 0.016028s | 0.016057s | 0.015868s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000841s | 0.000809s | 0.000784s | byte equality observed |
| small_vector_test.test | 7 | 0.001631s | 0.001573s | 0.002716s | byte equality observed |
| stable_vector_test.test | 1 | 0.027423s | 0.027794s | 0.028340s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000782s | 0.000789s | 0.000764s | byte equality observed |
| static_vector_test.test | 10 | 0.001033s | 0.000973s | 0.001005s | byte equality observed |
| string_options_test.test | 10 | 0.000774s | 0.000772s | 0.000760s | byte equality observed |
| string_test.test | 2 | 0.009133s | 0.008927s | 0.009250s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000735s | 0.000738s | 0.000712s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000770s | 0.000756s | 0.000748s | byte equality observed |
| throw_exception_test.test | 10 | 0.000720s | 0.000716s | 0.000700s | byte equality observed |
| tree_test.test | 10 | 0.000711s | 0.000709s | 0.000709s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000768s | 0.000779s | 0.000764s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000713s | 0.000713s | 0.000708s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000343s | 0.000350s | 0.000697s | byte equality observed |
| vector_options_test.test | 10 | 0.000836s | 0.000831s | 0.000828s | byte equality observed |
| vector_test.test | 5 | 0.002819s | 0.002934s | 0.003882s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
