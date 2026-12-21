# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.029308 | 0.058758 | 0.085449 | — | — | — |
| complex_h.test | COMPILE | 0.118700 | 0.253811 | 0.351029 | — | — | — |
| mp_size.test | RUN | 0.141969 | 0.839164 | 0.475877 | 0.001175 | 0.001140 | 0.000949 |
| mp_size_2.test | RUN | 0.012328 | 0.029254 | 0.039207 | 0.000487 | 0.000540 | 0.001138 |
| mp_empty.test | RUN | 0.134602 | 0.527796 | 0.443112 | 0.001219 | 0.001242 | 0.001102 |
| mp_empty_2.test | RUN | 0.011404 | 0.030250 | 0.042724 | 0.000456 | 0.000490 | 0.001121 |
| mp_assign.test | RUN | 0.151047 | 1.112651 | 0.598604 | 0.001020 | 0.001194 | 0.000949 |
| mp_assign_2.test | RUN | 0.011314 | 0.029127 | 0.041242 | 0.000450 | 0.000478 | 0.001126 |
| mp_clear.test | RUN | 0.130946 | 0.474925 | 0.445488 | 0.001235 | 0.001298 | 0.001015 |
| mp_clear_2.test | RUN | 0.011596 | 0.028148 | 0.041064 | 0.000482 | 0.000431 | 0.000973 |
| mp_front.test | RUN | 0.146711 | 0.757489 | 0.514946 | 0.001266 | 0.001092 | 0.000956 |
| mp_front_2.test | RUN | 0.011851 | 0.028360 | 0.040608 | 0.000404 | 0.000519 | 0.001035 |
| mp_pop_front.test | RUN | 0.139888 | 0.795091 | 0.507921 | 0.001263 | 0.001252 | 0.001051 |
| mp_pop_front_2.test | RUN | 0.011388 | 0.029546 | 0.040127 | 0.000508 | 0.000492 | 0.000957 |
| mp_second.test | RUN | 0.131141 | 0.493577 | 0.480881 | 0.001238 | 0.001251 | 0.001020 |
| mp_second_2.test | RUN | 0.011748 | 0.030217 | 0.040425 | 0.000505 | 0.000510 | 0.000951 |
| mp_third.test | RUN | 0.130009 | 0.462264 | 0.438575 | 0.001344 | 0.001260 | 0.001002 |
| mp_third_2.test | RUN | 0.011792 | 0.030109 | 0.039781 | 0.000455 | 0.000494 | 0.000992 |
| mp_push_front.test | RUN | 0.181818 | 1.714608 | 0.839646 | 0.000974 | 0.001205 | 0.001175 |
| mp_push_front_2.test | RUN | 0.011557 | 0.028804 | 0.039347 | 0.000371 | 0.000506 | 0.001007 |
| mp_push_back.test | RUN | 0.184234 | 1.715797 | 0.836930 | 0.001237 | 0.001270 | 0.001087 |
| mp_push_back_2.test | RUN | 0.009717 | 0.030498 | 0.039065 | 0.000494 | 0.000495 | 0.001006 |
| mp_rename.test | RUN | 0.166534 | 1.559952 | 0.691928 | 0.001234 | 0.001260 | 0.001087 |
| mp_rename_2.test | RUN | 0.012251 | 0.029567 | 0.040670 | 0.000446 | 0.000460 | 0.001053 |
| mp_append.test | RUN | 0.171449 | 1.775251 | 0.777001 | 0.001143 | 0.001407 | 0.001026 |
| mp_append_2.test | RUN | 0.439793 | 4.000672 | 1.066855 | 0.001129 | 0.001338 | 0.001011 |
| mp_append_3.test | RUN | 0.011300 | 0.029777 | 0.041082 | 0.000478 | 0.000468 | 0.000984 |
| mp_append_sf.test | RUN | 0.130242 | 0.428688 | 0.418859 | 0.001127 | 0.001322 | 0.000995 |
| mp_replace_front.test | RUN | 0.158060 | 1.243773 | 0.607436 | 0.001218 | 0.001237 | 0.001024 |
| mp_replace_front_2.test | RUN | 0.011635 | 0.029989 | 0.040036 | 0.000466 | 0.000495 | 0.001021 |
| mp_replace_second.test | RUN | 0.156101 | 0.805062 | 0.584467 | 0.001265 | 0.001180 | 0.000992 |
| mp_replace_second_2.test | RUN | 0.011818 | 0.028702 | 0.038840 | 0.000462 | 0.000549 | 0.001037 |
| mp_replace_third.test | RUN | 0.147692 | 0.664256 | 0.510174 | 0.001093 | 0.001162 | 0.001082 |
| mp_replace_third_2.test | RUN | 0.011410 | 0.029775 | 0.040452 | 0.000493 | 0.000511 | 0.000977 |
| mp_apply_q.test | RUN | 0.169018 | 1.549397 | 0.700481 | 0.001173 | 0.001266 | 0.001069 |
| mp_apply_q_sf.test | RUN | 0.134919 | 0.439013 | 0.426241 | 0.001268 | 0.001246 | 0.000999 |
| mp_is_list.test | RUN | 0.129339 | 0.526366 | 0.435789 | 0.001148 | 0.001309 | 0.000893 |
| mp_list_c.test | RUN | 0.139718 | 0.634588 | 0.507907 | 0.001249 | 0.001238 | 0.001032 |
| mp_transform_front.test | RUN | 0.156140 | 1.252545 | 0.619205 | 0.001132 | 0.001188 | 0.000984 |
| mp_transform_front_2.test | RUN | 0.011469 | 0.028631 | 0.040435 | 0.000463 | 0.000456 | 0.001031 |
| mp_transform_second.test | RUN | 0.149330 | 1.084720 | 0.550668 | 0.001286 | 0.001225 | 0.001022 |
| mp_transform_second_2.test | RUN | 0.011112 | 0.028765 | 0.039872 | 0.000478 | 0.000490 | 0.001022 |
| mp_transform_third.test | RUN | 0.129391 | 0.823873 | 0.492536 | 0.001202 | 0.001364 | 0.001075 |
| mp_transform_third_2.test | RUN | 0.012141 | 0.029344 | 0.039095 | 0.000494 | 0.000514 | 0.000944 |
| mp_list_v.test | RUN | 0.012018 | 0.029359 | 0.040642 | 0.000429 | 0.000486 | 0.001034 |
| mp_rename_v.test | RUN | 0.011698 | 0.029488 | 0.038476 | 0.000458 | 0.000471 | 0.001053 |
| mp_is_value_list.test | RUN | 0.128526 | 0.317041 | 0.408485 | 0.001362 | 0.001127 | 0.001054 |
| mp_transform.test | RUN | 0.363882 | 2.679574 | 1.336038 | 0.001161 | 0.001313 | 0.001080 |
| mp_transform_2.test | RUN | 0.123183 | 0.287692 | 0.373117 | 0.001081 | 0.001228 | 0.001027 |
| mp_transform_q.test | RUN | 0.351285 | 2.570977 | 1.279405 | 0.001141 | 0.001299 | 0.001010 |
| mp_transform_q_2.test | RUN | 0.327087 | 0.799139 | 1.622290 | 0.001115 | 0.001128 | 0.001000 |
| mp_transform_sf.test | RUN | 0.137639 | 0.439917 | 0.448647 | 0.001138 | 0.001265 | 0.001115 |
| mp_transform_if.test | RUN | 0.177324 | 1.264433 | 0.682386 | 0.001258 | 0.001186 | 0.001092 |
| mp_transform_if_q.test | RUN | 0.175312 | 1.276979 | 0.683404 | 0.001080 | 0.001173 | 0.001001 |
| mp_filter.test | RUN | 0.151899 | 0.739985 | 0.507137 | 0.001094 | 0.001221 | 0.001088 |
| mp_fill.test | RUN | 0.145685 | 0.549996 | 0.492524 | 0.001225 | 0.001324 | 0.001057 |
| mp_fill_2.test | RUN | 0.021591 | 0.046282 | 0.064713 | 0.000501 | 0.000372 | 0.000967 |
| mp_count.test | RUN | 0.293200 | 1.333409 | 0.777756 | 0.001225 | 0.001178 | 0.001022 |
| mp_count_if.test | RUN | 0.291487 | 1.370275 | 0.834101 | 0.000994 | 0.001323 | 0.001017 |
| mp_count_if_q.test | RUN | 0.145733 | 0.895579 | 0.493060 | 0.000997 | 0.001165 | 0.001131 |
| mp_contains.test | RUN | 0.138486 | 0.543502 | 0.453724 | 0.001214 | 0.001057 | 0.001036 |
| mp_starts_with.test | RUN | 0.142649 | 0.529422 | 0.456747 | 0.001209 | 0.001242 | 0.001057 |
| mp_starts_with_sf.test | RUN | 0.134024 | 0.452623 | 0.440254 | 0.001115 | 0.001143 | 0.001009 |
| mp_repeat.test | RUN | 0.194032 | 2.260126 | 0.899681 | 0.001090 | 0.001333 | 0.001065 |
| mp_repeat_2.test | RUN | 0.021156 | 0.046157 | 0.066162 | 0.000469 | 0.000498 | 0.000977 |
| mp_repeat_3.test | RUN | 0.180175 | 0.280807 | 0.421375 | 0.001210 | 0.001216 | 0.001079 |
| mp_product.test | RUN | 0.161002 | 1.357565 | 0.650756 | 0.001195 | 0.001293 | 0.000995 |
| mp_drop.test | RUN | 0.177514 | 1.706516 | 0.712981 | 0.001103 | 0.001206 | 0.001014 |
| mp_drop_2.test | RUN | 0.021428 | 0.046303 | 0.065664 | 0.000444 | 0.000489 | 0.000947 |
| mp_iota.test | RUN | 0.173453 | 1.419679 | 0.638706 | 0.001254 | 0.001125 | 0.001057 |
| mp_iota_2.test | RUN | 0.185760 | 1.728471 | 0.741240 | 0.001243 | 0.001353 | 0.000948 |
| mp_at.test | RUN | 0.141968 | 0.732196 | 0.522957 | 0.001093 | 0.001164 | 0.000921 |
| mp_at_2.test | RUN | 0.021549 | 0.046459 | 0.067569 | 0.000476 | 0.000503 | 0.001000 |
| mp_at_sf.test | RUN | 0.139889 | 0.449235 | 0.439596 | 0.001178 | 0.001307 | 0.001025 |
| mp_take.test | RUN | 0.236138 | 2.238066 | 0.884994 | 0.001239 | 0.001392 | 0.001136 |
| mp_take_2.test | RUN | 0.021131 | 0.042670 | 0.064098 | 0.000449 | 0.000487 | 0.001023 |
| mp_slice.test | RUN | 0.312389 | 2.274084 | 1.132829 | 0.001312 | 0.001291 | 0.001025 |
| mp_slice_2.test | RUN | 0.020467 | 0.042978 | 0.067546 | 0.000464 | 0.000515 | 0.001050 |
| mp_replace.test | RUN | 0.175289 | 1.150712 | 0.717900 | 0.001027 | 0.001203 | 0.001042 |
| mp_replace_if.test | RUN | 0.164744 | 1.012841 | 0.652828 | 0.001328 | 0.001120 | 0.001111 |
| mp_replace_if_q.test | RUN | 0.166079 | 1.003957 | 0.675627 | 0.001183 | 0.001264 | 0.001070 |
| mp_copy_if.test | RUN | 0.170525 | 1.440785 | 0.633382 | 0.001284 | 0.001326 | 0.001104 |
| mp_copy_if_q.test | RUN | 0.169043 | 1.423384 | 0.629965 | 0.001193 | 0.001230 | 0.001099 |
| mp_remove.test | RUN | 0.166301 | 0.942303 | 0.648788 | 0.001241 | 0.001326 | 0.000900 |
| mp_remove_if.test | RUN | 0.172466 | 1.493306 | 0.672197 | 0.001104 | 0.001285 | 0.001080 |
| mp_remove_if_q.test | RUN | 0.175644 | 1.509480 | 0.676251 | 0.001194 | 0.001221 | 0.001092 |
| mp_partition.test | RUN | 0.171386 | 1.416117 | 0.716322 | 0.001195 | 0.001200 | 0.001047 |
| mp_partition_q.test | RUN | 0.175663 | 1.413240 | 0.721552 | 0.001217 | 0.001121 | 0.001063 |
| mp_sort.test | RUN | 0.166425 | 1.013875 | 0.626796 | 0.001160 | 0.001280 | 0.001060 |
| mp_sort_q.test | RUN | 0.168049 | 0.999998 | 0.630161 | 0.001317 | 0.001280 | 0.001028 |
| mp_find.test | RUN | 0.156264 | 1.082355 | 0.540656 | 0.001139 | 0.001148 | 0.001060 |
| mp_find_if.test | RUN | 0.152694 | 0.988385 | 0.513171 | 0.001120 | 0.001292 | 0.000975 |
| mp_find_if_q.test | RUN | 0.170599 | 1.095239 | 0.628938 | 0.001250 | 0.001267 | 0.001175 |
| mp_reverse.test | RUN | 0.356868 | 2.982975 | 1.274042 | 0.001077 | 0.001265 | 0.001049 |
| mp_fold.test | RUN | 0.630132 | 2.311625 | 3.197226 | 0.001174 | 0.001183 | 0.001177 |
| mp_fold_q.test | RUN | 0.162052 | 0.990885 | 0.591409 | 0.001108 | 0.001244 | 0.001127 |
| mp_fold_q_sf.test | RUN | 0.138171 | 0.449310 | 0.443874 | 0.001109 | 0.001014 | 0.001009 |
| mp_reverse_fold.test | RUN | 0.314265 | 2.224709 | 0.887163 | 0.001098 | 0.001269 | 0.001028 |
| mp_reverse_fold_q.test | RUN | 0.164092 | 1.206622 | 0.649313 | 0.000795 | 0.001270 | 0.001099 |
| mp_unique.test | RUN | 0.161165 | 1.093899 | 0.622965 | 0.001053 | 0.001244 | 0.001066 |
| mp_unique_if.test | RUN | 0.327392 | 2.316687 | 0.992683 | 0.001099 | 0.001312 | 0.001036 |
| mp_unique_if_q.test | RUN | 0.268801 | 2.290858 | 0.804084 | 0.001218 | 0.001384 | 0.001049 |
| mp_all_of.test | RUN | 0.410684 | 1.198857 | 1.033969 | 0.001101 | 0.001339 | 0.001000 |
| mp_all_of_q.test | RUN | 0.139697 | 0.514969 | 0.470746 | 0.001190 | 0.001253 | 0.001151 |
| mp_any_of.test | RUN | 0.405008 | 1.251643 | 1.023973 | 0.001095 | 0.001236 | 0.001094 |
| mp_any_of_q.test | RUN | 0.136143 | 0.511593 | 0.460175 | 0.001252 | 0.001268 | 0.001162 |
| mp_none_of.test | RUN | 0.404134 | 1.261118 | 1.010689 | 0.001169 | 0.001270 | 0.001085 |
| mp_none_of_q.test | RUN | 0.144923 | 0.530184 | 0.472879 | 0.001310 | 0.001258 | 0.001122 |
| mp_replace_at.test | RUN | 0.176461 | 1.077551 | 0.721071 | 0.001112 | 0.001319 | 0.001036 |
| mp_replace_at_c.test | RUN | 0.176557 | 1.094301 | 0.704813 | 0.001137 | 0.001160 | 0.001094 |
| mp_for_each.test | RUN | 0.165057 | 0.709941 | 0.701677 | 0.001200 | 0.001059 | 0.001057 |
| mp_insert.test | RUN | 0.295492 | 2.257741 | 1.050688 | 0.001092 | 0.001178 | 0.001015 |
| mp_insert_2.test | RUN | 0.021041 | 0.046246 | 0.068399 | 0.000403 | 0.000504 | 0.000979 |
| mp_erase.test | RUN | 0.328075 | 2.424268 | 1.187902 | 0.001230 | 0.001230 | 0.001069 |
| mp_erase_2.test | RUN | 0.020975 | 0.043771 | 0.067777 | 0.000456 | 0.000544 | 0.001011 |
| mp_with_index.test | RUN | 0.428268 | 4.808391 | 2.624421 | 0.001506 | 0.001556 | 0.001309 |
| mp_with_index_cx.test | RUN | 0.002302 | 0.014603 | 0.019191 | 0.000483 | 0.000483 | 0.001021 |
| mp_from_sequence.test | RUN | 0.169338 | 1.258280 | 0.681311 | 0.001306 | 0.001154 | 0.001063 |
| mp_from_sequence_2.test | RUN | 0.181522 | 1.464641 | 0.735916 | 0.001150 | 0.001190 | 0.001084 |
| mp_from_sequence_3.test | RUN | 0.149216 | 0.633690 | 0.507256 | 0.001269 | 0.001093 | 0.001061 |
| mp_min_element.test | RUN | 0.143618 | 0.581688 | 0.484869 | 0.001316 | 0.001197 | 0.001077 |
| mp_min_element_2.test | RUN | 0.020724 | 0.042520 | 0.069816 | 0.000417 | 0.000481 | 0.001016 |
| mp_min_element_q.test | RUN | 0.144500 | 0.583342 | 0.480587 | 0.001168 | 0.001163 | 0.001029 |
| mp_min_element_q_2.test | RUN | 0.020856 | 0.045353 | 0.068627 | 0.000471 | 0.000502 | 0.001095 |
| mp_max_element.test | RUN | 0.145951 | 0.582036 | 0.477739 | 0.001267 | 0.001246 | 0.001007 |
| mp_max_element_2.test | RUN | 0.021144 | 0.045307 | 0.065347 | 0.000466 | 0.000485 | 0.001010 |
| mp_max_element_q.test | RUN | 0.142825 | 0.580816 | 0.482501 | 0.001122 | 0.001362 | 0.001063 |
| mp_max_element_q_2.test | RUN | 0.020928 | 0.046242 | 0.064663 | 0.000472 | 0.000512 | 0.001009 |
| mp_nth_element.test | RUN | 0.159135 | 0.836528 | 0.588238 | 0.001252 | 0.001266 | 0.001071 |
| mp_nth_element_q.test | RUN | 0.156303 | 0.819459 | 0.589495 | 0.001104 | 0.001277 | 0.001043 |
| mp_back.test | RUN | 0.155498 | 0.681349 | 0.557116 | 0.001075 | 0.001306 | 0.001058 |
| mp_back_2.test | RUN | 0.022037 | 0.045298 | 0.070222 | 0.000458 | 0.000509 | 0.001061 |
| mp_pop_back.test | RUN | 0.497202 | 4.591663 | 1.212053 | 0.001159 | 0.001335 | 0.001043 |
| mp_pop_back_2.test | RUN | 0.021715 | 0.031436 | 0.065713 | 0.000493 | 0.000527 | 0.001026 |
| mp_flatten.test | RUN | 0.187456 | 1.618596 | 0.797344 | 0.001141 | 0.001270 | 0.001052 |
| mp_rotate_left.test | RUN | 0.186591 | 1.742026 | 0.779553 | 0.001076 | 0.001270 | 0.001030 |
| mp_rotate_right.test | RUN | 0.190276 | 1.743553 | 0.793335 | 0.001231 | 0.001184 | 0.001106 |
| mp_power_set.test | RUN | 0.184801 | 1.671631 | 0.783266 | 0.001183 | 0.001231 | 0.001168 |
| mp_partial_sum.test | RUN | 0.268882 | 2.242043 | 0.911410 | 0.001237 | 0.001149 | 0.000998 |
| mp_iterate.test | RUN | 0.165652 | 0.657341 | 0.615000 | 0.001189 | 0.001299 | 0.001124 |
| mp_pairwise_fold.test | RUN | 0.188920 | 1.542228 | 0.806770 | 0.001306 | 0.001237 | 0.001041 |
| mp_pairwise_fold_q.test | RUN | 0.139503 | 0.437876 | 0.457274 | 0.001333 | 0.001328 | 0.001086 |
| mp_sliding_fold.test | RUN | 0.398713 | 2.972842 | 1.517063 | 0.001297 | 0.001129 | 0.001163 |
| mp_sliding_fold_q.test | RUN | 0.403462 | 2.994915 | 1.532485 | 0.001208 | 0.001289 | 0.001033 |
| mp_intersperse.test | RUN | 0.173979 | 1.100948 | 0.699091 | 0.001220 | 0.001214 | 0.001078 |
| mp_split.test | RUN | 0.275185 | 2.117464 | 0.972456 | 0.001206 | 0.001204 | 0.001071 |
| mp_join.test | RUN | 0.194282 | 1.770903 | 0.870453 | 0.001256 | 0.001324 | 0.001075 |
| integral.test | RUN | 0.146086 | 0.784843 | 0.521612 | 0.001102 | 0.001245 | 0.001063 |
| mp_value.test | RUN | 0.009388 | 0.023909 | 0.032953 | 0.000460 | 0.000471 | 0.000953 |
| mp_identity.test | RUN | 0.139569 | 0.714480 | 0.500219 | 0.001238 | 0.001202 | 0.001074 |
| mp_inherit.test | RUN | 0.137966 | 0.502790 | 0.457206 | 0.001198 | 0.001330 | 0.001018 |
| mp_if.test | RUN | 0.135107 | 0.577106 | 0.463448 | 0.001129 | 0.001062 | 0.001067 |
| mp_if_sf.test | RUN | 0.128634 | 0.417346 | 0.411362 | 0.001217 | 0.001194 | 0.001028 |
| mp_eval_if.test | RUN | 0.142365 | 0.619073 | 0.471782 | 0.001128 | 0.001136 | 0.001051 |
| mp_eval_if_sf.test | RUN | 0.131362 | 0.446396 | 0.416454 | 0.001151 | 0.001280 | 0.001096 |
| mp_valid.test | RUN | 0.138054 | 0.438583 | 0.429622 | 0.001143 | 0.001084 | 0.001046 |
| mp_defer.test | RUN | 0.145664 | 0.751253 | 0.513353 | 0.001140 | 0.001263 | 0.001062 |
| mp_quote.test | RUN | 0.150217 | 0.767525 | 0.536286 | 0.001214 | 0.001066 | 0.001027 |
| mp_invoke_q.test | RUN | 0.159201 | 1.000148 | 0.597510 | 0.001074 | 0.001317 | 0.001045 |
| mp_invoke_q_sf.test | RUN | 0.131584 | 0.431965 | 0.419057 | 0.001484 | 0.001256 | 0.001020 |
| mp_quote_trait.test | RUN | 0.148367 | 0.835823 | 0.512439 | 0.001218 | 0.001169 | 0.001093 |
| mp_cond.test | RUN | 0.138207 | 0.506047 | 0.447049 | 0.001081 | 0.001306 | 0.001091 |
| mp_cond_sf.test | RUN | 0.135438 | 0.432785 | 0.413102 | 0.001200 | 0.001113 | 0.001091 |
| mp_not_fn.test | RUN | 0.129742 | 0.437779 | 0.412333 | 0.001102 | 0.001281 | 0.001007 |
| mp_eval_if_not.test | RUN | 0.140217 | 0.625987 | 0.467324 | 0.001163 | 0.001230 | 0.001114 |
| mp_eval_or.test | RUN | 0.130675 | 0.328019 | 0.435512 | 0.001173 | 0.001272 | 0.001029 |
| mp_compose.test | RUN | 0.153051 | 1.021182 | 0.564233 | 0.001385 | 0.001125 | 0.001040 |
| mp_valid_and_true.test | RUN | 0.134140 | 0.523071 | 0.444484 | 0.001116 | 0.001203 | 0.001052 |
| mp_compose_sf.test | COMPILE | 0.031028 | 0.058482 | 0.098886 | — | — | — |
| integer_sequence.test | RUN | 0.165072 | 1.017271 | 0.651387 | 0.001093 | 0.001262 | 0.001023 |
| tuple_for_each.test | RUN | 0.137154 | 0.366690 | 0.444658 | 0.001179 | 0.001225 | 0.001085 |
| tuple_for_each_cx.test | COMPILE | 0.022497 | 0.051965 | 0.078310 | — | — | — |
| tuple_apply.test | RUN | 0.140883 | 0.368654 | 0.467682 | 0.001151 | 0.001228 | 0.001164 |
| tuple_apply_cx.test | COMPILE | 0.034934 | 0.072981 | 0.105655 | — | — | — |
| construct_from_tuple.test | RUN | 0.140453 | 0.395731 | 0.449375 | 0.001207 | 0.001387 | 0.001094 |
| construct_from_tuple_cx.test | COMPILE | 0.036114 | 0.073386 | 0.105967 | — | — | — |
| tuple_transform.test | RUN | 0.218289 | 0.807763 | 0.888010 | 0.001194 | 0.001104 | 0.001029 |
| tuple_transform_2.test | RUN | 0.187778 | 0.585865 | 0.797025 | 0.001227 | 0.001144 | 0.001017 |
| tuple_transform_cx.test | COMPILE | 0.033077 | 0.070948 | 0.098137 | — | — | — |
| mp_set_contains.test | RUN | 0.136444 | 0.529200 | 0.457527 | 0.001122 | 0.001145 | 0.001084 |
| mp_set_push_back.test | RUN | 0.180141 | 1.657087 | 0.804704 | 0.001120 | 0.001308 | 0.001104 |
| mp_set_push_front.test | RUN | 0.264144 | 2.007598 | 0.936164 | 0.001154 | 0.001307 | 0.001038 |
| mp_is_set.test | RUN | 0.136549 | 0.532762 | 0.456749 | 0.001134 | 0.001278 | 0.001060 |
| mp_set_union.test | RUN | 0.179169 | 1.406711 | 0.770318 | 0.001173 | 0.001195 | 0.001011 |
| mp_set_union_sf.test | RUN | 0.134522 | 0.421483 | 0.421659 | 0.001138 | 0.001176 | 0.001084 |
| mp_set_difference.test | RUN | 0.166569 | 1.095090 | 0.642731 | 0.001364 | 0.001201 | 0.001059 |
| mp_set_difference_sf.test | RUN | 0.134193 | 0.416356 | 0.419188 | 0.001129 | 0.001284 | 0.001114 |
| mp_set_intersection.test | RUN | 0.159934 | 1.091251 | 0.621983 | 0.001300 | 0.001115 | 0.001079 |
| mp_set_intersection_sf.test | RUN | 0.134477 | 0.427056 | 0.420659 | 0.001298 | 0.001283 | 0.001078 |
| mp_all.test | RUN | 0.139113 | 0.525913 | 0.455497 | 0.001224 | 0.001223 | 0.001205 |
| mp_all_2.test | RUN | 0.420292 | 1.134542 | 1.042077 | 0.001302 | 0.001191 | 0.001062 |
| mp_and.test | RUN | 0.138288 | 0.523257 | 0.429461 | 0.001236 | 0.001280 | 0.001090 |
| mp_any.test | RUN | 0.139393 | 0.512864 | 0.461217 | 0.001069 | 0.001211 | 0.001125 |
| mp_any_2.test | RUN | 0.413893 | 1.127113 | 1.017754 | 0.001350 | 0.001327 | 0.001154 |
| mp_or.test | RUN | 0.139807 | 0.514699 | 0.453423 | 0.001177 | 0.001115 | 0.001124 |
| mp_same.test | RUN | 0.283250 | 0.884278 | 0.686640 | 0.001146 | 0.001119 | 0.000904 |
| mp_plus.test | RUN | 0.140727 | 0.608802 | 0.529820 | 0.001115 | 0.001045 | 0.001052 |
| mp_less.test | RUN | 0.141776 | 0.524979 | 0.461597 | 0.001163 | 0.000976 | 0.001017 |
| mp_min.test | RUN | 0.133873 | 0.481335 | 0.438411 | 0.001123 | 0.001187 | 0.001142 |
| mp_max.test | RUN | 0.141447 | 0.525600 | 0.453611 | 0.001237 | 0.001197 | 0.000993 |
| mp_similar.test | RUN | 0.136727 | 0.522865 | 0.457071 | 0.001305 | 0.001285 | 0.001070 |
| mp_map_find.test | RUN | 0.160397 | 0.966626 | 0.608671 | 0.001156 | 0.001185 | 0.001095 |
| mp_map_find_2.test | RUN | 0.150957 | 0.372278 | 0.515697 | 0.001112 | 0.001173 | 0.001116 |
| mp_map_find_3.test | RUN | 0.147878 | 0.367911 | 0.509768 | 0.000994 | 0.001119 | 0.001172 |
| mp_map_find_4.test | RUN | 0.141094 | 0.346234 | 0.467154 | 0.001225 | 0.001173 | 0.001057 |
| mp_map_contains.test | RUN | 0.142546 | 0.535841 | 0.475449 | 0.001128 | 0.001191 | 0.001199 |
| mp_map_insert.test | RUN | 0.192126 | 1.881507 | 0.861508 | 0.001215 | 0.001273 | 0.001224 |
| mp_map_replace.test | RUN | 0.279358 | 2.123444 | 0.997585 | 0.001149 | 0.001281 | 0.001077 |
| mp_map_erase.test | RUN | 0.192807 | 1.560323 | 0.839885 | 0.001133 | 0.001280 | 0.001122 |
| mp_map_update.test | RUN | 0.163259 | 1.013800 | 0.639703 | 0.001204 | 0.001328 | 0.000948 |
| mp_map_update_q.test | RUN | 0.161686 | 1.017279 | 0.633925 | 0.001354 | 0.001346 | 0.001009 |
| mp_map_keys.test | RUN | 0.159174 | 0.892965 | 0.620472 | 0.001078 | 0.001296 | 0.000979 |
| mp_is_map.test | RUN | 0.147442 | 0.539616 | 0.488738 | 0.001129 | 0.001157 | 0.001156 |
| mp_bind.test | RUN | 0.183773 | 1.646185 | 0.737894 | 0.001124 | 0.001212 | 0.001122 |
| mp_bind_q.test | RUN | 0.161076 | 1.015792 | 0.598474 | 0.001147 | 0.001321 | 0.001077 |
| mp_bind_front.test | RUN | 0.155770 | 1.109300 | 0.573922 | 0.001114 | 0.001289 | 0.001106 |
| mp_bind_back.test | RUN | 0.159699 | 1.107275 | 0.580084 | 0.001080 | 0.001084 | 0.001126 |
| mp_lambda.test | RUN | 0.409183 | 3.329175 | 1.569848 | 0.001245 | 0.000870 | 0.001283 |
| mpl.test | RUN | 0.337467 | 0.852397 | 1.223485 | 0.001112 | 0.001185 | 0.001017 |
| mpl_list.test | RUN | 0.176214 | 0.650896 | 0.572475 | 0.001399 | 0.001191 | 0.001035 |
| mpl_tuple.test | RUN | 0.176333 | 0.648381 | 0.555311 | 0.001351 | 0.001282 | 0.001136 |
| version.test | RUN | 0.090290 | 0.229103 | 0.280764 | 0.001063 | 0.001261 | 0.001029 |
| mp11_version.test | RUN | 0.110865 | 0.265254 | 0.333962 | 0.001394 | 0.001206 | 0.001064 |
| list_version.test | RUN | 0.091978 | 0.237046 | 0.287998 | 0.001192 | 0.001179 | 0.001125 |
| algorithm_version.test | RUN | 0.101329 | 0.248145 | 0.312902 | 0.001125 | 0.001207 | 0.000984 |
| integral_version.test | RUN | 0.087206 | 0.233772 | 0.281900 | 0.001219 | 0.001233 | 0.000968 |
| utility_version.test | RUN | 0.088220 | 0.232642 | 0.279231 | 0.001168 | 0.001167 | 0.000981 |
| function_version.test | RUN | 0.089941 | 0.237038 | 0.296495 | 0.001348 | 0.001119 | 0.001114 |
| map_version.test | RUN | 0.101040 | 0.248806 | 0.313836 | 0.001192 | 0.001223 | 0.000999 |
| set_version.test | RUN | 0.092000 | 0.236696 | 0.297846 | 0.001116 | 0.001151 | 0.001038 |
| bind_version.test | RUN | 0.101338 | 0.250050 | 0.314093 | 0.001189 | 0.001304 | 0.001010 |
| integer_sequence_version.test | RUN | 0.086098 | 0.227152 | 0.283449 | 0.001040 | 0.001090 | 0.001154 |
| tuple_version.test | RUN | 0.100426 | 0.248264 | 0.277087 | 0.000825 | 0.001078 | 0.000758 |
| mpl_version.test | RUN | 0.080158 | 0.171501 | 0.219348 | 0.000810 | 0.000830 | 0.000787 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.018× | 1.004×, 1.031× | 0.996× |
| clang | 1.098× | 1.099×, 1.096× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000726s | 0.000716s | 0.000717s | byte equality observed |
| bind_version.test | 10 | 0.000732s | 0.000738s | 0.000744s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000737s | 0.000729s | 0.000746s | byte equality observed |
| function_version.test | 10 | 0.000726s | 0.000724s | 0.000734s | byte equality observed |
| integer_sequence.test | 10 | 0.000732s | 0.000741s | 0.000732s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000725s | 0.000745s | 0.000738s | byte equality observed |
| integral.test | 10 | 0.000730s | 0.000727s | 0.000737s | byte equality observed |
| integral_version.test | 10 | 0.000730s | 0.000727s | 0.000707s | byte equality observed |
| list_version.test | 10 | 0.000715s | 0.000718s | 0.000731s | byte equality observed |
| map_version.test | 10 | 0.000715s | 0.000726s | 0.000726s | byte equality observed |
| mp11_version.test | 10 | 0.000706s | 0.000739s | 0.000719s | byte equality observed |
| mp_all.test | 10 | 0.000726s | 0.000747s | 0.000777s | byte equality observed |
| mp_all_2.test | 10 | 0.000729s | 0.000729s | 0.000779s | byte equality observed |
| mp_all_of.test | 10 | 0.000731s | 0.000747s | 0.000784s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000734s | 0.000749s | 0.000764s | byte equality observed |
| mp_and.test | 10 | 0.000734s | 0.000749s | 0.000786s | byte equality observed |
| mp_any.test | 10 | 0.000726s | 0.000733s | 0.000786s | byte equality observed |
| mp_any_2.test | 10 | 0.000723s | 0.000732s | 0.000800s | byte equality observed |
| mp_any_of.test | 10 | 0.000728s | 0.000742s | 0.000770s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000726s | 0.000750s | 0.000761s | byte equality observed |
| mp_append.test | 10 | 0.000730s | 0.000750s | 0.000780s | byte equality observed |
| mp_append_2.test | 10 | 0.000738s | 0.000740s | 0.000801s | byte equality observed |
| mp_append_3.test | 10 | 0.000347s | 0.000349s | 0.000762s | byte equality observed |
| mp_append_sf.test | 10 | 0.000734s | 0.000724s | 0.000761s | byte equality observed |
| mp_apply_q.test | 10 | 0.000732s | 0.000732s | 0.000785s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000728s | 0.000736s | 0.000766s | byte equality observed |
| mp_assign.test | 10 | 0.000717s | 0.000746s | 0.000765s | byte equality observed |
| mp_assign_2.test | 10 | 0.000344s | 0.000352s | 0.000767s | byte equality observed |
| mp_at.test | 10 | 0.000756s | 0.000763s | 0.000770s | byte equality observed |
| mp_at_2.test | 10 | 0.000358s | 0.000354s | 0.000794s | byte equality observed |
| mp_at_sf.test | 10 | 0.000784s | 0.000778s | 0.000781s | byte equality observed |
| mp_back.test | 10 | 0.000782s | 0.000766s | 0.000806s | byte equality observed |
| mp_back_2.test | 10 | 0.000364s | 0.000372s | 0.000808s | byte equality observed |
| mp_bind.test | 10 | 0.000777s | 0.000780s | 0.000801s | byte equality observed |
| mp_bind_back.test | 10 | 0.000774s | 0.000796s | 0.000819s | byte equality observed |
| mp_bind_front.test | 10 | 0.000795s | 0.000823s | 0.000805s | byte equality observed |
| mp_bind_q.test | 10 | 0.000800s | 0.000818s | 0.000817s | byte equality observed |
| mp_clear.test | 10 | 0.000788s | 0.000798s | 0.000786s | byte equality observed |
| mp_clear_2.test | 10 | 0.000361s | 0.000363s | 0.000794s | byte equality observed |
| mp_compose.test | 10 | 0.000783s | 0.000777s | 0.000786s | byte equality observed |
| mp_cond.test | 10 | 0.000773s | 0.000773s | 0.000785s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000779s | 0.000794s | 0.000773s | byte equality observed |
| mp_contains.test | 10 | 0.000761s | 0.000785s | 0.000777s | byte equality observed |
| mp_copy_if.test | 10 | 0.000766s | 0.000813s | 0.000776s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000806s | 0.000843s | 0.000776s | byte equality observed |
| mp_count.test | 10 | 0.000794s | 0.000842s | 0.000797s | byte equality observed |
| mp_count_if.test | 10 | 0.000782s | 0.000811s | 0.000806s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000796s | 0.000810s | 0.000780s | byte equality observed |
| mp_defer.test | 10 | 0.000800s | 0.000805s | 0.000775s | byte equality observed |
| mp_drop.test | 10 | 0.000780s | 0.000806s | 0.000774s | byte equality observed |
| mp_drop_2.test | 10 | 0.000364s | 0.000360s | 0.000766s | byte equality observed |
| mp_empty.test | 10 | 0.000773s | 0.000784s | 0.000786s | byte equality observed |
| mp_empty_2.test | 10 | 0.000367s | 0.000371s | 0.000787s | byte equality observed |
| mp_erase.test | 10 | 0.000799s | 0.000811s | 0.000780s | byte equality observed |
| mp_erase_2.test | 10 | 0.000361s | 0.000365s | 0.000768s | byte equality observed |
| mp_eval_if.test | 10 | 0.000778s | 0.000835s | 0.000774s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000783s | 0.000796s | 0.000793s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000771s | 0.000778s | 0.000811s | byte equality observed |
| mp_eval_or.test | 10 | 0.000783s | 0.000821s | 0.000812s | byte equality observed |
| mp_fill.test | 10 | 0.000781s | 0.000779s | 0.000793s | byte equality observed |
| mp_fill_2.test | 10 | 0.000360s | 0.000358s | 0.000785s | byte equality observed |
| mp_filter.test | 10 | 0.000775s | 0.000790s | 0.000783s | byte equality observed |
| mp_find.test | 10 | 0.000777s | 0.000840s | 0.000807s | byte equality observed |
| mp_find_if.test | 10 | 0.000801s | 0.000826s | 0.000815s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000811s | 0.000823s | 0.000782s | byte equality observed |
| mp_flatten.test | 10 | 0.000794s | 0.000794s | 0.000807s | byte equality observed |
| mp_fold.test | 10 | 0.000808s | 0.000810s | 0.000776s | byte equality observed |
| mp_fold_q.test | 10 | 0.000806s | 0.000801s | 0.000772s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000777s | 0.000806s | 0.000802s | byte equality observed |
| mp_for_each.test | 10 | 0.000784s | 0.000775s | 0.000782s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000798s | 0.000809s | 0.000804s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000809s | 0.000817s | 0.000802s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000801s | 0.000803s | 0.000789s | byte equality observed |
| mp_front.test | 10 | 0.000778s | 0.000810s | 0.000772s | byte equality observed |
| mp_front_2.test | 10 | 0.000362s | 0.000365s | 0.000814s | byte equality observed |
| mp_identity.test | 10 | 0.000780s | 0.000813s | 0.000767s | byte equality observed |
| mp_if.test | 10 | 0.000757s | 0.000831s | 0.000780s | byte equality observed |
| mp_if_sf.test | 10 | 0.000788s | 0.000796s | 0.000763s | byte equality observed |
| mp_inherit.test | 10 | 0.000780s | 0.000819s | 0.000782s | byte equality observed |
| mp_insert.test | 10 | 0.000796s | 0.000814s | 0.000794s | byte equality observed |
| mp_insert_2.test | 10 | 0.000362s | 0.000366s | 0.000780s | byte equality observed |
| mp_intersperse.test | 10 | 0.000769s | 0.000816s | 0.000808s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000768s | 0.000796s | 0.000815s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000780s | 0.000813s | 0.000798s | byte equality observed |
| mp_iota.test | 10 | 0.000799s | 0.000793s | 0.000807s | byte equality observed |
| mp_iota_2.test | 10 | 0.000769s | 0.000806s | 0.000776s | byte equality observed |
| mp_is_list.test | 10 | 0.000787s | 0.000794s | 0.000791s | byte equality observed |
| mp_is_map.test | 10 | 0.000799s | 0.000791s | 0.000777s | byte equality observed |
| mp_is_set.test | 10 | 0.000788s | 0.000828s | 0.000786s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000783s | 0.000814s | 0.000808s | byte equality observed |
| mp_iterate.test | 10 | 0.000792s | 0.000839s | 0.000796s | byte equality observed |
| mp_join.test | 10 | 0.000793s | 0.000813s | 0.000806s | byte equality observed |
| mp_lambda.test | 10 | 0.000837s | 0.000811s | 0.000793s | byte equality observed |
| mp_less.test | 10 | 0.000793s | 0.000805s | 0.000800s | byte equality observed |
| mp_list_c.test | 10 | 0.000794s | 0.000804s | 0.000810s | byte equality observed |
| mp_list_v.test | 10 | 0.000356s | 0.000364s | 0.000793s | byte equality observed |
| mp_map_contains.test | 10 | 0.000784s | 0.000788s | 0.000772s | byte equality observed |
| mp_map_erase.test | 10 | 0.000781s | 0.000818s | 0.000813s | byte equality observed |
| mp_map_find.test | 10 | 0.000780s | 0.000807s | 0.000775s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000792s | 0.000824s | 0.000785s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000796s | 0.000787s | 0.000764s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000793s | 0.000824s | 0.000791s | byte equality observed |
| mp_map_insert.test | 10 | 0.000816s | 0.000806s | 0.000800s | byte equality observed |
| mp_map_keys.test | 10 | 0.000783s | 0.000788s | 0.000772s | byte equality observed |
| mp_map_replace.test | 10 | 0.000800s | 0.000785s | 0.000776s | byte equality observed |
| mp_map_update.test | 10 | 0.000775s | 0.000818s | 0.000795s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000775s | 0.000798s | 0.000795s | byte equality observed |
| mp_max.test | 10 | 0.000772s | 0.000823s | 0.000785s | byte equality observed |
| mp_max_element.test | 10 | 0.000776s | 0.000803s | 0.000755s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000359s | 0.000367s | 0.000782s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000774s | 0.000790s | 0.000800s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000365s | 0.000365s | 0.000784s | byte equality observed |
| mp_min.test | 10 | 0.000782s | 0.000793s | 0.000790s | byte equality observed |
| mp_min_element.test | 10 | 0.000776s | 0.000793s | 0.000799s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000360s | 0.000356s | 0.000775s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000781s | 0.000793s | 0.000794s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000363s | 0.000369s | 0.000790s | byte equality observed |
| mp_none_of.test | 10 | 0.000791s | 0.000803s | 0.000783s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000789s | 0.000792s | 0.000809s | byte equality observed |
| mp_not_fn.test | 10 | 0.000798s | 0.000795s | 0.000786s | byte equality observed |
| mp_nth_element.test | 10 | 0.000785s | 0.000796s | 0.000776s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000782s | 0.000821s | 0.000783s | byte equality observed |
| mp_or.test | 10 | 0.000779s | 0.000806s | 0.000800s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000781s | 0.000795s | 0.000787s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000799s | 0.000831s | 0.000785s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000813s | 0.000813s | 0.000788s | byte equality observed |
| mp_partition.test | 10 | 0.000809s | 0.000818s | 0.000791s | byte equality observed |
| mp_partition_q.test | 10 | 0.000793s | 0.000818s | 0.000783s | byte equality observed |
| mp_plus.test | 10 | 0.000791s | 0.000834s | 0.000799s | byte equality observed |
| mp_pop_back.test | 10 | 0.000786s | 0.000804s | 0.000799s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000364s | 0.000368s | 0.000769s | byte equality observed |
| mp_pop_front.test | 10 | 0.000797s | 0.000798s | 0.000774s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000358s | 0.000369s | 0.000762s | byte equality observed |
| mp_power_set.test | 10 | 0.000782s | 0.000803s | 0.000781s | byte equality observed |
| mp_product.test | 10 | 0.000771s | 0.000817s | 0.000800s | byte equality observed |
| mp_push_back.test | 10 | 0.000780s | 0.000811s | 0.000764s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000362s | 0.000357s | 0.000794s | byte equality observed |
| mp_push_front.test | 10 | 0.000781s | 0.000821s | 0.000764s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000362s | 0.000359s | 0.000813s | byte equality observed |
| mp_quote.test | 10 | 0.000775s | 0.000802s | 0.000790s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000787s | 0.000805s | 0.000800s | byte equality observed |
| mp_remove.test | 10 | 0.000795s | 0.000803s | 0.000801s | byte equality observed |
| mp_remove_if.test | 10 | 0.000781s | 0.000804s | 0.000803s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000801s | 0.000769s | 0.000792s | byte equality observed |
| mp_rename.test | 10 | 0.000786s | 0.000830s | 0.000817s | byte equality observed |
| mp_rename_2.test | 10 | 0.000364s | 0.000367s | 0.000768s | byte equality observed |
| mp_rename_v.test | 10 | 0.000358s | 0.000366s | 0.000764s | byte equality observed |
| mp_repeat.test | 10 | 0.000786s | 0.000812s | 0.000772s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000356s | 0.000369s | 0.000776s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000806s | 0.000790s | 0.000762s | byte equality observed |
| mp_replace.test | 10 | 0.000804s | 0.000822s | 0.000781s | byte equality observed |
| mp_replace_at.test | 10 | 0.000791s | 0.000809s | 0.000807s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000791s | 0.000825s | 0.000798s | byte equality observed |
| mp_replace_front.test | 10 | 0.000786s | 0.000796s | 0.000777s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000360s | 0.000367s | 0.000740s | byte equality observed |
| mp_replace_if.test | 10 | 0.000783s | 0.000802s | 0.000806s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000790s | 0.000821s | 0.000800s | byte equality observed |
| mp_replace_second.test | 10 | 0.000782s | 0.000788s | 0.000808s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000367s | 0.000365s | 0.000780s | byte equality observed |
| mp_replace_third.test | 10 | 0.000776s | 0.000791s | 0.000773s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000366s | 0.000356s | 0.000749s | byte equality observed |
| mp_reverse.test | 10 | 0.000802s | 0.000831s | 0.000797s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000811s | 0.000820s | 0.000776s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000819s | 0.000783s | 0.000799s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000802s | 0.000780s | 0.000785s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000803s | 0.000791s | 0.000808s | byte equality observed |
| mp_same.test | 10 | 0.000811s | 0.000793s | 0.000823s | byte equality observed |
| mp_second.test | 10 | 0.000777s | 0.000793s | 0.000812s | byte equality observed |
| mp_second_2.test | 10 | 0.000365s | 0.000365s | 0.000791s | byte equality observed |
| mp_set_contains.test | 10 | 0.000802s | 0.000846s | 0.000799s | byte equality observed |
| mp_set_difference.test | 10 | 0.000773s | 0.000826s | 0.000796s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000802s | 0.000800s | 0.000794s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000777s | 0.000791s | 0.000805s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000776s | 0.000819s | 0.000802s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000771s | 0.000823s | 0.000798s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000803s | 0.000843s | 0.000797s | byte equality observed |
| mp_set_union.test | 10 | 0.000790s | 0.000847s | 0.000761s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000789s | 0.000831s | 0.000821s | byte equality observed |
| mp_similar.test | 10 | 0.000806s | 0.000826s | 0.000812s | byte equality observed |
| mp_size.test | 10 | 0.000789s | 0.000807s | 0.000763s | byte equality observed |
| mp_size_2.test | 10 | 0.000363s | 0.000361s | 0.000791s | byte equality observed |
| mp_slice.test | 10 | 0.000795s | 0.000807s | 0.000783s | byte equality observed |
| mp_slice_2.test | 10 | 0.000366s | 0.000361s | 0.000765s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000793s | 0.000805s | 0.000783s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000783s | 0.000796s | 0.000818s | byte equality observed |
| mp_sort.test | 10 | 0.000789s | 0.000811s | 0.000784s | byte equality observed |
| mp_sort_q.test | 10 | 0.000782s | 0.000793s | 0.000809s | byte equality observed |
| mp_split.test | 10 | 0.000824s | 0.000802s | 0.000805s | byte equality observed |
| mp_starts_with.test | 10 | 0.000801s | 0.000832s | 0.000830s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000765s | 0.000817s | 0.000783s | byte equality observed |
| mp_take.test | 10 | 0.000811s | 0.000818s | 0.000769s | byte equality observed |
| mp_take_2.test | 10 | 0.000359s | 0.000384s | 0.000755s | byte equality observed |
| mp_third.test | 10 | 0.000779s | 0.000802s | 0.000784s | byte equality observed |
| mp_third_2.test | 10 | 0.000366s | 0.000363s | 0.000764s | byte equality observed |
| mp_transform.test | 10 | 0.000803s | 0.000805s | 0.000777s | byte equality observed |
| mp_transform_2.test | 10 | 0.000760s | 0.000784s | 0.000773s | byte equality observed |
| mp_transform_front.test | 10 | 0.000788s | 0.000796s | 0.000770s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000362s | 0.000359s | 0.000778s | byte equality observed |
| mp_transform_if.test | 10 | 0.000808s | 0.000785s | 0.000785s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000787s | 0.000779s | 0.000773s | byte equality observed |
| mp_transform_q.test | 10 | 0.000796s | 0.000798s | 0.000762s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000762s | 0.000774s | 0.000775s | byte equality observed |
| mp_transform_second.test | 10 | 0.000782s | 0.000804s | 0.000785s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000360s | 0.000364s | 0.000757s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000791s | 0.000818s | 0.000780s | byte equality observed |
| mp_transform_third.test | 10 | 0.000772s | 0.000797s | 0.000772s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000358s | 0.000370s | 0.000778s | byte equality observed |
| mp_unique.test | 10 | 0.000783s | 0.000785s | 0.000772s | byte equality observed |
| mp_unique_if.test | 10 | 0.000796s | 0.000793s | 0.000790s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000816s | 0.000799s | 0.000778s | byte equality observed |
| mp_valid.test | 10 | 0.000791s | 0.000824s | 0.000771s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000790s | 0.000794s | 0.000785s | byte equality observed |
| mp_value.test | 10 | 0.000364s | 0.000370s | 0.000767s | byte equality observed |
| mp_with_index.test | 10 | 0.001089s | 0.001074s | 0.000991s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000358s | 0.000362s | 0.000771s | byte equality observed |
| mpl.test | 10 | 0.000801s | 0.000781s | 0.000814s | byte equality observed |
| mpl_list.test | 10 | 0.000776s | 0.000823s | 0.000804s | byte equality observed |
| mpl_tuple.test | 10 | 0.000791s | 0.000799s | 0.000814s | byte equality observed |
| mpl_version.test | 10 | 0.000760s | 0.000829s | 0.000814s | byte equality observed |
| set_version.test | 10 | 0.000782s | 0.000803s | 0.000798s | byte equality observed |
| tuple_apply.test | 10 | 0.000790s | 0.000791s | 0.000822s | byte equality observed |
| tuple_for_each.test | 10 | 0.000775s | 0.000775s | 0.000809s | byte equality observed |
| tuple_transform.test | 10 | 0.000789s | 0.000826s | 0.000767s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000795s | 0.000822s | 0.000795s | byte equality observed |
| tuple_version.test | 10 | 0.000799s | 0.000794s | 0.000781s | byte equality observed |
| utility_version.test | 10 | 0.000788s | 0.000778s | 0.000806s | byte equality observed |
| version.test | 10 | 0.000817s | 0.000774s | 0.000819s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
