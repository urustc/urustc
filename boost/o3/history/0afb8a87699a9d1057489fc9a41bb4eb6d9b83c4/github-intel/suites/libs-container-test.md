# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 6.269986 | 30.316052 | 24.440084 | 0.004202 | 0.003958 | 0.006195 |
| vector_options_test.test | RUN | 0.278920 | 1.290018 | 0.986842 | 0.001446 | 0.001350 | 0.001337 |
| uses_allocator_test.test | RUN | 0.044735 | 0.098147 | 0.123123 | 0.000520 | 0.000542 | 0.001207 |
| uses_allocator_construction_test.test | RUN | 0.137462 | 0.380679 | 0.441415 | 0.001233 | 0.001392 | 0.001350 |
| unsynchronized_pool_resource_test.test | RUN | 0.190594 | 1.220305 | 0.573047 | 0.001515 | 0.001427 | 0.001238 |
| tree_test.test | RUN | 0.834547 | 4.541202 | 3.384728 | 0.001286 | 0.001293 | 0.001264 |
| throw_exception_test.test | RUN | 0.106639 | 0.249024 | 0.289438 | 0.001400 | 0.001235 | 0.001088 |
| synchronized_pool_resource_test.test | RUN | 0.183565 | 1.207847 | 0.574068 | 0.001425 | 0.001548 | 0.001217 |
| string_view_compat_test.test | RUN | 0.323152 | 2.419845 | 1.129395 | 0.001307 | 0.001306 | 0.001131 |
| string_test.test | RUN | 1.652522 | 9.400297 | 6.395103 | 0.013624 | 0.012664 | 0.013439 |
| string_options_test.test | RUN | 0.265773 | 1.979967 | 1.000009 | 0.001231 | 0.001479 | 0.001297 |
| static_vector_test.test | RUN | 1.540939 | 7.879439 | 6.516352 | 0.001652 | 0.001680 | 0.001596 |
| static_vector_options_test.test | RUN | 0.177183 | 0.497220 | 0.557736 | 0.001351 | 0.001482 | 0.001353 |
| stable_vector_test.test | RUN | 3.733954 | 16.611828 | 12.621226 | 0.031801 | 0.032557 | 0.033712 |
| small_vector_test.test | RUN | 2.501203 | 11.484784 | 9.056494 | 0.002722 | 0.002682 | 0.004461 |
| small_vector_options_test.test | RUN | 0.307283 | 1.324145 | 1.142109 | 0.001333 | 0.001320 | 0.001406 |
| slist_test.test | RUN | 2.149638 | 10.411084 | 8.084403 | 0.022621 | 0.022961 | 0.023149 |
| set_test.test | RUN | 3.096876 | 19.244358 | 14.775233 | 0.014464 | 0.013117 | 0.013862 |
| segtor_test.test | RUN | 4.596546 | 20.922527 | 16.592897 | 0.759276 | 0.760811 | 0.728427 |
| segtor_options_test.test | RUN | 0.206944 | 0.590091 | 0.702305 | 0.001503 | 0.001551 | 0.001430 |
| scoped_allocator_usage_test.test | RUN | 0.717702 | 3.081261 | 2.748779 | 0.001301 | 0.001487 | 0.001204 |
| scoped_allocator_adaptor_test.test | RUN | 0.339783 | 0.839891 | 1.153248 | 0.001220 | 0.001370 | 0.001211 |
| resource_adaptor_test.test | RUN | 0.163454 | 0.511886 | 0.528141 | 0.001243 | 0.001233 | 0.001154 |
| polymorphic_allocator_test.test | RUN | 0.138213 | 0.396141 | 0.432132 | 0.001304 | 0.001178 | 0.001190 |
| pmr_vector_test.test | RUN | 0.077017 | 0.147060 | 0.210188 | 0.000487 | 0.000515 | 0.001067 |
| pmr_string_test.test | RUN | 0.150825 | 0.308444 | 0.421679 | 0.000474 | 0.000547 | 0.001285 |
| pmr_stable_vector_test.test | RUN | 0.174334 | 0.521195 | 0.592242 | 0.001426 | 0.001400 | 0.001163 |
| pmr_small_vector_test.test | RUN | 0.087380 | 0.201753 | 0.280264 | 0.001286 | 0.001010 | 0.001199 |
| pmr_slist_test.test | RUN | 0.132915 | 0.712918 | 0.616281 | 0.001144 | 0.001118 | 0.001391 |
| pmr_set_test.test | RUN | 0.145395 | 0.346481 | 0.437769 | 0.001258 | 0.001198 | 0.001160 |
| pmr_nest_test.test | RUN | 0.111850 | 0.234924 | 0.303338 | 0.001210 | 0.001390 | 0.001346 |
| pmr_map_test.test | RUN | 0.142379 | 0.361769 | 0.442037 | 0.001215 | 0.001028 | 0.001241 |
| pmr_list_test.test | RUN | 0.096924 | 0.221318 | 0.299584 | 0.001320 | 0.001173 | 0.001150 |
| pmr_hub_test.test | RUN | 0.137593 | 0.302912 | 0.390306 | 0.001441 | 0.001118 | 0.001301 |
| pmr_flat_set_test.test | RUN | 0.109604 | 0.238376 | 0.335739 | 0.001307 | 0.001400 | 0.001258 |
| pmr_flat_map_test.test | RUN | 0.125872 | 0.271576 | 0.361721 | 0.001392 | 0.001070 | 0.001249 |
| pmr_devector_test.test | RUN | 0.087826 | 0.245086 | 0.288794 | 0.001270 | 0.001200 | 0.001173 |
| pmr_deque_test.test | RUN | 0.086188 | 0.200102 | 0.264175 | 0.001316 | 0.001330 | 0.001243 |
| pair_test.test | RUN | 0.212427 | 0.479040 | 0.617296 | 0.001185 | 0.001227 | 0.001176 |
| null_iterators_test.test | RUN | 0.331580 | 0.939865 | 1.000969 | 0.001181 | 0.001281 | 0.001249 |
| node_handle_test.test | RUN | 0.146557 | 1.233979 | 0.428813 | 0.001421 | 0.001294 | 0.001307 |
| node_allocator_test.test | RUN | 2.466909 | 12.898284 | 9.787852 | 0.009472 | 0.009248 | 0.009344 |
| new_delete_resource_test.test | RUN | 0.181579 | 0.727146 | 0.587522 | 0.001893 | 0.001840 | 0.001788 |
| nest_test.test | RUN | 0.490741 | 3.445356 | 2.138010 | 0.001295 | 0.001340 | 0.001332 |
| nest_api_test.test | RUN | 0.892453 | 6.482765 | 4.231465 | 0.002271 | 0.002574 | 0.002394 |
| monotonic_buffer_resource_test.test | RUN | 0.188248 | 1.319392 | 0.615967 | 0.001249 | 0.001493 | 0.001152 |
| memory_resource_test.test | RUN | 0.105869 | 0.363096 | 0.353010 | 0.001189 | 0.001222 | 0.001285 |
| map_test.test | RUN | 4.440676 | 21.793999 | 20.620426 | 0.010601 | 0.010249 | 0.009878 |
| list_test.test | RUN | 2.332458 | 11.252112 | 8.601873 | 0.021165 | 0.022335 | 0.022415 |
| is_constructible_test.test | RUN | 0.065585 | 0.126001 | 0.189513 | 0.000535 | 0.000510 | 0.001184 |
| insert_vs_emplace_test.test | RUN | 0.234710 | 0.858163 | 1.171410 | 0.001248 | 0.001294 | 0.001296 |
| hub_uses_allocator_test.test | RUN | 0.238673 | 0.717856 | 0.761654 | 0.001275 | 0.001259 | 0.001206 |
| hub_stability_test.test | RUN | 0.514504 | 3.534657 | 2.892087 | 0.001559 | 0.001572 | 0.001523 |
| hub_sort_test.test | RUN | 0.321284 | 1.590441 | 1.384900 | 0.540372 | 0.537762 | 0.504809 |
| hub_pocxx_test.test | RUN | 0.313082 | 1.827850 | 1.016606 | 0.001332 | 0.001414 | 0.001198 |
| hub_new_extended_alignment_test.test | RUN | 0.166911 | 0.546334 | 0.521734 | 0.001256 | 0.001324 | 0.001260 |
| hub_exception_safety_test.test | RUN | 0.750518 | 4.411551 | 2.801710 | 0.069412 | 0.069020 | 0.061942 |
| hub_empty_sort_test.test | RUN | 0.182437 | 0.497482 | 0.623777 | 0.001312 | 0.001305 | 0.001212 |
| hub_api_test.test | RUN | 2.331357 | 17.602302 | 9.224977 | 0.003466 | 0.003359 | 0.003198 |
| global_resource_test.test | RUN | 0.102454 | 0.328537 | 0.314964 | 0.001312 | 0.001422 | 0.001200 |
| flat_tree_test.test | RUN | 4.226379 | 27.854032 | 17.854755 | 0.001213 | 0.001377 | 0.001058 |
| flat_set_test.test | RUN | 5.193141 | 34.973432 | 22.803240 | 0.007533 | 0.007104 | 0.006910 |
| flat_set_adaptor_test.test | RUN | 4.035965 | 30.564049 | 17.812453 | 0.007644 | 0.007165 | 0.006994 |
| flat_map_test.test | RUN | 8.402582 | 52.324133 | 37.624313 | 0.008610 | 0.008221 | 0.007508 |
| flat_map_adaptor_test.test | RUN | 5.629162 | 37.923020 | 26.335309 | 0.007836 | 0.007756 | 0.007427 |
| explicit_inst_vector_test.test | RUN | 0.780710 | 5.055316 | 3.948992 | 0.001304 | 0.001406 | 0.001181 |
| explicit_inst_string_test.test | RUN | 1.107752 | 9.077728 | 5.509305 | 0.001284 | 0.001432 | 0.001086 |
| explicit_inst_static_vector_test.test | RUN | 0.096270 | 0.323827 | 0.347841 | 0.001233 | 0.001233 | 0.001166 |
| explicit_inst_stable_vector_test.test | RUN | 0.652452 | 3.268461 | 2.508077 | 0.001199 | 0.001321 | 0.001146 |
| explicit_inst_small_vector_test.test | RUN | 0.536999 | 2.963344 | 2.346800 | 0.000892 | 0.001337 | 0.001087 |
| explicit_inst_slist_test.test | RUN | 0.405747 | 2.680350 | 1.774085 | 0.001190 | 0.001275 | 0.001185 |
| explicit_inst_set_test.test | RUN | 0.561467 | 3.050752 | 2.100241 | 0.001298 | 0.001216 | 0.001060 |
| explicit_inst_map_test.test | RUN | 0.609005 | 3.227944 | 2.289057 | 0.001384 | 0.001224 | 0.001241 |
| explicit_inst_list_test.test | RUN | 0.142286 | 0.727129 | 0.581517 | 0.001242 | 0.001356 | 0.001062 |
| explicit_inst_flat_set_test.test | RUN | 3.557976 | 23.517888 | 13.484753 | 0.001166 | 0.001323 | 0.001194 |
| explicit_inst_flat_map_test.test | RUN | 3.903921 | 24.651790 | 15.201645 | 0.001156 | 0.001420 | 0.001241 |
| explicit_inst_devector_test.test | RUN | 0.452235 | 2.889740 | 1.927304 | 0.001287 | 0.001355 | 0.001223 |
| explicit_inst_deque_test.test | RUN | 0.449201 | 3.124987 | 2.077732 | 0.001364 | 0.001440 | 0.001092 |
| devector_test.test | RUN | 6.745156 | 36.684398 | 24.643358 | 0.003160 | 0.003144 | 0.003691 |
| devector_options_test.test | RUN | 0.292750 | 1.722104 | 1.057050 | 0.001498 | 0.001489 | 0.001428 |
| deque_test.test | RUN | 4.811473 | 23.430414 | 17.446773 | 0.364327 | 0.363648 | 0.437470 |
| deque_options_test.test | RUN | 0.213126 | 0.604350 | 0.767560 | 0.001275 | 0.001417 | 0.001304 |
| copy_move_algo_test.test | RUN | 0.200630 | 0.712237 | 0.668995 | 0.001600 | 0.001434 | 0.001524 |
| common_iterator_test.test | RUN | 0.013436 | 0.036589 | 0.036424 | 0.000490 | 0.000536 | 0.001061 |
| boost_iterator_comp_test.test | RUN | 0.276947 | 0.885333 | 0.981283 | 0.001273 | 0.001270 | 0.001153 |
| allocator_traits_test.test | RUN | 0.158967 | 0.377362 | 0.478737 | 0.001201 | 0.001382 | 0.001208 |
| alloc_full_test.test | RUN | 0.180496 | 0.823906 | 0.676280 | 0.003904 | 0.004244 | 0.004034 |
| alloc_basic_test.test | RUN | 0.152782 | 0.585831 | 0.516030 | 0.001320 | 0.001335 | 0.001321 |
| adaptive_pool_test.test | RUN | 2.282647 | 11.727395 | 9.996910 | 0.008449 | 0.008049 | 0.012597 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.018× | 1.017×, 1.019× | 1.007× |
| clang | 1.073× | 1.073×, 1.072× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 3 | 0.008970s | 0.008375s | 0.009038s | byte equality observed |
| alloc_basic_test.test | 10 | 0.000815s | 0.000851s | 0.000785s | byte equality observed |
| alloc_full_test.test | 7 | 0.002726s | 0.002751s | 0.002836s | byte equality observed |
| allocator_traits_test.test | 10 | 0.000782s | 0.000783s | 0.000773s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.000801s | 0.000780s | 0.000786s | byte equality observed |
| common_iterator_test.test | 10 | 0.000373s | 0.000380s | 0.000775s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001197s | 0.000892s | 0.001003s | byte equality observed |
| deque_options_test.test | 10 | 0.000831s | 0.000870s | 0.000829s | byte equality observed |
| deque_test.test | 1 | 0.369018s | 0.373497s | 0.441901s | byte equality observed |
| devector_options_test.test | 10 | 0.000891s | 0.000846s | 0.000851s | byte equality observed |
| devector_test.test | 5 | 0.002889s | 0.002806s | 0.003595s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.000718s | 0.000714s | 0.000726s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.000710s | 0.000714s | 0.000722s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.000727s | 0.000726s | 0.000745s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.000726s | 0.000730s | 0.000737s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.000710s | 0.000726s | 0.000722s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.000740s | 0.000728s | 0.000731s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.000722s | 0.000739s | 0.000732s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.000725s | 0.000734s | 0.000737s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.000724s | 0.000738s | 0.000721s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.000723s | 0.000737s | 0.000732s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.000712s | 0.000709s | 0.000727s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.000718s | 0.000727s | 0.000729s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.000721s | 0.000702s | 0.000720s | byte equality observed |
| flat_map_adaptor_test.test | 4 | 0.005691s | 0.005364s | 0.005392s | byte equality observed |
| flat_map_test.test | 4 | 0.006185s | 0.005723s | 0.005487s | byte equality observed |
| flat_set_adaptor_test.test | 4 | 0.005571s | 0.005046s | 0.005290s | byte equality observed |
| flat_set_test.test | 4 | 0.005472s | 0.004857s | 0.005162s | byte equality observed |
| flat_tree_test.test | 10 | 0.000738s | 0.000723s | 0.000729s | byte equality observed |
| global_resource_test.test | 10 | 0.000749s | 0.000741s | 0.000751s | byte equality observed |
| hub_api_test.test | 8 | 0.002387s | 0.002246s | 0.002163s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.000733s | 0.000724s | 0.000732s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.053500s | 0.059219s | 0.053376s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.000822s | 0.000812s | 0.000775s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.000775s | 0.000792s | 0.000749s | byte equality observed |
| hub_sort_test.test | 1 | 0.428316s | 0.448563s | 0.413172s | byte equality observed |
| hub_stability_test.test | 10 | 0.000960s | 0.000978s | 0.000996s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.000766s | 0.000766s | 0.000754s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.000759s | 0.000777s | 0.000771s | byte equality observed |
| is_constructible_test.test | 10 | 0.000355s | 0.000360s | 0.000716s | byte equality observed |
| list_test.test | 2 | 0.015361s | 0.015682s | 0.015884s | byte equality observed |
| map_test.test | 3 | 0.007551s | 0.007386s | 0.007210s | byte equality observed |
| memory_resource_test.test | 10 | 0.000763s | 0.000767s | 0.000769s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.000750s | 0.000770s | 0.000765s | byte equality observed |
| nest_api_test.test | 10 | 0.001643s | 0.001650s | 0.001650s | byte equality observed |
| nest_test.test | 10 | 0.000784s | 0.000798s | 0.000790s | byte equality observed |
| new_delete_resource_test.test | 10 | 0.001130s | 0.001141s | 0.001137s | byte equality observed |
| node_allocator_test.test | 3 | 0.006575s | 0.006639s | 0.006684s | byte equality observed |
| node_handle_test.test | 10 | 0.000770s | 0.000772s | 0.000753s | byte equality observed |
| null_iterators_test.test | 10 | 0.000765s | 0.000764s | 0.000763s | byte equality observed |
| pair_test.test | 10 | 0.000760s | 0.000767s | 0.000752s | byte equality observed |
| pmr_deque_test.test | 10 | 0.000728s | 0.000743s | 0.000725s | byte equality observed |
| pmr_devector_test.test | 10 | 0.000738s | 0.000746s | 0.000741s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.000728s | 0.000727s | 0.000735s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.000751s | 0.000734s | 0.000738s | byte equality observed |
| pmr_hub_test.test | 10 | 0.000753s | 0.000763s | 0.000748s | byte equality observed |
| pmr_list_test.test | 10 | 0.000747s | 0.000747s | 0.000755s | byte equality observed |
| pmr_map_test.test | 10 | 0.000746s | 0.000745s | 0.000739s | byte equality observed |
| pmr_nest_test.test | 10 | 0.000745s | 0.000749s | 0.000742s | byte equality observed |
| pmr_set_test.test | 10 | 0.000726s | 0.000752s | 0.000753s | byte equality observed |
| pmr_slist_test.test | 10 | 0.000748s | 0.000743s | 0.000743s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.000738s | 0.000746s | 0.000738s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.000757s | 0.000761s | 0.000754s | byte equality observed |
| pmr_string_test.test | 10 | 0.000362s | 0.000353s | 0.000775s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000368s | 0.000366s | 0.000792s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.000769s | 0.000760s | 0.000811s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.000770s | 0.000749s | 0.000809s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.000774s | 0.000759s | 0.000817s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.000767s | 0.000771s | 0.000813s | byte equality observed |
| segtor_options_test.test | 10 | 0.000808s | 0.000814s | 0.000828s | byte equality observed |
| segtor_test.test | 1 | 0.456844s | 0.469492s | 0.494945s | byte equality observed |
| set_test.test | 2 | 0.010663s | 0.009685s | 0.010294s | byte equality observed |
| slist_test.test | 2 | 0.016136s | 0.016179s | 0.015851s | byte equality observed |
| small_vector_options_test.test | 10 | 0.000855s | 0.000837s | 0.000811s | byte equality observed |
| small_vector_test.test | 7 | 0.001638s | 0.001601s | 0.002723s | byte equality observed |
| stable_vector_test.test | 1 | 0.027537s | 0.028034s | 0.028288s | byte equality observed |
| static_vector_options_test.test | 10 | 0.000814s | 0.000805s | 0.000791s | byte equality observed |
| static_vector_test.test | 10 | 0.001044s | 0.000996s | 0.001014s | byte equality observed |
| string_options_test.test | 10 | 0.000792s | 0.000798s | 0.000763s | byte equality observed |
| string_test.test | 3 | 0.009142s | 0.009009s | 0.009244s | byte equality observed |
| string_view_compat_test.test | 10 | 0.000760s | 0.000780s | 0.000732s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.000783s | 0.000801s | 0.000774s | byte equality observed |
| throw_exception_test.test | 10 | 0.000722s | 0.000735s | 0.000726s | byte equality observed |
| tree_test.test | 10 | 0.000731s | 0.000736s | 0.000722s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.000778s | 0.000784s | 0.000772s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.000722s | 0.000731s | 0.000732s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000348s | 0.000345s | 0.000711s | byte equality observed |
| vector_options_test.test | 10 | 0.000852s | 0.000858s | 0.000837s | byte equality observed |
| vector_test.test | 5 | 0.002871s | 0.002982s | 0.003895s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
