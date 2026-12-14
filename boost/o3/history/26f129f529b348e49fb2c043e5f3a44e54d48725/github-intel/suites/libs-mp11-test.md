# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.030118 | 0.059550 | 0.092337 | — | — | — |
| complex_h.test | COMPILE | 0.119504 | 0.247557 | 0.350027 | — | — | — |
| mp_size.test | RUN | 0.142898 | 0.849806 | 0.483204 | 0.001288 | 0.001267 | 0.001360 |
| mp_size_2.test | RUN | 0.012158 | 0.029147 | 0.042178 | 0.000466 | 0.000480 | 0.001091 |
| mp_empty.test | RUN | 0.130363 | 0.520993 | 0.458864 | 0.001358 | 0.001226 | 0.001291 |
| mp_empty_2.test | RUN | 0.012335 | 0.030410 | 0.044697 | 0.000470 | 0.000454 | 0.001263 |
| mp_assign.test | RUN | 0.151181 | 1.120932 | 0.623678 | 0.001107 | 0.001203 | 0.001192 |
| mp_assign_2.test | RUN | 0.012109 | 0.030175 | 0.044801 | 0.000478 | 0.000527 | 0.001177 |
| mp_clear.test | RUN | 0.136767 | 0.477526 | 0.469535 | 0.001182 | 0.001182 | 0.001097 |
| mp_clear_2.test | RUN | 0.012861 | 0.029460 | 0.043599 | 0.000417 | 0.000521 | 0.001139 |
| mp_front.test | RUN | 0.141640 | 0.770289 | 0.501715 | 0.001300 | 0.001189 | 0.001173 |
| mp_front_2.test | RUN | 0.012208 | 0.029487 | 0.044381 | 0.000406 | 0.000498 | 0.001316 |
| mp_pop_front.test | RUN | 0.145832 | 0.796767 | 0.517237 | 0.001209 | 0.001237 | 0.001267 |
| mp_pop_front_2.test | RUN | 0.012000 | 0.030128 | 0.041387 | 0.000385 | 0.000516 | 0.001081 |
| mp_second.test | RUN | 0.139932 | 0.506202 | 0.485870 | 0.001227 | 0.001216 | 0.001118 |
| mp_second_2.test | RUN | 0.012758 | 0.030156 | 0.045012 | 0.000449 | 0.000527 | 0.001248 |
| mp_third.test | RUN | 0.131324 | 0.464968 | 0.468088 | 0.001190 | 0.001306 | 0.001379 |
| mp_third_2.test | RUN | 0.012616 | 0.028126 | 0.044476 | 0.000539 | 0.000514 | 0.001128 |
| mp_push_front.test | RUN | 0.185019 | 1.729352 | 0.854033 | 0.001070 | 0.001394 | 0.001307 |
| mp_push_front_2.test | RUN | 0.012464 | 0.028708 | 0.043232 | 0.000547 | 0.000538 | 0.001179 |
| mp_push_back.test | RUN | 0.184086 | 1.719648 | 0.847610 | 0.001242 | 0.000935 | 0.001424 |
| mp_push_back_2.test | RUN | 0.012178 | 0.030573 | 0.045439 | 0.000540 | 0.000513 | 0.001265 |
| mp_rename.test | RUN | 0.172309 | 1.571174 | 0.719102 | 0.001294 | 0.001298 | 0.001153 |
| mp_rename_2.test | RUN | 0.012397 | 0.030358 | 0.045070 | 0.000441 | 0.000515 | 0.001220 |
| mp_append.test | RUN | 0.179012 | 1.814113 | 0.805192 | 0.001215 | 0.001454 | 0.001270 |
| mp_append_2.test | RUN | 0.402246 | 4.016282 | 1.086122 | 0.001297 | 0.001278 | 0.001258 |
| mp_append_3.test | RUN | 0.012283 | 0.030014 | 0.045310 | 0.000491 | 0.000498 | 0.001202 |
| mp_append_sf.test | RUN | 0.134372 | 0.428058 | 0.434930 | 0.001153 | 0.001279 | 0.001202 |
| mp_replace_front.test | RUN | 0.158413 | 1.262232 | 0.657352 | 0.001187 | 0.001258 | 0.001214 |
| mp_replace_front_2.test | RUN | 0.012456 | 0.030538 | 0.044777 | 0.000478 | 0.000480 | 0.001159 |
| mp_replace_second.test | RUN | 0.155037 | 0.816961 | 0.605059 | 0.001162 | 0.001037 | 0.001296 |
| mp_replace_second_2.test | RUN | 0.012784 | 0.030538 | 0.045004 | 0.000497 | 0.000543 | 0.001184 |
| mp_replace_third.test | RUN | 0.149377 | 0.677140 | 0.535740 | 0.001271 | 0.001212 | 0.001352 |
| mp_replace_third_2.test | RUN | 0.011787 | 0.029866 | 0.045267 | 0.000496 | 0.000460 | 0.001346 |
| mp_apply_q.test | RUN | 0.168728 | 1.561897 | 0.731452 | 0.001113 | 0.001251 | 0.001247 |
| mp_apply_q_sf.test | RUN | 0.136593 | 0.446612 | 0.452288 | 0.001136 | 0.001214 | 0.000945 |
| mp_is_list.test | RUN | 0.139621 | 0.524190 | 0.453936 | 0.001115 | 0.001104 | 0.001191 |
| mp_list_c.test | RUN | 0.144066 | 0.646941 | 0.525204 | 0.001194 | 0.001160 | 0.001212 |
| mp_transform_front.test | RUN | 0.156573 | 1.272795 | 0.634059 | 0.001268 | 0.001298 | 0.001105 |
| mp_transform_front_2.test | RUN | 0.012715 | 0.029984 | 0.044854 | 0.000440 | 0.000481 | 0.001338 |
| mp_transform_second.test | RUN | 0.152925 | 1.087451 | 0.579092 | 0.001176 | 0.001206 | 0.001073 |
| mp_transform_second_2.test | RUN | 0.011962 | 0.029915 | 0.043579 | 0.000474 | 0.000506 | 0.001089 |
| mp_transform_third.test | RUN | 0.143204 | 0.826952 | 0.523567 | 0.001295 | 0.001264 | 0.001283 |
| mp_transform_third_2.test | RUN | 0.010000 | 0.029696 | 0.043058 | 0.000501 | 0.000494 | 0.001128 |
| mp_list_v.test | RUN | 0.012893 | 0.029724 | 0.043823 | 0.000464 | 0.000467 | 0.001266 |
| mp_rename_v.test | RUN | 0.013119 | 0.029457 | 0.044878 | 0.000437 | 0.000448 | 0.001116 |
| mp_is_value_list.test | RUN | 0.127939 | 0.323421 | 0.417935 | 0.001172 | 0.001230 | 0.001232 |
| mp_transform.test | RUN | 0.331925 | 2.700237 | 1.387022 | 0.001331 | 0.001183 | 0.001202 |
| mp_transform_2.test | RUN | 0.127357 | 0.282524 | 0.400486 | 0.001223 | 0.001234 | 0.001294 |
| mp_transform_q.test | RUN | 0.321187 | 2.614172 | 1.312388 | 0.001311 | 0.001251 | 0.001133 |
| mp_transform_q_2.test | RUN | 0.339039 | 0.809083 | 1.698107 | 0.001200 | 0.001238 | 0.001285 |
| mp_transform_sf.test | RUN | 0.144291 | 0.447600 | 0.478667 | 0.001264 | 0.001333 | 0.001326 |
| mp_transform_if.test | RUN | 0.179518 | 1.290630 | 0.710094 | 0.001240 | 0.001042 | 0.001230 |
| mp_transform_if_q.test | RUN | 0.180669 | 1.283157 | 0.729379 | 0.001126 | 0.001272 | 0.001197 |
| mp_filter.test | RUN | 0.154873 | 0.746476 | 0.528742 | 0.001324 | 0.001265 | 0.001176 |
| mp_fill.test | RUN | 0.148093 | 0.562688 | 0.513967 | 0.001164 | 0.001283 | 0.001309 |
| mp_fill_2.test | RUN | 0.021315 | 0.045540 | 0.072229 | 0.000558 | 0.000522 | 0.001179 |
| mp_count.test | RUN | 0.292247 | 1.371192 | 0.783660 | 0.001305 | 0.001331 | 0.001136 |
| mp_count_if.test | RUN | 0.301146 | 1.370158 | 0.877618 | 0.001179 | 0.001160 | 0.001095 |
| mp_count_if_q.test | RUN | 0.153705 | 0.912688 | 0.500461 | 0.001156 | 0.001191 | 0.001107 |
| mp_contains.test | RUN | 0.145399 | 0.543788 | 0.468309 | 0.001306 | 0.001297 | 0.001075 |
| mp_starts_with.test | RUN | 0.147280 | 0.542741 | 0.496217 | 0.001147 | 0.001287 | 0.001327 |
| mp_starts_with_sf.test | RUN | 0.140332 | 0.458328 | 0.467816 | 0.001151 | 0.001239 | 0.001239 |
| mp_repeat.test | RUN | 0.214065 | 2.269697 | 0.919805 | 0.001256 | 0.001400 | 0.001185 |
| mp_repeat_2.test | RUN | 0.022044 | 0.048523 | 0.076147 | 0.000551 | 0.000495 | 0.001220 |
| mp_repeat_3.test | RUN | 0.183793 | 0.287061 | 0.467802 | 0.001302 | 0.001300 | 0.001253 |
| mp_product.test | RUN | 0.168483 | 1.397697 | 0.679019 | 0.001160 | 0.001370 | 0.001208 |
| mp_drop.test | RUN | 0.178905 | 1.709531 | 0.774523 | 0.001100 | 0.001294 | 0.001354 |
| mp_drop_2.test | RUN | 0.021459 | 0.047936 | 0.071297 | 0.000504 | 0.000521 | 0.001420 |
| mp_iota.test | RUN | 0.175652 | 1.458614 | 0.661918 | 0.001181 | 0.001293 | 0.001338 |
| mp_iota_2.test | RUN | 0.186209 | 1.739480 | 0.779465 | 0.001174 | 0.001317 | 0.001186 |
| mp_at.test | RUN | 0.151885 | 0.754585 | 0.550465 | 0.001063 | 0.001234 | 0.001218 |
| mp_at_2.test | RUN | 0.021829 | 0.048209 | 0.074261 | 0.000543 | 0.000502 | 0.001280 |
| mp_at_sf.test | RUN | 0.143649 | 0.456827 | 0.458453 | 0.001237 | 0.001262 | 0.001269 |
| mp_take.test | RUN | 0.246821 | 2.247597 | 0.932737 | 0.000937 | 0.001149 | 0.001332 |
| mp_take_2.test | RUN | 0.021910 | 0.047048 | 0.072263 | 0.000494 | 0.000495 | 0.001417 |
| mp_slice.test | RUN | 0.289093 | 2.289572 | 1.194139 | 0.001325 | 0.001328 | 0.001184 |
| mp_slice_2.test | RUN | 0.022126 | 0.046421 | 0.074091 | 0.000554 | 0.000509 | 0.001328 |
| mp_replace.test | RUN | 0.177499 | 1.163003 | 0.751138 | 0.001177 | 0.001365 | 0.001411 |
| mp_replace_if.test | RUN | 0.173141 | 1.028809 | 0.704377 | 0.001227 | 0.001168 | 0.001217 |
| mp_replace_if_q.test | RUN | 0.168025 | 1.005488 | 0.683305 | 0.001179 | 0.001186 | 0.001285 |
| mp_copy_if.test | RUN | 0.177436 | 1.451752 | 0.658962 | 0.001305 | 0.001246 | 0.001338 |
| mp_copy_if_q.test | RUN | 0.175657 | 1.449039 | 0.664873 | 0.001258 | 0.001278 | 0.001246 |
| mp_remove.test | RUN | 0.171843 | 0.958681 | 0.663367 | 0.001414 | 0.001312 | 0.001189 |
| mp_remove_if.test | RUN | 0.176683 | 1.513427 | 0.697543 | 0.001287 | 0.001332 | 0.001397 |
| mp_remove_if_q.test | RUN | 0.178509 | 1.536257 | 0.709658 | 0.001370 | 0.001322 | 0.001251 |
| mp_partition.test | RUN | 0.175932 | 1.433589 | 0.758930 | 0.001312 | 0.001135 | 0.001188 |
| mp_partition_q.test | RUN | 0.177250 | 1.425062 | 0.751207 | 0.001321 | 0.001324 | 0.001277 |
| mp_sort.test | RUN | 0.165294 | 1.022444 | 0.648991 | 0.001174 | 0.001311 | 0.001268 |
| mp_sort_q.test | RUN | 0.168678 | 1.013539 | 0.659917 | 0.001348 | 0.000889 | 0.001160 |
| mp_find.test | RUN | 0.163151 | 1.085410 | 0.569605 | 0.001219 | 0.001131 | 0.001135 |
| mp_find_if.test | RUN | 0.157154 | 0.996671 | 0.524127 | 0.001401 | 0.001259 | 0.001146 |
| mp_find_if_q.test | RUN | 0.170932 | 1.112263 | 0.651590 | 0.001259 | 0.001324 | 0.001249 |
| mp_reverse.test | RUN | 0.339067 | 3.034897 | 1.313133 | 0.001218 | 0.001314 | 0.001355 |
| mp_fold.test | RUN | 0.606129 | 2.312806 | 3.279228 | 0.001380 | 0.001309 | 0.001140 |
| mp_fold_q.test | RUN | 0.163009 | 1.007624 | 0.616503 | 0.001119 | 0.001277 | 0.001324 |
| mp_fold_q_sf.test | RUN | 0.143547 | 0.458647 | 0.471873 | 0.001194 | 0.001181 | 0.001236 |
| mp_reverse_fold.test | RUN | 0.293521 | 2.225544 | 0.935876 | 0.001312 | 0.001294 | 0.001221 |
| mp_reverse_fold_q.test | RUN | 0.167172 | 1.223484 | 0.663961 | 0.001265 | 0.001251 | 0.001124 |
| mp_unique.test | RUN | 0.166555 | 1.085464 | 0.651164 | 0.001176 | 0.001229 | 0.001260 |
| mp_unique_if.test | RUN | 0.305128 | 2.340328 | 1.027429 | 0.001244 | 0.001228 | 0.001287 |
| mp_unique_if_q.test | RUN | 0.255582 | 2.291857 | 0.837605 | 0.001145 | 0.001178 | 0.001178 |
| mp_all_of.test | RUN | 0.426335 | 1.228844 | 1.078725 | 0.001269 | 0.001146 | 0.001156 |
| mp_all_of_q.test | RUN | 0.141511 | 0.538408 | 0.473555 | 0.000963 | 0.001267 | 0.001300 |
| mp_any_of.test | RUN | 0.422620 | 1.271122 | 1.058819 | 0.001334 | 0.001180 | 0.001261 |
| mp_any_of_q.test | RUN | 0.141015 | 0.542271 | 0.453000 | 0.001374 | 0.001352 | 0.001362 |
| mp_none_of.test | RUN | 0.425258 | 1.292472 | 1.070248 | 0.001215 | 0.001319 | 0.001366 |
| mp_none_of_q.test | RUN | 0.139316 | 0.536185 | 0.466340 | 0.001040 | 0.001378 | 0.001226 |
| mp_replace_at.test | RUN | 0.170731 | 1.091128 | 0.729715 | 0.001278 | 0.001424 | 0.001164 |
| mp_replace_at_c.test | RUN | 0.179258 | 1.099026 | 0.738920 | 0.001180 | 0.001179 | 0.001231 |
| mp_for_each.test | RUN | 0.167726 | 0.710988 | 0.739474 | 0.001119 | 0.001003 | 0.001117 |
| mp_insert.test | RUN | 0.274185 | 2.293171 | 1.059989 | 0.001169 | 0.001237 | 0.001279 |
| mp_insert_2.test | RUN | 0.022382 | 0.047403 | 0.069780 | 0.000487 | 0.000526 | 0.001045 |
| mp_erase.test | RUN | 0.300942 | 2.427736 | 1.236010 | 0.001350 | 0.001232 | 0.001141 |
| mp_erase_2.test | RUN | 0.022682 | 0.044670 | 0.070003 | 0.000472 | 0.000525 | 0.001226 |
| mp_with_index.test | RUN | 0.390126 | 4.880554 | 2.682256 | 0.001698 | 0.001611 | 0.001521 |
| mp_with_index_cx.test | RUN | 0.002396 | 0.014285 | 0.022742 | 0.000474 | 0.000518 | 0.001216 |
| mp_from_sequence.test | RUN | 0.176941 | 1.274678 | 0.697552 | 0.001148 | 0.001255 | 0.001302 |
| mp_from_sequence_2.test | RUN | 0.189457 | 1.501540 | 0.777432 | 0.001352 | 0.001279 | 0.001326 |
| mp_from_sequence_3.test | RUN | 0.153452 | 0.648832 | 0.536811 | 0.001388 | 0.001260 | 0.001185 |
| mp_min_element.test | RUN | 0.148509 | 0.593734 | 0.497905 | 0.001125 | 0.001187 | 0.001110 |
| mp_min_element_2.test | RUN | 0.022798 | 0.046589 | 0.074299 | 0.000493 | 0.000515 | 0.001125 |
| mp_min_element_q.test | RUN | 0.146759 | 0.591235 | 0.490389 | 0.001264 | 0.001254 | 0.001135 |
| mp_min_element_q_2.test | RUN | 0.023962 | 0.046682 | 0.074586 | 0.000516 | 0.000485 | 0.001235 |
| mp_max_element.test | RUN | 0.150047 | 0.587668 | 0.491342 | 0.001216 | 0.001221 | 0.001242 |
| mp_max_element_2.test | RUN | 0.021470 | 0.045853 | 0.073721 | 0.000532 | 0.000494 | 0.001352 |
| mp_max_element_q.test | RUN | 0.148490 | 0.590074 | 0.496610 | 0.001279 | 0.001278 | 0.001290 |
| mp_max_element_q_2.test | RUN | 0.022914 | 0.047094 | 0.066122 | 0.000504 | 0.000480 | 0.001157 |
| mp_nth_element.test | RUN | 0.167271 | 0.837583 | 0.611509 | 0.001231 | 0.001149 | 0.001276 |
| mp_nth_element_q.test | RUN | 0.165208 | 0.832283 | 0.604262 | 0.001225 | 0.001194 | 0.001018 |
| mp_back.test | RUN | 0.161975 | 0.690891 | 0.569095 | 0.001176 | 0.001284 | 0.001113 |
| mp_back_2.test | RUN | 0.022909 | 0.048358 | 0.072577 | 0.000476 | 0.000495 | 0.001125 |
| mp_pop_back.test | RUN | 0.460663 | 4.626643 | 1.231585 | 0.001312 | 0.001271 | 0.001139 |
| mp_pop_back_2.test | RUN | 0.023759 | 0.046912 | 0.067895 | 0.000469 | 0.000487 | 0.001187 |
| mp_flatten.test | RUN | 0.187552 | 1.637851 | 0.832371 | 0.001161 | 0.001333 | 0.001119 |
| mp_rotate_left.test | RUN | 0.188822 | 1.760707 | 0.798826 | 0.001334 | 0.001281 | 0.001159 |
| mp_rotate_right.test | RUN | 0.187134 | 1.774475 | 0.821670 | 0.001279 | 0.001226 | 0.001177 |
| mp_power_set.test | RUN | 0.184929 | 1.708684 | 0.802920 | 0.001370 | 0.001334 | 0.000988 |
| mp_partial_sum.test | RUN | 0.254134 | 2.245976 | 0.939809 | 0.001203 | 0.001205 | 0.001066 |
| mp_iterate.test | RUN | 0.165407 | 0.676087 | 0.633508 | 0.001437 | 0.001318 | 0.000854 |
| mp_pairwise_fold.test | RUN | 0.189726 | 1.569373 | 0.836911 | 0.001215 | 0.001312 | 0.001167 |
| mp_pairwise_fold_q.test | RUN | 0.151035 | 0.447933 | 0.449207 | 0.001327 | 0.001296 | 0.001178 |
| mp_sliding_fold.test | RUN | 0.374202 | 2.964974 | 1.552757 | 0.001383 | 0.001388 | 0.001373 |
| mp_sliding_fold_q.test | RUN | 0.371011 | 2.994538 | 1.534904 | 0.001195 | 0.001214 | 0.001157 |
| mp_intersperse.test | RUN | 0.178076 | 1.117362 | 0.708595 | 0.001185 | 0.001319 | 0.001313 |
| mp_split.test | RUN | 0.259072 | 2.159582 | 0.995200 | 0.001132 | 0.001284 | 0.001225 |
| mp_join.test | RUN | 0.202756 | 1.825883 | 0.893537 | 0.001201 | 0.001225 | 0.001291 |
| integral.test | RUN | 0.151410 | 0.799470 | 0.536955 | 0.001168 | 0.001382 | 0.001519 |
| mp_value.test | RUN | 0.009312 | 0.025916 | 0.034279 | 0.000491 | 0.000477 | 0.001224 |
| mp_identity.test | RUN | 0.147369 | 0.724620 | 0.498947 | 0.001131 | 0.001172 | 0.001255 |
| mp_inherit.test | RUN | 0.138133 | 0.513994 | 0.486368 | 0.001154 | 0.001232 | 0.001197 |
| mp_if.test | RUN | 0.139096 | 0.584421 | 0.468376 | 0.001286 | 0.001136 | 0.001248 |
| mp_if_sf.test | RUN | 0.134897 | 0.433322 | 0.439122 | 0.001158 | 0.001261 | 0.001230 |
| mp_eval_if.test | RUN | 0.144606 | 0.634544 | 0.502605 | 0.001220 | 0.001258 | 0.001160 |
| mp_eval_if_sf.test | RUN | 0.135033 | 0.441724 | 0.423751 | 0.001255 | 0.001410 | 0.001107 |
| mp_valid.test | RUN | 0.137471 | 0.444350 | 0.443173 | 0.001314 | 0.001308 | 0.001312 |
| mp_defer.test | RUN | 0.150166 | 0.769184 | 0.536015 | 0.001286 | 0.001266 | 0.001320 |
| mp_quote.test | RUN | 0.152544 | 0.773188 | 0.552953 | 0.001232 | 0.001391 | 0.001259 |
| mp_invoke_q.test | RUN | 0.164139 | 1.011670 | 0.617858 | 0.001217 | 0.001326 | 0.001193 |
| mp_invoke_q_sf.test | RUN | 0.136653 | 0.442479 | 0.434866 | 0.001294 | 0.001336 | 0.001194 |
| mp_quote_trait.test | RUN | 0.152089 | 0.850539 | 0.540041 | 0.001245 | 0.001300 | 0.001227 |
| mp_cond.test | RUN | 0.141320 | 0.515161 | 0.461256 | 0.001304 | 0.001453 | 0.001083 |
| mp_cond_sf.test | RUN | 0.137890 | 0.438254 | 0.436035 | 0.001163 | 0.001301 | 0.001087 |
| mp_not_fn.test | RUN | 0.133075 | 0.433198 | 0.425969 | 0.001320 | 0.001372 | 0.001137 |
| mp_eval_if_not.test | RUN | 0.145774 | 0.625229 | 0.489604 | 0.001250 | 0.001242 | 0.001201 |
| mp_eval_or.test | RUN | 0.137787 | 0.337637 | 0.445673 | 0.001326 | 0.001354 | 0.001237 |
| mp_compose.test | RUN | 0.152153 | 1.040583 | 0.587076 | 0.001333 | 0.001202 | 0.001060 |
| mp_valid_and_true.test | RUN | 0.137629 | 0.529925 | 0.462117 | 0.001315 | 0.001293 | 0.001210 |
| mp_compose_sf.test | COMPILE | 0.031598 | 0.058197 | 0.100698 | — | — | — |
| integer_sequence.test | RUN | 0.169457 | 1.037383 | 0.661953 | 0.001157 | 0.001276 | 0.001222 |
| tuple_for_each.test | RUN | 0.137318 | 0.378810 | 0.486168 | 0.001248 | 0.001281 | 0.001178 |
| tuple_for_each_cx.test | COMPILE | 0.024739 | 0.052231 | 0.079063 | — | — | — |
| tuple_apply.test | RUN | 0.144048 | 0.369141 | 0.472284 | 0.001312 | 0.001342 | 0.001307 |
| tuple_apply_cx.test | COMPILE | 0.037933 | 0.073995 | 0.112566 | — | — | — |
| construct_from_tuple.test | RUN | 0.141317 | 0.400291 | 0.462711 | 0.001166 | 0.001299 | 0.001289 |
| construct_from_tuple_cx.test | COMPILE | 0.038948 | 0.074529 | 0.112433 | — | — | — |
| tuple_transform.test | RUN | 0.221643 | 0.821812 | 0.910860 | 0.001264 | 0.001218 | 0.001108 |
| tuple_transform_2.test | RUN | 0.195709 | 0.585654 | 0.837364 | 0.001270 | 0.001231 | 0.001135 |
| tuple_transform_cx.test | COMPILE | 0.031586 | 0.073117 | 0.104200 | — | — | — |
| mp_set_contains.test | RUN | 0.142445 | 0.542071 | 0.469731 | 0.001280 | 0.001244 | 0.001308 |
| mp_set_push_back.test | RUN | 0.181752 | 1.688892 | 0.818706 | 0.001238 | 0.001282 | 0.001203 |
| mp_set_push_front.test | RUN | 0.243114 | 2.024785 | 0.942492 | 0.001300 | 0.001296 | 0.001180 |
| mp_is_set.test | RUN | 0.139237 | 0.541602 | 0.480604 | 0.001376 | 0.001242 | 0.001368 |
| mp_set_union.test | RUN | 0.181876 | 1.440263 | 0.777609 | 0.001184 | 0.001340 | 0.001206 |
| mp_set_union_sf.test | RUN | 0.136167 | 0.433120 | 0.445034 | 0.001285 | 0.001371 | 0.001132 |
| mp_set_difference.test | RUN | 0.168446 | 1.110763 | 0.668051 | 0.001209 | 0.001373 | 0.000989 |
| mp_set_difference_sf.test | RUN | 0.134059 | 0.425221 | 0.447519 | 0.001309 | 0.001394 | 0.001019 |
| mp_set_intersection.test | RUN | 0.167857 | 1.119054 | 0.640607 | 0.001271 | 0.001149 | 0.001285 |
| mp_set_intersection_sf.test | RUN | 0.136026 | 0.433464 | 0.436887 | 0.001226 | 0.001286 | 0.001235 |
| mp_all.test | RUN | 0.142607 | 0.533635 | 0.472081 | 0.001219 | 0.001346 | 0.001150 |
| mp_all_2.test | RUN | 0.436044 | 1.150880 | 1.072034 | 0.001274 | 0.001249 | 0.001257 |
| mp_and.test | RUN | 0.137061 | 0.535011 | 0.460662 | 0.001333 | 0.001337 | 0.001288 |
| mp_any.test | RUN | 0.144665 | 0.520322 | 0.481852 | 0.001282 | 0.001243 | 0.001289 |
| mp_any_2.test | RUN | 0.433290 | 1.158488 | 1.045452 | 0.001338 | 0.001310 | 0.001309 |
| mp_or.test | RUN | 0.143192 | 0.522943 | 0.476734 | 0.001294 | 0.001269 | 0.001249 |
| mp_same.test | RUN | 0.289597 | 0.896565 | 0.747480 | 0.001176 | 0.001181 | 0.001153 |
| mp_plus.test | RUN | 0.143317 | 0.635374 | 0.505863 | 0.001081 | 0.001268 | 0.001088 |
| mp_less.test | RUN | 0.143517 | 0.518104 | 0.448257 | 0.001255 | 0.001118 | 0.001299 |
| mp_min.test | RUN | 0.138908 | 0.487628 | 0.462735 | 0.001332 | 0.001392 | 0.001155 |
| mp_max.test | RUN | 0.141186 | 0.545497 | 0.473028 | 0.001114 | 0.001083 | 0.001270 |
| mp_similar.test | RUN | 0.139303 | 0.533199 | 0.467358 | 0.001290 | 0.001161 | 0.001112 |
| mp_map_find.test | RUN | 0.162806 | 0.985721 | 0.636600 | 0.001174 | 0.001164 | 0.001289 |
| mp_map_find_2.test | RUN | 0.137592 | 0.377878 | 0.534054 | 0.001270 | 0.001226 | 0.001271 |
| mp_map_find_3.test | RUN | 0.152008 | 0.375443 | 0.526172 | 0.001109 | 0.001112 | 0.001100 |
| mp_map_find_4.test | RUN | 0.144467 | 0.348918 | 0.481557 | 0.001291 | 0.001216 | 0.001118 |
| mp_map_contains.test | RUN | 0.147870 | 0.554443 | 0.491920 | 0.001414 | 0.001268 | 0.001256 |
| mp_map_insert.test | RUN | 0.195513 | 1.881422 | 0.884458 | 0.001160 | 0.001330 | 0.001084 |
| mp_map_replace.test | RUN | 0.264379 | 2.176141 | 1.029100 | 0.001284 | 0.001310 | 0.001237 |
| mp_map_erase.test | RUN | 0.193625 | 1.603426 | 0.863331 | 0.001142 | 0.001193 | 0.001283 |
| mp_map_update.test | RUN | 0.173193 | 1.029623 | 0.669357 | 0.001265 | 0.001330 | 0.001192 |
| mp_map_update_q.test | RUN | 0.168898 | 1.030796 | 0.644417 | 0.001252 | 0.001179 | 0.001127 |
| mp_map_keys.test | RUN | 0.168843 | 0.904610 | 0.629779 | 0.001250 | 0.001227 | 0.001183 |
| mp_is_map.test | RUN | 0.149865 | 0.553892 | 0.505984 | 0.001244 | 0.001229 | 0.001292 |
| mp_bind.test | RUN | 0.185638 | 1.669867 | 0.782419 | 0.001248 | 0.001279 | 0.001347 |
| mp_bind_q.test | RUN | 0.166274 | 1.025181 | 0.609910 | 0.001138 | 0.001285 | 0.001123 |
| mp_bind_front.test | RUN | 0.161983 | 1.120875 | 0.595453 | 0.001169 | 0.001263 | 0.001095 |
| mp_bind_back.test | RUN | 0.162330 | 1.132778 | 0.590483 | 0.001123 | 0.001154 | 0.000908 |
| mp_lambda.test | RUN | 0.377327 | 3.385130 | 1.636234 | 0.001133 | 0.000905 | 0.001098 |
| mpl.test | RUN | 0.325406 | 0.862409 | 1.265560 | 0.001179 | 0.001155 | 0.001138 |
| mpl_list.test | RUN | 0.181077 | 0.646371 | 0.583716 | 0.001336 | 0.001116 | 0.001167 |
| mpl_tuple.test | RUN | 0.181964 | 0.652908 | 0.590641 | 0.001150 | 0.001202 | 0.001179 |
| version.test | RUN | 0.090649 | 0.233826 | 0.299518 | 0.001143 | 0.001290 | 0.001257 |
| mp11_version.test | RUN | 0.111848 | 0.264278 | 0.352604 | 0.001149 | 0.001230 | 0.001286 |
| list_version.test | RUN | 0.094009 | 0.239355 | 0.298535 | 0.001231 | 0.001138 | 0.001416 |
| algorithm_version.test | RUN | 0.105701 | 0.253662 | 0.325686 | 0.001276 | 0.001380 | 0.001111 |
| integral_version.test | RUN | 0.091410 | 0.232440 | 0.292301 | 0.001186 | 0.001100 | 0.001068 |
| utility_version.test | RUN | 0.091422 | 0.235003 | 0.291574 | 0.001161 | 0.001204 | 0.001262 |
| function_version.test | RUN | 0.094065 | 0.239637 | 0.311104 | 0.001284 | 0.001338 | 0.001201 |
| map_version.test | RUN | 0.106971 | 0.253825 | 0.321363 | 0.001178 | 0.001167 | 0.001089 |
| set_version.test | RUN | 0.095523 | 0.243830 | 0.306323 | 0.001211 | 0.001073 | 0.001056 |
| bind_version.test | RUN | 0.104683 | 0.254031 | 0.322226 | 0.001319 | 0.001249 | 0.001147 |
| integer_sequence_version.test | RUN | 0.092113 | 0.235623 | 0.225560 | 0.001278 | 0.001147 | 0.000894 |
| tuple_version.test | RUN | 0.107698 | 0.251103 | 0.301133 | 0.000895 | 0.001111 | 0.000872 |
| mpl_version.test | RUN | 0.074919 | 0.174679 | 0.304802 | 0.000920 | 0.000960 | 0.000831 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.002×, 0.999× | 0.997× |
| clang | 1.089× | 1.089×, 1.088× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000730s | 0.000714s | 0.000748s | byte equality observed |
| bind_version.test | 10 | 0.000749s | 0.000745s | 0.000762s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000733s | 0.000749s | 0.000727s | byte equality observed |
| function_version.test | 10 | 0.000748s | 0.000715s | 0.000757s | byte equality observed |
| integer_sequence.test | 10 | 0.000754s | 0.000741s | 0.000737s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000755s | 0.000744s | 0.000747s | byte equality observed |
| integral.test | 10 | 0.000755s | 0.000740s | 0.000762s | byte equality observed |
| integral_version.test | 10 | 0.000736s | 0.000750s | 0.000764s | byte equality observed |
| list_version.test | 10 | 0.000748s | 0.000722s | 0.000775s | byte equality observed |
| map_version.test | 10 | 0.000742s | 0.000745s | 0.000776s | byte equality observed |
| mp11_version.test | 10 | 0.000744s | 0.000749s | 0.000748s | byte equality observed |
| mp_all.test | 10 | 0.000731s | 0.000757s | 0.000788s | byte equality observed |
| mp_all_2.test | 10 | 0.000726s | 0.000744s | 0.000832s | byte equality observed |
| mp_all_of.test | 10 | 0.000751s | 0.000747s | 0.000839s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000725s | 0.000746s | 0.000824s | byte equality observed |
| mp_and.test | 10 | 0.000737s | 0.000743s | 0.000829s | byte equality observed |
| mp_any.test | 10 | 0.000745s | 0.000739s | 0.000830s | byte equality observed |
| mp_any_2.test | 10 | 0.000761s | 0.000757s | 0.000798s | byte equality observed |
| mp_any_of.test | 10 | 0.000754s | 0.000744s | 0.000823s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000755s | 0.000756s | 0.000813s | byte equality observed |
| mp_append.test | 10 | 0.000777s | 0.000761s | 0.000813s | byte equality observed |
| mp_append_2.test | 10 | 0.000812s | 0.000772s | 0.000834s | byte equality observed |
| mp_append_3.test | 10 | 0.000382s | 0.000353s | 0.000802s | byte equality observed |
| mp_append_sf.test | 10 | 0.000804s | 0.000757s | 0.000814s | byte equality observed |
| mp_apply_q.test | 10 | 0.000810s | 0.000744s | 0.000826s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000816s | 0.000738s | 0.000810s | byte equality observed |
| mp_assign.test | 10 | 0.000804s | 0.000747s | 0.000814s | byte equality observed |
| mp_assign_2.test | 10 | 0.000373s | 0.000344s | 0.000805s | byte equality observed |
| mp_at.test | 10 | 0.000799s | 0.000763s | 0.000818s | byte equality observed |
| mp_at_2.test | 10 | 0.000378s | 0.000369s | 0.000789s | byte equality observed |
| mp_at_sf.test | 10 | 0.000831s | 0.000770s | 0.000833s | byte equality observed |
| mp_back.test | 10 | 0.000808s | 0.000795s | 0.000839s | byte equality observed |
| mp_back_2.test | 10 | 0.000379s | 0.000380s | 0.000785s | byte equality observed |
| mp_bind.test | 10 | 0.000809s | 0.000805s | 0.000807s | byte equality observed |
| mp_bind_back.test | 10 | 0.000811s | 0.000799s | 0.000777s | byte equality observed |
| mp_bind_front.test | 10 | 0.000836s | 0.000833s | 0.000806s | byte equality observed |
| mp_bind_q.test | 10 | 0.000816s | 0.000820s | 0.000795s | byte equality observed |
| mp_clear.test | 10 | 0.000808s | 0.000815s | 0.000793s | byte equality observed |
| mp_clear_2.test | 10 | 0.000375s | 0.000371s | 0.000788s | byte equality observed |
| mp_compose.test | 10 | 0.000821s | 0.000803s | 0.000819s | byte equality observed |
| mp_cond.test | 10 | 0.000823s | 0.000796s | 0.000855s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000819s | 0.000832s | 0.000802s | byte equality observed |
| mp_contains.test | 10 | 0.000795s | 0.000831s | 0.000818s | byte equality observed |
| mp_copy_if.test | 10 | 0.000816s | 0.000830s | 0.000831s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000820s | 0.000826s | 0.000808s | byte equality observed |
| mp_count.test | 10 | 0.000798s | 0.000826s | 0.000796s | byte equality observed |
| mp_count_if.test | 10 | 0.000784s | 0.000803s | 0.000812s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000824s | 0.000811s | 0.000788s | byte equality observed |
| mp_defer.test | 10 | 0.000831s | 0.000834s | 0.000857s | byte equality observed |
| mp_drop.test | 10 | 0.000820s | 0.000828s | 0.000822s | byte equality observed |
| mp_drop_2.test | 10 | 0.000378s | 0.000380s | 0.000816s | byte equality observed |
| mp_empty.test | 10 | 0.000798s | 0.000793s | 0.000799s | byte equality observed |
| mp_empty_2.test | 10 | 0.000373s | 0.000374s | 0.000811s | byte equality observed |
| mp_erase.test | 10 | 0.000817s | 0.000834s | 0.000794s | byte equality observed |
| mp_erase_2.test | 10 | 0.000380s | 0.000367s | 0.000775s | byte equality observed |
| mp_eval_if.test | 10 | 0.000828s | 0.000839s | 0.000814s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000792s | 0.000798s | 0.000813s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000814s | 0.000824s | 0.000799s | byte equality observed |
| mp_eval_or.test | 10 | 0.000816s | 0.000783s | 0.000811s | byte equality observed |
| mp_fill.test | 10 | 0.000804s | 0.000810s | 0.000819s | byte equality observed |
| mp_fill_2.test | 10 | 0.000379s | 0.000377s | 0.000789s | byte equality observed |
| mp_filter.test | 10 | 0.000812s | 0.000798s | 0.000801s | byte equality observed |
| mp_find.test | 10 | 0.000792s | 0.000806s | 0.000807s | byte equality observed |
| mp_find_if.test | 10 | 0.000802s | 0.000800s | 0.000800s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000792s | 0.000809s | 0.000814s | byte equality observed |
| mp_flatten.test | 10 | 0.000820s | 0.000839s | 0.000785s | byte equality observed |
| mp_fold.test | 10 | 0.000827s | 0.000816s | 0.000794s | byte equality observed |
| mp_fold_q.test | 10 | 0.000812s | 0.000830s | 0.000801s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000815s | 0.000806s | 0.000814s | byte equality observed |
| mp_for_each.test | 10 | 0.000829s | 0.000784s | 0.000823s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000830s | 0.000801s | 0.000818s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000807s | 0.000820s | 0.000821s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000829s | 0.000827s | 0.000812s | byte equality observed |
| mp_front.test | 10 | 0.000798s | 0.000802s | 0.000816s | byte equality observed |
| mp_front_2.test | 10 | 0.000379s | 0.000364s | 0.000783s | byte equality observed |
| mp_identity.test | 10 | 0.000835s | 0.000822s | 0.000811s | byte equality observed |
| mp_if.test | 10 | 0.000803s | 0.000821s | 0.000806s | byte equality observed |
| mp_if_sf.test | 10 | 0.000813s | 0.000805s | 0.000796s | byte equality observed |
| mp_inherit.test | 10 | 0.000813s | 0.000800s | 0.000806s | byte equality observed |
| mp_insert.test | 10 | 0.000815s | 0.000826s | 0.000792s | byte equality observed |
| mp_insert_2.test | 10 | 0.000379s | 0.000370s | 0.000814s | byte equality observed |
| mp_intersperse.test | 10 | 0.000822s | 0.000828s | 0.000836s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000784s | 0.000819s | 0.000820s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000808s | 0.000793s | 0.000794s | byte equality observed |
| mp_iota.test | 10 | 0.000828s | 0.000811s | 0.000792s | byte equality observed |
| mp_iota_2.test | 10 | 0.000837s | 0.000843s | 0.000820s | byte equality observed |
| mp_is_list.test | 10 | 0.000832s | 0.000815s | 0.000798s | byte equality observed |
| mp_is_map.test | 10 | 0.000802s | 0.000831s | 0.000809s | byte equality observed |
| mp_is_set.test | 10 | 0.000803s | 0.000789s | 0.000806s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000839s | 0.000814s | 0.000781s | byte equality observed |
| mp_iterate.test | 10 | 0.000800s | 0.000828s | 0.000797s | byte equality observed |
| mp_join.test | 10 | 0.000808s | 0.000830s | 0.000842s | byte equality observed |
| mp_lambda.test | 10 | 0.000832s | 0.000832s | 0.000815s | byte equality observed |
| mp_less.test | 10 | 0.000812s | 0.000807s | 0.000823s | byte equality observed |
| mp_list_c.test | 10 | 0.000795s | 0.000818s | 0.000825s | byte equality observed |
| mp_list_v.test | 10 | 0.000380s | 0.000372s | 0.000837s | byte equality observed |
| mp_map_contains.test | 10 | 0.000807s | 0.000806s | 0.000800s | byte equality observed |
| mp_map_erase.test | 10 | 0.000810s | 0.000825s | 0.000804s | byte equality observed |
| mp_map_find.test | 10 | 0.000794s | 0.000831s | 0.000812s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000815s | 0.000829s | 0.000821s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000811s | 0.000849s | 0.000785s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000807s | 0.000853s | 0.000816s | byte equality observed |
| mp_map_insert.test | 10 | 0.000804s | 0.000826s | 0.000783s | byte equality observed |
| mp_map_keys.test | 10 | 0.000815s | 0.000845s | 0.000795s | byte equality observed |
| mp_map_replace.test | 10 | 0.000814s | 0.000822s | 0.000818s | byte equality observed |
| mp_map_update.test | 10 | 0.000804s | 0.000827s | 0.000821s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000800s | 0.000841s | 0.000803s | byte equality observed |
| mp_max.test | 10 | 0.000795s | 0.000797s | 0.000829s | byte equality observed |
| mp_max_element.test | 10 | 0.000801s | 0.000794s | 0.000825s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000374s | 0.000374s | 0.000785s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000810s | 0.000791s | 0.000791s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000379s | 0.000371s | 0.000803s | byte equality observed |
| mp_min.test | 10 | 0.000798s | 0.000842s | 0.000790s | byte equality observed |
| mp_min_element.test | 10 | 0.000818s | 0.000828s | 0.000785s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000374s | 0.000372s | 0.000768s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000806s | 0.000785s | 0.000817s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000382s | 0.000371s | 0.000801s | byte equality observed |
| mp_none_of.test | 10 | 0.000813s | 0.000806s | 0.000815s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000770s | 0.000792s | 0.000828s | byte equality observed |
| mp_not_fn.test | 10 | 0.000816s | 0.000799s | 0.000788s | byte equality observed |
| mp_nth_element.test | 10 | 0.000835s | 0.000826s | 0.000811s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000836s | 0.000805s | 0.000806s | byte equality observed |
| mp_or.test | 10 | 0.000850s | 0.000796s | 0.000823s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000816s | 0.000819s | 0.000856s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000812s | 0.000816s | 0.000841s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000831s | 0.000844s | 0.000817s | byte equality observed |
| mp_partition.test | 10 | 0.000822s | 0.000822s | 0.000802s | byte equality observed |
| mp_partition_q.test | 10 | 0.000799s | 0.000793s | 0.000813s | byte equality observed |
| mp_plus.test | 10 | 0.000828s | 0.000790s | 0.000804s | byte equality observed |
| mp_pop_back.test | 10 | 0.000820s | 0.000807s | 0.000800s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000384s | 0.000371s | 0.000779s | byte equality observed |
| mp_pop_front.test | 10 | 0.000816s | 0.000798s | 0.000803s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000377s | 0.000380s | 0.000818s | byte equality observed |
| mp_power_set.test | 10 | 0.000810s | 0.000816s | 0.000822s | byte equality observed |
| mp_product.test | 10 | 0.000829s | 0.000820s | 0.000836s | byte equality observed |
| mp_push_back.test | 10 | 0.000812s | 0.000806s | 0.000808s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000374s | 0.000372s | 0.000805s | byte equality observed |
| mp_push_front.test | 10 | 0.000817s | 0.000817s | 0.000811s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000376s | 0.000364s | 0.000804s | byte equality observed |
| mp_quote.test | 10 | 0.000817s | 0.000847s | 0.000792s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000809s | 0.000856s | 0.000805s | byte equality observed |
| mp_remove.test | 10 | 0.000792s | 0.000807s | 0.000828s | byte equality observed |
| mp_remove_if.test | 10 | 0.000804s | 0.000810s | 0.000811s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000826s | 0.000815s | 0.000855s | byte equality observed |
| mp_rename.test | 10 | 0.000802s | 0.000806s | 0.000842s | byte equality observed |
| mp_rename_2.test | 10 | 0.000385s | 0.000372s | 0.000790s | byte equality observed |
| mp_rename_v.test | 10 | 0.000372s | 0.000366s | 0.000785s | byte equality observed |
| mp_repeat.test | 10 | 0.000800s | 0.000802s | 0.000792s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000369s | 0.000367s | 0.000788s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000808s | 0.000822s | 0.000798s | byte equality observed |
| mp_replace.test | 10 | 0.000803s | 0.000813s | 0.000815s | byte equality observed |
| mp_replace_at.test | 10 | 0.000794s | 0.000833s | 0.000802s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000806s | 0.000825s | 0.000810s | byte equality observed |
| mp_replace_front.test | 10 | 0.000806s | 0.000838s | 0.000807s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000373s | 0.000370s | 0.000774s | byte equality observed |
| mp_replace_if.test | 10 | 0.000789s | 0.000794s | 0.000802s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000794s | 0.000825s | 0.000814s | byte equality observed |
| mp_replace_second.test | 10 | 0.000811s | 0.000803s | 0.000812s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000378s | 0.000375s | 0.000821s | byte equality observed |
| mp_replace_third.test | 10 | 0.000817s | 0.000797s | 0.000816s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000372s | 0.000376s | 0.000840s | byte equality observed |
| mp_reverse.test | 10 | 0.000816s | 0.000836s | 0.000817s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000829s | 0.000840s | 0.000825s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000806s | 0.000831s | 0.000817s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000826s | 0.000822s | 0.000778s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000827s | 0.000798s | 0.000804s | byte equality observed |
| mp_same.test | 10 | 0.000812s | 0.000812s | 0.000793s | byte equality observed |
| mp_second.test | 10 | 0.000811s | 0.000808s | 0.000817s | byte equality observed |
| mp_second_2.test | 10 | 0.000373s | 0.000371s | 0.000830s | byte equality observed |
| mp_set_contains.test | 10 | 0.000810s | 0.000819s | 0.000789s | byte equality observed |
| mp_set_difference.test | 10 | 0.000813s | 0.000830s | 0.000783s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000811s | 0.000818s | 0.000808s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000791s | 0.000824s | 0.000812s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000817s | 0.000820s | 0.000788s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000805s | 0.000800s | 0.000833s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000838s | 0.000832s | 0.000794s | byte equality observed |
| mp_set_union.test | 10 | 0.000822s | 0.000837s | 0.000823s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000825s | 0.000839s | 0.000805s | byte equality observed |
| mp_similar.test | 10 | 0.000830s | 0.000850s | 0.000817s | byte equality observed |
| mp_size.test | 10 | 0.000819s | 0.000798s | 0.000803s | byte equality observed |
| mp_size_2.test | 10 | 0.000371s | 0.000378s | 0.000779s | byte equality observed |
| mp_slice.test | 10 | 0.000826s | 0.000826s | 0.000788s | byte equality observed |
| mp_slice_2.test | 10 | 0.000374s | 0.000373s | 0.000767s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000811s | 0.000795s | 0.000801s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000797s | 0.000798s | 0.000825s | byte equality observed |
| mp_sort.test | 10 | 0.000798s | 0.000811s | 0.000809s | byte equality observed |
| mp_sort_q.test | 10 | 0.000787s | 0.000814s | 0.000829s | byte equality observed |
| mp_split.test | 10 | 0.000827s | 0.000805s | 0.000833s | byte equality observed |
| mp_starts_with.test | 10 | 0.000834s | 0.000808s | 0.000840s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000819s | 0.000801s | 0.000858s | byte equality observed |
| mp_take.test | 10 | 0.000827s | 0.000815s | 0.000801s | byte equality observed |
| mp_take_2.test | 10 | 0.000375s | 0.000365s | 0.000827s | byte equality observed |
| mp_third.test | 10 | 0.000811s | 0.000793s | 0.000833s | byte equality observed |
| mp_third_2.test | 10 | 0.000371s | 0.000368s | 0.000787s | byte equality observed |
| mp_transform.test | 10 | 0.000815s | 0.000812s | 0.000813s | byte equality observed |
| mp_transform_2.test | 10 | 0.000773s | 0.000771s | 0.000819s | byte equality observed |
| mp_transform_front.test | 10 | 0.000800s | 0.000811s | 0.000798s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000377s | 0.000373s | 0.000810s | byte equality observed |
| mp_transform_if.test | 10 | 0.000814s | 0.000831s | 0.000808s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000806s | 0.000828s | 0.000848s | byte equality observed |
| mp_transform_q.test | 10 | 0.000816s | 0.000831s | 0.000823s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000801s | 0.000798s | 0.000827s | byte equality observed |
| mp_transform_second.test | 10 | 0.000802s | 0.000831s | 0.000805s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000376s | 0.000375s | 0.000817s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000803s | 0.000810s | 0.000783s | byte equality observed |
| mp_transform_third.test | 10 | 0.000797s | 0.000817s | 0.000812s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000369s | 0.000370s | 0.000744s | byte equality observed |
| mp_unique.test | 10 | 0.000790s | 0.000811s | 0.000790s | byte equality observed |
| mp_unique_if.test | 10 | 0.000809s | 0.000802s | 0.000796s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000812s | 0.000846s | 0.000811s | byte equality observed |
| mp_valid.test | 10 | 0.000794s | 0.000778s | 0.000851s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000814s | 0.000803s | 0.000811s | byte equality observed |
| mp_value.test | 10 | 0.000382s | 0.000376s | 0.000803s | byte equality observed |
| mp_with_index.test | 10 | 0.001127s | 0.001079s | 0.001041s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000376s | 0.000370s | 0.000779s | byte equality observed |
| mpl.test | 10 | 0.000814s | 0.000799s | 0.000803s | byte equality observed |
| mpl_list.test | 10 | 0.000811s | 0.000800s | 0.000793s | byte equality observed |
| mpl_tuple.test | 10 | 0.000808s | 0.000807s | 0.000835s | byte equality observed |
| mpl_version.test | 10 | 0.000824s | 0.000769s | 0.000825s | byte equality observed |
| set_version.test | 10 | 0.000824s | 0.000772s | 0.000800s | byte equality observed |
| tuple_apply.test | 10 | 0.000847s | 0.000792s | 0.000814s | byte equality observed |
| tuple_for_each.test | 10 | 0.000813s | 0.000805s | 0.000805s | byte equality observed |
| tuple_transform.test | 10 | 0.000797s | 0.000815s | 0.000830s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000798s | 0.000841s | 0.000779s | byte equality observed |
| tuple_version.test | 10 | 0.000814s | 0.000803s | 0.000796s | byte equality observed |
| utility_version.test | 10 | 0.000814s | 0.000792s | 0.000798s | byte equality observed |
| version.test | 10 | 0.000807s | 0.000822s | 0.000809s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
