# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.026927 | 0.059056 | 0.087127 | — | — | — |
| complex_h.test | COMPILE | 0.114531 | 0.257653 | 0.346532 | — | — | — |
| mp_size.test | RUN | 0.143433 | 0.862128 | 0.485621 | 0.001150 | 0.001167 | 0.001026 |
| mp_size_2.test | RUN | 0.012070 | 0.029512 | 0.042425 | 0.000509 | 0.000553 | 0.001033 |
| mp_empty.test | RUN | 0.128788 | 0.548330 | 0.446039 | 0.001370 | 0.001285 | 0.001016 |
| mp_empty_2.test | RUN | 0.011350 | 0.031712 | 0.041289 | 0.000531 | 0.000575 | 0.001003 |
| mp_assign.test | RUN | 0.153937 | 1.142876 | 0.609287 | 0.001202 | 0.001259 | 0.001006 |
| mp_assign_2.test | RUN | 0.011417 | 0.031178 | 0.039090 | 0.000487 | 0.000652 | 0.001066 |
| mp_clear.test | RUN | 0.127324 | 0.484279 | 0.451157 | 0.001184 | 0.001272 | 0.001051 |
| mp_clear_2.test | RUN | 0.012183 | 0.029567 | 0.039526 | 0.000458 | 0.000436 | 0.001003 |
| mp_front.test | RUN | 0.137574 | 0.760779 | 0.499528 | 0.001251 | 0.001212 | 0.001069 |
| mp_front_2.test | RUN | 0.010844 | 0.029242 | 0.040312 | 0.000494 | 0.000506 | 0.000993 |
| mp_pop_front.test | RUN | 0.134642 | 0.794778 | 0.514635 | 0.001097 | 0.001181 | 0.001048 |
| mp_pop_front_2.test | RUN | 0.011455 | 0.028657 | 0.040185 | 0.000528 | 0.000540 | 0.001050 |
| mp_second.test | RUN | 0.135945 | 0.507485 | 0.471534 | 0.000936 | 0.001354 | 0.001059 |
| mp_second_2.test | RUN | 0.011472 | 0.029920 | 0.040185 | 0.000493 | 0.000416 | 0.000994 |
| mp_third.test | RUN | 0.133855 | 0.461811 | 0.447436 | 0.001165 | 0.001200 | 0.001006 |
| mp_third_2.test | RUN | 0.011229 | 0.029925 | 0.041832 | 0.000455 | 0.000493 | 0.001022 |
| mp_push_front.test | RUN | 0.177083 | 1.705037 | 0.834603 | 0.001145 | 0.001254 | 0.001064 |
| mp_push_front_2.test | RUN | 0.011105 | 0.029780 | 0.039754 | 0.000479 | 0.000437 | 0.000972 |
| mp_push_back.test | RUN | 0.180080 | 1.712840 | 0.836637 | 0.001105 | 0.001142 | 0.001073 |
| mp_push_back_2.test | RUN | 0.011557 | 0.030479 | 0.042348 | 0.000479 | 0.000505 | 0.001056 |
| mp_rename.test | RUN | 0.171649 | 1.568201 | 0.711067 | 0.001126 | 0.001258 | 0.000920 |
| mp_rename_2.test | RUN | 0.011509 | 0.030468 | 0.041743 | 0.000471 | 0.000494 | 0.001013 |
| mp_append.test | RUN | 0.175023 | 1.784466 | 0.788426 | 0.001159 | 0.001212 | 0.001044 |
| mp_append_2.test | RUN | 0.440744 | 4.066072 | 1.083073 | 0.001191 | 0.001150 | 0.000961 |
| mp_append_3.test | RUN | 0.011327 | 0.029903 | 0.038991 | 0.000457 | 0.000503 | 0.001030 |
| mp_append_sf.test | RUN | 0.127278 | 0.426241 | 0.415114 | 0.001191 | 0.001216 | 0.001048 |
| mp_replace_front.test | RUN | 0.164409 | 1.270371 | 0.629739 | 0.001250 | 0.001329 | 0.000985 |
| mp_replace_front_2.test | RUN | 0.010656 | 0.030498 | 0.040802 | 0.000491 | 0.000494 | 0.000968 |
| mp_replace_second.test | RUN | 0.152222 | 0.816614 | 0.585198 | 0.001088 | 0.001295 | 0.000983 |
| mp_replace_second_2.test | RUN | 0.011722 | 0.030361 | 0.040427 | 0.000473 | 0.000523 | 0.001017 |
| mp_replace_third.test | RUN | 0.144903 | 0.677183 | 0.522533 | 0.001279 | 0.001232 | 0.001020 |
| mp_replace_third_2.test | RUN | 0.012005 | 0.028292 | 0.038981 | 0.000422 | 0.000484 | 0.000987 |
| mp_apply_q.test | RUN | 0.166592 | 1.577748 | 0.710886 | 0.001233 | 0.001186 | 0.001064 |
| mp_apply_q_sf.test | RUN | 0.133079 | 0.453367 | 0.434834 | 0.001070 | 0.001319 | 0.001030 |
| mp_is_list.test | RUN | 0.135033 | 0.525028 | 0.439644 | 0.001146 | 0.001283 | 0.001074 |
| mp_list_c.test | RUN | 0.136086 | 0.645083 | 0.493187 | 0.001147 | 0.001283 | 0.000760 |
| mp_transform_front.test | RUN | 0.150703 | 1.263713 | 0.630273 | 0.001057 | 0.001212 | 0.001020 |
| mp_transform_front_2.test | RUN | 0.011438 | 0.030054 | 0.042087 | 0.000445 | 0.000445 | 0.000976 |
| mp_transform_second.test | RUN | 0.147285 | 1.096024 | 0.579257 | 0.001061 | 0.001263 | 0.001104 |
| mp_transform_second_2.test | RUN | 0.011396 | 0.028932 | 0.039905 | 0.000491 | 0.000486 | 0.001073 |
| mp_transform_third.test | RUN | 0.138165 | 0.841420 | 0.492075 | 0.001175 | 0.001372 | 0.001025 |
| mp_transform_third_2.test | RUN | 0.011925 | 0.026458 | 0.040522 | 0.000484 | 0.000465 | 0.001051 |
| mp_list_v.test | RUN | 0.011071 | 0.029339 | 0.040234 | 0.000430 | 0.000444 | 0.001098 |
| mp_rename_v.test | RUN | 0.010646 | 0.029757 | 0.039416 | 0.000401 | 0.000427 | 0.001084 |
| mp_is_value_list.test | RUN | 0.123141 | 0.324770 | 0.410433 | 0.001192 | 0.001290 | 0.001041 |
| mp_transform.test | RUN | 0.358371 | 2.768151 | 1.339812 | 0.001173 | 0.001502 | 0.001091 |
| mp_transform_2.test | RUN | 0.118075 | 0.287673 | 0.377917 | 0.001045 | 0.001254 | 0.001021 |
| mp_transform_q.test | RUN | 0.349206 | 2.639614 | 1.297089 | 0.001256 | 0.000975 | 0.000958 |
| mp_transform_q_2.test | RUN | 0.330594 | 0.810579 | 1.627124 | 0.001106 | 0.001220 | 0.001197 |
| mp_transform_sf.test | RUN | 0.136117 | 0.447344 | 0.455563 | 0.001062 | 0.001233 | 0.001062 |
| mp_transform_if.test | RUN | 0.172479 | 1.334941 | 0.689584 | 0.001210 | 0.001167 | 0.001141 |
| mp_transform_if_q.test | RUN | 0.168662 | 1.327697 | 0.708103 | 0.001186 | 0.001293 | 0.001029 |
| mp_filter.test | RUN | 0.151360 | 0.760240 | 0.511023 | 0.001131 | 0.001453 | 0.001014 |
| mp_fill.test | RUN | 0.144273 | 0.590363 | 0.504272 | 0.001093 | 0.001312 | 0.001030 |
| mp_fill_2.test | RUN | 0.021009 | 0.048162 | 0.067483 | 0.000462 | 0.000578 | 0.001014 |
| mp_count.test | RUN | 0.287510 | 1.383256 | 0.783018 | 0.001343 | 0.001324 | 0.001106 |
| mp_count_if.test | RUN | 0.301350 | 1.425924 | 0.841025 | 0.001046 | 0.001214 | 0.001131 |
| mp_count_if_q.test | RUN | 0.145930 | 0.901830 | 0.493528 | 0.001086 | 0.001392 | 0.001105 |
| mp_contains.test | RUN | 0.136662 | 0.549247 | 0.458207 | 0.001174 | 0.001387 | 0.001115 |
| mp_starts_with.test | RUN | 0.136842 | 0.554335 | 0.468453 | 0.001207 | 0.001165 | 0.001084 |
| mp_starts_with_sf.test | RUN | 0.134490 | 0.458967 | 0.436700 | 0.001192 | 0.001175 | 0.001052 |
| mp_repeat.test | RUN | 0.194576 | 2.285019 | 0.902454 | 0.001147 | 0.001061 | 0.001096 |
| mp_repeat_2.test | RUN | 0.020594 | 0.049032 | 0.069304 | 0.000478 | 0.000671 | 0.001038 |
| mp_repeat_3.test | RUN | 0.179596 | 0.293272 | 0.427861 | 0.001104 | 0.001420 | 0.001074 |
| mp_product.test | RUN | 0.162405 | 1.398407 | 0.661545 | 0.001042 | 0.001250 | 0.001050 |
| mp_drop.test | RUN | 0.179439 | 1.725816 | 0.729174 | 0.001100 | 0.001133 | 0.001013 |
| mp_drop_2.test | RUN | 0.018987 | 0.048597 | 0.068661 | 0.000472 | 0.000570 | 0.000939 |
| mp_iota.test | RUN | 0.166797 | 1.475869 | 0.642458 | 0.001356 | 0.001342 | 0.001026 |
| mp_iota_2.test | RUN | 0.185320 | 1.749647 | 0.743935 | 0.001181 | 0.001310 | 0.001005 |
| mp_at.test | RUN | 0.147557 | 0.746694 | 0.524833 | 0.001169 | 0.001158 | 0.000967 |
| mp_at_2.test | RUN | 0.020848 | 0.047312 | 0.068027 | 0.000476 | 0.000516 | 0.000979 |
| mp_at_sf.test | RUN | 0.138462 | 0.458106 | 0.442651 | 0.001120 | 0.001230 | 0.001051 |
| mp_take.test | RUN | 0.237216 | 2.276927 | 0.909242 | 0.001180 | 0.001340 | 0.001114 |
| mp_take_2.test | RUN | 0.020830 | 0.047554 | 0.063506 | 0.000485 | 0.000480 | 0.000962 |
| mp_slice.test | RUN | 0.308595 | 2.292816 | 1.134670 | 0.001249 | 0.001191 | 0.001032 |
| mp_slice_2.test | RUN | 0.020986 | 0.047549 | 0.067561 | 0.000485 | 0.000529 | 0.000962 |
| mp_replace.test | RUN | 0.168290 | 1.157507 | 0.733177 | 0.001093 | 0.001276 | 0.001069 |
| mp_replace_if.test | RUN | 0.167866 | 1.016202 | 0.660894 | 0.001213 | 0.001274 | 0.001056 |
| mp_replace_if_q.test | RUN | 0.168345 | 1.017886 | 0.671029 | 0.001088 | 0.001226 | 0.001063 |
| mp_copy_if.test | RUN | 0.170484 | 1.449640 | 0.629066 | 0.001392 | 0.001366 | 0.001053 |
| mp_copy_if_q.test | RUN | 0.171872 | 1.439649 | 0.640035 | 0.001165 | 0.001230 | 0.000976 |
| mp_remove.test | RUN | 0.165054 | 0.958219 | 0.649783 | 0.001152 | 0.001316 | 0.001012 |
| mp_remove_if.test | RUN | 0.174508 | 1.511455 | 0.679113 | 0.001137 | 0.001248 | 0.001086 |
| mp_remove_if_q.test | RUN | 0.172870 | 1.519488 | 0.683781 | 0.001286 | 0.001182 | 0.001067 |
| mp_partition.test | RUN | 0.173334 | 1.421031 | 0.717919 | 0.001188 | 0.001413 | 0.001187 |
| mp_partition_q.test | RUN | 0.169324 | 1.422372 | 0.722490 | 0.001164 | 0.001343 | 0.001013 |
| mp_sort.test | RUN | 0.159313 | 1.027970 | 0.621037 | 0.001128 | 0.001386 | 0.001103 |
| mp_sort_q.test | RUN | 0.161745 | 1.022605 | 0.635890 | 0.001176 | 0.001286 | 0.001007 |
| mp_find.test | RUN | 0.157468 | 1.095402 | 0.546461 | 0.001086 | 0.001205 | 0.000900 |
| mp_find_if.test | RUN | 0.158910 | 0.994321 | 0.515052 | 0.001156 | 0.001338 | 0.000958 |
| mp_find_if_q.test | RUN | 0.162218 | 1.121336 | 0.635287 | 0.001122 | 0.001265 | 0.001093 |
| mp_reverse.test | RUN | 0.363053 | 2.996869 | 1.275685 | 0.001118 | 0.001372 | 0.001129 |
| mp_fold.test | RUN | 0.633801 | 2.358858 | 3.236537 | 0.001127 | 0.001421 | 0.001101 |
| mp_fold_q.test | RUN | 0.155058 | 1.004425 | 0.604441 | 0.001343 | 0.001249 | 0.001070 |
| mp_fold_q_sf.test | RUN | 0.142791 | 0.466615 | 0.462183 | 0.001250 | 0.001470 | 0.001125 |
| mp_reverse_fold.test | RUN | 0.315197 | 2.238575 | 0.888113 | 0.001146 | 0.001326 | 0.001103 |
| mp_reverse_fold_q.test | RUN | 0.162195 | 1.215899 | 0.642298 | 0.001246 | 0.001292 | 0.001028 |
| mp_unique.test | RUN | 0.161679 | 1.111236 | 0.622386 | 0.001082 | 0.001285 | 0.000964 |
| mp_unique_if.test | RUN | 0.331801 | 2.313591 | 1.012191 | 0.001112 | 0.001469 | 0.001058 |
| mp_unique_if_q.test | RUN | 0.282730 | 2.325238 | 0.795655 | 0.001174 | 0.001237 | 0.001262 |
| mp_all_of.test | RUN | 0.420015 | 1.229528 | 1.040984 | 0.001146 | 0.001255 | 0.001041 |
| mp_all_of_q.test | RUN | 0.134536 | 0.542297 | 0.460050 | 0.001219 | 0.001228 | 0.001025 |
| mp_any_of.test | RUN | 0.413498 | 1.294184 | 1.017059 | 0.001141 | 0.001232 | 0.001086 |
| mp_any_of_q.test | RUN | 0.140345 | 0.509831 | 0.470716 | 0.001228 | 0.001231 | 0.001152 |
| mp_none_of.test | RUN | 0.414008 | 1.298799 | 1.008292 | 0.001272 | 0.001200 | 0.001001 |
| mp_none_of_q.test | RUN | 0.136669 | 0.515458 | 0.472344 | 0.001267 | 0.001258 | 0.001018 |
| mp_replace_at.test | RUN | 0.166666 | 1.107389 | 0.723342 | 0.001084 | 0.001352 | 0.001074 |
| mp_replace_at_c.test | RUN | 0.172310 | 1.124298 | 0.722047 | 0.001054 | 0.001196 | 0.001042 |
| mp_for_each.test | RUN | 0.162963 | 0.721604 | 0.701402 | 0.001119 | 0.001264 | 0.001033 |
| mp_insert.test | RUN | 0.290964 | 2.279786 | 1.050745 | 0.001192 | 0.001202 | 0.001046 |
| mp_insert_2.test | RUN | 0.020548 | 0.047794 | 0.065257 | 0.000448 | 0.000492 | 0.001061 |
| mp_erase.test | RUN | 0.325363 | 2.412699 | 1.233920 | 0.001118 | 0.001233 | 0.001067 |
| mp_erase_2.test | RUN | 0.020431 | 0.045915 | 0.068572 | 0.000450 | 0.000463 | 0.000970 |
| mp_with_index.test | RUN | 0.425590 | 4.813177 | 2.636957 | 0.001561 | 0.001566 | 0.001248 |
| mp_with_index_cx.test | RUN | 0.002230 | 0.014429 | 0.018596 | 0.000476 | 0.000510 | 0.000979 |
| mp_from_sequence.test | RUN | 0.169850 | 1.264293 | 0.671292 | 0.001146 | 0.001291 | 0.001099 |
| mp_from_sequence_2.test | RUN | 0.177445 | 1.500905 | 0.754683 | 0.001135 | 0.001268 | 0.001029 |
| mp_from_sequence_3.test | RUN | 0.151075 | 0.654009 | 0.513766 | 0.001125 | 0.001371 | 0.001033 |
| mp_min_element.test | RUN | 0.139368 | 0.584759 | 0.480568 | 0.001101 | 0.001254 | 0.001016 |
| mp_min_element_2.test | RUN | 0.020557 | 0.046496 | 0.069469 | 0.000389 | 0.000538 | 0.000987 |
| mp_min_element_q.test | RUN | 0.141019 | 0.589469 | 0.472287 | 0.001182 | 0.001173 | 0.001080 |
| mp_min_element_q_2.test | RUN | 0.021040 | 0.046329 | 0.067696 | 0.000473 | 0.000529 | 0.001059 |
| mp_max_element.test | RUN | 0.145082 | 0.585465 | 0.470729 | 0.001241 | 0.001234 | 0.001077 |
| mp_max_element_2.test | RUN | 0.021162 | 0.045792 | 0.065482 | 0.000472 | 0.000550 | 0.000999 |
| mp_max_element_q.test | RUN | 0.138890 | 0.581325 | 0.481215 | 0.001158 | 0.001235 | 0.000980 |
| mp_max_element_q_2.test | RUN | 0.020463 | 0.047451 | 0.067985 | 0.000517 | 0.000488 | 0.000988 |
| mp_nth_element.test | RUN | 0.154966 | 0.840471 | 0.594810 | 0.001184 | 0.001310 | 0.000897 |
| mp_nth_element_q.test | RUN | 0.158716 | 0.832397 | 0.580833 | 0.001056 | 0.001352 | 0.001049 |
| mp_back.test | RUN | 0.156100 | 0.667992 | 0.552253 | 0.001076 | 0.001276 | 0.001021 |
| mp_back_2.test | RUN | 0.021168 | 0.046759 | 0.068777 | 0.000424 | 0.000470 | 0.001010 |
| mp_pop_back.test | RUN | 0.500728 | 4.641049 | 1.220441 | 0.001094 | 0.001235 | 0.001036 |
| mp_pop_back_2.test | RUN | 0.020668 | 0.048087 | 0.064467 | 0.000507 | 0.000484 | 0.001020 |
| mp_flatten.test | RUN | 0.180988 | 1.620186 | 0.805910 | 0.001217 | 0.001329 | 0.001091 |
| mp_rotate_left.test | RUN | 0.184694 | 1.753645 | 0.786620 | 0.001147 | 0.001229 | 0.001098 |
| mp_rotate_right.test | RUN | 0.186935 | 1.771528 | 0.796350 | 0.001069 | 0.001307 | 0.001059 |
| mp_power_set.test | RUN | 0.180441 | 1.666715 | 0.802787 | 0.001151 | 0.001311 | 0.001154 |
| mp_partial_sum.test | RUN | 0.266293 | 2.282646 | 0.911307 | 0.001153 | 0.001280 | 0.000971 |
| mp_iterate.test | RUN | 0.161698 | 0.664286 | 0.620572 | 0.001187 | 0.001296 | 0.001115 |
| mp_pairwise_fold.test | RUN | 0.185183 | 1.548343 | 0.799060 | 0.001137 | 0.001390 | 0.000995 |
| mp_pairwise_fold_q.test | RUN | 0.140377 | 0.449799 | 0.470580 | 0.001190 | 0.001186 | 0.001101 |
| mp_sliding_fold.test | RUN | 0.404672 | 3.007891 | 1.549593 | 0.001240 | 0.001320 | 0.001183 |
| mp_sliding_fold_q.test | RUN | 0.399995 | 3.009016 | 1.534608 | 0.001083 | 0.001292 | 0.001067 |
| mp_intersperse.test | RUN | 0.171866 | 1.106960 | 0.696273 | 0.001210 | 0.001265 | 0.001138 |
| mp_split.test | RUN | 0.268965 | 2.119038 | 0.982811 | 0.001126 | 0.001223 | 0.001061 |
| mp_join.test | RUN | 0.192239 | 1.793099 | 0.876092 | 0.001159 | 0.001384 | 0.000997 |
| integral.test | RUN | 0.144410 | 0.780787 | 0.531138 | 0.001264 | 0.001160 | 0.000986 |
| mp_value.test | RUN | 0.008716 | 0.025114 | 0.032637 | 0.000503 | 0.000508 | 0.000921 |
| mp_identity.test | RUN | 0.137797 | 0.718609 | 0.504216 | 0.001054 | 0.001300 | 0.001048 |
| mp_inherit.test | RUN | 0.135934 | 0.502515 | 0.461402 | 0.001161 | 0.001271 | 0.000977 |
| mp_if.test | RUN | 0.136148 | 0.585816 | 0.465245 | 0.001162 | 0.001222 | 0.001057 |
| mp_if_sf.test | RUN | 0.125720 | 0.424228 | 0.419316 | 0.001119 | 0.001331 | 0.000949 |
| mp_eval_if.test | RUN | 0.137827 | 0.625927 | 0.480863 | 0.001021 | 0.001184 | 0.001041 |
| mp_eval_if_sf.test | RUN | 0.125108 | 0.427051 | 0.424157 | 0.001241 | 0.001173 | 0.000974 |
| mp_valid.test | RUN | 0.135429 | 0.431015 | 0.430847 | 0.001322 | 0.001163 | 0.000992 |
| mp_defer.test | RUN | 0.140197 | 0.751741 | 0.528476 | 0.001104 | 0.001301 | 0.001119 |
| mp_quote.test | RUN | 0.145965 | 0.767122 | 0.547255 | 0.001176 | 0.001230 | 0.001042 |
| mp_invoke_q.test | RUN | 0.159674 | 1.023724 | 0.595800 | 0.001204 | 0.001259 | 0.000936 |
| mp_invoke_q_sf.test | RUN | 0.130384 | 0.441468 | 0.422254 | 0.001107 | 0.001275 | 0.001122 |
| mp_quote_trait.test | RUN | 0.142400 | 0.856443 | 0.530113 | 0.001109 | 0.001125 | 0.001163 |
| mp_cond.test | RUN | 0.134257 | 0.508170 | 0.454845 | 0.001109 | 0.001243 | 0.001042 |
| mp_cond_sf.test | RUN | 0.125776 | 0.443554 | 0.427519 | 0.001366 | 0.001301 | 0.001086 |
| mp_not_fn.test | RUN | 0.128365 | 0.436873 | 0.421576 | 0.001160 | 0.001239 | 0.001043 |
| mp_eval_if_not.test | RUN | 0.133327 | 0.633809 | 0.477325 | 0.001226 | 0.001155 | 0.001059 |
| mp_eval_or.test | RUN | 0.130803 | 0.337108 | 0.442448 | 0.001079 | 0.001359 | 0.001079 |
| mp_compose.test | RUN | 0.146822 | 1.041040 | 0.579251 | 0.001157 | 0.001206 | 0.001048 |
| mp_valid_and_true.test | RUN | 0.132069 | 0.527972 | 0.439913 | 0.001115 | 0.001263 | 0.001039 |
| mp_compose_sf.test | COMPILE | 0.030324 | 0.058824 | 0.097177 | — | — | — |
| integer_sequence.test | RUN | 0.161897 | 1.037988 | 0.654745 | 0.001062 | 0.001288 | 0.001076 |
| tuple_for_each.test | RUN | 0.135409 | 0.377122 | 0.462955 | 0.001109 | 0.001111 | 0.001165 |
| tuple_for_each_cx.test | COMPILE | 0.023581 | 0.052159 | 0.073558 | — | — | — |
| tuple_apply.test | RUN | 0.120974 | 0.371612 | 0.462575 | 0.001167 | 0.001303 | 0.001063 |
| tuple_apply_cx.test | COMPILE | 0.036089 | 0.074514 | 0.105471 | — | — | — |
| construct_from_tuple.test | RUN | 0.139418 | 0.400555 | 0.461918 | 0.001179 | 0.001238 | 0.001132 |
| construct_from_tuple_cx.test | COMPILE | 0.034568 | 0.074373 | 0.099450 | — | — | — |
| tuple_transform.test | RUN | 0.216599 | 0.818907 | 0.880073 | 0.001178 | 0.001140 | 0.001076 |
| tuple_transform_2.test | RUN | 0.188146 | 0.583405 | 0.804415 | 0.001174 | 0.001180 | 0.001090 |
| tuple_transform_cx.test | COMPILE | 0.031492 | 0.073858 | 0.103535 | — | — | — |
| mp_set_contains.test | RUN | 0.132728 | 0.539658 | 0.466564 | 0.001096 | 0.001183 | 0.001112 |
| mp_set_push_back.test | RUN | 0.182181 | 1.688370 | 0.804843 | 0.001206 | 0.001381 | 0.001075 |
| mp_set_push_front.test | RUN | 0.260884 | 2.005781 | 0.925092 | 0.001316 | 0.001201 | 0.001050 |
| mp_is_set.test | RUN | 0.138837 | 0.540866 | 0.471188 | 0.001160 | 0.001261 | 0.001016 |
| mp_set_union.test | RUN | 0.177250 | 1.428620 | 0.769207 | 0.001150 | 0.001374 | 0.001016 |
| mp_set_union_sf.test | RUN | 0.135982 | 0.424473 | 0.428123 | 0.001073 | 0.001130 | 0.000999 |
| mp_set_difference.test | RUN | 0.167043 | 1.112702 | 0.644510 | 0.001383 | 0.001023 | 0.001146 |
| mp_set_difference_sf.test | RUN | 0.132256 | 0.429957 | 0.422658 | 0.001080 | 0.001260 | 0.001033 |
| mp_set_intersection.test | RUN | 0.163016 | 1.097257 | 0.628775 | 0.001074 | 0.001129 | 0.001096 |
| mp_set_intersection_sf.test | RUN | 0.133008 | 0.427665 | 0.422178 | 0.001070 | 0.001272 | 0.001113 |
| mp_all.test | RUN | 0.134457 | 0.529090 | 0.463060 | 0.001131 | 0.001113 | 0.001143 |
| mp_all_2.test | RUN | 0.425396 | 1.154047 | 1.023456 | 0.001136 | 0.001081 | 0.001150 |
| mp_and.test | RUN | 0.133413 | 0.523181 | 0.461171 | 0.001157 | 0.001298 | 0.001103 |
| mp_any.test | RUN | 0.134484 | 0.530128 | 0.427713 | 0.001202 | 0.001219 | 0.001051 |
| mp_any_2.test | RUN | 0.413207 | 1.146018 | 1.041145 | 0.001305 | 0.001257 | 0.001105 |
| mp_or.test | RUN | 0.139050 | 0.526639 | 0.449283 | 0.001151 | 0.001248 | 0.001083 |
| mp_same.test | RUN | 0.272672 | 0.877247 | 0.723782 | 0.001138 | 0.001221 | 0.001095 |
| mp_plus.test | RUN | 0.147451 | 0.631607 | 0.495441 | 0.001062 | 0.001127 | 0.001022 |
| mp_less.test | RUN | 0.138515 | 0.534079 | 0.447944 | 0.001102 | 0.001193 | 0.001065 |
| mp_min.test | RUN | 0.130680 | 0.480137 | 0.450580 | 0.001288 | 0.001225 | 0.001231 |
| mp_max.test | RUN | 0.138888 | 0.538548 | 0.461351 | 0.001169 | 0.001151 | 0.001158 |
| mp_similar.test | RUN | 0.131900 | 0.526982 | 0.457779 | 0.001019 | 0.001216 | 0.001045 |
| mp_map_find.test | RUN | 0.156419 | 0.982770 | 0.620508 | 0.001133 | 0.001352 | 0.001136 |
| mp_map_find_2.test | RUN | 0.147286 | 0.371274 | 0.516790 | 0.001278 | 0.001238 | 0.000992 |
| mp_map_find_3.test | RUN | 0.145482 | 0.366155 | 0.515825 | 0.001191 | 0.001148 | 0.001090 |
| mp_map_find_4.test | RUN | 0.136248 | 0.344703 | 0.470544 | 0.001146 | 0.001311 | 0.000986 |
| mp_map_contains.test | RUN | 0.142096 | 0.536087 | 0.477133 | 0.001191 | 0.001214 | 0.001089 |
| mp_map_insert.test | RUN | 0.185566 | 1.879163 | 0.863880 | 0.001164 | 0.001220 | 0.001074 |
| mp_map_replace.test | RUN | 0.278984 | 2.131432 | 1.011819 | 0.001037 | 0.001412 | 0.001003 |
| mp_map_erase.test | RUN | 0.187379 | 1.584521 | 0.848020 | 0.001118 | 0.001191 | 0.001098 |
| mp_map_update.test | RUN | 0.162567 | 1.020161 | 0.647691 | 0.001094 | 0.001245 | 0.001100 |
| mp_map_update_q.test | RUN | 0.156524 | 1.017083 | 0.630780 | 0.001256 | 0.001311 | 0.000871 |
| mp_map_keys.test | RUN | 0.157369 | 0.897694 | 0.620310 | 0.001190 | 0.001210 | 0.001032 |
| mp_is_map.test | RUN | 0.142025 | 0.551536 | 0.492589 | 0.001068 | 0.001156 | 0.001044 |
| mp_bind.test | RUN | 0.177768 | 1.656003 | 0.747313 | 0.001088 | 0.001330 | 0.001021 |
| mp_bind_q.test | RUN | 0.160640 | 1.013280 | 0.600549 | 0.001283 | 0.001321 | 0.000949 |
| mp_bind_front.test | RUN | 0.155585 | 1.134112 | 0.583461 | 0.001261 | 0.001276 | 0.001117 |
| mp_bind_back.test | RUN | 0.154016 | 1.129921 | 0.582986 | 0.001128 | 0.001145 | 0.001125 |
| mp_lambda.test | RUN | 0.407935 | 3.348610 | 1.588643 | 0.001139 | 0.000863 | 0.001199 |
| mpl.test | RUN | 0.332278 | 0.848205 | 1.257702 | 0.001181 | 0.001161 | 0.001153 |
| mpl_list.test | RUN | 0.169808 | 0.658519 | 0.577526 | 0.001314 | 0.001044 | 0.001174 |
| mpl_tuple.test | RUN | 0.174657 | 0.662082 | 0.568153 | 0.001055 | 0.001099 | 0.001080 |
| version.test | RUN | 0.089065 | 0.231985 | 0.293502 | 0.001173 | 0.001189 | 0.001062 |
| mp11_version.test | RUN | 0.102728 | 0.265838 | 0.331099 | 0.001041 | 0.001177 | 0.000979 |
| list_version.test | RUN | 0.091351 | 0.236125 | 0.295338 | 0.001038 | 0.001195 | 0.001060 |
| algorithm_version.test | RUN | 0.098892 | 0.251141 | 0.315097 | 0.001101 | 0.001247 | 0.001051 |
| integral_version.test | RUN | 0.090225 | 0.233560 | 0.286734 | 0.001215 | 0.001069 | 0.000987 |
| utility_version.test | RUN | 0.085826 | 0.234230 | 0.291784 | 0.001093 | 0.001145 | 0.001033 |
| function_version.test | RUN | 0.088094 | 0.236811 | 0.292170 | 0.001002 | 0.001387 | 0.001151 |
| map_version.test | RUN | 0.097580 | 0.250471 | 0.311651 | 0.001051 | 0.001165 | 0.001088 |
| set_version.test | RUN | 0.087826 | 0.240923 | 0.295150 | 0.001154 | 0.001188 | 0.001085 |
| bind_version.test | RUN | 0.095376 | 0.253387 | 0.315355 | 0.001153 | 0.001363 | 0.001048 |
| integer_sequence_version.test | RUN | 0.086364 | 0.231128 | 0.289962 | 0.001089 | 0.001119 | 0.000759 |
| tuple_version.test | RUN | 0.102239 | 0.251524 | 0.242701 | 0.000773 | 0.001114 | 0.001095 |
| mpl_version.test | RUN | 0.069013 | 0.174613 | 0.321970 | 0.000794 | 0.000896 | 0.000743 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.004× | 1.006×, 1.001× | 0.995× |
| clang | 1.089× | 1.090×, 1.088× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000727s | 0.000724s | 0.000739s | byte equality observed |
| bind_version.test | 10 | 0.000741s | 0.000717s | 0.000729s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000724s | 0.000746s | 0.000724s | byte equality observed |
| function_version.test | 10 | 0.000714s | 0.000735s | 0.000741s | byte equality observed |
| integer_sequence.test | 10 | 0.000743s | 0.000724s | 0.000744s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000738s | 0.000722s | 0.000732s | byte equality observed |
| integral.test | 10 | 0.000728s | 0.000743s | 0.000729s | byte equality observed |
| integral_version.test | 10 | 0.000732s | 0.000737s | 0.000733s | byte equality observed |
| list_version.test | 10 | 0.000717s | 0.000719s | 0.000742s | byte equality observed |
| map_version.test | 10 | 0.000718s | 0.000708s | 0.000738s | byte equality observed |
| mp11_version.test | 10 | 0.000729s | 0.000736s | 0.000736s | byte equality observed |
| mp_all.test | 10 | 0.000732s | 0.000732s | 0.000801s | byte equality observed |
| mp_all_2.test | 10 | 0.000741s | 0.000737s | 0.000816s | byte equality observed |
| mp_all_of.test | 10 | 0.000737s | 0.000714s | 0.000806s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000738s | 0.000701s | 0.000820s | byte equality observed |
| mp_and.test | 10 | 0.000733s | 0.000725s | 0.000836s | byte equality observed |
| mp_any.test | 10 | 0.000736s | 0.000725s | 0.000791s | byte equality observed |
| mp_any_2.test | 10 | 0.000731s | 0.000713s | 0.000809s | byte equality observed |
| mp_any_of.test | 10 | 0.000726s | 0.000714s | 0.000777s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000720s | 0.000707s | 0.000817s | byte equality observed |
| mp_append.test | 10 | 0.000721s | 0.000715s | 0.000819s | byte equality observed |
| mp_append_2.test | 10 | 0.000739s | 0.000712s | 0.000800s | byte equality observed |
| mp_append_3.test | 10 | 0.000347s | 0.000340s | 0.000796s | byte equality observed |
| mp_append_sf.test | 10 | 0.000734s | 0.000718s | 0.000781s | byte equality observed |
| mp_apply_q.test | 10 | 0.000716s | 0.000741s | 0.000813s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000707s | 0.000728s | 0.000780s | byte equality observed |
| mp_assign.test | 10 | 0.000723s | 0.000744s | 0.000791s | byte equality observed |
| mp_assign_2.test | 10 | 0.000347s | 0.000349s | 0.000785s | byte equality observed |
| mp_at.test | 10 | 0.000743s | 0.000732s | 0.000782s | byte equality observed |
| mp_at_2.test | 10 | 0.000369s | 0.000347s | 0.000766s | byte equality observed |
| mp_at_sf.test | 10 | 0.000803s | 0.000741s | 0.000802s | byte equality observed |
| mp_back.test | 10 | 0.000788s | 0.000749s | 0.000786s | byte equality observed |
| mp_back_2.test | 10 | 0.000368s | 0.000355s | 0.000772s | byte equality observed |
| mp_bind.test | 10 | 0.000805s | 0.000793s | 0.000779s | byte equality observed |
| mp_bind_back.test | 10 | 0.000793s | 0.000792s | 0.000781s | byte equality observed |
| mp_bind_front.test | 10 | 0.000797s | 0.000805s | 0.000781s | byte equality observed |
| mp_bind_q.test | 10 | 0.000811s | 0.000817s | 0.000801s | byte equality observed |
| mp_clear.test | 10 | 0.000796s | 0.000813s | 0.000827s | byte equality observed |
| mp_clear_2.test | 10 | 0.000377s | 0.000368s | 0.000788s | byte equality observed |
| mp_compose.test | 10 | 0.000789s | 0.000804s | 0.000805s | byte equality observed |
| mp_cond.test | 10 | 0.000793s | 0.000802s | 0.000799s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000774s | 0.000815s | 0.000775s | byte equality observed |
| mp_contains.test | 10 | 0.000808s | 0.000807s | 0.000778s | byte equality observed |
| mp_copy_if.test | 10 | 0.000809s | 0.000842s | 0.000825s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000806s | 0.000803s | 0.000780s | byte equality observed |
| mp_count.test | 10 | 0.000808s | 0.000813s | 0.000785s | byte equality observed |
| mp_count_if.test | 10 | 0.000793s | 0.000818s | 0.000777s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000788s | 0.000796s | 0.000785s | byte equality observed |
| mp_defer.test | 10 | 0.000796s | 0.000802s | 0.000810s | byte equality observed |
| mp_drop.test | 10 | 0.000781s | 0.000814s | 0.000801s | byte equality observed |
| mp_drop_2.test | 10 | 0.000369s | 0.000371s | 0.000783s | byte equality observed |
| mp_empty.test | 10 | 0.000787s | 0.000800s | 0.000800s | byte equality observed |
| mp_empty_2.test | 10 | 0.000364s | 0.000356s | 0.000796s | byte equality observed |
| mp_erase.test | 10 | 0.000807s | 0.000813s | 0.000791s | byte equality observed |
| mp_erase_2.test | 10 | 0.000360s | 0.000365s | 0.000776s | byte equality observed |
| mp_eval_if.test | 10 | 0.000776s | 0.000799s | 0.000773s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000805s | 0.000802s | 0.000796s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000807s | 0.000788s | 0.000791s | byte equality observed |
| mp_eval_or.test | 10 | 0.000796s | 0.000827s | 0.000794s | byte equality observed |
| mp_fill.test | 10 | 0.000799s | 0.000799s | 0.000779s | byte equality observed |
| mp_fill_2.test | 10 | 0.000372s | 0.000370s | 0.000802s | byte equality observed |
| mp_filter.test | 10 | 0.000794s | 0.000786s | 0.000787s | byte equality observed |
| mp_find.test | 10 | 0.000795s | 0.000800s | 0.000802s | byte equality observed |
| mp_find_if.test | 10 | 0.000792s | 0.000810s | 0.000804s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000803s | 0.000797s | 0.000779s | byte equality observed |
| mp_flatten.test | 10 | 0.000800s | 0.000774s | 0.000798s | byte equality observed |
| mp_fold.test | 10 | 0.000790s | 0.000793s | 0.000797s | byte equality observed |
| mp_fold_q.test | 10 | 0.000780s | 0.000813s | 0.000784s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000778s | 0.000818s | 0.000804s | byte equality observed |
| mp_for_each.test | 10 | 0.000785s | 0.000780s | 0.000836s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000822s | 0.000804s | 0.000817s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000814s | 0.000805s | 0.000786s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000779s | 0.000780s | 0.000799s | byte equality observed |
| mp_front.test | 10 | 0.000786s | 0.000801s | 0.000801s | byte equality observed |
| mp_front_2.test | 10 | 0.000367s | 0.000369s | 0.000774s | byte equality observed |
| mp_identity.test | 10 | 0.000807s | 0.000778s | 0.000773s | byte equality observed |
| mp_if.test | 10 | 0.000808s | 0.000780s | 0.000786s | byte equality observed |
| mp_if_sf.test | 10 | 0.000788s | 0.000805s | 0.000768s | byte equality observed |
| mp_inherit.test | 10 | 0.000799s | 0.000841s | 0.000783s | byte equality observed |
| mp_insert.test | 10 | 0.000823s | 0.000807s | 0.000787s | byte equality observed |
| mp_insert_2.test | 10 | 0.000364s | 0.000367s | 0.000768s | byte equality observed |
| mp_intersperse.test | 10 | 0.000784s | 0.000817s | 0.000797s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000796s | 0.000791s | 0.000785s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000802s | 0.000813s | 0.000777s | byte equality observed |
| mp_iota.test | 10 | 0.000803s | 0.000799s | 0.000803s | byte equality observed |
| mp_iota_2.test | 10 | 0.000819s | 0.000802s | 0.000815s | byte equality observed |
| mp_is_list.test | 10 | 0.000823s | 0.000802s | 0.000812s | byte equality observed |
| mp_is_map.test | 10 | 0.000786s | 0.000808s | 0.000781s | byte equality observed |
| mp_is_set.test | 10 | 0.000797s | 0.000778s | 0.000802s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000830s | 0.000777s | 0.000788s | byte equality observed |
| mp_iterate.test | 10 | 0.000820s | 0.000794s | 0.000797s | byte equality observed |
| mp_join.test | 10 | 0.000805s | 0.000795s | 0.000811s | byte equality observed |
| mp_lambda.test | 10 | 0.000826s | 0.000784s | 0.000801s | byte equality observed |
| mp_less.test | 10 | 0.000798s | 0.000810s | 0.000779s | byte equality observed |
| mp_list_c.test | 10 | 0.000815s | 0.000820s | 0.000780s | byte equality observed |
| mp_list_v.test | 10 | 0.000367s | 0.000364s | 0.000792s | byte equality observed |
| mp_map_contains.test | 10 | 0.000792s | 0.000796s | 0.000785s | byte equality observed |
| mp_map_erase.test | 10 | 0.000796s | 0.000803s | 0.000788s | byte equality observed |
| mp_map_find.test | 10 | 0.000806s | 0.000789s | 0.000782s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000809s | 0.000792s | 0.000801s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000798s | 0.000777s | 0.000831s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000789s | 0.000789s | 0.000818s | byte equality observed |
| mp_map_insert.test | 10 | 0.000807s | 0.000798s | 0.000813s | byte equality observed |
| mp_map_keys.test | 10 | 0.000814s | 0.000800s | 0.000815s | byte equality observed |
| mp_map_replace.test | 10 | 0.000813s | 0.000824s | 0.000815s | byte equality observed |
| mp_map_update.test | 10 | 0.000790s | 0.000811s | 0.000808s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000787s | 0.000822s | 0.000813s | byte equality observed |
| mp_max.test | 10 | 0.000804s | 0.000789s | 0.000772s | byte equality observed |
| mp_max_element.test | 10 | 0.000777s | 0.000803s | 0.000777s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000371s | 0.000365s | 0.000760s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000798s | 0.000780s | 0.000780s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000364s | 0.000367s | 0.000770s | byte equality observed |
| mp_min.test | 10 | 0.000785s | 0.000801s | 0.000770s | byte equality observed |
| mp_min_element.test | 10 | 0.000814s | 0.000810s | 0.000792s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000366s | 0.000364s | 0.000760s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000783s | 0.000798s | 0.000776s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000366s | 0.000363s | 0.000763s | byte equality observed |
| mp_none_of.test | 10 | 0.000790s | 0.000821s | 0.000770s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000783s | 0.000818s | 0.000795s | byte equality observed |
| mp_not_fn.test | 10 | 0.000808s | 0.000821s | 0.000780s | byte equality observed |
| mp_nth_element.test | 10 | 0.000801s | 0.000780s | 0.000790s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000811s | 0.000798s | 0.000791s | byte equality observed |
| mp_or.test | 10 | 0.000818s | 0.000821s | 0.000796s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000800s | 0.000830s | 0.000802s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000814s | 0.000795s | 0.000786s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000792s | 0.000798s | 0.000796s | byte equality observed |
| mp_partition.test | 10 | 0.000807s | 0.000792s | 0.000780s | byte equality observed |
| mp_partition_q.test | 10 | 0.000797s | 0.000803s | 0.000825s | byte equality observed |
| mp_plus.test | 10 | 0.000823s | 0.000817s | 0.000835s | byte equality observed |
| mp_pop_back.test | 10 | 0.000803s | 0.000817s | 0.000807s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000373s | 0.000362s | 0.000816s | byte equality observed |
| mp_pop_front.test | 10 | 0.000785s | 0.000794s | 0.000797s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000369s | 0.000367s | 0.000775s | byte equality observed |
| mp_power_set.test | 10 | 0.000785s | 0.000808s | 0.000789s | byte equality observed |
| mp_product.test | 10 | 0.000786s | 0.000819s | 0.000778s | byte equality observed |
| mp_push_back.test | 10 | 0.000790s | 0.000815s | 0.000801s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000360s | 0.000361s | 0.000773s | byte equality observed |
| mp_push_front.test | 10 | 0.000796s | 0.000781s | 0.000806s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000363s | 0.000372s | 0.000744s | byte equality observed |
| mp_quote.test | 10 | 0.000807s | 0.000820s | 0.000798s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000774s | 0.000781s | 0.000794s | byte equality observed |
| mp_remove.test | 10 | 0.000788s | 0.000779s | 0.000776s | byte equality observed |
| mp_remove_if.test | 10 | 0.000772s | 0.000789s | 0.000786s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000788s | 0.000799s | 0.000788s | byte equality observed |
| mp_rename.test | 10 | 0.000804s | 0.000819s | 0.000803s | byte equality observed |
| mp_rename_2.test | 10 | 0.000367s | 0.000360s | 0.000766s | byte equality observed |
| mp_rename_v.test | 10 | 0.000366s | 0.000366s | 0.000742s | byte equality observed |
| mp_repeat.test | 10 | 0.000790s | 0.000803s | 0.000792s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000363s | 0.000367s | 0.000765s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000795s | 0.000810s | 0.000788s | byte equality observed |
| mp_replace.test | 10 | 0.000796s | 0.000811s | 0.000793s | byte equality observed |
| mp_replace_at.test | 10 | 0.000805s | 0.000808s | 0.000796s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000788s | 0.000850s | 0.000797s | byte equality observed |
| mp_replace_front.test | 10 | 0.000791s | 0.000787s | 0.000790s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000363s | 0.000370s | 0.000784s | byte equality observed |
| mp_replace_if.test | 10 | 0.000791s | 0.000818s | 0.000780s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000787s | 0.000808s | 0.000789s | byte equality observed |
| mp_replace_second.test | 10 | 0.000775s | 0.000804s | 0.000772s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000370s | 0.000368s | 0.000775s | byte equality observed |
| mp_replace_third.test | 10 | 0.000786s | 0.000795s | 0.000782s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000375s | 0.000363s | 0.000770s | byte equality observed |
| mp_reverse.test | 10 | 0.000804s | 0.000795s | 0.000771s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000795s | 0.000796s | 0.000810s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000792s | 0.000825s | 0.000800s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000809s | 0.000798s | 0.000799s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000785s | 0.000811s | 0.000793s | byte equality observed |
| mp_same.test | 10 | 0.000807s | 0.000813s | 0.000772s | byte equality observed |
| mp_second.test | 10 | 0.000797s | 0.000793s | 0.000782s | byte equality observed |
| mp_second_2.test | 10 | 0.000369s | 0.000360s | 0.000757s | byte equality observed |
| mp_set_contains.test | 10 | 0.000789s | 0.000804s | 0.000807s | byte equality observed |
| mp_set_difference.test | 10 | 0.000796s | 0.000812s | 0.000796s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000795s | 0.000762s | 0.000790s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000806s | 0.000777s | 0.000813s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000823s | 0.000805s | 0.000783s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000796s | 0.000807s | 0.000787s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000815s | 0.000821s | 0.000773s | byte equality observed |
| mp_set_union.test | 10 | 0.000819s | 0.000840s | 0.000792s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000796s | 0.000831s | 0.000793s | byte equality observed |
| mp_similar.test | 10 | 0.000793s | 0.000804s | 0.000778s | byte equality observed |
| mp_size.test | 10 | 0.000775s | 0.000814s | 0.000790s | byte equality observed |
| mp_size_2.test | 10 | 0.000366s | 0.000360s | 0.000746s | byte equality observed |
| mp_slice.test | 10 | 0.000816s | 0.000801s | 0.000802s | byte equality observed |
| mp_slice_2.test | 10 | 0.000371s | 0.000367s | 0.000789s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000814s | 0.000803s | 0.000765s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000809s | 0.000802s | 0.000826s | byte equality observed |
| mp_sort.test | 10 | 0.000823s | 0.000806s | 0.000818s | byte equality observed |
| mp_sort_q.test | 10 | 0.000828s | 0.000768s | 0.000776s | byte equality observed |
| mp_split.test | 10 | 0.000825s | 0.000794s | 0.000810s | byte equality observed |
| mp_starts_with.test | 10 | 0.000791s | 0.000823s | 0.000813s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000809s | 0.000817s | 0.000803s | byte equality observed |
| mp_take.test | 10 | 0.000808s | 0.000814s | 0.000785s | byte equality observed |
| mp_take_2.test | 10 | 0.000368s | 0.000355s | 0.000783s | byte equality observed |
| mp_third.test | 10 | 0.000794s | 0.000796s | 0.000777s | byte equality observed |
| mp_third_2.test | 10 | 0.000370s | 0.000375s | 0.000787s | byte equality observed |
| mp_transform.test | 10 | 0.000796s | 0.000827s | 0.000773s | byte equality observed |
| mp_transform_2.test | 10 | 0.000770s | 0.000793s | 0.000790s | byte equality observed |
| mp_transform_front.test | 10 | 0.000783s | 0.000804s | 0.000772s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000371s | 0.000368s | 0.000771s | byte equality observed |
| mp_transform_if.test | 10 | 0.000789s | 0.000792s | 0.000770s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000778s | 0.000816s | 0.000781s | byte equality observed |
| mp_transform_q.test | 10 | 0.000824s | 0.000815s | 0.000791s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000815s | 0.000793s | 0.000784s | byte equality observed |
| mp_transform_second.test | 10 | 0.000792s | 0.000804s | 0.000780s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000370s | 0.000369s | 0.000775s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000777s | 0.000807s | 0.000793s | byte equality observed |
| mp_transform_third.test | 10 | 0.000804s | 0.000801s | 0.000775s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000368s | 0.000360s | 0.000768s | byte equality observed |
| mp_unique.test | 10 | 0.000780s | 0.000790s | 0.000779s | byte equality observed |
| mp_unique_if.test | 10 | 0.000824s | 0.000793s | 0.000789s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000810s | 0.000795s | 0.000797s | byte equality observed |
| mp_valid.test | 10 | 0.000787s | 0.000824s | 0.000793s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000796s | 0.000797s | 0.000798s | byte equality observed |
| mp_value.test | 10 | 0.000365s | 0.000369s | 0.000752s | byte equality observed |
| mp_with_index.test | 10 | 0.001113s | 0.001059s | 0.001034s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000363s | 0.000376s | 0.000760s | byte equality observed |
| mpl.test | 10 | 0.000804s | 0.000802s | 0.000795s | byte equality observed |
| mpl_list.test | 10 | 0.000793s | 0.000810s | 0.000791s | byte equality observed |
| mpl_tuple.test | 10 | 0.000808s | 0.000806s | 0.000792s | byte equality observed |
| mpl_version.test | 10 | 0.000793s | 0.000785s | 0.000820s | byte equality observed |
| set_version.test | 10 | 0.000797s | 0.000783s | 0.000803s | byte equality observed |
| tuple_apply.test | 10 | 0.000823s | 0.000824s | 0.000784s | byte equality observed |
| tuple_for_each.test | 10 | 0.000838s | 0.000789s | 0.000805s | byte equality observed |
| tuple_transform.test | 10 | 0.000818s | 0.000776s | 0.000805s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000807s | 0.000782s | 0.000799s | byte equality observed |
| tuple_version.test | 10 | 0.000778s | 0.000780s | 0.000768s | byte equality observed |
| utility_version.test | 10 | 0.000790s | 0.000803s | 0.000790s | byte equality observed |
| version.test | 10 | 0.000784s | 0.000766s | 0.000786s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
