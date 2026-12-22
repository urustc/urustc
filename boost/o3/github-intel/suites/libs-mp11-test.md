# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.030597 | 0.059321 | 0.091649 | — | — | — |
| complex_h.test | COMPILE | 0.121468 | 0.254990 | 0.348671 | — | — | — |
| mp_size.test | RUN | 0.147726 | 0.857861 | 0.483222 | 0.001237 | 0.001364 | 0.001229 |
| mp_size_2.test | RUN | 0.012573 | 0.029808 | 0.041282 | 0.000536 | 0.000522 | 0.001063 |
| mp_empty.test | RUN | 0.140212 | 0.531282 | 0.455184 | 0.001167 | 0.001360 | 0.001185 |
| mp_empty_2.test | RUN | 0.012917 | 0.030386 | 0.044025 | 0.000406 | 0.000471 | 0.000964 |
| mp_assign.test | RUN | 0.159973 | 1.135873 | 0.600462 | 0.001152 | 0.001395 | 0.001171 |
| mp_assign_2.test | RUN | 0.012652 | 0.030747 | 0.044419 | 0.000532 | 0.000522 | 0.001119 |
| mp_clear.test | RUN | 0.142057 | 0.486382 | 0.455199 | 0.001177 | 0.001212 | 0.001106 |
| mp_clear_2.test | RUN | 0.012552 | 0.029258 | 0.045012 | 0.000482 | 0.000510 | 0.001137 |
| mp_front.test | RUN | 0.147155 | 0.769122 | 0.519687 | 0.001304 | 0.001418 | 0.001242 |
| mp_front_2.test | RUN | 0.012579 | 0.029524 | 0.042744 | 0.000486 | 0.000491 | 0.001075 |
| mp_pop_front.test | RUN | 0.149143 | 0.815042 | 0.508745 | 0.001191 | 0.001217 | 0.001126 |
| mp_pop_front_2.test | RUN | 0.012984 | 0.029803 | 0.042600 | 0.000499 | 0.000556 | 0.001158 |
| mp_second.test | RUN | 0.148588 | 0.514949 | 0.491702 | 0.001227 | 0.001384 | 0.001121 |
| mp_second_2.test | RUN | 0.013048 | 0.029967 | 0.043770 | 0.000497 | 0.000542 | 0.001220 |
| mp_third.test | RUN | 0.143366 | 0.469387 | 0.462947 | 0.001215 | 0.001254 | 0.001251 |
| mp_third_2.test | RUN | 0.012556 | 0.030667 | 0.042373 | 0.000508 | 0.000519 | 0.001043 |
| mp_push_front.test | RUN | 0.190240 | 1.755253 | 0.825372 | 0.001227 | 0.001269 | 0.001217 |
| mp_push_front_2.test | RUN | 0.013079 | 0.030021 | 0.042214 | 0.000495 | 0.000579 | 0.001113 |
| mp_push_back.test | RUN | 0.191998 | 1.729388 | 0.848973 | 0.001489 | 0.001219 | 0.001192 |
| mp_push_back_2.test | RUN | 0.012482 | 0.031177 | 0.044094 | 0.000488 | 0.000550 | 0.001220 |
| mp_rename.test | RUN | 0.179317 | 1.583771 | 0.721628 | 0.001183 | 0.001194 | 0.001110 |
| mp_rename_2.test | RUN | 0.012923 | 0.031019 | 0.043876 | 0.000474 | 0.000495 | 0.001159 |
| mp_append.test | RUN | 0.185511 | 1.820478 | 0.774328 | 0.001303 | 0.001250 | 0.001105 |
| mp_append_2.test | RUN | 0.447843 | 4.076446 | 1.074234 | 0.001237 | 0.001207 | 0.001129 |
| mp_append_3.test | RUN | 0.012518 | 0.029011 | 0.043917 | 0.000614 | 0.000466 | 0.001122 |
| mp_append_sf.test | RUN | 0.135868 | 0.425550 | 0.429926 | 0.001133 | 0.001372 | 0.001185 |
| mp_replace_front.test | RUN | 0.170156 | 1.280571 | 0.629193 | 0.001418 | 0.001189 | 0.001237 |
| mp_replace_front_2.test | RUN | 0.012621 | 0.030696 | 0.044207 | 0.000528 | 0.000519 | 0.001145 |
| mp_replace_second.test | RUN | 0.164630 | 0.825457 | 0.592976 | 0.001258 | 0.001238 | 0.001203 |
| mp_replace_second_2.test | RUN | 0.012542 | 0.030788 | 0.043805 | 0.000507 | 0.000532 | 0.001076 |
| mp_replace_third.test | RUN | 0.158177 | 0.673507 | 0.538305 | 0.001148 | 0.001279 | 0.001206 |
| mp_replace_third_2.test | RUN | 0.012753 | 0.030559 | 0.044399 | 0.000576 | 0.000518 | 0.001214 |
| mp_apply_q.test | RUN | 0.178206 | 1.596235 | 0.708851 | 0.001452 | 0.001222 | 0.001053 |
| mp_apply_q_sf.test | RUN | 0.139060 | 0.448829 | 0.436345 | 0.001255 | 0.001347 | 0.001101 |
| mp_is_list.test | RUN | 0.145799 | 0.525152 | 0.446473 | 0.001269 | 0.001316 | 0.001061 |
| mp_list_c.test | RUN | 0.153583 | 0.646046 | 0.500956 | 0.001232 | 0.001407 | 0.001233 |
| mp_transform_front.test | RUN | 0.168280 | 1.275358 | 0.616930 | 0.001206 | 0.001340 | 0.001102 |
| mp_transform_front_2.test | RUN | 0.012989 | 0.029690 | 0.044279 | 0.000521 | 0.000483 | 0.001160 |
| mp_transform_second.test | RUN | 0.157232 | 1.112245 | 0.577553 | 0.001235 | 0.001255 | 0.001124 |
| mp_transform_second_2.test | RUN | 0.012454 | 0.029377 | 0.043773 | 0.000516 | 0.000576 | 0.001059 |
| mp_transform_third.test | RUN | 0.151418 | 0.834279 | 0.502944 | 0.001368 | 0.001299 | 0.001264 |
| mp_transform_third_2.test | RUN | 0.012825 | 0.029757 | 0.042357 | 0.000478 | 0.000488 | 0.000993 |
| mp_list_v.test | RUN | 0.012298 | 0.030399 | 0.037095 | 0.000493 | 0.000520 | 0.001077 |
| mp_rename_v.test | RUN | 0.013316 | 0.030538 | 0.042761 | 0.000478 | 0.000480 | 0.001137 |
| mp_is_value_list.test | RUN | 0.135807 | 0.324525 | 0.422769 | 0.001516 | 0.001191 | 0.001252 |
| mp_transform.test | RUN | 0.371510 | 2.725490 | 1.357792 | 0.001214 | 0.001377 | 0.001240 |
| mp_transform_2.test | RUN | 0.131310 | 0.296401 | 0.379679 | 0.001336 | 0.001217 | 0.001185 |
| mp_transform_q.test | RUN | 0.358170 | 2.610853 | 1.300360 | 0.001223 | 0.001271 | 0.001261 |
| mp_transform_q_2.test | RUN | 0.329235 | 0.816309 | 1.679695 | 0.001342 | 0.001275 | 0.001215 |
| mp_transform_sf.test | RUN | 0.147509 | 0.447108 | 0.459597 | 0.001261 | 0.001341 | 0.001225 |
| mp_transform_if.test | RUN | 0.184277 | 1.300001 | 0.704119 | 0.001346 | 0.001389 | 0.001198 |
| mp_transform_if_q.test | RUN | 0.178743 | 1.289387 | 0.703227 | 0.001475 | 0.001235 | 0.001145 |
| mp_filter.test | RUN | 0.159572 | 0.752926 | 0.530147 | 0.001179 | 0.001365 | 0.001130 |
| mp_fill.test | RUN | 0.154508 | 0.569281 | 0.501986 | 0.001225 | 0.001263 | 0.001230 |
| mp_fill_2.test | RUN | 0.022765 | 0.046300 | 0.070231 | 0.000529 | 0.000550 | 0.001131 |
| mp_count.test | RUN | 0.302260 | 1.375716 | 0.765904 | 0.001374 | 0.001257 | 0.001176 |
| mp_count_if.test | RUN | 0.308069 | 1.394731 | 0.844665 | 0.001313 | 0.001240 | 0.001075 |
| mp_count_if_q.test | RUN | 0.154977 | 0.902560 | 0.488168 | 0.001104 | 0.001101 | 0.001232 |
| mp_contains.test | RUN | 0.141846 | 0.546543 | 0.462267 | 0.001174 | 0.001078 | 0.001172 |
| mp_starts_with.test | RUN | 0.149108 | 0.540249 | 0.472287 | 0.001146 | 0.001183 | 0.001160 |
| mp_starts_with_sf.test | RUN | 0.142222 | 0.453360 | 0.451832 | 0.001081 | 0.001252 | 0.001093 |
| mp_repeat.test | RUN | 0.204259 | 2.284903 | 0.904679 | 0.001344 | 0.001412 | 0.001161 |
| mp_repeat_2.test | RUN | 0.022668 | 0.047733 | 0.071222 | 0.000535 | 0.000463 | 0.001156 |
| mp_repeat_3.test | RUN | 0.190569 | 0.288310 | 0.436549 | 0.001214 | 0.001275 | 0.001262 |
| mp_product.test | RUN | 0.170899 | 1.388208 | 0.649915 | 0.001324 | 0.001324 | 0.001176 |
| mp_drop.test | RUN | 0.183497 | 1.725947 | 0.745547 | 0.001275 | 0.001242 | 0.001111 |
| mp_drop_2.test | RUN | 0.021168 | 0.047132 | 0.072314 | 0.000575 | 0.000507 | 0.001048 |
| mp_iota.test | RUN | 0.173698 | 1.440228 | 0.667719 | 0.001462 | 0.001125 | 0.001066 |
| mp_iota_2.test | RUN | 0.192424 | 1.748100 | 0.740436 | 0.001562 | 0.001344 | 0.001075 |
| mp_at.test | RUN | 0.157252 | 0.756020 | 0.537412 | 0.001294 | 0.001280 | 0.001222 |
| mp_at_2.test | RUN | 0.022018 | 0.045129 | 0.070051 | 0.000585 | 0.000519 | 0.001104 |
| mp_at_sf.test | RUN | 0.139137 | 0.451272 | 0.451820 | 0.001349 | 0.001365 | 0.001243 |
| mp_take.test | RUN | 0.244179 | 2.227723 | 0.897036 | 0.001304 | 0.001250 | 0.001260 |
| mp_take_2.test | RUN | 0.022787 | 0.046236 | 0.069841 | 0.000502 | 0.000532 | 0.001198 |
| mp_slice.test | RUN | 0.318407 | 2.301550 | 1.164416 | 0.001330 | 0.001291 | 0.001131 |
| mp_slice_2.test | RUN | 0.022899 | 0.044828 | 0.070598 | 0.000528 | 0.000551 | 0.001149 |
| mp_replace.test | RUN | 0.185533 | 1.164958 | 0.734806 | 0.001161 | 0.001303 | 0.001233 |
| mp_replace_if.test | RUN | 0.175408 | 1.027776 | 0.669918 | 0.001340 | 0.001416 | 0.001080 |
| mp_replace_if_q.test | RUN | 0.173436 | 1.031474 | 0.680324 | 0.001346 | 0.001186 | 0.001122 |
| mp_copy_if.test | RUN | 0.178062 | 1.425332 | 0.651069 | 0.001452 | 0.001197 | 0.001155 |
| mp_copy_if_q.test | RUN | 0.179291 | 1.448073 | 0.641415 | 0.001257 | 0.001292 | 0.001187 |
| mp_remove.test | RUN | 0.174971 | 0.956594 | 0.660709 | 0.001444 | 0.001185 | 0.001093 |
| mp_remove_if.test | RUN | 0.185768 | 1.540743 | 0.683914 | 0.001282 | 0.001263 | 0.001266 |
| mp_remove_if_q.test | RUN | 0.181528 | 1.518004 | 0.689681 | 0.001461 | 0.001307 | 0.001204 |
| mp_partition.test | RUN | 0.184499 | 1.445301 | 0.735543 | 0.001188 | 0.001308 | 0.001280 |
| mp_partition_q.test | RUN | 0.182148 | 1.434984 | 0.744757 | 0.001243 | 0.001319 | 0.001104 |
| mp_sort.test | RUN | 0.176280 | 1.024981 | 0.637402 | 0.001269 | 0.001346 | 0.001081 |
| mp_sort_q.test | RUN | 0.173438 | 1.011288 | 0.637068 | 0.001382 | 0.001361 | 0.001209 |
| mp_find.test | RUN | 0.167859 | 1.092736 | 0.546730 | 0.001262 | 0.001230 | 0.001162 |
| mp_find_if.test | RUN | 0.163326 | 1.000019 | 0.526788 | 0.001302 | 0.001330 | 0.001068 |
| mp_find_if_q.test | RUN | 0.175425 | 1.126162 | 0.647545 | 0.001167 | 0.001334 | 0.001211 |
| mp_reverse.test | RUN | 0.373864 | 3.000526 | 1.274410 | 0.001172 | 0.001203 | 0.001249 |
| mp_fold.test | RUN | 0.644711 | 2.372632 | 3.241985 | 0.001441 | 0.001233 | 0.001144 |
| mp_fold_q.test | RUN | 0.164036 | 1.006760 | 0.610084 | 0.001010 | 0.001366 | 0.001154 |
| mp_fold_q_sf.test | RUN | 0.145975 | 0.456355 | 0.474105 | 0.001293 | 0.001240 | 0.001120 |
| mp_reverse_fold.test | RUN | 0.321941 | 2.263940 | 0.912202 | 0.001441 | 0.001089 | 0.001101 |
| mp_reverse_fold_q.test | RUN | 0.170592 | 1.226860 | 0.658721 | 0.001246 | 0.001384 | 0.001042 |
| mp_unique.test | RUN | 0.169683 | 1.102456 | 0.630042 | 0.001272 | 0.001313 | 0.001236 |
| mp_unique_if.test | RUN | 0.342520 | 2.329049 | 1.011916 | 0.001219 | 0.001279 | 0.001185 |
| mp_unique_if_q.test | RUN | 0.294565 | 2.302850 | 0.837429 | 0.001221 | 0.001371 | 0.001344 |
| mp_all_of.test | RUN | 0.432395 | 1.262347 | 1.057470 | 0.001435 | 0.001313 | 0.001119 |
| mp_all_of_q.test | RUN | 0.142840 | 0.542246 | 0.467597 | 0.001300 | 0.001371 | 0.001163 |
| mp_any_of.test | RUN | 0.420476 | 1.325490 | 1.044901 | 0.001228 | 0.001265 | 0.001223 |
| mp_any_of_q.test | RUN | 0.151875 | 0.548977 | 0.479368 | 0.001276 | 0.001198 | 0.001144 |
| mp_none_of.test | RUN | 0.415260 | 1.336269 | 1.055054 | 0.001155 | 0.001304 | 0.001170 |
| mp_none_of_q.test | RUN | 0.152035 | 0.535132 | 0.440426 | 0.001276 | 0.001374 | 0.001103 |
| mp_replace_at.test | RUN | 0.182688 | 1.105256 | 0.704646 | 0.001305 | 0.001339 | 0.001184 |
| mp_replace_at_c.test | RUN | 0.186659 | 1.117393 | 0.718400 | 0.001538 | 0.001462 | 0.001123 |
| mp_for_each.test | RUN | 0.173143 | 0.723589 | 0.715362 | 0.001209 | 0.001386 | 0.001059 |
| mp_insert.test | RUN | 0.301580 | 2.317072 | 1.041373 | 0.001455 | 0.001165 | 0.001133 |
| mp_insert_2.test | RUN | 0.023176 | 0.047400 | 0.067620 | 0.000464 | 0.000525 | 0.001111 |
| mp_erase.test | RUN | 0.335120 | 2.432562 | 1.206487 | 0.001534 | 0.001323 | 0.001237 |
| mp_erase_2.test | RUN | 0.023083 | 0.048308 | 0.072567 | 0.000563 | 0.000576 | 0.001231 |
| mp_with_index.test | RUN | 0.437329 | 4.872523 | 2.647628 | 0.002294 | 0.001586 | 0.001402 |
| mp_with_index_cx.test | RUN | 0.002841 | 0.015250 | 0.022311 | 0.000572 | 0.000525 | 0.001201 |
| mp_from_sequence.test | RUN | 0.177299 | 1.294227 | 0.678229 | 0.001216 | 0.001331 | 0.001092 |
| mp_from_sequence_2.test | RUN | 0.187102 | 1.504380 | 0.756471 | 0.001285 | 0.001320 | 0.001128 |
| mp_from_sequence_3.test | RUN | 0.158713 | 0.655583 | 0.531691 | 0.001408 | 0.001488 | 0.001141 |
| mp_min_element.test | RUN | 0.150957 | 0.595828 | 0.487497 | 0.001200 | 0.001408 | 0.000930 |
| mp_min_element_2.test | RUN | 0.021801 | 0.046989 | 0.071336 | 0.000524 | 0.000526 | 0.001062 |
| mp_min_element_q.test | RUN | 0.150347 | 0.595416 | 0.507204 | 0.001256 | 0.001188 | 0.001129 |
| mp_min_element_q_2.test | RUN | 0.022540 | 0.047987 | 0.071468 | 0.000522 | 0.000505 | 0.001166 |
| mp_max_element.test | RUN | 0.153073 | 0.602426 | 0.473303 | 0.001269 | 0.001249 | 0.001191 |
| mp_max_element_2.test | RUN | 0.022971 | 0.047258 | 0.070881 | 0.000522 | 0.000504 | 0.001050 |
| mp_max_element_q.test | RUN | 0.153560 | 0.596871 | 0.497518 | 0.001561 | 0.001224 | 0.001126 |
| mp_max_element_q_2.test | RUN | 0.022514 | 0.046519 | 0.068058 | 0.000525 | 0.000534 | 0.001145 |
| mp_nth_element.test | RUN | 0.167938 | 0.844948 | 0.610333 | 0.001191 | 0.001189 | 0.001114 |
| mp_nth_element_q.test | RUN | 0.170646 | 0.829528 | 0.590343 | 0.001220 | 0.001225 | 0.001065 |
| mp_back.test | RUN | 0.162163 | 0.687833 | 0.561136 | 0.000902 | 0.001209 | 0.001053 |
| mp_back_2.test | RUN | 0.022742 | 0.046379 | 0.071240 | 0.000433 | 0.000492 | 0.001069 |
| mp_pop_back.test | RUN | 0.492089 | 4.656150 | 1.253512 | 0.001631 | 0.001207 | 0.001111 |
| mp_pop_back_2.test | RUN | 0.023020 | 0.047055 | 0.071284 | 0.000593 | 0.000503 | 0.001080 |
| mp_flatten.test | RUN | 0.194703 | 1.625822 | 0.810698 | 0.001214 | 0.001379 | 0.001213 |
| mp_rotate_left.test | RUN | 0.192690 | 1.769124 | 0.795342 | 0.001099 | 0.001353 | 0.001114 |
| mp_rotate_right.test | RUN | 0.193669 | 1.777002 | 0.800367 | 0.001308 | 0.001189 | 0.001112 |
| mp_power_set.test | RUN | 0.194083 | 1.683572 | 0.813623 | 0.001116 | 0.001265 | 0.001141 |
| mp_partial_sum.test | RUN | 0.279342 | 2.259737 | 0.917027 | 0.001299 | 0.001162 | 0.001099 |
| mp_iterate.test | RUN | 0.169709 | 0.673826 | 0.626222 | 0.001193 | 0.001415 | 0.001111 |
| mp_pairwise_fold.test | RUN | 0.192449 | 1.556060 | 0.832881 | 0.001265 | 0.001183 | 0.001311 |
| mp_pairwise_fold_q.test | RUN | 0.147590 | 0.442865 | 0.461652 | 0.001366 | 0.001328 | 0.001317 |
| mp_sliding_fold.test | RUN | 0.406253 | 3.018127 | 1.550364 | 0.001263 | 0.001222 | 0.001218 |
| mp_sliding_fold_q.test | RUN | 0.411884 | 2.978210 | 1.538483 | 0.001228 | 0.001231 | 0.001184 |
| mp_intersperse.test | RUN | 0.179404 | 1.096996 | 0.717971 | 0.001399 | 0.001274 | 0.001174 |
| mp_split.test | RUN | 0.280491 | 2.122378 | 0.983448 | 0.001296 | 0.001227 | 0.001238 |
| mp_join.test | RUN | 0.201030 | 1.768141 | 0.920007 | 0.001430 | 0.001244 | 0.001108 |
| integral.test | RUN | 0.157237 | 0.780693 | 0.523085 | 0.001341 | 0.001167 | 0.001107 |
| mp_value.test | RUN | 0.009770 | 0.025286 | 0.035717 | 0.000544 | 0.000468 | 0.001067 |
| mp_identity.test | RUN | 0.151482 | 0.721011 | 0.508363 | 0.001283 | 0.001366 | 0.001103 |
| mp_inherit.test | RUN | 0.140205 | 0.512143 | 0.468355 | 0.001284 | 0.001305 | 0.001124 |
| mp_if.test | RUN | 0.148433 | 0.586480 | 0.478915 | 0.001260 | 0.001156 | 0.001089 |
| mp_if_sf.test | RUN | 0.141047 | 0.424153 | 0.412124 | 0.001222 | 0.001234 | 0.001234 |
| mp_eval_if.test | RUN | 0.150408 | 0.629923 | 0.492320 | 0.001344 | 0.001115 | 0.001083 |
| mp_eval_if_sf.test | RUN | 0.137619 | 0.439079 | 0.424472 | 0.001315 | 0.001475 | 0.001044 |
| mp_valid.test | RUN | 0.142760 | 0.446086 | 0.446634 | 0.001237 | 0.001341 | 0.001170 |
| mp_defer.test | RUN | 0.153173 | 0.757479 | 0.531109 | 0.001167 | 0.001306 | 0.001188 |
| mp_quote.test | RUN | 0.155244 | 0.771648 | 0.543807 | 0.001256 | 0.001433 | 0.001342 |
| mp_invoke_q.test | RUN | 0.167756 | 1.008207 | 0.609592 | 0.001242 | 0.001318 | 0.001269 |
| mp_invoke_q_sf.test | RUN | 0.134977 | 0.444663 | 0.444575 | 0.001287 | 0.001368 | 0.001188 |
| mp_quote_trait.test | RUN | 0.155378 | 0.837855 | 0.538660 | 0.001383 | 0.001193 | 0.001119 |
| mp_cond.test | RUN | 0.143933 | 0.514864 | 0.465114 | 0.001545 | 0.001275 | 0.001120 |
| mp_cond_sf.test | RUN | 0.137909 | 0.446192 | 0.435269 | 0.001266 | 0.001266 | 0.001207 |
| mp_not_fn.test | RUN | 0.140902 | 0.440181 | 0.424613 | 0.001214 | 0.001237 | 0.001215 |
| mp_eval_if_not.test | RUN | 0.150253 | 0.637530 | 0.491058 | 0.001533 | 0.001318 | 0.001301 |
| mp_eval_or.test | RUN | 0.140095 | 0.332886 | 0.452244 | 0.001410 | 0.001346 | 0.001078 |
| mp_compose.test | RUN | 0.159225 | 1.047356 | 0.583084 | 0.001262 | 0.001332 | 0.001092 |
| mp_valid_and_true.test | RUN | 0.137847 | 0.525864 | 0.458779 | 0.001264 | 0.001392 | 0.001088 |
| mp_compose_sf.test | COMPILE | 0.034395 | 0.061375 | 0.100592 | — | — | — |
| integer_sequence.test | RUN | 0.168822 | 1.020013 | 0.668789 | 0.001191 | 0.001411 | 0.001091 |
| tuple_for_each.test | RUN | 0.142780 | 0.374850 | 0.475824 | 0.001377 | 0.001216 | 0.001046 |
| tuple_for_each_cx.test | COMPILE | 0.024707 | 0.053804 | 0.078617 | — | — | — |
| tuple_apply.test | RUN | 0.144438 | 0.372820 | 0.484705 | 0.001216 | 0.001381 | 0.001158 |
| tuple_apply_cx.test | COMPILE | 0.037939 | 0.073098 | 0.109547 | — | — | — |
| construct_from_tuple.test | RUN | 0.146270 | 0.396110 | 0.466147 | 0.001200 | 0.001140 | 0.001238 |
| construct_from_tuple_cx.test | COMPILE | 0.038705 | 0.073503 | 0.105605 | — | — | — |
| tuple_transform.test | RUN | 0.228040 | 0.812194 | 0.913377 | 0.001390 | 0.001225 | 0.001043 |
| tuple_transform_2.test | RUN | 0.199282 | 0.602601 | 0.828332 | 0.001173 | 0.001416 | 0.001158 |
| tuple_transform_cx.test | COMPILE | 0.033597 | 0.071777 | 0.107126 | — | — | — |
| mp_set_contains.test | RUN | 0.144160 | 0.537284 | 0.466487 | 0.001308 | 0.001152 | 0.001224 |
| mp_set_push_back.test | RUN | 0.188690 | 1.679365 | 0.857090 | 0.001192 | 0.001364 | 0.001261 |
| mp_set_push_front.test | RUN | 0.269971 | 1.999232 | 0.939145 | 0.001262 | 0.001276 | 0.001151 |
| mp_is_set.test | RUN | 0.147867 | 0.536232 | 0.485368 | 0.001239 | 0.001318 | 0.001231 |
| mp_set_union.test | RUN | 0.182652 | 1.431256 | 0.768476 | 0.001140 | 0.001252 | 0.001159 |
| mp_set_union_sf.test | RUN | 0.141149 | 0.429048 | 0.450242 | 0.001195 | 0.001274 | 0.001075 |
| mp_set_difference.test | RUN | 0.170336 | 1.113794 | 0.652388 | 0.000923 | 0.001213 | 0.001196 |
| mp_set_difference_sf.test | RUN | 0.138951 | 0.427425 | 0.416693 | 0.001308 | 0.001191 | 0.001069 |
| mp_set_intersection.test | RUN | 0.165088 | 1.106402 | 0.633660 | 0.001165 | 0.001506 | 0.001057 |
| mp_set_intersection_sf.test | RUN | 0.137916 | 0.426896 | 0.428598 | 0.001190 | 0.001266 | 0.001108 |
| mp_all.test | RUN | 0.144630 | 0.532411 | 0.463830 | 0.001270 | 0.001310 | 0.001226 |
| mp_all_2.test | RUN | 0.445126 | 1.137509 | 1.053411 | 0.001453 | 0.001161 | 0.001293 |
| mp_and.test | RUN | 0.143328 | 0.536199 | 0.467533 | 0.001294 | 0.001288 | 0.001296 |
| mp_any.test | RUN | 0.143600 | 0.536315 | 0.482594 | 0.001214 | 0.001314 | 0.001146 |
| mp_any_2.test | RUN | 0.440658 | 1.137900 | 1.027094 | 0.001374 | 0.001316 | 0.001273 |
| mp_or.test | RUN | 0.142183 | 0.539121 | 0.486627 | 0.001298 | 0.001349 | 0.001218 |
| mp_same.test | RUN | 0.294721 | 0.899604 | 0.758241 | 0.001327 | 0.001230 | 0.001213 |
| mp_plus.test | RUN | 0.158971 | 0.634383 | 0.497557 | 0.001304 | 0.001263 | 0.001175 |
| mp_less.test | RUN | 0.147208 | 0.529736 | 0.464599 | 0.001147 | 0.001241 | 0.001139 |
| mp_min.test | RUN | 0.143863 | 0.488160 | 0.457261 | 0.001363 | 0.001296 | 0.001084 |
| mp_max.test | RUN | 0.145237 | 0.544108 | 0.469233 | 0.001380 | 0.001357 | 0.001249 |
| mp_similar.test | RUN | 0.147223 | 0.531356 | 0.466107 | 0.001363 | 0.001263 | 0.001077 |
| mp_map_find.test | RUN | 0.169870 | 0.996639 | 0.634122 | 0.001311 | 0.001293 | 0.001154 |
| mp_map_find_2.test | RUN | 0.161751 | 0.375078 | 0.528068 | 0.001344 | 0.001189 | 0.001110 |
| mp_map_find_3.test | RUN | 0.158618 | 0.374466 | 0.523639 | 0.001343 | 0.001208 | 0.001015 |
| mp_map_find_4.test | RUN | 0.153113 | 0.348023 | 0.476015 | 0.001427 | 0.001248 | 0.001076 |
| mp_map_contains.test | RUN | 0.151547 | 0.547646 | 0.485150 | 0.001359 | 0.001421 | 0.001211 |
| mp_map_insert.test | RUN | 0.201002 | 1.909754 | 0.897108 | 0.001369 | 0.001280 | 0.001068 |
| mp_map_replace.test | RUN | 0.294243 | 2.161203 | 1.013080 | 0.001280 | 0.001341 | 0.001181 |
| mp_map_erase.test | RUN | 0.197143 | 1.604199 | 0.841347 | 0.001250 | 0.001401 | 0.001267 |
| mp_map_update.test | RUN | 0.169724 | 1.038367 | 0.661954 | 0.001202 | 0.001402 | 0.001150 |
| mp_map_update_q.test | RUN | 0.169321 | 1.031148 | 0.652888 | 0.000928 | 0.001310 | 0.001150 |
| mp_map_keys.test | RUN | 0.168263 | 0.919424 | 0.632101 | 0.001119 | 0.001340 | 0.001110 |
| mp_is_map.test | RUN | 0.154012 | 0.553789 | 0.501528 | 0.001417 | 0.001259 | 0.001092 |
| mp_bind.test | RUN | 0.186381 | 1.695642 | 0.770632 | 0.001239 | 0.001272 | 0.001253 |
| mp_bind_q.test | RUN | 0.166989 | 1.036348 | 0.615676 | 0.001429 | 0.001400 | 0.001054 |
| mp_bind_front.test | RUN | 0.164792 | 1.132192 | 0.580270 | 0.001196 | 0.001264 | 0.001135 |
| mp_bind_back.test | RUN | 0.163279 | 1.127293 | 0.583973 | 0.001245 | 0.001172 | 0.001265 |
| mp_lambda.test | RUN | 0.413326 | 3.437621 | 1.617932 | 0.001119 | 0.000890 | 0.001114 |
| mpl.test | RUN | 0.337472 | 0.871845 | 1.247024 | 0.001212 | 0.001476 | 0.001118 |
| mpl_list.test | RUN | 0.182693 | 0.657850 | 0.579016 | 0.001458 | 0.001232 | 0.001097 |
| mpl_tuple.test | RUN | 0.185432 | 0.663351 | 0.557754 | 0.001247 | 0.001298 | 0.001211 |
| version.test | RUN | 0.092519 | 0.234733 | 0.296216 | 0.001358 | 0.001254 | 0.001238 |
| mp11_version.test | RUN | 0.111749 | 0.270632 | 0.344364 | 0.001212 | 0.001281 | 0.001103 |
| list_version.test | RUN | 0.094577 | 0.242566 | 0.302538 | 0.001226 | 0.001170 | 0.001073 |
| algorithm_version.test | RUN | 0.107824 | 0.256854 | 0.337293 | 0.001148 | 0.001192 | 0.001038 |
| integral_version.test | RUN | 0.094506 | 0.236571 | 0.289315 | 0.001323 | 0.001223 | 0.001014 |
| utility_version.test | RUN | 0.093430 | 0.234456 | 0.289628 | 0.001341 | 0.001184 | 0.001154 |
| function_version.test | RUN | 0.095521 | 0.240914 | 0.300415 | 0.001169 | 0.001291 | 0.001065 |
| map_version.test | RUN | 0.107939 | 0.255004 | 0.314479 | 0.001440 | 0.001267 | 0.001013 |
| set_version.test | RUN | 0.100197 | 0.241301 | 0.302274 | 0.001103 | 0.001295 | 0.001011 |
| bind_version.test | RUN | 0.104974 | 0.257105 | 0.319119 | 0.001291 | 0.001268 | 0.001040 |
| integer_sequence_version.test | RUN | 0.092218 | 0.231564 | 0.286285 | 0.001102 | 0.001158 | 0.000827 |
| tuple_version.test | RUN | 0.109561 | 0.262935 | 0.203056 | 0.000934 | 0.000919 | 0.000887 |
| mpl_version.test | RUN | 0.085626 | 0.201075 | 0.308795 | 0.000998 | 0.000966 | 0.001019 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.006× | 1.006×, 1.006× | 1.001× |
| clang | 1.093× | 1.101×, 1.085× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000742s | 0.000714s | 0.000731s | byte equality observed |
| bind_version.test | 10 | 0.000733s | 0.000723s | 0.000750s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000722s | 0.000719s | 0.000748s | byte equality observed |
| function_version.test | 10 | 0.000712s | 0.000708s | 0.000721s | byte equality observed |
| integer_sequence.test | 10 | 0.000736s | 0.000720s | 0.000736s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000733s | 0.000719s | 0.000736s | byte equality observed |
| integral.test | 10 | 0.000735s | 0.000724s | 0.000735s | byte equality observed |
| integral_version.test | 10 | 0.000730s | 0.000714s | 0.000751s | byte equality observed |
| list_version.test | 10 | 0.000723s | 0.000703s | 0.000733s | byte equality observed |
| map_version.test | 10 | 0.000720s | 0.000722s | 0.000737s | byte equality observed |
| mp11_version.test | 10 | 0.000718s | 0.000713s | 0.000799s | byte equality observed |
| mp_all.test | 10 | 0.000721s | 0.000726s | 0.000809s | byte equality observed |
| mp_all_2.test | 10 | 0.000733s | 0.000722s | 0.000810s | byte equality observed |
| mp_all_of.test | 10 | 0.000719s | 0.000735s | 0.000786s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000713s | 0.000733s | 0.000815s | byte equality observed |
| mp_and.test | 10 | 0.000724s | 0.000726s | 0.000820s | byte equality observed |
| mp_any.test | 10 | 0.000724s | 0.000726s | 0.000809s | byte equality observed |
| mp_any_2.test | 10 | 0.000724s | 0.000735s | 0.000831s | byte equality observed |
| mp_any_of.test | 10 | 0.000715s | 0.000723s | 0.000840s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000722s | 0.000725s | 0.000843s | byte equality observed |
| mp_append.test | 10 | 0.000741s | 0.000732s | 0.000836s | byte equality observed |
| mp_append_2.test | 10 | 0.000750s | 0.000729s | 0.000827s | byte equality observed |
| mp_append_3.test | 10 | 0.000351s | 0.000341s | 0.000811s | byte equality observed |
| mp_append_sf.test | 10 | 0.000721s | 0.000743s | 0.000799s | byte equality observed |
| mp_apply_q.test | 10 | 0.000737s | 0.000736s | 0.000829s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000747s | 0.000730s | 0.000800s | byte equality observed |
| mp_assign.test | 10 | 0.000750s | 0.000734s | 0.000826s | byte equality observed |
| mp_assign_2.test | 10 | 0.000362s | 0.000336s | 0.000798s | byte equality observed |
| mp_at.test | 10 | 0.000794s | 0.000725s | 0.000795s | byte equality observed |
| mp_at_2.test | 10 | 0.000367s | 0.000333s | 0.000782s | byte equality observed |
| mp_at_sf.test | 10 | 0.000778s | 0.000714s | 0.000785s | byte equality observed |
| mp_back.test | 10 | 0.000798s | 0.000761s | 0.000785s | byte equality observed |
| mp_back_2.test | 10 | 0.000371s | 0.000367s | 0.000791s | byte equality observed |
| mp_bind.test | 10 | 0.000796s | 0.000806s | 0.000792s | byte equality observed |
| mp_bind_back.test | 10 | 0.000797s | 0.000815s | 0.000799s | byte equality observed |
| mp_bind_front.test | 10 | 0.000797s | 0.000838s | 0.000799s | byte equality observed |
| mp_bind_q.test | 10 | 0.000790s | 0.000818s | 0.000792s | byte equality observed |
| mp_clear.test | 10 | 0.000793s | 0.000804s | 0.000789s | byte equality observed |
| mp_clear_2.test | 10 | 0.000369s | 0.000371s | 0.000762s | byte equality observed |
| mp_compose.test | 10 | 0.000784s | 0.000799s | 0.000777s | byte equality observed |
| mp_cond.test | 10 | 0.000792s | 0.000797s | 0.000793s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000782s | 0.000790s | 0.000797s | byte equality observed |
| mp_contains.test | 10 | 0.000783s | 0.000793s | 0.000795s | byte equality observed |
| mp_copy_if.test | 10 | 0.000798s | 0.000789s | 0.000829s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000782s | 0.000797s | 0.000804s | byte equality observed |
| mp_count.test | 10 | 0.000819s | 0.000802s | 0.000784s | byte equality observed |
| mp_count_if.test | 10 | 0.000818s | 0.000801s | 0.000786s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000812s | 0.000781s | 0.000820s | byte equality observed |
| mp_defer.test | 10 | 0.000798s | 0.000806s | 0.000814s | byte equality observed |
| mp_drop.test | 10 | 0.000795s | 0.000792s | 0.000790s | byte equality observed |
| mp_drop_2.test | 10 | 0.000365s | 0.000372s | 0.000773s | byte equality observed |
| mp_empty.test | 10 | 0.000788s | 0.000794s | 0.000785s | byte equality observed |
| mp_empty_2.test | 10 | 0.000364s | 0.000368s | 0.000794s | byte equality observed |
| mp_erase.test | 10 | 0.000802s | 0.000784s | 0.000768s | byte equality observed |
| mp_erase_2.test | 10 | 0.000362s | 0.000367s | 0.000792s | byte equality observed |
| mp_eval_if.test | 10 | 0.000781s | 0.000804s | 0.000796s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000798s | 0.000813s | 0.000778s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000798s | 0.000830s | 0.000811s | byte equality observed |
| mp_eval_or.test | 10 | 0.000796s | 0.000823s | 0.000787s | byte equality observed |
| mp_fill.test | 10 | 0.000781s | 0.000792s | 0.000777s | byte equality observed |
| mp_fill_2.test | 10 | 0.000364s | 0.000361s | 0.000799s | byte equality observed |
| mp_filter.test | 10 | 0.000791s | 0.000795s | 0.000784s | byte equality observed |
| mp_find.test | 10 | 0.000788s | 0.000818s | 0.000813s | byte equality observed |
| mp_find_if.test | 10 | 0.000797s | 0.000824s | 0.000816s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000819s | 0.000828s | 0.000840s | byte equality observed |
| mp_flatten.test | 10 | 0.000794s | 0.000786s | 0.000819s | byte equality observed |
| mp_fold.test | 10 | 0.000806s | 0.000795s | 0.000821s | byte equality observed |
| mp_fold_q.test | 10 | 0.000770s | 0.000813s | 0.000761s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000790s | 0.000799s | 0.000774s | byte equality observed |
| mp_for_each.test | 10 | 0.000828s | 0.000804s | 0.000785s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000827s | 0.000815s | 0.000811s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000813s | 0.000791s | 0.000790s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000805s | 0.000791s | 0.000815s | byte equality observed |
| mp_front.test | 10 | 0.000784s | 0.000792s | 0.000808s | byte equality observed |
| mp_front_2.test | 10 | 0.000374s | 0.000375s | 0.000814s | byte equality observed |
| mp_identity.test | 10 | 0.000784s | 0.000802s | 0.000813s | byte equality observed |
| mp_if.test | 10 | 0.000771s | 0.000804s | 0.000821s | byte equality observed |
| mp_if_sf.test | 10 | 0.000780s | 0.000795s | 0.000813s | byte equality observed |
| mp_inherit.test | 10 | 0.000791s | 0.000790s | 0.000808s | byte equality observed |
| mp_insert.test | 10 | 0.000801s | 0.000797s | 0.000784s | byte equality observed |
| mp_insert_2.test | 10 | 0.000373s | 0.000372s | 0.000772s | byte equality observed |
| mp_intersperse.test | 10 | 0.000819s | 0.000823s | 0.000777s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000800s | 0.000784s | 0.000781s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000790s | 0.000825s | 0.000784s | byte equality observed |
| mp_iota.test | 10 | 0.000793s | 0.000819s | 0.000801s | byte equality observed |
| mp_iota_2.test | 10 | 0.000816s | 0.000806s | 0.000802s | byte equality observed |
| mp_is_list.test | 10 | 0.000794s | 0.000814s | 0.000806s | byte equality observed |
| mp_is_map.test | 10 | 0.000811s | 0.000786s | 0.000823s | byte equality observed |
| mp_is_set.test | 10 | 0.000796s | 0.000784s | 0.000837s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000786s | 0.000794s | 0.000825s | byte equality observed |
| mp_iterate.test | 10 | 0.000802s | 0.000799s | 0.000815s | byte equality observed |
| mp_join.test | 10 | 0.000803s | 0.000830s | 0.000796s | byte equality observed |
| mp_lambda.test | 10 | 0.000817s | 0.000813s | 0.000811s | byte equality observed |
| mp_less.test | 10 | 0.000806s | 0.000805s | 0.000810s | byte equality observed |
| mp_list_c.test | 10 | 0.000796s | 0.000786s | 0.000799s | byte equality observed |
| mp_list_v.test | 10 | 0.000363s | 0.000367s | 0.000763s | byte equality observed |
| mp_map_contains.test | 10 | 0.000782s | 0.000793s | 0.000780s | byte equality observed |
| mp_map_erase.test | 10 | 0.000810s | 0.000798s | 0.000807s | byte equality observed |
| mp_map_find.test | 10 | 0.000795s | 0.000810s | 0.000786s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000800s | 0.000798s | 0.000798s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000797s | 0.000815s | 0.000781s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000814s | 0.000775s | 0.000793s | byte equality observed |
| mp_map_insert.test | 10 | 0.000819s | 0.000810s | 0.000794s | byte equality observed |
| mp_map_keys.test | 10 | 0.000806s | 0.000803s | 0.000821s | byte equality observed |
| mp_map_replace.test | 10 | 0.000821s | 0.000792s | 0.000805s | byte equality observed |
| mp_map_update.test | 10 | 0.000798s | 0.000799s | 0.000801s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000827s | 0.000802s | 0.000791s | byte equality observed |
| mp_max.test | 10 | 0.000821s | 0.000842s | 0.000791s | byte equality observed |
| mp_max_element.test | 10 | 0.000806s | 0.000816s | 0.000771s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000369s | 0.000367s | 0.000774s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000777s | 0.000803s | 0.000800s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000367s | 0.000365s | 0.000804s | byte equality observed |
| mp_min.test | 10 | 0.000793s | 0.000803s | 0.000796s | byte equality observed |
| mp_min_element.test | 10 | 0.000780s | 0.000797s | 0.000811s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000374s | 0.000373s | 0.000768s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000807s | 0.000798s | 0.000790s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000365s | 0.000367s | 0.000808s | byte equality observed |
| mp_none_of.test | 10 | 0.000796s | 0.000817s | 0.000787s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000792s | 0.000780s | 0.000791s | byte equality observed |
| mp_not_fn.test | 10 | 0.000793s | 0.000821s | 0.000820s | byte equality observed |
| mp_nth_element.test | 10 | 0.000811s | 0.000823s | 0.000810s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000783s | 0.000816s | 0.000800s | byte equality observed |
| mp_or.test | 10 | 0.000776s | 0.000808s | 0.000805s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000796s | 0.000763s | 0.000786s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000797s | 0.000793s | 0.000812s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000810s | 0.000839s | 0.000791s | byte equality observed |
| mp_partition.test | 10 | 0.000803s | 0.000816s | 0.000770s | byte equality observed |
| mp_partition_q.test | 10 | 0.000800s | 0.000829s | 0.000793s | byte equality observed |
| mp_plus.test | 10 | 0.000815s | 0.000838s | 0.000820s | byte equality observed |
| mp_pop_back.test | 10 | 0.000814s | 0.000800s | 0.000817s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000371s | 0.000365s | 0.000779s | byte equality observed |
| mp_pop_front.test | 10 | 0.000788s | 0.000807s | 0.000774s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000370s | 0.000362s | 0.000771s | byte equality observed |
| mp_power_set.test | 10 | 0.000787s | 0.000791s | 0.000796s | byte equality observed |
| mp_product.test | 10 | 0.000801s | 0.000787s | 0.000818s | byte equality observed |
| mp_push_back.test | 10 | 0.000793s | 0.000799s | 0.000786s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000366s | 0.000367s | 0.000786s | byte equality observed |
| mp_push_front.test | 10 | 0.000785s | 0.000805s | 0.000772s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000373s | 0.000362s | 0.000784s | byte equality observed |
| mp_quote.test | 10 | 0.000798s | 0.000796s | 0.000793s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000823s | 0.000808s | 0.000819s | byte equality observed |
| mp_remove.test | 10 | 0.000786s | 0.000798s | 0.000814s | byte equality observed |
| mp_remove_if.test | 10 | 0.000787s | 0.000829s | 0.000814s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000786s | 0.000821s | 0.000796s | byte equality observed |
| mp_rename.test | 10 | 0.000796s | 0.000823s | 0.000793s | byte equality observed |
| mp_rename_2.test | 10 | 0.000379s | 0.000376s | 0.000807s | byte equality observed |
| mp_rename_v.test | 10 | 0.000362s | 0.000375s | 0.000801s | byte equality observed |
| mp_repeat.test | 10 | 0.000791s | 0.000820s | 0.000794s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000364s | 0.000364s | 0.000779s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000797s | 0.000769s | 0.000786s | byte equality observed |
| mp_replace.test | 10 | 0.000797s | 0.000787s | 0.000805s | byte equality observed |
| mp_replace_at.test | 10 | 0.000787s | 0.000771s | 0.000783s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000796s | 0.000794s | 0.000816s | byte equality observed |
| mp_replace_front.test | 10 | 0.000794s | 0.000802s | 0.000802s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000374s | 0.000368s | 0.000806s | byte equality observed |
| mp_replace_if.test | 10 | 0.000818s | 0.000812s | 0.000770s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000796s | 0.000824s | 0.000831s | byte equality observed |
| mp_replace_second.test | 10 | 0.000787s | 0.000808s | 0.000783s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000370s | 0.000369s | 0.000784s | byte equality observed |
| mp_replace_third.test | 10 | 0.000795s | 0.000788s | 0.000784s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000366s | 0.000372s | 0.000815s | byte equality observed |
| mp_reverse.test | 10 | 0.000809s | 0.000834s | 0.000807s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000809s | 0.000809s | 0.000799s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000794s | 0.000822s | 0.000794s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000795s | 0.000863s | 0.000800s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000786s | 0.000825s | 0.000790s | byte equality observed |
| mp_same.test | 10 | 0.000819s | 0.000804s | 0.000803s | byte equality observed |
| mp_second.test | 10 | 0.000781s | 0.000799s | 0.000804s | byte equality observed |
| mp_second_2.test | 10 | 0.000372s | 0.000362s | 0.000794s | byte equality observed |
| mp_set_contains.test | 10 | 0.000812s | 0.000804s | 0.000791s | byte equality observed |
| mp_set_difference.test | 10 | 0.000797s | 0.000803s | 0.000800s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000797s | 0.000813s | 0.000812s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000811s | 0.000837s | 0.000809s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000810s | 0.000793s | 0.000813s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000806s | 0.000805s | 0.000798s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000828s | 0.000816s | 0.000804s | byte equality observed |
| mp_set_union.test | 10 | 0.000812s | 0.000821s | 0.000807s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000802s | 0.000795s | 0.000773s | byte equality observed |
| mp_similar.test | 10 | 0.000812s | 0.000811s | 0.000769s | byte equality observed |
| mp_size.test | 10 | 0.000791s | 0.000802s | 0.000796s | byte equality observed |
| mp_size_2.test | 10 | 0.000372s | 0.000365s | 0.000769s | byte equality observed |
| mp_slice.test | 10 | 0.000808s | 0.000807s | 0.000789s | byte equality observed |
| mp_slice_2.test | 10 | 0.000361s | 0.000356s | 0.000776s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000820s | 0.000814s | 0.000797s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000806s | 0.000830s | 0.000776s | byte equality observed |
| mp_sort.test | 10 | 0.000798s | 0.000799s | 0.000792s | byte equality observed |
| mp_sort_q.test | 10 | 0.000814s | 0.000826s | 0.000779s | byte equality observed |
| mp_split.test | 10 | 0.000825s | 0.000841s | 0.000820s | byte equality observed |
| mp_starts_with.test | 10 | 0.000806s | 0.000812s | 0.000811s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000798s | 0.000767s | 0.000798s | byte equality observed |
| mp_take.test | 10 | 0.000807s | 0.000805s | 0.000813s | byte equality observed |
| mp_take_2.test | 10 | 0.000369s | 0.000364s | 0.000812s | byte equality observed |
| mp_third.test | 10 | 0.000793s | 0.000789s | 0.000814s | byte equality observed |
| mp_third_2.test | 10 | 0.000370s | 0.000368s | 0.000771s | byte equality observed |
| mp_transform.test | 10 | 0.000805s | 0.000797s | 0.000778s | byte equality observed |
| mp_transform_2.test | 10 | 0.000759s | 0.000778s | 0.000794s | byte equality observed |
| mp_transform_front.test | 10 | 0.000802s | 0.000798s | 0.000788s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000369s | 0.000364s | 0.000776s | byte equality observed |
| mp_transform_if.test | 10 | 0.000780s | 0.000809s | 0.000771s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000808s | 0.000787s | 0.000818s | byte equality observed |
| mp_transform_q.test | 10 | 0.000822s | 0.000803s | 0.000807s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000799s | 0.000788s | 0.000776s | byte equality observed |
| mp_transform_second.test | 10 | 0.000795s | 0.000797s | 0.000784s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000380s | 0.000369s | 0.000761s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000818s | 0.000811s | 0.000781s | byte equality observed |
| mp_transform_third.test | 10 | 0.000809s | 0.000785s | 0.000806s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000370s | 0.000361s | 0.000788s | byte equality observed |
| mp_unique.test | 10 | 0.000783s | 0.000793s | 0.000802s | byte equality observed |
| mp_unique_if.test | 10 | 0.000821s | 0.000785s | 0.000829s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000796s | 0.000786s | 0.000824s | byte equality observed |
| mp_valid.test | 10 | 0.000780s | 0.000812s | 0.000818s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000795s | 0.000801s | 0.000806s | byte equality observed |
| mp_value.test | 10 | 0.000369s | 0.000369s | 0.000770s | byte equality observed |
| mp_with_index.test | 10 | 0.001114s | 0.001061s | 0.000992s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000366s | 0.000374s | 0.000764s | byte equality observed |
| mpl.test | 10 | 0.000826s | 0.000792s | 0.000812s | byte equality observed |
| mpl_list.test | 10 | 0.000810s | 0.000809s | 0.000806s | byte equality observed |
| mpl_tuple.test | 10 | 0.000815s | 0.000780s | 0.000823s | byte equality observed |
| mpl_version.test | 10 | 0.000793s | 0.000802s | 0.000834s | byte equality observed |
| set_version.test | 10 | 0.000814s | 0.000767s | 0.000805s | byte equality observed |
| tuple_apply.test | 10 | 0.000826s | 0.000810s | 0.000823s | byte equality observed |
| tuple_for_each.test | 10 | 0.000813s | 0.000808s | 0.000802s | byte equality observed |
| tuple_transform.test | 10 | 0.000814s | 0.000806s | 0.000781s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000809s | 0.000841s | 0.000804s | byte equality observed |
| tuple_version.test | 10 | 0.000801s | 0.000814s | 0.000797s | byte equality observed |
| utility_version.test | 10 | 0.000797s | 0.000802s | 0.000808s | byte equality observed |
| version.test | 10 | 0.000803s | 0.000810s | 0.000809s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
