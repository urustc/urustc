# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.028828 | 0.058553 | 0.089589 | — | — | — |
| complex_h.test | COMPILE | 0.115423 | 0.251537 | 0.346988 | — | — | — |
| mp_size.test | RUN | 0.141499 | 0.838408 | 0.457912 | 0.001244 | 0.001287 | 0.001141 |
| mp_size_2.test | RUN | 0.011631 | 0.029589 | 0.038994 | 0.000502 | 0.000499 | 0.001041 |
| mp_empty.test | RUN | 0.131322 | 0.521294 | 0.447245 | 0.001201 | 0.001321 | 0.001027 |
| mp_empty_2.test | RUN | 0.011617 | 0.030249 | 0.040182 | 0.000432 | 0.000500 | 0.001002 |
| mp_assign.test | RUN | 0.156042 | 1.114352 | 0.611313 | 0.001208 | 0.001175 | 0.001056 |
| mp_assign_2.test | RUN | 0.012266 | 0.029661 | 0.038987 | 0.000437 | 0.000460 | 0.001060 |
| mp_clear.test | RUN | 0.134847 | 0.472604 | 0.451043 | 0.001268 | 0.001184 | 0.001026 |
| mp_clear_2.test | RUN | 0.011968 | 0.028742 | 0.036718 | 0.000493 | 0.000401 | 0.000958 |
| mp_front.test | RUN | 0.143133 | 0.753716 | 0.495059 | 0.001259 | 0.001215 | 0.001010 |
| mp_front_2.test | RUN | 0.010140 | 0.027630 | 0.038951 | 0.000489 | 0.000470 | 0.001110 |
| mp_pop_front.test | RUN | 0.133176 | 0.790823 | 0.514727 | 0.001238 | 0.001195 | 0.000975 |
| mp_pop_front_2.test | RUN | 0.010327 | 0.029650 | 0.039840 | 0.000377 | 0.000479 | 0.000989 |
| mp_second.test | RUN | 0.136448 | 0.497471 | 0.477325 | 0.001198 | 0.001093 | 0.000978 |
| mp_second_2.test | RUN | 0.011928 | 0.029821 | 0.038228 | 0.000460 | 0.000446 | 0.001010 |
| mp_third.test | RUN | 0.125282 | 0.456152 | 0.432270 | 0.001260 | 0.001193 | 0.001094 |
| mp_third_2.test | RUN | 0.012052 | 0.029468 | 0.038906 | 0.000499 | 0.000457 | 0.000983 |
| mp_push_front.test | RUN | 0.178198 | 1.710012 | 0.831909 | 0.001273 | 0.001252 | 0.001042 |
| mp_push_front_2.test | RUN | 0.011895 | 0.027902 | 0.039695 | 0.000468 | 0.000478 | 0.001055 |
| mp_push_back.test | RUN | 0.178441 | 1.711216 | 0.830670 | 0.001247 | 0.001132 | 0.001058 |
| mp_push_back_2.test | RUN | 0.012366 | 0.029514 | 0.040319 | 0.000443 | 0.000497 | 0.001003 |
| mp_rename.test | RUN | 0.168740 | 1.561667 | 0.696679 | 0.001052 | 0.001197 | 0.001049 |
| mp_rename_2.test | RUN | 0.012198 | 0.029203 | 0.039615 | 0.000468 | 0.000451 | 0.001027 |
| mp_append.test | RUN | 0.170008 | 1.778009 | 0.769358 | 0.001128 | 0.001206 | 0.000976 |
| mp_append_2.test | RUN | 0.424462 | 4.012938 | 1.053393 | 0.001276 | 0.001373 | 0.001061 |
| mp_append_3.test | RUN | 0.010734 | 0.029516 | 0.041637 | 0.000488 | 0.000488 | 0.000962 |
| mp_append_sf.test | RUN | 0.129893 | 0.424500 | 0.416196 | 0.001165 | 0.001257 | 0.000981 |
| mp_replace_front.test | RUN | 0.157036 | 1.263189 | 0.605063 | 0.001298 | 0.001187 | 0.000936 |
| mp_replace_front_2.test | RUN | 0.012448 | 0.029744 | 0.039446 | 0.000456 | 0.000465 | 0.000987 |
| mp_replace_second.test | RUN | 0.147564 | 0.800632 | 0.580659 | 0.001194 | 0.001211 | 0.001004 |
| mp_replace_second_2.test | RUN | 0.012346 | 0.030072 | 0.038831 | 0.000456 | 0.000452 | 0.001044 |
| mp_replace_third.test | RUN | 0.138950 | 0.658120 | 0.510271 | 0.001241 | 0.001198 | 0.001123 |
| mp_replace_third_2.test | RUN | 0.012626 | 0.029333 | 0.038762 | 0.000405 | 0.000485 | 0.000944 |
| mp_apply_q.test | RUN | 0.162987 | 1.567151 | 0.696835 | 0.001268 | 0.001156 | 0.001012 |
| mp_apply_q_sf.test | RUN | 0.134480 | 0.443689 | 0.426455 | 0.001126 | 0.001292 | 0.001035 |
| mp_is_list.test | RUN | 0.133500 | 0.522757 | 0.427072 | 0.001287 | 0.001258 | 0.001138 |
| mp_list_c.test | RUN | 0.140119 | 0.633740 | 0.504740 | 0.001273 | 0.001319 | 0.001060 |
| mp_transform_front.test | RUN | 0.148884 | 1.263128 | 0.616924 | 0.001120 | 0.001207 | 0.001201 |
| mp_transform_front_2.test | RUN | 0.012322 | 0.029817 | 0.041541 | 0.000396 | 0.000469 | 0.001026 |
| mp_transform_second.test | RUN | 0.145101 | 1.084297 | 0.552326 | 0.001215 | 0.001125 | 0.000994 |
| mp_transform_second_2.test | RUN | 0.012426 | 0.028713 | 0.040979 | 0.000468 | 0.000524 | 0.000999 |
| mp_transform_third.test | RUN | 0.135548 | 0.822482 | 0.496706 | 0.001141 | 0.001354 | 0.001078 |
| mp_transform_third_2.test | RUN | 0.011305 | 0.028167 | 0.041037 | 0.000491 | 0.000406 | 0.001028 |
| mp_list_v.test | RUN | 0.012106 | 0.029043 | 0.039797 | 0.000508 | 0.000395 | 0.001019 |
| mp_rename_v.test | RUN | 0.011578 | 0.028696 | 0.040470 | 0.000476 | 0.000461 | 0.001041 |
| mp_is_value_list.test | RUN | 0.125938 | 0.322218 | 0.410387 | 0.001319 | 0.001296 | 0.001074 |
| mp_transform.test | RUN | 0.357166 | 2.679244 | 1.323032 | 0.001139 | 0.001342 | 0.001189 |
| mp_transform_2.test | RUN | 0.121129 | 0.281160 | 0.374608 | 0.001178 | 0.001246 | 0.001041 |
| mp_transform_q.test | RUN | 0.344027 | 2.558199 | 1.284186 | 0.001251 | 0.001358 | 0.001060 |
| mp_transform_q_2.test | RUN | 0.316209 | 0.799157 | 1.614008 | 0.001204 | 0.001188 | 0.001079 |
| mp_transform_sf.test | RUN | 0.139039 | 0.442423 | 0.454109 | 0.001246 | 0.001240 | 0.001208 |
| mp_transform_if.test | RUN | 0.171565 | 1.275154 | 0.694276 | 0.001235 | 0.001176 | 0.001208 |
| mp_transform_if_q.test | RUN | 0.169472 | 1.274993 | 0.688094 | 0.001134 | 0.001194 | 0.001107 |
| mp_filter.test | RUN | 0.149390 | 0.739151 | 0.520492 | 0.001119 | 0.001290 | 0.001169 |
| mp_fill.test | RUN | 0.148752 | 0.555263 | 0.498687 | 0.001222 | 0.001326 | 0.001101 |
| mp_fill_2.test | RUN | 0.020618 | 0.045089 | 0.068140 | 0.000468 | 0.000526 | 0.000986 |
| mp_count.test | RUN | 0.299593 | 1.361107 | 0.780144 | 0.001088 | 0.001490 | 0.001098 |
| mp_count_if.test | RUN | 0.303976 | 1.371028 | 0.838159 | 0.001099 | 0.001141 | 0.001084 |
| mp_count_if_q.test | RUN | 0.144545 | 0.899532 | 0.489051 | 0.001046 | 0.001105 | 0.001107 |
| mp_contains.test | RUN | 0.137316 | 0.538021 | 0.451359 | 0.001374 | 0.001281 | 0.001059 |
| mp_starts_with.test | RUN | 0.138876 | 0.530017 | 0.458068 | 0.001159 | 0.001181 | 0.001047 |
| mp_starts_with_sf.test | RUN | 0.136421 | 0.450038 | 0.446448 | 0.001154 | 0.001222 | 0.001066 |
| mp_repeat.test | RUN | 0.191563 | 2.253846 | 0.896626 | 0.001228 | 0.001490 | 0.001018 |
| mp_repeat_2.test | RUN | 0.021632 | 0.045770 | 0.067886 | 0.000488 | 0.000490 | 0.001033 |
| mp_repeat_3.test | RUN | 0.181616 | 0.278742 | 0.431073 | 0.001242 | 0.001214 | 0.001236 |
| mp_product.test | RUN | 0.164945 | 1.368027 | 0.630285 | 0.001117 | 0.001282 | 0.001058 |
| mp_drop.test | RUN | 0.174310 | 1.703679 | 0.744373 | 0.001106 | 0.001268 | 0.001124 |
| mp_drop_2.test | RUN | 0.021768 | 0.046150 | 0.069722 | 0.000485 | 0.000501 | 0.000976 |
| mp_iota.test | RUN | 0.169462 | 1.437038 | 0.650080 | 0.001389 | 0.001215 | 0.001126 |
| mp_iota_2.test | RUN | 0.179048 | 1.734577 | 0.757239 | 0.001178 | 0.001312 | 0.001209 |
| mp_at.test | RUN | 0.148742 | 0.739322 | 0.504649 | 0.001174 | 0.001162 | 0.001128 |
| mp_at_2.test | RUN | 0.021407 | 0.046005 | 0.069673 | 0.000492 | 0.000507 | 0.001023 |
| mp_at_sf.test | RUN | 0.139395 | 0.454837 | 0.447634 | 0.001321 | 0.001299 | 0.001178 |
| mp_take.test | RUN | 0.236054 | 2.226239 | 0.898116 | 0.001186 | 0.001201 | 0.001149 |
| mp_take_2.test | RUN | 0.020917 | 0.045732 | 0.067179 | 0.000454 | 0.000485 | 0.001110 |
| mp_slice.test | RUN | 0.307210 | 2.292610 | 1.141987 | 0.001260 | 0.001273 | 0.001080 |
| mp_slice_2.test | RUN | 0.021502 | 0.046205 | 0.068752 | 0.000455 | 0.000456 | 0.001071 |
| mp_replace.test | RUN | 0.168106 | 1.144516 | 0.715771 | 0.001148 | 0.001185 | 0.001066 |
| mp_replace_if.test | RUN | 0.163646 | 1.002939 | 0.655892 | 0.001234 | 0.001226 | 0.001040 |
| mp_replace_if_q.test | RUN | 0.160963 | 1.015176 | 0.672228 | 0.001210 | 0.001332 | 0.001095 |
| mp_copy_if.test | RUN | 0.166746 | 1.429483 | 0.631440 | 0.001173 | 0.001320 | 0.001183 |
| mp_copy_if_q.test | RUN | 0.169961 | 1.413271 | 0.633552 | 0.001190 | 0.001310 | 0.001020 |
| mp_remove.test | RUN | 0.164207 | 0.951545 | 0.654882 | 0.001229 | 0.001282 | 0.001024 |
| mp_remove_if.test | RUN | 0.176432 | 1.498197 | 0.671003 | 0.001205 | 0.001256 | 0.001013 |
| mp_remove_if_q.test | RUN | 0.173318 | 1.509935 | 0.672516 | 0.001131 | 0.001216 | 0.000986 |
| mp_partition.test | RUN | 0.170553 | 1.418700 | 0.726140 | 0.001100 | 0.001361 | 0.001078 |
| mp_partition_q.test | RUN | 0.173592 | 1.416516 | 0.727693 | 0.001226 | 0.001344 | 0.001039 |
| mp_sort.test | RUN | 0.162328 | 1.007644 | 0.625873 | 0.001216 | 0.001325 | 0.001108 |
| mp_sort_q.test | RUN | 0.165775 | 1.003228 | 0.623921 | 0.001503 | 0.001289 | 0.001079 |
| mp_find.test | RUN | 0.161483 | 1.080140 | 0.540107 | 0.001230 | 0.001159 | 0.001080 |
| mp_find_if.test | RUN | 0.151050 | 0.987894 | 0.518784 | 0.001198 | 0.001208 | 0.001037 |
| mp_find_if_q.test | RUN | 0.168376 | 1.122865 | 0.628775 | 0.001246 | 0.001289 | 0.001131 |
| mp_reverse.test | RUN | 0.354540 | 3.006900 | 1.269501 | 0.001067 | 0.001356 | 0.001129 |
| mp_fold.test | RUN | 0.618594 | 2.327478 | 3.174549 | 0.001203 | 0.001259 | 0.001029 |
| mp_fold_q.test | RUN | 0.158290 | 1.000144 | 0.597992 | 0.001360 | 0.001156 | 0.001169 |
| mp_fold_q_sf.test | RUN | 0.138267 | 0.459286 | 0.465731 | 0.001147 | 0.001177 | 0.001150 |
| mp_reverse_fold.test | RUN | 0.307596 | 2.219120 | 0.881505 | 0.001198 | 0.001196 | 0.001032 |
| mp_reverse_fold_q.test | RUN | 0.160655 | 1.213874 | 0.642759 | 0.001210 | 0.001286 | 0.000999 |
| mp_unique.test | RUN | 0.159569 | 1.095198 | 0.623080 | 0.000939 | 0.001129 | 0.001154 |
| mp_unique_if.test | RUN | 0.310777 | 2.326876 | 1.000242 | 0.001211 | 0.001254 | 0.001036 |
| mp_unique_if_q.test | RUN | 0.281673 | 2.304917 | 0.796667 | 0.001219 | 0.001225 | 0.001213 |
| mp_all_of.test | RUN | 0.437732 | 1.209016 | 1.040838 | 0.001231 | 0.001242 | 0.001083 |
| mp_all_of_q.test | RUN | 0.141611 | 0.525722 | 0.452884 | 0.001361 | 0.001238 | 0.001075 |
| mp_any_of.test | RUN | 0.438571 | 1.271238 | 1.039197 | 0.001147 | 0.001219 | 0.001039 |
| mp_any_of_q.test | RUN | 0.142324 | 0.535816 | 0.445034 | 0.001265 | 0.001405 | 0.001070 |
| mp_none_of.test | RUN | 0.441597 | 1.251622 | 1.034617 | 0.001338 | 0.001181 | 0.001022 |
| mp_none_of_q.test | RUN | 0.138645 | 0.539375 | 0.443821 | 0.001143 | 0.001280 | 0.001101 |
| mp_replace_at.test | RUN | 0.167273 | 1.104599 | 0.700316 | 0.001128 | 0.001218 | 0.001058 |
| mp_replace_at_c.test | RUN | 0.172718 | 1.101768 | 0.695682 | 0.001069 | 0.001206 | 0.001032 |
| mp_for_each.test | RUN | 0.168163 | 0.716729 | 0.705836 | 0.001117 | 0.001306 | 0.001024 |
| mp_insert.test | RUN | 0.293397 | 2.283622 | 1.032716 | 0.001125 | 0.001207 | 0.001036 |
| mp_insert_2.test | RUN | 0.021839 | 0.046578 | 0.069238 | 0.000457 | 0.000454 | 0.001009 |
| mp_erase.test | RUN | 0.324569 | 2.422730 | 1.181977 | 0.001247 | 0.001272 | 0.001168 |
| mp_erase_2.test | RUN | 0.021650 | 0.043224 | 0.067130 | 0.000485 | 0.000479 | 0.000977 |
| mp_with_index.test | RUN | 0.414049 | 4.871832 | 2.588422 | 0.001686 | 0.001577 | 0.001317 |
| mp_with_index_cx.test | RUN | 0.002594 | 0.013769 | 0.018220 | 0.000489 | 0.000534 | 0.001001 |
| mp_from_sequence.test | RUN | 0.168224 | 1.258742 | 0.667053 | 0.001303 | 0.001214 | 0.001040 |
| mp_from_sequence_2.test | RUN | 0.177612 | 1.477010 | 0.742884 | 0.001140 | 0.001284 | 0.001026 |
| mp_from_sequence_3.test | RUN | 0.144219 | 0.639608 | 0.520705 | 0.001193 | 0.001169 | 0.000923 |
| mp_min_element.test | RUN | 0.144773 | 0.595131 | 0.481202 | 0.001266 | 0.001284 | 0.000998 |
| mp_min_element_2.test | RUN | 0.020921 | 0.045290 | 0.066793 | 0.000501 | 0.000492 | 0.000973 |
| mp_min_element_q.test | RUN | 0.141263 | 0.584039 | 0.491658 | 0.001298 | 0.001165 | 0.000965 |
| mp_min_element_q_2.test | RUN | 0.022406 | 0.046567 | 0.064058 | 0.000454 | 0.000482 | 0.001125 |
| mp_max_element.test | RUN | 0.142619 | 0.583028 | 0.486334 | 0.001214 | 0.001182 | 0.000997 |
| mp_max_element_2.test | RUN | 0.021581 | 0.047172 | 0.067650 | 0.000460 | 0.000528 | 0.000990 |
| mp_max_element_q.test | RUN | 0.145897 | 0.581077 | 0.467395 | 0.001272 | 0.001250 | 0.001040 |
| mp_max_element_q_2.test | RUN | 0.020413 | 0.046572 | 0.063880 | 0.000399 | 0.000508 | 0.001035 |
| mp_nth_element.test | RUN | 0.159524 | 0.839436 | 0.574205 | 0.001348 | 0.001189 | 0.000980 |
| mp_nth_element_q.test | RUN | 0.157405 | 0.835991 | 0.590538 | 0.001228 | 0.001178 | 0.001011 |
| mp_back.test | RUN | 0.154392 | 0.675209 | 0.558993 | 0.001076 | 0.001118 | 0.001024 |
| mp_back_2.test | RUN | 0.021211 | 0.045570 | 0.068187 | 0.000385 | 0.000477 | 0.000991 |
| mp_pop_back.test | RUN | 0.491534 | 4.650498 | 1.202537 | 0.001207 | 0.001246 | 0.001007 |
| mp_pop_back_2.test | RUN | 0.021485 | 0.044930 | 0.064103 | 0.000459 | 0.000550 | 0.000895 |
| mp_flatten.test | RUN | 0.180839 | 1.631960 | 0.795123 | 0.001301 | 0.001212 | 0.000932 |
| mp_rotate_left.test | RUN | 0.179228 | 1.772122 | 0.777441 | 0.001199 | 0.001130 | 0.001064 |
| mp_rotate_right.test | RUN | 0.185303 | 1.753269 | 0.779442 | 0.001357 | 0.001224 | 0.000943 |
| mp_power_set.test | RUN | 0.178950 | 1.676413 | 0.789731 | 0.001176 | 0.001278 | 0.001139 |
| mp_partial_sum.test | RUN | 0.271771 | 2.269788 | 0.904173 | 0.001182 | 0.001429 | 0.001038 |
| mp_iterate.test | RUN | 0.158245 | 0.660503 | 0.611316 | 0.001206 | 0.001233 | 0.001103 |
| mp_pairwise_fold.test | RUN | 0.182597 | 1.543067 | 0.799520 | 0.001264 | 0.001257 | 0.001027 |
| mp_pairwise_fold_q.test | RUN | 0.143498 | 0.439884 | 0.445572 | 0.001136 | 0.001334 | 0.001011 |
| mp_sliding_fold.test | RUN | 0.404842 | 3.008095 | 1.512602 | 0.001310 | 0.001252 | 0.001045 |
| mp_sliding_fold_q.test | RUN | 0.399917 | 3.004929 | 1.502988 | 0.001247 | 0.001393 | 0.001000 |
| mp_intersperse.test | RUN | 0.169348 | 1.099319 | 0.695040 | 0.001215 | 0.001242 | 0.001105 |
| mp_split.test | RUN | 0.274312 | 2.132073 | 0.961498 | 0.001208 | 0.001271 | 0.001056 |
| mp_join.test | RUN | 0.193375 | 1.773129 | 0.866541 | 0.001146 | 0.001268 | 0.001067 |
| integral.test | RUN | 0.143618 | 0.783613 | 0.511762 | 0.001208 | 0.001205 | 0.001003 |
| mp_value.test | RUN | 0.009403 | 0.025171 | 0.032029 | 0.000445 | 0.000503 | 0.000983 |
| mp_identity.test | RUN | 0.141814 | 0.718894 | 0.483245 | 0.001207 | 0.001252 | 0.000988 |
| mp_inherit.test | RUN | 0.135635 | 0.505342 | 0.451361 | 0.001168 | 0.001251 | 0.001033 |
| mp_if.test | RUN | 0.136788 | 0.576740 | 0.455920 | 0.001167 | 0.001289 | 0.001032 |
| mp_if_sf.test | RUN | 0.127461 | 0.427224 | 0.406911 | 0.001169 | 0.001180 | 0.000983 |
| mp_eval_if.test | RUN | 0.141743 | 0.624594 | 0.462628 | 0.001196 | 0.001189 | 0.001034 |
| mp_eval_if_sf.test | RUN | 0.132050 | 0.437336 | 0.428297 | 0.001135 | 0.001258 | 0.001007 |
| mp_valid.test | RUN | 0.133172 | 0.447488 | 0.430133 | 0.001109 | 0.001129 | 0.001017 |
| mp_defer.test | RUN | 0.139804 | 0.755413 | 0.516082 | 0.001234 | 0.001188 | 0.001056 |
| mp_quote.test | RUN | 0.147076 | 0.755549 | 0.540410 | 0.001250 | 0.001408 | 0.001072 |
| mp_invoke_q.test | RUN | 0.152314 | 0.999207 | 0.574941 | 0.001483 | 0.001288 | 0.001017 |
| mp_invoke_q_sf.test | RUN | 0.128531 | 0.441450 | 0.416361 | 0.001281 | 0.001275 | 0.000988 |
| mp_quote_trait.test | RUN | 0.142299 | 0.842113 | 0.519748 | 0.001166 | 0.001265 | 0.001099 |
| mp_cond.test | RUN | 0.135400 | 0.510788 | 0.450480 | 0.001157 | 0.001216 | 0.000999 |
| mp_cond_sf.test | RUN | 0.132490 | 0.440591 | 0.408747 | 0.001247 | 0.001171 | 0.001061 |
| mp_not_fn.test | RUN | 0.129646 | 0.435218 | 0.413069 | 0.001186 | 0.001348 | 0.001012 |
| mp_eval_if_not.test | RUN | 0.141415 | 0.627266 | 0.474687 | 0.001197 | 0.001183 | 0.001107 |
| mp_eval_or.test | RUN | 0.128602 | 0.329804 | 0.442794 | 0.001215 | 0.001300 | 0.000992 |
| mp_compose.test | RUN | 0.151981 | 1.043943 | 0.553778 | 0.001130 | 0.001236 | 0.000934 |
| mp_valid_and_true.test | RUN | 0.131920 | 0.524884 | 0.439111 | 0.001138 | 0.001432 | 0.001079 |
| mp_compose_sf.test | COMPILE | 0.031053 | 0.060188 | 0.094073 | — | — | — |
| integer_sequence.test | RUN | 0.160036 | 1.025014 | 0.649470 | 0.001116 | 0.001210 | 0.000973 |
| tuple_for_each.test | RUN | 0.134243 | 0.368423 | 0.456424 | 0.001141 | 0.001206 | 0.001095 |
| tuple_for_each_cx.test | COMPILE | 0.023457 | 0.051102 | 0.073450 | — | — | — |
| tuple_apply.test | RUN | 0.137661 | 0.368924 | 0.449077 | 0.001163 | 0.001174 | 0.001053 |
| tuple_apply_cx.test | COMPILE | 0.034971 | 0.074456 | 0.102925 | — | — | — |
| construct_from_tuple.test | RUN | 0.138692 | 0.403255 | 0.444254 | 0.001183 | 0.001326 | 0.001000 |
| construct_from_tuple_cx.test | COMPILE | 0.036029 | 0.074068 | 0.099668 | — | — | — |
| tuple_transform.test | RUN | 0.219534 | 0.812625 | 0.878706 | 0.001275 | 0.001116 | 0.000966 |
| tuple_transform_2.test | RUN | 0.188194 | 0.586318 | 0.782152 | 0.001132 | 0.001173 | 0.001010 |
| tuple_transform_cx.test | COMPILE | 0.032152 | 0.072610 | 0.100925 | — | — | — |
| mp_set_contains.test | RUN | 0.137992 | 0.532703 | 0.463072 | 0.001235 | 0.001293 | 0.001030 |
| mp_set_push_back.test | RUN | 0.178492 | 1.685032 | 0.796069 | 0.001164 | 0.001246 | 0.001062 |
| mp_set_push_front.test | RUN | 0.260019 | 2.022052 | 0.922714 | 0.001167 | 0.001391 | 0.001014 |
| mp_is_set.test | RUN | 0.138960 | 0.532701 | 0.463553 | 0.001073 | 0.001282 | 0.001037 |
| mp_set_union.test | RUN | 0.174435 | 1.424510 | 0.753546 | 0.001274 | 0.001255 | 0.000988 |
| mp_set_union_sf.test | RUN | 0.133543 | 0.428935 | 0.423158 | 0.001170 | 0.001214 | 0.001013 |
| mp_set_difference.test | RUN | 0.159761 | 1.108265 | 0.630804 | 0.001359 | 0.001310 | 0.001101 |
| mp_set_difference_sf.test | RUN | 0.132593 | 0.425482 | 0.414492 | 0.001125 | 0.001281 | 0.001065 |
| mp_set_intersection.test | RUN | 0.157452 | 1.103163 | 0.621301 | 0.001316 | 0.001309 | 0.001060 |
| mp_set_intersection_sf.test | RUN | 0.133649 | 0.424412 | 0.418978 | 0.001099 | 0.001370 | 0.001113 |
| mp_all.test | RUN | 0.133681 | 0.527029 | 0.456237 | 0.001198 | 0.001553 | 0.001066 |
| mp_all_2.test | RUN | 0.439045 | 1.160545 | 1.027428 | 0.001195 | 0.002002 | 0.001021 |
| mp_and.test | RUN | 0.137491 | 0.520588 | 0.448520 | 0.001352 | 0.001427 | 0.001043 |
| mp_any.test | RUN | 0.138757 | 0.532476 | 0.418374 | 0.001200 | 0.001217 | 0.001012 |
| mp_any_2.test | RUN | 0.434778 | 1.164013 | 1.021143 | 0.001103 | 0.001191 | 0.001128 |
| mp_or.test | RUN | 0.138993 | 0.528594 | 0.471514 | 0.001250 | 0.001298 | 0.001045 |
| mp_same.test | RUN | 0.290858 | 0.893000 | 0.722922 | 0.001102 | 0.001394 | 0.001079 |
| mp_plus.test | RUN | 0.140355 | 0.633449 | 0.480478 | 0.001152 | 0.001234 | 0.000933 |
| mp_less.test | RUN | 0.138822 | 0.517127 | 0.440077 | 0.001167 | 0.001223 | 0.001031 |
| mp_min.test | RUN | 0.135075 | 0.490607 | 0.445213 | 0.001346 | 0.001374 | 0.000934 |
| mp_max.test | RUN | 0.140188 | 0.543339 | 0.449585 | 0.001168 | 0.001192 | 0.001067 |
| mp_similar.test | RUN | 0.136017 | 0.525878 | 0.450991 | 0.001196 | 0.001147 | 0.000964 |
| mp_map_find.test | RUN | 0.160944 | 0.978905 | 0.607849 | 0.001275 | 0.001214 | 0.001010 |
| mp_map_find_2.test | RUN | 0.149104 | 0.375099 | 0.505188 | 0.001403 | 0.001154 | 0.000952 |
| mp_map_find_3.test | RUN | 0.149737 | 0.373115 | 0.506947 | 0.001280 | 0.001070 | 0.000994 |
| mp_map_find_4.test | RUN | 0.141556 | 0.344381 | 0.463120 | 0.001142 | 0.001200 | 0.001019 |
| mp_map_contains.test | RUN | 0.147046 | 0.546245 | 0.465777 | 0.001296 | 0.001275 | 0.001023 |
| mp_map_insert.test | RUN | 0.188310 | 1.889446 | 0.841927 | 0.001408 | 0.001317 | 0.001066 |
| mp_map_replace.test | RUN | 0.281390 | 2.136913 | 1.011173 | 0.001228 | 0.001289 | 0.001023 |
| mp_map_erase.test | RUN | 0.183307 | 1.580264 | 0.819101 | 0.001225 | 0.001380 | 0.001159 |
| mp_map_update.test | RUN | 0.161845 | 1.026397 | 0.630987 | 0.001156 | 0.001316 | 0.001052 |
| mp_map_update_q.test | RUN | 0.161567 | 1.019800 | 0.629635 | 0.001367 | 0.001344 | 0.001011 |
| mp_map_keys.test | RUN | 0.159738 | 0.916762 | 0.612661 | 0.001263 | 0.001217 | 0.001138 |
| mp_is_map.test | RUN | 0.145812 | 0.547630 | 0.485187 | 0.001239 | 0.001206 | 0.000941 |
| mp_bind.test | RUN | 0.177084 | 1.668080 | 0.741677 | 0.001328 | 0.001232 | 0.001034 |
| mp_bind_q.test | RUN | 0.157831 | 1.030719 | 0.601565 | 0.001328 | 0.001305 | 0.001082 |
| mp_bind_front.test | RUN | 0.154768 | 1.105515 | 0.585714 | 0.001118 | 0.001165 | 0.001126 |
| mp_bind_back.test | RUN | 0.154560 | 1.109831 | 0.572884 | 0.001189 | 0.001104 | 0.000931 |
| mp_lambda.test | RUN | 0.402853 | 3.344803 | 1.567019 | 0.001108 | 0.000888 | 0.001042 |
| mpl.test | RUN | 0.329134 | 0.857227 | 1.229177 | 0.001089 | 0.001206 | 0.001015 |
| mpl_list.test | RUN | 0.172890 | 0.654909 | 0.558996 | 0.001268 | 0.001318 | 0.001020 |
| mpl_tuple.test | RUN | 0.174013 | 0.658238 | 0.556391 | 0.001086 | 0.001175 | 0.000927 |
| version.test | RUN | 0.084491 | 0.232578 | 0.286088 | 0.001239 | 0.001334 | 0.001129 |
| mp11_version.test | RUN | 0.104468 | 0.267813 | 0.334219 | 0.001196 | 0.001177 | 0.001265 |
| list_version.test | RUN | 0.090925 | 0.233052 | 0.287190 | 0.001134 | 0.001198 | 0.001076 |
| algorithm_version.test | RUN | 0.099823 | 0.252512 | 0.310940 | 0.001176 | 0.001198 | 0.000954 |
| integral_version.test | RUN | 0.088746 | 0.230720 | 0.282629 | 0.001354 | 0.001176 | 0.001026 |
| utility_version.test | RUN | 0.088133 | 0.231771 | 0.282270 | 0.001126 | 0.001141 | 0.001018 |
| function_version.test | RUN | 0.091500 | 0.237520 | 0.291654 | 0.001144 | 0.001355 | 0.001113 |
| map_version.test | RUN | 0.101895 | 0.251217 | 0.314035 | 0.001089 | 0.001089 | 0.001080 |
| set_version.test | RUN | 0.089429 | 0.240558 | 0.295319 | 0.001503 | 0.001124 | 0.001097 |
| bind_version.test | RUN | 0.100168 | 0.251932 | 0.308176 | 0.001119 | 0.001154 | 0.000989 |
| integer_sequence_version.test | RUN | 0.087832 | 0.232937 | 0.282134 | 0.001214 | 0.001178 | 0.000766 |
| tuple_version.test | RUN | 0.102344 | 0.249477 | 0.212874 | 0.000885 | 0.000803 | 0.000780 |
| mpl_version.test | RUN | 0.069509 | 0.173662 | 0.303462 | 0.000847 | 0.000940 | 0.000732 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.010× | 1.014×, 1.006× | 0.991× |
| clang | 1.097× | 1.092×, 1.101× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000726s | 0.000698s | 0.000735s | byte equality observed |
| bind_version.test | 10 | 0.000733s | 0.000699s | 0.000718s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000736s | 0.000713s | 0.000715s | byte equality observed |
| function_version.test | 10 | 0.000727s | 0.000695s | 0.000713s | byte equality observed |
| integer_sequence.test | 10 | 0.000709s | 0.000704s | 0.000716s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000723s | 0.000706s | 0.000729s | byte equality observed |
| integral.test | 10 | 0.000735s | 0.000709s | 0.000718s | byte equality observed |
| integral_version.test | 10 | 0.000731s | 0.000697s | 0.000709s | byte equality observed |
| list_version.test | 10 | 0.000732s | 0.000730s | 0.000707s | byte equality observed |
| map_version.test | 10 | 0.000719s | 0.000728s | 0.000725s | byte equality observed |
| mp11_version.test | 10 | 0.000723s | 0.000720s | 0.000738s | byte equality observed |
| mp_all.test | 10 | 0.000724s | 0.000726s | 0.000748s | byte equality observed |
| mp_all_2.test | 10 | 0.000729s | 0.000721s | 0.000780s | byte equality observed |
| mp_all_of.test | 10 | 0.000729s | 0.000725s | 0.000798s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000730s | 0.000726s | 0.000821s | byte equality observed |
| mp_and.test | 10 | 0.000736s | 0.000720s | 0.000798s | byte equality observed |
| mp_any.test | 10 | 0.000717s | 0.000711s | 0.000812s | byte equality observed |
| mp_any_2.test | 10 | 0.000720s | 0.000725s | 0.000793s | byte equality observed |
| mp_any_of.test | 10 | 0.000726s | 0.000736s | 0.000783s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000732s | 0.000734s | 0.000790s | byte equality observed |
| mp_append.test | 10 | 0.000737s | 0.000716s | 0.000812s | byte equality observed |
| mp_append_2.test | 10 | 0.000730s | 0.000735s | 0.000796s | byte equality observed |
| mp_append_3.test | 10 | 0.000343s | 0.000342s | 0.000795s | byte equality observed |
| mp_append_sf.test | 10 | 0.000720s | 0.000734s | 0.000786s | byte equality observed |
| mp_apply_q.test | 10 | 0.000728s | 0.000733s | 0.000797s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000712s | 0.000711s | 0.000792s | byte equality observed |
| mp_assign.test | 10 | 0.000722s | 0.000723s | 0.000803s | byte equality observed |
| mp_assign_2.test | 10 | 0.000338s | 0.000341s | 0.000788s | byte equality observed |
| mp_at.test | 10 | 0.000726s | 0.000745s | 0.000754s | byte equality observed |
| mp_at_2.test | 10 | 0.000344s | 0.000348s | 0.000761s | byte equality observed |
| mp_at_sf.test | 10 | 0.000730s | 0.000736s | 0.000796s | byte equality observed |
| mp_back.test | 10 | 0.000757s | 0.000767s | 0.000790s | byte equality observed |
| mp_back_2.test | 10 | 0.000353s | 0.000371s | 0.000738s | byte equality observed |
| mp_bind.test | 10 | 0.000773s | 0.000784s | 0.000775s | byte equality observed |
| mp_bind_back.test | 10 | 0.000782s | 0.000783s | 0.000772s | byte equality observed |
| mp_bind_front.test | 10 | 0.000799s | 0.000821s | 0.000787s | byte equality observed |
| mp_bind_q.test | 10 | 0.000787s | 0.000809s | 0.000818s | byte equality observed |
| mp_clear.test | 10 | 0.000789s | 0.000787s | 0.000820s | byte equality observed |
| mp_clear_2.test | 10 | 0.000364s | 0.000359s | 0.000752s | byte equality observed |
| mp_compose.test | 10 | 0.000778s | 0.000805s | 0.000801s | byte equality observed |
| mp_cond.test | 10 | 0.000760s | 0.000827s | 0.000808s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000800s | 0.000830s | 0.000788s | byte equality observed |
| mp_contains.test | 10 | 0.000805s | 0.000824s | 0.000793s | byte equality observed |
| mp_copy_if.test | 10 | 0.000787s | 0.000795s | 0.000752s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000804s | 0.000782s | 0.000794s | byte equality observed |
| mp_count.test | 10 | 0.000786s | 0.000820s | 0.000781s | byte equality observed |
| mp_count_if.test | 10 | 0.000772s | 0.000803s | 0.000795s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000773s | 0.000819s | 0.000782s | byte equality observed |
| mp_defer.test | 10 | 0.000798s | 0.000791s | 0.000809s | byte equality observed |
| mp_drop.test | 10 | 0.000788s | 0.000779s | 0.000787s | byte equality observed |
| mp_drop_2.test | 10 | 0.000362s | 0.000366s | 0.000778s | byte equality observed |
| mp_empty.test | 10 | 0.000783s | 0.000782s | 0.000785s | byte equality observed |
| mp_empty_2.test | 10 | 0.000363s | 0.000359s | 0.000802s | byte equality observed |
| mp_erase.test | 10 | 0.000797s | 0.000787s | 0.000804s | byte equality observed |
| mp_erase_2.test | 10 | 0.000360s | 0.000359s | 0.000786s | byte equality observed |
| mp_eval_if.test | 10 | 0.000799s | 0.000818s | 0.000777s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000759s | 0.000799s | 0.000787s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000788s | 0.000792s | 0.000785s | byte equality observed |
| mp_eval_or.test | 10 | 0.000795s | 0.000809s | 0.000789s | byte equality observed |
| mp_fill.test | 10 | 0.000777s | 0.000799s | 0.000800s | byte equality observed |
| mp_fill_2.test | 10 | 0.000365s | 0.000355s | 0.000772s | byte equality observed |
| mp_filter.test | 10 | 0.000799s | 0.000789s | 0.000749s | byte equality observed |
| mp_find.test | 10 | 0.000784s | 0.000786s | 0.000786s | byte equality observed |
| mp_find_if.test | 10 | 0.000817s | 0.000814s | 0.000786s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000805s | 0.000817s | 0.000784s | byte equality observed |
| mp_flatten.test | 10 | 0.000801s | 0.000806s | 0.000796s | byte equality observed |
| mp_fold.test | 10 | 0.000804s | 0.000822s | 0.000788s | byte equality observed |
| mp_fold_q.test | 10 | 0.000790s | 0.000786s | 0.000797s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000806s | 0.000785s | 0.000774s | byte equality observed |
| mp_for_each.test | 10 | 0.000780s | 0.000759s | 0.000788s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000795s | 0.000801s | 0.000805s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000803s | 0.000799s | 0.000788s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000789s | 0.000795s | 0.000795s | byte equality observed |
| mp_front.test | 10 | 0.000783s | 0.000804s | 0.000781s | byte equality observed |
| mp_front_2.test | 10 | 0.000364s | 0.000364s | 0.000758s | byte equality observed |
| mp_identity.test | 10 | 0.000756s | 0.000801s | 0.000792s | byte equality observed |
| mp_if.test | 10 | 0.000789s | 0.000825s | 0.000811s | byte equality observed |
| mp_if_sf.test | 10 | 0.000766s | 0.000797s | 0.000775s | byte equality observed |
| mp_inherit.test | 10 | 0.000787s | 0.000819s | 0.000761s | byte equality observed |
| mp_insert.test | 10 | 0.000803s | 0.000789s | 0.000776s | byte equality observed |
| mp_insert_2.test | 10 | 0.000361s | 0.000360s | 0.000747s | byte equality observed |
| mp_intersperse.test | 10 | 0.000768s | 0.000804s | 0.000777s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000765s | 0.000818s | 0.000805s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000778s | 0.000761s | 0.000812s | byte equality observed |
| mp_iota.test | 10 | 0.000786s | 0.000805s | 0.000790s | byte equality observed |
| mp_iota_2.test | 10 | 0.000810s | 0.000793s | 0.000778s | byte equality observed |
| mp_is_list.test | 10 | 0.000801s | 0.000804s | 0.000788s | byte equality observed |
| mp_is_map.test | 10 | 0.000777s | 0.000785s | 0.000782s | byte equality observed |
| mp_is_set.test | 10 | 0.000809s | 0.000812s | 0.000786s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000781s | 0.000786s | 0.000811s | byte equality observed |
| mp_iterate.test | 10 | 0.000799s | 0.000799s | 0.000798s | byte equality observed |
| mp_join.test | 10 | 0.000779s | 0.000820s | 0.000802s | byte equality observed |
| mp_lambda.test | 10 | 0.000795s | 0.000797s | 0.000786s | byte equality observed |
| mp_less.test | 10 | 0.000786s | 0.000784s | 0.000788s | byte equality observed |
| mp_list_c.test | 10 | 0.000786s | 0.000785s | 0.000798s | byte equality observed |
| mp_list_v.test | 10 | 0.000357s | 0.000361s | 0.000751s | byte equality observed |
| mp_map_contains.test | 10 | 0.000765s | 0.000813s | 0.000768s | byte equality observed |
| mp_map_erase.test | 10 | 0.000781s | 0.000827s | 0.000778s | byte equality observed |
| mp_map_find.test | 10 | 0.000804s | 0.000773s | 0.000801s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000782s | 0.000765s | 0.000818s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000786s | 0.000793s | 0.000813s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000796s | 0.000780s | 0.000824s | byte equality observed |
| mp_map_insert.test | 10 | 0.000795s | 0.000808s | 0.000812s | byte equality observed |
| mp_map_keys.test | 10 | 0.000788s | 0.000816s | 0.000773s | byte equality observed |
| mp_map_replace.test | 10 | 0.000790s | 0.000806s | 0.000797s | byte equality observed |
| mp_map_update.test | 10 | 0.000782s | 0.000800s | 0.000762s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000795s | 0.000807s | 0.000778s | byte equality observed |
| mp_max.test | 10 | 0.000798s | 0.000825s | 0.000788s | byte equality observed |
| mp_max_element.test | 10 | 0.000770s | 0.000788s | 0.000807s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000356s | 0.000361s | 0.000762s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000784s | 0.000782s | 0.000763s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000354s | 0.000363s | 0.000768s | byte equality observed |
| mp_min.test | 10 | 0.000785s | 0.000784s | 0.000771s | byte equality observed |
| mp_min_element.test | 10 | 0.000791s | 0.000781s | 0.000786s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000358s | 0.000359s | 0.000748s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000770s | 0.000803s | 0.000783s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000352s | 0.000348s | 0.000777s | byte equality observed |
| mp_none_of.test | 10 | 0.000796s | 0.000801s | 0.000756s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000795s | 0.000786s | 0.000761s | byte equality observed |
| mp_not_fn.test | 10 | 0.000786s | 0.000808s | 0.000788s | byte equality observed |
| mp_nth_element.test | 10 | 0.000794s | 0.000807s | 0.000780s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000782s | 0.000784s | 0.000790s | byte equality observed |
| mp_or.test | 10 | 0.000784s | 0.000817s | 0.000774s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000795s | 0.000815s | 0.000800s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000793s | 0.000809s | 0.000793s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000784s | 0.000816s | 0.000794s | byte equality observed |
| mp_partition.test | 10 | 0.000767s | 0.000785s | 0.000800s | byte equality observed |
| mp_partition_q.test | 10 | 0.000790s | 0.000795s | 0.000790s | byte equality observed |
| mp_plus.test | 10 | 0.000789s | 0.000807s | 0.000815s | byte equality observed |
| mp_pop_back.test | 10 | 0.000797s | 0.000789s | 0.000799s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000364s | 0.000364s | 0.000788s | byte equality observed |
| mp_pop_front.test | 10 | 0.000767s | 0.000798s | 0.000790s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000363s | 0.000371s | 0.000777s | byte equality observed |
| mp_power_set.test | 10 | 0.000785s | 0.000819s | 0.000788s | byte equality observed |
| mp_product.test | 10 | 0.000800s | 0.000814s | 0.000786s | byte equality observed |
| mp_push_back.test | 10 | 0.000768s | 0.000805s | 0.000776s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000361s | 0.000356s | 0.000788s | byte equality observed |
| mp_push_front.test | 10 | 0.000786s | 0.000799s | 0.000778s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000355s | 0.000362s | 0.000772s | byte equality observed |
| mp_quote.test | 10 | 0.000783s | 0.000791s | 0.000785s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000792s | 0.000778s | 0.000810s | byte equality observed |
| mp_remove.test | 10 | 0.000793s | 0.000785s | 0.000812s | byte equality observed |
| mp_remove_if.test | 10 | 0.000786s | 0.000763s | 0.000807s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000794s | 0.000805s | 0.000798s | byte equality observed |
| mp_rename.test | 10 | 0.000781s | 0.000802s | 0.000794s | byte equality observed |
| mp_rename_2.test | 10 | 0.000363s | 0.000360s | 0.000786s | byte equality observed |
| mp_rename_v.test | 10 | 0.000361s | 0.000350s | 0.000788s | byte equality observed |
| mp_repeat.test | 10 | 0.000781s | 0.000780s | 0.000790s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000366s | 0.000356s | 0.000773s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000808s | 0.000775s | 0.000793s | byte equality observed |
| mp_replace.test | 10 | 0.000800s | 0.000800s | 0.000782s | byte equality observed |
| mp_replace_at.test | 10 | 0.000775s | 0.000784s | 0.000759s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000778s | 0.000783s | 0.000795s | byte equality observed |
| mp_replace_front.test | 10 | 0.000782s | 0.000785s | 0.000789s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000354s | 0.000353s | 0.000801s | byte equality observed |
| mp_replace_if.test | 10 | 0.000797s | 0.000811s | 0.000820s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000777s | 0.000816s | 0.000806s | byte equality observed |
| mp_replace_second.test | 10 | 0.000781s | 0.000793s | 0.000795s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000358s | 0.000353s | 0.000760s | byte equality observed |
| mp_replace_third.test | 10 | 0.000777s | 0.000786s | 0.000774s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000363s | 0.000364s | 0.000781s | byte equality observed |
| mp_reverse.test | 10 | 0.000802s | 0.000828s | 0.000784s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000793s | 0.000805s | 0.000782s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000796s | 0.000830s | 0.000773s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000797s | 0.000815s | 0.000780s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000777s | 0.000822s | 0.000785s | byte equality observed |
| mp_same.test | 10 | 0.000797s | 0.000827s | 0.000782s | byte equality observed |
| mp_second.test | 10 | 0.000781s | 0.000770s | 0.000759s | byte equality observed |
| mp_second_2.test | 10 | 0.000354s | 0.000368s | 0.000771s | byte equality observed |
| mp_set_contains.test | 10 | 0.000794s | 0.000781s | 0.000777s | byte equality observed |
| mp_set_difference.test | 10 | 0.000799s | 0.000769s | 0.000789s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000790s | 0.000787s | 0.000821s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000808s | 0.000774s | 0.000838s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000796s | 0.000774s | 0.000818s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000790s | 0.000783s | 0.000806s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000777s | 0.000822s | 0.000763s | byte equality observed |
| mp_set_union.test | 10 | 0.000774s | 0.000784s | 0.000792s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000774s | 0.000793s | 0.000763s | byte equality observed |
| mp_similar.test | 10 | 0.000773s | 0.000780s | 0.000770s | byte equality observed |
| mp_size.test | 10 | 0.000774s | 0.000786s | 0.000769s | byte equality observed |
| mp_size_2.test | 10 | 0.000356s | 0.000361s | 0.000747s | byte equality observed |
| mp_slice.test | 10 | 0.000803s | 0.000795s | 0.000769s | byte equality observed |
| mp_slice_2.test | 10 | 0.000357s | 0.000363s | 0.000735s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000803s | 0.000820s | 0.000806s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000781s | 0.000806s | 0.000797s | byte equality observed |
| mp_sort.test | 10 | 0.000781s | 0.000839s | 0.000819s | byte equality observed |
| mp_sort_q.test | 10 | 0.000778s | 0.000813s | 0.000833s | byte equality observed |
| mp_split.test | 10 | 0.000801s | 0.000801s | 0.000778s | byte equality observed |
| mp_starts_with.test | 10 | 0.000797s | 0.000807s | 0.000805s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000815s | 0.000808s | 0.000781s | byte equality observed |
| mp_take.test | 10 | 0.000811s | 0.000826s | 0.000771s | byte equality observed |
| mp_take_2.test | 10 | 0.000360s | 0.000361s | 0.000762s | byte equality observed |
| mp_third.test | 10 | 0.000784s | 0.000797s | 0.000757s | byte equality observed |
| mp_third_2.test | 10 | 0.000371s | 0.000363s | 0.000810s | byte equality observed |
| mp_transform.test | 10 | 0.000803s | 0.000809s | 0.000762s | byte equality observed |
| mp_transform_2.test | 10 | 0.000757s | 0.000777s | 0.000748s | byte equality observed |
| mp_transform_front.test | 10 | 0.000793s | 0.000783s | 0.000755s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000354s | 0.000360s | 0.000773s | byte equality observed |
| mp_transform_if.test | 10 | 0.000783s | 0.000797s | 0.000778s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000776s | 0.000812s | 0.000819s | byte equality observed |
| mp_transform_q.test | 10 | 0.000794s | 0.000797s | 0.000793s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000781s | 0.000792s | 0.000847s | byte equality observed |
| mp_transform_second.test | 10 | 0.000785s | 0.000788s | 0.000819s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000367s | 0.000361s | 0.000748s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000783s | 0.000792s | 0.000777s | byte equality observed |
| mp_transform_third.test | 10 | 0.000789s | 0.000791s | 0.000783s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000355s | 0.000360s | 0.000750s | byte equality observed |
| mp_unique.test | 10 | 0.000784s | 0.000792s | 0.000774s | byte equality observed |
| mp_unique_if.test | 10 | 0.000788s | 0.000786s | 0.000767s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000800s | 0.000793s | 0.000778s | byte equality observed |
| mp_valid.test | 10 | 0.000770s | 0.000782s | 0.000794s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000779s | 0.000772s | 0.000785s | byte equality observed |
| mp_value.test | 10 | 0.000360s | 0.000359s | 0.000767s | byte equality observed |
| mp_with_index.test | 10 | 0.001091s | 0.001062s | 0.001008s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000357s | 0.000367s | 0.000773s | byte equality observed |
| mpl.test | 10 | 0.000788s | 0.000771s | 0.000775s | byte equality observed |
| mpl_list.test | 10 | 0.000779s | 0.000782s | 0.000758s | byte equality observed |
| mpl_tuple.test | 10 | 0.000773s | 0.000796s | 0.000786s | byte equality observed |
| mpl_version.test | 10 | 0.000784s | 0.000793s | 0.000774s | byte equality observed |
| set_version.test | 10 | 0.000805s | 0.000772s | 0.000803s | byte equality observed |
| tuple_apply.test | 10 | 0.000790s | 0.000781s | 0.000814s | byte equality observed |
| tuple_for_each.test | 10 | 0.000785s | 0.000779s | 0.000797s | byte equality observed |
| tuple_transform.test | 10 | 0.000798s | 0.000814s | 0.000791s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000786s | 0.000793s | 0.000792s | byte equality observed |
| tuple_version.test | 10 | 0.000782s | 0.000795s | 0.000803s | byte equality observed |
| utility_version.test | 10 | 0.000790s | 0.000804s | 0.000834s | byte equality observed |
| version.test | 10 | 0.000766s | 0.000778s | 0.000822s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53243962393).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
