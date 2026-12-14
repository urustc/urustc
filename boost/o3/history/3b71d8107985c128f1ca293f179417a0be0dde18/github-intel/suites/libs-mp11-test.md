# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.028744 | 0.058070 | 0.089558 | — | — | — |
| complex_h.test | COMPILE | 0.116235 | 0.243189 | 0.349363 | — | — | — |
| mp_size.test | RUN | 0.135793 | 0.845020 | 0.461416 | 0.001221 | 0.001144 | 0.001037 |
| mp_size_2.test | RUN | 0.012063 | 0.028518 | 0.039672 | 0.000509 | 0.000491 | 0.001039 |
| mp_empty.test | RUN | 0.129927 | 0.506692 | 0.437748 | 0.001198 | 0.001270 | 0.001037 |
| mp_empty_2.test | RUN | 0.011696 | 0.028752 | 0.042163 | 0.000482 | 0.000517 | 0.001123 |
| mp_assign.test | RUN | 0.144964 | 1.098768 | 0.608525 | 0.001064 | 0.001317 | 0.001056 |
| mp_assign_2.test | RUN | 0.011396 | 0.029080 | 0.042521 | 0.000464 | 0.000490 | 0.001034 |
| mp_clear.test | RUN | 0.125645 | 0.465904 | 0.456527 | 0.001164 | 0.001096 | 0.001099 |
| mp_clear_2.test | RUN | 0.011190 | 0.028159 | 0.040086 | 0.000497 | 0.000486 | 0.001239 |
| mp_front.test | RUN | 0.140010 | 0.748837 | 0.505630 | 0.001109 | 0.001241 | 0.001048 |
| mp_front_2.test | RUN | 0.011119 | 0.027347 | 0.044139 | 0.000444 | 0.000469 | 0.001140 |
| mp_pop_front.test | RUN | 0.134735 | 0.787895 | 0.520142 | 0.001135 | 0.001070 | 0.001027 |
| mp_pop_front_2.test | RUN | 0.010898 | 0.027392 | 0.041904 | 0.000472 | 0.000446 | 0.001173 |
| mp_second.test | RUN | 0.127892 | 0.487193 | 0.488683 | 0.001036 | 0.001078 | 0.001169 |
| mp_second_2.test | RUN | 0.011401 | 0.027841 | 0.044030 | 0.000498 | 0.000484 | 0.001186 |
| mp_third.test | RUN | 0.122127 | 0.450639 | 0.448000 | 0.001132 | 0.000917 | 0.001163 |
| mp_third_2.test | RUN | 0.011983 | 0.028974 | 0.044082 | 0.000426 | 0.000476 | 0.001087 |
| mp_push_front.test | RUN | 0.173670 | 1.714994 | 0.832209 | 0.001116 | 0.001246 | 0.001250 |
| mp_push_front_2.test | RUN | 0.011087 | 0.028849 | 0.041911 | 0.000471 | 0.000456 | 0.001044 |
| mp_push_back.test | RUN | 0.177119 | 1.701852 | 0.851212 | 0.001066 | 0.000869 | 0.001313 |
| mp_push_back_2.test | RUN | 0.011184 | 0.028131 | 0.044683 | 0.000487 | 0.000460 | 0.001079 |
| mp_rename.test | RUN | 0.161367 | 1.552815 | 0.720466 | 0.000992 | 0.001282 | 0.001057 |
| mp_rename_2.test | RUN | 0.011259 | 0.028311 | 0.044408 | 0.000421 | 0.000515 | 0.001053 |
| mp_append.test | RUN | 0.166978 | 1.762056 | 0.782503 | 0.001138 | 0.001262 | 0.001209 |
| mp_append_2.test | RUN | 0.391015 | 4.002842 | 1.078739 | 0.001038 | 0.001238 | 0.001202 |
| mp_append_3.test | RUN | 0.011769 | 0.028954 | 0.044153 | 0.000473 | 0.000502 | 0.001200 |
| mp_append_sf.test | RUN | 0.121085 | 0.426723 | 0.421350 | 0.001112 | 0.001181 | 0.001199 |
| mp_replace_front.test | RUN | 0.153364 | 1.250356 | 0.625111 | 0.001069 | 0.001065 | 0.000890 |
| mp_replace_front_2.test | RUN | 0.012084 | 0.029678 | 0.042885 | 0.000468 | 0.000498 | 0.001177 |
| mp_replace_second.test | RUN | 0.152759 | 0.799425 | 0.601824 | 0.001023 | 0.001191 | 0.001135 |
| mp_replace_second_2.test | RUN | 0.011729 | 0.028065 | 0.044269 | 0.000500 | 0.000491 | 0.001172 |
| mp_replace_third.test | RUN | 0.140311 | 0.645050 | 0.523790 | 0.001066 | 0.000993 | 0.001243 |
| mp_replace_third_2.test | RUN | 0.012033 | 0.028180 | 0.043365 | 0.000423 | 0.000460 | 0.001067 |
| mp_apply_q.test | RUN | 0.166377 | 1.535084 | 0.714128 | 0.001100 | 0.001182 | 0.001130 |
| mp_apply_q_sf.test | RUN | 0.125549 | 0.431634 | 0.438049 | 0.001093 | 0.001174 | 0.001139 |
| mp_is_list.test | RUN | 0.133100 | 0.516531 | 0.441317 | 0.001072 | 0.001158 | 0.001094 |
| mp_list_c.test | RUN | 0.131114 | 0.633261 | 0.515769 | 0.001128 | 0.001210 | 0.001222 |
| mp_transform_front.test | RUN | 0.138173 | 1.250486 | 0.612455 | 0.001081 | 0.001271 | 0.001202 |
| mp_transform_front_2.test | RUN | 0.011371 | 0.029417 | 0.044233 | 0.000475 | 0.000479 | 0.001151 |
| mp_transform_second.test | RUN | 0.140319 | 1.061646 | 0.574432 | 0.001026 | 0.001178 | 0.001135 |
| mp_transform_second_2.test | RUN | 0.010785 | 0.028014 | 0.042444 | 0.000493 | 0.000515 | 0.001161 |
| mp_transform_third.test | RUN | 0.133714 | 0.806512 | 0.508524 | 0.001124 | 0.001295 | 0.001136 |
| mp_transform_third_2.test | RUN | 0.011591 | 0.029099 | 0.044345 | 0.000452 | 0.000479 | 0.001242 |
| mp_list_v.test | RUN | 0.011463 | 0.027792 | 0.043815 | 0.000453 | 0.000476 | 0.001077 |
| mp_rename_v.test | RUN | 0.011682 | 0.027342 | 0.044008 | 0.000408 | 0.000444 | 0.000952 |
| mp_is_value_list.test | RUN | 0.112851 | 0.316948 | 0.422397 | 0.001138 | 0.001119 | 0.001256 |
| mp_transform.test | RUN | 0.314966 | 2.674208 | 1.337054 | 0.001266 | 0.001124 | 0.001259 |
| mp_transform_2.test | RUN | 0.119574 | 0.275151 | 0.379245 | 0.001093 | 0.001196 | 0.001240 |
| mp_transform_q.test | RUN | 0.312626 | 2.533500 | 1.298400 | 0.001123 | 0.000851 | 0.001352 |
| mp_transform_q_2.test | RUN | 0.313875 | 0.782353 | 1.656042 | 0.001069 | 0.001199 | 0.001119 |
| mp_transform_sf.test | RUN | 0.136154 | 0.440972 | 0.458760 | 0.001129 | 0.001198 | 0.001194 |
| mp_transform_if.test | RUN | 0.162196 | 1.257662 | 0.703659 | 0.001066 | 0.001315 | 0.001101 |
| mp_transform_if_q.test | RUN | 0.171944 | 1.255397 | 0.697580 | 0.001113 | 0.001078 | 0.001089 |
| mp_filter.test | RUN | 0.151237 | 0.737936 | 0.525535 | 0.001027 | 0.001148 | 0.001047 |
| mp_fill.test | RUN | 0.134969 | 0.554093 | 0.501021 | 0.001116 | 0.001147 | 0.001208 |
| mp_fill_2.test | RUN | 0.020292 | 0.045661 | 0.067671 | 0.000460 | 0.000461 | 0.001149 |
| mp_count.test | RUN | 0.280677 | 1.321305 | 0.786680 | 0.000983 | 0.001270 | 0.001129 |
| mp_count_if.test | RUN | 0.289284 | 1.355396 | 0.847034 | 0.000961 | 0.001247 | 0.001033 |
| mp_count_if_q.test | RUN | 0.147767 | 0.897906 | 0.503920 | 0.001158 | 0.001144 | 0.001166 |
| mp_contains.test | RUN | 0.131110 | 0.539086 | 0.460579 | 0.001160 | 0.001275 | 0.001156 |
| mp_starts_with.test | RUN | 0.134893 | 0.532920 | 0.472541 | 0.001090 | 0.001127 | 0.001088 |
| mp_starts_with_sf.test | RUN | 0.129947 | 0.444059 | 0.459456 | 0.001093 | 0.001223 | 0.001165 |
| mp_repeat.test | RUN | 0.203494 | 2.253647 | 0.906835 | 0.001120 | 0.001249 | 0.001061 |
| mp_repeat_2.test | RUN | 0.020877 | 0.045790 | 0.072774 | 0.000442 | 0.000491 | 0.001073 |
| mp_repeat_3.test | RUN | 0.168667 | 0.281127 | 0.436437 | 0.001113 | 0.001266 | 0.001150 |
| mp_product.test | RUN | 0.159823 | 1.363511 | 0.643584 | 0.000826 | 0.001182 | 0.001101 |
| mp_drop.test | RUN | 0.171137 | 1.685574 | 0.743107 | 0.001038 | 0.001263 | 0.001216 |
| mp_drop_2.test | RUN | 0.020949 | 0.046356 | 0.070253 | 0.000478 | 0.000478 | 0.001176 |
| mp_iota.test | RUN | 0.163732 | 1.438028 | 0.667231 | 0.001254 | 0.001251 | 0.001128 |
| mp_iota_2.test | RUN | 0.183575 | 1.729583 | 0.745121 | 0.001105 | 0.001258 | 0.001008 |
| mp_at.test | RUN | 0.143822 | 0.741763 | 0.540302 | 0.001106 | 0.001171 | 0.001134 |
| mp_at_2.test | RUN | 0.020548 | 0.044812 | 0.071979 | 0.000485 | 0.000486 | 0.001113 |
| mp_at_sf.test | RUN | 0.131336 | 0.450454 | 0.448115 | 0.001229 | 0.001304 | 0.001078 |
| mp_take.test | RUN | 0.238876 | 2.217448 | 0.906029 | 0.001038 | 0.001448 | 0.001075 |
| mp_take_2.test | RUN | 0.019905 | 0.046168 | 0.069589 | 0.000455 | 0.000477 | 0.001081 |
| mp_slice.test | RUN | 0.276414 | 2.281246 | 1.171430 | 0.001223 | 0.001263 | 0.001104 |
| mp_slice_2.test | RUN | 0.019998 | 0.044764 | 0.067055 | 0.000492 | 0.000453 | 0.001078 |
| mp_replace.test | RUN | 0.171598 | 1.134887 | 0.718666 | 0.001126 | 0.001158 | 0.001134 |
| mp_replace_if.test | RUN | 0.166111 | 0.992021 | 0.672175 | 0.001250 | 0.001167 | 0.001102 |
| mp_replace_if_q.test | RUN | 0.160364 | 1.000846 | 0.673639 | 0.001165 | 0.001233 | 0.001307 |
| mp_copy_if.test | RUN | 0.169110 | 1.406183 | 0.638746 | 0.001053 | 0.001237 | 0.001237 |
| mp_copy_if_q.test | RUN | 0.163705 | 1.409283 | 0.645008 | 0.001059 | 0.001141 | 0.001202 |
| mp_remove.test | RUN | 0.158463 | 0.943941 | 0.652032 | 0.001084 | 0.001220 | 0.001203 |
| mp_remove_if.test | RUN | 0.170120 | 1.491482 | 0.686346 | 0.001017 | 0.001285 | 0.001161 |
| mp_remove_if_q.test | RUN | 0.168699 | 1.507295 | 0.680467 | 0.001052 | 0.001254 | 0.001324 |
| mp_partition.test | RUN | 0.168000 | 1.409545 | 0.739797 | 0.001026 | 0.001022 | 0.001172 |
| mp_partition_q.test | RUN | 0.164131 | 1.404215 | 0.745174 | 0.001165 | 0.001206 | 0.001084 |
| mp_sort.test | RUN | 0.155314 | 1.000085 | 0.649030 | 0.001085 | 0.001230 | 0.001142 |
| mp_sort_q.test | RUN | 0.160013 | 1.005160 | 0.640430 | 0.001133 | 0.001272 | 0.001139 |
| mp_find.test | RUN | 0.154839 | 1.078773 | 0.552763 | 0.001029 | 0.001234 | 0.001229 |
| mp_find_if.test | RUN | 0.143580 | 0.985364 | 0.528167 | 0.001088 | 0.001173 | 0.001249 |
| mp_find_if_q.test | RUN | 0.157974 | 1.100130 | 0.651721 | 0.001143 | 0.001284 | 0.001198 |
| mp_reverse.test | RUN | 0.323826 | 3.000908 | 1.279520 | 0.001126 | 0.001139 | 0.001132 |
| mp_fold.test | RUN | 0.592546 | 2.291551 | 3.259296 | 0.001245 | 0.001240 | 0.001324 |
| mp_fold_q.test | RUN | 0.154527 | 1.005927 | 0.603700 | 0.001052 | 0.001258 | 0.001329 |
| mp_fold_q_sf.test | RUN | 0.133152 | 0.447718 | 0.463265 | 0.001099 | 0.001123 | 0.001170 |
| mp_reverse_fold.test | RUN | 0.278578 | 2.208145 | 0.918737 | 0.001084 | 0.001299 | 0.001124 |
| mp_reverse_fold_q.test | RUN | 0.157239 | 1.196060 | 0.663638 | 0.001112 | 0.001226 | 0.001087 |
| mp_unique.test | RUN | 0.155162 | 1.082476 | 0.641227 | 0.000945 | 0.001085 | 0.001096 |
| mp_unique_if.test | RUN | 0.294438 | 2.311174 | 1.009946 | 0.001103 | 0.001330 | 0.001283 |
| mp_unique_if_q.test | RUN | 0.245717 | 2.292733 | 0.836744 | 0.001159 | 0.001218 | 0.001368 |
| mp_all_of.test | RUN | 0.411184 | 1.189934 | 1.063266 | 0.001232 | 0.001254 | 0.001160 |
| mp_all_of_q.test | RUN | 0.136531 | 0.518434 | 0.463245 | 0.001196 | 0.001259 | 0.001188 |
| mp_any_of.test | RUN | 0.403056 | 1.232997 | 1.049816 | 0.001373 | 0.001236 | 0.001077 |
| mp_any_of_q.test | RUN | 0.135210 | 0.514578 | 0.453497 | 0.001134 | 0.001207 | 0.001242 |
| mp_none_of.test | RUN | 0.409102 | 1.241108 | 1.048084 | 0.001163 | 0.001226 | 0.001190 |
| mp_none_of_q.test | RUN | 0.133750 | 0.534689 | 0.454257 | 0.001281 | 0.001234 | 0.001138 |
| mp_replace_at.test | RUN | 0.163339 | 1.107419 | 0.723499 | 0.000879 | 0.001288 | 0.001116 |
| mp_replace_at_c.test | RUN | 0.172430 | 1.087030 | 0.725207 | 0.001278 | 0.001154 | 0.001101 |
| mp_for_each.test | RUN | 0.154415 | 0.702289 | 0.717819 | 0.001033 | 0.001101 | 0.001072 |
| mp_insert.test | RUN | 0.257149 | 2.247629 | 1.058213 | 0.001090 | 0.001282 | 0.001103 |
| mp_insert_2.test | RUN | 0.020714 | 0.043497 | 0.072017 | 0.000463 | 0.000482 | 0.001195 |
| mp_erase.test | RUN | 0.285794 | 2.380652 | 1.228935 | 0.001222 | 0.001177 | 0.001064 |
| mp_erase_2.test | RUN | 0.019807 | 0.044398 | 0.071480 | 0.000487 | 0.000473 | 0.001084 |
| mp_with_index.test | RUN | 0.377811 | 4.752364 | 2.652886 | 0.001264 | 0.001479 | 0.001354 |
| mp_with_index_cx.test | RUN | 0.002251 | 0.013354 | 0.021837 | 0.000457 | 0.000474 | 0.001165 |
| mp_from_sequence.test | RUN | 0.165120 | 1.249657 | 0.684276 | 0.001067 | 0.001230 | 0.001188 |
| mp_from_sequence_2.test | RUN | 0.173938 | 1.465600 | 0.754689 | 0.001142 | 0.001190 | 0.001171 |
| mp_from_sequence_3.test | RUN | 0.141826 | 0.631551 | 0.516959 | 0.001156 | 0.001142 | 0.001164 |
| mp_min_element.test | RUN | 0.140355 | 0.581571 | 0.489671 | 0.001034 | 0.001273 | 0.001065 |
| mp_min_element_2.test | RUN | 0.020558 | 0.043268 | 0.071151 | 0.000468 | 0.000464 | 0.001134 |
| mp_min_element_q.test | RUN | 0.133024 | 0.572004 | 0.489924 | 0.001040 | 0.001149 | 0.001116 |
| mp_min_element_q_2.test | RUN | 0.020367 | 0.043320 | 0.069351 | 0.000483 | 0.000393 | 0.001020 |
| mp_max_element.test | RUN | 0.128998 | 0.575060 | 0.487569 | 0.001114 | 0.001192 | 0.001095 |
| mp_max_element_2.test | RUN | 0.020226 | 0.041853 | 0.067470 | 0.000463 | 0.000501 | 0.001044 |
| mp_max_element_q.test | RUN | 0.133811 | 0.570655 | 0.484786 | 0.001094 | 0.001186 | 0.001097 |
| mp_max_element_q_2.test | RUN | 0.019351 | 0.044166 | 0.066928 | 0.000450 | 0.000501 | 0.001077 |
| mp_nth_element.test | RUN | 0.152656 | 0.824187 | 0.601493 | 0.000886 | 0.001075 | 0.001080 |
| mp_nth_element_q.test | RUN | 0.146558 | 0.810716 | 0.597027 | 0.001072 | 0.001136 | 0.001105 |
| mp_back.test | RUN | 0.150415 | 0.673904 | 0.556125 | 0.001020 | 0.001160 | 0.001164 |
| mp_back_2.test | RUN | 0.022687 | 0.043692 | 0.070836 | 0.000482 | 0.000465 | 0.001084 |
| mp_pop_back.test | RUN | 0.445327 | 4.585886 | 1.226639 | 0.001124 | 0.001264 | 0.001144 |
| mp_pop_back_2.test | RUN | 0.019956 | 0.046192 | 0.069188 | 0.000486 | 0.000502 | 0.001125 |
| mp_flatten.test | RUN | 0.180553 | 1.602344 | 0.814834 | 0.001121 | 0.001204 | 0.001228 |
| mp_rotate_left.test | RUN | 0.179058 | 1.728944 | 0.795250 | 0.001048 | 0.001166 | 0.001093 |
| mp_rotate_right.test | RUN | 0.181121 | 1.731179 | 0.804494 | 0.001058 | 0.001130 | 0.001230 |
| mp_power_set.test | RUN | 0.176439 | 1.662206 | 0.806483 | 0.001125 | 0.001222 | 0.001152 |
| mp_partial_sum.test | RUN | 0.243557 | 2.237240 | 0.930577 | 0.001087 | 0.001107 | 0.001140 |
| mp_iterate.test | RUN | 0.162475 | 0.648204 | 0.634327 | 0.001141 | 0.001229 | 0.001044 |
| mp_pairwise_fold.test | RUN | 0.183647 | 1.517251 | 0.821713 | 0.001159 | 0.001158 | 0.001247 |
| mp_pairwise_fold_q.test | RUN | 0.133380 | 0.430080 | 0.463342 | 0.001110 | 0.001290 | 0.001206 |
| mp_sliding_fold.test | RUN | 0.367561 | 2.972169 | 1.544798 | 0.001166 | 0.001273 | 0.001199 |
| mp_sliding_fold_q.test | RUN | 0.363850 | 2.957937 | 1.553589 | 0.001115 | 0.001147 | 0.001108 |
| mp_intersperse.test | RUN | 0.163779 | 1.084540 | 0.717816 | 0.001129 | 0.001186 | 0.001198 |
| mp_split.test | RUN | 0.248828 | 2.114158 | 1.005439 | 0.001047 | 0.001152 | 0.001131 |
| mp_join.test | RUN | 0.189991 | 1.747977 | 0.902611 | 0.001096 | 0.001242 | 0.001250 |
| integral.test | RUN | 0.139459 | 0.775333 | 0.540546 | 0.001096 | 0.001167 | 0.001212 |
| mp_value.test | RUN | 0.008790 | 0.024335 | 0.036456 | 0.000464 | 0.000511 | 0.001218 |
| mp_identity.test | RUN | 0.134979 | 0.711611 | 0.505128 | 0.001045 | 0.001006 | 0.001144 |
| mp_inherit.test | RUN | 0.127377 | 0.504862 | 0.474103 | 0.000983 | 0.001250 | 0.001262 |
| mp_if.test | RUN | 0.129341 | 0.571081 | 0.473624 | 0.001102 | 0.001108 | 0.001166 |
| mp_if_sf.test | RUN | 0.122923 | 0.419182 | 0.428826 | 0.001055 | 0.001124 | 0.001115 |
| mp_eval_if.test | RUN | 0.131354 | 0.615082 | 0.484127 | 0.000988 | 0.001023 | 0.001169 |
| mp_eval_if_sf.test | RUN | 0.127176 | 0.430399 | 0.434973 | 0.001030 | 0.001303 | 0.001276 |
| mp_valid.test | RUN | 0.123123 | 0.438493 | 0.444499 | 0.001060 | 0.001178 | 0.001247 |
| mp_defer.test | RUN | 0.135595 | 0.740898 | 0.532202 | 0.001025 | 0.001087 | 0.001198 |
| mp_quote.test | RUN | 0.140124 | 0.755325 | 0.552756 | 0.001038 | 0.001244 | 0.001105 |
| mp_invoke_q.test | RUN | 0.150377 | 0.997538 | 0.619925 | 0.001081 | 0.001237 | 0.001135 |
| mp_invoke_q_sf.test | RUN | 0.120565 | 0.426430 | 0.416128 | 0.001088 | 0.001252 | 0.001185 |
| mp_quote_trait.test | RUN | 0.137143 | 0.822202 | 0.529311 | 0.001032 | 0.001168 | 0.001309 |
| mp_cond.test | RUN | 0.131868 | 0.499849 | 0.456623 | 0.001051 | 0.001194 | 0.001231 |
| mp_cond_sf.test | RUN | 0.125876 | 0.434978 | 0.427898 | 0.001139 | 0.001170 | 0.001154 |
| mp_not_fn.test | RUN | 0.122663 | 0.432608 | 0.419094 | 0.000946 | 0.001213 | 0.001149 |
| mp_eval_if_not.test | RUN | 0.136673 | 0.611736 | 0.482314 | 0.001096 | 0.001171 | 0.001235 |
| mp_eval_or.test | RUN | 0.128657 | 0.319219 | 0.443757 | 0.001066 | 0.001189 | 0.001233 |
| mp_compose.test | RUN | 0.146750 | 1.029407 | 0.588570 | 0.001057 | 0.001041 | 0.001165 |
| mp_valid_and_true.test | RUN | 0.126171 | 0.524302 | 0.452963 | 0.001066 | 0.001241 | 0.001133 |
| mp_compose_sf.test | COMPILE | 0.031394 | 0.056255 | 0.100000 | — | — | — |
| integer_sequence.test | RUN | 0.153627 | 1.012126 | 0.649713 | 0.001048 | 0.001109 | 0.001144 |
| tuple_for_each.test | RUN | 0.127206 | 0.359434 | 0.463786 | 0.001251 | 0.001240 | 0.001181 |
| tuple_for_each_cx.test | COMPILE | 0.023913 | 0.052797 | 0.080956 | — | — | — |
| tuple_apply.test | RUN | 0.129011 | 0.362159 | 0.469390 | 0.001030 | 0.001368 | 0.001080 |
| tuple_apply_cx.test | COMPILE | 0.036007 | 0.070691 | 0.112643 | — | — | — |
| construct_from_tuple.test | RUN | 0.128515 | 0.383128 | 0.467611 | 0.001078 | 0.001082 | 0.001098 |
| construct_from_tuple_cx.test | COMPILE | 0.035150 | 0.071209 | 0.104953 | — | — | — |
| tuple_transform.test | RUN | 0.216708 | 0.788750 | 0.904793 | 0.001084 | 0.001261 | 0.001124 |
| tuple_transform_2.test | RUN | 0.184999 | 0.563665 | 0.817868 | 0.001048 | 0.001088 | 0.001058 |
| tuple_transform_cx.test | COMPILE | 0.031620 | 0.071883 | 0.104104 | — | — | — |
| mp_set_contains.test | RUN | 0.129650 | 0.529655 | 0.465970 | 0.001106 | 0.001066 | 0.001191 |
| mp_set_push_back.test | RUN | 0.179226 | 1.645686 | 0.815962 | 0.001132 | 0.001237 | 0.001157 |
| mp_set_push_front.test | RUN | 0.235009 | 1.994513 | 0.934835 | 0.001042 | 0.001167 | 0.001075 |
| mp_is_set.test | RUN | 0.130128 | 0.522671 | 0.483940 | 0.001140 | 0.001327 | 0.001135 |
| mp_set_union.test | RUN | 0.168680 | 1.410225 | 0.774109 | 0.001038 | 0.001201 | 0.001176 |
| mp_set_union_sf.test | RUN | 0.130757 | 0.416841 | 0.436243 | 0.001070 | 0.001169 | 0.001284 |
| mp_set_difference.test | RUN | 0.155596 | 1.092081 | 0.635330 | 0.001145 | 0.001228 | 0.001141 |
| mp_set_difference_sf.test | RUN | 0.129171 | 0.410864 | 0.436134 | 0.001070 | 0.001249 | 0.001053 |
| mp_set_intersection.test | RUN | 0.155237 | 1.089648 | 0.636942 | 0.001094 | 0.001205 | 0.001202 |
| mp_set_intersection_sf.test | RUN | 0.128353 | 0.421419 | 0.434377 | 0.001067 | 0.001153 | 0.001197 |
| mp_all.test | RUN | 0.134884 | 0.515364 | 0.473842 | 0.001117 | 0.001159 | 0.001191 |
| mp_all_2.test | RUN | 0.410691 | 1.094241 | 1.073666 | 0.001260 | 0.001294 | 0.001142 |
| mp_and.test | RUN | 0.135134 | 0.520078 | 0.462197 | 0.001224 | 0.001211 | 0.001113 |
| mp_any.test | RUN | 0.130588 | 0.523715 | 0.481996 | 0.001133 | 0.001298 | 0.001214 |
| mp_any_2.test | RUN | 0.409712 | 1.106361 | 1.045937 | 0.001176 | 0.001354 | 0.001150 |
| mp_or.test | RUN | 0.134660 | 0.522136 | 0.462172 | 0.001258 | 0.001138 | 0.001158 |
| mp_same.test | RUN | 0.280852 | 0.877115 | 0.699055 | 0.001115 | 0.001101 | 0.001152 |
| mp_plus.test | RUN | 0.137553 | 0.604731 | 0.535681 | 0.001027 | 0.001203 | 0.001279 |
| mp_less.test | RUN | 0.136000 | 0.516188 | 0.462576 | 0.001046 | 0.001086 | 0.001156 |
| mp_min.test | RUN | 0.129550 | 0.477317 | 0.452343 | 0.001175 | 0.001173 | 0.001127 |
| mp_max.test | RUN | 0.134514 | 0.528517 | 0.463330 | 0.001071 | 0.001268 | 0.001146 |
| mp_similar.test | RUN | 0.133465 | 0.520589 | 0.466818 | 0.001059 | 0.001109 | 0.001301 |
| mp_map_find.test | RUN | 0.157316 | 0.961703 | 0.624305 | 0.001088 | 0.001219 | 0.001292 |
| mp_map_find_2.test | RUN | 0.143116 | 0.364127 | 0.526581 | 0.001163 | 0.001103 | 0.001364 |
| mp_map_find_3.test | RUN | 0.144341 | 0.357975 | 0.529727 | 0.001079 | 0.001037 | 0.001086 |
| mp_map_find_4.test | RUN | 0.134966 | 0.341040 | 0.487334 | 0.001038 | 0.001106 | 0.001251 |
| mp_map_contains.test | RUN | 0.140328 | 0.527751 | 0.493646 | 0.001081 | 0.001252 | 0.001243 |
| mp_map_insert.test | RUN | 0.186808 | 1.862151 | 0.891561 | 0.001186 | 0.001250 | 0.001077 |
| mp_map_replace.test | RUN | 0.253327 | 2.113298 | 1.024463 | 0.001061 | 0.001213 | 0.001188 |
| mp_map_erase.test | RUN | 0.182477 | 1.543412 | 0.841871 | 0.001179 | 0.001219 | 0.001020 |
| mp_map_update.test | RUN | 0.157945 | 1.008447 | 0.651854 | 0.001069 | 0.001199 | 0.001175 |
| mp_map_update_q.test | RUN | 0.154893 | 1.008911 | 0.645289 | 0.001160 | 0.001241 | 0.001152 |
| mp_map_keys.test | RUN | 0.152851 | 0.897938 | 0.630992 | 0.001224 | 0.001087 | 0.001101 |
| mp_is_map.test | RUN | 0.141297 | 0.537498 | 0.497269 | 0.001135 | 0.001114 | 0.001062 |
| mp_bind.test | RUN | 0.175473 | 1.635204 | 0.758204 | 0.001085 | 0.001140 | 0.001156 |
| mp_bind_q.test | RUN | 0.151126 | 1.013521 | 0.612008 | 0.001201 | 0.001104 | 0.001046 |
| mp_bind_front.test | RUN | 0.152203 | 1.104886 | 0.589607 | 0.001234 | 0.001192 | 0.000954 |
| mp_bind_back.test | RUN | 0.151697 | 1.100915 | 0.587318 | 0.001009 | 0.001158 | 0.001050 |
| mp_lambda.test | RUN | 0.358522 | 3.298254 | 1.598423 | 0.001162 | 0.000832 | 0.001091 |
| mpl.test | RUN | 0.303282 | 0.840482 | 1.257947 | 0.001130 | 0.001072 | 0.001157 |
| mpl_list.test | RUN | 0.165561 | 0.656869 | 0.582632 | 0.001292 | 0.001256 | 0.001103 |
| mpl_tuple.test | RUN | 0.168088 | 0.641959 | 0.567648 | 0.001191 | 0.001099 | 0.001168 |
| version.test | RUN | 0.083462 | 0.226789 | 0.293543 | 0.001066 | 0.001305 | 0.001207 |
| mp11_version.test | RUN | 0.103914 | 0.258142 | 0.346970 | 0.001080 | 0.001065 | 0.001152 |
| list_version.test | RUN | 0.087476 | 0.236132 | 0.298562 | 0.001038 | 0.001089 | 0.001192 |
| algorithm_version.test | RUN | 0.095316 | 0.245125 | 0.316084 | 0.001069 | 0.001223 | 0.001021 |
| integral_version.test | RUN | 0.084387 | 0.226553 | 0.288533 | 0.001087 | 0.001132 | 0.001044 |
| utility_version.test | RUN | 0.084451 | 0.230510 | 0.288164 | 0.001075 | 0.001037 | 0.001081 |
| function_version.test | RUN | 0.086120 | 0.231096 | 0.300358 | 0.001029 | 0.001151 | 0.001218 |
| map_version.test | RUN | 0.093260 | 0.246290 | 0.321444 | 0.001046 | 0.001327 | 0.001191 |
| set_version.test | RUN | 0.085505 | 0.234048 | 0.297840 | 0.001040 | 0.001153 | 0.001169 |
| bind_version.test | RUN | 0.093060 | 0.247538 | 0.317825 | 0.001092 | 0.001296 | 0.001096 |
| integer_sequence_version.test | RUN | 0.086843 | 0.223050 | 0.284109 | 0.001021 | 0.001158 | 0.000845 |
| tuple_version.test | RUN | 0.092055 | 0.250133 | 0.227568 | 0.000788 | 0.000787 | 0.000886 |
| mpl_version.test | RUN | 0.066686 | 0.185918 | 0.281666 | 0.000724 | 0.000806 | 0.000838 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.007×, 0.999× | 0.997× |
| clang | 1.100× | 1.103×, 1.097× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000723s | 0.000708s | 0.000720s | byte equality observed |
| bind_version.test | 10 | 0.000708s | 0.000697s | 0.000707s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000714s | 0.000708s | 0.000719s | byte equality observed |
| function_version.test | 10 | 0.000706s | 0.000706s | 0.000709s | byte equality observed |
| integer_sequence.test | 10 | 0.000700s | 0.000722s | 0.000722s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000725s | 0.000702s | 0.000703s | byte equality observed |
| integral.test | 10 | 0.000724s | 0.000731s | 0.000696s | byte equality observed |
| integral_version.test | 10 | 0.000730s | 0.000722s | 0.000703s | byte equality observed |
| list_version.test | 10 | 0.000717s | 0.000729s | 0.000698s | byte equality observed |
| map_version.test | 10 | 0.000708s | 0.000723s | 0.000707s | byte equality observed |
| mp11_version.test | 10 | 0.000718s | 0.000719s | 0.000732s | byte equality observed |
| mp_all.test | 10 | 0.000735s | 0.000750s | 0.000763s | byte equality observed |
| mp_all_2.test | 10 | 0.000730s | 0.000725s | 0.000808s | byte equality observed |
| mp_all_of.test | 10 | 0.000714s | 0.000743s | 0.000783s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000721s | 0.000736s | 0.000811s | byte equality observed |
| mp_and.test | 10 | 0.000718s | 0.000729s | 0.000822s | byte equality observed |
| mp_any.test | 10 | 0.000724s | 0.000715s | 0.000806s | byte equality observed |
| mp_any_2.test | 10 | 0.000724s | 0.000745s | 0.000780s | byte equality observed |
| mp_any_of.test | 10 | 0.000729s | 0.000750s | 0.000807s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000717s | 0.000709s | 0.000816s | byte equality observed |
| mp_append.test | 10 | 0.000720s | 0.000709s | 0.000812s | byte equality observed |
| mp_append_2.test | 10 | 0.000758s | 0.000754s | 0.000809s | byte equality observed |
| mp_append_3.test | 10 | 0.000367s | 0.000350s | 0.000791s | byte equality observed |
| mp_append_sf.test | 10 | 0.000783s | 0.000726s | 0.000784s | byte equality observed |
| mp_apply_q.test | 10 | 0.000786s | 0.000740s | 0.000791s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000796s | 0.000738s | 0.000800s | byte equality observed |
| mp_assign.test | 10 | 0.000797s | 0.000713s | 0.000799s | byte equality observed |
| mp_assign_2.test | 10 | 0.000360s | 0.000348s | 0.000783s | byte equality observed |
| mp_at.test | 10 | 0.000786s | 0.000735s | 0.000819s | byte equality observed |
| mp_at_2.test | 10 | 0.000365s | 0.000347s | 0.000779s | byte equality observed |
| mp_at_sf.test | 10 | 0.000803s | 0.000748s | 0.000775s | byte equality observed |
| mp_back.test | 10 | 0.000807s | 0.000734s | 0.000775s | byte equality observed |
| mp_back_2.test | 10 | 0.000365s | 0.000362s | 0.000773s | byte equality observed |
| mp_bind.test | 10 | 0.000767s | 0.000806s | 0.000786s | byte equality observed |
| mp_bind_back.test | 10 | 0.000775s | 0.000792s | 0.000827s | byte equality observed |
| mp_bind_front.test | 10 | 0.000793s | 0.000824s | 0.000792s | byte equality observed |
| mp_bind_q.test | 10 | 0.000771s | 0.000821s | 0.000818s | byte equality observed |
| mp_clear.test | 10 | 0.000791s | 0.000805s | 0.000816s | byte equality observed |
| mp_clear_2.test | 10 | 0.000361s | 0.000369s | 0.000792s | byte equality observed |
| mp_compose.test | 10 | 0.000786s | 0.000838s | 0.000778s | byte equality observed |
| mp_cond.test | 10 | 0.000792s | 0.000811s | 0.000761s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000797s | 0.000818s | 0.000785s | byte equality observed |
| mp_contains.test | 10 | 0.000800s | 0.000822s | 0.000786s | byte equality observed |
| mp_copy_if.test | 10 | 0.000785s | 0.000798s | 0.000764s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000780s | 0.000810s | 0.000794s | byte equality observed |
| mp_count.test | 10 | 0.000800s | 0.000807s | 0.000809s | byte equality observed |
| mp_count_if.test | 10 | 0.000817s | 0.000816s | 0.000797s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000802s | 0.000840s | 0.000785s | byte equality observed |
| mp_defer.test | 10 | 0.000820s | 0.000812s | 0.000821s | byte equality observed |
| mp_drop.test | 10 | 0.000774s | 0.000794s | 0.000799s | byte equality observed |
| mp_drop_2.test | 10 | 0.000368s | 0.000362s | 0.000779s | byte equality observed |
| mp_empty.test | 10 | 0.000795s | 0.000798s | 0.000778s | byte equality observed |
| mp_empty_2.test | 10 | 0.000361s | 0.000364s | 0.000797s | byte equality observed |
| mp_erase.test | 10 | 0.000808s | 0.000809s | 0.000801s | byte equality observed |
| mp_erase_2.test | 10 | 0.000364s | 0.000365s | 0.000768s | byte equality observed |
| mp_eval_if.test | 10 | 0.000798s | 0.000795s | 0.000766s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000765s | 0.000820s | 0.000789s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000784s | 0.000810s | 0.000795s | byte equality observed |
| mp_eval_or.test | 10 | 0.000792s | 0.000794s | 0.000804s | byte equality observed |
| mp_fill.test | 10 | 0.000786s | 0.000793s | 0.000780s | byte equality observed |
| mp_fill_2.test | 10 | 0.000361s | 0.000363s | 0.000774s | byte equality observed |
| mp_filter.test | 10 | 0.000802s | 0.000809s | 0.000769s | byte equality observed |
| mp_find.test | 10 | 0.000779s | 0.000828s | 0.000770s | byte equality observed |
| mp_find_if.test | 10 | 0.000795s | 0.000813s | 0.000788s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000817s | 0.000822s | 0.000789s | byte equality observed |
| mp_flatten.test | 10 | 0.000791s | 0.000809s | 0.000790s | byte equality observed |
| mp_fold.test | 10 | 0.000823s | 0.000806s | 0.000783s | byte equality observed |
| mp_fold_q.test | 10 | 0.000812s | 0.000824s | 0.000787s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000804s | 0.000784s | 0.000805s | byte equality observed |
| mp_for_each.test | 10 | 0.000803s | 0.000780s | 0.000778s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000785s | 0.000804s | 0.000775s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000777s | 0.000800s | 0.000761s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000787s | 0.000798s | 0.000783s | byte equality observed |
| mp_front.test | 10 | 0.000781s | 0.000797s | 0.000770s | byte equality observed |
| mp_front_2.test | 10 | 0.000362s | 0.000359s | 0.000781s | byte equality observed |
| mp_identity.test | 10 | 0.000764s | 0.000788s | 0.000781s | byte equality observed |
| mp_if.test | 10 | 0.000768s | 0.000762s | 0.000815s | byte equality observed |
| mp_if_sf.test | 10 | 0.000808s | 0.000815s | 0.000801s | byte equality observed |
| mp_inherit.test | 10 | 0.000778s | 0.000807s | 0.000791s | byte equality observed |
| mp_insert.test | 10 | 0.000803s | 0.000811s | 0.000787s | byte equality observed |
| mp_insert_2.test | 10 | 0.000367s | 0.000361s | 0.000777s | byte equality observed |
| mp_intersperse.test | 10 | 0.000779s | 0.000774s | 0.000767s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000783s | 0.000796s | 0.000804s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000781s | 0.000781s | 0.000800s | byte equality observed |
| mp_iota.test | 10 | 0.000781s | 0.000786s | 0.000805s | byte equality observed |
| mp_iota_2.test | 10 | 0.000776s | 0.000807s | 0.000830s | byte equality observed |
| mp_is_list.test | 10 | 0.000780s | 0.000789s | 0.000773s | byte equality observed |
| mp_is_map.test | 10 | 0.000799s | 0.000795s | 0.000802s | byte equality observed |
| mp_is_set.test | 10 | 0.000791s | 0.000791s | 0.000821s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000785s | 0.000808s | 0.000824s | byte equality observed |
| mp_iterate.test | 10 | 0.000807s | 0.000834s | 0.000801s | byte equality observed |
| mp_join.test | 10 | 0.000789s | 0.000810s | 0.000793s | byte equality observed |
| mp_lambda.test | 10 | 0.000809s | 0.000812s | 0.000806s | byte equality observed |
| mp_less.test | 10 | 0.000814s | 0.000778s | 0.000830s | byte equality observed |
| mp_list_c.test | 10 | 0.000808s | 0.000798s | 0.000842s | byte equality observed |
| mp_list_v.test | 10 | 0.000366s | 0.000362s | 0.000799s | byte equality observed |
| mp_map_contains.test | 10 | 0.000763s | 0.000784s | 0.000774s | byte equality observed |
| mp_map_erase.test | 10 | 0.000775s | 0.000817s | 0.000825s | byte equality observed |
| mp_map_find.test | 10 | 0.000778s | 0.000810s | 0.000789s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000792s | 0.000783s | 0.000777s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000774s | 0.000812s | 0.000771s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000786s | 0.000778s | 0.000806s | byte equality observed |
| mp_map_insert.test | 10 | 0.000779s | 0.000801s | 0.000804s | byte equality observed |
| mp_map_keys.test | 10 | 0.000785s | 0.000796s | 0.000800s | byte equality observed |
| mp_map_replace.test | 10 | 0.000808s | 0.000788s | 0.000819s | byte equality observed |
| mp_map_update.test | 10 | 0.000793s | 0.000801s | 0.000801s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000793s | 0.000796s | 0.000784s | byte equality observed |
| mp_max.test | 10 | 0.000811s | 0.000809s | 0.000812s | byte equality observed |
| mp_max_element.test | 10 | 0.000794s | 0.000804s | 0.000801s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000370s | 0.000356s | 0.000798s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000784s | 0.000788s | 0.000804s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000362s | 0.000366s | 0.000769s | byte equality observed |
| mp_min.test | 10 | 0.000789s | 0.000795s | 0.000777s | byte equality observed |
| mp_min_element.test | 10 | 0.000792s | 0.000776s | 0.000811s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000360s | 0.000360s | 0.000792s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000788s | 0.000790s | 0.000796s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000361s | 0.000365s | 0.000810s | byte equality observed |
| mp_none_of.test | 10 | 0.000804s | 0.000810s | 0.000790s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000787s | 0.000794s | 0.000788s | byte equality observed |
| mp_not_fn.test | 10 | 0.000792s | 0.000804s | 0.000785s | byte equality observed |
| mp_nth_element.test | 10 | 0.000780s | 0.000800s | 0.000767s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000802s | 0.000822s | 0.000810s | byte equality observed |
| mp_or.test | 10 | 0.000790s | 0.000816s | 0.000823s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000776s | 0.000796s | 0.000788s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000796s | 0.000827s | 0.000768s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000803s | 0.000814s | 0.000815s | byte equality observed |
| mp_partition.test | 10 | 0.000789s | 0.000830s | 0.000836s | byte equality observed |
| mp_partition_q.test | 10 | 0.000806s | 0.000831s | 0.000798s | byte equality observed |
| mp_plus.test | 10 | 0.000798s | 0.000810s | 0.000810s | byte equality observed |
| mp_pop_back.test | 10 | 0.000809s | 0.000818s | 0.000784s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000363s | 0.000361s | 0.000771s | byte equality observed |
| mp_pop_front.test | 10 | 0.000787s | 0.000790s | 0.000766s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000362s | 0.000359s | 0.000765s | byte equality observed |
| mp_power_set.test | 10 | 0.000811s | 0.000812s | 0.000786s | byte equality observed |
| mp_product.test | 10 | 0.000786s | 0.000806s | 0.000781s | byte equality observed |
| mp_push_back.test | 10 | 0.000781s | 0.000810s | 0.000786s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000366s | 0.000366s | 0.000776s | byte equality observed |
| mp_push_front.test | 10 | 0.000783s | 0.000792s | 0.000767s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000356s | 0.000363s | 0.000764s | byte equality observed |
| mp_quote.test | 10 | 0.000792s | 0.000800s | 0.000784s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000778s | 0.000757s | 0.000767s | byte equality observed |
| mp_remove.test | 10 | 0.000794s | 0.000800s | 0.000805s | byte equality observed |
| mp_remove_if.test | 10 | 0.000801s | 0.000797s | 0.000784s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000820s | 0.000821s | 0.000767s | byte equality observed |
| mp_rename.test | 10 | 0.000806s | 0.000782s | 0.000803s | byte equality observed |
| mp_rename_2.test | 10 | 0.000364s | 0.000374s | 0.000756s | byte equality observed |
| mp_rename_v.test | 10 | 0.000355s | 0.000354s | 0.000768s | byte equality observed |
| mp_repeat.test | 10 | 0.000804s | 0.000788s | 0.000789s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000362s | 0.000360s | 0.000794s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000774s | 0.000783s | 0.000775s | byte equality observed |
| mp_replace.test | 10 | 0.000800s | 0.000809s | 0.000784s | byte equality observed |
| mp_replace_at.test | 10 | 0.000780s | 0.000791s | 0.000807s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000778s | 0.000814s | 0.000823s | byte equality observed |
| mp_replace_front.test | 10 | 0.000794s | 0.000794s | 0.000783s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000359s | 0.000363s | 0.000789s | byte equality observed |
| mp_replace_if.test | 10 | 0.000801s | 0.000788s | 0.000818s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000788s | 0.000775s | 0.000774s | byte equality observed |
| mp_replace_second.test | 10 | 0.000784s | 0.000782s | 0.000765s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000364s | 0.000365s | 0.000753s | byte equality observed |
| mp_replace_third.test | 10 | 0.000797s | 0.000788s | 0.000783s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000363s | 0.000363s | 0.000764s | byte equality observed |
| mp_reverse.test | 10 | 0.000784s | 0.000820s | 0.000788s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000802s | 0.000809s | 0.000823s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000780s | 0.000796s | 0.000813s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000767s | 0.000774s | 0.000812s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000795s | 0.000824s | 0.000792s | byte equality observed |
| mp_same.test | 10 | 0.000783s | 0.000829s | 0.000806s | byte equality observed |
| mp_second.test | 10 | 0.000776s | 0.000782s | 0.000798s | byte equality observed |
| mp_second_2.test | 10 | 0.000363s | 0.000370s | 0.000786s | byte equality observed |
| mp_set_contains.test | 10 | 0.000788s | 0.000787s | 0.000794s | byte equality observed |
| mp_set_difference.test | 10 | 0.000784s | 0.000808s | 0.000805s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000806s | 0.000809s | 0.000819s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000820s | 0.000785s | 0.000804s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000795s | 0.000816s | 0.000854s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000808s | 0.000788s | 0.000810s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000832s | 0.000838s | 0.000776s | byte equality observed |
| mp_set_union.test | 10 | 0.000775s | 0.000791s | 0.000802s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000779s | 0.000784s | 0.000789s | byte equality observed |
| mp_similar.test | 10 | 0.000778s | 0.000781s | 0.000789s | byte equality observed |
| mp_size.test | 10 | 0.000792s | 0.000789s | 0.000767s | byte equality observed |
| mp_size_2.test | 10 | 0.000361s | 0.000363s | 0.000766s | byte equality observed |
| mp_slice.test | 10 | 0.000797s | 0.000789s | 0.000810s | byte equality observed |
| mp_slice_2.test | 10 | 0.000361s | 0.000360s | 0.000788s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000791s | 0.000792s | 0.000799s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000804s | 0.000790s | 0.000804s | byte equality observed |
| mp_sort.test | 10 | 0.000788s | 0.000812s | 0.000811s | byte equality observed |
| mp_sort_q.test | 10 | 0.000775s | 0.000808s | 0.000799s | byte equality observed |
| mp_split.test | 10 | 0.000799s | 0.000793s | 0.000770s | byte equality observed |
| mp_starts_with.test | 10 | 0.000777s | 0.000801s | 0.000776s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000789s | 0.000820s | 0.000785s | byte equality observed |
| mp_take.test | 10 | 0.000807s | 0.000803s | 0.000819s | byte equality observed |
| mp_take_2.test | 10 | 0.000361s | 0.000369s | 0.000792s | byte equality observed |
| mp_third.test | 10 | 0.000778s | 0.000789s | 0.000762s | byte equality observed |
| mp_third_2.test | 10 | 0.000362s | 0.000354s | 0.000739s | byte equality observed |
| mp_transform.test | 10 | 0.000800s | 0.000796s | 0.000759s | byte equality observed |
| mp_transform_2.test | 10 | 0.000786s | 0.000787s | 0.000741s | byte equality observed |
| mp_transform_front.test | 10 | 0.000790s | 0.000823s | 0.000780s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000359s | 0.000372s | 0.000755s | byte equality observed |
| mp_transform_if.test | 10 | 0.000777s | 0.000819s | 0.000808s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000786s | 0.000816s | 0.000810s | byte equality observed |
| mp_transform_q.test | 10 | 0.000800s | 0.000825s | 0.000795s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000795s | 0.000806s | 0.000808s | byte equality observed |
| mp_transform_second.test | 10 | 0.000785s | 0.000787s | 0.000780s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000358s | 0.000365s | 0.000748s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000765s | 0.000783s | 0.000765s | byte equality observed |
| mp_transform_third.test | 10 | 0.000783s | 0.000792s | 0.000799s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000359s | 0.000360s | 0.000812s | byte equality observed |
| mp_unique.test | 10 | 0.000792s | 0.000786s | 0.000818s | byte equality observed |
| mp_unique_if.test | 10 | 0.000789s | 0.000787s | 0.000814s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000815s | 0.000797s | 0.000804s | byte equality observed |
| mp_valid.test | 10 | 0.000803s | 0.000788s | 0.000832s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000790s | 0.000785s | 0.000810s | byte equality observed |
| mp_value.test | 10 | 0.000363s | 0.000361s | 0.000799s | byte equality observed |
| mp_with_index.test | 10 | 0.001100s | 0.001054s | 0.001001s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000361s | 0.000369s | 0.000767s | byte equality observed |
| mpl.test | 10 | 0.000802s | 0.000807s | 0.000793s | byte equality observed |
| mpl_list.test | 10 | 0.000801s | 0.000812s | 0.000789s | byte equality observed |
| mpl_tuple.test | 10 | 0.000799s | 0.000784s | 0.000798s | byte equality observed |
| mpl_version.test | 10 | 0.000809s | 0.000780s | 0.000775s | byte equality observed |
| set_version.test | 10 | 0.000786s | 0.000789s | 0.000795s | byte equality observed |
| tuple_apply.test | 10 | 0.000784s | 0.000784s | 0.000807s | byte equality observed |
| tuple_for_each.test | 10 | 0.000774s | 0.000806s | 0.000817s | byte equality observed |
| tuple_transform.test | 10 | 0.000782s | 0.000804s | 0.000827s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000791s | 0.000788s | 0.000818s | byte equality observed |
| tuple_version.test | 10 | 0.000775s | 0.000786s | 0.000831s | byte equality observed |
| utility_version.test | 10 | 0.000794s | 0.000787s | 0.000791s | byte equality observed |
| version.test | 10 | 0.000781s | 0.000781s | 0.000805s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
