# libs/container/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| vector_test.test | RUN | 8.022634 | 40.071817 | 34.919797 | 0.007315 | 0.006479 | 0.009571 |
| vector_options_test.test | RUN | 0.428005 | 1.797450 | 1.589795 | 0.002406 | 0.002321 | 0.002380 |
| uses_allocator_test.test | RUN | 0.079613 | 0.152770 | 0.210620 | 0.000919 | 0.000908 | 0.002054 |
| uses_allocator_construction_test.test | RUN | 0.231147 | 0.582623 | 0.691241 | 0.002168 | 0.001937 | 0.002136 |
| unsynchronized_pool_resource_test.test | RUN | 0.299638 | 1.698622 | 0.909571 | 0.002256 | 0.002222 | 0.002155 |
| tree_test.test | RUN | 1.189075 | 6.072350 | 5.074232 | 0.002091 | 0.002060 | 0.002089 |
| throw_exception_test.test | RUN | 0.151334 | 0.364752 | 0.453871 | 0.002020 | 0.001976 | 0.002148 |
| synchronized_pool_resource_test.test | RUN | 0.293208 | 1.673893 | 0.913653 | 0.002332 | 0.002310 | 0.002253 |
| string_view_compat_test.test | RUN | 0.503424 | 3.355461 | 1.768942 | 0.002143 | 0.002139 | 0.002150 |
| string_test.test | RUN | 2.219122 | 12.801691 | 9.390360 | 0.020753 | 0.020238 | 0.020506 |
| string_options_test.test | RUN | 0.400651 | 2.674684 | 1.559817 | 0.002224 | 0.002466 | 0.002118 |
| static_vector_test.test | RUN | 2.073861 | 10.624507 | 9.425572 | 0.002673 | 0.002717 | 0.002694 |
| static_vector_options_test.test | RUN | 0.285929 | 0.712766 | 0.916125 | 0.002379 | 0.002352 | 0.002248 |
| stable_vector_test.test | RUN | 4.768526 | 21.678301 | 17.992438 | 0.038584 | 0.040604 | 0.042404 |
| small_vector_test.test | RUN | 3.272945 | 15.193315 | 13.016552 | 0.004832 | 0.003540 | 0.007029 |
| small_vector_options_test.test | RUN | 0.474471 | 1.836793 | 1.794660 | 0.002364 | 0.002308 | 0.001993 |
| slist_test.test | RUN | 2.825200 | 13.799275 | 11.579944 | 0.032553 | 0.031927 | 0.032135 |
| set_test.test | RUN | 4.102092 | 25.695222 | 21.236061 | 0.018802 | 0.016046 | 0.019691 |
| segtor_test.test | RUN | 5.840043 | 27.983243 | 23.432874 | 0.930274 | 0.849925 | 0.853940 |
| segtor_options_test.test | RUN | 0.337193 | 0.849170 | 1.096633 | 0.002274 | 0.002074 | 0.002158 |
| scoped_allocator_usage_test.test | RUN | 1.049486 | 4.232436 | 4.123996 | 0.002206 | 0.002065 | 0.002007 |
| scoped_allocator_adaptor_test.test | RUN | 0.525273 | 1.164886 | 1.839067 | 0.002074 | 0.002184 | 0.002030 |
| resource_adaptor_test.test | RUN | 0.255791 | 0.743904 | 0.788309 | 0.002063 | 0.002090 | 0.002060 |
| polymorphic_allocator_test.test | RUN | 0.219212 | 0.597116 | 0.661403 | 0.002078 | 0.001579 | 0.001720 |
| pmr_vector_test.test | RUN | 0.120033 | 0.219741 | 0.375397 | 0.000900 | 0.000938 | 0.001775 |
| pmr_string_test.test | RUN | 0.240855 | 0.464257 | 0.714800 | 0.000919 | 0.000994 | 0.002126 |
| pmr_stable_vector_test.test | RUN | 0.251362 | 0.733495 | 0.955842 | 0.002071 | 0.002038 | 0.001952 |
| pmr_small_vector_test.test | RUN | 0.141376 | 0.318051 | 0.431848 | 0.002050 | 0.001820 | 0.002040 |
| pmr_slist_test.test | RUN | 0.199976 | 0.983314 | 0.896710 | 0.002008 | 0.001908 | 0.001904 |
| pmr_set_test.test | RUN | 0.219814 | 0.538650 | 0.734189 | 0.001975 | 0.002116 | 0.002002 |
| pmr_nest_test.test | RUN | 0.173505 | 0.357955 | 0.446629 | 0.001890 | 0.002022 | 0.002062 |
| pmr_map_test.test | RUN | 0.230494 | 0.541274 | 0.656420 | 0.002046 | 0.002070 | 0.001788 |
| pmr_list_test.test | RUN | 0.156452 | 0.332004 | 0.469853 | 0.002080 | 0.002094 | 0.002106 |
| pmr_hub_test.test | RUN | 0.215875 | 0.453439 | 0.609725 | 0.001808 | 0.002038 | 0.001957 |
| pmr_flat_set_test.test | RUN | 0.166774 | 0.363833 | 0.530391 | 0.002089 | 0.002046 | 0.002006 |
| pmr_flat_map_test.test | RUN | 0.200970 | 0.418174 | 0.616482 | 0.001966 | 0.001846 | 0.001953 |
| pmr_devector_test.test | RUN | 0.131288 | 0.356176 | 0.467446 | 0.001361 | 0.001854 | 0.001934 |
| pmr_deque_test.test | RUN | 0.132636 | 0.299755 | 0.467026 | 0.002063 | 0.002085 | 0.001944 |
| pair_test.test | RUN | 0.338177 | 0.689837 | 1.027136 | 0.001618 | 0.002218 | 0.002142 |
| null_iterators_test.test | RUN | 0.519949 | 1.357237 | 1.710075 | 0.001776 | 0.002068 | 0.002027 |
| node_handle_test.test | RUN | 0.238492 | 1.679626 | 0.717545 | 0.002046 | 0.002198 | 0.002205 |
| node_allocator_test.test | RUN | 3.390069 | 16.724672 | 14.743631 | 0.013392 | 0.012583 | 0.013514 |
| new_delete_resource_test.test | RUN | 0.289290 | 1.054578 | 0.924525 | 0.003045 | 0.002842 | 0.003012 |
| nest_test.test | RUN | 0.619068 | 4.633535 | 3.214106 | 0.002236 | 0.002196 | 0.002225 |
| nest_api_test.test | RUN | 1.214484 | 8.957049 | 6.106939 | 0.003230 | 0.003291 | 0.003235 |
| monotonic_buffer_resource_test.test | RUN | 0.288002 | 1.833576 | 0.972110 | 0.002200 | 0.002184 | 0.002132 |
| memory_resource_test.test | RUN | 0.172865 | 0.538001 | 0.549917 | 0.002144 | 0.001980 | 0.001831 |
| map_test.test | RUN | 5.895294 | 28.971949 | 30.748894 | 0.013805 | 0.014029 | 0.013809 |
| list_test.test | RUN | 3.088362 | 14.793048 | 12.742594 | 0.031687 | 0.032291 | 0.033279 |
| is_constructible_test.test | RUN | 0.107004 | 0.208520 | 0.333814 | 0.000993 | 0.000928 | 0.002062 |
| insert_vs_emplace_test.test | RUN | 0.339704 | 1.207510 | 1.861396 | 0.002254 | 0.001894 | 0.002262 |
| hub_uses_allocator_test.test | RUN | 0.387496 | 1.049671 | 1.329861 | 0.002257 | 0.001945 | 0.001928 |
| hub_stability_test.test | RUN | 0.747524 | 4.699977 | 4.214420 | 0.002228 | 0.002610 | 0.002540 |
| hub_sort_test.test | RUN | 0.460182 | 2.197941 | 2.080631 | 0.679151 | 0.675985 | 0.652386 |
| hub_pocxx_test.test | RUN | 0.464505 | 2.514488 | 1.566833 | 0.001944 | 0.001772 | 0.002002 |
| hub_new_extended_alignment_test.test | RUN | 0.239948 | 0.789161 | 0.824597 | 0.002062 | 0.002321 | 0.001942 |
| hub_exception_safety_test.test | RUN | 1.030757 | 5.913149 | 4.408799 | 0.112610 | 0.104691 | 0.111047 |
| hub_empty_sort_test.test | RUN | 0.295236 | 0.735220 | 0.954122 | 0.002134 | 0.002114 | 0.002037 |
| hub_api_test.test | RUN | 3.055165 | 24.242305 | 14.047471 | 0.004860 | 0.004302 | 0.004470 |
| global_resource_test.test | RUN | 0.171306 | 0.495675 | 0.503997 | 0.002094 | 0.002250 | 0.002130 |
| flat_tree_test.test | RUN | 5.467226 | 36.404393 | 25.241453 | 0.002182 | 0.002110 | 0.002038 |
| flat_set_test.test | RUN | 6.725893 | 46.461665 | 33.344149 | 0.010691 | 0.009572 | 0.009983 |
| flat_set_adaptor_test.test | RUN | 5.157962 | 41.232733 | 26.040535 | 0.010550 | 0.009548 | 0.010616 |
| flat_map_test.test | RUN | 10.691309 | 68.661329 | 54.080662 | 0.011274 | 0.010761 | 0.011112 |
| flat_map_adaptor_test.test | RUN | 7.070110 | 50.413279 | 38.728697 | 0.010621 | 0.010334 | 0.010569 |
| explicit_inst_vector_test.test | RUN | 1.069675 | 7.032689 | 5.798323 | 0.002060 | 0.002216 | 0.002160 |
| explicit_inst_string_test.test | RUN | 1.493318 | 12.022691 | 8.017618 | 0.002110 | 0.002193 | 0.001964 |
| explicit_inst_static_vector_test.test | RUN | 0.155569 | 0.462057 | 0.600102 | 0.002056 | 0.002053 | 0.002036 |
| explicit_inst_stable_vector_test.test | RUN | 0.884411 | 4.373343 | 3.825508 | 0.002712 | 0.002068 | 0.002224 |
| explicit_inst_small_vector_test.test | RUN | 0.760092 | 4.000356 | 3.450090 | 0.002106 | 0.002227 | 0.001984 |
| explicit_inst_slist_test.test | RUN | 0.593185 | 3.616279 | 2.745220 | 0.002102 | 0.002088 | 0.001806 |
| explicit_inst_set_test.test | RUN | 0.810180 | 4.214245 | 3.212887 | 0.002197 | 0.002153 | 0.002180 |
| explicit_inst_map_test.test | RUN | 0.879852 | 4.369545 | 3.478606 | 0.002078 | 0.002108 | 0.002080 |
| explicit_inst_list_test.test | RUN | 0.206265 | 1.007185 | 0.901417 | 0.001993 | 0.002158 | 0.001964 |
| explicit_inst_flat_set_test.test | RUN | 4.516231 | 31.009026 | 19.542941 | 0.002066 | 0.002102 | 0.002083 |
| explicit_inst_flat_map_test.test | RUN | 4.977060 | 32.620253 | 22.300471 | 0.001886 | 0.002216 | 0.001994 |
| explicit_inst_devector_test.test | RUN | 0.636240 | 3.987766 | 2.853710 | 0.002008 | 0.002024 | 0.002140 |
| explicit_inst_deque_test.test | RUN | 0.636387 | 4.258316 | 3.107273 | 0.002012 | 0.002138 | 0.002062 |
| devector_test.test | RUN | 9.066620 | 52.338766 | 38.803661 | 0.004644 | 0.004405 | 0.005865 |
| devector_options_test.test | RUN | 0.429695 | 2.385815 | 1.602203 | 0.002474 | 0.002418 | 0.002338 |
| deque_test.test | RUN | 6.112768 | 28.138808 | 24.042817 | 0.523689 | 0.565069 | 0.549147 |
| deque_options_test.test | RUN | 0.328213 | 0.857754 | 1.151640 | 0.002062 | 0.002166 | 0.002144 |
| copy_move_algo_test.test | RUN | 0.303136 | 1.076404 | 1.034933 | 0.002454 | 0.002258 | 0.002446 |
| common_iterator_test.test | RUN | 0.024480 | 0.057236 | 0.057578 | 0.000936 | 0.000896 | 0.001883 |
| boost_iterator_comp_test.test | RUN | 0.429896 | 1.258238 | 1.519460 | 0.002121 | 0.002311 | 0.002093 |
| allocator_traits_test.test | RUN | 0.258349 | 0.566158 | 0.742088 | 0.002030 | 0.002094 | 0.002132 |
| alloc_full_test.test | RUN | 0.276719 | 1.174430 | 1.095955 | 0.006000 | 0.005919 | 0.005926 |
| alloc_basic_test.test | RUN | 0.236965 | 0.850559 | 0.841561 | 0.002176 | 0.002296 | 0.002224 |
| adaptive_pool_test.test | RUN | 2.442036 | 16.650629 | 9.711104 | 0.012906 | 0.012280 | 0.013284 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.954× | 0.956×, 0.952× | 1.004× |
| clang | 0.984× | 0.983×, 0.986× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adaptive_pool_test.test | 2 | 0.013268s | 0.012816s | 0.013554s | byte equality observed |
| alloc_basic_test.test | 10 | 0.001352s | 0.001300s | 0.001363s | byte equality observed |
| alloc_full_test.test | 6 | 0.003848s | 0.003872s | 0.003991s | byte equality observed |
| allocator_traits_test.test | 10 | 0.001233s | 0.001244s | 0.001259s | byte equality observed |
| boost_iterator_comp_test.test | 10 | 0.001302s | 0.001267s | 0.001262s | byte equality observed |
| common_iterator_test.test | 10 | 0.000614s | 0.000612s | 0.001268s | byte equality observed |
| copy_move_algo_test.test | 10 | 0.001584s | 0.001441s | 0.001451s | byte equality observed |
| deque_options_test.test | 10 | 0.001361s | 0.001412s | 0.001301s | byte equality observed |
| deque_test.test | 1 | 0.563677s | 0.508661s | 0.591330s | byte equality observed |
| devector_options_test.test | 10 | 0.001459s | 0.001406s | 0.001366s | byte equality observed |
| devector_test.test | 4 | 0.004085s | 0.003984s | 0.005490s | byte equality observed |
| explicit_inst_deque_test.test | 10 | 0.001190s | 0.001198s | 0.001205s | byte equality observed |
| explicit_inst_devector_test.test | 10 | 0.001183s | 0.001181s | 0.001204s | byte equality observed |
| explicit_inst_flat_map_test.test | 10 | 0.001204s | 0.001208s | 0.001194s | byte equality observed |
| explicit_inst_flat_set_test.test | 10 | 0.001192s | 0.001202s | 0.001185s | byte equality observed |
| explicit_inst_list_test.test | 10 | 0.001179s | 0.001180s | 0.001188s | byte equality observed |
| explicit_inst_map_test.test | 10 | 0.001189s | 0.001190s | 0.001189s | byte equality observed |
| explicit_inst_set_test.test | 10 | 0.001193s | 0.001189s | 0.001190s | byte equality observed |
| explicit_inst_slist_test.test | 10 | 0.001183s | 0.001194s | 0.001189s | byte equality observed |
| explicit_inst_small_vector_test.test | 10 | 0.001177s | 0.001198s | 0.001196s | byte equality observed |
| explicit_inst_stable_vector_test.test | 10 | 0.001188s | 0.001222s | 0.001188s | byte equality observed |
| explicit_inst_static_vector_test.test | 10 | 0.001166s | 0.001180s | 0.001179s | byte equality observed |
| explicit_inst_string_test.test | 10 | 0.001187s | 0.001209s | 0.001216s | byte equality observed |
| explicit_inst_vector_test.test | 10 | 0.001205s | 0.001206s | 0.001184s | byte equality observed |
| flat_map_adaptor_test.test | 3 | 0.007473s | 0.007570s | 0.007395s | byte equality observed |
| flat_map_test.test | 3 | 0.008085s | 0.007806s | 0.007791s | byte equality observed |
| flat_set_adaptor_test.test | 3 | 0.007601s | 0.006907s | 0.007787s | byte equality observed |
| flat_set_test.test | 3 | 0.007440s | 0.006635s | 0.007811s | byte equality observed |
| flat_tree_test.test | 10 | 0.001209s | 0.001219s | 0.001214s | byte equality observed |
| global_resource_test.test | 10 | 0.001232s | 0.001250s | 0.001238s | byte equality observed |
| hub_api_test.test | 6 | 0.003096s | 0.002808s | 0.002873s | byte equality observed |
| hub_empty_sort_test.test | 10 | 0.001201s | 0.001223s | 0.001220s | byte equality observed |
| hub_exception_safety_test.test | 1 | 0.083570s | 0.078036s | 0.079471s | byte equality observed |
| hub_new_extended_alignment_test.test | 10 | 0.001241s | 0.001257s | 0.001261s | byte equality observed |
| hub_pocxx_test.test | 10 | 0.001223s | 0.001250s | 0.001251s | byte equality observed |
| hub_sort_test.test | 1 | 0.568725s | 0.563386s | 0.546377s | byte equality observed |
| hub_stability_test.test | 10 | 0.001579s | 0.001501s | 0.001619s | byte equality observed |
| hub_uses_allocator_test.test | 10 | 0.001230s | 0.001192s | 0.001229s | byte equality observed |
| insert_vs_emplace_test.test | 10 | 0.001254s | 0.001225s | 0.001267s | byte equality observed |
| is_constructible_test.test | 10 | 0.000582s | 0.000561s | 0.001174s | byte equality observed |
| list_test.test | 1 | 0.022009s | 0.022486s | 0.022894s | byte equality observed |
| map_test.test | 2 | 0.010009s | 0.010158s | 0.010078s | byte equality observed |
| memory_resource_test.test | 10 | 0.001259s | 0.001216s | 0.001229s | byte equality observed |
| monotonic_buffer_resource_test.test | 10 | 0.001244s | 0.001209s | 0.001233s | byte equality observed |
| nest_api_test.test | 9 | 0.002025s | 0.002009s | 0.002117s | byte equality observed |
| nest_test.test | 10 | 0.001293s | 0.001253s | 0.001273s | byte equality observed |
| new_delete_resource_test.test | 9 | 0.001814s | 0.001807s | 0.001861s | byte equality observed |
| node_allocator_test.test | 3 | 0.009101s | 0.008976s | 0.009309s | byte equality observed |
| node_handle_test.test | 10 | 0.001235s | 0.001211s | 0.001230s | byte equality observed |
| null_iterators_test.test | 10 | 0.001205s | 0.001195s | 0.001197s | byte equality observed |
| pair_test.test | 10 | 0.001185s | 0.001204s | 0.001199s | byte equality observed |
| pmr_deque_test.test | 10 | 0.001183s | 0.001189s | 0.001186s | byte equality observed |
| pmr_devector_test.test | 10 | 0.001175s | 0.001188s | 0.001185s | byte equality observed |
| pmr_flat_map_test.test | 10 | 0.001177s | 0.001189s | 0.001174s | byte equality observed |
| pmr_flat_set_test.test | 10 | 0.001181s | 0.001189s | 0.001180s | byte equality observed |
| pmr_hub_test.test | 10 | 0.001166s | 0.001188s | 0.001208s | byte equality observed |
| pmr_list_test.test | 10 | 0.001164s | 0.001209s | 0.001189s | byte equality observed |
| pmr_map_test.test | 10 | 0.001188s | 0.001195s | 0.001190s | byte equality observed |
| pmr_nest_test.test | 10 | 0.001186s | 0.001199s | 0.001200s | byte equality observed |
| pmr_set_test.test | 10 | 0.001180s | 0.001204s | 0.001200s | byte equality observed |
| pmr_slist_test.test | 10 | 0.001194s | 0.001183s | 0.001192s | byte equality observed |
| pmr_small_vector_test.test | 10 | 0.001185s | 0.001200s | 0.001197s | byte equality observed |
| pmr_stable_vector_test.test | 10 | 0.001189s | 0.001197s | 0.001210s | byte equality observed |
| pmr_string_test.test | 10 | 0.000593s | 0.000595s | 0.001215s | byte equality observed |
| pmr_vector_test.test | 10 | 0.000586s | 0.000599s | 0.001257s | byte equality observed |
| polymorphic_allocator_test.test | 10 | 0.001238s | 0.001256s | 0.001264s | byte equality observed |
| resource_adaptor_test.test | 10 | 0.001231s | 0.001240s | 0.001317s | byte equality observed |
| scoped_allocator_adaptor_test.test | 10 | 0.001269s | 0.001212s | 0.001246s | byte equality observed |
| scoped_allocator_usage_test.test | 10 | 0.001285s | 0.001239s | 0.001284s | byte equality observed |
| segtor_options_test.test | 10 | 0.001315s | 0.001291s | 0.001295s | byte equality observed |
| segtor_test.test | 1 | 0.537170s | 0.500520s | 0.491772s | byte equality observed |
| set_test.test | 2 | 0.014000s | 0.012491s | 0.014225s | byte equality observed |
| slist_test.test | 1 | 0.021701s | 0.022062s | 0.021981s | byte equality observed |
| small_vector_options_test.test | 10 | 0.001386s | 0.001337s | 0.001326s | byte equality observed |
| small_vector_test.test | 5 | 0.002734s | 0.002432s | 0.004576s | byte equality observed |
| stable_vector_test.test | 1 | 0.032427s | 0.032661s | 0.034042s | byte equality observed |
| static_vector_options_test.test | 10 | 0.001310s | 0.001267s | 0.001309s | byte equality observed |
| static_vector_test.test | 10 | 0.001634s | 0.001536s | 0.001620s | byte equality observed |
| string_options_test.test | 10 | 0.001279s | 0.001257s | 0.001262s | byte equality observed |
| string_test.test | 2 | 0.014210s | 0.015305s | 0.014815s | byte equality observed |
| string_view_compat_test.test | 10 | 0.001238s | 0.001222s | 0.001219s | byte equality observed |
| synchronized_pool_resource_test.test | 10 | 0.001293s | 0.001262s | 0.001294s | byte equality observed |
| throw_exception_test.test | 10 | 0.001194s | 0.001171s | 0.001192s | byte equality observed |
| tree_test.test | 10 | 0.001215s | 0.001172s | 0.001184s | byte equality observed |
| unsynchronized_pool_resource_test.test | 10 | 0.001273s | 0.001263s | 0.001275s | byte equality observed |
| uses_allocator_construction_test.test | 10 | 0.001188s | 0.001176s | 0.001204s | byte equality observed |
| uses_allocator_test.test | 10 | 0.000578s | 0.000559s | 0.001170s | byte equality observed |
| vector_options_test.test | 10 | 0.001404s | 0.001363s | 0.001383s | byte equality observed |
| vector_test.test | 3 | 0.004554s | 0.004433s | 0.006270s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
