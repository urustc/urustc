# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.030185 | 0.058669 | 0.085951 | — | — | — |
| complex_h.test | COMPILE | 0.120587 | 0.249598 | 0.348121 | — | — | — |
| mp_size.test | RUN | 0.133043 | 0.840705 | 0.461009 | 0.001408 | 0.001220 | 0.001122 |
| mp_size_2.test | RUN | 0.012633 | 0.028917 | 0.042349 | 0.000527 | 0.000511 | 0.001006 |
| mp_empty.test | RUN | 0.138301 | 0.507247 | 0.442026 | 0.001107 | 0.001238 | 0.000946 |
| mp_empty_2.test | RUN | 0.013202 | 0.029458 | 0.040381 | 0.000521 | 0.000511 | 0.001012 |
| mp_assign.test | RUN | 0.155140 | 1.117821 | 0.612801 | 0.001024 | 0.001211 | 0.000951 |
| mp_assign_2.test | RUN | 0.010732 | 0.029625 | 0.039208 | 0.000484 | 0.000531 | 0.000981 |
| mp_clear.test | RUN | 0.138873 | 0.474028 | 0.448424 | 0.001232 | 0.001208 | 0.000920 |
| mp_clear_2.test | RUN | 0.010370 | 0.027999 | 0.040167 | 0.000468 | 0.000450 | 0.000981 |
| mp_front.test | RUN | 0.144605 | 0.754522 | 0.493467 | 0.001118 | 0.001360 | 0.001038 |
| mp_front_2.test | RUN | 0.011871 | 0.028183 | 0.039908 | 0.000444 | 0.000528 | 0.001064 |
| mp_pop_front.test | RUN | 0.147179 | 0.788746 | 0.508182 | 0.001203 | 0.001110 | 0.001026 |
| mp_pop_front_2.test | RUN | 0.012465 | 0.029804 | 0.037945 | 0.000510 | 0.000485 | 0.001102 |
| mp_second.test | RUN | 0.136484 | 0.493813 | 0.463680 | 0.001176 | 0.001341 | 0.000959 |
| mp_second_2.test | RUN | 0.013134 | 0.029221 | 0.042525 | 0.000450 | 0.000459 | 0.001013 |
| mp_third.test | RUN | 0.127513 | 0.461059 | 0.446901 | 0.001247 | 0.001240 | 0.001011 |
| mp_third_2.test | RUN | 0.012041 | 0.029787 | 0.039830 | 0.000507 | 0.000495 | 0.001025 |
| mp_push_front.test | RUN | 0.183726 | 1.693883 | 0.812941 | 0.001208 | 0.001221 | 0.001012 |
| mp_push_front_2.test | RUN | 0.012370 | 0.028078 | 0.038856 | 0.000453 | 0.000510 | 0.000964 |
| mp_push_back.test | RUN | 0.184094 | 1.706216 | 0.828267 | 0.001270 | 0.001103 | 0.000945 |
| mp_push_back_2.test | RUN | 0.012283 | 0.030076 | 0.039590 | 0.000497 | 0.000467 | 0.001002 |
| mp_rename.test | RUN | 0.168459 | 1.542442 | 0.711977 | 0.001066 | 0.001332 | 0.000969 |
| mp_rename_2.test | RUN | 0.011948 | 0.030032 | 0.041552 | 0.000544 | 0.000517 | 0.000963 |
| mp_append.test | RUN | 0.176116 | 1.757785 | 0.776290 | 0.001126 | 0.001217 | 0.001127 |
| mp_append_2.test | RUN | 0.398922 | 3.987055 | 1.064894 | 0.001236 | 0.001161 | 0.001083 |
| mp_append_3.test | RUN | 0.011887 | 0.028887 | 0.040281 | 0.000505 | 0.000464 | 0.000951 |
| mp_append_sf.test | RUN | 0.135703 | 0.427389 | 0.413905 | 0.001208 | 0.001259 | 0.001030 |
| mp_replace_front.test | RUN | 0.158965 | 1.263285 | 0.621004 | 0.001364 | 0.001147 | 0.001031 |
| mp_replace_front_2.test | RUN | 0.012046 | 0.030169 | 0.040531 | 0.000519 | 0.000513 | 0.000996 |
| mp_replace_second.test | RUN | 0.159131 | 0.800489 | 0.584254 | 0.001253 | 0.001181 | 0.001075 |
| mp_replace_second_2.test | RUN | 0.011642 | 0.030176 | 0.040538 | 0.000471 | 0.000669 | 0.001058 |
| mp_replace_third.test | RUN | 0.148895 | 0.658277 | 0.531726 | 0.001282 | 0.001206 | 0.001120 |
| mp_replace_third_2.test | RUN | 0.012366 | 0.029454 | 0.041004 | 0.000476 | 0.000495 | 0.000997 |
| mp_apply_q.test | RUN | 0.160267 | 1.551883 | 0.711800 | 0.001315 | 0.001125 | 0.001086 |
| mp_apply_q_sf.test | RUN | 0.136285 | 0.435878 | 0.418448 | 0.001242 | 0.001198 | 0.001061 |
| mp_is_list.test | RUN | 0.137813 | 0.514450 | 0.444290 | 0.001214 | 0.001160 | 0.001004 |
| mp_list_c.test | RUN | 0.150544 | 0.630448 | 0.490383 | 0.001387 | 0.001162 | 0.000978 |
| mp_transform_front.test | RUN | 0.163699 | 1.255388 | 0.621956 | 0.001321 | 0.001119 | 0.001136 |
| mp_transform_front_2.test | RUN | 0.011202 | 0.027140 | 0.042819 | 0.000452 | 0.000493 | 0.001023 |
| mp_transform_second.test | RUN | 0.147733 | 1.079047 | 0.575851 | 0.001109 | 0.001100 | 0.001087 |
| mp_transform_second_2.test | RUN | 0.011957 | 0.029277 | 0.040237 | 0.000447 | 0.000521 | 0.000952 |
| mp_transform_third.test | RUN | 0.146745 | 0.820185 | 0.492979 | 0.001113 | 0.001234 | 0.001031 |
| mp_transform_third_2.test | RUN | 0.012389 | 0.029375 | 0.043213 | 0.000489 | 0.000461 | 0.001073 |
| mp_list_v.test | RUN | 0.011569 | 0.028934 | 0.043454 | 0.000455 | 0.000490 | 0.001091 |
| mp_rename_v.test | RUN | 0.012258 | 0.028677 | 0.041021 | 0.000464 | 0.000459 | 0.001009 |
| mp_is_value_list.test | RUN | 0.127153 | 0.316416 | 0.411157 | 0.001136 | 0.001264 | 0.001148 |
| mp_transform.test | RUN | 0.311485 | 2.668127 | 1.331182 | 0.001120 | 0.001235 | 0.001109 |
| mp_transform_2.test | RUN | 0.123625 | 0.285194 | 0.382558 | 0.001091 | 0.001153 | 0.001087 |
| mp_transform_q.test | RUN | 0.310025 | 2.551475 | 1.291611 | 0.001138 | 0.001280 | 0.001100 |
| mp_transform_q_2.test | RUN | 0.324655 | 0.799876 | 1.637224 | 0.001095 | 0.001094 | 0.000978 |
| mp_transform_sf.test | RUN | 0.139117 | 0.441391 | 0.449976 | 0.001194 | 0.001199 | 0.001231 |
| mp_transform_if.test | RUN | 0.170922 | 1.259287 | 0.684973 | 0.001126 | 0.001121 | 0.001142 |
| mp_transform_if_q.test | RUN | 0.170471 | 1.258210 | 0.685929 | 0.001345 | 0.001140 | 0.001016 |
| mp_filter.test | RUN | 0.148549 | 0.731765 | 0.511714 | 0.001288 | 0.001325 | 0.001115 |
| mp_fill.test | RUN | 0.138950 | 0.553310 | 0.482692 | 0.001085 | 0.001294 | 0.001055 |
| mp_fill_2.test | RUN | 0.021760 | 0.045019 | 0.069229 | 0.000476 | 0.000517 | 0.000957 |
| mp_count.test | RUN | 0.282981 | 1.355505 | 0.755804 | 0.001207 | 0.001154 | 0.001085 |
| mp_count_if.test | RUN | 0.299231 | 1.371450 | 0.824212 | 0.001135 | 0.001294 | 0.001034 |
| mp_count_if_q.test | RUN | 0.148550 | 0.898010 | 0.497405 | 0.001368 | 0.001073 | 0.001079 |
| mp_contains.test | RUN | 0.139505 | 0.533603 | 0.465339 | 0.001252 | 0.001156 | 0.001074 |
| mp_starts_with.test | RUN | 0.141681 | 0.525889 | 0.457776 | 0.001189 | 0.001152 | 0.001005 |
| mp_starts_with_sf.test | RUN | 0.138232 | 0.452036 | 0.448548 | 0.001056 | 0.001251 | 0.001071 |
| mp_repeat.test | RUN | 0.209302 | 2.252893 | 0.894037 | 0.001287 | 0.001304 | 0.001022 |
| mp_repeat_2.test | RUN | 0.021564 | 0.047186 | 0.067166 | 0.000475 | 0.000472 | 0.001073 |
| mp_repeat_3.test | RUN | 0.178758 | 0.277728 | 0.423263 | 0.001376 | 0.001181 | 0.001103 |
| mp_product.test | RUN | 0.162895 | 1.354181 | 0.627309 | 0.001146 | 0.001194 | 0.001080 |
| mp_drop.test | RUN | 0.179800 | 1.719138 | 0.742258 | 0.001084 | 0.001456 | 0.001045 |
| mp_drop_2.test | RUN | 0.020286 | 0.045412 | 0.066660 | 0.000472 | 0.000502 | 0.000962 |
| mp_iota.test | RUN | 0.167510 | 1.428874 | 0.647639 | 0.001260 | 0.001104 | 0.001029 |
| mp_iota_2.test | RUN | 0.183922 | 1.729046 | 0.739184 | 0.001031 | 0.001267 | 0.000925 |
| mp_at.test | RUN | 0.149831 | 0.745649 | 0.519740 | 0.001224 | 0.001127 | 0.000934 |
| mp_at_2.test | RUN | 0.021763 | 0.045788 | 0.071631 | 0.000472 | 0.000465 | 0.001061 |
| mp_at_sf.test | RUN | 0.135168 | 0.453852 | 0.443283 | 0.001183 | 0.001301 | 0.001037 |
| mp_take.test | RUN | 0.241458 | 2.231851 | 0.898917 | 0.001222 | 0.001258 | 0.001120 |
| mp_take_2.test | RUN | 0.021219 | 0.046268 | 0.065741 | 0.000472 | 0.000405 | 0.000956 |
| mp_slice.test | RUN | 0.281006 | 2.264645 | 1.132954 | 0.001275 | 0.001190 | 0.000970 |
| mp_slice_2.test | RUN | 0.021207 | 0.043426 | 0.069379 | 0.000530 | 0.000512 | 0.001019 |
| mp_replace.test | RUN | 0.171302 | 1.142187 | 0.720270 | 0.001266 | 0.001145 | 0.001051 |
| mp_replace_if.test | RUN | 0.168204 | 1.006725 | 0.655173 | 0.001168 | 0.001144 | 0.000966 |
| mp_replace_if_q.test | RUN | 0.165823 | 1.003242 | 0.667009 | 0.001149 | 0.001202 | 0.001069 |
| mp_copy_if.test | RUN | 0.171022 | 1.425256 | 0.629243 | 0.001233 | 0.001221 | 0.001178 |
| mp_copy_if_q.test | RUN | 0.171749 | 1.418666 | 0.623474 | 0.001164 | 0.001115 | 0.001048 |
| mp_remove.test | RUN | 0.168518 | 0.954268 | 0.644256 | 0.001119 | 0.001287 | 0.001073 |
| mp_remove_if.test | RUN | 0.174693 | 1.499309 | 0.664551 | 0.001215 | 0.001200 | 0.001206 |
| mp_remove_if_q.test | RUN | 0.177849 | 1.505801 | 0.664414 | 0.001204 | 0.001236 | 0.001083 |
| mp_partition.test | RUN | 0.176204 | 1.405706 | 0.720739 | 0.001276 | 0.000893 | 0.001110 |
| mp_partition_q.test | RUN | 0.175901 | 1.416879 | 0.723813 | 0.001173 | 0.001182 | 0.001032 |
| mp_sort.test | RUN | 0.161849 | 1.012703 | 0.616067 | 0.001039 | 0.001126 | 0.001082 |
| mp_sort_q.test | RUN | 0.165661 | 1.003627 | 0.625975 | 0.001078 | 0.001303 | 0.001007 |
| mp_find.test | RUN | 0.158941 | 1.083360 | 0.533624 | 0.001091 | 0.001201 | 0.001022 |
| mp_find_if.test | RUN | 0.159410 | 0.990527 | 0.518315 | 0.001374 | 0.001184 | 0.001000 |
| mp_find_if_q.test | RUN | 0.168932 | 1.111870 | 0.626725 | 0.001208 | 0.001171 | 0.001059 |
| mp_reverse.test | RUN | 0.323688 | 2.981400 | 1.258837 | 0.001282 | 0.001217 | 0.001113 |
| mp_fold.test | RUN | 0.600676 | 2.316979 | 3.195673 | 0.001201 | 0.001189 | 0.001112 |
| mp_fold_q.test | RUN | 0.157220 | 0.998060 | 0.594305 | 0.001176 | 0.001276 | 0.001133 |
| mp_fold_q_sf.test | RUN | 0.140943 | 0.459892 | 0.449663 | 0.001076 | 0.001160 | 0.001076 |
| mp_reverse_fold.test | RUN | 0.284799 | 2.225263 | 0.894307 | 0.001151 | 0.001166 | 0.001140 |
| mp_reverse_fold_q.test | RUN | 0.164979 | 1.212755 | 0.644708 | 0.001197 | 0.001144 | 0.001008 |
| mp_unique.test | RUN | 0.161713 | 1.086559 | 0.622235 | 0.001099 | 0.001207 | 0.001086 |
| mp_unique_if.test | RUN | 0.290462 | 2.326823 | 0.988916 | 0.001120 | 0.001167 | 0.001039 |
| mp_unique_if_q.test | RUN | 0.261995 | 2.294018 | 0.813859 | 0.001293 | 0.001321 | 0.001071 |
| mp_all_of.test | RUN | 0.418051 | 1.215655 | 1.038048 | 0.001196 | 0.001198 | 0.001063 |
| mp_all_of_q.test | RUN | 0.141397 | 0.519740 | 0.453089 | 0.001343 | 0.001258 | 0.001086 |
| mp_any_of.test | RUN | 0.414987 | 1.275692 | 1.023540 | 0.001200 | 0.001180 | 0.001031 |
| mp_any_of_q.test | RUN | 0.141965 | 0.513755 | 0.432134 | 0.001160 | 0.001274 | 0.001111 |
| mp_none_of.test | RUN | 0.418185 | 1.273398 | 1.037208 | 0.001313 | 0.001259 | 0.001191 |
| mp_none_of_q.test | RUN | 0.137917 | 0.522902 | 0.444875 | 0.001106 | 0.001371 | 0.001124 |
| mp_replace_at.test | RUN | 0.173064 | 1.072304 | 0.716179 | 0.001129 | 0.001290 | 0.001067 |
| mp_replace_at_c.test | RUN | 0.175693 | 1.093851 | 0.708052 | 0.001382 | 0.001277 | 0.001113 |
| mp_for_each.test | RUN | 0.162947 | 0.707070 | 0.700961 | 0.001177 | 0.001212 | 0.001059 |
| mp_insert.test | RUN | 0.269652 | 2.263388 | 1.047529 | 0.001135 | 0.001249 | 0.001195 |
| mp_insert_2.test | RUN | 0.021523 | 0.045547 | 0.065616 | 0.000513 | 0.000475 | 0.001059 |
| mp_erase.test | RUN | 0.297087 | 2.405398 | 1.202114 | 0.001301 | 0.001321 | 0.001034 |
| mp_erase_2.test | RUN | 0.021672 | 0.045289 | 0.068307 | 0.000515 | 0.000503 | 0.001038 |
| mp_with_index.test | RUN | 0.383001 | 4.812594 | 2.592053 | 0.001622 | 0.001683 | 0.001325 |
| mp_with_index_cx.test | RUN | 0.002515 | 0.014537 | 0.021304 | 0.000487 | 0.000475 | 0.001062 |
| mp_from_sequence.test | RUN | 0.171712 | 1.267464 | 0.692414 | 0.001210 | 0.001411 | 0.001068 |
| mp_from_sequence_2.test | RUN | 0.182500 | 1.495798 | 0.744053 | 0.001151 | 0.001251 | 0.001067 |
| mp_from_sequence_3.test | RUN | 0.149855 | 0.653592 | 0.524189 | 0.001189 | 0.001422 | 0.001034 |
| mp_min_element.test | RUN | 0.148287 | 0.580062 | 0.470888 | 0.001176 | 0.001183 | 0.001057 |
| mp_min_element_2.test | RUN | 0.021014 | 0.046769 | 0.070740 | 0.000435 | 0.000504 | 0.001017 |
| mp_min_element_q.test | RUN | 0.147449 | 0.588823 | 0.469041 | 0.001225 | 0.001168 | 0.001158 |
| mp_min_element_q_2.test | RUN | 0.021296 | 0.045776 | 0.069289 | 0.000523 | 0.000523 | 0.000998 |
| mp_max_element.test | RUN | 0.143325 | 0.577726 | 0.472892 | 0.001105 | 0.001314 | 0.001045 |
| mp_max_element_2.test | RUN | 0.021751 | 0.045882 | 0.069103 | 0.000467 | 0.000423 | 0.001086 |
| mp_max_element_q.test | RUN | 0.145233 | 0.592174 | 0.476193 | 0.001293 | 0.001325 | 0.001108 |
| mp_max_element_q_2.test | RUN | 0.020917 | 0.044685 | 0.065539 | 0.000465 | 0.000533 | 0.000983 |
| mp_nth_element.test | RUN | 0.153114 | 0.840585 | 0.595436 | 0.001148 | 0.001225 | 0.000930 |
| mp_nth_element_q.test | RUN | 0.159921 | 0.825787 | 0.594591 | 0.001169 | 0.001250 | 0.001054 |
| mp_back.test | RUN | 0.159210 | 0.686032 | 0.543510 | 0.001149 | 0.001213 | 0.001137 |
| mp_back_2.test | RUN | 0.020767 | 0.046927 | 0.068867 | 0.000488 | 0.000484 | 0.000977 |
| mp_pop_back.test | RUN | 0.456295 | 4.604705 | 1.215816 | 0.001136 | 0.001266 | 0.001121 |
| mp_pop_back_2.test | RUN | 0.021523 | 0.047483 | 0.065914 | 0.000515 | 0.000473 | 0.001075 |
| mp_flatten.test | RUN | 0.186525 | 1.632385 | 0.799837 | 0.001236 | 0.001344 | 0.001058 |
| mp_rotate_left.test | RUN | 0.186712 | 1.754573 | 0.783380 | 0.001263 | 0.001251 | 0.001200 |
| mp_rotate_right.test | RUN | 0.186050 | 1.755759 | 0.795871 | 0.001280 | 0.001224 | 0.001080 |
| mp_power_set.test | RUN | 0.182627 | 1.677806 | 0.802834 | 0.001282 | 0.001303 | 0.001140 |
| mp_partial_sum.test | RUN | 0.250711 | 2.265617 | 0.905824 | 0.001262 | 0.001258 | 0.001021 |
| mp_iterate.test | RUN | 0.162321 | 0.664373 | 0.616386 | 0.001328 | 0.001243 | 0.001033 |
| mp_pairwise_fold.test | RUN | 0.183812 | 1.555450 | 0.814345 | 0.001231 | 0.001201 | 0.001086 |
| mp_pairwise_fold_q.test | RUN | 0.143870 | 0.440429 | 0.448789 | 0.001171 | 0.001348 | 0.001112 |
| mp_sliding_fold.test | RUN | 0.368436 | 2.966957 | 1.508802 | 0.001258 | 0.001043 | 0.001144 |
| mp_sliding_fold_q.test | RUN | 0.367311 | 2.981683 | 1.490722 | 0.001168 | 0.001171 | 0.001037 |
| mp_intersperse.test | RUN | 0.172966 | 1.093446 | 0.701999 | 0.001150 | 0.001306 | 0.001185 |
| mp_split.test | RUN | 0.252882 | 2.136607 | 0.980744 | 0.001220 | 0.001299 | 0.001028 |
| mp_join.test | RUN | 0.195388 | 1.782018 | 0.874127 | 0.001273 | 0.001309 | 0.001091 |
| integral.test | RUN | 0.147407 | 0.777994 | 0.523722 | 0.001265 | 0.001186 | 0.001019 |
| mp_value.test | RUN | 0.009281 | 0.024611 | 0.032531 | 0.000461 | 0.000454 | 0.000981 |
| mp_identity.test | RUN | 0.144354 | 0.705823 | 0.495647 | 0.001280 | 0.001171 | 0.001076 |
| mp_inherit.test | RUN | 0.132599 | 0.493554 | 0.451216 | 0.001219 | 0.001181 | 0.001006 |
| mp_if.test | RUN | 0.137120 | 0.576186 | 0.461528 | 0.001209 | 0.001217 | 0.001025 |
| mp_if_sf.test | RUN | 0.131326 | 0.430021 | 0.415896 | 0.001255 | 0.001155 | 0.000887 |
| mp_eval_if.test | RUN | 0.133185 | 0.614234 | 0.473100 | 0.001238 | 0.001171 | 0.001018 |
| mp_eval_if_sf.test | RUN | 0.129338 | 0.437622 | 0.415506 | 0.001248 | 0.000940 | 0.001039 |
| mp_valid.test | RUN | 0.133928 | 0.441819 | 0.428894 | 0.001227 | 0.001124 | 0.001075 |
| mp_defer.test | RUN | 0.139075 | 0.743369 | 0.518446 | 0.001247 | 0.001222 | 0.001012 |
| mp_quote.test | RUN | 0.148284 | 0.766123 | 0.539013 | 0.001285 | 0.001232 | 0.001050 |
| mp_invoke_q.test | RUN | 0.159259 | 0.998705 | 0.588170 | 0.001202 | 0.001185 | 0.000940 |
| mp_invoke_q_sf.test | RUN | 0.134745 | 0.436461 | 0.414438 | 0.001224 | 0.001369 | 0.001016 |
| mp_quote_trait.test | RUN | 0.144288 | 0.842888 | 0.516196 | 0.001258 | 0.001207 | 0.001092 |
| mp_cond.test | RUN | 0.140686 | 0.510753 | 0.449839 | 0.001086 | 0.001202 | 0.001032 |
| mp_cond_sf.test | RUN | 0.133685 | 0.434991 | 0.419035 | 0.001236 | 0.001199 | 0.001034 |
| mp_not_fn.test | RUN | 0.133315 | 0.437860 | 0.426154 | 0.001139 | 0.001223 | 0.001159 |
| mp_eval_if_not.test | RUN | 0.135939 | 0.619530 | 0.471160 | 0.001142 | 0.001292 | 0.001116 |
| mp_eval_or.test | RUN | 0.136110 | 0.324383 | 0.434741 | 0.001157 | 0.001218 | 0.001058 |
| mp_compose.test | RUN | 0.146547 | 1.023626 | 0.569661 | 0.001329 | 0.001305 | 0.001030 |
| mp_valid_and_true.test | RUN | 0.131838 | 0.519618 | 0.439139 | 0.001152 | 0.001274 | 0.001048 |
| mp_compose_sf.test | COMPILE | 0.030619 | 0.059384 | 0.094481 | — | — | — |
| integer_sequence.test | RUN | 0.158044 | 1.013244 | 0.646611 | 0.001151 | 0.001129 | 0.001120 |
| tuple_for_each.test | RUN | 0.131103 | 0.370046 | 0.449845 | 0.001194 | 0.001226 | 0.001083 |
| tuple_for_each_cx.test | COMPILE | 0.024197 | 0.051465 | 0.076749 | — | — | — |
| tuple_apply.test | RUN | 0.134471 | 0.367270 | 0.457817 | 0.001119 | 0.001115 | 0.001112 |
| tuple_apply_cx.test | COMPILE | 0.034397 | 0.073537 | 0.107922 | — | — | — |
| construct_from_tuple.test | RUN | 0.131865 | 0.396667 | 0.460032 | 0.001312 | 0.001254 | 0.001159 |
| construct_from_tuple_cx.test | COMPILE | 0.035420 | 0.073401 | 0.101978 | — | — | — |
| tuple_transform.test | RUN | 0.219196 | 0.805630 | 0.897012 | 0.001311 | 0.001155 | 0.001014 |
| tuple_transform_2.test | RUN | 0.186543 | 0.575758 | 0.793201 | 0.001098 | 0.001224 | 0.001057 |
| tuple_transform_cx.test | COMPILE | 0.031611 | 0.069767 | 0.103852 | — | — | — |
| mp_set_contains.test | RUN | 0.138436 | 0.531850 | 0.461486 | 0.001110 | 0.001251 | 0.001254 |
| mp_set_push_back.test | RUN | 0.182872 | 1.668554 | 0.799297 | 0.001092 | 0.001194 | 0.001056 |
| mp_set_push_front.test | RUN | 0.246016 | 2.004565 | 0.912995 | 0.001223 | 0.001226 | 0.000859 |
| mp_is_set.test | RUN | 0.132970 | 0.530092 | 0.459846 | 0.001174 | 0.001261 | 0.001083 |
| mp_set_union.test | RUN | 0.174160 | 1.415270 | 0.753182 | 0.001114 | 0.001299 | 0.001011 |
| mp_set_union_sf.test | RUN | 0.129412 | 0.426321 | 0.413629 | 0.001187 | 0.001211 | 0.001101 |
| mp_set_difference.test | RUN | 0.162010 | 1.093056 | 0.640344 | 0.001205 | 0.001300 | 0.001133 |
| mp_set_difference_sf.test | RUN | 0.132355 | 0.424421 | 0.428300 | 0.001187 | 0.001191 | 0.000988 |
| mp_set_intersection.test | RUN | 0.156863 | 1.100819 | 0.625583 | 0.001157 | 0.001180 | 0.001054 |
| mp_set_intersection_sf.test | RUN | 0.135369 | 0.426588 | 0.420521 | 0.001159 | 0.001232 | 0.000976 |
| mp_all.test | RUN | 0.132966 | 0.526919 | 0.452393 | 0.001152 | 0.001266 | 0.001133 |
| mp_all_2.test | RUN | 0.419281 | 1.125194 | 1.045264 | 0.001229 | 0.001249 | 0.001065 |
| mp_and.test | RUN | 0.132042 | 0.527253 | 0.447363 | 0.001195 | 0.001269 | 0.001059 |
| mp_any.test | RUN | 0.141592 | 0.514954 | 0.471274 | 0.001136 | 0.001218 | 0.001140 |
| mp_any_2.test | RUN | 0.411639 | 1.146867 | 1.012810 | 0.001281 | 0.001359 | 0.001033 |
| mp_or.test | RUN | 0.134449 | 0.516421 | 0.442265 | 0.001307 | 0.001290 | 0.001093 |
| mp_same.test | RUN | 0.275972 | 0.887272 | 0.680554 | 0.001024 | 0.001212 | 0.001008 |
| mp_plus.test | RUN | 0.147723 | 0.612153 | 0.528007 | 0.001102 | 0.001230 | 0.001105 |
| mp_less.test | RUN | 0.142330 | 0.525987 | 0.462245 | 0.001130 | 0.001263 | 0.001038 |
| mp_min.test | RUN | 0.132807 | 0.485262 | 0.445248 | 0.001150 | 0.001374 | 0.001126 |
| mp_max.test | RUN | 0.136620 | 0.532633 | 0.458826 | 0.001203 | 0.001132 | 0.001007 |
| mp_similar.test | RUN | 0.136283 | 0.520631 | 0.456494 | 0.001101 | 0.001065 | 0.001010 |
| mp_map_find.test | RUN | 0.162409 | 0.975935 | 0.608563 | 0.001156 | 0.001256 | 0.000999 |
| mp_map_find_2.test | RUN | 0.149104 | 0.375582 | 0.513051 | 0.001215 | 0.001317 | 0.001022 |
| mp_map_find_3.test | RUN | 0.144250 | 0.366646 | 0.508983 | 0.001170 | 0.001179 | 0.000943 |
| mp_map_find_4.test | RUN | 0.141443 | 0.346511 | 0.462125 | 0.001063 | 0.001205 | 0.001046 |
| mp_map_contains.test | RUN | 0.143665 | 0.546202 | 0.472339 | 0.001212 | 0.001217 | 0.000983 |
| mp_map_insert.test | RUN | 0.190122 | 1.874818 | 0.864389 | 0.001281 | 0.001215 | 0.001046 |
| mp_map_replace.test | RUN | 0.258852 | 2.104542 | 1.006608 | 0.001150 | 0.001302 | 0.001038 |
| mp_map_erase.test | RUN | 0.181248 | 1.561152 | 0.828312 | 0.001151 | 0.001294 | 0.001047 |
| mp_map_update.test | RUN | 0.156920 | 1.014342 | 0.631096 | 0.001193 | 0.001230 | 0.001113 |
| mp_map_update_q.test | RUN | 0.162000 | 1.006276 | 0.631238 | 0.001274 | 0.001116 | 0.001061 |
| mp_map_keys.test | RUN | 0.160642 | 0.896547 | 0.604375 | 0.001205 | 0.001223 | 0.001028 |
| mp_is_map.test | RUN | 0.146870 | 0.549852 | 0.476614 | 0.001133 | 0.001275 | 0.001194 |
| mp_bind.test | RUN | 0.184215 | 1.643303 | 0.745668 | 0.001245 | 0.001210 | 0.001011 |
| mp_bind_q.test | RUN | 0.157049 | 1.013455 | 0.599339 | 0.001344 | 0.001144 | 0.001098 |
| mp_bind_front.test | RUN | 0.159087 | 1.112843 | 0.572536 | 0.001188 | 0.001388 | 0.001067 |
| mp_bind_back.test | RUN | 0.156413 | 1.101771 | 0.576755 | 0.001086 | 0.001084 | 0.001001 |
| mp_lambda.test | RUN | 0.373006 | 3.303768 | 1.567862 | 0.001105 | 0.000853 | 0.001191 |
| mpl.test | RUN | 0.319275 | 0.859107 | 1.220793 | 0.001115 | 0.001265 | 0.000972 |
| mpl_list.test | RUN | 0.173876 | 0.644215 | 0.570975 | 0.001181 | 0.001139 | 0.001028 |
| mpl_tuple.test | RUN | 0.173329 | 0.636922 | 0.553142 | 0.000858 | 0.001070 | 0.001062 |
| version.test | RUN | 0.088545 | 0.227696 | 0.286859 | 0.001313 | 0.001177 | 0.000957 |
| mp11_version.test | RUN | 0.109330 | 0.262402 | 0.326535 | 0.001051 | 0.001109 | 0.000996 |
| list_version.test | RUN | 0.091639 | 0.235900 | 0.291809 | 0.001133 | 0.001157 | 0.001066 |
| algorithm_version.test | RUN | 0.104420 | 0.246946 | 0.311852 | 0.001110 | 0.001144 | 0.001112 |
| integral_version.test | RUN | 0.091651 | 0.230894 | 0.278554 | 0.001370 | 0.001067 | 0.000960 |
| utility_version.test | RUN | 0.090315 | 0.233809 | 0.284664 | 0.001141 | 0.001336 | 0.000996 |
| function_version.test | RUN | 0.092205 | 0.232746 | 0.294286 | 0.001107 | 0.001258 | 0.001132 |
| map_version.test | RUN | 0.103801 | 0.250006 | 0.308636 | 0.001083 | 0.001191 | 0.001130 |
| set_version.test | RUN | 0.096000 | 0.233334 | 0.293656 | 0.001250 | 0.001327 | 0.000950 |
| bind_version.test | RUN | 0.100824 | 0.251396 | 0.308991 | 0.001021 | 0.001247 | 0.001018 |
| integer_sequence_version.test | RUN | 0.086894 | 0.228011 | 0.283811 | 0.001024 | 0.001121 | 0.000776 |
| tuple_version.test | RUN | 0.102505 | 0.249070 | 0.188172 | 0.000860 | 0.001207 | 0.000809 |
| mpl_version.test | RUN | 0.071459 | 0.207321 | 0.302572 | 0.000885 | 0.000901 | 0.000763 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.003×, 0.999× | 1.001× |
| clang | 1.096× | 1.098×, 1.094× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000708s | 0.000699s | 0.000729s | byte equality observed |
| bind_version.test | 10 | 0.000710s | 0.000709s | 0.000729s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000715s | 0.000707s | 0.000712s | byte equality observed |
| function_version.test | 10 | 0.000713s | 0.000710s | 0.000711s | byte equality observed |
| integer_sequence.test | 10 | 0.000722s | 0.000711s | 0.000704s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000723s | 0.000705s | 0.000711s | byte equality observed |
| integral.test | 10 | 0.000715s | 0.000718s | 0.000700s | byte equality observed |
| integral_version.test | 10 | 0.000710s | 0.000695s | 0.000703s | byte equality observed |
| list_version.test | 10 | 0.000722s | 0.000694s | 0.000722s | byte equality observed |
| map_version.test | 10 | 0.000707s | 0.000708s | 0.000713s | byte equality observed |
| mp11_version.test | 10 | 0.000707s | 0.000701s | 0.000728s | byte equality observed |
| mp_all.test | 10 | 0.000708s | 0.000719s | 0.000760s | byte equality observed |
| mp_all_2.test | 10 | 0.000710s | 0.000704s | 0.000759s | byte equality observed |
| mp_all_of.test | 10 | 0.000719s | 0.000709s | 0.000787s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000715s | 0.000704s | 0.000775s | byte equality observed |
| mp_and.test | 10 | 0.000715s | 0.000701s | 0.000789s | byte equality observed |
| mp_any.test | 10 | 0.000722s | 0.000700s | 0.000784s | byte equality observed |
| mp_any_2.test | 10 | 0.000725s | 0.000700s | 0.000803s | byte equality observed |
| mp_any_of.test | 10 | 0.000719s | 0.000704s | 0.000786s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000719s | 0.000705s | 0.000764s | byte equality observed |
| mp_append.test | 10 | 0.000722s | 0.000726s | 0.000811s | byte equality observed |
| mp_append_2.test | 10 | 0.000739s | 0.000738s | 0.000791s | byte equality observed |
| mp_append_3.test | 10 | 0.000350s | 0.000336s | 0.000804s | byte equality observed |
| mp_append_sf.test | 10 | 0.000754s | 0.000721s | 0.000785s | byte equality observed |
| mp_apply_q.test | 10 | 0.000799s | 0.000732s | 0.000775s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000809s | 0.000722s | 0.000841s | byte equality observed |
| mp_assign.test | 10 | 0.000777s | 0.000723s | 0.000774s | byte equality observed |
| mp_assign_2.test | 10 | 0.000362s | 0.000334s | 0.000808s | byte equality observed |
| mp_at.test | 10 | 0.000769s | 0.000727s | 0.000762s | byte equality observed |
| mp_at_2.test | 10 | 0.000365s | 0.000339s | 0.000801s | byte equality observed |
| mp_at_sf.test | 10 | 0.000791s | 0.000704s | 0.000786s | byte equality observed |
| mp_back.test | 10 | 0.000790s | 0.000717s | 0.000800s | byte equality observed |
| mp_back_2.test | 10 | 0.000365s | 0.000343s | 0.000765s | byte equality observed |
| mp_bind.test | 10 | 0.000763s | 0.000726s | 0.000777s | byte equality observed |
| mp_bind_back.test | 10 | 0.000776s | 0.000729s | 0.000800s | byte equality observed |
| mp_bind_front.test | 10 | 0.000780s | 0.000748s | 0.000800s | byte equality observed |
| mp_bind_q.test | 10 | 0.000781s | 0.000777s | 0.000804s | byte equality observed |
| mp_clear.test | 10 | 0.000788s | 0.000776s | 0.000800s | byte equality observed |
| mp_clear_2.test | 10 | 0.000357s | 0.000368s | 0.000758s | byte equality observed |
| mp_compose.test | 10 | 0.000792s | 0.000780s | 0.000785s | byte equality observed |
| mp_cond.test | 10 | 0.000811s | 0.000793s | 0.000791s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000821s | 0.000785s | 0.000785s | byte equality observed |
| mp_contains.test | 10 | 0.000802s | 0.000776s | 0.000785s | byte equality observed |
| mp_copy_if.test | 10 | 0.000771s | 0.000775s | 0.000806s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000778s | 0.000799s | 0.000786s | byte equality observed |
| mp_count.test | 10 | 0.000797s | 0.000809s | 0.000774s | byte equality observed |
| mp_count_if.test | 10 | 0.000776s | 0.000828s | 0.000793s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000764s | 0.000792s | 0.000779s | byte equality observed |
| mp_defer.test | 10 | 0.000766s | 0.000797s | 0.000789s | byte equality observed |
| mp_drop.test | 10 | 0.000782s | 0.000770s | 0.000785s | byte equality observed |
| mp_drop_2.test | 10 | 0.000357s | 0.000356s | 0.000784s | byte equality observed |
| mp_empty.test | 10 | 0.000785s | 0.000790s | 0.000784s | byte equality observed |
| mp_empty_2.test | 10 | 0.000366s | 0.000360s | 0.000756s | byte equality observed |
| mp_erase.test | 10 | 0.000799s | 0.000793s | 0.000776s | byte equality observed |
| mp_erase_2.test | 10 | 0.000361s | 0.000359s | 0.000772s | byte equality observed |
| mp_eval_if.test | 10 | 0.000778s | 0.000790s | 0.000768s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000782s | 0.000785s | 0.000787s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000801s | 0.000791s | 0.000808s | byte equality observed |
| mp_eval_or.test | 10 | 0.000817s | 0.000780s | 0.000785s | byte equality observed |
| mp_fill.test | 10 | 0.000798s | 0.000784s | 0.000787s | byte equality observed |
| mp_fill_2.test | 10 | 0.000355s | 0.000363s | 0.000743s | byte equality observed |
| mp_filter.test | 10 | 0.000777s | 0.000799s | 0.000813s | byte equality observed |
| mp_find.test | 10 | 0.000782s | 0.000815s | 0.000795s | byte equality observed |
| mp_find_if.test | 10 | 0.000768s | 0.000781s | 0.000818s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000754s | 0.000800s | 0.000802s | byte equality observed |
| mp_flatten.test | 10 | 0.000777s | 0.000772s | 0.000756s | byte equality observed |
| mp_fold.test | 10 | 0.000805s | 0.000795s | 0.000799s | byte equality observed |
| mp_fold_q.test | 10 | 0.000790s | 0.000827s | 0.000781s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000776s | 0.000794s | 0.000796s | byte equality observed |
| mp_for_each.test | 10 | 0.000773s | 0.000816s | 0.000798s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000782s | 0.000839s | 0.000801s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000772s | 0.000822s | 0.000776s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000778s | 0.000815s | 0.000783s | byte equality observed |
| mp_front.test | 10 | 0.000779s | 0.000774s | 0.000796s | byte equality observed |
| mp_front_2.test | 10 | 0.000350s | 0.000364s | 0.000772s | byte equality observed |
| mp_identity.test | 10 | 0.000771s | 0.000780s | 0.000778s | byte equality observed |
| mp_if.test | 10 | 0.000803s | 0.000792s | 0.000797s | byte equality observed |
| mp_if_sf.test | 10 | 0.000798s | 0.000803s | 0.000815s | byte equality observed |
| mp_inherit.test | 10 | 0.000775s | 0.000805s | 0.000808s | byte equality observed |
| mp_insert.test | 10 | 0.000802s | 0.000789s | 0.000804s | byte equality observed |
| mp_insert_2.test | 10 | 0.000360s | 0.000359s | 0.000769s | byte equality observed |
| mp_intersperse.test | 10 | 0.000796s | 0.000782s | 0.000781s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000771s | 0.000763s | 0.000768s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000763s | 0.000759s | 0.000804s | byte equality observed |
| mp_iota.test | 10 | 0.000782s | 0.000803s | 0.000800s | byte equality observed |
| mp_iota_2.test | 10 | 0.000782s | 0.000753s | 0.000787s | byte equality observed |
| mp_is_list.test | 10 | 0.000772s | 0.000781s | 0.000809s | byte equality observed |
| mp_is_map.test | 10 | 0.000771s | 0.000795s | 0.000803s | byte equality observed |
| mp_is_set.test | 10 | 0.000756s | 0.000810s | 0.000758s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000796s | 0.000753s | 0.000772s | byte equality observed |
| mp_iterate.test | 10 | 0.000780s | 0.000818s | 0.000788s | byte equality observed |
| mp_join.test | 10 | 0.000760s | 0.000811s | 0.000787s | byte equality observed |
| mp_lambda.test | 10 | 0.000791s | 0.000804s | 0.000797s | byte equality observed |
| mp_less.test | 10 | 0.000790s | 0.000801s | 0.000781s | byte equality observed |
| mp_list_c.test | 10 | 0.000783s | 0.000781s | 0.000793s | byte equality observed |
| mp_list_v.test | 10 | 0.000358s | 0.000371s | 0.000764s | byte equality observed |
| mp_map_contains.test | 10 | 0.000772s | 0.000763s | 0.000775s | byte equality observed |
| mp_map_erase.test | 10 | 0.000777s | 0.000822s | 0.000773s | byte equality observed |
| mp_map_find.test | 10 | 0.000772s | 0.000819s | 0.000803s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000786s | 0.000795s | 0.000817s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000799s | 0.000798s | 0.000792s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000790s | 0.000789s | 0.000808s | byte equality observed |
| mp_map_insert.test | 10 | 0.000791s | 0.000782s | 0.000786s | byte equality observed |
| mp_map_keys.test | 10 | 0.000784s | 0.000796s | 0.000781s | byte equality observed |
| mp_map_replace.test | 10 | 0.000791s | 0.000794s | 0.000806s | byte equality observed |
| mp_map_update.test | 10 | 0.000793s | 0.000800s | 0.000796s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000777s | 0.000798s | 0.000820s | byte equality observed |
| mp_max.test | 10 | 0.000774s | 0.000807s | 0.000794s | byte equality observed |
| mp_max_element.test | 10 | 0.000778s | 0.000789s | 0.000774s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000365s | 0.000357s | 0.000774s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000783s | 0.000778s | 0.000799s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000360s | 0.000361s | 0.000748s | byte equality observed |
| mp_min.test | 10 | 0.000790s | 0.000772s | 0.000771s | byte equality observed |
| mp_min_element.test | 10 | 0.000787s | 0.000769s | 0.000772s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000363s | 0.000363s | 0.000758s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000785s | 0.000789s | 0.000768s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000359s | 0.000363s | 0.000756s | byte equality observed |
| mp_none_of.test | 10 | 0.000772s | 0.000766s | 0.000781s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000796s | 0.000774s | 0.000791s | byte equality observed |
| mp_not_fn.test | 10 | 0.000791s | 0.000822s | 0.000794s | byte equality observed |
| mp_nth_element.test | 10 | 0.000793s | 0.000829s | 0.000787s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000806s | 0.000823s | 0.000810s | byte equality observed |
| mp_or.test | 10 | 0.000809s | 0.000793s | 0.000763s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000787s | 0.000782s | 0.000789s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000792s | 0.000823s | 0.000800s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000797s | 0.000821s | 0.000811s | byte equality observed |
| mp_partition.test | 10 | 0.000795s | 0.000791s | 0.000791s | byte equality observed |
| mp_partition_q.test | 10 | 0.000780s | 0.000813s | 0.000798s | byte equality observed |
| mp_plus.test | 10 | 0.000804s | 0.000803s | 0.000830s | byte equality observed |
| mp_pop_back.test | 10 | 0.000811s | 0.000797s | 0.000792s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000357s | 0.000354s | 0.000747s | byte equality observed |
| mp_pop_front.test | 10 | 0.000795s | 0.000792s | 0.000772s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000357s | 0.000353s | 0.000766s | byte equality observed |
| mp_power_set.test | 10 | 0.000801s | 0.000801s | 0.000797s | byte equality observed |
| mp_product.test | 10 | 0.000791s | 0.000775s | 0.000782s | byte equality observed |
| mp_push_back.test | 10 | 0.000784s | 0.000774s | 0.000764s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000363s | 0.000359s | 0.000735s | byte equality observed |
| mp_push_front.test | 10 | 0.000785s | 0.000790s | 0.000786s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000362s | 0.000365s | 0.000786s | byte equality observed |
| mp_quote.test | 10 | 0.000783s | 0.000810s | 0.000792s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000773s | 0.000786s | 0.000801s | byte equality observed |
| mp_remove.test | 10 | 0.000789s | 0.000814s | 0.000794s | byte equality observed |
| mp_remove_if.test | 10 | 0.000781s | 0.000838s | 0.000755s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000799s | 0.000796s | 0.000778s | byte equality observed |
| mp_rename.test | 10 | 0.000796s | 0.000788s | 0.000780s | byte equality observed |
| mp_rename_2.test | 10 | 0.000358s | 0.000355s | 0.000782s | byte equality observed |
| mp_rename_v.test | 10 | 0.000356s | 0.000351s | 0.000759s | byte equality observed |
| mp_repeat.test | 10 | 0.000791s | 0.000781s | 0.000766s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000360s | 0.000358s | 0.000748s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000776s | 0.000775s | 0.000780s | byte equality observed |
| mp_replace.test | 10 | 0.000782s | 0.000781s | 0.000791s | byte equality observed |
| mp_replace_at.test | 10 | 0.000791s | 0.000812s | 0.000772s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000785s | 0.000793s | 0.000785s | byte equality observed |
| mp_replace_front.test | 10 | 0.000767s | 0.000794s | 0.000800s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000357s | 0.000361s | 0.000772s | byte equality observed |
| mp_replace_if.test | 10 | 0.000778s | 0.000809s | 0.000792s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000767s | 0.000815s | 0.000778s | byte equality observed |
| mp_replace_second.test | 10 | 0.000782s | 0.000786s | 0.000788s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000356s | 0.000367s | 0.000765s | byte equality observed |
| mp_replace_third.test | 10 | 0.000785s | 0.000791s | 0.000791s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000357s | 0.000348s | 0.000772s | byte equality observed |
| mp_reverse.test | 10 | 0.000804s | 0.000787s | 0.000777s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000808s | 0.000796s | 0.000776s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000823s | 0.000788s | 0.000767s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000818s | 0.000778s | 0.000784s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000796s | 0.000799s | 0.000784s | byte equality observed |
| mp_same.test | 10 | 0.000799s | 0.000788s | 0.000792s | byte equality observed |
| mp_second.test | 10 | 0.000766s | 0.000785s | 0.000792s | byte equality observed |
| mp_second_2.test | 10 | 0.000362s | 0.000352s | 0.000757s | byte equality observed |
| mp_set_contains.test | 10 | 0.000783s | 0.000775s | 0.000788s | byte equality observed |
| mp_set_difference.test | 10 | 0.000773s | 0.000780s | 0.000750s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000793s | 0.000790s | 0.000772s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000771s | 0.000801s | 0.000788s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000789s | 0.000819s | 0.000793s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000766s | 0.000815s | 0.000806s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000786s | 0.000816s | 0.000810s | byte equality observed |
| mp_set_union.test | 10 | 0.000784s | 0.000775s | 0.000793s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000769s | 0.000790s | 0.000766s | byte equality observed |
| mp_similar.test | 10 | 0.000785s | 0.000808s | 0.000777s | byte equality observed |
| mp_size.test | 10 | 0.000781s | 0.000799s | 0.000767s | byte equality observed |
| mp_size_2.test | 10 | 0.000362s | 0.000354s | 0.000797s | byte equality observed |
| mp_slice.test | 10 | 0.000800s | 0.000796s | 0.000811s | byte equality observed |
| mp_slice_2.test | 10 | 0.000362s | 0.000362s | 0.000770s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000812s | 0.000824s | 0.000761s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000805s | 0.000814s | 0.000790s | byte equality observed |
| mp_sort.test | 10 | 0.000809s | 0.000785s | 0.000806s | byte equality observed |
| mp_sort_q.test | 10 | 0.000805s | 0.000802s | 0.000785s | byte equality observed |
| mp_split.test | 10 | 0.000798s | 0.000763s | 0.000772s | byte equality observed |
| mp_starts_with.test | 10 | 0.000798s | 0.000786s | 0.000817s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000789s | 0.000766s | 0.000787s | byte equality observed |
| mp_take.test | 10 | 0.000805s | 0.000778s | 0.000780s | byte equality observed |
| mp_take_2.test | 10 | 0.000361s | 0.000353s | 0.000798s | byte equality observed |
| mp_third.test | 10 | 0.000779s | 0.000792s | 0.000791s | byte equality observed |
| mp_third_2.test | 10 | 0.000356s | 0.000359s | 0.000763s | byte equality observed |
| mp_transform.test | 10 | 0.000815s | 0.000794s | 0.000769s | byte equality observed |
| mp_transform_2.test | 10 | 0.000784s | 0.000745s | 0.000755s | byte equality observed |
| mp_transform_front.test | 10 | 0.000768s | 0.000785s | 0.000764s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000364s | 0.000359s | 0.000753s | byte equality observed |
| mp_transform_if.test | 10 | 0.000758s | 0.000777s | 0.000754s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000774s | 0.000793s | 0.000770s | byte equality observed |
| mp_transform_q.test | 10 | 0.000776s | 0.000822s | 0.000770s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000773s | 0.000791s | 0.000797s | byte equality observed |
| mp_transform_second.test | 10 | 0.000767s | 0.000803s | 0.000757s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000364s | 0.000362s | 0.000767s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000806s | 0.000773s | 0.000772s | byte equality observed |
| mp_transform_third.test | 10 | 0.000794s | 0.000784s | 0.000785s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000358s | 0.000359s | 0.000773s | byte equality observed |
| mp_unique.test | 10 | 0.000768s | 0.000774s | 0.000784s | byte equality observed |
| mp_unique_if.test | 10 | 0.000811s | 0.000797s | 0.000786s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000769s | 0.000793s | 0.000766s | byte equality observed |
| mp_valid.test | 10 | 0.000769s | 0.000826s | 0.000805s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000777s | 0.000781s | 0.000773s | byte equality observed |
| mp_value.test | 10 | 0.000356s | 0.000363s | 0.000782s | byte equality observed |
| mp_with_index.test | 10 | 0.001091s | 0.001055s | 0.000998s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000357s | 0.000366s | 0.000752s | byte equality observed |
| mpl.test | 10 | 0.000808s | 0.000793s | 0.000781s | byte equality observed |
| mpl_list.test | 10 | 0.000778s | 0.000786s | 0.000790s | byte equality observed |
| mpl_tuple.test | 10 | 0.000766s | 0.000812s | 0.000796s | byte equality observed |
| mpl_version.test | 10 | 0.000768s | 0.000790s | 0.000811s | byte equality observed |
| set_version.test | 10 | 0.000799s | 0.000795s | 0.000794s | byte equality observed |
| tuple_apply.test | 10 | 0.000801s | 0.000779s | 0.000803s | byte equality observed |
| tuple_for_each.test | 10 | 0.000793s | 0.000800s | 0.000805s | byte equality observed |
| tuple_transform.test | 10 | 0.000805s | 0.000817s | 0.000799s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000802s | 0.000811s | 0.000779s | byte equality observed |
| tuple_version.test | 10 | 0.000784s | 0.000791s | 0.000796s | byte equality observed |
| utility_version.test | 10 | 0.000769s | 0.000789s | 0.000775s | byte equality observed |
| version.test | 10 | 0.000785s | 0.000813s | 0.000792s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
