# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.279757 | 0.633538 | 0.784527 | 0.000938 | 0.001148 | 0.001009 |
| any.test | RUN | 0.270996 | 0.596654 | 0.744322 | 0.001270 | 0.001210 | 0.001047 |
| clear.test | RUN | 0.201130 | 0.562124 | 0.616485 | 0.001475 | 0.001439 | 0.000985 |
| copy.test | RUN | 0.170698 | 0.411453 | 0.494189 | 0.001374 | 0.001326 | 0.001128 |
| count.test | RUN | 0.189673 | 0.455850 | 0.553030 | 0.001243 | 0.001217 | 0.001134 |
| count_if.test | RUN | 0.176052 | 0.422335 | 0.510026 | 0.001068 | 0.001358 | 0.001152 |
| erase.test | RUN | 0.254282 | 0.769745 | 0.823744 | 0.001244 | 0.001285 | 0.001057 |
| erase_key.test | RUN | 0.247454 | 0.756030 | 0.792334 | 0.001311 | 0.001237 | 0.001287 |
| filter.test | RUN | 0.226552 | 0.634179 | 0.728061 | 0.001106 | 0.001321 | 0.001085 |
| filter_if.test | RUN | 0.253328 | 0.741098 | 0.845907 | 0.001154 | 0.001150 | 0.001111 |
| find.test | RUN | 0.209948 | 0.504953 | 0.635674 | 0.001116 | 0.001183 | 0.001092 |
| find_if.test | RUN | 0.198526 | 0.472168 | 0.587019 | 0.001224 | 0.001234 | 0.001158 |
| fold.test | RUN | 0.222692 | 0.590578 | 0.716024 | 0.001273 | 0.001222 | 0.000980 |
| for_each.test | RUN | 0.200276 | 0.533219 | 0.624489 | 0.001316 | 0.001345 | 0.001102 |
| insert.test | RUN | 0.296902 | 0.936399 | 1.018209 | 0.001181 | 0.001220 | 0.001147 |
| insert_range.test | RUN | 0.296710 | 0.941637 | 1.012225 | 0.001284 | 0.001256 | 0.001049 |
| iter_fold.test | RUN | 0.344216 | 0.887508 | 1.178899 | 0.001203 | 0.001373 | 0.001251 |
| move.test | RUN | 0.174928 | 0.425800 | 0.507287 | 0.001399 | 0.001383 | 0.001114 |
| none.test | RUN | 0.274081 | 0.610980 | 0.774975 | 0.001215 | 0.001313 | 0.001123 |
| pop_back.test | RUN | 0.271976 | 0.829674 | 0.911787 | 0.001125 | 0.001381 | 0.001115 |
| pop_front.test | RUN | 0.232824 | 0.670974 | 0.742985 | 0.001272 | 0.001400 | 0.001149 |
| push_back.test | RUN | 0.291808 | 0.946332 | 1.000698 | 0.001255 | 0.001308 | 0.001116 |
| push_front.test | RUN | 0.255237 | 0.788877 | 0.837400 | 0.001130 | 0.001382 | 0.001100 |
| remove.test | RUN | 0.284731 | 0.894483 | 1.007507 | 0.001198 | 0.001402 | 0.001105 |
| remove_if.test | RUN | 0.262585 | 0.757924 | 0.844091 | 0.001353 | 0.001244 | 0.001296 |
| replace.test | RUN | 0.248632 | 0.727564 | 0.796979 | 0.001264 | 0.001330 | 0.001129 |
| replace_if.test | RUN | 0.240366 | 0.717388 | 0.771887 | 0.001378 | 0.001374 | 0.001178 |
| reverse_fold.test | RUN | 0.381112 | 0.982495 | 1.325262 | 0.001246 | 0.001333 | 0.001247 |
| reverse_iter_fold.test | RUN | 0.385331 | 1.012360 | 1.383844 | 0.001377 | 0.001357 | 0.001169 |
| reverse.test | RUN | 0.248445 | 0.744516 | 0.795587 | 0.001365 | 0.001288 | 0.001053 |
| segmented_for_each.test | RUN | 0.425362 | 1.394726 | 1.620613 | 0.001339 | 0.001149 | 0.001385 |
| segmented_find.test | RUN | 0.263995 | 0.745293 | 0.909759 | 0.001256 | 0.001232 | 0.001118 |
| segmented_find_if.test | RUN | 0.262263 | 0.736226 | 0.897157 | 0.001230 | 0.001412 | 0.001093 |
| segmented_fold.test | RUN | 0.324611 | 0.972862 | 1.155787 | 0.001288 | 0.001387 | 0.001100 |
| transform.test | RUN | 0.262167 | 0.784772 | 0.858363 | 0.001141 | 0.001286 | 0.001159 |
| join.test | RUN | 0.193082 | 0.472966 | 0.580328 | 0.001276 | 0.001270 | 0.001121 |
| zip.test | RUN | 0.330961 | 0.876925 | 1.095618 | 0.001280 | 0.001257 | 0.001049 |
| zip2.test | RUN | 0.315649 | 0.852207 | 1.067738 | 0.001304 | 0.001395 | 0.001044 |
| zip_ignore.test | RUN | 0.242028 | 0.581961 | 0.720773 | 0.001217 | 0.001183 | 0.001127 |
| flatten.test | RUN | 0.230919 | 0.661849 | 0.746050 | 0.001211 | 0.001359 | 0.001081 |
| ticket-5490.test | COMPILE | 0.120087 | 0.278846 | 0.319678 | — | — | — |
| as_deque.test | RUN | 0.227897 | 0.611853 | 0.771363 | 0.001122 | 0.001361 | 0.001144 |
| as_list.test | RUN | 0.256995 | 0.768111 | 0.829671 | 0.001456 | 0.001202 | 0.001390 |
| as_map.test | RUN | 0.255122 | 0.752468 | 0.847545 | 0.001271 | 0.001158 | 0.001146 |
| as_map_assoc.test | RUN | 0.251592 | 0.695663 | 0.796640 | 0.001315 | 0.001270 | 0.001108 |
| as_set.test | RUN | 0.291062 | 0.880055 | 0.987617 | 0.001236 | 0.001143 | 0.001140 |
| as_vector.test | RUN | 0.264070 | 0.785026 | 0.851107 | 0.000969 | 0.001413 | 0.001099 |
| boost_tuple.test | RUN | 0.259416 | 0.765365 | 0.846087 | 0.001184 | 0.001245 | 0.001018 |
| boost_tuple_iterator.test | RUN | 0.173270 | 0.449501 | 0.506691 | 0.001266 | 0.001177 | 0.001054 |
| cons.test | RUN | 0.326371 | 0.878018 | 0.989717 | 0.001103 | 0.001280 | 0.001035 |
| convert_boost_tuple.test | RUN | 0.205722 | 0.669072 | 0.664693 | 0.001352 | 0.001198 | 0.001189 |
| convert_deque.test | RUN | 0.207900 | 0.644636 | 0.665521 | 0.001190 | 0.001267 | 0.001179 |
| convert_list.test | RUN | 0.206941 | 0.656491 | 0.662852 | 0.001165 | 0.001103 | 0.001010 |
| convert_std_pair.test | RUN | 0.219181 | 0.683848 | 0.684880 | 0.001260 | 0.001344 | 0.001071 |
| convert_std_tuple.test | RUN | 0.207135 | 0.664486 | 0.660380 | 0.001400 | 0.001210 | 0.001042 |
| convert_vector.test | RUN | 0.205872 | 0.664052 | 0.666528 | 0.001134 | 0.001160 | 0.000988 |
| filter_view.test | RUN | 0.248465 | 0.708645 | 0.793945 | 0.001209 | 0.001281 | 0.001106 |
| hash.test | RUN | 0.248667 | 0.633524 | 0.749109 | 0.001368 | 0.001318 | 0.001254 |
| io.test | RUN | 0.262765 | 0.908238 | 0.918330 | 0.001290 | 0.001519 | 0.001240 |
| iterator_range.test | RUN | 0.236009 | 0.672770 | 0.767067 | 0.001164 | 0.001371 | 0.001114 |
| joint_view.test | RUN | 0.319456 | 1.135616 | 1.140942 | 0.001351 | 0.001341 | 0.001223 |
| list_comparison.test | RUN | 0.180749 | 0.455499 | 0.565638 | 0.001327 | 0.001331 | 0.001075 |
| list_construction.test | RUN | 0.180043 | 0.450993 | 0.521828 | 0.001221 | 0.001120 | 0.001125 |
| list_copy.test | RUN | 0.270525 | 0.823725 | 0.928899 | 0.001304 | 0.001201 | 0.001219 |
| list_iterator.test | RUN | 0.174604 | 0.456829 | 0.511335 | 0.001169 | 0.001396 | 0.001093 |
| list_hash.test | RUN | 0.250815 | 0.930293 | 0.755234 | 0.001241 | 0.001323 | 0.001223 |
| list_make.test | RUN | 0.199764 | 0.493134 | 0.572613 | 0.001271 | 0.001119 | 0.001082 |
| list_misc.test | RUN | 0.246247 | 0.585339 | 0.705931 | 0.001260 | 0.001355 | 0.001280 |
| list_mutate.test | RUN | 0.169486 | 0.395190 | 0.467521 | 0.001103 | 0.001246 | 0.001127 |
| list_nest.test | RUN | 0.336034 | 1.119988 | 1.304736 | 0.001102 | 0.001340 | 0.000973 |
| list_tie.test | RUN | 0.175828 | 0.442872 | 0.529548 | 0.001310 | 0.001324 | 0.001118 |
| list_value_at.test | RUN | 0.170811 | 0.411592 | 0.483866 | 0.001198 | 0.001240 | 0.001237 |
| deque_comparison.test | RUN | 0.178540 | 0.469930 | 0.572429 | 0.001095 | 0.001230 | 0.001223 |
| deque_construction.test | RUN | 0.179749 | 0.435206 | 0.543071 | 0.001403 | 0.001249 | 0.001121 |
| deque_copy.test | RUN | 0.258413 | 0.773802 | 0.867136 | 0.001200 | 0.001266 | 0.001142 |
| deque_iterator.test | RUN | 0.183055 | 0.473657 | 0.523348 | 0.001205 | 0.001313 | 0.001169 |
| deque_hash.test | RUN | 0.242714 | 0.897519 | 0.755903 | 0.001120 | 0.001267 | 0.001159 |
| deque_is_constructible.test | COMPILE | 0.096269 | 0.197398 | 0.252820 | — | — | — |
| deque_make.test | RUN | 0.181821 | 0.471913 | 0.549363 | 0.001303 | 0.001177 | 0.001152 |
| deque_misc.test | RUN | 0.234163 | 0.589243 | 0.683707 | 0.001105 | 0.001149 | 0.001055 |
| deque_move.test | RUN | 0.180614 | 0.492331 | 0.541064 | 0.001314 | 0.001204 | 0.001144 |
| deque_mutate.test | RUN | 0.164651 | 0.390025 | 0.463565 | 0.001250 | 0.001242 | 0.001105 |
| deque_nest.test | RUN | 0.503109 | 1.836176 | 2.076044 | 0.001254 | 0.001271 | 0.001110 |
| deque_tie.test | RUN | 0.166187 | 0.410500 | 0.490278 | 0.001169 | 0.001211 | 0.001078 |
| deque_value_at.test | RUN | 0.167581 | 0.403358 | 0.499212 | 0.001143 | 0.001183 | 0.001114 |
| front_extended_deque.test | RUN | 0.242285 | 0.596760 | 0.715568 | 0.001061 | 0.001469 | 0.001188 |
| back_extended_deque.test | RUN | 0.234645 | 0.607285 | 0.740825 | 0.001104 | 0.001357 | 0.001227 |
| make_list.test | RUN | 0.193319 | 0.497962 | 0.565183 | 0.001212 | 0.001358 | 0.001140 |
| make_vector.test | RUN | 0.183374 | 0.481324 | 0.557311 | 0.001308 | 0.001273 | 0.001109 |
| map.test | RUN | 0.250350 | 0.752212 | 0.817682 | 0.001273 | 0.001380 | 0.001030 |
| map_comparison.test | RUN | 0.183013 | 0.478695 | 0.559633 | 0.001206 | 0.001265 | 0.001137 |
| map_construction.test | RUN | 0.178220 | 0.462301 | 0.548155 | 0.001077 | 0.001230 | 0.000975 |
| map_copy.test | RUN | 0.213174 | 0.572952 | 0.664283 | 0.001147 | 0.001300 | 0.001023 |
| map_misc.test | RUN | 0.234292 | 0.587287 | 0.677779 | 0.001069 | 0.001251 | 0.001101 |
| map_move.test | RUN | 0.188723 | 0.492444 | 0.550525 | 0.001129 | 0.001218 | 0.001033 |
| map_mutate.test | RUN | 0.167289 | 0.397792 | 0.473440 | 0.001254 | 0.001278 | 0.001175 |
| map_tie.test | RUN | 0.172674 | 0.390726 | 0.481939 | 0.001155 | 0.001251 | 0.001004 |
| nil.test | RUN | 0.117007 | 0.273753 | 0.333814 | 0.001194 | 0.001237 | 0.001060 |
| nview.test | RUN | 0.230721 | 0.572727 | 0.678693 | 0.001270 | 0.001270 | 0.001079 |
| reverse_view.test | RUN | 0.299616 | 0.972780 | 1.032744 | 0.001250 | 0.001137 | 0.001116 |
| segmented_iterator_range.test | RUN | 0.353637 | 1.147596 | 1.271201 | 0.001334 | 0.001187 | 0.000982 |
| set.test | RUN | 0.224951 | 0.650133 | 0.732525 | 0.001253 | 0.001290 | 0.001076 |
| single_view.test | RUN | 0.205003 | 0.597446 | 0.660958 | 0.001212 | 0.001179 | 0.001128 |
| std_pair.test | RUN | 0.260629 | 0.763903 | 0.831990 | 0.001221 | 0.001227 | 0.001260 |
| boost_array.test | RUN | 0.223289 | 0.530582 | 0.636198 | 0.001195 | 0.001318 | 0.001204 |
| array.test | RUN | 0.214399 | 0.518096 | 0.614819 | 0.001312 | 0.001132 | 0.000964 |
| std_array.test | RUN | 0.216443 | 0.520079 | 0.615764 | 0.001176 | 0.001269 | 0.000975 |
| tuple_comparison.test | RUN | 0.197695 | 0.491101 | 0.597355 | 0.001326 | 0.001248 | 0.001262 |
| tuple_construction.test | RUN | 0.203615 | 0.496985 | 0.600414 | 0.001167 | 0.001155 | 0.001154 |
| tuple_conversion.test | RUN | 0.442050 | 1.542581 | 1.896710 | 0.001264 | 0.001474 | 0.001078 |
| tuple_copy.test | RUN | 0.290033 | 0.889190 | 1.002201 | 0.001158 | 0.001234 | 0.001070 |
| tuple_element.test | RUN | 0.180162 | 0.428589 | 0.549582 | 0.001288 | 0.001366 | 0.001093 |
| tuple_make.test | RUN | 0.199957 | 0.509718 | 0.596285 | 0.001113 | 0.001196 | 0.001032 |
| tuple_misc.test | RUN | 0.248219 | 0.617807 | 0.728695 | 0.001262 | 0.001168 | 0.000996 |
| tuple_mutate.test | RUN | 0.174188 | 0.415843 | 0.553315 | 0.001418 | 0.001153 | 0.001249 |
| tuple_nest.test | RUN | 0.754800 | 3.204637 | 3.593798 | 0.001269 | 0.001281 | 0.001015 |
| tuple_hash.test | RUN | 0.256523 | 0.907561 | 0.756708 | 0.001312 | 0.001268 | 0.001070 |
| tuple_tie.test | RUN | 0.185913 | 0.463187 | 0.542165 | 0.001456 | 0.001294 | 0.001095 |
| tuple_traits__maybe_variadic.test | RUN | 0.200911 | 0.550625 | 0.596172 | 0.001119 | 0.001320 | 0.001057 |
| tuple_traits__no_variadic.test | RUN | 0.222958 | 0.578319 | 0.625593 | 0.001219 | 0.001279 | 0.001229 |
| transform_view.test | RUN | 0.297951 | 0.955763 | 1.028802 | 0.001440 | 0.001397 | 0.001135 |
| identity_view.test | RUN | 0.286062 | 0.890989 | 0.990103 | 0.001213 | 0.001093 | 0.001044 |
| vector_comparison.test | RUN | 0.181577 | 0.480720 | 0.553772 | 0.001127 | 0.001330 | 0.001030 |
| vector_construction.test | RUN | 0.180478 | 0.448057 | 0.580006 | 0.000932 | 0.001188 | 0.001087 |
| vector_conversion.test | RUN | 0.532161 | 2.043745 | 2.412007 | 0.001381 | 0.001141 | 0.001133 |
| vector_copy.test | RUN | 0.276898 | 0.881636 | 0.989943 | 0.001106 | 0.001289 | 0.001084 |
| vector_iterator.test | RUN | 0.178363 | 0.449327 | 0.510714 | 0.001123 | 0.001195 | 0.001069 |
| vector_make.test | RUN | 0.189763 | 0.479096 | 0.548321 | 0.001150 | 0.001381 | 0.001119 |
| vector_misc.test | RUN | 0.240092 | 0.608732 | 0.680347 | 0.001146 | 0.001284 | 0.001134 |
| vector_move.test | RUN | 0.188774 | 0.480082 | 0.570239 | 0.001198 | 0.001329 | 0.001124 |
| vector_mutate.test | RUN | 0.166714 | 0.391078 | 0.467278 | 0.001385 | 0.001327 | 0.001082 |
| vector_n.test | RUN | 0.201613 | 0.498805 | 0.630350 | 0.001365 | 0.001410 | 0.001079 |
| vector_nest.test | RUN | 0.766887 | 3.359468 | 3.612169 | 0.001200 | 0.001213 | 0.001011 |
| vector_hash.test | RUN | 0.236137 | 0.891254 | 0.723201 | 0.001112 | 0.001302 | 0.001143 |
| vector_tie.test | RUN | 0.173910 | 0.427199 | 0.515432 | 0.001330 | 0.001106 | 0.001037 |
| vector_traits__maybe_variadic.test | RUN | 0.190148 | 0.528946 | 0.555438 | 0.001364 | 0.001186 | 0.001070 |
| vector_traits__no_variadic.test | RUN | 0.201894 | 0.538130 | 0.560465 | 0.001093 | 0.001166 | 0.001095 |
| vector_value_at.test | RUN | 0.167940 | 0.409110 | 0.483760 | 0.001150 | 0.001243 | 0.001161 |
| zip_view.test | RUN | 0.346335 | 0.969962 | 1.297730 | 0.001259 | 0.001300 | 0.001009 |
| zip_view2.test | RUN | 0.283101 | 0.757779 | 0.932020 | 0.001269 | 0.001267 | 0.001018 |
| zip_view_ignore.test | RUN | 0.269539 | 0.697454 | 0.844371 | 0.001191 | 0.001100 | 0.000834 |
| repetitive_view.test | RUN | 0.450321 | 1.278680 | 1.614423 | 0.001300 | 0.001186 | 0.001121 |
| deduce_sequence.test | RUN | 0.214124 | 0.532362 | 0.640691 | 0.001235 | 0.001309 | 0.001153 |
| adapt_adt_named.test | RUN | 0.262253 | 0.774929 | 0.862035 | 0.001222 | 0.001178 | 0.001200 |
| adapt_adt_named_empty.test | RUN | 0.223148 | 0.625935 | 0.692179 | 0.001156 | 0.001160 | 0.001184 |
| adapt_adt.test | RUN | 0.292073 | 1.010372 | 0.994567 | 0.001278 | 0.001231 | 0.001195 |
| adapt_adt_empty.test | RUN | 0.223747 | 0.628660 | 0.689507 | 0.001397 | 0.001202 | 0.001077 |
| adapt_assoc_adt_named.test | RUN | 0.289331 | 0.793132 | 0.895879 | 0.001171 | 0.001236 | 0.001130 |
| adapt_assoc_adt_named_empty.test | RUN | 0.222322 | 0.631093 | 0.684844 | 0.001346 | 0.001285 | 0.001192 |
| adapt_assoc_adt.test | RUN | 0.293748 | 0.830156 | 0.940049 | 0.001307 | 0.001328 | 0.001007 |
| adapt_assoc_adt_empty.test | RUN | 0.222824 | 0.619613 | 0.676233 | 0.001244 | 0.001195 | 0.001042 |
| adapt_assoc_struct_named.test | RUN | 0.282124 | 0.788727 | 0.877418 | 0.001173 | 0.001236 | 0.001105 |
| adapt_assoc_struct_named_empty.test | RUN | 0.220352 | 0.614268 | 0.674437 | 0.001210 | 0.001185 | 0.000942 |
| adapt_assoc_struct.test | RUN | 0.255433 | 0.739683 | 0.819861 | 0.000984 | 0.001100 | 0.001028 |
| adapt_assoc_struct_empty.test | RUN | 0.220976 | 0.619331 | 0.678053 | 0.001246 | 0.001290 | 0.000998 |
| adapt_assoc_tpl_adt.test | RUN | 0.300036 | 0.856403 | 0.953231 | 0.001187 | 0.001301 | 0.001180 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.223372 | 0.623935 | 0.681060 | 0.001235 | 0.001472 | 0.001252 |
| adapt_assoc_tpl_struct.test | RUN | 0.249292 | 0.731477 | 0.785863 | 0.001051 | 0.001259 | 0.001005 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.220099 | 0.625664 | 0.683115 | 0.001272 | 0.001299 | 0.001046 |
| adapt_struct_named.test | RUN | 0.253950 | 0.753816 | 0.807964 | 0.001186 | 0.001124 | 0.001136 |
| adapt_struct_named_empty.test | RUN | 0.222398 | 0.623255 | 0.683912 | 0.001144 | 0.001206 | 0.001224 |
| adapt_struct.test | RUN | 0.278872 | 0.862116 | 0.913104 | 0.001164 | 0.001180 | 0.001055 |
| adapt_struct_empty.test | RUN | 0.221044 | 0.623332 | 0.677464 | 0.001244 | 0.001213 | 0.001052 |
| adapt_tpl_adt.test | RUN | 0.285329 | 0.990176 | 0.951230 | 0.001194 | 0.001390 | 0.001067 |
| adapt_tpl_adt_empty.test | RUN | 0.225407 | 0.621617 | 0.684857 | 0.001103 | 0.001315 | 0.001138 |
| adapt_tpl_struct.test | RUN | 0.235394 | 0.687693 | 0.742231 | 0.001298 | 0.001358 | 0.001030 |
| adapt_tpl_struct_empty.test | RUN | 0.219476 | 0.635683 | 0.683883 | 0.001052 | 0.001232 | 0.001008 |
| adt_attribute_proxy.test | RUN | 0.247145 | 0.602003 | 0.719633 | 0.001172 | 0.001337 | 0.001217 |
| define_struct.test | RUN | 0.309838 | 0.849271 | 0.943275 | 0.001173 | 0.001421 | 0.001006 |
| define_struct_empty.test | RUN | 0.266228 | 0.699231 | 0.777109 | 0.001205 | 0.001399 | 0.001074 |
| define_struct_move.test | RUN | 0.170811 | 0.392386 | 0.460248 | 0.001321 | 0.001374 | 0.001037 |
| define_struct_inline.test | RUN | 0.324637 | 1.029724 | 1.088683 | 0.001338 | 0.001347 | 0.001093 |
| define_struct_inline_empty.test | RUN | 0.269883 | 0.695564 | 0.774357 | 0.001238 | 0.001415 | 0.001163 |
| define_struct_inline_move.test | RUN | 0.175429 | 0.394617 | 0.467625 | 0.001200 | 0.001271 | 0.001073 |
| define_assoc_struct.test | RUN | 0.296687 | 0.813167 | 0.910291 | 0.001199 | 0.001332 | 0.001108 |
| define_assoc_struct_empty.test | RUN | 0.269664 | 0.702667 | 0.786413 | 0.001156 | 0.001272 | 0.001035 |
| define_assoc_struct_move.test | RUN | 0.170251 | 0.390948 | 0.457798 | 0.001225 | 0.001278 | 0.001160 |
| define_tpl_struct.test | RUN | 0.300984 | 0.813976 | 0.910587 | 0.001381 | 0.001249 | 0.001074 |
| define_tpl_struct_empty.test | RUN | 0.273088 | 0.703248 | 0.787503 | 0.001189 | 0.001390 | 0.001007 |
| define_tpl_struct_move.test | RUN | 0.171447 | 0.397516 | 0.469072 | 0.001280 | 0.001122 | 0.000957 |
| define_tpl_struct_inline.test | RUN | 0.314499 | 0.927657 | 1.007718 | 0.001253 | 0.001244 | 0.001053 |
| define_tpl_struct_inline_empty.test | RUN | 0.265671 | 0.699939 | 0.802165 | 0.001379 | 0.001291 | 0.001059 |
| define_tpl_struct_inline_move.test | RUN | 0.170912 | 0.386657 | 0.470679 | 0.001260 | 0.001278 | 0.001033 |
| define_assoc_tpl_struct.test | RUN | 0.296353 | 0.818226 | 0.910460 | 0.001224 | 0.001411 | 0.001022 |
| define_assoc_tpl_struct_empty.test | RUN | 0.268111 | 0.691693 | 0.802055 | 0.001278 | 0.001119 | 0.001122 |
| define_assoc_tpl_struct_move.test | RUN | 0.175192 | 0.394430 | 0.468677 | 0.001229 | 0.001101 | 0.001016 |
| std_tuple.test | RUN | 0.178967 | 0.444109 | 0.519603 | 0.001159 | 0.001222 | 0.001025 |
| std_tuple_iterator.test | RUN | 0.178272 | 0.462384 | 0.522975 | 0.001197 | 0.001160 | 0.001038 |
| ref_vector.test | RUN | 0.201685 | 0.472625 | 0.565368 | 0.001205 | 0.001372 | 0.001068 |
| flatten_view.test | RUN | 0.218645 | 0.593778 | 0.677331 | 0.001304 | 0.001246 | 0.001166 |
| github-159.test | COMPILE | 0.097684 | 0.213499 | 0.243018 | — | — | — |
| github-176.test | RUN | 0.202002 | 0.527708 | 0.574032 | 0.001274 | 0.001313 | 0.001049 |
| size.test | COMPILE | 0.164864 | 0.365075 | 0.437605 | — | — | — |
| fused.test | RUN | 0.235710 | 0.550089 | 0.660806 | 0.001209 | 0.001278 | 0.001132 |
| fused_function_object.test | RUN | 0.172805 | 0.415586 | 0.499545 | 0.001085 | 0.001207 | 0.001073 |
| fused_procedure.test | RUN | 0.223874 | 0.526345 | 0.623995 | 0.001096 | 0.001185 | 0.000990 |
| unfused.test | RUN | 0.184289 | 0.432685 | 0.515408 | 0.001141 | 0.001301 | 0.000999 |
| unfused_typed.test | RUN | 0.181927 | 0.466493 | 0.538194 | 0.001397 | 0.001313 | 0.001078 |
| make_fused.test | RUN | 0.234479 | 0.543118 | 0.659266 | 0.001141 | 0.001177 | 0.001065 |
| make_fused_function_object.test | RUN | 0.173968 | 0.425579 | 0.497644 | 0.001191 | 0.001209 | 0.001058 |
| make_fused_procedure.test | RUN | 0.230790 | 0.530113 | 0.628863 | 0.001208 | 0.001136 | 0.001008 |
| make_unfused.test | RUN | 0.177818 | 0.422804 | 0.508339 | 0.001346 | 0.001160 | 0.001011 |
| invoke.test | RUN | 0.472753 | 1.531099 | 1.744803 | 0.001340 | 0.001200 | 0.001017 |
| invoke_function_object.test | RUN | 0.223464 | 0.558398 | 0.645215 | 0.001250 | 0.001277 | 0.001073 |
| invoke_procedure.test | RUN | 0.369490 | 1.152624 | 1.313986 | 0.001212 | 0.001239 | 0.001037 |
| swap.test | RUN | 0.274583 | 0.699293 | 0.818288 | 0.001254 | 0.001315 | 0.001048 |
| is_sequence.test | COMPILE | 0.046295 | 0.098293 | 0.102110 | — | — | — |
| is_view.test | COMPILE | 0.045435 | 0.095643 | 0.103542 | — | — | — |
| pair_deque.test | COMPILE | 0.096959 | 0.222922 | 0.242976 | — | — | — |
| pair_list.test | COMPILE | 0.097633 | 0.212733 | 0.237422 | — | — | — |
| pair_map.test | COMPILE | 0.100195 | 0.222814 | 0.261561 | — | — | — |
| pair_set.test | COMPILE | 0.100156 | 0.225962 | 0.255124 | — | — | — |
| pair_vector.test | COMPILE | 0.095713 | 0.223367 | 0.248648 | — | — | — |
| pair_nest.test | COMPILE | 0.039645 | 0.088644 | 0.095100 | — | — | — |
| index_sequence.test | COMPILE | 0.033228 | 0.061312 | 0.072343 | — | — | — |
| and.test | COMPILE | 0.025157 | 0.046236 | 0.051416 | — | — | — |
| tag_of.test | COMPILE | 0.043667 | 0.092464 | 0.096302 | — | — | — |
| unused.test | COMPILE | 0.023140 | 0.060084 | 0.057567 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.036046 | 0.071097 | 0.095249 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.037421 | 0.082050 | 0.068519 | — | — | — |
| quick.test | RUN | 0.127714 | 0.313669 | 0.315824 | 0.000349 | 0.000792 | 0.000801 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.003×, 1.001× | 1.006× |
| clang | 1.000× | 1.007×, 0.994× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000791s | 0.000822s | 0.000782s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000792s | 0.000801s | 0.000793s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000804s | 0.000806s | 0.000814s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000802s | 0.000803s | 0.000826s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000796s | 0.000808s | 0.000825s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000801s | 0.000848s | 0.000826s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000794s | 0.000820s | 0.000840s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000823s | 0.000793s | 0.000824s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000810s | 0.000815s | 0.000839s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000811s | 0.000794s | 0.000821s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000832s | 0.000820s | 0.000826s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000808s | 0.000803s | 0.000827s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000801s | 0.000800s | 0.000810s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000799s | 0.000798s | 0.000825s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000832s | 0.000821s | 0.000839s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000795s | 0.000825s | 0.000824s | byte equality observed |
| adapt_struct.test | 10 | 0.000821s | 0.000815s | 0.000815s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000836s | 0.000834s | 0.000780s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000810s | 0.000846s | 0.000806s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000830s | 0.000793s | 0.000777s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000810s | 0.000803s | 0.000809s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000817s | 0.000834s | 0.000784s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000818s | 0.000826s | 0.000780s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000798s | 0.000779s | 0.000796s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000779s | 0.000791s | 0.000812s | byte equality observed |
| all.test | 10 | 0.000779s | 0.000789s | 0.000796s | byte equality observed |
| any.test | 10 | 0.000793s | 0.000784s | 0.000771s | byte equality observed |
| array.test | 10 | 0.000776s | 0.000812s | 0.000765s | byte equality observed |
| as_deque.test | 10 | 0.000762s | 0.000798s | 0.000812s | byte equality observed |
| as_list.test | 10 | 0.000820s | 0.000824s | 0.000834s | byte equality observed |
| as_map.test | 10 | 0.000826s | 0.000799s | 0.000823s | byte equality observed |
| as_map_assoc.test | 10 | 0.000821s | 0.000782s | 0.000844s | byte equality observed |
| as_set.test | 10 | 0.000821s | 0.000819s | 0.000837s | byte equality observed |
| as_vector.test | 10 | 0.000817s | 0.000859s | 0.000800s | byte equality observed |
| back_extended_deque.test | 10 | 0.000784s | 0.000812s | 0.000819s | byte equality observed |
| boost_array.test | 10 | 0.000768s | 0.000782s | 0.000839s | byte equality observed |
| boost_tuple.test | 10 | 0.000821s | 0.000802s | 0.000807s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000799s | 0.000808s | 0.000802s | byte equality observed |
| clear.test | 10 | 0.000801s | 0.000795s | 0.000795s | byte equality observed |
| cons.test | 10 | 0.000809s | 0.000833s | 0.000803s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000792s | 0.000783s | 0.000817s | byte equality observed |
| convert_deque.test | 10 | 0.000789s | 0.000798s | 0.000811s | byte equality observed |
| convert_list.test | 10 | 0.000797s | 0.000788s | 0.000759s | byte equality observed |
| convert_std_pair.test | 10 | 0.000788s | 0.000799s | 0.000780s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000791s | 0.000780s | 0.000803s | byte equality observed |
| convert_vector.test | 10 | 0.000809s | 0.000786s | 0.000815s | byte equality observed |
| copy.test | 10 | 0.000770s | 0.000781s | 0.000795s | byte equality observed |
| count.test | 10 | 0.000796s | 0.000794s | 0.000796s | byte equality observed |
| count_if.test | 10 | 0.000781s | 0.000803s | 0.000803s | byte equality observed |
| deduce_sequence.test | 10 | 0.000804s | 0.000797s | 0.000801s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000805s | 0.000783s | 0.000789s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000789s | 0.000805s | 0.000771s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000800s | 0.000755s | 0.000809s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000828s | 0.000793s | 0.000821s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000795s | 0.000812s | 0.000820s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000765s | 0.000788s | 0.000812s | byte equality observed |
| define_struct.test | 10 | 0.000809s | 0.000819s | 0.000802s | byte equality observed |
| define_struct_empty.test | 10 | 0.000809s | 0.000822s | 0.000794s | byte equality observed |
| define_struct_inline.test | 10 | 0.000814s | 0.000792s | 0.000817s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000816s | 0.000814s | 0.000814s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000770s | 0.000841s | 0.000796s | byte equality observed |
| define_struct_move.test | 10 | 0.000801s | 0.000789s | 0.000802s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000804s | 0.000773s | 0.000808s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000810s | 0.000811s | 0.000764s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000801s | 0.000825s | 0.000799s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000816s | 0.000808s | 0.000833s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000778s | 0.000806s | 0.000798s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000805s | 0.000783s | 0.000776s | byte equality observed |
| deque_comparison.test | 10 | 0.000772s | 0.000786s | 0.000814s | byte equality observed |
| deque_construction.test | 10 | 0.000787s | 0.000801s | 0.000805s | byte equality observed |
| deque_copy.test | 10 | 0.000800s | 0.000810s | 0.000790s | byte equality observed |
| deque_hash.test | 10 | 0.000789s | 0.000782s | 0.000789s | byte equality observed |
| deque_iterator.test | 10 | 0.000810s | 0.000758s | 0.000780s | byte equality observed |
| deque_make.test | 10 | 0.000834s | 0.000798s | 0.000794s | byte equality observed |
| deque_misc.test | 10 | 0.000783s | 0.000798s | 0.000779s | byte equality observed |
| deque_move.test | 10 | 0.000802s | 0.000814s | 0.000799s | byte equality observed |
| deque_mutate.test | 10 | 0.000798s | 0.000803s | 0.000819s | byte equality observed |
| deque_nest.test | 10 | 0.000777s | 0.000772s | 0.000788s | byte equality observed |
| deque_tie.test | 10 | 0.000797s | 0.000774s | 0.000796s | byte equality observed |
| deque_value_at.test | 10 | 0.000798s | 0.000783s | 0.000784s | byte equality observed |
| erase.test | 10 | 0.000808s | 0.000803s | 0.000803s | byte equality observed |
| erase_key.test | 10 | 0.000807s | 0.000826s | 0.000814s | byte equality observed |
| filter.test | 10 | 0.000813s | 0.000763s | 0.000785s | byte equality observed |
| filter_if.test | 10 | 0.000806s | 0.000817s | 0.000799s | byte equality observed |
| filter_view.test | 10 | 0.000796s | 0.000823s | 0.000845s | byte equality observed |
| find.test | 10 | 0.000792s | 0.000811s | 0.000842s | byte equality observed |
| find_if.test | 10 | 0.000796s | 0.000831s | 0.000792s | byte equality observed |
| flatten.test | 10 | 0.000804s | 0.000826s | 0.000792s | byte equality observed |
| flatten_view.test | 10 | 0.000818s | 0.000817s | 0.000797s | byte equality observed |
| fold.test | 10 | 0.000799s | 0.000821s | 0.000794s | byte equality observed |
| for_each.test | 10 | 0.000795s | 0.000769s | 0.000820s | byte equality observed |
| front_extended_deque.test | 10 | 0.000777s | 0.000777s | 0.000820s | byte equality observed |
| fused.test | 10 | 0.000795s | 0.000757s | 0.000766s | byte equality observed |
| fused_function_object.test | 10 | 0.000781s | 0.000784s | 0.000784s | byte equality observed |
| fused_procedure.test | 10 | 0.000797s | 0.000757s | 0.000789s | byte equality observed |
| github-176.test | 10 | 0.000794s | 0.000783s | 0.000789s | byte equality observed |
| hash.test | 10 | 0.000804s | 0.000769s | 0.000816s | byte equality observed |
| identity_view.test | 10 | 0.000810s | 0.000798s | 0.000800s | byte equality observed |
| insert.test | 10 | 0.000831s | 0.000827s | 0.000834s | byte equality observed |
| insert_range.test | 10 | 0.000832s | 0.000826s | 0.000850s | byte equality observed |
| invoke.test | 10 | 0.000790s | 0.000786s | 0.000794s | byte equality observed |
| invoke_function_object.test | 10 | 0.000811s | 0.000809s | 0.000814s | byte equality observed |
| invoke_procedure.test | 10 | 0.000771s | 0.000784s | 0.000767s | byte equality observed |
| io.test | 10 | 0.000880s | 0.000863s | 0.000876s | byte equality observed |
| iter_fold.test | 10 | 0.000809s | 0.000770s | 0.000787s | byte equality observed |
| iterator_range.test | 10 | 0.000814s | 0.000789s | 0.000783s | byte equality observed |
| join.test | 10 | 0.000781s | 0.000780s | 0.000769s | byte equality observed |
| joint_view.test | 10 | 0.000814s | 0.000826s | 0.000801s | byte equality observed |
| list_comparison.test | 10 | 0.000806s | 0.000763s | 0.000761s | byte equality observed |
| list_construction.test | 10 | 0.000778s | 0.000780s | 0.000777s | byte equality observed |
| list_copy.test | 10 | 0.000796s | 0.000779s | 0.000799s | byte equality observed |
| list_hash.test | 10 | 0.000805s | 0.000810s | 0.000769s | byte equality observed |
| list_iterator.test | 10 | 0.000790s | 0.000804s | 0.000784s | byte equality observed |
| list_make.test | 10 | 0.000798s | 0.000787s | 0.000788s | byte equality observed |
| list_misc.test | 10 | 0.000810s | 0.000776s | 0.000782s | byte equality observed |
| list_mutate.test | 10 | 0.000795s | 0.000786s | 0.000778s | byte equality observed |
| list_nest.test | 10 | 0.000780s | 0.000771s | 0.000773s | byte equality observed |
| list_tie.test | 10 | 0.000791s | 0.000787s | 0.000785s | byte equality observed |
| list_value_at.test | 10 | 0.000771s | 0.000793s | 0.000786s | byte equality observed |
| make_fused.test | 10 | 0.000768s | 0.000798s | 0.000758s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000788s | 0.000795s | 0.000777s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000808s | 0.000786s | 0.000785s | byte equality observed |
| make_list.test | 10 | 0.000788s | 0.000788s | 0.000797s | byte equality observed |
| make_unfused.test | 10 | 0.000785s | 0.000757s | 0.000748s | byte equality observed |
| make_vector.test | 10 | 0.000802s | 0.000771s | 0.000781s | byte equality observed |
| map.test | 10 | 0.000794s | 0.000775s | 0.000810s | byte equality observed |
| map_comparison.test | 10 | 0.000804s | 0.000764s | 0.000797s | byte equality observed |
| map_construction.test | 10 | 0.000806s | 0.000769s | 0.000788s | byte equality observed |
| map_copy.test | 10 | 0.000798s | 0.000823s | 0.000795s | byte equality observed |
| map_misc.test | 10 | 0.000779s | 0.000780s | 0.000792s | byte equality observed |
| map_move.test | 10 | 0.000787s | 0.000802s | 0.000791s | byte equality observed |
| map_mutate.test | 10 | 0.000778s | 0.000793s | 0.000805s | byte equality observed |
| map_tie.test | 10 | 0.000754s | 0.000802s | 0.000779s | byte equality observed |
| move.test | 10 | 0.000769s | 0.000787s | 0.000765s | byte equality observed |
| nil.test | 10 | 0.000786s | 0.000791s | 0.000792s | byte equality observed |
| none.test | 10 | 0.000774s | 0.000793s | 0.000789s | byte equality observed |
| nview.test | 10 | 0.000797s | 0.000801s | 0.000816s | byte equality observed |
| pop_back.test | 10 | 0.000818s | 0.000809s | 0.000784s | byte equality observed |
| pop_front.test | 10 | 0.000814s | 0.000851s | 0.000835s | byte equality observed |
| push_back.test | 10 | 0.000801s | 0.000794s | 0.000830s | byte equality observed |
| push_front.test | 10 | 0.000825s | 0.000797s | 0.000774s | byte equality observed |
| quick.test | 10 | 0.000362s | 0.000741s | 0.000785s | byte equality observed |
| ref_vector.test | 10 | 0.000790s | 0.000785s | 0.000806s | byte equality observed |
| remove.test | 10 | 0.000805s | 0.000795s | 0.000839s | byte equality observed |
| remove_if.test | 10 | 0.000810s | 0.000810s | 0.000815s | byte equality observed |
| repetitive_view.test | 10 | 0.000786s | 0.000759s | 0.000784s | byte equality observed |
| replace.test | 10 | 0.000792s | 0.000813s | 0.000799s | byte equality observed |
| replace_if.test | 10 | 0.000824s | 0.000801s | 0.000829s | byte equality observed |
| reverse.test | 10 | 0.000820s | 0.000820s | 0.000825s | byte equality observed |
| reverse_fold.test | 10 | 0.000803s | 0.000800s | 0.000826s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000791s | 0.000772s | 0.000817s | byte equality observed |
| reverse_view.test | 10 | 0.000815s | 0.000791s | 0.000818s | byte equality observed |
| segmented_find.test | 10 | 0.000803s | 0.000768s | 0.000794s | byte equality observed |
| segmented_find_if.test | 10 | 0.000780s | 0.000795s | 0.000785s | byte equality observed |
| segmented_fold.test | 10 | 0.000819s | 0.000812s | 0.000841s | byte equality observed |
| segmented_for_each.test | 10 | 0.000807s | 0.000803s | 0.000852s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000822s | 0.000828s | 0.000830s | byte equality observed |
| set.test | 10 | 0.000801s | 0.000805s | 0.000809s | byte equality observed |
| single_view.test | 10 | 0.000802s | 0.000814s | 0.000809s | byte equality observed |
| std_array.test | 10 | 0.000784s | 0.000801s | 0.000758s | byte equality observed |
| std_pair.test | 10 | 0.000787s | 0.000832s | 0.000790s | byte equality observed |
| std_tuple.test | 10 | 0.000806s | 0.000795s | 0.000764s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000799s | 0.000808s | 0.000799s | byte equality observed |
| swap.test | 10 | 0.000784s | 0.000782s | 0.000824s | byte equality observed |
| transform.test | 10 | 0.000783s | 0.000778s | 0.000812s | byte equality observed |
| transform_view.test | 10 | 0.000815s | 0.000805s | 0.000822s | byte equality observed |
| tuple_comparison.test | 10 | 0.000797s | 0.000776s | 0.000797s | byte equality observed |
| tuple_construction.test | 10 | 0.000786s | 0.000766s | 0.000768s | byte equality observed |
| tuple_conversion.test | 10 | 0.000801s | 0.000799s | 0.000797s | byte equality observed |
| tuple_copy.test | 10 | 0.000807s | 0.000778s | 0.000788s | byte equality observed |
| tuple_element.test | 10 | 0.000782s | 0.000756s | 0.000816s | byte equality observed |
| tuple_hash.test | 10 | 0.000782s | 0.000780s | 0.000773s | byte equality observed |
| tuple_make.test | 10 | 0.000811s | 0.000771s | 0.000816s | byte equality observed |
| tuple_misc.test | 10 | 0.000791s | 0.000795s | 0.000815s | byte equality observed |
| tuple_mutate.test | 10 | 0.000780s | 0.000806s | 0.000784s | byte equality observed |
| tuple_nest.test | 10 | 0.000797s | 0.000839s | 0.000791s | byte equality observed |
| tuple_tie.test | 10 | 0.000808s | 0.000807s | 0.000773s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000794s | 0.000771s | 0.000801s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000779s | 0.000769s | 0.000808s | byte equality observed |
| unfused.test | 10 | 0.000764s | 0.000781s | 0.000778s | byte equality observed |
| unfused_typed.test | 10 | 0.000774s | 0.000764s | 0.000821s | byte equality observed |
| vector_comparison.test | 10 | 0.000789s | 0.000782s | 0.000820s | byte equality observed |
| vector_construction.test | 10 | 0.000792s | 0.000793s | 0.000809s | byte equality observed |
| vector_conversion.test | 10 | 0.000801s | 0.000790s | 0.000795s | byte equality observed |
| vector_copy.test | 10 | 0.000785s | 0.000803s | 0.000764s | byte equality observed |
| vector_hash.test | 10 | 0.000797s | 0.000790s | 0.000796s | byte equality observed |
| vector_iterator.test | 10 | 0.000797s | 0.000779s | 0.000782s | byte equality observed |
| vector_make.test | 10 | 0.000803s | 0.000807s | 0.000779s | byte equality observed |
| vector_misc.test | 10 | 0.000791s | 0.000795s | 0.000777s | byte equality observed |
| vector_move.test | 10 | 0.000788s | 0.000781s | 0.000808s | byte equality observed |
| vector_mutate.test | 10 | 0.000807s | 0.000759s | 0.000770s | byte equality observed |
| vector_n.test | 10 | 0.000787s | 0.000790s | 0.000789s | byte equality observed |
| vector_nest.test | 10 | 0.000796s | 0.000775s | 0.000789s | byte equality observed |
| vector_tie.test | 10 | 0.000791s | 0.000780s | 0.000784s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000784s | 0.000791s | 0.000780s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000802s | 0.000785s | 0.000795s | byte equality observed |
| vector_value_at.test | 10 | 0.000800s | 0.000791s | 0.000824s | byte equality observed |
| zip.test | 10 | 0.000803s | 0.000773s | 0.000827s | byte equality observed |
| zip2.test | 10 | 0.000811s | 0.000817s | 0.000783s | byte equality observed |
| zip_ignore.test | 10 | 0.000816s | 0.000800s | 0.000796s | byte equality observed |
| zip_view.test | 10 | 0.000806s | 0.000782s | 0.000782s | byte equality observed |
| zip_view2.test | 10 | 0.000819s | 0.000793s | 0.000798s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000774s | 0.000766s | 0.000768s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
