# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.281270 | 0.620119 | 0.788223 | 0.001075 | 0.001059 | 0.001036 |
| any.test | RUN | 0.276487 | 0.588221 | 0.757056 | 0.001180 | 0.001113 | 0.001310 |
| clear.test | RUN | 0.199940 | 0.552186 | 0.631216 | 0.000977 | 0.001329 | 0.001234 |
| copy.test | RUN | 0.167736 | 0.405348 | 0.501562 | 0.001282 | 0.001294 | 0.001135 |
| count.test | RUN | 0.184018 | 0.448362 | 0.573194 | 0.001299 | 0.001135 | 0.001180 |
| count_if.test | RUN | 0.175912 | 0.408262 | 0.515933 | 0.001029 | 0.001073 | 0.001117 |
| erase.test | RUN | 0.252832 | 0.743340 | 0.850950 | 0.001147 | 0.001204 | 0.001173 |
| erase_key.test | RUN | 0.246673 | 0.735391 | 0.798515 | 0.001178 | 0.001331 | 0.001286 |
| filter.test | RUN | 0.218973 | 0.624117 | 0.730601 | 0.001309 | 0.001145 | 0.001177 |
| filter_if.test | RUN | 0.247954 | 0.734707 | 0.849132 | 0.001107 | 0.001236 | 0.001230 |
| find.test | RUN | 0.216414 | 0.493832 | 0.636898 | 0.001306 | 0.001111 | 0.001088 |
| find_if.test | RUN | 0.201710 | 0.456163 | 0.589390 | 0.001273 | 0.001256 | 0.001240 |
| fold.test | RUN | 0.224016 | 0.564392 | 0.729420 | 0.001187 | 0.001216 | 0.001174 |
| for_each.test | RUN | 0.201311 | 0.519109 | 0.648138 | 0.001047 | 0.001278 | 0.001116 |
| insert.test | RUN | 0.292155 | 0.926143 | 1.031830 | 0.001155 | 0.001416 | 0.001142 |
| insert_range.test | RUN | 0.291620 | 0.918826 | 1.029102 | 0.001096 | 0.001188 | 0.001128 |
| iter_fold.test | RUN | 0.334383 | 0.867253 | 1.235401 | 0.001131 | 0.001176 | 0.001190 |
| move.test | RUN | 0.169832 | 0.409481 | 0.512209 | 0.001150 | 0.001099 | 0.001228 |
| none.test | RUN | 0.273867 | 0.599430 | 0.799179 | 0.001057 | 0.001350 | 0.001222 |
| pop_back.test | RUN | 0.269111 | 0.809037 | 0.918502 | 0.001099 | 0.001167 | 0.001232 |
| pop_front.test | RUN | 0.228008 | 0.657089 | 0.749425 | 0.001335 | 0.001136 | 0.001123 |
| push_back.test | RUN | 0.286137 | 0.925915 | 1.012438 | 0.001190 | 0.001211 | 0.001315 |
| push_front.test | RUN | 0.256606 | 0.768240 | 0.845274 | 0.001190 | 0.001238 | 0.001135 |
| remove.test | RUN | 0.279919 | 0.865974 | 1.020569 | 0.001177 | 0.001147 | 0.001127 |
| remove_if.test | RUN | 0.248985 | 0.734181 | 0.856054 | 0.001178 | 0.001208 | 0.001113 |
| replace.test | RUN | 0.251858 | 0.711852 | 0.810368 | 0.001148 | 0.001305 | 0.001090 |
| replace_if.test | RUN | 0.239101 | 0.700092 | 0.791524 | 0.001081 | 0.001320 | 0.001197 |
| reverse_fold.test | RUN | 0.367649 | 0.968734 | 1.336531 | 0.001114 | 0.001204 | 0.001300 |
| reverse_iter_fold.test | RUN | 0.372711 | 1.005404 | 1.422538 | 0.001395 | 0.001139 | 0.001227 |
| reverse.test | RUN | 0.241563 | 0.748273 | 0.810974 | 0.001145 | 0.001212 | 0.001109 |
| segmented_for_each.test | RUN | 0.410327 | 1.368549 | 1.648594 | 0.001227 | 0.001199 | 0.001199 |
| segmented_find.test | RUN | 0.256378 | 0.707322 | 0.908950 | 0.001106 | 0.001133 | 0.001189 |
| segmented_find_if.test | RUN | 0.251567 | 0.700238 | 0.911236 | 0.001144 | 0.001202 | 0.001071 |
| segmented_fold.test | RUN | 0.310567 | 0.957734 | 1.198348 | 0.001231 | 0.001186 | 0.001127 |
| transform.test | RUN | 0.249272 | 0.787149 | 0.853167 | 0.001214 | 0.001204 | 0.001186 |
| join.test | RUN | 0.190863 | 0.469240 | 0.600238 | 0.001164 | 0.001107 | 0.001190 |
| zip.test | RUN | 0.320334 | 0.861047 | 1.130073 | 0.001221 | 0.001301 | 0.001232 |
| zip2.test | RUN | 0.313119 | 0.820186 | 1.058698 | 0.001260 | 0.001208 | 0.001175 |
| zip_ignore.test | RUN | 0.232751 | 0.590799 | 0.723777 | 0.001321 | 0.001190 | 0.001194 |
| flatten.test | RUN | 0.233400 | 0.635210 | 0.754173 | 0.001176 | 0.001133 | 0.001119 |
| ticket-5490.test | COMPILE | 0.109731 | 0.281014 | 0.341564 | — | — | — |
| as_deque.test | RUN | 0.226144 | 0.607198 | 0.783067 | 0.001046 | 0.001131 | 0.001072 |
| as_list.test | RUN | 0.251631 | 0.766321 | 0.850310 | 0.001214 | 0.001209 | 0.001097 |
| as_map.test | RUN | 0.248689 | 0.737686 | 0.851906 | 0.001196 | 0.001181 | 0.001079 |
| as_map_assoc.test | RUN | 0.244732 | 0.689613 | 0.810156 | 0.001066 | 0.001184 | 0.001080 |
| as_set.test | RUN | 0.284436 | 0.868653 | 0.977257 | 0.001382 | 0.001153 | 0.001182 |
| as_vector.test | RUN | 0.254097 | 0.770910 | 0.872737 | 0.000867 | 0.001228 | 0.001129 |
| boost_tuple.test | RUN | 0.257284 | 0.771986 | 0.857010 | 0.001104 | 0.001044 | 0.001055 |
| boost_tuple_iterator.test | RUN | 0.171385 | 0.448954 | 0.511834 | 0.001165 | 0.000946 | 0.001079 |
| cons.test | RUN | 0.326741 | 0.866758 | 1.017357 | 0.001080 | 0.001076 | 0.001074 |
| convert_boost_tuple.test | RUN | 0.202637 | 0.669747 | 0.676772 | 0.001266 | 0.001198 | 0.001131 |
| convert_deque.test | RUN | 0.201329 | 0.647747 | 0.665819 | 0.001049 | 0.001311 | 0.001152 |
| convert_list.test | RUN | 0.201405 | 0.666921 | 0.676643 | 0.001068 | 0.001128 | 0.001012 |
| convert_std_pair.test | RUN | 0.214091 | 0.668206 | 0.690294 | 0.001302 | 0.001241 | 0.001058 |
| convert_std_tuple.test | RUN | 0.199742 | 0.649352 | 0.672788 | 0.001172 | 0.001111 | 0.000940 |
| convert_vector.test | RUN | 0.203352 | 0.652166 | 0.678752 | 0.001109 | 0.001189 | 0.001023 |
| filter_view.test | RUN | 0.244599 | 0.683238 | 0.798949 | 0.001156 | 0.001130 | 0.001143 |
| hash.test | RUN | 0.240492 | 0.621657 | 0.747821 | 0.001246 | 0.001266 | 0.001208 |
| io.test | RUN | 0.253482 | 0.897056 | 0.925369 | 0.001295 | 0.001365 | 0.001255 |
| iterator_range.test | RUN | 0.227039 | 0.664485 | 0.752514 | 0.001044 | 0.001109 | 0.001044 |
| joint_view.test | RUN | 0.312510 | 1.093012 | 1.146883 | 0.001270 | 0.001383 | 0.001253 |
| list_comparison.test | RUN | 0.177784 | 0.447876 | 0.540088 | 0.001222 | 0.001204 | 0.000921 |
| list_construction.test | RUN | 0.173500 | 0.436082 | 0.528481 | 0.001121 | 0.001070 | 0.001119 |
| list_copy.test | RUN | 0.261923 | 0.812289 | 0.938941 | 0.001047 | 0.001057 | 0.001093 |
| list_iterator.test | RUN | 0.168769 | 0.434816 | 0.536108 | 0.001185 | 0.001199 | 0.000931 |
| list_hash.test | RUN | 0.235706 | 0.927045 | 0.754062 | 0.001231 | 0.001195 | 0.001036 |
| list_make.test | RUN | 0.183924 | 0.482243 | 0.578130 | 0.001220 | 0.001127 | 0.001024 |
| list_misc.test | RUN | 0.236037 | 0.576027 | 0.700546 | 0.001136 | 0.001192 | 0.001082 |
| list_mutate.test | RUN | 0.158859 | 0.383010 | 0.473734 | 0.001074 | 0.001125 | 0.001142 |
| list_nest.test | RUN | 0.332028 | 1.112488 | 1.325846 | 0.000914 | 0.001095 | 0.001134 |
| list_tie.test | RUN | 0.167336 | 0.436003 | 0.542011 | 0.001140 | 0.001209 | 0.001144 |
| list_value_at.test | RUN | 0.172242 | 0.411387 | 0.496761 | 0.001138 | 0.001134 | 0.001276 |
| deque_comparison.test | RUN | 0.175318 | 0.463248 | 0.539277 | 0.001137 | 0.001247 | 0.001211 |
| deque_construction.test | RUN | 0.173451 | 0.432981 | 0.585056 | 0.001127 | 0.001263 | 0.001076 |
| deque_copy.test | RUN | 0.252655 | 0.752703 | 0.861143 | 0.001037 | 0.001087 | 0.001047 |
| deque_iterator.test | RUN | 0.177111 | 0.462498 | 0.533680 | 0.001171 | 0.001298 | 0.001099 |
| deque_hash.test | RUN | 0.241473 | 0.865899 | 0.754500 | 0.001162 | 0.001281 | 0.001382 |
| deque_is_constructible.test | COMPILE | 0.092951 | 0.199580 | 0.242486 | — | — | — |
| deque_make.test | RUN | 0.175283 | 0.459552 | 0.568111 | 0.001205 | 0.001253 | 0.001274 |
| deque_misc.test | RUN | 0.230358 | 0.580177 | 0.683623 | 0.001088 | 0.001123 | 0.001210 |
| deque_move.test | RUN | 0.178237 | 0.470875 | 0.548346 | 0.001101 | 0.001330 | 0.001250 |
| deque_mutate.test | RUN | 0.161762 | 0.380296 | 0.469533 | 0.001089 | 0.001149 | 0.001030 |
| deque_nest.test | RUN | 0.494509 | 1.788585 | 2.108376 | 0.001316 | 0.001053 | 0.001192 |
| deque_tie.test | RUN | 0.163328 | 0.402919 | 0.501242 | 0.001143 | 0.001167 | 0.001112 |
| deque_value_at.test | RUN | 0.164890 | 0.407983 | 0.496820 | 0.001016 | 0.001188 | 0.001149 |
| front_extended_deque.test | RUN | 0.236571 | 0.580703 | 0.744293 | 0.001175 | 0.001221 | 0.001193 |
| back_extended_deque.test | RUN | 0.234901 | 0.597196 | 0.719869 | 0.001135 | 0.001191 | 0.001143 |
| make_list.test | RUN | 0.188696 | 0.483705 | 0.580960 | 0.001224 | 0.001168 | 0.001167 |
| make_vector.test | RUN | 0.180348 | 0.467035 | 0.549101 | 0.001157 | 0.001135 | 0.001182 |
| map.test | RUN | 0.245987 | 0.741481 | 0.854477 | 0.001346 | 0.001185 | 0.001097 |
| map_comparison.test | RUN | 0.174979 | 0.460624 | 0.554843 | 0.001198 | 0.001242 | 0.001109 |
| map_construction.test | RUN | 0.180922 | 0.444522 | 0.546069 | 0.001102 | 0.001094 | 0.001057 |
| map_copy.test | RUN | 0.214721 | 0.566421 | 0.686416 | 0.001132 | 0.001132 | 0.001180 |
| map_misc.test | RUN | 0.232015 | 0.568613 | 0.685566 | 0.001055 | 0.001106 | 0.001171 |
| map_move.test | RUN | 0.178351 | 0.488473 | 0.555426 | 0.001242 | 0.001138 | 0.001025 |
| map_mutate.test | RUN | 0.161094 | 0.390741 | 0.473042 | 0.001192 | 0.001129 | 0.001148 |
| map_tie.test | RUN | 0.164628 | 0.386758 | 0.495861 | 0.001001 | 0.001155 | 0.001102 |
| nil.test | RUN | 0.112875 | 0.266918 | 0.338142 | 0.001278 | 0.001205 | 0.001181 |
| nview.test | RUN | 0.224472 | 0.569499 | 0.709785 | 0.001273 | 0.001173 | 0.001269 |
| reverse_view.test | RUN | 0.296456 | 0.944607 | 1.057520 | 0.001261 | 0.001327 | 0.001307 |
| segmented_iterator_range.test | RUN | 0.350850 | 1.119598 | 1.345391 | 0.001157 | 0.001113 | 0.001229 |
| set.test | RUN | 0.220665 | 0.649245 | 0.736953 | 0.001227 | 0.001034 | 0.001232 |
| single_view.test | RUN | 0.201793 | 0.601691 | 0.676586 | 0.001107 | 0.001172 | 0.001163 |
| std_pair.test | RUN | 0.260051 | 0.755275 | 0.881463 | 0.001243 | 0.001337 | 0.001161 |
| boost_array.test | RUN | 0.215629 | 0.522478 | 0.636386 | 0.001188 | 0.001251 | 0.001163 |
| array.test | RUN | 0.216326 | 0.504017 | 0.621498 | 0.001129 | 0.001203 | 0.001156 |
| std_array.test | RUN | 0.210764 | 0.506609 | 0.643616 | 0.001277 | 0.001203 | 0.001183 |
| tuple_comparison.test | RUN | 0.194547 | 0.481199 | 0.583309 | 0.001310 | 0.001149 | 0.001174 |
| tuple_construction.test | RUN | 0.199987 | 0.469785 | 0.586465 | 0.001135 | 0.001218 | 0.001214 |
| tuple_conversion.test | RUN | 0.434799 | 1.488355 | 1.971511 | 0.001078 | 0.001077 | 0.001045 |
| tuple_copy.test | RUN | 0.282442 | 0.875436 | 1.028502 | 0.001371 | 0.001313 | 0.000995 |
| tuple_element.test | RUN | 0.178446 | 0.441341 | 0.545062 | 0.001300 | 0.001193 | 0.001285 |
| tuple_make.test | RUN | 0.195224 | 0.503516 | 0.609378 | 0.001069 | 0.001145 | 0.001095 |
| tuple_misc.test | RUN | 0.243007 | 0.624473 | 0.735147 | 0.001109 | 0.001068 | 0.001120 |
| tuple_mutate.test | RUN | 0.173693 | 0.405758 | 0.510171 | 0.001196 | 0.001204 | 0.001186 |
| tuple_nest.test | RUN | 0.733658 | 3.071025 | 3.697570 | 0.001094 | 0.001171 | 0.001118 |
| tuple_hash.test | RUN | 0.249757 | 0.902941 | 0.772164 | 0.001106 | 0.001124 | 0.001144 |
| tuple_tie.test | RUN | 0.184738 | 0.465676 | 0.563930 | 0.001268 | 0.001214 | 0.001144 |
| tuple_traits__maybe_variadic.test | RUN | 0.200352 | 0.548250 | 0.608947 | 0.001162 | 0.001091 | 0.001129 |
| tuple_traits__no_variadic.test | RUN | 0.222698 | 0.570514 | 0.636705 | 0.001341 | 0.001210 | 0.001311 |
| transform_view.test | RUN | 0.297751 | 0.955156 | 1.042643 | 0.001433 | 0.001191 | 0.001110 |
| identity_view.test | RUN | 0.284823 | 0.885823 | 0.997850 | 0.001223 | 0.001205 | 0.001297 |
| vector_comparison.test | RUN | 0.179102 | 0.469416 | 0.557123 | 0.001197 | 0.001137 | 0.001210 |
| vector_construction.test | RUN | 0.179874 | 0.441999 | 0.592670 | 0.001010 | 0.001272 | 0.001198 |
| vector_conversion.test | RUN | 0.528438 | 2.003461 | 2.490869 | 0.001239 | 0.001150 | 0.001153 |
| vector_copy.test | RUN | 0.280553 | 0.873031 | 1.017496 | 0.001106 | 0.001139 | 0.001219 |
| vector_iterator.test | RUN | 0.173558 | 0.452665 | 0.514459 | 0.001361 | 0.001221 | 0.001349 |
| vector_make.test | RUN | 0.185105 | 0.478691 | 0.560613 | 0.001270 | 0.001151 | 0.001132 |
| vector_misc.test | RUN | 0.239747 | 0.583042 | 0.743232 | 0.001169 | 0.000998 | 0.001220 |
| vector_move.test | RUN | 0.182299 | 0.492314 | 0.545045 | 0.001339 | 0.001237 | 0.001294 |
| vector_mutate.test | RUN | 0.165447 | 0.385358 | 0.472039 | 0.001135 | 0.001186 | 0.001137 |
| vector_n.test | RUN | 0.200365 | 0.490148 | 0.638616 | 0.001189 | 0.001140 | 0.001201 |
| vector_nest.test | RUN | 0.730898 | 3.217329 | 3.662184 | 0.001117 | 0.001111 | 0.001092 |
| vector_hash.test | RUN | 0.244356 | 0.904076 | 0.737082 | 0.001139 | 0.001271 | 0.001220 |
| vector_tie.test | RUN | 0.175204 | 0.416867 | 0.523698 | 0.001285 | 0.001162 | 0.001065 |
| vector_traits__maybe_variadic.test | RUN | 0.190048 | 0.508746 | 0.551964 | 0.001182 | 0.001279 | 0.001153 |
| vector_traits__no_variadic.test | RUN | 0.196693 | 0.543253 | 0.566163 | 0.001113 | 0.001202 | 0.001107 |
| vector_value_at.test | RUN | 0.166000 | 0.392110 | 0.487177 | 0.001084 | 0.001128 | 0.001187 |
| zip_view.test | RUN | 0.341702 | 0.966352 | 1.285963 | 0.001124 | 0.001159 | 0.001101 |
| zip_view2.test | RUN | 0.277828 | 0.761133 | 0.954654 | 0.000952 | 0.001152 | 0.001139 |
| zip_view_ignore.test | RUN | 0.257850 | 0.687398 | 0.849973 | 0.001133 | 0.001139 | 0.001240 |
| repetitive_view.test | RUN | 0.428322 | 1.244243 | 1.635402 | 0.001251 | 0.001186 | 0.001162 |
| deduce_sequence.test | RUN | 0.202580 | 0.530830 | 0.713301 | 0.001301 | 0.001032 | 0.001138 |
| adapt_adt_named.test | RUN | 0.261487 | 0.769606 | 0.818167 | 0.001212 | 0.001250 | 0.001057 |
| adapt_adt_named_empty.test | RUN | 0.220549 | 0.613706 | 0.687449 | 0.001190 | 0.001235 | 0.001197 |
| adapt_adt.test | RUN | 0.292991 | 1.002465 | 1.024755 | 0.001165 | 0.001315 | 0.001145 |
| adapt_adt_empty.test | RUN | 0.216189 | 0.600413 | 0.707901 | 0.001164 | 0.001188 | 0.001339 |
| adapt_assoc_adt_named.test | RUN | 0.285378 | 0.792402 | 0.913282 | 0.001018 | 0.001196 | 0.001280 |
| adapt_assoc_adt_named_empty.test | RUN | 0.227639 | 0.610092 | 0.708995 | 0.001162 | 0.001174 | 0.001206 |
| adapt_assoc_adt.test | RUN | 0.290128 | 0.808632 | 0.956245 | 0.001197 | 0.001363 | 0.001081 |
| adapt_assoc_adt_empty.test | RUN | 0.220273 | 0.603064 | 0.696237 | 0.001197 | 0.001224 | 0.001068 |
| adapt_assoc_struct_named.test | RUN | 0.278734 | 0.772034 | 0.889571 | 0.001199 | 0.001184 | 0.001243 |
| adapt_assoc_struct_named_empty.test | RUN | 0.223181 | 0.610306 | 0.679312 | 0.001146 | 0.001217 | 0.001078 |
| adapt_assoc_struct.test | RUN | 0.255375 | 0.728482 | 0.837253 | 0.001343 | 0.001206 | 0.001118 |
| adapt_assoc_struct_empty.test | RUN | 0.216530 | 0.600145 | 0.678796 | 0.001233 | 0.001292 | 0.001195 |
| adapt_assoc_tpl_adt.test | RUN | 0.301312 | 0.840753 | 0.984013 | 0.001145 | 0.001267 | 0.001141 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.225312 | 0.609907 | 0.685698 | 0.001190 | 0.001296 | 0.001151 |
| adapt_assoc_tpl_struct.test | RUN | 0.245171 | 0.704528 | 0.815496 | 0.001073 | 0.001286 | 0.001112 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.219020 | 0.603720 | 0.703950 | 0.001082 | 0.001251 | 0.001179 |
| adapt_struct_named.test | RUN | 0.252028 | 0.744539 | 0.815114 | 0.001260 | 0.001159 | 0.001258 |
| adapt_struct_named_empty.test | RUN | 0.218801 | 0.605886 | 0.694652 | 0.001174 | 0.001210 | 0.001212 |
| adapt_struct.test | RUN | 0.272516 | 0.839045 | 0.934343 | 0.001111 | 0.001310 | 0.001175 |
| adapt_struct_empty.test | RUN | 0.218151 | 0.604506 | 0.691709 | 0.001424 | 0.001188 | 0.001208 |
| adapt_tpl_adt.test | RUN | 0.283153 | 0.986234 | 0.982122 | 0.001188 | 0.001175 | 0.001045 |
| adapt_tpl_adt_empty.test | RUN | 0.221742 | 0.603433 | 0.698512 | 0.001282 | 0.001261 | 0.001084 |
| adapt_tpl_struct.test | RUN | 0.232519 | 0.677506 | 0.772794 | 0.001333 | 0.001057 | 0.001001 |
| adapt_tpl_struct_empty.test | RUN | 0.221071 | 0.612355 | 0.695766 | 0.001200 | 0.001271 | 0.001189 |
| adt_attribute_proxy.test | RUN | 0.245225 | 0.596587 | 0.735502 | 0.001211 | 0.001239 | 0.001217 |
| define_struct.test | RUN | 0.301561 | 0.844317 | 0.965870 | 0.001115 | 0.001088 | 0.000999 |
| define_struct_empty.test | RUN | 0.264157 | 0.692908 | 0.797687 | 0.001147 | 0.001410 | 0.001141 |
| define_struct_move.test | RUN | 0.168100 | 0.375791 | 0.468245 | 0.001286 | 0.001201 | 0.001066 |
| define_struct_inline.test | RUN | 0.315914 | 1.000282 | 1.107347 | 0.001356 | 0.001120 | 0.001273 |
| define_struct_inline_empty.test | RUN | 0.259901 | 0.709738 | 0.797165 | 0.001163 | 0.001219 | 0.001194 |
| define_struct_inline_move.test | RUN | 0.168116 | 0.376176 | 0.477970 | 0.001185 | 0.001339 | 0.001164 |
| define_assoc_struct.test | RUN | 0.292642 | 0.782207 | 0.921757 | 0.001175 | 0.001151 | 0.001035 |
| define_assoc_struct_empty.test | RUN | 0.260089 | 0.684613 | 0.814486 | 0.001140 | 0.001143 | 0.001136 |
| define_assoc_struct_move.test | RUN | 0.164870 | 0.373005 | 0.468266 | 0.001200 | 0.001163 | 0.001100 |
| define_tpl_struct.test | RUN | 0.286890 | 0.800852 | 0.918179 | 0.001208 | 0.001162 | 0.000886 |
| define_tpl_struct_empty.test | RUN | 0.269894 | 0.693122 | 0.808838 | 0.001161 | 0.001103 | 0.001154 |
| define_tpl_struct_move.test | RUN | 0.167154 | 0.382062 | 0.482798 | 0.001164 | 0.001070 | 0.001132 |
| define_tpl_struct_inline.test | RUN | 0.310630 | 0.938827 | 1.016516 | 0.001273 | 0.001273 | 0.001271 |
| define_tpl_struct_inline_empty.test | RUN | 0.261579 | 0.705540 | 0.799330 | 0.001170 | 0.001200 | 0.001231 |
| define_tpl_struct_inline_move.test | RUN | 0.169714 | 0.375271 | 0.495874 | 0.001090 | 0.001146 | 0.001171 |
| define_assoc_tpl_struct.test | RUN | 0.294667 | 0.803155 | 0.937671 | 0.001251 | 0.001173 | 0.001151 |
| define_assoc_tpl_struct_empty.test | RUN | 0.260394 | 0.691922 | 0.808224 | 0.001120 | 0.001187 | 0.001198 |
| define_assoc_tpl_struct_move.test | RUN | 0.167879 | 0.384809 | 0.475235 | 0.001095 | 0.001138 | 0.001113 |
| std_tuple.test | RUN | 0.173066 | 0.438286 | 0.537598 | 0.001174 | 0.001213 | 0.001051 |
| std_tuple_iterator.test | RUN | 0.172573 | 0.455135 | 0.541285 | 0.001218 | 0.001150 | 0.001148 |
| ref_vector.test | RUN | 0.194567 | 0.467249 | 0.570678 | 0.001212 | 0.001194 | 0.001122 |
| flatten_view.test | RUN | 0.208181 | 0.575176 | 0.697539 | 0.001155 | 0.001308 | 0.001246 |
| github-159.test | COMPILE | 0.093042 | 0.206894 | 0.250189 | — | — | — |
| github-176.test | RUN | 0.191204 | 0.505246 | 0.585273 | 0.001074 | 0.001147 | 0.001061 |
| size.test | COMPILE | 0.161293 | 0.358247 | 0.453108 | — | — | — |
| fused.test | RUN | 0.231100 | 0.543106 | 0.669575 | 0.001247 | 0.001302 | 0.001228 |
| fused_function_object.test | RUN | 0.170143 | 0.420928 | 0.511693 | 0.001224 | 0.001077 | 0.001113 |
| fused_procedure.test | RUN | 0.223044 | 0.518886 | 0.634893 | 0.001185 | 0.001131 | 0.001254 |
| unfused.test | RUN | 0.172901 | 0.419875 | 0.519587 | 0.001108 | 0.001101 | 0.001151 |
| unfused_typed.test | RUN | 0.180219 | 0.459498 | 0.545208 | 0.001126 | 0.001190 | 0.001292 |
| make_fused.test | RUN | 0.232403 | 0.545073 | 0.664103 | 0.001123 | 0.001200 | 0.001038 |
| make_fused_function_object.test | RUN | 0.171781 | 0.412970 | 0.518115 | 0.001175 | 0.001290 | 0.001147 |
| make_fused_procedure.test | RUN | 0.228393 | 0.516498 | 0.636880 | 0.001116 | 0.001208 | 0.001023 |
| make_unfused.test | RUN | 0.170191 | 0.420997 | 0.520143 | 0.001153 | 0.001138 | 0.001102 |
| invoke.test | RUN | 0.451966 | 1.505345 | 1.781309 | 0.001194 | 0.001129 | 0.001080 |
| invoke_function_object.test | RUN | 0.220781 | 0.546881 | 0.670565 | 0.001176 | 0.001300 | 0.001124 |
| invoke_procedure.test | RUN | 0.360285 | 1.123166 | 1.312325 | 0.001121 | 0.001171 | 0.001226 |
| swap.test | RUN | 0.265438 | 0.700185 | 0.848671 | 0.001087 | 0.001236 | 0.001083 |
| is_sequence.test | COMPILE | 0.042971 | 0.095346 | 0.105511 | — | — | — |
| is_view.test | COMPILE | 0.043410 | 0.092616 | 0.103156 | — | — | — |
| pair_deque.test | COMPILE | 0.091652 | 0.221133 | 0.262137 | — | — | — |
| pair_list.test | COMPILE | 0.094853 | 0.211183 | 0.250573 | — | — | — |
| pair_map.test | COMPILE | 0.095345 | 0.218090 | 0.269548 | — | — | — |
| pair_set.test | COMPILE | 0.096979 | 0.221056 | 0.261923 | — | — | — |
| pair_vector.test | COMPILE | 0.096667 | 0.218173 | 0.251071 | — | — | — |
| pair_nest.test | COMPILE | 0.038652 | 0.084639 | 0.099507 | — | — | — |
| index_sequence.test | COMPILE | 0.032866 | 0.059802 | 0.074653 | — | — | — |
| and.test | COMPILE | 0.025143 | 0.045919 | 0.051123 | — | — | — |
| tag_of.test | COMPILE | 0.043176 | 0.089029 | 0.098114 | — | — | — |
| unused.test | COMPILE | 0.022391 | 0.057896 | 0.060444 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.038516 | 0.072297 | 0.097625 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.032198 | 0.079888 | 0.079680 | — | — | — |
| quick.test | RUN | 0.127138 | 0.296758 | 0.325575 | 0.000366 | 0.000834 | 0.000823 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 0.998×, 0.997× | 0.993× |
| clang | 0.999× | 1.000×, 0.997× | 1.004× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000793s | 0.000788s | 0.000835s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000799s | 0.000795s | 0.000825s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000803s | 0.000811s | 0.000831s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000805s | 0.000790s | 0.000818s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000827s | 0.000801s | 0.000812s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000802s | 0.000807s | 0.000803s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000817s | 0.000780s | 0.000849s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000800s | 0.000820s | 0.000826s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000804s | 0.000821s | 0.000812s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000805s | 0.000818s | 0.000799s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000826s | 0.000833s | 0.000818s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000831s | 0.000815s | 0.000822s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000828s | 0.000799s | 0.000800s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000840s | 0.000798s | 0.000783s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000824s | 0.000814s | 0.000803s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000808s | 0.000827s | 0.000786s | byte equality observed |
| adapt_struct.test | 10 | 0.000829s | 0.000797s | 0.000812s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000799s | 0.000814s | 0.000819s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000835s | 0.000803s | 0.000814s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000851s | 0.000800s | 0.000847s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000838s | 0.000818s | 0.000827s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000811s | 0.000800s | 0.000820s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000812s | 0.000823s | 0.000830s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000813s | 0.000829s | 0.000812s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000797s | 0.000823s | 0.000810s | byte equality observed |
| all.test | 10 | 0.000811s | 0.000798s | 0.000795s | byte equality observed |
| any.test | 10 | 0.000802s | 0.000798s | 0.000766s | byte equality observed |
| array.test | 10 | 0.000797s | 0.000808s | 0.000788s | byte equality observed |
| as_deque.test | 10 | 0.000789s | 0.000801s | 0.000765s | byte equality observed |
| as_list.test | 10 | 0.000826s | 0.000816s | 0.000811s | byte equality observed |
| as_map.test | 10 | 0.000807s | 0.000816s | 0.000787s | byte equality observed |
| as_map_assoc.test | 10 | 0.000828s | 0.000800s | 0.000776s | byte equality observed |
| as_set.test | 10 | 0.000835s | 0.000807s | 0.000807s | byte equality observed |
| as_vector.test | 10 | 0.000830s | 0.000825s | 0.000816s | byte equality observed |
| back_extended_deque.test | 10 | 0.000805s | 0.000765s | 0.000779s | byte equality observed |
| boost_array.test | 10 | 0.000808s | 0.000781s | 0.000801s | byte equality observed |
| boost_tuple.test | 10 | 0.000828s | 0.000786s | 0.000794s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000801s | 0.000778s | 0.000835s | byte equality observed |
| clear.test | 10 | 0.000801s | 0.000799s | 0.000780s | byte equality observed |
| cons.test | 10 | 0.000818s | 0.000834s | 0.000815s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000777s | 0.000820s | 0.000774s | byte equality observed |
| convert_deque.test | 10 | 0.000804s | 0.000793s | 0.000776s | byte equality observed |
| convert_list.test | 10 | 0.000807s | 0.000790s | 0.000840s | byte equality observed |
| convert_std_pair.test | 10 | 0.000809s | 0.000805s | 0.000806s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000817s | 0.000819s | 0.000779s | byte equality observed |
| convert_vector.test | 10 | 0.000816s | 0.000834s | 0.000797s | byte equality observed |
| copy.test | 10 | 0.000803s | 0.000796s | 0.000807s | byte equality observed |
| count.test | 10 | 0.000788s | 0.000799s | 0.000789s | byte equality observed |
| count_if.test | 10 | 0.000783s | 0.000790s | 0.000809s | byte equality observed |
| deduce_sequence.test | 10 | 0.000786s | 0.000788s | 0.000773s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000799s | 0.000781s | 0.000819s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000802s | 0.000825s | 0.000824s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000790s | 0.000774s | 0.000790s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000818s | 0.000794s | 0.000772s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000828s | 0.000804s | 0.000791s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000827s | 0.000823s | 0.000801s | byte equality observed |
| define_struct.test | 10 | 0.000814s | 0.000824s | 0.000786s | byte equality observed |
| define_struct_empty.test | 10 | 0.000804s | 0.000789s | 0.000804s | byte equality observed |
| define_struct_inline.test | 10 | 0.000815s | 0.000820s | 0.000812s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000821s | 0.000823s | 0.000789s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000790s | 0.000791s | 0.000775s | byte equality observed |
| define_struct_move.test | 10 | 0.000784s | 0.000785s | 0.000779s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000811s | 0.000828s | 0.000796s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000817s | 0.000776s | 0.000788s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000811s | 0.000792s | 0.000815s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000831s | 0.000811s | 0.000811s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000809s | 0.000807s | 0.000806s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000805s | 0.000808s | 0.000833s | byte equality observed |
| deque_comparison.test | 10 | 0.000818s | 0.000795s | 0.000788s | byte equality observed |
| deque_construction.test | 10 | 0.000807s | 0.000814s | 0.000818s | byte equality observed |
| deque_copy.test | 10 | 0.000791s | 0.000795s | 0.000793s | byte equality observed |
| deque_hash.test | 10 | 0.000809s | 0.000783s | 0.000787s | byte equality observed |
| deque_iterator.test | 10 | 0.000793s | 0.000792s | 0.000776s | byte equality observed |
| deque_make.test | 10 | 0.000797s | 0.000795s | 0.000797s | byte equality observed |
| deque_misc.test | 10 | 0.000793s | 0.000805s | 0.000766s | byte equality observed |
| deque_move.test | 10 | 0.000786s | 0.000819s | 0.000773s | byte equality observed |
| deque_mutate.test | 10 | 0.000787s | 0.000816s | 0.000778s | byte equality observed |
| deque_nest.test | 10 | 0.000775s | 0.000776s | 0.000794s | byte equality observed |
| deque_tie.test | 10 | 0.000796s | 0.000806s | 0.000772s | byte equality observed |
| deque_value_at.test | 10 | 0.000786s | 0.000793s | 0.000807s | byte equality observed |
| erase.test | 10 | 0.000793s | 0.000781s | 0.000836s | byte equality observed |
| erase_key.test | 10 | 0.000825s | 0.000829s | 0.000784s | byte equality observed |
| filter.test | 10 | 0.000815s | 0.000805s | 0.000816s | byte equality observed |
| filter_if.test | 10 | 0.000824s | 0.000833s | 0.000842s | byte equality observed |
| filter_view.test | 10 | 0.000823s | 0.000844s | 0.000839s | byte equality observed |
| find.test | 10 | 0.000830s | 0.000801s | 0.000841s | byte equality observed |
| find_if.test | 10 | 0.000811s | 0.000811s | 0.000823s | byte equality observed |
| flatten.test | 10 | 0.000809s | 0.000799s | 0.000793s | byte equality observed |
| flatten_view.test | 10 | 0.000823s | 0.000781s | 0.000808s | byte equality observed |
| fold.test | 10 | 0.000807s | 0.000804s | 0.000797s | byte equality observed |
| for_each.test | 10 | 0.000788s | 0.000812s | 0.000821s | byte equality observed |
| front_extended_deque.test | 10 | 0.000784s | 0.000804s | 0.000807s | byte equality observed |
| fused.test | 10 | 0.000794s | 0.000797s | 0.000789s | byte equality observed |
| fused_function_object.test | 10 | 0.000788s | 0.000801s | 0.000780s | byte equality observed |
| fused_procedure.test | 10 | 0.000813s | 0.000811s | 0.000773s | byte equality observed |
| github-176.test | 10 | 0.000797s | 0.000808s | 0.000803s | byte equality observed |
| hash.test | 10 | 0.000811s | 0.000786s | 0.000766s | byte equality observed |
| identity_view.test | 10 | 0.000805s | 0.000789s | 0.000796s | byte equality observed |
| insert.test | 10 | 0.000840s | 0.000790s | 0.000792s | byte equality observed |
| insert_range.test | 10 | 0.000825s | 0.000799s | 0.000802s | byte equality observed |
| invoke.test | 10 | 0.000783s | 0.000799s | 0.000786s | byte equality observed |
| invoke_function_object.test | 10 | 0.000798s | 0.000775s | 0.000797s | byte equality observed |
| invoke_procedure.test | 10 | 0.000776s | 0.000786s | 0.000801s | byte equality observed |
| io.test | 10 | 0.000889s | 0.000884s | 0.000900s | byte equality observed |
| iter_fold.test | 10 | 0.000802s | 0.000781s | 0.000813s | byte equality observed |
| iterator_range.test | 10 | 0.000835s | 0.000807s | 0.000819s | byte equality observed |
| join.test | 10 | 0.000768s | 0.000767s | 0.000814s | byte equality observed |
| joint_view.test | 10 | 0.000818s | 0.000804s | 0.000837s | byte equality observed |
| list_comparison.test | 10 | 0.000793s | 0.000752s | 0.000800s | byte equality observed |
| list_construction.test | 10 | 0.000788s | 0.000777s | 0.000781s | byte equality observed |
| list_copy.test | 10 | 0.000777s | 0.000772s | 0.000791s | byte equality observed |
| list_hash.test | 10 | 0.000784s | 0.000779s | 0.000772s | byte equality observed |
| list_iterator.test | 10 | 0.000798s | 0.000774s | 0.000781s | byte equality observed |
| list_make.test | 10 | 0.000775s | 0.000771s | 0.000785s | byte equality observed |
| list_misc.test | 10 | 0.000791s | 0.000758s | 0.000785s | byte equality observed |
| list_mutate.test | 10 | 0.000804s | 0.000790s | 0.000787s | byte equality observed |
| list_nest.test | 10 | 0.000799s | 0.000778s | 0.000817s | byte equality observed |
| list_tie.test | 10 | 0.000794s | 0.000784s | 0.000795s | byte equality observed |
| list_value_at.test | 10 | 0.000789s | 0.000795s | 0.000804s | byte equality observed |
| make_fused.test | 10 | 0.000785s | 0.000798s | 0.000797s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000799s | 0.000838s | 0.000793s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000815s | 0.000819s | 0.000799s | byte equality observed |
| make_list.test | 10 | 0.000796s | 0.000828s | 0.000796s | byte equality observed |
| make_unfused.test | 10 | 0.000794s | 0.000804s | 0.000792s | byte equality observed |
| make_vector.test | 10 | 0.000792s | 0.000802s | 0.000793s | byte equality observed |
| map.test | 10 | 0.000808s | 0.000808s | 0.000821s | byte equality observed |
| map_comparison.test | 10 | 0.000790s | 0.000769s | 0.000792s | byte equality observed |
| map_construction.test | 10 | 0.000776s | 0.000773s | 0.000792s | byte equality observed |
| map_copy.test | 10 | 0.000802s | 0.000790s | 0.000767s | byte equality observed |
| map_misc.test | 10 | 0.000797s | 0.000823s | 0.000780s | byte equality observed |
| map_move.test | 10 | 0.000812s | 0.000812s | 0.000792s | byte equality observed |
| map_mutate.test | 10 | 0.000803s | 0.000787s | 0.000818s | byte equality observed |
| map_tie.test | 10 | 0.000788s | 0.000792s | 0.000826s | byte equality observed |
| move.test | 10 | 0.000775s | 0.000808s | 0.000814s | byte equality observed |
| nil.test | 10 | 0.000786s | 0.000796s | 0.000824s | byte equality observed |
| none.test | 10 | 0.000783s | 0.000775s | 0.000781s | byte equality observed |
| nview.test | 10 | 0.000788s | 0.000790s | 0.000796s | byte equality observed |
| pop_back.test | 10 | 0.000802s | 0.000812s | 0.000852s | byte equality observed |
| pop_front.test | 10 | 0.000813s | 0.000812s | 0.000826s | byte equality observed |
| push_back.test | 10 | 0.000837s | 0.000834s | 0.000803s | byte equality observed |
| push_front.test | 10 | 0.000804s | 0.000796s | 0.000814s | byte equality observed |
| quick.test | 10 | 0.000372s | 0.000769s | 0.000786s | byte equality observed |
| ref_vector.test | 10 | 0.000793s | 0.000785s | 0.000803s | byte equality observed |
| remove.test | 10 | 0.000811s | 0.000800s | 0.000832s | byte equality observed |
| remove_if.test | 10 | 0.000808s | 0.000816s | 0.000806s | byte equality observed |
| repetitive_view.test | 10 | 0.000811s | 0.000800s | 0.000775s | byte equality observed |
| replace.test | 10 | 0.000797s | 0.000801s | 0.000798s | byte equality observed |
| replace_if.test | 10 | 0.000810s | 0.000813s | 0.000817s | byte equality observed |
| reverse.test | 10 | 0.000817s | 0.000845s | 0.000789s | byte equality observed |
| reverse_fold.test | 10 | 0.000831s | 0.000777s | 0.000806s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000804s | 0.000805s | 0.000795s | byte equality observed |
| reverse_view.test | 10 | 0.000802s | 0.000831s | 0.000794s | byte equality observed |
| segmented_find.test | 10 | 0.000816s | 0.000777s | 0.000794s | byte equality observed |
| segmented_find_if.test | 10 | 0.000804s | 0.000798s | 0.000796s | byte equality observed |
| segmented_fold.test | 10 | 0.000819s | 0.000806s | 0.000830s | byte equality observed |
| segmented_for_each.test | 10 | 0.000816s | 0.000804s | 0.000811s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000821s | 0.000820s | 0.000835s | byte equality observed |
| set.test | 10 | 0.000779s | 0.000797s | 0.000840s | byte equality observed |
| single_view.test | 10 | 0.000830s | 0.000819s | 0.000833s | byte equality observed |
| std_array.test | 10 | 0.000784s | 0.000796s | 0.000791s | byte equality observed |
| std_pair.test | 10 | 0.000804s | 0.000824s | 0.000809s | byte equality observed |
| std_tuple.test | 10 | 0.000796s | 0.000810s | 0.000809s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000779s | 0.000767s | 0.000787s | byte equality observed |
| swap.test | 10 | 0.000806s | 0.000815s | 0.000805s | byte equality observed |
| transform.test | 10 | 0.000821s | 0.000848s | 0.000817s | byte equality observed |
| transform_view.test | 10 | 0.000827s | 0.000796s | 0.000821s | byte equality observed |
| tuple_comparison.test | 10 | 0.000811s | 0.000776s | 0.000782s | byte equality observed |
| tuple_construction.test | 10 | 0.000815s | 0.000797s | 0.000791s | byte equality observed |
| tuple_conversion.test | 10 | 0.000798s | 0.000767s | 0.000774s | byte equality observed |
| tuple_copy.test | 10 | 0.000794s | 0.000769s | 0.000784s | byte equality observed |
| tuple_element.test | 10 | 0.000788s | 0.000781s | 0.000788s | byte equality observed |
| tuple_hash.test | 10 | 0.000804s | 0.000783s | 0.000804s | byte equality observed |
| tuple_make.test | 10 | 0.000783s | 0.000785s | 0.000813s | byte equality observed |
| tuple_misc.test | 10 | 0.000783s | 0.000792s | 0.000793s | byte equality observed |
| tuple_mutate.test | 10 | 0.000806s | 0.000785s | 0.000792s | byte equality observed |
| tuple_nest.test | 10 | 0.000819s | 0.000777s | 0.000808s | byte equality observed |
| tuple_tie.test | 10 | 0.000798s | 0.000809s | 0.000803s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000798s | 0.000800s | 0.000783s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000807s | 0.000819s | 0.000783s | byte equality observed |
| unfused.test | 10 | 0.000778s | 0.000813s | 0.000816s | byte equality observed |
| unfused_typed.test | 10 | 0.000794s | 0.000775s | 0.000822s | byte equality observed |
| vector_comparison.test | 10 | 0.000796s | 0.000802s | 0.000817s | byte equality observed |
| vector_construction.test | 10 | 0.000766s | 0.000806s | 0.000803s | byte equality observed |
| vector_conversion.test | 10 | 0.000801s | 0.000799s | 0.000767s | byte equality observed |
| vector_copy.test | 10 | 0.000797s | 0.000769s | 0.000796s | byte equality observed |
| vector_hash.test | 10 | 0.000815s | 0.000805s | 0.000772s | byte equality observed |
| vector_iterator.test | 10 | 0.000781s | 0.000777s | 0.000761s | byte equality observed |
| vector_make.test | 10 | 0.000800s | 0.000790s | 0.000774s | byte equality observed |
| vector_misc.test | 10 | 0.000761s | 0.000800s | 0.000804s | byte equality observed |
| vector_move.test | 10 | 0.000808s | 0.000796s | 0.000804s | byte equality observed |
| vector_mutate.test | 10 | 0.000806s | 0.000779s | 0.000800s | byte equality observed |
| vector_n.test | 10 | 0.000790s | 0.000797s | 0.000809s | byte equality observed |
| vector_nest.test | 10 | 0.000772s | 0.000797s | 0.000788s | byte equality observed |
| vector_tie.test | 10 | 0.000772s | 0.000774s | 0.000772s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000790s | 0.000783s | 0.000783s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000777s | 0.000792s | 0.000770s | byte equality observed |
| vector_value_at.test | 10 | 0.000792s | 0.000772s | 0.000803s | byte equality observed |
| zip.test | 10 | 0.000812s | 0.000796s | 0.000800s | byte equality observed |
| zip2.test | 10 | 0.000801s | 0.000767s | 0.000822s | byte equality observed |
| zip_ignore.test | 10 | 0.000780s | 0.000778s | 0.000782s | byte equality observed |
| zip_view.test | 10 | 0.000802s | 0.000816s | 0.000767s | byte equality observed |
| zip_view2.test | 10 | 0.000782s | 0.000781s | 0.000794s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000770s | 0.000781s | 0.000784s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
