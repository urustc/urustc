# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.029477 | 0.058246 | 0.083932 | — | — | — |
| complex_h.test | COMPILE | 0.119959 | 0.253274 | 0.366609 | — | — | — |
| mp_size.test | RUN | 0.142413 | 0.847299 | 0.487269 | 0.001235 | 0.001138 | 0.001185 |
| mp_size_2.test | RUN | 0.012132 | 0.029014 | 0.042033 | 0.000500 | 0.000526 | 0.001093 |
| mp_empty.test | RUN | 0.127878 | 0.511971 | 0.432356 | 0.001217 | 0.001316 | 0.001136 |
| mp_empty_2.test | RUN | 0.011441 | 0.030304 | 0.044816 | 0.000433 | 0.000503 | 0.001167 |
| mp_assign.test | RUN | 0.164532 | 1.122990 | 0.613630 | 0.001237 | 0.001324 | 0.001068 |
| mp_assign_2.test | RUN | 0.012329 | 0.030153 | 0.044443 | 0.000491 | 0.000546 | 0.001079 |
| mp_clear.test | RUN | 0.138274 | 0.478743 | 0.439159 | 0.001232 | 0.001281 | 0.001092 |
| mp_clear_2.test | RUN | 0.012905 | 0.028847 | 0.043033 | 0.000432 | 0.000478 | 0.001155 |
| mp_front.test | RUN | 0.137542 | 0.756980 | 0.526161 | 0.001144 | 0.001156 | 0.001245 |
| mp_front_2.test | RUN | 0.010902 | 0.028658 | 0.045098 | 0.000464 | 0.000470 | 0.000990 |
| mp_pop_front.test | RUN | 0.141929 | 0.793249 | 0.524391 | 0.001186 | 0.001160 | 0.001125 |
| mp_pop_front_2.test | RUN | 0.011799 | 0.029018 | 0.041607 | 0.000485 | 0.000497 | 0.001155 |
| mp_second.test | RUN | 0.144310 | 0.500955 | 0.468639 | 0.001220 | 0.001338 | 0.001030 |
| mp_second_2.test | RUN | 0.011445 | 0.029610 | 0.043867 | 0.000512 | 0.000479 | 0.001077 |
| mp_third.test | RUN | 0.135460 | 0.461406 | 0.459823 | 0.001268 | 0.001211 | 0.001152 |
| mp_third_2.test | RUN | 0.012468 | 0.027677 | 0.043491 | 0.000516 | 0.000463 | 0.001066 |
| mp_push_front.test | RUN | 0.182494 | 1.698824 | 0.837619 | 0.001134 | 0.001381 | 0.001238 |
| mp_push_front_2.test | RUN | 0.012776 | 0.028803 | 0.039838 | 0.000452 | 0.000495 | 0.001066 |
| mp_push_back.test | RUN | 0.188139 | 1.687122 | 0.837845 | 0.001225 | 0.001158 | 0.001126 |
| mp_push_back_2.test | RUN | 0.011906 | 0.027192 | 0.044269 | 0.000520 | 0.000431 | 0.001217 |
| mp_rename.test | RUN | 0.172238 | 1.575595 | 0.719270 | 0.001293 | 0.001257 | 0.001184 |
| mp_rename_2.test | RUN | 0.012681 | 0.028366 | 0.044855 | 0.000474 | 0.000516 | 0.001138 |
| mp_append.test | RUN | 0.183819 | 1.779344 | 0.794248 | 0.001197 | 0.001282 | 0.001147 |
| mp_append_2.test | RUN | 0.451562 | 3.982502 | 1.058740 | 0.001268 | 0.001308 | 0.001144 |
| mp_append_3.test | RUN | 0.010887 | 0.029046 | 0.040923 | 0.000462 | 0.000551 | 0.001037 |
| mp_append_sf.test | RUN | 0.136111 | 0.424748 | 0.429826 | 0.001240 | 0.001269 | 0.001051 |
| mp_replace_front.test | RUN | 0.167106 | 1.246815 | 0.637868 | 0.001200 | 0.001200 | 0.001207 |
| mp_replace_front_2.test | RUN | 0.012166 | 0.027912 | 0.042770 | 0.000441 | 0.000412 | 0.001120 |
| mp_replace_second.test | RUN | 0.157777 | 0.804644 | 0.590070 | 0.001144 | 0.001237 | 0.001215 |
| mp_replace_second_2.test | RUN | 0.011979 | 0.027858 | 0.045228 | 0.000438 | 0.000508 | 0.001079 |
| mp_replace_third.test | RUN | 0.148647 | 0.667244 | 0.533653 | 0.001210 | 0.001156 | 0.001156 |
| mp_replace_third_2.test | RUN | 0.012032 | 0.029640 | 0.044222 | 0.000456 | 0.000455 | 0.001106 |
| mp_apply_q.test | RUN | 0.175634 | 1.567059 | 0.712210 | 0.001180 | 0.001288 | 0.001157 |
| mp_apply_q_sf.test | RUN | 0.135589 | 0.434819 | 0.437041 | 0.001376 | 0.001184 | 0.001179 |
| mp_is_list.test | RUN | 0.137821 | 0.522681 | 0.455752 | 0.001089 | 0.001178 | 0.001104 |
| mp_list_c.test | RUN | 0.147501 | 0.627313 | 0.503032 | 0.001219 | 0.001214 | 0.001074 |
| mp_transform_front.test | RUN | 0.161132 | 1.260241 | 0.621529 | 0.001234 | 0.001267 | 0.001134 |
| mp_transform_front_2.test | RUN | 0.012448 | 0.029986 | 0.043882 | 0.000499 | 0.000462 | 0.001220 |
| mp_transform_second.test | RUN | 0.153542 | 1.077157 | 0.565189 | 0.001303 | 0.001321 | 0.001091 |
| mp_transform_second_2.test | RUN | 0.012147 | 0.029203 | 0.045505 | 0.000455 | 0.000498 | 0.001127 |
| mp_transform_third.test | RUN | 0.144678 | 0.822886 | 0.509712 | 0.001198 | 0.001260 | 0.001205 |
| mp_transform_third_2.test | RUN | 0.012139 | 0.029324 | 0.044530 | 0.000489 | 0.000492 | 0.001153 |
| mp_list_v.test | RUN | 0.011992 | 0.030131 | 0.040688 | 0.000415 | 0.000520 | 0.001164 |
| mp_rename_v.test | RUN | 0.011852 | 0.029772 | 0.042768 | 0.000457 | 0.000488 | 0.001019 |
| mp_is_value_list.test | RUN | 0.130628 | 0.321021 | 0.416559 | 0.001463 | 0.001185 | 0.001210 |
| mp_transform.test | RUN | 0.363714 | 2.678521 | 1.365159 | 0.001244 | 0.001397 | 0.001098 |
| mp_transform_2.test | RUN | 0.126504 | 0.284387 | 0.382015 | 0.001224 | 0.001385 | 0.001229 |
| mp_transform_q.test | RUN | 0.354230 | 2.547350 | 1.321940 | 0.001189 | 0.001308 | 0.001184 |
| mp_transform_q_2.test | RUN | 0.335379 | 0.809522 | 1.660253 | 0.001202 | 0.001124 | 0.001436 |
| mp_transform_sf.test | RUN | 0.142613 | 0.451393 | 0.465399 | 0.001284 | 0.001324 | 0.001196 |
| mp_transform_if.test | RUN | 0.176637 | 1.273976 | 0.702831 | 0.001518 | 0.001231 | 0.001164 |
| mp_transform_if_q.test | RUN | 0.177338 | 1.281958 | 0.705902 | 0.001251 | 0.001141 | 0.001227 |
| mp_filter.test | RUN | 0.157588 | 0.745150 | 0.529634 | 0.001126 | 0.001366 | 0.001150 |
| mp_fill.test | RUN | 0.151705 | 0.562965 | 0.502532 | 0.001206 | 0.001122 | 0.001334 |
| mp_fill_2.test | RUN | 0.021882 | 0.043767 | 0.072344 | 0.000522 | 0.000429 | 0.001216 |
| mp_count.test | RUN | 0.296970 | 1.346239 | 0.784442 | 0.001092 | 0.001130 | 0.001134 |
| mp_count_if.test | RUN | 0.307242 | 1.381297 | 0.857135 | 0.001136 | 0.001263 | 0.001193 |
| mp_count_if_q.test | RUN | 0.150453 | 0.908072 | 0.499661 | 0.001243 | 0.001283 | 0.001204 |
| mp_contains.test | RUN | 0.140151 | 0.542477 | 0.466555 | 0.001030 | 0.001320 | 0.001184 |
| mp_starts_with.test | RUN | 0.147552 | 0.530412 | 0.491552 | 0.001426 | 0.001182 | 0.001293 |
| mp_starts_with_sf.test | RUN | 0.143317 | 0.457415 | 0.437493 | 0.001074 | 0.001236 | 0.001176 |
| mp_repeat.test | RUN | 0.198732 | 2.296877 | 0.916349 | 0.001201 | 0.001225 | 0.001130 |
| mp_repeat_2.test | RUN | 0.021883 | 0.047711 | 0.072831 | 0.000399 | 0.000494 | 0.001318 |
| mp_repeat_3.test | RUN | 0.184507 | 0.282797 | 0.463828 | 0.001285 | 0.001346 | 0.001182 |
| mp_product.test | RUN | 0.163913 | 1.384023 | 0.661707 | 0.001219 | 0.001231 | 0.000864 |
| mp_drop.test | RUN | 0.183039 | 1.716842 | 0.754693 | 0.001240 | 0.001332 | 0.001264 |
| mp_drop_2.test | RUN | 0.021853 | 0.047657 | 0.073153 | 0.000467 | 0.000542 | 0.001270 |
| mp_iota.test | RUN | 0.174537 | 1.434375 | 0.667422 | 0.001265 | 0.001250 | 0.001268 |
| mp_iota_2.test | RUN | 0.188962 | 1.752272 | 0.763161 | 0.001203 | 0.001322 | 0.001359 |
| mp_at.test | RUN | 0.154792 | 0.744410 | 0.533947 | 0.001203 | 0.001256 | 0.001144 |
| mp_at_2.test | RUN | 0.021931 | 0.047791 | 0.074827 | 0.000485 | 0.000566 | 0.001201 |
| mp_at_sf.test | RUN | 0.144553 | 0.455663 | 0.461278 | 0.001309 | 0.001277 | 0.001214 |
| mp_take.test | RUN | 0.241668 | 2.259353 | 0.914029 | 0.001191 | 0.001462 | 0.001321 |
| mp_take_2.test | RUN | 0.022202 | 0.045787 | 0.069103 | 0.000483 | 0.000435 | 0.001173 |
| mp_slice.test | RUN | 0.314379 | 2.295109 | 1.164372 | 0.001249 | 0.001320 | 0.001153 |
| mp_slice_2.test | RUN | 0.022115 | 0.044916 | 0.075512 | 0.000503 | 0.000526 | 0.001188 |
| mp_replace.test | RUN | 0.177952 | 1.144755 | 0.735444 | 0.001224 | 0.001191 | 0.001197 |
| mp_replace_if.test | RUN | 0.171445 | 1.021505 | 0.686863 | 0.001191 | 0.001219 | 0.001156 |
| mp_replace_if_q.test | RUN | 0.174937 | 1.004925 | 0.689450 | 0.001276 | 0.001251 | 0.001238 |
| mp_copy_if.test | RUN | 0.172146 | 1.435230 | 0.630667 | 0.001216 | 0.000993 | 0.001159 |
| mp_copy_if_q.test | RUN | 0.174933 | 1.457789 | 0.651625 | 0.001127 | 0.001378 | 0.001255 |
| mp_remove.test | RUN | 0.170218 | 0.950399 | 0.657690 | 0.001171 | 0.001183 | 0.001248 |
| mp_remove_if.test | RUN | 0.180775 | 1.508398 | 0.698432 | 0.001199 | 0.001417 | 0.001233 |
| mp_remove_if_q.test | RUN | 0.182127 | 1.524839 | 0.685427 | 0.001321 | 0.001236 | 0.001264 |
| mp_partition.test | RUN | 0.176941 | 1.424214 | 0.748154 | 0.001302 | 0.001312 | 0.001184 |
| mp_partition_q.test | RUN | 0.178653 | 1.442334 | 0.742247 | 0.001214 | 0.001501 | 0.001083 |
| mp_sort.test | RUN | 0.164016 | 1.019426 | 0.643666 | 0.001016 | 0.001331 | 0.001154 |
| mp_sort_q.test | RUN | 0.169284 | 1.021436 | 0.641901 | 0.001554 | 0.001327 | 0.001105 |
| mp_find.test | RUN | 0.162607 | 1.093840 | 0.543034 | 0.001237 | 0.001341 | 0.001277 |
| mp_find_if.test | RUN | 0.156668 | 1.011435 | 0.529242 | 0.001102 | 0.001239 | 0.001279 |
| mp_find_if_q.test | RUN | 0.169034 | 1.118225 | 0.649577 | 0.001125 | 0.001281 | 0.001206 |
| mp_reverse.test | RUN | 0.365660 | 3.026690 | 1.283361 | 0.001102 | 0.001312 | 0.001285 |
| mp_fold.test | RUN | 0.642836 | 2.348697 | 3.234767 | 0.001108 | 0.001336 | 0.001067 |
| mp_fold_q.test | RUN | 0.162473 | 1.011360 | 0.607505 | 0.001437 | 0.001230 | 0.001261 |
| mp_fold_q_sf.test | RUN | 0.142110 | 0.460324 | 0.461727 | 0.001134 | 0.001317 | 0.001209 |
| mp_reverse_fold.test | RUN | 0.317613 | 2.230897 | 0.913949 | 0.001311 | 0.001260 | 0.000931 |
| mp_reverse_fold_q.test | RUN | 0.166669 | 1.233101 | 0.658443 | 0.001147 | 0.001319 | 0.001173 |
| mp_unique.test | RUN | 0.165332 | 1.095590 | 0.647184 | 0.001174 | 0.001225 | 0.001072 |
| mp_unique_if.test | RUN | 0.334523 | 2.365196 | 1.019579 | 0.001210 | 0.001436 | 0.001263 |
| mp_unique_if_q.test | RUN | 0.275527 | 2.343476 | 0.815062 | 0.001279 | 0.001345 | 0.001195 |
| mp_all_of.test | RUN | 0.423897 | 1.218635 | 1.060224 | 0.001220 | 0.001258 | 0.001172 |
| mp_all_of_q.test | RUN | 0.144948 | 0.515087 | 0.477128 | 0.001201 | 0.001331 | 0.001285 |
| mp_any_of.test | RUN | 0.417860 | 1.280880 | 1.053445 | 0.001449 | 0.001244 | 0.001144 |
| mp_any_of_q.test | RUN | 0.148320 | 0.510099 | 0.457260 | 0.001304 | 0.001242 | 0.001197 |
| mp_none_of.test | RUN | 0.413915 | 1.293273 | 1.044698 | 0.001275 | 0.001282 | 0.001061 |
| mp_none_of_q.test | RUN | 0.143823 | 0.535783 | 0.445897 | 0.001304 | 0.001296 | 0.001141 |
| mp_replace_at.test | RUN | 0.178976 | 1.078915 | 0.708619 | 0.001133 | 0.001383 | 0.001287 |
| mp_replace_at_c.test | RUN | 0.178919 | 1.102096 | 0.722267 | 0.001108 | 0.001099 | 0.001156 |
| mp_for_each.test | RUN | 0.170332 | 0.712095 | 0.724533 | 0.001175 | 0.001292 | 0.001155 |
| mp_insert.test | RUN | 0.297951 | 2.288620 | 1.060539 | 0.001169 | 0.001277 | 0.001283 |
| mp_insert_2.test | RUN | 0.022042 | 0.047624 | 0.071946 | 0.000469 | 0.000471 | 0.001151 |
| mp_erase.test | RUN | 0.334121 | 2.418132 | 1.202690 | 0.001264 | 0.001355 | 0.001184 |
| mp_erase_2.test | RUN | 0.021748 | 0.044983 | 0.070141 | 0.000477 | 0.000525 | 0.001094 |
| mp_with_index.test | RUN | 0.431672 | 4.815682 | 2.663308 | 0.001684 | 0.001540 | 0.001370 |
| mp_with_index_cx.test | RUN | 0.002087 | 0.014337 | 0.022338 | 0.000478 | 0.000485 | 0.001164 |
| mp_from_sequence.test | RUN | 0.177842 | 1.251066 | 0.678894 | 0.001335 | 0.001222 | 0.001189 |
| mp_from_sequence_2.test | RUN | 0.188886 | 1.506839 | 0.769284 | 0.001261 | 0.001173 | 0.001295 |
| mp_from_sequence_3.test | RUN | 0.154970 | 0.643123 | 0.532230 | 0.001554 | 0.001330 | 0.001200 |
| mp_min_element.test | RUN | 0.151073 | 0.593795 | 0.489112 | 0.001143 | 0.001340 | 0.001174 |
| mp_min_element_2.test | RUN | 0.022304 | 0.046348 | 0.071970 | 0.000521 | 0.000489 | 0.001217 |
| mp_min_element_q.test | RUN | 0.150114 | 0.584473 | 0.483787 | 0.001275 | 0.001182 | 0.001065 |
| mp_min_element_q_2.test | RUN | 0.020588 | 0.044465 | 0.068553 | 0.000490 | 0.000431 | 0.001173 |
| mp_max_element.test | RUN | 0.148259 | 0.589829 | 0.472765 | 0.001318 | 0.001346 | 0.001128 |
| mp_max_element_2.test | RUN | 0.020672 | 0.045649 | 0.071733 | 0.000467 | 0.000439 | 0.001095 |
| mp_max_element_q.test | RUN | 0.149415 | 0.597237 | 0.488724 | 0.001296 | 0.001241 | 0.001178 |
| mp_max_element_q_2.test | RUN | 0.020605 | 0.045380 | 0.068184 | 0.000476 | 0.000473 | 0.001232 |
| mp_nth_element.test | RUN | 0.162270 | 0.826646 | 0.598073 | 0.001346 | 0.001295 | 0.001158 |
| mp_nth_element_q.test | RUN | 0.163961 | 0.834135 | 0.602366 | 0.001158 | 0.001288 | 0.001195 |
| mp_back.test | RUN | 0.162245 | 0.696723 | 0.571259 | 0.001204 | 0.001262 | 0.001126 |
| mp_back_2.test | RUN | 0.021286 | 0.045830 | 0.069598 | 0.000496 | 0.000543 | 0.000856 |
| mp_pop_back.test | RUN | 0.502506 | 4.614571 | 1.204382 | 0.001112 | 0.001312 | 0.001074 |
| mp_pop_back_2.test | RUN | 0.021943 | 0.047180 | 0.069276 | 0.000520 | 0.000485 | 0.000976 |
| mp_flatten.test | RUN | 0.187428 | 1.640083 | 0.806984 | 0.001312 | 0.001255 | 0.001225 |
| mp_rotate_left.test | RUN | 0.190072 | 1.756277 | 0.790491 | 0.001121 | 0.001259 | 0.001023 |
| mp_rotate_right.test | RUN | 0.190616 | 1.756869 | 0.792302 | 0.001223 | 0.001243 | 0.001027 |
| mp_power_set.test | RUN | 0.190067 | 1.706333 | 0.802673 | 0.001304 | 0.001318 | 0.001040 |
| mp_partial_sum.test | RUN | 0.277996 | 2.242565 | 0.920458 | 0.001217 | 0.001302 | 0.001117 |
| mp_iterate.test | RUN | 0.164970 | 0.670592 | 0.620732 | 0.001345 | 0.001349 | 0.001169 |
| mp_pairwise_fold.test | RUN | 0.189576 | 1.573313 | 0.810699 | 0.001111 | 0.001268 | 0.001087 |
| mp_pairwise_fold_q.test | RUN | 0.147159 | 0.447536 | 0.456738 | 0.001232 | 0.001371 | 0.001305 |
| mp_sliding_fold.test | RUN | 0.415147 | 2.967808 | 1.538648 | 0.001386 | 0.001102 | 0.001299 |
| mp_sliding_fold_q.test | RUN | 0.407119 | 2.988548 | 1.549618 | 0.001264 | 0.001159 | 0.001353 |
| mp_intersperse.test | RUN | 0.178757 | 1.111797 | 0.703571 | 0.001184 | 0.001280 | 0.001199 |
| mp_split.test | RUN | 0.282359 | 2.157774 | 0.996648 | 0.001188 | 0.001255 | 0.001141 |
| mp_join.test | RUN | 0.200078 | 1.809271 | 0.879524 | 0.001288 | 0.001221 | 0.001182 |
| integral.test | RUN | 0.154594 | 0.800978 | 0.527747 | 0.001303 | 0.001276 | 0.001084 |
| mp_value.test | RUN | 0.009385 | 0.025673 | 0.035135 | 0.000470 | 0.000452 | 0.001189 |
| mp_identity.test | RUN | 0.142894 | 0.727391 | 0.510200 | 0.001166 | 0.001267 | 0.001155 |
| mp_inherit.test | RUN | 0.142397 | 0.505865 | 0.472672 | 0.001196 | 0.001322 | 0.001022 |
| mp_if.test | RUN | 0.141223 | 0.586673 | 0.464922 | 0.001263 | 0.001109 | 0.001075 |
| mp_if_sf.test | RUN | 0.137076 | 0.431386 | 0.420958 | 0.001268 | 0.001286 | 0.001091 |
| mp_eval_if.test | RUN | 0.141817 | 0.626555 | 0.483418 | 0.001307 | 0.001216 | 0.001116 |
| mp_eval_if_sf.test | RUN | 0.139418 | 0.439814 | 0.430930 | 0.001158 | 0.001357 | 0.001241 |
| mp_valid.test | RUN | 0.133862 | 0.446620 | 0.432779 | 0.001234 | 0.001218 | 0.001130 |
| mp_defer.test | RUN | 0.151953 | 0.749126 | 0.527675 | 0.001159 | 0.001196 | 0.001124 |
| mp_quote.test | RUN | 0.151352 | 0.773441 | 0.544845 | 0.001157 | 0.001231 | 0.001229 |
| mp_invoke_q.test | RUN | 0.164871 | 1.018183 | 0.607049 | 0.001082 | 0.001293 | 0.001095 |
| mp_invoke_q_sf.test | RUN | 0.136468 | 0.435215 | 0.415513 | 0.001205 | 0.001242 | 0.001186 |
| mp_quote_trait.test | RUN | 0.153886 | 0.844815 | 0.524986 | 0.001206 | 0.001326 | 0.001182 |
| mp_cond.test | RUN | 0.139548 | 0.507400 | 0.462086 | 0.001149 | 0.001182 | 0.001247 |
| mp_cond_sf.test | RUN | 0.139512 | 0.444557 | 0.420499 | 0.001284 | 0.001151 | 0.001090 |
| mp_not_fn.test | RUN | 0.133831 | 0.441743 | 0.425692 | 0.001148 | 0.001369 | 0.001109 |
| mp_eval_if_not.test | RUN | 0.146854 | 0.621708 | 0.475255 | 0.001240 | 0.001220 | 0.001202 |
| mp_eval_or.test | RUN | 0.135783 | 0.335647 | 0.441328 | 0.001254 | 0.001061 | 0.001113 |
| mp_compose.test | RUN | 0.158578 | 1.037417 | 0.582990 | 0.001218 | 0.001192 | 0.001102 |
| mp_valid_and_true.test | RUN | 0.138968 | 0.521805 | 0.455784 | 0.001268 | 0.001254 | 0.001027 |
| mp_compose_sf.test | COMPILE | 0.032628 | 0.059629 | 0.096924 | — | — | — |
| integer_sequence.test | RUN | 0.169695 | 1.020132 | 0.657690 | 0.001179 | 0.001304 | 0.001184 |
| tuple_for_each.test | RUN | 0.142537 | 0.375415 | 0.468429 | 0.001158 | 0.001181 | 0.001306 |
| tuple_for_each_cx.test | COMPILE | 0.024893 | 0.054271 | 0.077806 | — | — | — |
| tuple_apply.test | RUN | 0.146861 | 0.376487 | 0.473935 | 0.001308 | 0.001294 | 0.001273 |
| tuple_apply_cx.test | COMPILE | 0.037139 | 0.073912 | 0.110853 | — | — | — |
| construct_from_tuple.test | RUN | 0.144265 | 0.402830 | 0.473920 | 0.001201 | 0.001346 | 0.001106 |
| construct_from_tuple_cx.test | COMPILE | 0.037484 | 0.074211 | 0.104630 | — | — | — |
| tuple_transform.test | RUN | 0.220004 | 0.803429 | 0.895957 | 0.001319 | 0.001088 | 0.001118 |
| tuple_transform_2.test | RUN | 0.194177 | 0.589925 | 0.813961 | 0.001137 | 0.001168 | 0.001262 |
| tuple_transform_cx.test | COMPILE | 0.032661 | 0.071953 | 0.106991 | — | — | — |
| mp_set_contains.test | RUN | 0.139069 | 0.535711 | 0.466544 | 0.001210 | 0.001261 | 0.001230 |
| mp_set_push_back.test | RUN | 0.191272 | 1.673080 | 0.799220 | 0.001187 | 0.001262 | 0.001189 |
| mp_set_push_front.test | RUN | 0.263468 | 2.009960 | 0.926938 | 0.001315 | 0.001250 | 0.001073 |
| mp_is_set.test | RUN | 0.142365 | 0.541725 | 0.471838 | 0.001196 | 0.001236 | 0.001360 |
| mp_set_union.test | RUN | 0.185958 | 1.431926 | 0.764202 | 0.001263 | 0.001198 | 0.001115 |
| mp_set_union_sf.test | RUN | 0.137371 | 0.424605 | 0.427865 | 0.001138 | 0.001176 | 0.001144 |
| mp_set_difference.test | RUN | 0.168581 | 1.093993 | 0.659641 | 0.001213 | 0.001205 | 0.001096 |
| mp_set_difference_sf.test | RUN | 0.138991 | 0.423797 | 0.442288 | 0.001175 | 0.001206 | 0.001256 |
| mp_set_intersection.test | RUN | 0.168616 | 1.107916 | 0.632706 | 0.001268 | 0.001252 | 0.001038 |
| mp_set_intersection_sf.test | RUN | 0.136516 | 0.430667 | 0.431611 | 0.001209 | 0.001273 | 0.001129 |
| mp_all.test | RUN | 0.142012 | 0.522418 | 0.470660 | 0.001185 | 0.001256 | 0.001201 |
| mp_all_2.test | RUN | 0.431095 | 1.139695 | 1.061619 | 0.001338 | 0.001291 | 0.001152 |
| mp_and.test | RUN | 0.143827 | 0.532508 | 0.460354 | 0.001234 | 0.001184 | 0.001112 |
| mp_any.test | RUN | 0.139242 | 0.524298 | 0.473548 | 0.001259 | 0.001378 | 0.001059 |
| mp_any_2.test | RUN | 0.430395 | 1.123638 | 1.029930 | 0.001355 | 0.001288 | 0.001169 |
| mp_or.test | RUN | 0.138003 | 0.537390 | 0.479712 | 0.001279 | 0.001244 | 0.001186 |
| mp_same.test | RUN | 0.290585 | 0.878846 | 0.743048 | 0.001317 | 0.001303 | 0.001303 |
| mp_plus.test | RUN | 0.147127 | 0.635875 | 0.514492 | 0.001164 | 0.001202 | 0.001081 |
| mp_less.test | RUN | 0.146362 | 0.518857 | 0.449995 | 0.001349 | 0.001127 | 0.001043 |
| mp_min.test | RUN | 0.136051 | 0.488002 | 0.454846 | 0.001351 | 0.001231 | 0.001150 |
| mp_max.test | RUN | 0.144551 | 0.537840 | 0.453121 | 0.001142 | 0.000857 | 0.001082 |
| mp_similar.test | RUN | 0.137563 | 0.528400 | 0.457408 | 0.001189 | 0.001237 | 0.001144 |
| mp_map_find.test | RUN | 0.168627 | 0.974664 | 0.624344 | 0.001286 | 0.001194 | 0.001185 |
| mp_map_find_2.test | RUN | 0.154377 | 0.381461 | 0.521407 | 0.001330 | 0.001168 | 0.001157 |
| mp_map_find_3.test | RUN | 0.153039 | 0.369787 | 0.519090 | 0.001156 | 0.001172 | 0.001086 |
| mp_map_find_4.test | RUN | 0.145442 | 0.350759 | 0.476737 | 0.001266 | 0.001251 | 0.001081 |
| mp_map_contains.test | RUN | 0.148939 | 0.536742 | 0.483338 | 0.001338 | 0.001276 | 0.001263 |
| mp_map_insert.test | RUN | 0.195157 | 1.856366 | 0.892101 | 0.001212 | 0.001298 | 0.001132 |
| mp_map_replace.test | RUN | 0.284909 | 2.133523 | 1.009610 | 0.001249 | 0.001282 | 0.001072 |
| mp_map_erase.test | RUN | 0.195177 | 1.589182 | 0.832946 | 0.001321 | 0.001343 | 0.000943 |
| mp_map_update.test | RUN | 0.168850 | 1.029893 | 0.651671 | 0.001348 | 0.001358 | 0.001023 |
| mp_map_update_q.test | RUN | 0.168307 | 1.032338 | 0.643087 | 0.001091 | 0.001151 | 0.001199 |
| mp_map_keys.test | RUN | 0.165555 | 0.911145 | 0.623578 | 0.001129 | 0.001216 | 0.000960 |
| mp_is_map.test | RUN | 0.150147 | 0.540918 | 0.499133 | 0.001165 | 0.001263 | 0.001257 |
| mp_bind.test | RUN | 0.189551 | 1.643383 | 0.749590 | 0.001276 | 0.001173 | 0.001181 |
| mp_bind_q.test | RUN | 0.167982 | 1.019402 | 0.603695 | 0.001206 | 0.001335 | 0.001209 |
| mp_bind_front.test | RUN | 0.161776 | 1.127256 | 0.588236 | 0.001225 | 0.001217 | 0.001078 |
| mp_bind_back.test | RUN | 0.164809 | 1.143627 | 0.587504 | 0.001097 | 0.001388 | 0.001171 |
| mp_lambda.test | RUN | 0.419477 | 3.389668 | 1.580775 | 0.001299 | 0.000897 | 0.001269 |
| mpl.test | RUN | 0.341029 | 0.873331 | 1.268074 | 0.001119 | 0.001300 | 0.001339 |
| mpl_list.test | RUN | 0.179534 | 0.657599 | 0.574292 | 0.001375 | 0.001286 | 0.001088 |
| mpl_tuple.test | RUN | 0.178538 | 0.657188 | 0.566693 | 0.001108 | 0.001305 | 0.001289 |
| version.test | RUN | 0.089345 | 0.235472 | 0.300022 | 0.001474 | 0.001395 | 0.001239 |
| mp11_version.test | RUN | 0.111841 | 0.269864 | 0.331140 | 0.001005 | 0.001313 | 0.001106 |
| list_version.test | RUN | 0.094402 | 0.242192 | 0.298730 | 0.001370 | 0.001356 | 0.001300 |
| algorithm_version.test | RUN | 0.103951 | 0.256018 | 0.326720 | 0.001207 | 0.001360 | 0.001095 |
| integral_version.test | RUN | 0.087860 | 0.234397 | 0.291861 | 0.001166 | 0.001357 | 0.001196 |
| utility_version.test | RUN | 0.092028 | 0.235886 | 0.294221 | 0.001306 | 0.001183 | 0.001286 |
| function_version.test | RUN | 0.094440 | 0.240630 | 0.304455 | 0.001088 | 0.001195 | 0.001305 |
| map_version.test | RUN | 0.103409 | 0.250663 | 0.317938 | 0.001200 | 0.001235 | 0.001096 |
| set_version.test | RUN | 0.092212 | 0.236155 | 0.300143 | 0.001312 | 0.001163 | 0.001245 |
| bind_version.test | RUN | 0.104159 | 0.253265 | 0.324345 | 0.000826 | 0.001156 | 0.001257 |
| integer_sequence_version.test | RUN | 0.091094 | 0.232419 | 0.291146 | 0.001203 | 0.001285 | 0.000783 |
| tuple_version.test | RUN | 0.102017 | 0.257052 | 0.237210 | 0.000862 | 0.001403 | 0.001198 |
| mpl_version.test | RUN | 0.075051 | 0.209711 | 0.314613 | 0.000932 | 0.000931 | 0.000836 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 1.002×, 1.000× | 0.996× |
| clang | 1.101× | 1.101×, 1.102× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000718s | 0.000705s | 0.000712s | byte equality observed |
| bind_version.test | 10 | 0.000724s | 0.000728s | 0.000739s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000731s | 0.000742s | 0.000727s | byte equality observed |
| function_version.test | 10 | 0.000723s | 0.000738s | 0.000737s | byte equality observed |
| integer_sequence.test | 10 | 0.000732s | 0.000728s | 0.000733s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000718s | 0.000708s | 0.000722s | byte equality observed |
| integral.test | 10 | 0.000712s | 0.000737s | 0.000724s | byte equality observed |
| integral_version.test | 10 | 0.000719s | 0.000731s | 0.000718s | byte equality observed |
| list_version.test | 10 | 0.000726s | 0.000728s | 0.000731s | byte equality observed |
| map_version.test | 10 | 0.000738s | 0.000727s | 0.000732s | byte equality observed |
| mp11_version.test | 10 | 0.000735s | 0.000726s | 0.000744s | byte equality observed |
| mp_all.test | 10 | 0.000729s | 0.000737s | 0.000784s | byte equality observed |
| mp_all_2.test | 10 | 0.000733s | 0.000732s | 0.000768s | byte equality observed |
| mp_all_of.test | 10 | 0.000730s | 0.000739s | 0.000783s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000733s | 0.000727s | 0.000816s | byte equality observed |
| mp_and.test | 10 | 0.000737s | 0.000736s | 0.000813s | byte equality observed |
| mp_any.test | 10 | 0.000727s | 0.000743s | 0.000796s | byte equality observed |
| mp_any_2.test | 10 | 0.000733s | 0.000717s | 0.000797s | byte equality observed |
| mp_any_of.test | 10 | 0.000725s | 0.000738s | 0.000798s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000729s | 0.000726s | 0.000796s | byte equality observed |
| mp_append.test | 10 | 0.000726s | 0.000725s | 0.000817s | byte equality observed |
| mp_append_2.test | 10 | 0.000736s | 0.000762s | 0.000801s | byte equality observed |
| mp_append_3.test | 10 | 0.000345s | 0.000350s | 0.000798s | byte equality observed |
| mp_append_sf.test | 10 | 0.000737s | 0.000746s | 0.000793s | byte equality observed |
| mp_apply_q.test | 10 | 0.000728s | 0.000746s | 0.000788s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000733s | 0.000734s | 0.000794s | byte equality observed |
| mp_assign.test | 10 | 0.000732s | 0.000741s | 0.000803s | byte equality observed |
| mp_assign_2.test | 10 | 0.000355s | 0.000349s | 0.000780s | byte equality observed |
| mp_at.test | 10 | 0.000763s | 0.000730s | 0.000792s | byte equality observed |
| mp_at_2.test | 10 | 0.000369s | 0.000349s | 0.000788s | byte equality observed |
| mp_at_sf.test | 10 | 0.000821s | 0.000722s | 0.000806s | byte equality observed |
| mp_back.test | 10 | 0.000825s | 0.000720s | 0.000821s | byte equality observed |
| mp_back_2.test | 10 | 0.000357s | 0.000362s | 0.000820s | byte equality observed |
| mp_bind.test | 10 | 0.000782s | 0.000792s | 0.000795s | byte equality observed |
| mp_bind_back.test | 10 | 0.000772s | 0.000811s | 0.000801s | byte equality observed |
| mp_bind_front.test | 10 | 0.000801s | 0.000818s | 0.000816s | byte equality observed |
| mp_bind_q.test | 10 | 0.000807s | 0.000810s | 0.000803s | byte equality observed |
| mp_clear.test | 10 | 0.000787s | 0.000813s | 0.000797s | byte equality observed |
| mp_clear_2.test | 10 | 0.000368s | 0.000373s | 0.000765s | byte equality observed |
| mp_compose.test | 10 | 0.000786s | 0.000790s | 0.000790s | byte equality observed |
| mp_cond.test | 10 | 0.000793s | 0.000805s | 0.000793s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000784s | 0.000773s | 0.000800s | byte equality observed |
| mp_contains.test | 10 | 0.000798s | 0.000793s | 0.000807s | byte equality observed |
| mp_copy_if.test | 10 | 0.000808s | 0.000802s | 0.000773s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000801s | 0.000796s | 0.000819s | byte equality observed |
| mp_count.test | 10 | 0.000801s | 0.000808s | 0.000824s | byte equality observed |
| mp_count_if.test | 10 | 0.000806s | 0.000790s | 0.000798s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000823s | 0.000805s | 0.000772s | byte equality observed |
| mp_defer.test | 10 | 0.000800s | 0.000804s | 0.000807s | byte equality observed |
| mp_drop.test | 10 | 0.000796s | 0.000792s | 0.000789s | byte equality observed |
| mp_drop_2.test | 10 | 0.000365s | 0.000365s | 0.000773s | byte equality observed |
| mp_empty.test | 10 | 0.000791s | 0.000793s | 0.000781s | byte equality observed |
| mp_empty_2.test | 10 | 0.000371s | 0.000362s | 0.000816s | byte equality observed |
| mp_erase.test | 10 | 0.000798s | 0.000802s | 0.000780s | byte equality observed |
| mp_erase_2.test | 10 | 0.000368s | 0.000364s | 0.000799s | byte equality observed |
| mp_eval_if.test | 10 | 0.000793s | 0.000824s | 0.000812s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000784s | 0.000794s | 0.000801s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000789s | 0.000786s | 0.000774s | byte equality observed |
| mp_eval_or.test | 10 | 0.000801s | 0.000777s | 0.000785s | byte equality observed |
| mp_fill.test | 10 | 0.000792s | 0.000798s | 0.000789s | byte equality observed |
| mp_fill_2.test | 10 | 0.000363s | 0.000361s | 0.000771s | byte equality observed |
| mp_filter.test | 10 | 0.000791s | 0.000801s | 0.000806s | byte equality observed |
| mp_find.test | 10 | 0.000783s | 0.000790s | 0.000793s | byte equality observed |
| mp_find_if.test | 10 | 0.000790s | 0.000823s | 0.000790s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000787s | 0.000793s | 0.000795s | byte equality observed |
| mp_flatten.test | 10 | 0.000787s | 0.000793s | 0.000829s | byte equality observed |
| mp_fold.test | 10 | 0.000828s | 0.000787s | 0.000838s | byte equality observed |
| mp_fold_q.test | 10 | 0.000817s | 0.000819s | 0.000824s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000804s | 0.000772s | 0.000823s | byte equality observed |
| mp_for_each.test | 10 | 0.000804s | 0.000804s | 0.000811s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000819s | 0.000799s | 0.000843s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000822s | 0.000808s | 0.000801s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000826s | 0.000808s | 0.000806s | byte equality observed |
| mp_front.test | 10 | 0.000790s | 0.000802s | 0.000773s | byte equality observed |
| mp_front_2.test | 10 | 0.000368s | 0.000369s | 0.000797s | byte equality observed |
| mp_identity.test | 10 | 0.000793s | 0.000781s | 0.000779s | byte equality observed |
| mp_if.test | 10 | 0.000796s | 0.000793s | 0.000799s | byte equality observed |
| mp_if_sf.test | 10 | 0.000795s | 0.000826s | 0.000782s | byte equality observed |
| mp_inherit.test | 10 | 0.000795s | 0.000789s | 0.000780s | byte equality observed |
| mp_insert.test | 10 | 0.000805s | 0.000796s | 0.000773s | byte equality observed |
| mp_insert_2.test | 10 | 0.000365s | 0.000361s | 0.000798s | byte equality observed |
| mp_intersperse.test | 10 | 0.000795s | 0.000829s | 0.000799s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000787s | 0.000776s | 0.000818s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000796s | 0.000807s | 0.000792s | byte equality observed |
| mp_iota.test | 10 | 0.000801s | 0.000832s | 0.000813s | byte equality observed |
| mp_iota_2.test | 10 | 0.000811s | 0.000822s | 0.000795s | byte equality observed |
| mp_is_list.test | 10 | 0.000821s | 0.000813s | 0.000789s | byte equality observed |
| mp_is_map.test | 10 | 0.000788s | 0.000812s | 0.000795s | byte equality observed |
| mp_is_set.test | 10 | 0.000797s | 0.000813s | 0.000806s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000807s | 0.000800s | 0.000808s | byte equality observed |
| mp_iterate.test | 10 | 0.000826s | 0.000812s | 0.000818s | byte equality observed |
| mp_join.test | 10 | 0.000793s | 0.000821s | 0.000804s | byte equality observed |
| mp_lambda.test | 10 | 0.000823s | 0.000792s | 0.000796s | byte equality observed |
| mp_less.test | 10 | 0.000800s | 0.000786s | 0.000804s | byte equality observed |
| mp_list_c.test | 10 | 0.000807s | 0.000811s | 0.000797s | byte equality observed |
| mp_list_v.test | 10 | 0.000366s | 0.000374s | 0.000771s | byte equality observed |
| mp_map_contains.test | 10 | 0.000779s | 0.000810s | 0.000775s | byte equality observed |
| mp_map_erase.test | 10 | 0.000804s | 0.000792s | 0.000791s | byte equality observed |
| mp_map_find.test | 10 | 0.000795s | 0.000791s | 0.000801s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000815s | 0.000796s | 0.000821s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000789s | 0.000770s | 0.000814s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000780s | 0.000797s | 0.000835s | byte equality observed |
| mp_map_insert.test | 10 | 0.000788s | 0.000796s | 0.000784s | byte equality observed |
| mp_map_keys.test | 10 | 0.000791s | 0.000819s | 0.000838s | byte equality observed |
| mp_map_replace.test | 10 | 0.000827s | 0.000833s | 0.000792s | byte equality observed |
| mp_map_update.test | 10 | 0.000810s | 0.000844s | 0.000790s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000788s | 0.000836s | 0.000796s | byte equality observed |
| mp_max.test | 10 | 0.000804s | 0.000832s | 0.000808s | byte equality observed |
| mp_max_element.test | 10 | 0.000788s | 0.000785s | 0.000801s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000370s | 0.000359s | 0.000757s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000776s | 0.000810s | 0.000766s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000369s | 0.000362s | 0.000812s | byte equality observed |
| mp_min.test | 10 | 0.000805s | 0.000810s | 0.000786s | byte equality observed |
| mp_min_element.test | 10 | 0.000776s | 0.000795s | 0.000800s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000366s | 0.000380s | 0.000764s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000803s | 0.000778s | 0.000780s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000360s | 0.000362s | 0.000766s | byte equality observed |
| mp_none_of.test | 10 | 0.000810s | 0.000818s | 0.000767s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000787s | 0.000793s | 0.000781s | byte equality observed |
| mp_not_fn.test | 10 | 0.000820s | 0.000795s | 0.000791s | byte equality observed |
| mp_nth_element.test | 10 | 0.000800s | 0.000781s | 0.000800s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000809s | 0.000822s | 0.000791s | byte equality observed |
| mp_or.test | 10 | 0.000775s | 0.000818s | 0.000789s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000779s | 0.000778s | 0.000799s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000769s | 0.000805s | 0.000813s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000800s | 0.000812s | 0.000791s | byte equality observed |
| mp_partition.test | 10 | 0.000781s | 0.000801s | 0.000822s | byte equality observed |
| mp_partition_q.test | 10 | 0.000818s | 0.000785s | 0.000805s | byte equality observed |
| mp_plus.test | 10 | 0.000801s | 0.000782s | 0.000783s | byte equality observed |
| mp_pop_back.test | 10 | 0.000811s | 0.000793s | 0.000792s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000368s | 0.000368s | 0.000781s | byte equality observed |
| mp_pop_front.test | 10 | 0.000787s | 0.000807s | 0.000788s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000366s | 0.000367s | 0.000781s | byte equality observed |
| mp_power_set.test | 10 | 0.000800s | 0.000813s | 0.000776s | byte equality observed |
| mp_product.test | 10 | 0.000799s | 0.000800s | 0.000794s | byte equality observed |
| mp_push_back.test | 10 | 0.000781s | 0.000786s | 0.000784s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000370s | 0.000368s | 0.000777s | byte equality observed |
| mp_push_front.test | 10 | 0.000797s | 0.000795s | 0.000792s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000365s | 0.000365s | 0.000792s | byte equality observed |
| mp_quote.test | 10 | 0.000787s | 0.000795s | 0.000819s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000800s | 0.000805s | 0.000801s | byte equality observed |
| mp_remove.test | 10 | 0.000793s | 0.000807s | 0.000807s | byte equality observed |
| mp_remove_if.test | 10 | 0.000812s | 0.000794s | 0.000794s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000799s | 0.000840s | 0.000787s | byte equality observed |
| mp_rename.test | 10 | 0.000804s | 0.000815s | 0.000823s | byte equality observed |
| mp_rename_2.test | 10 | 0.000364s | 0.000361s | 0.000793s | byte equality observed |
| mp_rename_v.test | 10 | 0.000363s | 0.000355s | 0.000766s | byte equality observed |
| mp_repeat.test | 10 | 0.000788s | 0.000799s | 0.000776s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000363s | 0.000355s | 0.000759s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000782s | 0.000770s | 0.000812s | byte equality observed |
| mp_replace.test | 10 | 0.000780s | 0.000813s | 0.000820s | byte equality observed |
| mp_replace_at.test | 10 | 0.000793s | 0.000782s | 0.000792s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000786s | 0.000773s | 0.000790s | byte equality observed |
| mp_replace_front.test | 10 | 0.000789s | 0.000774s | 0.000801s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000377s | 0.000367s | 0.000760s | byte equality observed |
| mp_replace_if.test | 10 | 0.000807s | 0.000789s | 0.000777s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000799s | 0.000803s | 0.000797s | byte equality observed |
| mp_replace_second.test | 10 | 0.000785s | 0.000800s | 0.000792s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000365s | 0.000361s | 0.000766s | byte equality observed |
| mp_replace_third.test | 10 | 0.000803s | 0.000799s | 0.000782s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000358s | 0.000359s | 0.000782s | byte equality observed |
| mp_reverse.test | 10 | 0.000821s | 0.000801s | 0.000816s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000829s | 0.000793s | 0.000792s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000799s | 0.000780s | 0.000807s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000813s | 0.000779s | 0.000788s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000788s | 0.000823s | 0.000836s | byte equality observed |
| mp_same.test | 10 | 0.000785s | 0.000808s | 0.000830s | byte equality observed |
| mp_second.test | 10 | 0.000797s | 0.000790s | 0.000787s | byte equality observed |
| mp_second_2.test | 10 | 0.000362s | 0.000371s | 0.000791s | byte equality observed |
| mp_set_contains.test | 10 | 0.000785s | 0.000784s | 0.000807s | byte equality observed |
| mp_set_difference.test | 10 | 0.000814s | 0.000809s | 0.000808s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000817s | 0.000814s | 0.000840s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000806s | 0.000803s | 0.000775s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000770s | 0.000809s | 0.000775s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000787s | 0.000816s | 0.000814s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000791s | 0.000851s | 0.000811s | byte equality observed |
| mp_set_union.test | 10 | 0.000823s | 0.000837s | 0.000804s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000784s | 0.000836s | 0.000805s | byte equality observed |
| mp_similar.test | 10 | 0.000793s | 0.000803s | 0.000835s | byte equality observed |
| mp_size.test | 10 | 0.000799s | 0.000802s | 0.000801s | byte equality observed |
| mp_size_2.test | 10 | 0.000361s | 0.000364s | 0.000791s | byte equality observed |
| mp_slice.test | 10 | 0.000808s | 0.000788s | 0.000801s | byte equality observed |
| mp_slice_2.test | 10 | 0.000365s | 0.000365s | 0.000805s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000815s | 0.000814s | 0.000815s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000793s | 0.000789s | 0.000811s | byte equality observed |
| mp_sort.test | 10 | 0.000782s | 0.000782s | 0.000792s | byte equality observed |
| mp_sort_q.test | 10 | 0.000777s | 0.000792s | 0.000792s | byte equality observed |
| mp_split.test | 10 | 0.000817s | 0.000787s | 0.000825s | byte equality observed |
| mp_starts_with.test | 10 | 0.000787s | 0.000813s | 0.000791s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000798s | 0.000790s | 0.000822s | byte equality observed |
| mp_take.test | 10 | 0.000795s | 0.000801s | 0.000841s | byte equality observed |
| mp_take_2.test | 10 | 0.000364s | 0.000364s | 0.000817s | byte equality observed |
| mp_third.test | 10 | 0.000776s | 0.000798s | 0.000793s | byte equality observed |
| mp_third_2.test | 10 | 0.000369s | 0.000364s | 0.000786s | byte equality observed |
| mp_transform.test | 10 | 0.000809s | 0.000796s | 0.000769s | byte equality observed |
| mp_transform_2.test | 10 | 0.000745s | 0.000783s | 0.000794s | byte equality observed |
| mp_transform_front.test | 10 | 0.000792s | 0.000814s | 0.000810s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000364s | 0.000368s | 0.000777s | byte equality observed |
| mp_transform_if.test | 10 | 0.000800s | 0.000776s | 0.000811s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000787s | 0.000798s | 0.000791s | byte equality observed |
| mp_transform_q.test | 10 | 0.000812s | 0.000822s | 0.000782s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000814s | 0.000774s | 0.000799s | byte equality observed |
| mp_transform_second.test | 10 | 0.000795s | 0.000791s | 0.000776s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000366s | 0.000367s | 0.000768s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000802s | 0.000797s | 0.000796s | byte equality observed |
| mp_transform_third.test | 10 | 0.000803s | 0.000785s | 0.000788s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000367s | 0.000372s | 0.000792s | byte equality observed |
| mp_unique.test | 10 | 0.000784s | 0.000782s | 0.000802s | byte equality observed |
| mp_unique_if.test | 10 | 0.000799s | 0.000815s | 0.000822s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000796s | 0.000792s | 0.000828s | byte equality observed |
| mp_valid.test | 10 | 0.000808s | 0.000789s | 0.000803s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000779s | 0.000799s | 0.000794s | byte equality observed |
| mp_value.test | 10 | 0.000362s | 0.000364s | 0.000783s | byte equality observed |
| mp_with_index.test | 10 | 0.001112s | 0.001045s | 0.001001s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000366s | 0.000358s | 0.000779s | byte equality observed |
| mpl.test | 10 | 0.000813s | 0.000799s | 0.000798s | byte equality observed |
| mpl_list.test | 10 | 0.000793s | 0.000804s | 0.000801s | byte equality observed |
| mpl_tuple.test | 10 | 0.000804s | 0.000776s | 0.000835s | byte equality observed |
| mpl_version.test | 10 | 0.000820s | 0.000787s | 0.000814s | byte equality observed |
| set_version.test | 10 | 0.000810s | 0.000814s | 0.000797s | byte equality observed |
| tuple_apply.test | 10 | 0.000809s | 0.000801s | 0.000792s | byte equality observed |
| tuple_for_each.test | 10 | 0.000801s | 0.000806s | 0.000763s | byte equality observed |
| tuple_transform.test | 10 | 0.000796s | 0.000832s | 0.000792s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000785s | 0.000841s | 0.000810s | byte equality observed |
| tuple_version.test | 10 | 0.000776s | 0.000830s | 0.000803s | byte equality observed |
| utility_version.test | 10 | 0.000789s | 0.000810s | 0.000787s | byte equality observed |
| version.test | 10 | 0.000786s | 0.000791s | 0.000770s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
