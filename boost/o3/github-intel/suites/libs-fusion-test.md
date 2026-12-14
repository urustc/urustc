# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.282566 | 0.636617 | 0.810755 | 0.001161 | 0.001149 | 0.001241 |
| any.test | RUN | 0.275959 | 0.594604 | 0.767477 | 0.001191 | 0.001204 | 0.001213 |
| clear.test | RUN | 0.207219 | 0.564030 | 0.637899 | 0.001399 | 0.001285 | 0.001266 |
| copy.test | RUN | 0.174760 | 0.410301 | 0.515941 | 0.001412 | 0.001218 | 0.001271 |
| count.test | RUN | 0.192035 | 0.457396 | 0.582530 | 0.001180 | 0.001300 | 0.001237 |
| count_if.test | RUN | 0.179962 | 0.425252 | 0.529647 | 0.001452 | 0.001302 | 0.001295 |
| erase.test | RUN | 0.258656 | 0.765273 | 0.883153 | 0.001141 | 0.001407 | 0.001148 |
| erase_key.test | RUN | 0.249884 | 0.757071 | 0.818341 | 0.001242 | 0.001350 | 0.001181 |
| filter.test | RUN | 0.228801 | 0.640415 | 0.754085 | 0.001256 | 0.001254 | 0.001155 |
| filter_if.test | RUN | 0.251980 | 0.745154 | 0.863013 | 0.001290 | 0.001114 | 0.001279 |
| find.test | RUN | 0.217001 | 0.519902 | 0.663818 | 0.001173 | 0.001233 | 0.001230 |
| find_if.test | RUN | 0.210055 | 0.461817 | 0.600173 | 0.001101 | 0.001213 | 0.001231 |
| fold.test | RUN | 0.224592 | 0.593845 | 0.736987 | 0.001391 | 0.001209 | 0.001140 |
| for_each.test | RUN | 0.203290 | 0.538851 | 0.648527 | 0.001241 | 0.001284 | 0.001342 |
| insert.test | RUN | 0.303358 | 0.921880 | 1.049465 | 0.001200 | 0.001212 | 0.001307 |
| insert_range.test | RUN | 0.310872 | 0.920798 | 1.070117 | 0.001360 | 0.001202 | 0.001309 |
| iter_fold.test | RUN | 0.346118 | 0.893733 | 1.238215 | 0.001278 | 0.001334 | 0.001176 |
| move.test | RUN | 0.181627 | 0.432103 | 0.548262 | 0.001369 | 0.001437 | 0.001213 |
| none.test | RUN | 0.286065 | 0.612239 | 0.796238 | 0.001234 | 0.001361 | 0.001218 |
| pop_back.test | RUN | 0.285808 | 0.829752 | 0.933836 | 0.001254 | 0.001371 | 0.001360 |
| pop_front.test | RUN | 0.238067 | 0.670752 | 0.755412 | 0.001243 | 0.001252 | 0.001306 |
| push_back.test | RUN | 0.295642 | 0.953531 | 1.025568 | 0.001268 | 0.001516 | 0.001353 |
| push_front.test | RUN | 0.266966 | 0.799823 | 0.868871 | 0.001349 | 0.001312 | 0.001148 |
| remove.test | RUN | 0.290152 | 0.900490 | 1.027099 | 0.001161 | 0.001366 | 0.001249 |
| remove_if.test | RUN | 0.261267 | 0.751274 | 0.873201 | 0.001203 | 0.001194 | 0.001173 |
| replace.test | RUN | 0.251308 | 0.748684 | 0.809826 | 0.001323 | 0.001401 | 0.001272 |
| replace_if.test | RUN | 0.247720 | 0.741072 | 0.804200 | 0.001398 | 0.001562 | 0.001234 |
| reverse_fold.test | RUN | 0.389013 | 1.011448 | 1.354529 | 0.001430 | 0.001097 | 0.001084 |
| reverse_iter_fold.test | RUN | 0.399310 | 1.044520 | 1.431285 | 0.001385 | 0.001318 | 0.001213 |
| reverse.test | RUN | 0.252062 | 0.753211 | 0.814638 | 0.001270 | 0.001387 | 0.001180 |
| segmented_for_each.test | RUN | 0.429138 | 1.431174 | 1.683790 | 0.001280 | 0.001284 | 0.001232 |
| segmented_find.test | RUN | 0.265077 | 0.743160 | 0.922727 | 0.000970 | 0.001412 | 0.001129 |
| segmented_find_if.test | RUN | 0.267445 | 0.761083 | 0.927321 | 0.001322 | 0.001171 | 0.001296 |
| segmented_fold.test | RUN | 0.337957 | 0.990492 | 1.223740 | 0.001124 | 0.001424 | 0.001308 |
| transform.test | RUN | 0.266850 | 0.811613 | 0.888368 | 0.001241 | 0.001368 | 0.001315 |
| join.test | RUN | 0.194108 | 0.476336 | 0.612141 | 0.001307 | 0.001288 | 0.001174 |
| zip.test | RUN | 0.339217 | 0.905034 | 1.178185 | 0.001376 | 0.001322 | 0.001247 |
| zip2.test | RUN | 0.321470 | 0.847675 | 1.075116 | 0.001419 | 0.001344 | 0.001062 |
| zip_ignore.test | RUN | 0.242336 | 0.616922 | 0.723945 | 0.000914 | 0.001348 | 0.001042 |
| flatten.test | RUN | 0.237863 | 0.672118 | 0.759869 | 0.001254 | 0.001322 | 0.001168 |
| ticket-5490.test | COMPILE | 0.121616 | 0.279289 | 0.347008 | — | — | — |
| as_deque.test | RUN | 0.234567 | 0.638075 | 0.791097 | 0.001200 | 0.001289 | 0.001347 |
| as_list.test | RUN | 0.260461 | 0.807285 | 0.855453 | 0.001300 | 0.001372 | 0.001177 |
| as_map.test | RUN | 0.255764 | 0.765759 | 0.874119 | 0.001361 | 0.001280 | 0.001213 |
| as_map_assoc.test | RUN | 0.253547 | 0.714603 | 0.825027 | 0.001220 | 0.001197 | 0.001162 |
| as_set.test | RUN | 0.291913 | 0.899511 | 1.000807 | 0.001462 | 0.001337 | 0.001251 |
| as_vector.test | RUN | 0.263723 | 0.799716 | 0.885014 | 0.001126 | 0.001200 | 0.001193 |
| boost_tuple.test | RUN | 0.265002 | 0.788353 | 0.874626 | 0.001190 | 0.001270 | 0.001160 |
| boost_tuple_iterator.test | RUN | 0.180221 | 0.455936 | 0.520221 | 0.001191 | 0.001251 | 0.001182 |
| cons.test | RUN | 0.334837 | 0.882704 | 1.027448 | 0.001186 | 0.001236 | 0.001146 |
| convert_boost_tuple.test | RUN | 0.213698 | 0.686061 | 0.682719 | 0.001336 | 0.001295 | 0.001246 |
| convert_deque.test | RUN | 0.212948 | 0.677344 | 0.680328 | 0.001059 | 0.001187 | 0.001065 |
| convert_list.test | RUN | 0.211144 | 0.703449 | 0.700052 | 0.001195 | 0.001251 | 0.001161 |
| convert_std_pair.test | RUN | 0.221684 | 0.682978 | 0.694676 | 0.001208 | 0.001224 | 0.001207 |
| convert_std_tuple.test | RUN | 0.211642 | 0.674870 | 0.678675 | 0.001119 | 0.001306 | 0.001129 |
| convert_vector.test | RUN | 0.209533 | 0.676336 | 0.686802 | 0.001116 | 0.001146 | 0.001171 |
| filter_view.test | RUN | 0.254689 | 0.717463 | 0.832959 | 0.001343 | 0.001202 | 0.001370 |
| hash.test | RUN | 0.246663 | 0.645032 | 0.776040 | 0.001296 | 0.001266 | 0.001182 |
| io.test | RUN | 0.268330 | 0.906528 | 0.941352 | 0.001320 | 0.001410 | 0.001358 |
| iterator_range.test | RUN | 0.235638 | 0.680394 | 0.771404 | 0.001403 | 0.001320 | 0.001453 |
| joint_view.test | RUN | 0.328552 | 1.135321 | 1.185901 | 0.001257 | 0.001358 | 0.001153 |
| list_comparison.test | RUN | 0.184784 | 0.478914 | 0.587595 | 0.001075 | 0.001203 | 0.001254 |
| list_construction.test | RUN | 0.181696 | 0.438184 | 0.538246 | 0.001084 | 0.001173 | 0.001114 |
| list_copy.test | RUN | 0.276921 | 0.835082 | 0.947189 | 0.001251 | 0.001281 | 0.001284 |
| list_iterator.test | RUN | 0.181430 | 0.448796 | 0.532354 | 0.001235 | 0.001144 | 0.001221 |
| list_hash.test | RUN | 0.246432 | 0.945360 | 0.782765 | 0.001237 | 0.001222 | 0.001201 |
| list_make.test | RUN | 0.192202 | 0.503479 | 0.594917 | 0.001497 | 0.001198 | 0.001146 |
| list_misc.test | RUN | 0.240970 | 0.593864 | 0.717635 | 0.001294 | 0.001370 | 0.001203 |
| list_mutate.test | RUN | 0.168914 | 0.388595 | 0.479927 | 0.001187 | 0.001204 | 0.001351 |
| list_nest.test | RUN | 0.345014 | 1.159235 | 1.359687 | 0.001171 | 0.001263 | 0.001142 |
| list_tie.test | RUN | 0.183595 | 0.441058 | 0.554926 | 0.001408 | 0.001206 | 0.001238 |
| list_value_at.test | RUN | 0.180053 | 0.433171 | 0.505483 | 0.001191 | 0.001348 | 0.001050 |
| deque_comparison.test | RUN | 0.183351 | 0.462709 | 0.538555 | 0.001086 | 0.001415 | 0.001133 |
| deque_construction.test | RUN | 0.183216 | 0.445928 | 0.592561 | 0.001282 | 0.001462 | 0.001313 |
| deque_copy.test | RUN | 0.270271 | 0.790106 | 0.877059 | 0.001057 | 0.001304 | 0.001201 |
| deque_iterator.test | RUN | 0.184066 | 0.471184 | 0.538961 | 0.001405 | 0.001328 | 0.001186 |
| deque_hash.test | RUN | 0.246621 | 0.913028 | 0.779193 | 0.001193 | 0.001331 | 0.001289 |
| deque_is_constructible.test | COMPILE | 0.097968 | 0.203025 | 0.253892 | — | — | — |
| deque_make.test | RUN | 0.183715 | 0.483561 | 0.573529 | 0.001294 | 0.001219 | 0.001227 |
| deque_misc.test | RUN | 0.236862 | 0.582653 | 0.693208 | 0.001251 | 0.001400 | 0.001147 |
| deque_move.test | RUN | 0.184646 | 0.499770 | 0.555086 | 0.001131 | 0.001148 | 0.001200 |
| deque_mutate.test | RUN | 0.170244 | 0.394936 | 0.485060 | 0.001272 | 0.001419 | 0.001138 |
| deque_nest.test | RUN | 0.530342 | 1.883673 | 2.159189 | 0.001197 | 0.001204 | 0.001233 |
| deque_tie.test | RUN | 0.173631 | 0.421679 | 0.501690 | 0.001277 | 0.001174 | 0.001085 |
| deque_value_at.test | RUN | 0.175300 | 0.405288 | 0.492585 | 0.001386 | 0.001233 | 0.001144 |
| front_extended_deque.test | RUN | 0.247684 | 0.612121 | 0.757255 | 0.001209 | 0.001448 | 0.001121 |
| back_extended_deque.test | RUN | 0.254433 | 0.606255 | 0.738979 | 0.001220 | 0.001183 | 0.001251 |
| make_list.test | RUN | 0.192714 | 0.495925 | 0.576994 | 0.001284 | 0.001343 | 0.001324 |
| make_vector.test | RUN | 0.193862 | 0.500234 | 0.625044 | 0.001203 | 0.001387 | 0.001167 |
| map.test | RUN | 0.256243 | 0.763825 | 0.828218 | 0.001169 | 0.001386 | 0.001329 |
| map_comparison.test | RUN | 0.186526 | 0.490700 | 0.565988 | 0.001364 | 0.001271 | 0.001284 |
| map_construction.test | RUN | 0.191676 | 0.468998 | 0.554284 | 0.001157 | 0.001382 | 0.001231 |
| map_copy.test | RUN | 0.224320 | 0.604328 | 0.690041 | 0.001230 | 0.001320 | 0.001266 |
| map_misc.test | RUN | 0.244795 | 0.598549 | 0.703320 | 0.001244 | 0.001546 | 0.001106 |
| map_move.test | RUN | 0.192896 | 0.501142 | 0.559839 | 0.001233 | 0.001282 | 0.001196 |
| map_mutate.test | RUN | 0.171048 | 0.398722 | 0.490631 | 0.001135 | 0.001343 | 0.001175 |
| map_tie.test | RUN | 0.179353 | 0.397812 | 0.503063 | 0.001220 | 0.001316 | 0.001134 |
| nil.test | RUN | 0.123083 | 0.278900 | 0.338882 | 0.001343 | 0.001393 | 0.001132 |
| nview.test | RUN | 0.237087 | 0.584554 | 0.712768 | 0.001308 | 0.001421 | 0.001138 |
| reverse_view.test | RUN | 0.321968 | 0.989748 | 1.070489 | 0.001398 | 0.001206 | 0.001244 |
| segmented_iterator_range.test | RUN | 0.365050 | 1.163158 | 1.356074 | 0.001475 | 0.001390 | 0.001227 |
| set.test | RUN | 0.230129 | 0.656666 | 0.735317 | 0.001324 | 0.001454 | 0.001151 |
| single_view.test | RUN | 0.206397 | 0.602123 | 0.671801 | 0.001261 | 0.001301 | 0.001201 |
| std_pair.test | RUN | 0.271547 | 0.762430 | 0.893099 | 0.001493 | 0.001314 | 0.001070 |
| boost_array.test | RUN | 0.218808 | 0.524386 | 0.635995 | 0.001121 | 0.001428 | 0.001131 |
| array.test | RUN | 0.215839 | 0.526947 | 0.619214 | 0.001276 | 0.001222 | 0.001066 |
| std_array.test | RUN | 0.221410 | 0.527901 | 0.654780 | 0.001320 | 0.001288 | 0.001285 |
| tuple_comparison.test | RUN | 0.194080 | 0.494348 | 0.588123 | 0.001418 | 0.001294 | 0.001309 |
| tuple_construction.test | RUN | 0.203896 | 0.493226 | 0.597574 | 0.001230 | 0.001284 | 0.001266 |
| tuple_conversion.test | RUN | 0.449360 | 1.558400 | 1.961789 | 0.001138 | 0.001342 | 0.001225 |
| tuple_copy.test | RUN | 0.296528 | 0.903256 | 1.011949 | 0.001331 | 0.001239 | 0.001137 |
| tuple_element.test | RUN | 0.184239 | 0.443468 | 0.548206 | 0.001280 | 0.001217 | 0.001366 |
| tuple_make.test | RUN | 0.203171 | 0.526415 | 0.607732 | 0.001221 | 0.001293 | 0.001135 |
| tuple_misc.test | RUN | 0.256326 | 0.625021 | 0.745398 | 0.001221 | 0.001242 | 0.000949 |
| tuple_mutate.test | RUN | 0.179813 | 0.430380 | 0.557416 | 0.001424 | 0.001264 | 0.001069 |
| tuple_nest.test | RUN | 0.765765 | 3.233323 | 3.710885 | 0.001219 | 0.001302 | 0.001387 |
| tuple_hash.test | RUN | 0.261924 | 0.925117 | 0.803013 | 0.001371 | 0.001373 | 0.001078 |
| tuple_tie.test | RUN | 0.192724 | 0.463671 | 0.553103 | 0.001174 | 0.001207 | 0.001295 |
| tuple_traits__maybe_variadic.test | RUN | 0.205415 | 0.580954 | 0.591663 | 0.001250 | 0.001285 | 0.001203 |
| tuple_traits__no_variadic.test | RUN | 0.236382 | 0.592558 | 0.636156 | 0.001169 | 0.001268 | 0.001311 |
| transform_view.test | RUN | 0.308381 | 0.953351 | 1.033916 | 0.001219 | 0.001267 | 0.001168 |
| identity_view.test | RUN | 0.296040 | 0.896422 | 1.010985 | 0.001222 | 0.001223 | 0.001184 |
| vector_comparison.test | RUN | 0.188408 | 0.478140 | 0.556499 | 0.001071 | 0.001216 | 0.001003 |
| vector_construction.test | RUN | 0.186968 | 0.445483 | 0.530243 | 0.001014 | 0.001440 | 0.001127 |
| vector_conversion.test | RUN | 0.547592 | 2.075692 | 2.597156 | 0.001472 | 0.001465 | 0.001112 |
| vector_copy.test | RUN | 0.290215 | 0.860829 | 0.997349 | 0.001252 | 0.001211 | 0.001120 |
| vector_iterator.test | RUN | 0.181376 | 0.471819 | 0.548498 | 0.001213 | 0.001229 | 0.001204 |
| vector_make.test | RUN | 0.191831 | 0.474633 | 0.585034 | 0.001388 | 0.001224 | 0.001196 |
| vector_misc.test | RUN | 0.248132 | 0.592950 | 0.702318 | 0.001235 | 0.001319 | 0.001124 |
| vector_move.test | RUN | 0.189960 | 0.512372 | 0.553761 | 0.000997 | 0.001319 | 0.001339 |
| vector_mutate.test | RUN | 0.173104 | 0.392205 | 0.538451 | 0.001107 | 0.001216 | 0.001188 |
| vector_n.test | RUN | 0.215156 | 0.495645 | 0.641170 | 0.001325 | 0.001226 | 0.001180 |
| vector_nest.test | RUN | 0.783626 | 3.429295 | 3.703518 | 0.001290 | 0.001160 | 0.001219 |
| vector_hash.test | RUN | 0.255653 | 0.906706 | 0.749722 | 0.001225 | 0.001286 | 0.001104 |
| vector_tie.test | RUN | 0.180141 | 0.453157 | 0.534540 | 0.001335 | 0.001426 | 0.001239 |
| vector_traits__maybe_variadic.test | RUN | 0.191728 | 0.486869 | 0.560537 | 0.001370 | 0.001191 | 0.001130 |
| vector_traits__no_variadic.test | RUN | 0.208701 | 0.553144 | 0.583048 | 0.001186 | 0.001373 | 0.001193 |
| vector_value_at.test | RUN | 0.174496 | 0.404228 | 0.504978 | 0.001408 | 0.001359 | 0.001421 |
| zip_view.test | RUN | 0.350724 | 0.981250 | 1.322064 | 0.001278 | 0.001360 | 0.001326 |
| zip_view2.test | RUN | 0.293369 | 0.789285 | 0.962341 | 0.001222 | 0.001284 | 0.001170 |
| zip_view_ignore.test | RUN | 0.266179 | 0.691613 | 0.864961 | 0.001276 | 0.001266 | 0.001209 |
| repetitive_view.test | RUN | 0.465991 | 1.286984 | 1.698860 | 0.001322 | 0.001387 | 0.001119 |
| deduce_sequence.test | RUN | 0.217562 | 0.551583 | 0.692573 | 0.001218 | 0.001212 | 0.001196 |
| adapt_adt_named.test | RUN | 0.267021 | 0.777472 | 0.839422 | 0.001168 | 0.001218 | 0.001216 |
| adapt_adt_named_empty.test | RUN | 0.235365 | 0.622545 | 0.698393 | 0.001290 | 0.001353 | 0.001164 |
| adapt_adt.test | RUN | 0.299354 | 1.024880 | 1.036166 | 0.001469 | 0.001182 | 0.001207 |
| adapt_adt_empty.test | RUN | 0.227932 | 0.631191 | 0.717530 | 0.001302 | 0.001237 | 0.001220 |
| adapt_assoc_adt_named.test | RUN | 0.302576 | 0.804932 | 0.931454 | 0.001190 | 0.001258 | 0.001169 |
| adapt_assoc_adt_named_empty.test | RUN | 0.235668 | 0.627168 | 0.710329 | 0.001318 | 0.001301 | 0.001159 |
| adapt_assoc_adt.test | RUN | 0.302417 | 0.850892 | 0.967355 | 0.001145 | 0.001553 | 0.001207 |
| adapt_assoc_adt_empty.test | RUN | 0.230366 | 0.640821 | 0.706325 | 0.001316 | 0.001303 | 0.001148 |
| adapt_assoc_struct_named.test | RUN | 0.287955 | 0.793494 | 0.890582 | 0.001174 | 0.001037 | 0.001183 |
| adapt_assoc_struct_named_empty.test | RUN | 0.230040 | 0.622164 | 0.689670 | 0.001304 | 0.001217 | 0.001070 |
| adapt_assoc_struct.test | RUN | 0.262259 | 0.761470 | 0.858710 | 0.001176 | 0.001217 | 0.001162 |
| adapt_assoc_struct_empty.test | RUN | 0.227373 | 0.627757 | 0.708061 | 0.001176 | 0.001211 | 0.001375 |
| adapt_assoc_tpl_adt.test | RUN | 0.316342 | 0.871121 | 0.976951 | 0.001242 | 0.001275 | 0.001150 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.232854 | 0.630483 | 0.702343 | 0.001183 | 0.001385 | 0.001279 |
| adapt_assoc_tpl_struct.test | RUN | 0.261200 | 0.738772 | 0.815938 | 0.001233 | 0.001093 | 0.001231 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.225901 | 0.639028 | 0.703080 | 0.001213 | 0.001320 | 0.001116 |
| adapt_struct_named.test | RUN | 0.257080 | 0.764373 | 0.827799 | 0.001322 | 0.001334 | 0.001372 |
| adapt_struct_named_empty.test | RUN | 0.230099 | 0.632712 | 0.706433 | 0.001224 | 0.001281 | 0.001253 |
| adapt_struct.test | RUN | 0.284830 | 0.879438 | 0.952506 | 0.001252 | 0.001249 | 0.001322 |
| adapt_struct_empty.test | RUN | 0.231297 | 0.632696 | 0.703769 | 0.001470 | 0.001356 | 0.001203 |
| adapt_tpl_adt.test | RUN | 0.294718 | 0.994840 | 0.987374 | 0.001291 | 0.001312 | 0.001194 |
| adapt_tpl_adt_empty.test | RUN | 0.231894 | 0.629430 | 0.700626 | 0.001348 | 0.001260 | 0.001228 |
| adapt_tpl_struct.test | RUN | 0.244769 | 0.696082 | 0.780973 | 0.001227 | 0.001407 | 0.001117 |
| adapt_tpl_struct_empty.test | RUN | 0.227001 | 0.642027 | 0.717220 | 0.001231 | 0.001247 | 0.001161 |
| adt_attribute_proxy.test | RUN | 0.254729 | 0.595731 | 0.731656 | 0.001392 | 0.001250 | 0.001258 |
| define_struct.test | RUN | 0.309973 | 0.852003 | 0.991964 | 0.001218 | 0.001149 | 0.001266 |
| define_struct_empty.test | RUN | 0.270441 | 0.697324 | 0.817231 | 0.001310 | 0.001288 | 0.001272 |
| define_struct_move.test | RUN | 0.175817 | 0.399912 | 0.485261 | 0.001212 | 0.001310 | 0.001373 |
| define_struct_inline.test | RUN | 0.335532 | 1.024653 | 1.120336 | 0.001240 | 0.001424 | 0.001174 |
| define_struct_inline_empty.test | RUN | 0.270982 | 0.705765 | 0.810481 | 0.001201 | 0.001318 | 0.001139 |
| define_struct_inline_move.test | RUN | 0.177246 | 0.386149 | 0.488985 | 0.001182 | 0.001379 | 0.001129 |
| define_assoc_struct.test | RUN | 0.301376 | 0.821180 | 0.957574 | 0.001208 | 0.001347 | 0.001186 |
| define_assoc_struct_empty.test | RUN | 0.273881 | 0.701218 | 0.815208 | 0.001256 | 0.001376 | 0.001260 |
| define_assoc_struct_move.test | RUN | 0.170191 | 0.395118 | 0.484538 | 0.001289 | 0.001294 | 0.001340 |
| define_tpl_struct.test | RUN | 0.301317 | 0.815187 | 0.939302 | 0.001375 | 0.001180 | 0.001280 |
| define_tpl_struct_empty.test | RUN | 0.277186 | 0.704543 | 0.819690 | 0.001202 | 0.001225 | 0.001160 |
| define_tpl_struct_move.test | RUN | 0.172695 | 0.409475 | 0.493349 | 0.001348 | 0.001136 | 0.001139 |
| define_tpl_struct_inline.test | RUN | 0.316907 | 0.970995 | 1.035677 | 0.001365 | 0.001312 | 0.001247 |
| define_tpl_struct_inline_empty.test | RUN | 0.273901 | 0.710544 | 0.838715 | 0.001349 | 0.001294 | 0.001268 |
| define_tpl_struct_inline_move.test | RUN | 0.175373 | 0.404739 | 0.483559 | 0.001204 | 0.001142 | 0.001148 |
| define_assoc_tpl_struct.test | RUN | 0.311229 | 0.851894 | 0.948657 | 0.001328 | 0.001381 | 0.001226 |
| define_assoc_tpl_struct_empty.test | RUN | 0.273784 | 0.712605 | 0.822235 | 0.001310 | 0.001284 | 0.001152 |
| define_assoc_tpl_struct_move.test | RUN | 0.174471 | 0.402101 | 0.485862 | 0.001135 | 0.001367 | 0.001240 |
| std_tuple.test | RUN | 0.188476 | 0.445307 | 0.537913 | 0.001274 | 0.001244 | 0.001249 |
| std_tuple_iterator.test | RUN | 0.182696 | 0.477058 | 0.548075 | 0.001337 | 0.001311 | 0.001150 |
| ref_vector.test | RUN | 0.205586 | 0.478269 | 0.574112 | 0.001314 | 0.001376 | 0.001258 |
| flatten_view.test | RUN | 0.223355 | 0.600913 | 0.691327 | 0.001218 | 0.001244 | 0.001150 |
| github-159.test | COMPILE | 0.097691 | 0.214340 | 0.247501 | — | — | — |
| github-176.test | RUN | 0.205306 | 0.528295 | 0.580819 | 0.001216 | 0.001298 | 0.001179 |
| size.test | COMPILE | 0.175262 | 0.373369 | 0.459404 | — | — | — |
| fused.test | RUN | 0.241475 | 0.551224 | 0.683020 | 0.001393 | 0.001183 | 0.001216 |
| fused_function_object.test | RUN | 0.179993 | 0.433474 | 0.516094 | 0.001153 | 0.001220 | 0.001155 |
| fused_procedure.test | RUN | 0.231330 | 0.525511 | 0.643073 | 0.001182 | 0.001234 | 0.001123 |
| unfused.test | RUN | 0.184679 | 0.444085 | 0.532126 | 0.001228 | 0.001183 | 0.001096 |
| unfused_typed.test | RUN | 0.191947 | 0.469042 | 0.545797 | 0.001289 | 0.001308 | 0.001297 |
| make_fused.test | RUN | 0.239336 | 0.549216 | 0.675711 | 0.001349 | 0.001322 | 0.001114 |
| make_fused_function_object.test | RUN | 0.181123 | 0.429162 | 0.510652 | 0.001163 | 0.001098 | 0.001100 |
| make_fused_procedure.test | RUN | 0.234848 | 0.540541 | 0.653660 | 0.001255 | 0.001212 | 0.001238 |
| make_unfused.test | RUN | 0.183110 | 0.422513 | 0.519194 | 0.001234 | 0.000953 | 0.001265 |
| invoke.test | RUN | 0.477558 | 1.575000 | 1.815759 | 0.001433 | 0.001261 | 0.001234 |
| invoke_function_object.test | RUN | 0.224612 | 0.547534 | 0.666790 | 0.001374 | 0.001292 | 0.001209 |
| invoke_procedure.test | RUN | 0.370547 | 1.172586 | 1.351500 | 0.001197 | 0.001145 | 0.001268 |
| swap.test | RUN | 0.281543 | 0.704567 | 0.829855 | 0.001177 | 0.001308 | 0.001230 |
| is_sequence.test | COMPILE | 0.047305 | 0.098357 | 0.104183 | — | — | — |
| is_view.test | COMPILE | 0.045879 | 0.097834 | 0.104844 | — | — | — |
| pair_deque.test | COMPILE | 0.103472 | 0.225066 | 0.254864 | — | — | — |
| pair_list.test | COMPILE | 0.099064 | 0.220263 | 0.249609 | — | — | — |
| pair_map.test | COMPILE | 0.102188 | 0.227137 | 0.258804 | — | — | — |
| pair_set.test | COMPILE | 0.102586 | 0.228501 | 0.259292 | — | — | — |
| pair_vector.test | COMPILE | 0.102002 | 0.225160 | 0.250719 | — | — | — |
| pair_nest.test | COMPILE | 0.041455 | 0.089390 | 0.100504 | — | — | — |
| index_sequence.test | COMPILE | 0.034412 | 0.061355 | 0.073296 | — | — | — |
| and.test | COMPILE | 0.026440 | 0.047396 | 0.051785 | — | — | — |
| tag_of.test | COMPILE | 0.046124 | 0.093329 | 0.102150 | — | — | — |
| unused.test | COMPILE | 0.024454 | 0.060917 | 0.062193 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.042308 | 0.080102 | 0.099705 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.028441 | 0.088230 | 0.094133 | — | — | — |
| quick.test | RUN | 0.134054 | 0.313284 | 0.334862 | 0.000393 | 0.000929 | 0.000910 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 0.996×, 0.996× | 0.993× |
| clang | 0.991× | 0.991×, 0.992× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000833s | 0.000815s | 0.000832s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000842s | 0.000837s | 0.000839s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000823s | 0.000846s | 0.000856s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000825s | 0.000803s | 0.000817s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000833s | 0.000843s | 0.000824s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000819s | 0.000815s | 0.000842s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000851s | 0.000839s | 0.000809s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000857s | 0.000855s | 0.000806s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000850s | 0.000835s | 0.000824s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000846s | 0.000864s | 0.000829s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000840s | 0.000825s | 0.000834s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000837s | 0.000839s | 0.000811s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000821s | 0.000821s | 0.000824s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000833s | 0.000797s | 0.000818s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000840s | 0.000813s | 0.000850s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000832s | 0.000809s | 0.000811s | byte equality observed |
| adapt_struct.test | 10 | 0.000829s | 0.000855s | 0.000797s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000826s | 0.000806s | 0.000817s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000821s | 0.000815s | 0.000830s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000825s | 0.000812s | 0.000825s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000831s | 0.000814s | 0.000789s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000835s | 0.000805s | 0.000831s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000846s | 0.000817s | 0.000803s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000824s | 0.000809s | 0.000795s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000820s | 0.000814s | 0.000791s | byte equality observed |
| all.test | 10 | 0.000795s | 0.000776s | 0.000794s | byte equality observed |
| any.test | 10 | 0.000815s | 0.000776s | 0.000800s | byte equality observed |
| array.test | 10 | 0.000856s | 0.000793s | 0.000801s | byte equality observed |
| as_deque.test | 10 | 0.000798s | 0.000793s | 0.000788s | byte equality observed |
| as_list.test | 10 | 0.000818s | 0.000823s | 0.000830s | byte equality observed |
| as_map.test | 10 | 0.000839s | 0.000812s | 0.000806s | byte equality observed |
| as_map_assoc.test | 10 | 0.000861s | 0.000843s | 0.000818s | byte equality observed |
| as_set.test | 10 | 0.000859s | 0.000858s | 0.000824s | byte equality observed |
| as_vector.test | 10 | 0.000850s | 0.000820s | 0.000819s | byte equality observed |
| back_extended_deque.test | 10 | 0.000839s | 0.000797s | 0.000787s | byte equality observed |
| boost_array.test | 10 | 0.000851s | 0.000794s | 0.000811s | byte equality observed |
| boost_tuple.test | 10 | 0.000856s | 0.000799s | 0.000828s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000823s | 0.000802s | 0.000800s | byte equality observed |
| clear.test | 10 | 0.000812s | 0.000826s | 0.000834s | byte equality observed |
| cons.test | 10 | 0.000845s | 0.000861s | 0.000853s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000834s | 0.000842s | 0.000819s | byte equality observed |
| convert_deque.test | 10 | 0.000819s | 0.000828s | 0.000813s | byte equality observed |
| convert_list.test | 10 | 0.000810s | 0.000826s | 0.000838s | byte equality observed |
| convert_std_pair.test | 10 | 0.000803s | 0.000819s | 0.000810s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000808s | 0.000798s | 0.000809s | byte equality observed |
| convert_vector.test | 10 | 0.000813s | 0.000804s | 0.000811s | byte equality observed |
| copy.test | 10 | 0.000804s | 0.000812s | 0.000821s | byte equality observed |
| count.test | 10 | 0.000816s | 0.000857s | 0.000789s | byte equality observed |
| count_if.test | 10 | 0.000823s | 0.000834s | 0.000800s | byte equality observed |
| deduce_sequence.test | 10 | 0.000816s | 0.000835s | 0.000816s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000843s | 0.000824s | 0.000815s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000802s | 0.000788s | 0.000803s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000823s | 0.000807s | 0.000783s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000840s | 0.000831s | 0.000806s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000842s | 0.000796s | 0.000808s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000833s | 0.000819s | 0.000826s | byte equality observed |
| define_struct.test | 10 | 0.000837s | 0.000860s | 0.000844s | byte equality observed |
| define_struct_empty.test | 10 | 0.000855s | 0.000840s | 0.000833s | byte equality observed |
| define_struct_inline.test | 10 | 0.000835s | 0.000832s | 0.000849s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000830s | 0.000815s | 0.000824s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000801s | 0.000802s | 0.000837s | byte equality observed |
| define_struct_move.test | 10 | 0.000807s | 0.000774s | 0.000798s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000816s | 0.000812s | 0.000816s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000834s | 0.000824s | 0.000813s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000822s | 0.000861s | 0.000824s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000834s | 0.000840s | 0.000825s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000818s | 0.000825s | 0.000836s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000815s | 0.000812s | 0.000784s | byte equality observed |
| deque_comparison.test | 10 | 0.000805s | 0.000834s | 0.000819s | byte equality observed |
| deque_construction.test | 10 | 0.000856s | 0.000792s | 0.000788s | byte equality observed |
| deque_copy.test | 10 | 0.000826s | 0.000825s | 0.000776s | byte equality observed |
| deque_hash.test | 10 | 0.000820s | 0.000834s | 0.000810s | byte equality observed |
| deque_iterator.test | 10 | 0.000796s | 0.000777s | 0.000791s | byte equality observed |
| deque_make.test | 10 | 0.000810s | 0.000805s | 0.000831s | byte equality observed |
| deque_misc.test | 10 | 0.000799s | 0.000802s | 0.000828s | byte equality observed |
| deque_move.test | 10 | 0.000809s | 0.000807s | 0.000848s | byte equality observed |
| deque_mutate.test | 10 | 0.000801s | 0.000803s | 0.000856s | byte equality observed |
| deque_nest.test | 10 | 0.000810s | 0.000795s | 0.000856s | byte equality observed |
| deque_tie.test | 10 | 0.000818s | 0.000805s | 0.000779s | byte equality observed |
| deque_value_at.test | 10 | 0.000813s | 0.000799s | 0.000802s | byte equality observed |
| erase.test | 10 | 0.000864s | 0.000839s | 0.000826s | byte equality observed |
| erase_key.test | 10 | 0.000865s | 0.000854s | 0.000840s | byte equality observed |
| filter.test | 10 | 0.000833s | 0.000836s | 0.000839s | byte equality observed |
| filter_if.test | 10 | 0.000875s | 0.000870s | 0.000826s | byte equality observed |
| filter_view.test | 10 | 0.000836s | 0.000814s | 0.000854s | byte equality observed |
| find.test | 10 | 0.000853s | 0.000840s | 0.000855s | byte equality observed |
| find_if.test | 10 | 0.000849s | 0.000836s | 0.000844s | byte equality observed |
| flatten.test | 10 | 0.000836s | 0.000831s | 0.000819s | byte equality observed |
| flatten_view.test | 10 | 0.000839s | 0.000823s | 0.000827s | byte equality observed |
| fold.test | 10 | 0.000852s | 0.000820s | 0.000812s | byte equality observed |
| for_each.test | 10 | 0.000844s | 0.000828s | 0.000838s | byte equality observed |
| front_extended_deque.test | 10 | 0.000802s | 0.000786s | 0.000790s | byte equality observed |
| fused.test | 10 | 0.000816s | 0.000790s | 0.000812s | byte equality observed |
| fused_function_object.test | 10 | 0.000794s | 0.000807s | 0.000808s | byte equality observed |
| fused_procedure.test | 10 | 0.000816s | 0.000820s | 0.000806s | byte equality observed |
| github-176.test | 10 | 0.000821s | 0.000822s | 0.000812s | byte equality observed |
| hash.test | 10 | 0.000843s | 0.000813s | 0.000790s | byte equality observed |
| identity_view.test | 10 | 0.000862s | 0.000856s | 0.000809s | byte equality observed |
| insert.test | 10 | 0.000875s | 0.000877s | 0.000832s | byte equality observed |
| insert_range.test | 10 | 0.000847s | 0.000847s | 0.000840s | byte equality observed |
| invoke.test | 10 | 0.000806s | 0.000812s | 0.000843s | byte equality observed |
| invoke_function_object.test | 10 | 0.000805s | 0.000793s | 0.000826s | byte equality observed |
| invoke_procedure.test | 10 | 0.000794s | 0.000808s | 0.000823s | byte equality observed |
| io.test | 10 | 0.000892s | 0.000897s | 0.000904s | byte equality observed |
| iter_fold.test | 10 | 0.000808s | 0.000797s | 0.000804s | byte equality observed |
| iterator_range.test | 10 | 0.000849s | 0.000821s | 0.000804s | byte equality observed |
| join.test | 10 | 0.000800s | 0.000808s | 0.000811s | byte equality observed |
| joint_view.test | 10 | 0.000830s | 0.000860s | 0.000843s | byte equality observed |
| list_comparison.test | 10 | 0.000794s | 0.000830s | 0.000831s | byte equality observed |
| list_construction.test | 10 | 0.000822s | 0.000841s | 0.000789s | byte equality observed |
| list_copy.test | 10 | 0.000810s | 0.000834s | 0.000792s | byte equality observed |
| list_hash.test | 10 | 0.000810s | 0.000806s | 0.000796s | byte equality observed |
| list_iterator.test | 10 | 0.000793s | 0.000803s | 0.000796s | byte equality observed |
| list_make.test | 10 | 0.000830s | 0.000803s | 0.000830s | byte equality observed |
| list_misc.test | 10 | 0.000803s | 0.000777s | 0.000826s | byte equality observed |
| list_mutate.test | 10 | 0.000826s | 0.000807s | 0.000804s | byte equality observed |
| list_nest.test | 10 | 0.000823s | 0.000787s | 0.000812s | byte equality observed |
| list_tie.test | 10 | 0.000811s | 0.000810s | 0.000789s | byte equality observed |
| list_value_at.test | 10 | 0.000829s | 0.000831s | 0.000802s | byte equality observed |
| make_fused.test | 10 | 0.000805s | 0.000797s | 0.000798s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000798s | 0.000791s | 0.000794s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000807s | 0.000827s | 0.000789s | byte equality observed |
| make_list.test | 10 | 0.000827s | 0.000800s | 0.000798s | byte equality observed |
| make_unfused.test | 10 | 0.000800s | 0.000814s | 0.000784s | byte equality observed |
| make_vector.test | 10 | 0.000829s | 0.000826s | 0.000831s | byte equality observed |
| map.test | 10 | 0.000832s | 0.000828s | 0.000841s | byte equality observed |
| map_comparison.test | 10 | 0.000799s | 0.000797s | 0.000834s | byte equality observed |
| map_construction.test | 10 | 0.000799s | 0.000799s | 0.000808s | byte equality observed |
| map_copy.test | 10 | 0.000835s | 0.000827s | 0.000795s | byte equality observed |
| map_misc.test | 10 | 0.000823s | 0.000846s | 0.000797s | byte equality observed |
| map_move.test | 10 | 0.000820s | 0.000831s | 0.000800s | byte equality observed |
| map_mutate.test | 10 | 0.000839s | 0.000821s | 0.000826s | byte equality observed |
| map_tie.test | 10 | 0.000838s | 0.000772s | 0.000809s | byte equality observed |
| move.test | 10 | 0.000821s | 0.000813s | 0.000804s | byte equality observed |
| nil.test | 10 | 0.000808s | 0.000824s | 0.000793s | byte equality observed |
| none.test | 10 | 0.000808s | 0.000819s | 0.000819s | byte equality observed |
| nview.test | 10 | 0.000803s | 0.000805s | 0.000831s | byte equality observed |
| pop_back.test | 10 | 0.000824s | 0.000820s | 0.000808s | byte equality observed |
| pop_front.test | 10 | 0.000854s | 0.000831s | 0.000833s | byte equality observed |
| push_back.test | 10 | 0.000855s | 0.000835s | 0.000813s | byte equality observed |
| push_front.test | 10 | 0.000844s | 0.000842s | 0.000820s | byte equality observed |
| quick.test | 10 | 0.000382s | 0.000770s | 0.000809s | byte equality observed |
| ref_vector.test | 9 | 0.000816s | 0.000778s | 0.000834s | byte equality observed |
| remove.test | 10 | 0.000839s | 0.000834s | 0.000853s | byte equality observed |
| remove_if.test | 10 | 0.000851s | 0.000796s | 0.000846s | byte equality observed |
| repetitive_view.test | 10 | 0.000832s | 0.000800s | 0.000808s | byte equality observed |
| replace.test | 10 | 0.000816s | 0.000824s | 0.000820s | byte equality observed |
| replace_if.test | 10 | 0.000858s | 0.000850s | 0.000863s | byte equality observed |
| reverse.test | 10 | 0.000850s | 0.000832s | 0.000904s | byte equality observed |
| reverse_fold.test | 10 | 0.000818s | 0.000800s | 0.000845s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000833s | 0.000838s | 0.000852s | byte equality observed |
| reverse_view.test | 10 | 0.000837s | 0.000830s | 0.000857s | byte equality observed |
| segmented_find.test | 10 | 0.000806s | 0.000828s | 0.000820s | byte equality observed |
| segmented_find_if.test | 10 | 0.000802s | 0.000822s | 0.000802s | byte equality observed |
| segmented_fold.test | 10 | 0.000846s | 0.000837s | 0.000849s | byte equality observed |
| segmented_for_each.test | 10 | 0.000851s | 0.000844s | 0.000842s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000837s | 0.000828s | 0.000834s | byte equality observed |
| set.test | 10 | 0.000833s | 0.000834s | 0.000850s | byte equality observed |
| single_view.test | 10 | 0.000822s | 0.000815s | 0.000835s | byte equality observed |
| std_array.test | 10 | 0.000836s | 0.000789s | 0.000789s | byte equality observed |
| std_pair.test | 10 | 0.000866s | 0.000816s | 0.000846s | byte equality observed |
| std_tuple.test | 10 | 0.000839s | 0.000842s | 0.000831s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000828s | 0.000802s | 0.000800s | byte equality observed |
| swap.test | 10 | 0.000824s | 0.000816s | 0.000814s | byte equality observed |
| transform.test | 10 | 0.000831s | 0.000820s | 0.000819s | byte equality observed |
| transform_view.test | 10 | 0.000836s | 0.000825s | 0.000865s | byte equality observed |
| tuple_comparison.test | 10 | 0.000827s | 0.000814s | 0.000820s | byte equality observed |
| tuple_construction.test | 10 | 0.000829s | 0.000823s | 0.000836s | byte equality observed |
| tuple_conversion.test | 10 | 0.000814s | 0.000796s | 0.000803s | byte equality observed |
| tuple_copy.test | 10 | 0.000823s | 0.000793s | 0.000818s | byte equality observed |
| tuple_element.test | 10 | 0.000808s | 0.000791s | 0.000803s | byte equality observed |
| tuple_hash.test | 10 | 0.000806s | 0.000831s | 0.000803s | byte equality observed |
| tuple_make.test | 10 | 0.000799s | 0.000815s | 0.000815s | byte equality observed |
| tuple_misc.test | 10 | 0.000800s | 0.000806s | 0.000812s | byte equality observed |
| tuple_mutate.test | 10 | 0.000832s | 0.000781s | 0.000839s | byte equality observed |
| tuple_nest.test | 10 | 0.000832s | 0.000797s | 0.000822s | byte equality observed |
| tuple_tie.test | 10 | 0.000818s | 0.000824s | 0.000794s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000796s | 0.000791s | 0.000829s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000805s | 0.000817s | 0.000849s | byte equality observed |
| unfused.test | 10 | 0.000810s | 0.000786s | 0.000840s | byte equality observed |
| unfused_typed.test | 10 | 0.000799s | 0.000828s | 0.000816s | byte equality observed |
| vector_comparison.test | 10 | 0.000826s | 0.000819s | 0.000818s | byte equality observed |
| vector_construction.test | 10 | 0.000828s | 0.000826s | 0.000809s | byte equality observed |
| vector_conversion.test | 10 | 0.000817s | 0.000796s | 0.000818s | byte equality observed |
| vector_copy.test | 10 | 0.000840s | 0.000816s | 0.000798s | byte equality observed |
| vector_hash.test | 10 | 0.000817s | 0.000811s | 0.000805s | byte equality observed |
| vector_iterator.test | 10 | 0.000815s | 0.000793s | 0.000812s | byte equality observed |
| vector_make.test | 10 | 0.000813s | 0.000795s | 0.000800s | byte equality observed |
| vector_misc.test | 10 | 0.000829s | 0.000824s | 0.000834s | byte equality observed |
| vector_move.test | 10 | 0.000852s | 0.000818s | 0.000849s | byte equality observed |
| vector_mutate.test | 10 | 0.000839s | 0.000801s | 0.000806s | byte equality observed |
| vector_n.test | 10 | 0.000848s | 0.000840s | 0.000826s | byte equality observed |
| vector_nest.test | 10 | 0.000825s | 0.000770s | 0.000824s | byte equality observed |
| vector_tie.test | 10 | 0.000800s | 0.000781s | 0.000809s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000790s | 0.000791s | 0.000787s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000806s | 0.000824s | 0.000814s | byte equality observed |
| vector_value_at.test | 10 | 0.000810s | 0.000826s | 0.000828s | byte equality observed |
| zip.test | 10 | 0.000812s | 0.000812s | 0.000822s | byte equality observed |
| zip2.test | 10 | 0.000821s | 0.000826s | 0.000810s | byte equality observed |
| zip_ignore.test | 10 | 0.000812s | 0.000782s | 0.000837s | byte equality observed |
| zip_view.test | 10 | 0.000834s | 0.000815s | 0.000830s | byte equality observed |
| zip_view2.test | 10 | 0.000831s | 0.000788s | 0.000827s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000792s | 0.000813s | 0.000809s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
