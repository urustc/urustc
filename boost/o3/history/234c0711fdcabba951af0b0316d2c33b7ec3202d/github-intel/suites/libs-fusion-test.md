# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.286121 | 0.624690 | 0.797381 | 0.001151 | 0.000957 | 0.001124 |
| any.test | RUN | 0.275532 | 0.592365 | 0.757065 | 0.001207 | 0.001208 | 0.001144 |
| clear.test | RUN | 0.201883 | 0.562159 | 0.624588 | 0.001230 | 0.001247 | 0.001174 |
| copy.test | RUN | 0.171564 | 0.414486 | 0.510334 | 0.001341 | 0.001370 | 0.001152 |
| count.test | RUN | 0.192435 | 0.458450 | 0.555737 | 0.001368 | 0.001254 | 0.001059 |
| count_if.test | RUN | 0.181413 | 0.425865 | 0.510193 | 0.001242 | 0.001202 | 0.001096 |
| erase.test | RUN | 0.259223 | 0.746704 | 0.839304 | 0.001212 | 0.001298 | 0.001039 |
| erase_key.test | RUN | 0.251156 | 0.743528 | 0.796875 | 0.001077 | 0.001136 | 0.001148 |
| filter.test | RUN | 0.226925 | 0.630343 | 0.713550 | 0.001526 | 0.001262 | 0.001128 |
| filter_if.test | RUN | 0.258132 | 0.747730 | 0.842648 | 0.001349 | 0.001492 | 0.001188 |
| find.test | RUN | 0.215796 | 0.505019 | 0.644551 | 0.001188 | 0.001153 | 0.001056 |
| find_if.test | RUN | 0.203776 | 0.462450 | 0.588426 | 0.001068 | 0.001414 | 0.001151 |
| fold.test | RUN | 0.228121 | 0.578724 | 0.727563 | 0.001227 | 0.001369 | 0.001177 |
| for_each.test | RUN | 0.204001 | 0.536855 | 0.622194 | 0.001244 | 0.001287 | 0.001146 |
| insert.test | RUN | 0.300437 | 0.926223 | 1.030054 | 0.001276 | 0.001406 | 0.001233 |
| insert_range.test | RUN | 0.300248 | 0.937160 | 1.024225 | 0.001302 | 0.001268 | 0.001084 |
| iter_fold.test | RUN | 0.346514 | 0.872736 | 1.214089 | 0.001278 | 0.001268 | 0.001274 |
| move.test | RUN | 0.178247 | 0.426510 | 0.529701 | 0.001291 | 0.001274 | 0.001042 |
| none.test | RUN | 0.285831 | 0.603047 | 0.774810 | 0.001158 | 0.001299 | 0.001172 |
| pop_back.test | RUN | 0.280302 | 0.828674 | 0.897874 | 0.001311 | 0.001259 | 0.001132 |
| pop_front.test | RUN | 0.242242 | 0.672302 | 0.746376 | 0.001273 | 0.001198 | 0.001083 |
| push_back.test | RUN | 0.293585 | 0.951296 | 1.005682 | 0.001328 | 0.001343 | 0.001273 |
| push_front.test | RUN | 0.261704 | 0.784182 | 0.841605 | 0.001545 | 0.001244 | 0.001337 |
| remove.test | RUN | 0.288750 | 0.895291 | 1.011736 | 0.001222 | 0.001242 | 0.001075 |
| remove_if.test | RUN | 0.256672 | 0.732278 | 0.852203 | 0.001468 | 0.001350 | 0.001155 |
| replace.test | RUN | 0.252847 | 0.713216 | 0.801121 | 0.001202 | 0.001238 | 0.001235 |
| replace_if.test | RUN | 0.245217 | 0.709050 | 0.777200 | 0.001440 | 0.001255 | 0.001090 |
| reverse_fold.test | RUN | 0.372681 | 0.991687 | 1.317544 | 0.001195 | 0.001268 | 0.001259 |
| reverse_iter_fold.test | RUN | 0.384627 | 1.016620 | 1.388399 | 0.001374 | 0.001285 | 0.001174 |
| reverse.test | RUN | 0.244063 | 0.742345 | 0.800853 | 0.001220 | 0.001234 | 0.001156 |
| segmented_for_each.test | RUN | 0.414482 | 1.390659 | 1.622781 | 0.001266 | 0.001172 | 0.001053 |
| segmented_find.test | RUN | 0.255002 | 0.727188 | 0.907440 | 0.001300 | 0.001262 | 0.001175 |
| segmented_find_if.test | RUN | 0.260537 | 0.720671 | 0.903193 | 0.001242 | 0.001526 | 0.001203 |
| segmented_fold.test | RUN | 0.329294 | 0.962847 | 1.147681 | 0.001424 | 0.001366 | 0.001196 |
| transform.test | RUN | 0.258520 | 0.779689 | 0.847340 | 0.001349 | 0.001165 | 0.001254 |
| join.test | RUN | 0.191696 | 0.472787 | 0.589158 | 0.001230 | 0.001177 | 0.001136 |
| zip.test | RUN | 0.336537 | 0.871063 | 1.109988 | 0.001331 | 0.001341 | 0.001110 |
| zip2.test | RUN | 0.321302 | 0.854968 | 1.055825 | 0.001391 | 0.001206 | 0.001154 |
| zip_ignore.test | RUN | 0.243881 | 0.578330 | 0.708694 | 0.001233 | 0.001161 | 0.001158 |
| flatten.test | RUN | 0.231489 | 0.653419 | 0.727763 | 0.001310 | 0.001264 | 0.001122 |
| ticket-5490.test | COMPILE | 0.121099 | 0.275612 | 0.322267 | — | — | — |
| as_deque.test | RUN | 0.231725 | 0.611813 | 0.768905 | 0.001317 | 0.001277 | 0.001348 |
| as_list.test | RUN | 0.262284 | 0.773096 | 0.855089 | 0.001498 | 0.001286 | 0.001270 |
| as_map.test | RUN | 0.261039 | 0.750881 | 0.858638 | 0.001295 | 0.001269 | 0.001145 |
| as_map_assoc.test | RUN | 0.252454 | 0.694402 | 0.805208 | 0.001221 | 0.001232 | 0.001226 |
| as_set.test | RUN | 0.295237 | 0.870863 | 1.002688 | 0.001238 | 0.001047 | 0.001100 |
| as_vector.test | RUN | 0.266127 | 0.772506 | 0.854958 | 0.001201 | 0.001204 | 0.001293 |
| boost_tuple.test | RUN | 0.263462 | 0.769061 | 0.871776 | 0.001281 | 0.001134 | 0.001191 |
| boost_tuple_iterator.test | RUN | 0.179600 | 0.442272 | 0.511267 | 0.001250 | 0.001400 | 0.001345 |
| cons.test | RUN | 0.337771 | 0.882660 | 1.020089 | 0.001378 | 0.001144 | 0.001137 |
| convert_boost_tuple.test | RUN | 0.209107 | 0.670779 | 0.676604 | 0.001276 | 0.001358 | 0.001318 |
| convert_deque.test | RUN | 0.212111 | 0.652879 | 0.674608 | 0.001395 | 0.001290 | 0.001121 |
| convert_list.test | RUN | 0.208400 | 0.666260 | 0.682950 | 0.001094 | 0.001245 | 0.001337 |
| convert_std_pair.test | RUN | 0.218817 | 0.666788 | 0.690848 | 0.001380 | 0.001342 | 0.001228 |
| convert_std_tuple.test | RUN | 0.210599 | 0.655145 | 0.681943 | 0.001150 | 0.001238 | 0.000979 |
| convert_vector.test | RUN | 0.208128 | 0.661924 | 0.686336 | 0.001167 | 0.001131 | 0.001315 |
| filter_view.test | RUN | 0.249729 | 0.693888 | 0.792710 | 0.001244 | 0.001253 | 0.001337 |
| hash.test | RUN | 0.247737 | 0.626041 | 0.766508 | 0.001328 | 0.001173 | 0.001211 |
| io.test | RUN | 0.267948 | 0.902236 | 0.932726 | 0.001318 | 0.001386 | 0.001303 |
| iterator_range.test | RUN | 0.241702 | 0.669669 | 0.754934 | 0.001408 | 0.001263 | 0.001132 |
| joint_view.test | RUN | 0.319754 | 1.106397 | 1.165401 | 0.001326 | 0.001345 | 0.001212 |
| list_comparison.test | RUN | 0.183151 | 0.461688 | 0.544154 | 0.001244 | 0.001118 | 0.001097 |
| list_construction.test | RUN | 0.180809 | 0.432741 | 0.533181 | 0.001150 | 0.001264 | 0.001076 |
| list_copy.test | RUN | 0.271412 | 0.822967 | 0.921351 | 0.001382 | 0.001215 | 0.001157 |
| list_iterator.test | RUN | 0.178120 | 0.442731 | 0.508334 | 0.001252 | 0.001234 | 0.001073 |
| list_hash.test | RUN | 0.246793 | 0.922613 | 0.752361 | 0.001256 | 0.001165 | 0.001093 |
| list_make.test | RUN | 0.191480 | 0.501385 | 0.580292 | 0.001544 | 0.001168 | 0.001108 |
| list_misc.test | RUN | 0.242050 | 0.583640 | 0.700444 | 0.001129 | 0.001225 | 0.001045 |
| list_mutate.test | RUN | 0.168962 | 0.385587 | 0.466342 | 0.001138 | 0.001184 | 0.001231 |
| list_nest.test | RUN | 0.341089 | 1.126170 | 1.282755 | 0.001080 | 0.001056 | 0.001055 |
| list_tie.test | RUN | 0.183628 | 0.438603 | 0.518354 | 0.001370 | 0.001284 | 0.001128 |
| list_value_at.test | RUN | 0.172778 | 0.417767 | 0.505169 | 0.001254 | 0.001168 | 0.001130 |
| deque_comparison.test | RUN | 0.180011 | 0.467933 | 0.533153 | 0.001013 | 0.001170 | 0.001076 |
| deque_construction.test | RUN | 0.183994 | 0.439646 | 0.538434 | 0.001406 | 0.001316 | 0.001100 |
| deque_copy.test | RUN | 0.271475 | 0.767447 | 0.868979 | 0.001218 | 0.001196 | 0.001289 |
| deque_iterator.test | RUN | 0.180610 | 0.470909 | 0.515601 | 0.001305 | 0.001288 | 0.001135 |
| deque_hash.test | RUN | 0.251403 | 0.880121 | 0.772770 | 0.001251 | 0.001232 | 0.001092 |
| deque_is_constructible.test | COMPILE | 0.100947 | 0.204909 | 0.241945 | — | — | — |
| deque_make.test | RUN | 0.189808 | 0.475139 | 0.557250 | 0.001370 | 0.001296 | 0.001096 |
| deque_misc.test | RUN | 0.245994 | 0.563286 | 0.685009 | 0.001217 | 0.001157 | 0.001114 |
| deque_move.test | RUN | 0.188528 | 0.493479 | 0.532271 | 0.001296 | 0.001113 | 0.001143 |
| deque_mutate.test | RUN | 0.171594 | 0.382305 | 0.466127 | 0.001485 | 0.001339 | 0.001128 |
| deque_nest.test | RUN | 0.508653 | 1.815336 | 2.070985 | 0.001354 | 0.001164 | 0.001102 |
| deque_tie.test | RUN | 0.174032 | 0.414994 | 0.496575 | 0.001012 | 0.001233 | 0.001128 |
| deque_value_at.test | RUN | 0.170507 | 0.401059 | 0.500277 | 0.001111 | 0.001332 | 0.000938 |
| front_extended_deque.test | RUN | 0.251722 | 0.602575 | 0.728422 | 0.001547 | 0.001249 | 0.001132 |
| back_extended_deque.test | RUN | 0.245857 | 0.601706 | 0.718885 | 0.001435 | 0.001250 | 0.001068 |
| make_list.test | RUN | 0.193543 | 0.488615 | 0.596027 | 0.001636 | 0.001236 | 0.001222 |
| make_vector.test | RUN | 0.195933 | 0.487398 | 0.558357 | 0.001188 | 0.001226 | 0.001129 |
| map.test | RUN | 0.259954 | 0.749307 | 0.819301 | 0.001454 | 0.001284 | 0.001137 |
| map_comparison.test | RUN | 0.193087 | 0.482389 | 0.554380 | 0.001395 | 0.001365 | 0.001095 |
| map_construction.test | RUN | 0.187441 | 0.450717 | 0.546736 | 0.001252 | 0.001332 | 0.001155 |
| map_copy.test | RUN | 0.225434 | 0.588131 | 0.683469 | 0.001408 | 0.001201 | 0.001066 |
| map_misc.test | RUN | 0.241598 | 0.585166 | 0.682889 | 0.000985 | 0.001465 | 0.001101 |
| map_move.test | RUN | 0.189701 | 0.499019 | 0.546810 | 0.001144 | 0.001310 | 0.001136 |
| map_mutate.test | RUN | 0.171141 | 0.383942 | 0.471509 | 0.001265 | 0.001306 | 0.001070 |
| map_tie.test | RUN | 0.178142 | 0.396135 | 0.485431 | 0.001302 | 0.001207 | 0.001108 |
| nil.test | RUN | 0.118732 | 0.270211 | 0.324853 | 0.001342 | 0.001352 | 0.001179 |
| nview.test | RUN | 0.229206 | 0.570413 | 0.703588 | 0.001378 | 0.001296 | 0.001233 |
| reverse_view.test | RUN | 0.312124 | 0.971669 | 1.033791 | 0.001337 | 0.001313 | 0.001124 |
| segmented_iterator_range.test | RUN | 0.367964 | 1.153514 | 1.290569 | 0.001426 | 0.001299 | 0.001199 |
| set.test | RUN | 0.231997 | 0.637160 | 0.722059 | 0.001172 | 0.001212 | 0.001122 |
| single_view.test | RUN | 0.213770 | 0.596729 | 0.651881 | 0.001372 | 0.001250 | 0.001064 |
| std_pair.test | RUN | 0.271927 | 0.766803 | 0.853858 | 0.001335 | 0.001311 | 0.001093 |
| boost_array.test | RUN | 0.212852 | 0.526432 | 0.631510 | 0.001256 | 0.001324 | 0.001221 |
| array.test | RUN | 0.212068 | 0.526812 | 0.619956 | 0.001290 | 0.001119 | 0.001041 |
| std_array.test | RUN | 0.223314 | 0.513467 | 0.630811 | 0.001304 | 0.001312 | 0.001246 |
| tuple_comparison.test | RUN | 0.195993 | 0.502807 | 0.584130 | 0.001295 | 0.001298 | 0.001388 |
| tuple_construction.test | RUN | 0.201536 | 0.493954 | 0.588239 | 0.001407 | 0.001349 | 0.001171 |
| tuple_conversion.test | RUN | 0.423875 | 1.549315 | 1.957444 | 0.001236 | 0.001317 | 0.001111 |
| tuple_copy.test | RUN | 0.284130 | 0.884751 | 1.033805 | 0.001536 | 0.001249 | 0.001208 |
| tuple_element.test | RUN | 0.185209 | 0.451372 | 0.539700 | 0.001151 | 0.001342 | 0.001296 |
| tuple_make.test | RUN | 0.204840 | 0.512670 | 0.593574 | 0.001392 | 0.001334 | 0.001257 |
| tuple_misc.test | RUN | 0.251778 | 0.613899 | 0.744212 | 0.001369 | 0.001138 | 0.001024 |
| tuple_mutate.test | RUN | 0.181069 | 0.420483 | 0.566904 | 0.001360 | 0.001160 | 0.001458 |
| tuple_nest.test | RUN | 0.710327 | 3.152225 | 3.693472 | 0.001225 | 0.001232 | 0.001160 |
| tuple_hash.test | RUN | 0.258129 | 0.920023 | 0.762672 | 0.001386 | 0.001263 | 0.001115 |
| tuple_tie.test | RUN | 0.192463 | 0.454196 | 0.555777 | 0.001247 | 0.001350 | 0.001108 |
| tuple_traits__maybe_variadic.test | RUN | 0.199915 | 0.568087 | 0.606926 | 0.001170 | 0.001247 | 0.001112 |
| tuple_traits__no_variadic.test | RUN | 0.228735 | 0.585528 | 0.641383 | 0.001232 | 0.001312 | 0.001388 |
| transform_view.test | RUN | 0.300577 | 0.954036 | 1.053586 | 0.001360 | 0.001191 | 0.001134 |
| identity_view.test | RUN | 0.287227 | 0.877022 | 1.002103 | 0.000973 | 0.001342 | 0.001263 |
| vector_comparison.test | RUN | 0.181683 | 0.481079 | 0.553435 | 0.001348 | 0.001260 | 0.001108 |
| vector_construction.test | RUN | 0.189581 | 0.440494 | 0.532109 | 0.001221 | 0.001411 | 0.001288 |
| vector_conversion.test | RUN | 0.511681 | 2.062523 | 2.527026 | 0.001506 | 0.001217 | 0.001262 |
| vector_copy.test | RUN | 0.285063 | 0.878158 | 0.991586 | 0.001206 | 0.001287 | 0.001161 |
| vector_iterator.test | RUN | 0.177131 | 0.458811 | 0.544739 | 0.001341 | 0.001328 | 0.001178 |
| vector_make.test | RUN | 0.192192 | 0.482708 | 0.569084 | 0.001323 | 0.001187 | 0.001108 |
| vector_misc.test | RUN | 0.248763 | 0.589052 | 0.695678 | 0.001259 | 0.001055 | 0.001204 |
| vector_move.test | RUN | 0.185014 | 0.498128 | 0.543670 | 0.001163 | 0.001329 | 0.001166 |
| vector_mutate.test | RUN | 0.166933 | 0.390609 | 0.516293 | 0.001159 | 0.001428 | 0.001084 |
| vector_n.test | RUN | 0.208831 | 0.494407 | 0.627404 | 0.001437 | 0.001352 | 0.001217 |
| vector_nest.test | RUN | 0.757313 | 3.297877 | 3.672390 | 0.001372 | 0.001201 | 0.001252 |
| vector_hash.test | RUN | 0.249755 | 0.912306 | 0.734700 | 0.001343 | 0.001153 | 0.001124 |
| vector_tie.test | RUN | 0.178322 | 0.432654 | 0.532915 | 0.001461 | 0.001283 | 0.001072 |
| vector_traits__maybe_variadic.test | RUN | 0.188981 | 0.524459 | 0.541051 | 0.001394 | 0.001338 | 0.001107 |
| vector_traits__no_variadic.test | RUN | 0.207490 | 0.540229 | 0.566671 | 0.001282 | 0.001319 | 0.001086 |
| vector_value_at.test | RUN | 0.171568 | 0.390456 | 0.502680 | 0.001210 | 0.001234 | 0.001064 |
| zip_view.test | RUN | 0.337895 | 0.981723 | 1.253363 | 0.001216 | 0.001441 | 0.001242 |
| zip_view2.test | RUN | 0.281912 | 0.774117 | 0.990408 | 0.001193 | 0.001288 | 0.001204 |
| zip_view_ignore.test | RUN | 0.263689 | 0.688826 | 0.854558 | 0.001194 | 0.001154 | 0.001094 |
| repetitive_view.test | RUN | 0.454501 | 1.281496 | 1.630433 | 0.001208 | 0.001315 | 0.001073 |
| deduce_sequence.test | RUN | 0.221200 | 0.543675 | 0.638118 | 0.001400 | 0.001211 | 0.001110 |
| adapt_adt_named.test | RUN | 0.254941 | 0.768038 | 0.867829 | 0.001050 | 0.001264 | 0.001174 |
| adapt_adt_named_empty.test | RUN | 0.235564 | 0.620266 | 0.698993 | 0.001240 | 0.001300 | 0.001095 |
| adapt_adt.test | RUN | 0.292792 | 1.017296 | 0.998847 | 0.001325 | 0.001290 | 0.001132 |
| adapt_adt_empty.test | RUN | 0.227567 | 0.619777 | 0.699123 | 0.001618 | 0.001268 | 0.001054 |
| adapt_assoc_adt_named.test | RUN | 0.292734 | 0.807623 | 0.907227 | 0.001207 | 0.001324 | 0.001213 |
| adapt_assoc_adt_named_empty.test | RUN | 0.229433 | 0.601930 | 0.687693 | 0.001431 | 0.001284 | 0.001175 |
| adapt_assoc_adt.test | RUN | 0.303846 | 0.827718 | 0.947753 | 0.001214 | 0.001252 | 0.001177 |
| adapt_assoc_adt_empty.test | RUN | 0.228449 | 0.607240 | 0.690257 | 0.001090 | 0.001264 | 0.001229 |
| adapt_assoc_struct_named.test | RUN | 0.294818 | 0.772882 | 0.883655 | 0.001199 | 0.001415 | 0.001237 |
| adapt_assoc_struct_named_empty.test | RUN | 0.233747 | 0.621695 | 0.687756 | 0.001467 | 0.001254 | 0.001276 |
| adapt_assoc_struct.test | RUN | 0.264125 | 0.734278 | 0.817464 | 0.001159 | 0.001408 | 0.001108 |
| adapt_assoc_struct_empty.test | RUN | 0.228316 | 0.602280 | 0.679199 | 0.001301 | 0.001449 | 0.001087 |
| adapt_assoc_tpl_adt.test | RUN | 0.313268 | 0.851354 | 0.971470 | 0.001349 | 0.001332 | 0.001281 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.238927 | 0.616757 | 0.680834 | 0.001226 | 0.000960 | 0.001226 |
| adapt_assoc_tpl_struct.test | RUN | 0.255127 | 0.733178 | 0.818673 | 0.001203 | 0.001346 | 0.001109 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.224200 | 0.607452 | 0.693377 | 0.001300 | 0.001272 | 0.000930 |
| adapt_struct_named.test | RUN | 0.263804 | 0.748747 | 0.823285 | 0.001430 | 0.001295 | 0.001151 |
| adapt_struct_named_empty.test | RUN | 0.227798 | 0.607342 | 0.683298 | 0.001200 | 0.001228 | 0.001145 |
| adapt_struct.test | RUN | 0.276506 | 0.841957 | 0.926517 | 0.001229 | 0.001433 | 0.001107 |
| adapt_struct_empty.test | RUN | 0.225699 | 0.616025 | 0.694913 | 0.001488 | 0.001361 | 0.001131 |
| adapt_tpl_adt.test | RUN | 0.287421 | 0.991740 | 0.972277 | 0.001146 | 0.001324 | 0.001180 |
| adapt_tpl_adt_empty.test | RUN | 0.227713 | 0.621903 | 0.683801 | 0.001320 | 0.001316 | 0.001248 |
| adapt_tpl_struct.test | RUN | 0.238877 | 0.693594 | 0.762508 | 0.001298 | 0.001255 | 0.001282 |
| adapt_tpl_struct_empty.test | RUN | 0.224721 | 0.605584 | 0.686305 | 0.001191 | 0.001383 | 0.001141 |
| adt_attribute_proxy.test | RUN | 0.248577 | 0.602299 | 0.718354 | 0.001327 | 0.001236 | 0.001297 |
| define_struct.test | RUN | 0.307700 | 0.844449 | 0.966809 | 0.001167 | 0.001293 | 0.001121 |
| define_struct_empty.test | RUN | 0.266532 | 0.697264 | 0.787064 | 0.001201 | 0.001351 | 0.001125 |
| define_struct_move.test | RUN | 0.171406 | 0.384451 | 0.468269 | 0.001108 | 0.001268 | 0.001209 |
| define_struct_inline.test | RUN | 0.319544 | 1.009242 | 1.116765 | 0.001202 | 0.001405 | 0.001190 |
| define_struct_inline_empty.test | RUN | 0.266989 | 0.713459 | 0.798880 | 0.001098 | 0.001229 | 0.001129 |
| define_struct_inline_move.test | RUN | 0.172506 | 0.379690 | 0.480153 | 0.001202 | 0.001210 | 0.001066 |
| define_assoc_struct.test | RUN | 0.299303 | 0.805425 | 0.945215 | 0.001237 | 0.001377 | 0.001094 |
| define_assoc_struct_empty.test | RUN | 0.268848 | 0.692862 | 0.798181 | 0.001148 | 0.001238 | 0.001148 |
| define_assoc_struct_move.test | RUN | 0.168816 | 0.382999 | 0.478898 | 0.001162 | 0.001294 | 0.001153 |
| define_tpl_struct.test | RUN | 0.296687 | 0.823769 | 0.908527 | 0.001364 | 0.001266 | 0.001120 |
| define_tpl_struct_empty.test | RUN | 0.273448 | 0.697091 | 0.796351 | 0.001256 | 0.001240 | 0.001072 |
| define_tpl_struct_move.test | RUN | 0.173645 | 0.396908 | 0.468796 | 0.001232 | 0.001118 | 0.001070 |
| define_tpl_struct_inline.test | RUN | 0.308645 | 0.949655 | 1.009134 | 0.001221 | 0.001192 | 0.001162 |
| define_tpl_struct_inline_empty.test | RUN | 0.268583 | 0.707067 | 0.795581 | 0.001181 | 0.001217 | 0.001262 |
| define_tpl_struct_inline_move.test | RUN | 0.178339 | 0.379660 | 0.487871 | 0.001379 | 0.001297 | 0.001332 |
| define_assoc_tpl_struct.test | RUN | 0.297975 | 0.808656 | 0.934585 | 0.001336 | 0.001332 | 0.001272 |
| define_assoc_tpl_struct_empty.test | RUN | 0.272895 | 0.695780 | 0.795384 | 0.001349 | 0.001277 | 0.001115 |
| define_assoc_tpl_struct_move.test | RUN | 0.172978 | 0.396838 | 0.477348 | 0.001184 | 0.001326 | 0.001132 |
| std_tuple.test | RUN | 0.184915 | 0.439028 | 0.520365 | 0.001153 | 0.001226 | 0.001049 |
| std_tuple_iterator.test | RUN | 0.184067 | 0.465332 | 0.532747 | 0.001317 | 0.001176 | 0.001224 |
| ref_vector.test | RUN | 0.200562 | 0.466143 | 0.560105 | 0.001228 | 0.001259 | 0.001330 |
| flatten_view.test | RUN | 0.220302 | 0.582738 | 0.685482 | 0.001264 | 0.001296 | 0.001336 |
| github-159.test | COMPILE | 0.097927 | 0.211748 | 0.252297 | — | — | — |
| github-176.test | RUN | 0.197911 | 0.522247 | 0.581162 | 0.001374 | 0.001260 | 0.001136 |
| size.test | COMPILE | 0.169571 | 0.367077 | 0.440093 | — | — | — |
| fused.test | RUN | 0.235387 | 0.549797 | 0.673001 | 0.001178 | 0.001340 | 0.001180 |
| fused_function_object.test | RUN | 0.180418 | 0.427045 | 0.512714 | 0.001198 | 0.001236 | 0.001125 |
| fused_procedure.test | RUN | 0.230935 | 0.523472 | 0.628737 | 0.001239 | 0.001258 | 0.001206 |
| unfused.test | RUN | 0.184551 | 0.435148 | 0.521993 | 0.001257 | 0.001274 | 0.001139 |
| unfused_typed.test | RUN | 0.185495 | 0.469643 | 0.546115 | 0.001201 | 0.001384 | 0.001151 |
| make_fused.test | RUN | 0.239158 | 0.554654 | 0.683401 | 0.001220 | 0.001360 | 0.001064 |
| make_fused_function_object.test | RUN | 0.179108 | 0.414923 | 0.504959 | 0.001138 | 0.001239 | 0.001097 |
| make_fused_procedure.test | RUN | 0.229922 | 0.533683 | 0.641283 | 0.001202 | 0.001290 | 0.001269 |
| make_unfused.test | RUN | 0.180772 | 0.421815 | 0.518136 | 0.001225 | 0.001320 | 0.001199 |
| invoke.test | RUN | 0.450246 | 1.547148 | 1.772166 | 0.001338 | 0.001248 | 0.001258 |
| invoke_function_object.test | RUN | 0.226530 | 0.552943 | 0.666210 | 0.001183 | 0.001250 | 0.001115 |
| invoke_procedure.test | RUN | 0.369951 | 1.171298 | 1.307513 | 0.001296 | 0.001210 | 0.001162 |
| swap.test | RUN | 0.274891 | 0.679503 | 0.835994 | 0.001155 | 0.001278 | 0.001330 |
| is_sequence.test | COMPILE | 0.045303 | 0.096861 | 0.105989 | — | — | — |
| is_view.test | COMPILE | 0.045469 | 0.097837 | 0.104792 | — | — | — |
| pair_deque.test | COMPILE | 0.099669 | 0.220118 | 0.262300 | — | — | — |
| pair_list.test | COMPILE | 0.098051 | 0.219468 | 0.245238 | — | — | — |
| pair_map.test | COMPILE | 0.103524 | 0.224741 | 0.268444 | — | — | — |
| pair_set.test | COMPILE | 0.103513 | 0.223819 | 0.261620 | — | — | — |
| pair_vector.test | COMPILE | 0.099839 | 0.216211 | 0.252505 | — | — | — |
| pair_nest.test | COMPILE | 0.040889 | 0.088301 | 0.102387 | — | — | — |
| index_sequence.test | COMPILE | 0.034654 | 0.061391 | 0.075346 | — | — | — |
| and.test | COMPILE | 0.025705 | 0.047164 | 0.053315 | — | — | — |
| tag_of.test | COMPILE | 0.044923 | 0.089047 | 0.101620 | — | — | — |
| unused.test | COMPILE | 0.024393 | 0.059288 | 0.061222 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.035992 | 0.082962 | 0.102365 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.035166 | 0.085315 | 0.092178 | — | — | — |
| quick.test | RUN | 0.137625 | 0.314627 | 0.326743 | 0.000386 | 0.000870 | 0.000830 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.998× | 1.001×, 0.995× | 1.007× |
| clang | 1.003× | 1.008×, 0.999× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000796s | 0.000812s | 0.000796s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000804s | 0.000825s | 0.000801s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000819s | 0.000787s | 0.000804s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000791s | 0.000788s | 0.000806s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000798s | 0.000802s | 0.000825s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000829s | 0.000811s | 0.000809s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000836s | 0.000812s | 0.000850s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000813s | 0.000762s | 0.000812s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000817s | 0.000809s | 0.000823s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000808s | 0.000805s | 0.000830s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000795s | 0.000797s | 0.000844s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000814s | 0.000803s | 0.000793s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000818s | 0.000784s | 0.000816s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000821s | 0.000806s | 0.000823s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000838s | 0.000844s | 0.000840s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000812s | 0.000844s | 0.000791s | byte equality observed |
| adapt_struct.test | 10 | 0.000817s | 0.000818s | 0.000818s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000826s | 0.000854s | 0.000829s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000810s | 0.000784s | 0.000826s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000807s | 0.000816s | 0.000811s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000807s | 0.000827s | 0.000821s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000804s | 0.000813s | 0.000811s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000793s | 0.000803s | 0.000799s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000801s | 0.000779s | 0.000821s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000810s | 0.000804s | 0.000803s | byte equality observed |
| all.test | 10 | 0.000808s | 0.000787s | 0.000788s | byte equality observed |
| any.test | 10 | 0.000812s | 0.000806s | 0.000797s | byte equality observed |
| array.test | 10 | 0.000815s | 0.000794s | 0.000786s | byte equality observed |
| as_deque.test | 10 | 0.000832s | 0.000778s | 0.000822s | byte equality observed |
| as_list.test | 10 | 0.000832s | 0.000809s | 0.000825s | byte equality observed |
| as_map.test | 10 | 0.000828s | 0.000770s | 0.000797s | byte equality observed |
| as_map_assoc.test | 10 | 0.000811s | 0.000802s | 0.000798s | byte equality observed |
| as_set.test | 10 | 0.000830s | 0.000801s | 0.000817s | byte equality observed |
| as_vector.test | 10 | 0.000843s | 0.000819s | 0.000819s | byte equality observed |
| back_extended_deque.test | 10 | 0.000788s | 0.000795s | 0.000829s | byte equality observed |
| boost_array.test | 10 | 0.000791s | 0.000761s | 0.000826s | byte equality observed |
| boost_tuple.test | 10 | 0.000818s | 0.000800s | 0.000823s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000811s | 0.000779s | 0.000795s | byte equality observed |
| clear.test | 10 | 0.000821s | 0.000802s | 0.000832s | byte equality observed |
| cons.test | 10 | 0.000840s | 0.000802s | 0.000850s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000814s | 0.000788s | 0.000781s | byte equality observed |
| convert_deque.test | 10 | 0.000784s | 0.000793s | 0.000825s | byte equality observed |
| convert_list.test | 10 | 0.000783s | 0.000785s | 0.000796s | byte equality observed |
| convert_std_pair.test | 10 | 0.000798s | 0.000801s | 0.000812s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000822s | 0.000787s | 0.000788s | byte equality observed |
| convert_vector.test | 10 | 0.000814s | 0.000797s | 0.000812s | byte equality observed |
| copy.test | 10 | 0.000805s | 0.000778s | 0.000810s | byte equality observed |
| count.test | 10 | 0.000794s | 0.000789s | 0.000802s | byte equality observed |
| count_if.test | 10 | 0.000786s | 0.000762s | 0.000811s | byte equality observed |
| deduce_sequence.test | 10 | 0.000783s | 0.000806s | 0.000804s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000791s | 0.000829s | 0.000823s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000804s | 0.000822s | 0.000815s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000810s | 0.000779s | 0.000765s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000799s | 0.000792s | 0.000791s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000805s | 0.000802s | 0.000813s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000800s | 0.000794s | 0.000775s | byte equality observed |
| define_struct.test | 10 | 0.000817s | 0.000793s | 0.000811s | byte equality observed |
| define_struct_empty.test | 10 | 0.000796s | 0.000799s | 0.000784s | byte equality observed |
| define_struct_inline.test | 10 | 0.000805s | 0.000823s | 0.000815s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000800s | 0.000809s | 0.000806s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000800s | 0.000801s | 0.000803s | byte equality observed |
| define_struct_move.test | 10 | 0.000799s | 0.000762s | 0.000773s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000802s | 0.000773s | 0.000794s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000812s | 0.000778s | 0.000798s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000810s | 0.000816s | 0.000813s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000795s | 0.000799s | 0.000787s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000785s | 0.000776s | 0.000786s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000775s | 0.000781s | 0.000797s | byte equality observed |
| deque_comparison.test | 10 | 0.000786s | 0.000793s | 0.000795s | byte equality observed |
| deque_construction.test | 10 | 0.000796s | 0.000777s | 0.000812s | byte equality observed |
| deque_copy.test | 10 | 0.000790s | 0.000772s | 0.000784s | byte equality observed |
| deque_hash.test | 10 | 0.000806s | 0.000799s | 0.000798s | byte equality observed |
| deque_iterator.test | 10 | 0.000792s | 0.000774s | 0.000823s | byte equality observed |
| deque_make.test | 10 | 0.000799s | 0.000775s | 0.000823s | byte equality observed |
| deque_misc.test | 10 | 0.000799s | 0.000764s | 0.000776s | byte equality observed |
| deque_move.test | 10 | 0.000785s | 0.000803s | 0.000812s | byte equality observed |
| deque_mutate.test | 10 | 0.000791s | 0.000769s | 0.000798s | byte equality observed |
| deque_nest.test | 10 | 0.000777s | 0.000798s | 0.000778s | byte equality observed |
| deque_tie.test | 10 | 0.000775s | 0.000756s | 0.000797s | byte equality observed |
| deque_value_at.test | 10 | 0.000803s | 0.000781s | 0.000797s | byte equality observed |
| erase.test | 10 | 0.000802s | 0.000800s | 0.000831s | byte equality observed |
| erase_key.test | 10 | 0.000817s | 0.000848s | 0.000816s | byte equality observed |
| filter.test | 10 | 0.000810s | 0.000808s | 0.000819s | byte equality observed |
| filter_if.test | 10 | 0.000811s | 0.000780s | 0.000849s | byte equality observed |
| filter_view.test | 10 | 0.000845s | 0.000795s | 0.000817s | byte equality observed |
| find.test | 10 | 0.000803s | 0.000790s | 0.000816s | byte equality observed |
| find_if.test | 10 | 0.000826s | 0.000788s | 0.000830s | byte equality observed |
| flatten.test | 10 | 0.000810s | 0.000774s | 0.000824s | byte equality observed |
| flatten_view.test | 10 | 0.000798s | 0.000819s | 0.000808s | byte equality observed |
| fold.test | 10 | 0.000818s | 0.000806s | 0.000825s | byte equality observed |
| for_each.test | 10 | 0.000808s | 0.000815s | 0.000792s | byte equality observed |
| front_extended_deque.test | 10 | 0.000824s | 0.000783s | 0.000781s | byte equality observed |
| fused.test | 10 | 0.000795s | 0.000775s | 0.000790s | byte equality observed |
| fused_function_object.test | 10 | 0.000797s | 0.000785s | 0.000770s | byte equality observed |
| fused_procedure.test | 10 | 0.000792s | 0.000777s | 0.000812s | byte equality observed |
| github-176.test | 10 | 0.000817s | 0.000775s | 0.000822s | byte equality observed |
| hash.test | 10 | 0.000818s | 0.000805s | 0.000791s | byte equality observed |
| identity_view.test | 10 | 0.000809s | 0.000815s | 0.000829s | byte equality observed |
| insert.test | 10 | 0.000807s | 0.000813s | 0.000818s | byte equality observed |
| insert_range.test | 10 | 0.000821s | 0.000832s | 0.000820s | byte equality observed |
| invoke.test | 10 | 0.000767s | 0.000778s | 0.000789s | byte equality observed |
| invoke_function_object.test | 10 | 0.000782s | 0.000790s | 0.000783s | byte equality observed |
| invoke_procedure.test | 10 | 0.000771s | 0.000790s | 0.000790s | byte equality observed |
| io.test | 10 | 0.000881s | 0.000877s | 0.000876s | byte equality observed |
| iter_fold.test | 10 | 0.000782s | 0.000796s | 0.000798s | byte equality observed |
| iterator_range.test | 10 | 0.000829s | 0.000808s | 0.000802s | byte equality observed |
| join.test | 10 | 0.000772s | 0.000788s | 0.000773s | byte equality observed |
| joint_view.test | 10 | 0.000807s | 0.000821s | 0.000810s | byte equality observed |
| list_comparison.test | 10 | 0.000781s | 0.000791s | 0.000789s | byte equality observed |
| list_construction.test | 10 | 0.000791s | 0.000776s | 0.000794s | byte equality observed |
| list_copy.test | 10 | 0.000796s | 0.000756s | 0.000806s | byte equality observed |
| list_hash.test | 10 | 0.000816s | 0.000793s | 0.000812s | byte equality observed |
| list_iterator.test | 10 | 0.000803s | 0.000770s | 0.000794s | byte equality observed |
| list_make.test | 10 | 0.000786s | 0.000785s | 0.000828s | byte equality observed |
| list_misc.test | 10 | 0.000794s | 0.000820s | 0.000786s | byte equality observed |
| list_mutate.test | 10 | 0.000778s | 0.000786s | 0.000796s | byte equality observed |
| list_nest.test | 10 | 0.000792s | 0.000781s | 0.000805s | byte equality observed |
| list_tie.test | 10 | 0.000784s | 0.000773s | 0.000799s | byte equality observed |
| list_value_at.test | 10 | 0.000760s | 0.000801s | 0.000806s | byte equality observed |
| make_fused.test | 10 | 0.000781s | 0.000780s | 0.000768s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000767s | 0.000792s | 0.000786s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000768s | 0.000756s | 0.000821s | byte equality observed |
| make_list.test | 10 | 0.000799s | 0.000795s | 0.000781s | byte equality observed |
| make_unfused.test | 10 | 0.000798s | 0.000813s | 0.000800s | byte equality observed |
| make_vector.test | 10 | 0.000786s | 0.000784s | 0.000795s | byte equality observed |
| map.test | 10 | 0.000788s | 0.000783s | 0.000810s | byte equality observed |
| map_comparison.test | 10 | 0.000780s | 0.000774s | 0.000789s | byte equality observed |
| map_construction.test | 10 | 0.000777s | 0.000756s | 0.000790s | byte equality observed |
| map_copy.test | 10 | 0.000808s | 0.000777s | 0.000797s | byte equality observed |
| map_misc.test | 10 | 0.000794s | 0.000766s | 0.000786s | byte equality observed |
| map_move.test | 10 | 0.000805s | 0.000781s | 0.000781s | byte equality observed |
| map_mutate.test | 10 | 0.000818s | 0.000779s | 0.000844s | byte equality observed |
| map_tie.test | 10 | 0.000794s | 0.000809s | 0.000803s | byte equality observed |
| move.test | 10 | 0.000792s | 0.000814s | 0.000829s | byte equality observed |
| nil.test | 10 | 0.000786s | 0.000784s | 0.000821s | byte equality observed |
| none.test | 10 | 0.000800s | 0.000822s | 0.000833s | byte equality observed |
| nview.test | 10 | 0.000806s | 0.000787s | 0.000812s | byte equality observed |
| pop_back.test | 10 | 0.000817s | 0.000795s | 0.000831s | byte equality observed |
| pop_front.test | 10 | 0.000811s | 0.000820s | 0.000803s | byte equality observed |
| push_back.test | 10 | 0.000811s | 0.000816s | 0.000808s | byte equality observed |
| push_front.test | 10 | 0.000809s | 0.000788s | 0.000793s | byte equality observed |
| quick.test | 10 | 0.000362s | 0.000763s | 0.000787s | byte equality observed |
| ref_vector.test | 10 | 0.000791s | 0.000789s | 0.000797s | byte equality observed |
| remove.test | 10 | 0.000830s | 0.000807s | 0.000829s | byte equality observed |
| remove_if.test | 10 | 0.000863s | 0.000794s | 0.000861s | byte equality observed |
| repetitive_view.test | 10 | 0.000816s | 0.000794s | 0.000812s | byte equality observed |
| replace.test | 10 | 0.000827s | 0.000790s | 0.000824s | byte equality observed |
| replace_if.test | 10 | 0.000845s | 0.000811s | 0.000843s | byte equality observed |
| reverse.test | 10 | 0.000831s | 0.000792s | 0.000847s | byte equality observed |
| reverse_fold.test | 10 | 0.000824s | 0.000799s | 0.000788s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000813s | 0.000798s | 0.000804s | byte equality observed |
| reverse_view.test | 10 | 0.000831s | 0.000811s | 0.000830s | byte equality observed |
| segmented_find.test | 10 | 0.000781s | 0.000776s | 0.000808s | byte equality observed |
| segmented_find_if.test | 10 | 0.000796s | 0.000805s | 0.000805s | byte equality observed |
| segmented_fold.test | 10 | 0.000825s | 0.000824s | 0.000840s | byte equality observed |
| segmented_for_each.test | 10 | 0.000816s | 0.000792s | 0.000836s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000834s | 0.000824s | 0.000835s | byte equality observed |
| set.test | 10 | 0.000824s | 0.000834s | 0.000813s | byte equality observed |
| single_view.test | 10 | 0.000811s | 0.000807s | 0.000802s | byte equality observed |
| std_array.test | 10 | 0.000804s | 0.000754s | 0.000812s | byte equality observed |
| std_pair.test | 10 | 0.000830s | 0.000787s | 0.000802s | byte equality observed |
| std_tuple.test | 10 | 0.000827s | 0.000774s | 0.000813s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000791s | 0.000787s | 0.000808s | byte equality observed |
| swap.test | 10 | 0.000798s | 0.000810s | 0.000795s | byte equality observed |
| transform.test | 10 | 0.000820s | 0.000785s | 0.000797s | byte equality observed |
| transform_view.test | 10 | 0.000819s | 0.000817s | 0.000822s | byte equality observed |
| tuple_comparison.test | 10 | 0.000790s | 0.000801s | 0.000799s | byte equality observed |
| tuple_construction.test | 10 | 0.000774s | 0.000787s | 0.000770s | byte equality observed |
| tuple_conversion.test | 10 | 0.000794s | 0.000807s | 0.000815s | byte equality observed |
| tuple_copy.test | 10 | 0.000792s | 0.000828s | 0.000823s | byte equality observed |
| tuple_element.test | 10 | 0.000804s | 0.000817s | 0.000812s | byte equality observed |
| tuple_hash.test | 10 | 0.000777s | 0.000822s | 0.000827s | byte equality observed |
| tuple_make.test | 10 | 0.000799s | 0.000814s | 0.000832s | byte equality observed |
| tuple_misc.test | 10 | 0.000802s | 0.000794s | 0.000814s | byte equality observed |
| tuple_mutate.test | 10 | 0.000798s | 0.000774s | 0.000789s | byte equality observed |
| tuple_nest.test | 10 | 0.000805s | 0.000769s | 0.000816s | byte equality observed |
| tuple_tie.test | 10 | 0.000797s | 0.000776s | 0.000806s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000806s | 0.000787s | 0.000797s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000805s | 0.000766s | 0.000801s | byte equality observed |
| unfused.test | 10 | 0.000788s | 0.000784s | 0.000782s | byte equality observed |
| unfused_typed.test | 10 | 0.000797s | 0.000791s | 0.000808s | byte equality observed |
| vector_comparison.test | 10 | 0.000798s | 0.000785s | 0.000783s | byte equality observed |
| vector_construction.test | 10 | 0.000783s | 0.000788s | 0.000775s | byte equality observed |
| vector_conversion.test | 10 | 0.000781s | 0.000797s | 0.000802s | byte equality observed |
| vector_copy.test | 10 | 0.000795s | 0.000794s | 0.000818s | byte equality observed |
| vector_hash.test | 10 | 0.000789s | 0.000787s | 0.000780s | byte equality observed |
| vector_iterator.test | 10 | 0.000802s | 0.000793s | 0.000818s | byte equality observed |
| vector_make.test | 10 | 0.000818s | 0.000790s | 0.000811s | byte equality observed |
| vector_misc.test | 10 | 0.000794s | 0.000812s | 0.000800s | byte equality observed |
| vector_move.test | 10 | 0.000820s | 0.000816s | 0.000813s | byte equality observed |
| vector_mutate.test | 10 | 0.000794s | 0.000820s | 0.000803s | byte equality observed |
| vector_n.test | 10 | 0.000791s | 0.000801s | 0.000816s | byte equality observed |
| vector_nest.test | 10 | 0.000787s | 0.000792s | 0.000825s | byte equality observed |
| vector_tie.test | 10 | 0.000795s | 0.000800s | 0.000815s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000798s | 0.000781s | 0.000842s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000812s | 0.000794s | 0.000845s | byte equality observed |
| vector_value_at.test | 10 | 0.000833s | 0.000766s | 0.000814s | byte equality observed |
| zip.test | 10 | 0.000821s | 0.000786s | 0.000829s | byte equality observed |
| zip2.test | 10 | 0.000804s | 0.000758s | 0.000825s | byte equality observed |
| zip_ignore.test | 10 | 0.000793s | 0.000786s | 0.000837s | byte equality observed |
| zip_view.test | 10 | 0.000779s | 0.000789s | 0.000817s | byte equality observed |
| zip_view2.test | 10 | 0.000792s | 0.000787s | 0.000811s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000786s | 0.000772s | 0.000786s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
