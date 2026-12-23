# libs/mp11/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| mp11.test | COMPILE | 0.028786 | 0.059107 | 0.093401 | — | — | — |
| complex_h.test | COMPILE | 0.118102 | 0.258677 | 0.345939 | — | — | — |
| mp_size.test | RUN | 0.144094 | 0.855793 | 0.480760 | 0.001254 | 0.001348 | 0.001278 |
| mp_size_2.test | RUN | 0.012189 | 0.029324 | 0.042582 | 0.000497 | 0.000470 | 0.001125 |
| mp_empty.test | RUN | 0.131947 | 0.511731 | 0.458451 | 0.001178 | 0.001226 | 0.001098 |
| mp_empty_2.test | RUN | 0.011968 | 0.029911 | 0.045021 | 0.000391 | 0.000472 | 0.001065 |
| mp_assign.test | RUN | 0.156302 | 1.133530 | 0.603446 | 0.000916 | 0.001278 | 0.001176 |
| mp_assign_2.test | RUN | 0.011763 | 0.031029 | 0.045461 | 0.000506 | 0.000503 | 0.001129 |
| mp_clear.test | RUN | 0.128945 | 0.471208 | 0.439719 | 0.001183 | 0.001179 | 0.001215 |
| mp_clear_2.test | RUN | 0.012622 | 0.029912 | 0.044618 | 0.000451 | 0.000509 | 0.001154 |
| mp_front.test | RUN | 0.146214 | 0.765560 | 0.514274 | 0.001138 | 0.001303 | 0.001215 |
| mp_front_2.test | RUN | 0.012118 | 0.029537 | 0.044812 | 0.000499 | 0.000496 | 0.001156 |
| mp_pop_front.test | RUN | 0.138690 | 0.805355 | 0.514722 | 0.001203 | 0.001339 | 0.001064 |
| mp_pop_front_2.test | RUN | 0.010316 | 0.029157 | 0.040800 | 0.000469 | 0.000543 | 0.001129 |
| mp_second.test | RUN | 0.133069 | 0.506601 | 0.473214 | 0.001179 | 0.001288 | 0.001107 |
| mp_second_2.test | RUN | 0.012108 | 0.029795 | 0.044168 | 0.000461 | 0.000458 | 0.001125 |
| mp_third.test | RUN | 0.137552 | 0.465643 | 0.449225 | 0.001151 | 0.001199 | 0.001152 |
| mp_third_2.test | RUN | 0.011845 | 0.029081 | 0.043334 | 0.000475 | 0.000518 | 0.000988 |
| mp_push_front.test | RUN | 0.179996 | 1.726449 | 0.843998 | 0.001264 | 0.001320 | 0.001145 |
| mp_push_front_2.test | RUN | 0.012439 | 0.028524 | 0.042323 | 0.000466 | 0.000531 | 0.001212 |
| mp_push_back.test | RUN | 0.182189 | 1.715904 | 0.817443 | 0.001191 | 0.000876 | 0.001052 |
| mp_push_back_2.test | RUN | 0.011480 | 0.030464 | 0.044482 | 0.000475 | 0.000529 | 0.001227 |
| mp_rename.test | RUN | 0.170491 | 1.567894 | 0.718535 | 0.001184 | 0.001312 | 0.001108 |
| mp_rename_2.test | RUN | 0.012388 | 0.030286 | 0.043328 | 0.000477 | 0.000536 | 0.001176 |
| mp_append.test | RUN | 0.176313 | 1.788666 | 0.773413 | 0.001186 | 0.001328 | 0.001213 |
| mp_append_2.test | RUN | 0.429127 | 4.025422 | 1.074160 | 0.001227 | 0.001286 | 0.001144 |
| mp_append_3.test | RUN | 0.012226 | 0.029434 | 0.043117 | 0.000476 | 0.000450 | 0.001068 |
| mp_append_sf.test | RUN | 0.127033 | 0.423060 | 0.422455 | 0.001149 | 0.001240 | 0.001089 |
| mp_replace_front.test | RUN | 0.162281 | 1.273792 | 0.624494 | 0.001196 | 0.001268 | 0.001014 |
| mp_replace_front_2.test | RUN | 0.012842 | 0.030552 | 0.044942 | 0.000483 | 0.000467 | 0.001235 |
| mp_replace_second.test | RUN | 0.161698 | 0.805588 | 0.596955 | 0.001183 | 0.001164 | 0.001408 |
| mp_replace_second_2.test | RUN | 0.013092 | 0.029480 | 0.042179 | 0.000415 | 0.000515 | 0.001075 |
| mp_replace_third.test | RUN | 0.153115 | 0.664501 | 0.537225 | 0.001325 | 0.001289 | 0.001200 |
| mp_replace_third_2.test | RUN | 0.012085 | 0.027724 | 0.044101 | 0.000495 | 0.000458 | 0.001161 |
| mp_apply_q.test | RUN | 0.165810 | 1.560915 | 0.717997 | 0.001194 | 0.001159 | 0.001313 |
| mp_apply_q_sf.test | RUN | 0.133324 | 0.442288 | 0.432424 | 0.001212 | 0.001314 | 0.001230 |
| mp_is_list.test | RUN | 0.135342 | 0.519299 | 0.452349 | 0.001169 | 0.001185 | 0.001247 |
| mp_list_c.test | RUN | 0.137698 | 0.632722 | 0.514843 | 0.001103 | 0.001294 | 0.001258 |
| mp_transform_front.test | RUN | 0.155007 | 1.261413 | 0.626569 | 0.001150 | 0.001158 | 0.001141 |
| mp_transform_front_2.test | RUN | 0.012163 | 0.028906 | 0.042724 | 0.000449 | 0.000459 | 0.001112 |
| mp_transform_second.test | RUN | 0.144845 | 1.088889 | 0.563009 | 0.001116 | 0.001224 | 0.001099 |
| mp_transform_second_2.test | RUN | 0.011107 | 0.028720 | 0.045102 | 0.000453 | 0.000542 | 0.001248 |
| mp_transform_third.test | RUN | 0.136302 | 0.826419 | 0.508466 | 0.001097 | 0.001488 | 0.001067 |
| mp_transform_third_2.test | RUN | 0.010358 | 0.027751 | 0.044978 | 0.000434 | 0.000398 | 0.001115 |
| mp_list_v.test | RUN | 0.011258 | 0.028764 | 0.044451 | 0.000486 | 0.000460 | 0.001108 |
| mp_rename_v.test | RUN | 0.011249 | 0.028223 | 0.043008 | 0.000444 | 0.000439 | 0.001194 |
| mp_is_value_list.test | RUN | 0.121268 | 0.322077 | 0.410420 | 0.001143 | 0.000990 | 0.001125 |
| mp_transform.test | RUN | 0.355804 | 2.685582 | 1.358337 | 0.001211 | 0.001215 | 0.001180 |
| mp_transform_2.test | RUN | 0.114214 | 0.282962 | 0.399354 | 0.001111 | 0.001295 | 0.001326 |
| mp_transform_q.test | RUN | 0.343055 | 2.555552 | 1.307492 | 0.001092 | 0.001415 | 0.001246 |
| mp_transform_q_2.test | RUN | 0.327034 | 0.809617 | 1.691897 | 0.001282 | 0.001210 | 0.001085 |
| mp_transform_sf.test | RUN | 0.134536 | 0.446040 | 0.465788 | 0.001216 | 0.001268 | 0.001306 |
| mp_transform_if.test | RUN | 0.175566 | 1.277530 | 0.700676 | 0.001213 | 0.001268 | 0.001173 |
| mp_transform_if_q.test | RUN | 0.176679 | 1.277439 | 0.706605 | 0.001095 | 0.001060 | 0.001199 |
| mp_filter.test | RUN | 0.151718 | 0.747009 | 0.530244 | 0.000964 | 0.001252 | 0.001000 |
| mp_fill.test | RUN | 0.147556 | 0.569292 | 0.484911 | 0.001120 | 0.001205 | 0.001306 |
| mp_fill_2.test | RUN | 0.021835 | 0.044206 | 0.070980 | 0.000461 | 0.000450 | 0.001110 |
| mp_count.test | RUN | 0.294932 | 1.335806 | 0.770544 | 0.001186 | 0.001111 | 0.001217 |
| mp_count_if.test | RUN | 0.299972 | 1.371423 | 0.832998 | 0.001071 | 0.001255 | 0.001203 |
| mp_count_if_q.test | RUN | 0.146647 | 0.904285 | 0.511340 | 0.001142 | 0.001197 | 0.001056 |
| mp_contains.test | RUN | 0.137988 | 0.540332 | 0.477399 | 0.001106 | 0.001293 | 0.001249 |
| mp_starts_with.test | RUN | 0.144823 | 0.538326 | 0.476239 | 0.001304 | 0.001384 | 0.001070 |
| mp_starts_with_sf.test | RUN | 0.142209 | 0.455498 | 0.440341 | 0.001230 | 0.001153 | 0.001183 |
| mp_repeat.test | RUN | 0.198051 | 2.273724 | 0.908210 | 0.001170 | 0.001101 | 0.001190 |
| mp_repeat_2.test | RUN | 0.021808 | 0.045185 | 0.074012 | 0.000455 | 0.000542 | 0.001211 |
| mp_repeat_3.test | RUN | 0.182651 | 0.287972 | 0.442181 | 0.000921 | 0.001277 | 0.001309 |
| mp_product.test | RUN | 0.169816 | 1.371230 | 0.665787 | 0.001303 | 0.001296 | 0.001100 |
| mp_drop.test | RUN | 0.175420 | 1.714940 | 0.730754 | 0.001315 | 0.001232 | 0.001138 |
| mp_drop_2.test | RUN | 0.021311 | 0.046423 | 0.073945 | 0.000420 | 0.000469 | 0.001164 |
| mp_iota.test | RUN | 0.173601 | 1.434217 | 0.666832 | 0.001289 | 0.001238 | 0.001217 |
| mp_iota_2.test | RUN | 0.186002 | 1.730942 | 0.768092 | 0.001144 | 0.001313 | 0.001409 |
| mp_at.test | RUN | 0.154584 | 0.755106 | 0.520901 | 0.001205 | 0.001277 | 0.001276 |
| mp_at_2.test | RUN | 0.021723 | 0.043999 | 0.072619 | 0.000443 | 0.000463 | 0.001386 |
| mp_at_sf.test | RUN | 0.142113 | 0.454139 | 0.454542 | 0.001246 | 0.001349 | 0.001111 |
| mp_take.test | RUN | 0.241166 | 2.240791 | 0.897394 | 0.001130 | 0.001219 | 0.001379 |
| mp_take_2.test | RUN | 0.021856 | 0.047449 | 0.073993 | 0.000479 | 0.000479 | 0.001091 |
| mp_slice.test | RUN | 0.310565 | 2.293273 | 1.173521 | 0.001355 | 0.001291 | 0.001200 |
| mp_slice_2.test | RUN | 0.022246 | 0.046899 | 0.072554 | 0.000471 | 0.000515 | 0.001287 |
| mp_replace.test | RUN | 0.174103 | 1.152955 | 0.731277 | 0.001122 | 0.001228 | 0.001234 |
| mp_replace_if.test | RUN | 0.167131 | 1.018396 | 0.671481 | 0.001212 | 0.001247 | 0.001271 |
| mp_replace_if_q.test | RUN | 0.163787 | 1.019841 | 0.678060 | 0.001129 | 0.001377 | 0.001278 |
| mp_copy_if.test | RUN | 0.165209 | 1.406275 | 0.636804 | 0.001117 | 0.001279 | 0.001232 |
| mp_copy_if_q.test | RUN | 0.163542 | 1.421450 | 0.642839 | 0.001103 | 0.001229 | 0.001186 |
| mp_remove.test | RUN | 0.160343 | 0.960727 | 0.658213 | 0.001120 | 0.001389 | 0.001211 |
| mp_remove_if.test | RUN | 0.172099 | 1.514940 | 0.684369 | 0.001192 | 0.001181 | 0.001301 |
| mp_remove_if_q.test | RUN | 0.171669 | 1.504164 | 0.685309 | 0.001114 | 0.001312 | 0.001162 |
| mp_partition.test | RUN | 0.167291 | 1.407748 | 0.738389 | 0.001120 | 0.001262 | 0.001250 |
| mp_partition_q.test | RUN | 0.172531 | 1.423110 | 0.743635 | 0.001227 | 0.001321 | 0.001227 |
| mp_sort.test | RUN | 0.163654 | 1.009933 | 0.633114 | 0.001084 | 0.001281 | 0.001315 |
| mp_sort_q.test | RUN | 0.162505 | 1.005785 | 0.640169 | 0.001184 | 0.001353 | 0.001168 |
| mp_find.test | RUN | 0.156680 | 1.086984 | 0.551954 | 0.001159 | 0.001151 | 0.001149 |
| mp_find_if.test | RUN | 0.149778 | 0.984528 | 0.528060 | 0.001323 | 0.001343 | 0.001153 |
| mp_find_if_q.test | RUN | 0.166681 | 1.109128 | 0.656702 | 0.000902 | 0.001334 | 0.001347 |
| mp_reverse.test | RUN | 0.348622 | 3.032785 | 1.296334 | 0.001102 | 0.001209 | 0.001162 |
| mp_fold.test | RUN | 0.631692 | 2.344516 | 3.248409 | 0.001135 | 0.001459 | 0.001020 |
| mp_fold_q.test | RUN | 0.160849 | 1.004234 | 0.604722 | 0.001168 | 0.001256 | 0.001230 |
| mp_fold_q_sf.test | RUN | 0.137567 | 0.452998 | 0.475028 | 0.001247 | 0.001164 | 0.001295 |
| mp_reverse_fold.test | RUN | 0.309296 | 2.227854 | 0.894478 | 0.001141 | 0.001261 | 0.001304 |
| mp_reverse_fold_q.test | RUN | 0.158876 | 1.206638 | 0.655722 | 0.001314 | 0.001304 | 0.001123 |
| mp_unique.test | RUN | 0.161267 | 1.097188 | 0.640299 | 0.001110 | 0.001269 | 0.001123 |
| mp_unique_if.test | RUN | 0.328056 | 2.324870 | 1.026573 | 0.001201 | 0.001228 | 0.001155 |
| mp_unique_if_q.test | RUN | 0.266456 | 2.255312 | 0.821435 | 0.001240 | 0.001295 | 0.001278 |
| mp_all_of.test | RUN | 0.416792 | 1.232305 | 1.065869 | 0.001132 | 0.001405 | 0.001147 |
| mp_all_of_q.test | RUN | 0.145727 | 0.539022 | 0.482885 | 0.001231 | 0.001370 | 0.001184 |
| mp_any_of.test | RUN | 0.410604 | 1.289370 | 1.040182 | 0.001088 | 0.001248 | 0.001161 |
| mp_any_of_q.test | RUN | 0.136075 | 0.535448 | 0.476231 | 0.001159 | 0.001298 | 0.001205 |
| mp_none_of.test | RUN | 0.416020 | 1.290006 | 1.047706 | 0.001310 | 0.001251 | 0.001163 |
| mp_none_of_q.test | RUN | 0.135980 | 0.533653 | 0.439323 | 0.001204 | 0.001213 | 0.001121 |
| mp_replace_at.test | RUN | 0.171076 | 1.110684 | 0.697296 | 0.001036 | 0.001141 | 0.001321 |
| mp_replace_at_c.test | RUN | 0.171800 | 1.106888 | 0.727412 | 0.001207 | 0.001384 | 0.001209 |
| mp_for_each.test | RUN | 0.165207 | 0.723367 | 0.725315 | 0.001103 | 0.001387 | 0.001154 |
| mp_insert.test | RUN | 0.296708 | 2.286377 | 1.051929 | 0.001316 | 0.001240 | 0.001367 |
| mp_insert_2.test | RUN | 0.021520 | 0.048125 | 0.072510 | 0.000439 | 0.000530 | 0.001192 |
| mp_erase.test | RUN | 0.326230 | 2.432543 | 1.235529 | 0.001254 | 0.001248 | 0.001257 |
| mp_erase_2.test | RUN | 0.020866 | 0.046990 | 0.070833 | 0.000510 | 0.000537 | 0.001216 |
| mp_with_index.test | RUN | 0.423313 | 4.857319 | 2.678749 | 0.001584 | 0.001674 | 0.001660 |
| mp_with_index_cx.test | RUN | 0.002383 | 0.014114 | 0.022686 | 0.000430 | 0.000512 | 0.001196 |
| mp_from_sequence.test | RUN | 0.172238 | 1.275274 | 0.694380 | 0.001179 | 0.001295 | 0.001280 |
| mp_from_sequence_2.test | RUN | 0.178047 | 1.489862 | 0.763022 | 0.001099 | 0.001259 | 0.001358 |
| mp_from_sequence_3.test | RUN | 0.148500 | 0.645562 | 0.523775 | 0.001122 | 0.001220 | 0.001238 |
| mp_min_element.test | RUN | 0.143322 | 0.586830 | 0.495635 | 0.001237 | 0.001233 | 0.001097 |
| mp_min_element_2.test | RUN | 0.020045 | 0.046622 | 0.073155 | 0.000457 | 0.000492 | 0.001325 |
| mp_min_element_q.test | RUN | 0.145785 | 0.589512 | 0.492344 | 0.001094 | 0.001306 | 0.001160 |
| mp_min_element_q_2.test | RUN | 0.021195 | 0.046208 | 0.070573 | 0.000492 | 0.000500 | 0.001184 |
| mp_max_element.test | RUN | 0.143557 | 0.580218 | 0.490767 | 0.001283 | 0.001242 | 0.001227 |
| mp_max_element_2.test | RUN | 0.020278 | 0.043485 | 0.070384 | 0.000470 | 0.000463 | 0.001200 |
| mp_max_element_q.test | RUN | 0.148349 | 0.590926 | 0.480011 | 0.001171 | 0.001257 | 0.001285 |
| mp_max_element_q_2.test | RUN | 0.021152 | 0.044544 | 0.068241 | 0.000467 | 0.000517 | 0.001092 |
| mp_nth_element.test | RUN | 0.161387 | 0.835783 | 0.620779 | 0.001422 | 0.001309 | 0.001236 |
| mp_nth_element_q.test | RUN | 0.159780 | 0.818085 | 0.587559 | 0.001350 | 0.001159 | 0.001149 |
| mp_back.test | RUN | 0.160290 | 0.685662 | 0.574166 | 0.001086 | 0.001113 | 0.001117 |
| mp_back_2.test | RUN | 0.021806 | 0.046423 | 0.071547 | 0.000500 | 0.000472 | 0.001236 |
| mp_pop_back.test | RUN | 0.499061 | 4.606548 | 1.236128 | 0.001290 | 0.001187 | 0.001155 |
| mp_pop_back_2.test | RUN | 0.021743 | 0.046845 | 0.069184 | 0.000488 | 0.000520 | 0.001159 |
| mp_flatten.test | RUN | 0.189421 | 1.627217 | 0.812956 | 0.001118 | 0.001247 | 0.001214 |
| mp_rotate_left.test | RUN | 0.188445 | 1.749616 | 0.814206 | 0.001132 | 0.001394 | 0.001212 |
| mp_rotate_right.test | RUN | 0.189168 | 1.760809 | 0.813913 | 0.001267 | 0.001234 | 0.001221 |
| mp_power_set.test | RUN | 0.182512 | 1.667496 | 0.813597 | 0.001201 | 0.001346 | 0.001112 |
| mp_partial_sum.test | RUN | 0.268920 | 2.276736 | 0.929612 | 0.001361 | 0.001217 | 0.001101 |
| mp_iterate.test | RUN | 0.159528 | 0.660728 | 0.629652 | 0.001209 | 0.001289 | 0.001134 |
| mp_pairwise_fold.test | RUN | 0.188160 | 1.540874 | 0.818450 | 0.001357 | 0.001404 | 0.001117 |
| mp_pairwise_fold_q.test | RUN | 0.143058 | 0.443562 | 0.461972 | 0.001254 | 0.001340 | 0.001216 |
| mp_sliding_fold.test | RUN | 0.404784 | 2.998327 | 1.521522 | 0.001161 | 0.001331 | 0.001222 |
| mp_sliding_fold_q.test | RUN | 0.404127 | 3.003080 | 1.529111 | 0.001156 | 0.001262 | 0.001117 |
| mp_intersperse.test | RUN | 0.173943 | 1.099577 | 0.705163 | 0.001381 | 0.001288 | 0.001247 |
| mp_split.test | RUN | 0.276055 | 2.118151 | 0.987879 | 0.001195 | 0.001263 | 0.001118 |
| mp_join.test | RUN | 0.199182 | 1.787406 | 0.889833 | 0.001128 | 0.001358 | 0.001196 |
| integral.test | RUN | 0.149869 | 0.777362 | 0.515271 | 0.001142 | 0.001245 | 0.001256 |
| mp_value.test | RUN | 0.009375 | 0.025298 | 0.035870 | 0.000506 | 0.000490 | 0.000894 |
| mp_identity.test | RUN | 0.145485 | 0.712139 | 0.496268 | 0.001085 | 0.001153 | 0.001196 |
| mp_inherit.test | RUN | 0.140167 | 0.508491 | 0.461628 | 0.001086 | 0.001219 | 0.001166 |
| mp_if.test | RUN | 0.142030 | 0.581356 | 0.464829 | 0.001158 | 0.001193 | 0.001101 |
| mp_if_sf.test | RUN | 0.133185 | 0.429603 | 0.414600 | 0.000924 | 0.001212 | 0.001242 |
| mp_eval_if.test | RUN | 0.142997 | 0.625577 | 0.482211 | 0.001169 | 0.001186 | 0.001256 |
| mp_eval_if_sf.test | RUN | 0.136831 | 0.444879 | 0.435150 | 0.001176 | 0.001201 | 0.001181 |
| mp_valid.test | RUN | 0.136290 | 0.447948 | 0.432247 | 0.001153 | 0.000824 | 0.001218 |
| mp_defer.test | RUN | 0.146814 | 0.750040 | 0.523764 | 0.001120 | 0.001302 | 0.001163 |
| mp_quote.test | RUN | 0.148337 | 0.764846 | 0.550691 | 0.001206 | 0.001212 | 0.001188 |
| mp_invoke_q.test | RUN | 0.161273 | 0.992566 | 0.605158 | 0.001153 | 0.001300 | 0.001042 |
| mp_invoke_q_sf.test | RUN | 0.131995 | 0.435441 | 0.417573 | 0.001147 | 0.001399 | 0.001133 |
| mp_quote_trait.test | RUN | 0.148615 | 0.838713 | 0.525473 | 0.001088 | 0.001221 | 0.001145 |
| mp_cond.test | RUN | 0.139547 | 0.512257 | 0.463045 | 0.001235 | 0.001292 | 0.001113 |
| mp_cond_sf.test | RUN | 0.134736 | 0.437798 | 0.417879 | 0.001163 | 0.001360 | 0.001077 |
| mp_not_fn.test | RUN | 0.132902 | 0.432082 | 0.425980 | 0.001193 | 0.001370 | 0.001091 |
| mp_eval_if_not.test | RUN | 0.143100 | 0.628043 | 0.480096 | 0.001176 | 0.001238 | 0.001191 |
| mp_eval_or.test | RUN | 0.136718 | 0.332704 | 0.439972 | 0.001333 | 0.001162 | 0.001087 |
| mp_compose.test | RUN | 0.160594 | 1.033966 | 0.579533 | 0.001247 | 0.001339 | 0.001107 |
| mp_valid_and_true.test | RUN | 0.145407 | 0.527709 | 0.453896 | 0.001408 | 0.001302 | 0.001114 |
| mp_compose_sf.test | COMPILE | 0.033709 | 0.058364 | 0.096771 | — | — | — |
| integer_sequence.test | RUN | 0.168171 | 1.019996 | 0.653993 | 0.000914 | 0.001234 | 0.001173 |
| tuple_for_each.test | RUN | 0.139332 | 0.372955 | 0.461371 | 0.001164 | 0.001238 | 0.001281 |
| tuple_for_each_cx.test | COMPILE | 0.023882 | 0.054584 | 0.080440 | — | — | — |
| tuple_apply.test | RUN | 0.140810 | 0.369897 | 0.471464 | 0.001266 | 0.001310 | 0.001045 |
| tuple_apply_cx.test | COMPILE | 0.038388 | 0.074827 | 0.111825 | — | — | — |
| construct_from_tuple.test | RUN | 0.148521 | 0.403900 | 0.465438 | 0.001316 | 0.001366 | 0.001150 |
| construct_from_tuple_cx.test | COMPILE | 0.037318 | 0.073987 | 0.102048 | — | — | — |
| tuple_transform.test | RUN | 0.225809 | 0.815491 | 0.903294 | 0.001408 | 0.001202 | 0.001302 |
| tuple_transform_2.test | RUN | 0.194057 | 0.581146 | 0.815392 | 0.001278 | 0.001288 | 0.001271 |
| tuple_transform_cx.test | COMPILE | 0.032921 | 0.072448 | 0.102238 | — | — | — |
| mp_set_contains.test | RUN | 0.141338 | 0.534772 | 0.461512 | 0.001325 | 0.001357 | 0.001318 |
| mp_set_push_back.test | RUN | 0.185084 | 1.660935 | 0.806732 | 0.001248 | 0.001257 | 0.001294 |
| mp_set_push_front.test | RUN | 0.266328 | 2.015643 | 0.926221 | 0.001145 | 0.001292 | 0.001089 |
| mp_is_set.test | RUN | 0.139621 | 0.534055 | 0.466892 | 0.001310 | 0.001272 | 0.001413 |
| mp_set_union.test | RUN | 0.182317 | 1.422105 | 0.780584 | 0.001134 | 0.001360 | 0.001133 |
| mp_set_union_sf.test | RUN | 0.137246 | 0.423788 | 0.431145 | 0.001096 | 0.001233 | 0.001175 |
| mp_set_difference.test | RUN | 0.165081 | 1.103923 | 0.647813 | 0.001171 | 0.001187 | 0.001240 |
| mp_set_difference_sf.test | RUN | 0.132138 | 0.420560 | 0.434637 | 0.001247 | 0.001359 | 0.001072 |
| mp_set_intersection.test | RUN | 0.161395 | 1.094720 | 0.629192 | 0.001127 | 0.001360 | 0.001197 |
| mp_set_intersection_sf.test | RUN | 0.136074 | 0.427910 | 0.437702 | 0.001283 | 0.001283 | 0.001508 |
| mp_all.test | RUN | 0.139109 | 0.527166 | 0.463494 | 0.001170 | 0.001256 | 0.001214 |
| mp_all_2.test | RUN | 0.420891 | 1.140011 | 1.053866 | 0.001315 | 0.001226 | 0.001250 |
| mp_and.test | RUN | 0.140880 | 0.527756 | 0.466433 | 0.001261 | 0.001438 | 0.001297 |
| mp_any.test | RUN | 0.134579 | 0.517560 | 0.479227 | 0.001082 | 0.001370 | 0.001111 |
| mp_any_2.test | RUN | 0.418625 | 1.140387 | 1.031439 | 0.001252 | 0.001257 | 0.001302 |
| mp_or.test | RUN | 0.145569 | 0.515436 | 0.483086 | 0.001206 | 0.001261 | 0.001235 |
| mp_same.test | RUN | 0.274810 | 0.872045 | 0.748942 | 0.001217 | 0.001274 | 0.001221 |
| mp_plus.test | RUN | 0.152165 | 0.625777 | 0.499003 | 0.001052 | 0.001229 | 0.001163 |
| mp_less.test | RUN | 0.138519 | 0.518287 | 0.462997 | 0.001175 | 0.001304 | 0.001188 |
| mp_min.test | RUN | 0.135762 | 0.486005 | 0.451395 | 0.001359 | 0.001333 | 0.001256 |
| mp_max.test | RUN | 0.140830 | 0.537371 | 0.470085 | 0.001223 | 0.001371 | 0.001104 |
| mp_similar.test | RUN | 0.140498 | 0.531799 | 0.465254 | 0.001138 | 0.001245 | 0.001188 |
| mp_map_find.test | RUN | 0.164672 | 0.981037 | 0.611724 | 0.001322 | 0.001293 | 0.001235 |
| mp_map_find_2.test | RUN | 0.150466 | 0.372007 | 0.523284 | 0.001438 | 0.001219 | 0.001034 |
| mp_map_find_3.test | RUN | 0.151461 | 0.371643 | 0.516530 | 0.001107 | 0.001202 | 0.001109 |
| mp_map_find_4.test | RUN | 0.147120 | 0.343789 | 0.480190 | 0.001117 | 0.001172 | 0.001026 |
| mp_map_contains.test | RUN | 0.147411 | 0.539077 | 0.481650 | 0.001203 | 0.001248 | 0.001260 |
| mp_map_insert.test | RUN | 0.192854 | 1.868643 | 0.884863 | 0.001222 | 0.001334 | 0.001213 |
| mp_map_replace.test | RUN | 0.281623 | 2.145255 | 1.019573 | 0.001308 | 0.001433 | 0.001208 |
| mp_map_erase.test | RUN | 0.191472 | 1.585080 | 0.847245 | 0.001167 | 0.001314 | 0.001176 |
| mp_map_update.test | RUN | 0.168574 | 1.011698 | 0.647007 | 0.001091 | 0.001334 | 0.001136 |
| mp_map_update_q.test | RUN | 0.168630 | 1.023856 | 0.640981 | 0.001125 | 0.001280 | 0.001262 |
| mp_map_keys.test | RUN | 0.166339 | 0.904697 | 0.622360 | 0.001111 | 0.001121 | 0.001028 |
| mp_is_map.test | RUN | 0.153292 | 0.541448 | 0.506726 | 0.001196 | 0.001274 | 0.001093 |
| mp_bind.test | RUN | 0.185184 | 1.645834 | 0.772845 | 0.000981 | 0.001192 | 0.001262 |
| mp_bind_q.test | RUN | 0.165306 | 1.010355 | 0.611904 | 0.001168 | 0.001285 | 0.001026 |
| mp_bind_front.test | RUN | 0.161130 | 1.117653 | 0.590365 | 0.001299 | 0.001260 | 0.001096 |
| mp_bind_back.test | RUN | 0.163231 | 1.116408 | 0.579662 | 0.001228 | 0.001175 | 0.000917 |
| mp_lambda.test | RUN | 0.414302 | 3.332179 | 1.590900 | 0.001293 | 0.000861 | 0.001117 |
| mpl.test | RUN | 0.336775 | 0.833227 | 1.244562 | 0.001296 | 0.001322 | 0.001121 |
| mpl_list.test | RUN | 0.177154 | 0.654094 | 0.578854 | 0.001167 | 0.001054 | 0.001173 |
| mpl_tuple.test | RUN | 0.179912 | 0.648091 | 0.561961 | 0.001172 | 0.001047 | 0.001272 |
| version.test | RUN | 0.089892 | 0.233556 | 0.295000 | 0.001245 | 0.001349 | 0.001112 |
| mp11_version.test | RUN | 0.109691 | 0.265113 | 0.338165 | 0.001095 | 0.001134 | 0.001181 |
| list_version.test | RUN | 0.092336 | 0.237010 | 0.300421 | 0.001184 | 0.001184 | 0.001054 |
| algorithm_version.test | RUN | 0.100769 | 0.245769 | 0.316914 | 0.001036 | 0.001309 | 0.001001 |
| integral_version.test | RUN | 0.091683 | 0.226817 | 0.287086 | 0.001082 | 0.001023 | 0.001108 |
| utility_version.test | RUN | 0.090214 | 0.235793 | 0.294550 | 0.001199 | 0.001119 | 0.001207 |
| function_version.test | RUN | 0.092624 | 0.238358 | 0.300597 | 0.001234 | 0.001234 | 0.001232 |
| map_version.test | RUN | 0.101792 | 0.251254 | 0.320868 | 0.000986 | 0.001124 | 0.001107 |
| set_version.test | RUN | 0.092958 | 0.236450 | 0.301278 | 0.001524 | 0.001151 | 0.001050 |
| bind_version.test | RUN | 0.101615 | 0.249678 | 0.323283 | 0.001254 | 0.001106 | 0.001187 |
| integer_sequence_version.test | RUN | 0.089821 | 0.227342 | 0.288064 | 0.001154 | 0.001247 | 0.000814 |
| tuple_version.test | RUN | 0.101908 | 0.252086 | 0.208613 | 0.000794 | 0.001089 | 0.001353 |
| mpl_version.test | RUN | 0.097506 | 0.172598 | 0.310514 | 0.000931 | 0.000894 | 0.000881 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 1.009×, 1.005× | 1.004× |
| clang | 1.091× | 1.092×, 1.089× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| algorithm_version.test | 10 | 0.000709s | 0.000698s | 0.000733s | byte equality observed |
| bind_version.test | 10 | 0.000716s | 0.000708s | 0.000718s | byte equality observed |
| construct_from_tuple.test | 10 | 0.000745s | 0.000708s | 0.000718s | byte equality observed |
| function_version.test | 10 | 0.000725s | 0.000720s | 0.000734s | byte equality observed |
| integer_sequence.test | 10 | 0.000723s | 0.000736s | 0.000741s | byte equality observed |
| integer_sequence_version.test | 10 | 0.000716s | 0.000715s | 0.000728s | byte equality observed |
| integral.test | 10 | 0.000732s | 0.000731s | 0.000716s | byte equality observed |
| integral_version.test | 10 | 0.000727s | 0.000730s | 0.000720s | byte equality observed |
| list_version.test | 10 | 0.000729s | 0.000732s | 0.000721s | byte equality observed |
| map_version.test | 10 | 0.000730s | 0.000732s | 0.000707s | byte equality observed |
| mp11_version.test | 10 | 0.000733s | 0.000740s | 0.000733s | byte equality observed |
| mp_all.test | 10 | 0.000727s | 0.000733s | 0.000762s | byte equality observed |
| mp_all_2.test | 10 | 0.000731s | 0.000741s | 0.000755s | byte equality observed |
| mp_all_of.test | 10 | 0.000730s | 0.000728s | 0.000779s | byte equality observed |
| mp_all_of_q.test | 10 | 0.000727s | 0.000716s | 0.000767s | byte equality observed |
| mp_and.test | 10 | 0.000720s | 0.000710s | 0.000774s | byte equality observed |
| mp_any.test | 10 | 0.000742s | 0.000733s | 0.000790s | byte equality observed |
| mp_any_2.test | 10 | 0.000732s | 0.000748s | 0.000789s | byte equality observed |
| mp_any_of.test | 10 | 0.000700s | 0.000744s | 0.000789s | byte equality observed |
| mp_any_of_q.test | 10 | 0.000706s | 0.000728s | 0.000792s | byte equality observed |
| mp_append.test | 10 | 0.000718s | 0.000733s | 0.000785s | byte equality observed |
| mp_append_2.test | 10 | 0.000721s | 0.000729s | 0.000797s | byte equality observed |
| mp_append_3.test | 10 | 0.000329s | 0.000349s | 0.000778s | byte equality observed |
| mp_append_sf.test | 10 | 0.000725s | 0.000731s | 0.000759s | byte equality observed |
| mp_apply_q.test | 10 | 0.000708s | 0.000728s | 0.000772s | byte equality observed |
| mp_apply_q_sf.test | 10 | 0.000731s | 0.000708s | 0.000793s | byte equality observed |
| mp_assign.test | 10 | 0.000722s | 0.000723s | 0.000779s | byte equality observed |
| mp_assign_2.test | 10 | 0.000347s | 0.000343s | 0.000749s | byte equality observed |
| mp_at.test | 10 | 0.000741s | 0.000743s | 0.000743s | byte equality observed |
| mp_at_2.test | 10 | 0.000347s | 0.000338s | 0.000753s | byte equality observed |
| mp_at_sf.test | 10 | 0.000758s | 0.000744s | 0.000790s | byte equality observed |
| mp_back.test | 10 | 0.000773s | 0.000739s | 0.000775s | byte equality observed |
| mp_back_2.test | 10 | 0.000366s | 0.000357s | 0.000777s | byte equality observed |
| mp_bind.test | 10 | 0.000772s | 0.000790s | 0.000772s | byte equality observed |
| mp_bind_back.test | 10 | 0.000805s | 0.000769s | 0.000795s | byte equality observed |
| mp_bind_front.test | 10 | 0.000789s | 0.000781s | 0.000790s | byte equality observed |
| mp_bind_q.test | 10 | 0.000801s | 0.000812s | 0.000778s | byte equality observed |
| mp_clear.test | 10 | 0.000764s | 0.000797s | 0.000772s | byte equality observed |
| mp_clear_2.test | 10 | 0.000364s | 0.000365s | 0.000765s | byte equality observed |
| mp_compose.test | 10 | 0.000783s | 0.000783s | 0.000744s | byte equality observed |
| mp_cond.test | 10 | 0.000804s | 0.000791s | 0.000773s | byte equality observed |
| mp_cond_sf.test | 10 | 0.000797s | 0.000818s | 0.000787s | byte equality observed |
| mp_contains.test | 10 | 0.000785s | 0.000794s | 0.000809s | byte equality observed |
| mp_copy_if.test | 10 | 0.000774s | 0.000782s | 0.000798s | byte equality observed |
| mp_copy_if_q.test | 10 | 0.000793s | 0.000808s | 0.000798s | byte equality observed |
| mp_count.test | 10 | 0.000789s | 0.000826s | 0.000807s | byte equality observed |
| mp_count_if.test | 10 | 0.000802s | 0.000821s | 0.000762s | byte equality observed |
| mp_count_if_q.test | 10 | 0.000787s | 0.000814s | 0.000780s | byte equality observed |
| mp_defer.test | 10 | 0.000802s | 0.000822s | 0.000784s | byte equality observed |
| mp_drop.test | 10 | 0.000782s | 0.000816s | 0.000791s | byte equality observed |
| mp_drop_2.test | 10 | 0.000360s | 0.000357s | 0.000767s | byte equality observed |
| mp_empty.test | 10 | 0.000781s | 0.000777s | 0.000780s | byte equality observed |
| mp_empty_2.test | 10 | 0.000363s | 0.000363s | 0.000766s | byte equality observed |
| mp_erase.test | 10 | 0.000811s | 0.000791s | 0.000765s | byte equality observed |
| mp_erase_2.test | 10 | 0.000363s | 0.000358s | 0.000793s | byte equality observed |
| mp_eval_if.test | 10 | 0.000778s | 0.000811s | 0.000770s | byte equality observed |
| mp_eval_if_not.test | 10 | 0.000781s | 0.000803s | 0.000783s | byte equality observed |
| mp_eval_if_sf.test | 10 | 0.000772s | 0.000798s | 0.000794s | byte equality observed |
| mp_eval_or.test | 10 | 0.000781s | 0.000775s | 0.000785s | byte equality observed |
| mp_fill.test | 10 | 0.000783s | 0.000779s | 0.000789s | byte equality observed |
| mp_fill_2.test | 10 | 0.000363s | 0.000362s | 0.000741s | byte equality observed |
| mp_filter.test | 10 | 0.000783s | 0.000776s | 0.000799s | byte equality observed |
| mp_find.test | 10 | 0.000766s | 0.000784s | 0.000777s | byte equality observed |
| mp_find_if.test | 10 | 0.000797s | 0.000763s | 0.000779s | byte equality observed |
| mp_find_if_q.test | 10 | 0.000794s | 0.000786s | 0.000790s | byte equality observed |
| mp_flatten.test | 10 | 0.000781s | 0.000796s | 0.000783s | byte equality observed |
| mp_fold.test | 10 | 0.000803s | 0.000794s | 0.000763s | byte equality observed |
| mp_fold_q.test | 10 | 0.000781s | 0.000792s | 0.000784s | byte equality observed |
| mp_fold_q_sf.test | 10 | 0.000792s | 0.000793s | 0.000792s | byte equality observed |
| mp_for_each.test | 10 | 0.000778s | 0.000787s | 0.000795s | byte equality observed |
| mp_from_sequence.test | 10 | 0.000803s | 0.000799s | 0.000814s | byte equality observed |
| mp_from_sequence_2.test | 10 | 0.000802s | 0.000806s | 0.000815s | byte equality observed |
| mp_from_sequence_3.test | 10 | 0.000790s | 0.000790s | 0.000789s | byte equality observed |
| mp_front.test | 10 | 0.000779s | 0.000788s | 0.000805s | byte equality observed |
| mp_front_2.test | 10 | 0.000360s | 0.000367s | 0.000758s | byte equality observed |
| mp_identity.test | 10 | 0.000784s | 0.000781s | 0.000808s | byte equality observed |
| mp_if.test | 10 | 0.000779s | 0.000774s | 0.000796s | byte equality observed |
| mp_if_sf.test | 10 | 0.000801s | 0.000787s | 0.000801s | byte equality observed |
| mp_inherit.test | 10 | 0.000815s | 0.000793s | 0.000793s | byte equality observed |
| mp_insert.test | 10 | 0.000796s | 0.000792s | 0.000793s | byte equality observed |
| mp_insert_2.test | 10 | 0.000362s | 0.000362s | 0.000784s | byte equality observed |
| mp_intersperse.test | 10 | 0.000793s | 0.000804s | 0.000773s | byte equality observed |
| mp_invoke_q.test | 10 | 0.000773s | 0.000804s | 0.000800s | byte equality observed |
| mp_invoke_q_sf.test | 10 | 0.000809s | 0.000802s | 0.000788s | byte equality observed |
| mp_iota.test | 10 | 0.000782s | 0.000803s | 0.000777s | byte equality observed |
| mp_iota_2.test | 10 | 0.000812s | 0.000816s | 0.000787s | byte equality observed |
| mp_is_list.test | 10 | 0.000815s | 0.000829s | 0.000796s | byte equality observed |
| mp_is_map.test | 10 | 0.000803s | 0.000801s | 0.000783s | byte equality observed |
| mp_is_set.test | 10 | 0.000776s | 0.000766s | 0.000790s | byte equality observed |
| mp_is_value_list.test | 10 | 0.000787s | 0.000770s | 0.000787s | byte equality observed |
| mp_iterate.test | 10 | 0.000796s | 0.000803s | 0.000788s | byte equality observed |
| mp_join.test | 10 | 0.000782s | 0.000796s | 0.000789s | byte equality observed |
| mp_lambda.test | 10 | 0.000790s | 0.000804s | 0.000820s | byte equality observed |
| mp_less.test | 10 | 0.000792s | 0.000778s | 0.000770s | byte equality observed |
| mp_list_c.test | 10 | 0.000798s | 0.000785s | 0.000774s | byte equality observed |
| mp_list_v.test | 10 | 0.000365s | 0.000357s | 0.000748s | byte equality observed |
| mp_map_contains.test | 10 | 0.000783s | 0.000779s | 0.000760s | byte equality observed |
| mp_map_erase.test | 10 | 0.000797s | 0.000791s | 0.000809s | byte equality observed |
| mp_map_find.test | 10 | 0.000794s | 0.000783s | 0.000789s | byte equality observed |
| mp_map_find_2.test | 10 | 0.000789s | 0.000775s | 0.000773s | byte equality observed |
| mp_map_find_3.test | 10 | 0.000791s | 0.000765s | 0.000804s | byte equality observed |
| mp_map_find_4.test | 10 | 0.000808s | 0.000787s | 0.000776s | byte equality observed |
| mp_map_insert.test | 10 | 0.000799s | 0.000819s | 0.000785s | byte equality observed |
| mp_map_keys.test | 10 | 0.000807s | 0.000790s | 0.000790s | byte equality observed |
| mp_map_replace.test | 10 | 0.000794s | 0.000781s | 0.000765s | byte equality observed |
| mp_map_update.test | 10 | 0.000796s | 0.000783s | 0.000785s | byte equality observed |
| mp_map_update_q.test | 10 | 0.000797s | 0.000794s | 0.000760s | byte equality observed |
| mp_max.test | 10 | 0.000808s | 0.000801s | 0.000807s | byte equality observed |
| mp_max_element.test | 10 | 0.000786s | 0.000799s | 0.000792s | byte equality observed |
| mp_max_element_2.test | 10 | 0.000365s | 0.000349s | 0.000770s | byte equality observed |
| mp_max_element_q.test | 10 | 0.000778s | 0.000802s | 0.000772s | byte equality observed |
| mp_max_element_q_2.test | 10 | 0.000367s | 0.000357s | 0.000758s | byte equality observed |
| mp_min.test | 10 | 0.000782s | 0.000798s | 0.000771s | byte equality observed |
| mp_min_element.test | 10 | 0.000765s | 0.000781s | 0.000783s | byte equality observed |
| mp_min_element_2.test | 10 | 0.000362s | 0.000364s | 0.000796s | byte equality observed |
| mp_min_element_q.test | 10 | 0.000785s | 0.000785s | 0.000770s | byte equality observed |
| mp_min_element_q_2.test | 10 | 0.000364s | 0.000363s | 0.000797s | byte equality observed |
| mp_none_of.test | 10 | 0.000801s | 0.000784s | 0.000776s | byte equality observed |
| mp_none_of_q.test | 10 | 0.000791s | 0.000784s | 0.000791s | byte equality observed |
| mp_not_fn.test | 10 | 0.000771s | 0.000828s | 0.000753s | byte equality observed |
| mp_nth_element.test | 10 | 0.000788s | 0.000828s | 0.000770s | byte equality observed |
| mp_nth_element_q.test | 10 | 0.000797s | 0.000801s | 0.000800s | byte equality observed |
| mp_or.test | 10 | 0.000774s | 0.000807s | 0.000770s | byte equality observed |
| mp_pairwise_fold.test | 10 | 0.000792s | 0.000801s | 0.000773s | byte equality observed |
| mp_pairwise_fold_q.test | 10 | 0.000797s | 0.000804s | 0.000786s | byte equality observed |
| mp_partial_sum.test | 10 | 0.000813s | 0.000781s | 0.000808s | byte equality observed |
| mp_partition.test | 10 | 0.000792s | 0.000819s | 0.000813s | byte equality observed |
| mp_partition_q.test | 10 | 0.000803s | 0.000822s | 0.000785s | byte equality observed |
| mp_plus.test | 10 | 0.000805s | 0.000822s | 0.000796s | byte equality observed |
| mp_pop_back.test | 10 | 0.000799s | 0.000787s | 0.000800s | byte equality observed |
| mp_pop_back_2.test | 10 | 0.000361s | 0.000354s | 0.000770s | byte equality observed |
| mp_pop_front.test | 10 | 0.000790s | 0.000781s | 0.000744s | byte equality observed |
| mp_pop_front_2.test | 10 | 0.000356s | 0.000354s | 0.000782s | byte equality observed |
| mp_power_set.test | 10 | 0.000781s | 0.000817s | 0.000825s | byte equality observed |
| mp_product.test | 10 | 0.000788s | 0.000772s | 0.000828s | byte equality observed |
| mp_push_back.test | 10 | 0.000770s | 0.000785s | 0.000813s | byte equality observed |
| mp_push_back_2.test | 10 | 0.000364s | 0.000367s | 0.000776s | byte equality observed |
| mp_push_front.test | 10 | 0.000775s | 0.000782s | 0.000772s | byte equality observed |
| mp_push_front_2.test | 10 | 0.000371s | 0.000362s | 0.000793s | byte equality observed |
| mp_quote.test | 10 | 0.000786s | 0.000812s | 0.000755s | byte equality observed |
| mp_quote_trait.test | 10 | 0.000784s | 0.000782s | 0.000764s | byte equality observed |
| mp_remove.test | 10 | 0.000771s | 0.000815s | 0.000770s | byte equality observed |
| mp_remove_if.test | 10 | 0.000799s | 0.000797s | 0.000780s | byte equality observed |
| mp_remove_if_q.test | 10 | 0.000799s | 0.000781s | 0.000764s | byte equality observed |
| mp_rename.test | 10 | 0.000773s | 0.000804s | 0.000786s | byte equality observed |
| mp_rename_2.test | 10 | 0.000360s | 0.000375s | 0.000783s | byte equality observed |
| mp_rename_v.test | 10 | 0.000356s | 0.000361s | 0.000755s | byte equality observed |
| mp_repeat.test | 10 | 0.000780s | 0.000781s | 0.000764s | byte equality observed |
| mp_repeat_2.test | 10 | 0.000364s | 0.000356s | 0.000756s | byte equality observed |
| mp_repeat_3.test | 10 | 0.000784s | 0.000782s | 0.000775s | byte equality observed |
| mp_replace.test | 10 | 0.000774s | 0.000786s | 0.000801s | byte equality observed |
| mp_replace_at.test | 10 | 0.000797s | 0.000760s | 0.000809s | byte equality observed |
| mp_replace_at_c.test | 10 | 0.000803s | 0.000806s | 0.000802s | byte equality observed |
| mp_replace_front.test | 10 | 0.000787s | 0.000806s | 0.000794s | byte equality observed |
| mp_replace_front_2.test | 10 | 0.000366s | 0.000358s | 0.000792s | byte equality observed |
| mp_replace_if.test | 10 | 0.000780s | 0.000800s | 0.000808s | byte equality observed |
| mp_replace_if_q.test | 10 | 0.000778s | 0.000798s | 0.000829s | byte equality observed |
| mp_replace_second.test | 10 | 0.000786s | 0.000785s | 0.000792s | byte equality observed |
| mp_replace_second_2.test | 10 | 0.000356s | 0.000357s | 0.000788s | byte equality observed |
| mp_replace_third.test | 10 | 0.000788s | 0.000790s | 0.000790s | byte equality observed |
| mp_replace_third_2.test | 10 | 0.000361s | 0.000357s | 0.000777s | byte equality observed |
| mp_reverse.test | 10 | 0.000799s | 0.000789s | 0.000801s | byte equality observed |
| mp_reverse_fold.test | 10 | 0.000810s | 0.000787s | 0.000801s | byte equality observed |
| mp_reverse_fold_q.test | 10 | 0.000781s | 0.000792s | 0.000802s | byte equality observed |
| mp_rotate_left.test | 10 | 0.000783s | 0.000787s | 0.000797s | byte equality observed |
| mp_rotate_right.test | 10 | 0.000782s | 0.000834s | 0.000757s | byte equality observed |
| mp_same.test | 10 | 0.000800s | 0.000803s | 0.000794s | byte equality observed |
| mp_second.test | 10 | 0.000770s | 0.000797s | 0.000775s | byte equality observed |
| mp_second_2.test | 10 | 0.000364s | 0.000359s | 0.000771s | byte equality observed |
| mp_set_contains.test | 10 | 0.000823s | 0.000793s | 0.000790s | byte equality observed |
| mp_set_difference.test | 10 | 0.000768s | 0.000798s | 0.000778s | byte equality observed |
| mp_set_difference_sf.test | 10 | 0.000802s | 0.000801s | 0.000789s | byte equality observed |
| mp_set_intersection.test | 10 | 0.000780s | 0.000800s | 0.000792s | byte equality observed |
| mp_set_intersection_sf.test | 10 | 0.000792s | 0.000786s | 0.000795s | byte equality observed |
| mp_set_push_back.test | 10 | 0.000810s | 0.000795s | 0.000786s | byte equality observed |
| mp_set_push_front.test | 10 | 0.000808s | 0.000807s | 0.000785s | byte equality observed |
| mp_set_union.test | 10 | 0.000824s | 0.000827s | 0.000795s | byte equality observed |
| mp_set_union_sf.test | 10 | 0.000780s | 0.000799s | 0.000767s | byte equality observed |
| mp_similar.test | 10 | 0.000780s | 0.000795s | 0.000813s | byte equality observed |
| mp_size.test | 10 | 0.000788s | 0.000787s | 0.000769s | byte equality observed |
| mp_size_2.test | 10 | 0.000360s | 0.000362s | 0.000786s | byte equality observed |
| mp_slice.test | 10 | 0.000805s | 0.000792s | 0.000770s | byte equality observed |
| mp_slice_2.test | 10 | 0.000362s | 0.000356s | 0.000783s | byte equality observed |
| mp_sliding_fold.test | 10 | 0.000826s | 0.000816s | 0.000809s | byte equality observed |
| mp_sliding_fold_q.test | 10 | 0.000813s | 0.000804s | 0.000802s | byte equality observed |
| mp_sort.test | 10 | 0.000794s | 0.000788s | 0.000797s | byte equality observed |
| mp_sort_q.test | 10 | 0.000789s | 0.000823s | 0.000803s | byte equality observed |
| mp_split.test | 10 | 0.000788s | 0.000780s | 0.000802s | byte equality observed |
| mp_starts_with.test | 10 | 0.000765s | 0.000794s | 0.000783s | byte equality observed |
| mp_starts_with_sf.test | 10 | 0.000790s | 0.000800s | 0.000791s | byte equality observed |
| mp_take.test | 10 | 0.000805s | 0.000785s | 0.000791s | byte equality observed |
| mp_take_2.test | 10 | 0.000363s | 0.000369s | 0.000803s | byte equality observed |
| mp_third.test | 10 | 0.000778s | 0.000796s | 0.000781s | byte equality observed |
| mp_third_2.test | 10 | 0.000357s | 0.000354s | 0.000743s | byte equality observed |
| mp_transform.test | 10 | 0.000793s | 0.000803s | 0.000785s | byte equality observed |
| mp_transform_2.test | 10 | 0.000762s | 0.000785s | 0.000770s | byte equality observed |
| mp_transform_front.test | 10 | 0.000786s | 0.000782s | 0.000774s | byte equality observed |
| mp_transform_front_2.test | 10 | 0.000365s | 0.000365s | 0.000793s | byte equality observed |
| mp_transform_if.test | 10 | 0.000797s | 0.000797s | 0.000782s | byte equality observed |
| mp_transform_if_q.test | 10 | 0.000803s | 0.000799s | 0.000776s | byte equality observed |
| mp_transform_q.test | 10 | 0.000820s | 0.000774s | 0.000781s | byte equality observed |
| mp_transform_q_2.test | 10 | 0.000782s | 0.000804s | 0.000794s | byte equality observed |
| mp_transform_second.test | 10 | 0.000776s | 0.000805s | 0.000775s | byte equality observed |
| mp_transform_second_2.test | 10 | 0.000359s | 0.000366s | 0.000771s | byte equality observed |
| mp_transform_sf.test | 10 | 0.000771s | 0.000793s | 0.000786s | byte equality observed |
| mp_transform_third.test | 10 | 0.000799s | 0.000790s | 0.000758s | byte equality observed |
| mp_transform_third_2.test | 10 | 0.000362s | 0.000366s | 0.000786s | byte equality observed |
| mp_unique.test | 10 | 0.000782s | 0.000771s | 0.000741s | byte equality observed |
| mp_unique_if.test | 10 | 0.000796s | 0.000783s | 0.000805s | byte equality observed |
| mp_unique_if_q.test | 10 | 0.000812s | 0.000799s | 0.000810s | byte equality observed |
| mp_valid.test | 10 | 0.000801s | 0.000799s | 0.000797s | byte equality observed |
| mp_valid_and_true.test | 10 | 0.000781s | 0.000787s | 0.000788s | byte equality observed |
| mp_value.test | 10 | 0.000363s | 0.000365s | 0.000742s | byte equality observed |
| mp_with_index.test | 10 | 0.001091s | 0.001037s | 0.001008s | byte equality observed |
| mp_with_index_cx.test | 10 | 0.000365s | 0.000363s | 0.000757s | byte equality observed |
| mpl.test | 10 | 0.000782s | 0.000803s | 0.000773s | byte equality observed |
| mpl_list.test | 10 | 0.000790s | 0.000832s | 0.000779s | byte equality observed |
| mpl_tuple.test | 10 | 0.000774s | 0.000795s | 0.000817s | byte equality observed |
| mpl_version.test | 10 | 0.000800s | 0.000815s | 0.000817s | byte equality observed |
| set_version.test | 10 | 0.000788s | 0.000804s | 0.000835s | byte equality observed |
| tuple_apply.test | 10 | 0.000814s | 0.000778s | 0.000820s | byte equality observed |
| tuple_for_each.test | 10 | 0.000808s | 0.000793s | 0.000765s | byte equality observed |
| tuple_transform.test | 10 | 0.000781s | 0.000772s | 0.000774s | byte equality observed |
| tuple_transform_2.test | 10 | 0.000776s | 0.000768s | 0.000806s | byte equality observed |
| tuple_version.test | 10 | 0.000777s | 0.000799s | 0.000767s | byte equality observed |
| utility_version.test | 10 | 0.000763s | 0.000802s | 0.000802s | byte equality observed |
| version.test | 10 | 0.000782s | 0.000788s | 0.000806s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
