# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.281854 | 0.636395 | 0.793950 | 0.001104 | 0.001180 | 0.001084 |
| any.test | RUN | 0.270801 | 0.603693 | 0.759526 | 0.001152 | 0.001159 | 0.001147 |
| clear.test | RUN | 0.203771 | 0.569524 | 0.629724 | 0.001218 | 0.001226 | 0.001128 |
| copy.test | RUN | 0.170710 | 0.418275 | 0.509504 | 0.001137 | 0.001505 | 0.001228 |
| count.test | RUN | 0.187251 | 0.458995 | 0.564889 | 0.001197 | 0.001330 | 0.001151 |
| count_if.test | RUN | 0.173586 | 0.422628 | 0.512388 | 0.001303 | 0.001391 | 0.001090 |
| erase.test | RUN | 0.252720 | 0.766314 | 0.863012 | 0.001144 | 0.001328 | 0.001026 |
| erase_key.test | RUN | 0.251925 | 0.764954 | 0.803180 | 0.001235 | 0.001240 | 0.001122 |
| filter.test | RUN | 0.226993 | 0.630804 | 0.732686 | 0.001184 | 0.001225 | 0.001203 |
| filter_if.test | RUN | 0.248968 | 0.748821 | 0.842704 | 0.001290 | 0.001227 | 0.001194 |
| find.test | RUN | 0.208685 | 0.515645 | 0.654409 | 0.001193 | 0.001270 | 0.001125 |
| find_if.test | RUN | 0.198547 | 0.460321 | 0.592743 | 0.001157 | 0.001276 | 0.001105 |
| fold.test | RUN | 0.225749 | 0.581460 | 0.738169 | 0.001380 | 0.001399 | 0.001126 |
| for_each.test | RUN | 0.203079 | 0.533723 | 0.619469 | 0.001210 | 0.001408 | 0.001198 |
| insert.test | RUN | 0.300491 | 0.950303 | 1.027564 | 0.001310 | 0.001100 | 0.001140 |
| insert_range.test | RUN | 0.299032 | 0.934052 | 1.041370 | 0.001164 | 0.001123 | 0.001083 |
| iter_fold.test | RUN | 0.326719 | 0.892679 | 1.217005 | 0.001186 | 0.001282 | 0.001176 |
| move.test | RUN | 0.168710 | 0.424920 | 0.540424 | 0.001176 | 0.001335 | 0.001045 |
| none.test | RUN | 0.270021 | 0.613492 | 0.782266 | 0.001133 | 0.001376 | 0.001087 |
| pop_back.test | RUN | 0.282813 | 0.841908 | 0.912910 | 0.001116 | 0.001289 | 0.001156 |
| pop_front.test | RUN | 0.231408 | 0.671587 | 0.739439 | 0.001272 | 0.001174 | 0.001028 |
| push_back.test | RUN | 0.292429 | 0.970608 | 0.986353 | 0.001286 | 0.001374 | 0.001256 |
| push_front.test | RUN | 0.260748 | 0.794740 | 0.847843 | 0.001362 | 0.001341 | 0.001156 |
| remove.test | RUN | 0.281982 | 0.895703 | 0.990510 | 0.001324 | 0.001235 | 0.001126 |
| remove_if.test | RUN | 0.253261 | 0.760438 | 0.858898 | 0.001086 | 0.001498 | 0.001160 |
| replace.test | RUN | 0.240004 | 0.741517 | 0.790154 | 0.001275 | 0.001318 | 0.001226 |
| replace_if.test | RUN | 0.244274 | 0.737964 | 0.796558 | 0.001198 | 0.001368 | 0.001087 |
| reverse_fold.test | RUN | 0.362428 | 1.008237 | 1.324249 | 0.001158 | 0.001235 | 0.001132 |
| reverse_iter_fold.test | RUN | 0.377221 | 1.061597 | 1.405796 | 0.001229 | 0.001364 | 0.001120 |
| reverse.test | RUN | 0.238681 | 0.757961 | 0.802135 | 0.001233 | 0.001460 | 0.001078 |
| segmented_for_each.test | RUN | 0.411001 | 1.451365 | 1.647164 | 0.001253 | 0.001326 | 0.001081 |
| segmented_find.test | RUN | 0.250582 | 0.750442 | 0.896724 | 0.001075 | 0.001411 | 0.001128 |
| segmented_find_if.test | RUN | 0.259677 | 0.759184 | 0.920555 | 0.001146 | 0.001170 | 0.001084 |
| segmented_fold.test | RUN | 0.319453 | 0.997604 | 1.128559 | 0.001277 | 0.001371 | 0.001120 |
| transform.test | RUN | 0.259985 | 0.798181 | 0.843181 | 0.001250 | 0.001451 | 0.001135 |
| join.test | RUN | 0.188281 | 0.475419 | 0.583082 | 0.001337 | 0.001324 | 0.001065 |
| zip.test | RUN | 0.316935 | 0.893845 | 1.113539 | 0.001112 | 0.001351 | 0.001084 |
| zip2.test | RUN | 0.312581 | 0.849406 | 1.064539 | 0.001103 | 0.001372 | 0.001095 |
| zip_ignore.test | RUN | 0.240529 | 0.595163 | 0.697700 | 0.001326 | 0.001219 | 0.001016 |
| flatten.test | RUN | 0.224000 | 0.660425 | 0.733444 | 0.001149 | 0.001596 | 0.001090 |
| ticket-5490.test | COMPILE | 0.118485 | 0.290767 | 0.323452 | — | — | — |
| as_deque.test | RUN | 0.222736 | 0.646507 | 0.780156 | 0.001042 | 0.001304 | 0.001200 |
| as_list.test | RUN | 0.257421 | 0.812883 | 0.840359 | 0.001453 | 0.001695 | 0.001104 |
| as_map.test | RUN | 0.265905 | 0.781173 | 0.855867 | 0.001159 | 0.001263 | 0.001066 |
| as_map_assoc.test | RUN | 0.247722 | 0.727942 | 0.799037 | 0.001148 | 0.001813 | 0.001061 |
| as_set.test | RUN | 0.291714 | 0.950920 | 0.993780 | 0.001296 | 0.001255 | 0.001091 |
| as_vector.test | RUN | 0.254508 | 0.837599 | 0.859434 | 0.001153 | 0.001515 | 0.001108 |
| boost_tuple.test | RUN | 0.267873 | 0.807995 | 0.869424 | 0.001093 | 0.001244 | 0.001080 |
| boost_tuple_iterator.test | RUN | 0.172813 | 0.464332 | 0.523239 | 0.001123 | 0.001474 | 0.001020 |
| cons.test | RUN | 0.319541 | 0.889930 | 1.003226 | 0.001119 | 0.001278 | 0.001036 |
| convert_boost_tuple.test | RUN | 0.198591 | 0.688448 | 0.674523 | 0.001312 | 0.001286 | 0.001200 |
| convert_deque.test | RUN | 0.202097 | 0.686243 | 0.678339 | 0.000836 | 0.001258 | 0.001098 |
| convert_list.test | RUN | 0.209316 | 0.690963 | 0.679509 | 0.001075 | 0.001045 | 0.001270 |
| convert_std_pair.test | RUN | 0.206148 | 0.683334 | 0.680766 | 0.001220 | 0.001374 | 0.001190 |
| convert_std_tuple.test | RUN | 0.204598 | 0.664461 | 0.674795 | 0.001228 | 0.001205 | 0.001120 |
| convert_vector.test | RUN | 0.210451 | 0.673388 | 0.664912 | 0.001217 | 0.001308 | 0.001009 |
| filter_view.test | RUN | 0.245665 | 0.710490 | 0.783851 | 0.001233 | 0.001239 | 0.001014 |
| hash.test | RUN | 0.246931 | 0.638904 | 0.742697 | 0.001293 | 0.001298 | 0.001151 |
| io.test | RUN | 0.276052 | 0.926554 | 0.926444 | 0.001187 | 0.001476 | 0.001361 |
| iterator_range.test | RUN | 0.236900 | 0.674852 | 0.759122 | 0.001168 | 0.001257 | 0.001169 |
| joint_view.test | RUN | 0.320515 | 1.132051 | 1.126316 | 0.001278 | 0.001311 | 0.001221 |
| list_comparison.test | RUN | 0.174225 | 0.465437 | 0.543456 | 0.001257 | 0.001124 | 0.001120 |
| list_construction.test | RUN | 0.174438 | 0.455410 | 0.535415 | 0.001198 | 0.001230 | 0.001018 |
| list_copy.test | RUN | 0.267241 | 0.837206 | 0.940149 | 0.001204 | 0.001174 | 0.001139 |
| list_iterator.test | RUN | 0.171487 | 0.449388 | 0.532025 | 0.001170 | 0.001212 | 0.001006 |
| list_hash.test | RUN | 0.234728 | 0.931292 | 0.757469 | 0.001147 | 0.001297 | 0.001024 |
| list_make.test | RUN | 0.188786 | 0.507309 | 0.571743 | 0.001244 | 0.001211 | 0.001047 |
| list_misc.test | RUN | 0.235237 | 0.577138 | 0.703617 | 0.001063 | 0.001295 | 0.001072 |
| list_mutate.test | RUN | 0.165539 | 0.401125 | 0.474914 | 0.001261 | 0.001254 | 0.001112 |
| list_nest.test | RUN | 0.331347 | 1.156891 | 1.318781 | 0.001088 | 0.001226 | 0.000964 |
| list_tie.test | RUN | 0.174350 | 0.438740 | 0.527230 | 0.001299 | 0.001361 | 0.001086 |
| list_value_at.test | RUN | 0.164534 | 0.434495 | 0.498321 | 0.001276 | 0.001176 | 0.001049 |
| deque_comparison.test | RUN | 0.175007 | 0.467447 | 0.537236 | 0.001125 | 0.001212 | 0.001041 |
| deque_construction.test | RUN | 0.173700 | 0.441530 | 0.569167 | 0.001200 | 0.001248 | 0.000996 |
| deque_copy.test | RUN | 0.253476 | 0.780296 | 0.865365 | 0.001124 | 0.001257 | 0.001276 |
| deque_iterator.test | RUN | 0.171904 | 0.476194 | 0.539912 | 0.001138 | 0.001181 | 0.001314 |
| deque_hash.test | RUN | 0.240534 | 0.911328 | 0.757553 | 0.001120 | 0.001399 | 0.001176 |
| deque_is_constructible.test | COMPILE | 0.091889 | 0.202313 | 0.241479 | — | — | — |
| deque_make.test | RUN | 0.177314 | 0.470544 | 0.572426 | 0.001247 | 0.001258 | 0.001224 |
| deque_misc.test | RUN | 0.232679 | 0.569616 | 0.701016 | 0.001133 | 0.001364 | 0.001058 |
| deque_move.test | RUN | 0.183385 | 0.499846 | 0.546563 | 0.001122 | 0.001283 | 0.001129 |
| deque_mutate.test | RUN | 0.160244 | 0.396472 | 0.462872 | 0.001204 | 0.001253 | 0.001044 |
| deque_nest.test | RUN | 0.469860 | 1.856137 | 2.061388 | 0.001170 | 0.001076 | 0.000997 |
| deque_tie.test | RUN | 0.165733 | 0.419894 | 0.503429 | 0.001248 | 0.001253 | 0.001083 |
| deque_value_at.test | RUN | 0.163443 | 0.411007 | 0.480993 | 0.001091 | 0.001192 | 0.001017 |
| front_extended_deque.test | RUN | 0.242814 | 0.608351 | 0.731217 | 0.001149 | 0.001196 | 0.001064 |
| back_extended_deque.test | RUN | 0.235603 | 0.600294 | 0.727247 | 0.001049 | 0.001144 | 0.001117 |
| make_list.test | RUN | 0.184223 | 0.487866 | 0.583837 | 0.001306 | 0.001143 | 0.001149 |
| make_vector.test | RUN | 0.179612 | 0.496118 | 0.557729 | 0.000869 | 0.001172 | 0.001025 |
| map.test | RUN | 0.270555 | 0.763047 | 0.822024 | 0.001312 | 0.001381 | 0.001102 |
| map_comparison.test | RUN | 0.174419 | 0.483272 | 0.534115 | 0.001153 | 0.001145 | 0.001155 |
| map_construction.test | RUN | 0.181520 | 0.468031 | 0.554128 | 0.001183 | 0.001425 | 0.000979 |
| map_copy.test | RUN | 0.216418 | 0.591261 | 0.669357 | 0.001153 | 0.001249 | 0.001056 |
| map_misc.test | RUN | 0.233600 | 0.589171 | 0.679222 | 0.001159 | 0.001159 | 0.001064 |
| map_move.test | RUN | 0.181404 | 0.508963 | 0.544571 | 0.001268 | 0.001259 | 0.001063 |
| map_mutate.test | RUN | 0.158287 | 0.398870 | 0.478197 | 0.000890 | 0.001424 | 0.001132 |
| map_tie.test | RUN | 0.166909 | 0.403099 | 0.474058 | 0.000945 | 0.001309 | 0.001042 |
| nil.test | RUN | 0.112516 | 0.280619 | 0.334248 | 0.001145 | 0.001240 | 0.001082 |
| nview.test | RUN | 0.229646 | 0.584273 | 0.704374 | 0.001137 | 0.001260 | 0.001267 |
| reverse_view.test | RUN | 0.316614 | 0.992340 | 1.029056 | 0.001215 | 0.001216 | 0.001135 |
| segmented_iterator_range.test | RUN | 0.345972 | 1.159467 | 1.272212 | 0.001211 | 0.001423 | 0.001109 |
| set.test | RUN | 0.216666 | 0.652331 | 0.721678 | 0.001108 | 0.001330 | 0.001080 |
| single_view.test | RUN | 0.214505 | 0.599636 | 0.644829 | 0.001183 | 0.001308 | 0.000980 |
| std_pair.test | RUN | 0.264890 | 0.789337 | 0.857991 | 0.001157 | 0.001320 | 0.001077 |
| boost_array.test | RUN | 0.211370 | 0.524733 | 0.615136 | 0.001073 | 0.001216 | 0.001120 |
| array.test | RUN | 0.212000 | 0.531665 | 0.614063 | 0.001153 | 0.001228 | 0.001003 |
| std_array.test | RUN | 0.207527 | 0.528241 | 0.628640 | 0.001098 | 0.001176 | 0.001052 |
| tuple_comparison.test | RUN | 0.189509 | 0.489866 | 0.573883 | 0.001224 | 0.001246 | 0.001140 |
| tuple_construction.test | RUN | 0.190829 | 0.492366 | 0.574939 | 0.001076 | 0.001230 | 0.001071 |
| tuple_conversion.test | RUN | 0.407185 | 1.556521 | 1.916127 | 0.001031 | 0.001132 | 0.001095 |
| tuple_copy.test | RUN | 0.280238 | 0.885214 | 1.017370 | 0.001138 | 0.001057 | 0.001018 |
| tuple_element.test | RUN | 0.174220 | 0.445376 | 0.557407 | 0.000948 | 0.001240 | 0.001089 |
| tuple_make.test | RUN | 0.193726 | 0.518322 | 0.594589 | 0.000988 | 0.001222 | 0.001137 |
| tuple_misc.test | RUN | 0.250867 | 0.629321 | 0.745732 | 0.001200 | 0.001421 | 0.001020 |
| tuple_mutate.test | RUN | 0.169395 | 0.430185 | 0.522549 | 0.001341 | 0.001288 | 0.001088 |
| tuple_nest.test | RUN | 0.667409 | 3.230100 | 3.613011 | 0.001116 | 0.001264 | 0.001051 |
| tuple_hash.test | RUN | 0.253300 | 0.926587 | 0.784173 | 0.001262 | 0.001229 | 0.001041 |
| tuple_tie.test | RUN | 0.184324 | 0.459427 | 0.556134 | 0.001257 | 0.001126 | 0.001126 |
| tuple_traits__maybe_variadic.test | RUN | 0.201368 | 0.571599 | 0.588370 | 0.001122 | 0.001465 | 0.000999 |
| tuple_traits__no_variadic.test | RUN | 0.220685 | 0.588774 | 0.629289 | 0.001129 | 0.001361 | 0.001153 |
| transform_view.test | RUN | 0.309204 | 0.971468 | 1.041228 | 0.001435 | 0.001420 | 0.001109 |
| identity_view.test | RUN | 0.288163 | 0.888942 | 0.970860 | 0.001124 | 0.001250 | 0.001077 |
| vector_comparison.test | RUN | 0.175950 | 0.486408 | 0.551999 | 0.001300 | 0.001162 | 0.001036 |
| vector_construction.test | RUN | 0.181453 | 0.456517 | 0.577464 | 0.001124 | 0.001156 | 0.001311 |
| vector_conversion.test | RUN | 0.490588 | 2.097091 | 2.453790 | 0.001232 | 0.001313 | 0.001033 |
| vector_copy.test | RUN | 0.270053 | 0.901363 | 1.008892 | 0.001104 | 0.001377 | 0.001113 |
| vector_iterator.test | RUN | 0.178763 | 0.464106 | 0.505261 | 0.001404 | 0.001293 | 0.001034 |
| vector_make.test | RUN | 0.186506 | 0.492371 | 0.551590 | 0.001274 | 0.001208 | 0.001013 |
| vector_misc.test | RUN | 0.237564 | 0.620183 | 0.676943 | 0.001063 | 0.001401 | 0.001048 |
| vector_move.test | RUN | 0.183212 | 0.492895 | 0.574001 | 0.001167 | 0.001261 | 0.001234 |
| vector_mutate.test | RUN | 0.166175 | 0.404303 | 0.466428 | 0.001115 | 0.001220 | 0.001033 |
| vector_n.test | RUN | 0.203368 | 0.506069 | 0.620599 | 0.001239 | 0.001342 | 0.001111 |
| vector_nest.test | RUN | 0.704589 | 3.408791 | 3.659901 | 0.001134 | 0.001268 | 0.001032 |
| vector_hash.test | RUN | 0.240457 | 0.903431 | 0.725376 | 0.001197 | 0.001249 | 0.001126 |
| vector_tie.test | RUN | 0.175661 | 0.423697 | 0.530486 | 0.001328 | 0.001320 | 0.001063 |
| vector_traits__maybe_variadic.test | RUN | 0.178623 | 0.533152 | 0.529001 | 0.001144 | 0.001302 | 0.001198 |
| vector_traits__no_variadic.test | RUN | 0.207674 | 0.551295 | 0.562306 | 0.000814 | 0.001163 | 0.001126 |
| vector_value_at.test | RUN | 0.171245 | 0.417866 | 0.501327 | 0.000927 | 0.001138 | 0.001120 |
| zip_view.test | RUN | 0.338694 | 0.988459 | 1.224069 | 0.001429 | 0.001204 | 0.001087 |
| zip_view2.test | RUN | 0.281464 | 0.763336 | 0.945633 | 0.001074 | 0.001246 | 0.001046 |
| zip_view_ignore.test | RUN | 0.253241 | 0.688843 | 0.885581 | 0.001264 | 0.001046 | 0.001118 |
| repetitive_view.test | RUN | 0.430612 | 1.281921 | 1.604090 | 0.001207 | 0.001326 | 0.001064 |
| deduce_sequence.test | RUN | 0.210873 | 0.547908 | 0.634364 | 0.001094 | 0.001169 | 0.001114 |
| adapt_adt_named.test | RUN | 0.260197 | 0.782059 | 0.875136 | 0.001073 | 0.001275 | 0.001150 |
| adapt_adt_named_empty.test | RUN | 0.224929 | 0.624797 | 0.700791 | 0.001111 | 0.001234 | 0.001118 |
| adapt_adt.test | RUN | 0.298822 | 1.045627 | 1.000870 | 0.001230 | 0.001281 | 0.001052 |
| adapt_adt_empty.test | RUN | 0.220761 | 0.619203 | 0.690282 | 0.001169 | 0.001281 | 0.001048 |
| adapt_assoc_adt_named.test | RUN | 0.290409 | 0.810010 | 0.906455 | 0.001182 | 0.001214 | 0.001113 |
| adapt_assoc_adt_named_empty.test | RUN | 0.223647 | 0.636995 | 0.687708 | 0.001155 | 0.001445 | 0.001306 |
| adapt_assoc_adt.test | RUN | 0.296415 | 0.850235 | 0.936930 | 0.001123 | 0.001236 | 0.001045 |
| adapt_assoc_adt_empty.test | RUN | 0.217937 | 0.616592 | 0.689056 | 0.001073 | 0.001300 | 0.001065 |
| adapt_assoc_struct_named.test | RUN | 0.282551 | 0.804083 | 0.872009 | 0.001037 | 0.001335 | 0.001119 |
| adapt_assoc_struct_named_empty.test | RUN | 0.226571 | 0.617249 | 0.680753 | 0.001120 | 0.001270 | 0.001115 |
| adapt_assoc_struct.test | RUN | 0.251216 | 0.749790 | 0.830673 | 0.001285 | 0.001246 | 0.001020 |
| adapt_assoc_struct_empty.test | RUN | 0.218273 | 0.618570 | 0.685281 | 0.001103 | 0.001326 | 0.001047 |
| adapt_assoc_tpl_adt.test | RUN | 0.300271 | 0.859749 | 0.977273 | 0.001073 | 0.001356 | 0.001337 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.223032 | 0.628725 | 0.683791 | 0.001221 | 0.001272 | 0.001135 |
| adapt_assoc_tpl_struct.test | RUN | 0.248739 | 0.737957 | 0.816674 | 0.001169 | 0.001268 | 0.001122 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.220408 | 0.628978 | 0.689110 | 0.001226 | 0.001336 | 0.001073 |
| adapt_struct_named.test | RUN | 0.246700 | 0.773667 | 0.822381 | 0.001145 | 0.001372 | 0.001180 |
| adapt_struct_named_empty.test | RUN | 0.219342 | 0.618572 | 0.693020 | 0.001103 | 0.001427 | 0.001171 |
| adapt_struct.test | RUN | 0.272291 | 0.881726 | 0.924363 | 0.001131 | 0.001350 | 0.001198 |
| adapt_struct_empty.test | RUN | 0.219727 | 0.620314 | 0.694485 | 0.001309 | 0.001444 | 0.001101 |
| adapt_tpl_adt.test | RUN | 0.292544 | 1.007811 | 0.975595 | 0.001074 | 0.001265 | 0.001055 |
| adapt_tpl_adt_empty.test | RUN | 0.221807 | 0.637040 | 0.695617 | 0.001301 | 0.001358 | 0.001279 |
| adapt_tpl_struct.test | RUN | 0.231041 | 0.704592 | 0.767350 | 0.001116 | 0.001277 | 0.001011 |
| adapt_tpl_struct_empty.test | RUN | 0.220189 | 0.621986 | 0.692689 | 0.001058 | 0.001272 | 0.001052 |
| adt_attribute_proxy.test | RUN | 0.239280 | 0.618969 | 0.729062 | 0.001190 | 0.001360 | 0.001097 |
| define_struct.test | RUN | 0.301461 | 0.870905 | 0.975295 | 0.001136 | 0.001245 | 0.001073 |
| define_struct_empty.test | RUN | 0.258835 | 0.714148 | 0.782006 | 0.001132 | 0.001431 | 0.001069 |
| define_struct_move.test | RUN | 0.165332 | 0.398788 | 0.457617 | 0.001178 | 0.001285 | 0.001083 |
| define_struct_inline.test | RUN | 0.316408 | 1.029714 | 1.108493 | 0.001448 | 0.001199 | 0.001210 |
| define_struct_inline_empty.test | RUN | 0.263922 | 0.700531 | 0.782758 | 0.001228 | 0.001198 | 0.001025 |
| define_struct_inline_move.test | RUN | 0.169476 | 0.402287 | 0.468491 | 0.001167 | 0.001133 | 0.001017 |
| define_assoc_struct.test | RUN | 0.291581 | 0.821305 | 0.932990 | 0.001147 | 0.001506 | 0.001115 |
| define_assoc_struct_empty.test | RUN | 0.257976 | 0.711373 | 0.800139 | 0.001084 | 0.001288 | 0.001100 |
| define_assoc_struct_move.test | RUN | 0.166108 | 0.382158 | 0.457478 | 0.001095 | 0.001246 | 0.001017 |
| define_tpl_struct.test | RUN | 0.288371 | 0.826009 | 0.913164 | 0.001109 | 0.001289 | 0.001038 |
| define_tpl_struct_empty.test | RUN | 0.261510 | 0.717421 | 0.790243 | 0.001284 | 0.001320 | 0.000970 |
| define_tpl_struct_move.test | RUN | 0.165793 | 0.395323 | 0.471231 | 0.001216 | 0.001294 | 0.000975 |
| define_tpl_struct_inline.test | RUN | 0.302869 | 0.971544 | 1.010909 | 0.001268 | 0.001326 | 0.001096 |
| define_tpl_struct_inline_empty.test | RUN | 0.267219 | 0.704541 | 0.792480 | 0.001178 | 0.001203 | 0.001151 |
| define_tpl_struct_inline_move.test | RUN | 0.167364 | 0.399186 | 0.475371 | 0.001100 | 0.001330 | 0.001159 |
| define_assoc_tpl_struct.test | RUN | 0.288859 | 0.843506 | 0.941096 | 0.001219 | 0.001418 | 0.001148 |
| define_assoc_tpl_struct_empty.test | RUN | 0.265892 | 0.706218 | 0.797587 | 0.001190 | 0.001191 | 0.001039 |
| define_assoc_tpl_struct_move.test | RUN | 0.163822 | 0.400954 | 0.475388 | 0.001160 | 0.001295 | 0.001035 |
| std_tuple.test | RUN | 0.179418 | 0.457486 | 0.528687 | 0.001100 | 0.001382 | 0.000998 |
| std_tuple_iterator.test | RUN | 0.167983 | 0.471737 | 0.528745 | 0.001115 | 0.001383 | 0.001080 |
| ref_vector.test | RUN | 0.194566 | 0.487290 | 0.568204 | 0.001070 | 0.001255 | 0.001097 |
| flatten_view.test | RUN | 0.207600 | 0.605660 | 0.675502 | 0.001201 | 0.001219 | 0.001109 |
| github-159.test | COMPILE | 0.091279 | 0.213608 | 0.244921 | — | — | — |
| github-176.test | RUN | 0.193429 | 0.539585 | 0.565269 | 0.001138 | 0.001318 | 0.000994 |
| size.test | COMPILE | 0.163797 | 0.364253 | 0.442009 | — | — | — |
| fused.test | RUN | 0.227586 | 0.559512 | 0.664421 | 0.001174 | 0.001233 | 0.001022 |
| fused_function_object.test | RUN | 0.170786 | 0.419758 | 0.502232 | 0.001156 | 0.001138 | 0.001015 |
| fused_procedure.test | RUN | 0.216794 | 0.538818 | 0.626657 | 0.001165 | 0.001192 | 0.001006 |
| unfused.test | RUN | 0.175185 | 0.436807 | 0.506468 | 0.001087 | 0.001313 | 0.000990 |
| unfused_typed.test | RUN | 0.178934 | 0.470072 | 0.546802 | 0.001244 | 0.001368 | 0.001225 |
| make_fused.test | RUN | 0.228190 | 0.562420 | 0.661037 | 0.001169 | 0.001220 | 0.000942 |
| make_fused_function_object.test | RUN | 0.172138 | 0.431330 | 0.504661 | 0.001147 | 0.001163 | 0.000900 |
| make_fused_procedure.test | RUN | 0.217692 | 0.538080 | 0.622567 | 0.001187 | 0.001252 | 0.001073 |
| make_unfused.test | RUN | 0.173793 | 0.428357 | 0.514962 | 0.001093 | 0.001171 | 0.001003 |
| invoke.test | RUN | 0.437708 | 1.600151 | 1.762644 | 0.001200 | 0.001252 | 0.001043 |
| invoke_function_object.test | RUN | 0.214974 | 0.558385 | 0.650901 | 0.001248 | 0.001342 | 0.001088 |
| invoke_procedure.test | RUN | 0.351197 | 1.175820 | 1.324021 | 0.001214 | 0.001566 | 0.000970 |
| swap.test | RUN | 0.269979 | 0.721239 | 0.839057 | 0.001240 | 0.001305 | 0.001115 |
| is_sequence.test | COMPILE | 0.043848 | 0.099125 | 0.103478 | — | — | — |
| is_view.test | COMPILE | 0.042315 | 0.096829 | 0.102263 | — | — | — |
| pair_deque.test | COMPILE | 0.095767 | 0.227112 | 0.268517 | — | — | — |
| pair_list.test | COMPILE | 0.090935 | 0.221034 | 0.266503 | — | — | — |
| pair_map.test | COMPILE | 0.096324 | 0.225442 | 0.254841 | — | — | — |
| pair_set.test | COMPILE | 0.095058 | 0.227353 | 0.253606 | — | — | — |
| pair_vector.test | COMPILE | 0.095125 | 0.219507 | 0.246442 | — | — | — |
| pair_nest.test | COMPILE | 0.038821 | 0.089661 | 0.095265 | — | — | — |
| index_sequence.test | COMPILE | 0.031513 | 0.060809 | 0.070055 | — | — | — |
| and.test | COMPILE | 0.023826 | 0.047496 | 0.049630 | — | — | — |
| tag_of.test | COMPILE | 0.042762 | 0.095253 | 0.095130 | — | — | — |
| unused.test | COMPILE | 0.022539 | 0.060795 | 0.059048 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.038091 | 0.097208 | 0.088205 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.031393 | 0.090861 | 0.088673 | — | — | — |
| quick.test | RUN | 0.122384 | 0.309057 | 0.321131 | 0.000359 | 0.000915 | 0.000763 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.005×, 0.998× | 1.000× |
| clang | 0.995× | 0.996×, 0.995× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.000816s | 0.000823s | 0.000817s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.000804s | 0.000839s | 0.000792s | byte equality observed |
| adapt_adt_named.test | 10 | 0.000804s | 0.000828s | 0.000804s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.000797s | 0.000772s | 0.000804s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.000812s | 0.000805s | 0.000800s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.000818s | 0.000783s | 0.000789s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.000790s | 0.000798s | 0.000816s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.000816s | 0.000820s | 0.000805s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.000798s | 0.000813s | 0.000808s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.000801s | 0.000801s | 0.000795s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.000821s | 0.000807s | 0.000800s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.000817s | 0.000789s | 0.000812s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.000830s | 0.000788s | 0.000833s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.000821s | 0.000804s | 0.000818s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.000828s | 0.000822s | 0.000822s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.000816s | 0.000830s | 0.000791s | byte equality observed |
| adapt_struct.test | 10 | 0.000822s | 0.000832s | 0.000838s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.000818s | 0.000831s | 0.000798s | byte equality observed |
| adapt_struct_named.test | 10 | 0.000833s | 0.000787s | 0.000835s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.000821s | 0.000806s | 0.000820s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.000828s | 0.000830s | 0.000800s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.000826s | 0.000823s | 0.000794s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.000823s | 0.000834s | 0.000786s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.000794s | 0.000813s | 0.000797s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.000778s | 0.000814s | 0.000806s | byte equality observed |
| all.test | 10 | 0.000775s | 0.000794s | 0.000772s | byte equality observed |
| any.test | 10 | 0.000801s | 0.000839s | 0.000766s | byte equality observed |
| array.test | 10 | 0.000798s | 0.000845s | 0.000801s | byte equality observed |
| as_deque.test | 10 | 0.000793s | 0.000783s | 0.000775s | byte equality observed |
| as_list.test | 10 | 0.000821s | 0.000802s | 0.000821s | byte equality observed |
| as_map.test | 10 | 0.000815s | 0.000821s | 0.000822s | byte equality observed |
| as_map_assoc.test | 10 | 0.000825s | 0.000826s | 0.000828s | byte equality observed |
| as_set.test | 10 | 0.000808s | 0.000822s | 0.000794s | byte equality observed |
| as_vector.test | 10 | 0.000819s | 0.000808s | 0.000818s | byte equality observed |
| back_extended_deque.test | 10 | 0.000784s | 0.000783s | 0.000805s | byte equality observed |
| boost_array.test | 10 | 0.000792s | 0.000755s | 0.000772s | byte equality observed |
| boost_tuple.test | 10 | 0.000825s | 0.000797s | 0.000799s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.000813s | 0.000769s | 0.000819s | byte equality observed |
| clear.test | 10 | 0.000806s | 0.000803s | 0.000817s | byte equality observed |
| cons.test | 10 | 0.000798s | 0.000810s | 0.000807s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.000801s | 0.000817s | 0.000781s | byte equality observed |
| convert_deque.test | 10 | 0.000807s | 0.000819s | 0.000789s | byte equality observed |
| convert_list.test | 10 | 0.000835s | 0.000809s | 0.000793s | byte equality observed |
| convert_std_pair.test | 10 | 0.000825s | 0.000779s | 0.000783s | byte equality observed |
| convert_std_tuple.test | 10 | 0.000808s | 0.000798s | 0.000800s | byte equality observed |
| convert_vector.test | 10 | 0.000795s | 0.000786s | 0.000808s | byte equality observed |
| copy.test | 10 | 0.000828s | 0.000781s | 0.000826s | byte equality observed |
| count.test | 10 | 0.000815s | 0.000774s | 0.000818s | byte equality observed |
| count_if.test | 10 | 0.000786s | 0.000764s | 0.000813s | byte equality observed |
| deduce_sequence.test | 10 | 0.000791s | 0.000788s | 0.000837s | byte equality observed |
| define_assoc_struct.test | 10 | 0.000817s | 0.000829s | 0.000844s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.000805s | 0.000818s | 0.000796s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.000785s | 0.000782s | 0.000838s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.000811s | 0.000845s | 0.000823s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.000812s | 0.000791s | 0.000813s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.000798s | 0.000805s | 0.000804s | byte equality observed |
| define_struct.test | 10 | 0.000812s | 0.000806s | 0.000820s | byte equality observed |
| define_struct_empty.test | 10 | 0.000807s | 0.000818s | 0.000788s | byte equality observed |
| define_struct_inline.test | 10 | 0.000828s | 0.000799s | 0.000833s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.000826s | 0.000804s | 0.000851s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.000786s | 0.000798s | 0.000793s | byte equality observed |
| define_struct_move.test | 10 | 0.000788s | 0.000820s | 0.000776s | byte equality observed |
| define_tpl_struct.test | 10 | 0.000814s | 0.000830s | 0.000811s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.000821s | 0.000812s | 0.000796s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.000822s | 0.000816s | 0.000816s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.000822s | 0.000832s | 0.000795s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.000784s | 0.000818s | 0.000802s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.000787s | 0.000818s | 0.000803s | byte equality observed |
| deque_comparison.test | 10 | 0.000788s | 0.000822s | 0.000810s | byte equality observed |
| deque_construction.test | 10 | 0.000797s | 0.000792s | 0.000821s | byte equality observed |
| deque_copy.test | 10 | 0.000797s | 0.000816s | 0.000811s | byte equality observed |
| deque_hash.test | 10 | 0.000801s | 0.000808s | 0.000797s | byte equality observed |
| deque_iterator.test | 10 | 0.000796s | 0.000818s | 0.000799s | byte equality observed |
| deque_make.test | 10 | 0.000782s | 0.000806s | 0.000807s | byte equality observed |
| deque_misc.test | 10 | 0.000791s | 0.000803s | 0.000798s | byte equality observed |
| deque_move.test | 10 | 0.000783s | 0.000818s | 0.000795s | byte equality observed |
| deque_mutate.test | 10 | 0.000788s | 0.000791s | 0.000803s | byte equality observed |
| deque_nest.test | 10 | 0.000797s | 0.000788s | 0.000779s | byte equality observed |
| deque_tie.test | 10 | 0.000799s | 0.000794s | 0.000807s | byte equality observed |
| deque_value_at.test | 10 | 0.000795s | 0.000795s | 0.000773s | byte equality observed |
| erase.test | 10 | 0.000823s | 0.000831s | 0.000794s | byte equality observed |
| erase_key.test | 10 | 0.000863s | 0.000833s | 0.000820s | byte equality observed |
| filter.test | 10 | 0.000835s | 0.000807s | 0.000814s | byte equality observed |
| filter_if.test | 10 | 0.000836s | 0.000841s | 0.000798s | byte equality observed |
| filter_view.test | 10 | 0.000839s | 0.000848s | 0.000802s | byte equality observed |
| find.test | 10 | 0.000810s | 0.000807s | 0.000792s | byte equality observed |
| find_if.test | 10 | 0.000816s | 0.000851s | 0.000800s | byte equality observed |
| flatten.test | 10 | 0.000832s | 0.000791s | 0.000814s | byte equality observed |
| flatten_view.test | 10 | 0.000828s | 0.000802s | 0.000798s | byte equality observed |
| fold.test | 10 | 0.000826s | 0.000830s | 0.000810s | byte equality observed |
| for_each.test | 10 | 0.000815s | 0.000796s | 0.000854s | byte equality observed |
| front_extended_deque.test | 10 | 0.000820s | 0.000830s | 0.000806s | byte equality observed |
| fused.test | 10 | 0.000805s | 0.000835s | 0.000808s | byte equality observed |
| fused_function_object.test | 10 | 0.000824s | 0.000811s | 0.000796s | byte equality observed |
| fused_procedure.test | 10 | 0.000812s | 0.000811s | 0.000776s | byte equality observed |
| github-176.test | 10 | 0.000828s | 0.000797s | 0.000764s | byte equality observed |
| hash.test | 10 | 0.000835s | 0.000798s | 0.000801s | byte equality observed |
| identity_view.test | 10 | 0.000820s | 0.000788s | 0.000822s | byte equality observed |
| insert.test | 10 | 0.000820s | 0.000794s | 0.000835s | byte equality observed |
| insert_range.test | 10 | 0.000806s | 0.000796s | 0.000801s | byte equality observed |
| invoke.test | 10 | 0.000810s | 0.000835s | 0.000820s | byte equality observed |
| invoke_function_object.test | 10 | 0.000811s | 0.000795s | 0.000831s | byte equality observed |
| invoke_procedure.test | 10 | 0.000813s | 0.000833s | 0.000807s | byte equality observed |
| io.test | 10 | 0.000886s | 0.000886s | 0.000880s | byte equality observed |
| iter_fold.test | 10 | 0.000793s | 0.000809s | 0.000786s | byte equality observed |
| iterator_range.test | 10 | 0.000809s | 0.000805s | 0.000836s | byte equality observed |
| join.test | 10 | 0.000805s | 0.000789s | 0.000804s | byte equality observed |
| joint_view.test | 10 | 0.000828s | 0.000819s | 0.000813s | byte equality observed |
| list_comparison.test | 10 | 0.000788s | 0.000804s | 0.000791s | byte equality observed |
| list_construction.test | 10 | 0.000794s | 0.000817s | 0.000788s | byte equality observed |
| list_copy.test | 10 | 0.000807s | 0.000828s | 0.000771s | byte equality observed |
| list_hash.test | 10 | 0.000785s | 0.000820s | 0.000814s | byte equality observed |
| list_iterator.test | 10 | 0.000771s | 0.000775s | 0.000823s | byte equality observed |
| list_make.test | 10 | 0.000793s | 0.000815s | 0.000786s | byte equality observed |
| list_misc.test | 10 | 0.000807s | 0.000785s | 0.000768s | byte equality observed |
| list_mutate.test | 10 | 0.000795s | 0.000794s | 0.000810s | byte equality observed |
| list_nest.test | 10 | 0.000789s | 0.000794s | 0.000770s | byte equality observed |
| list_tie.test | 10 | 0.000785s | 0.000827s | 0.000788s | byte equality observed |
| list_value_at.test | 10 | 0.000780s | 0.000831s | 0.000769s | byte equality observed |
| make_fused.test | 10 | 0.000775s | 0.000834s | 0.000780s | byte equality observed |
| make_fused_function_object.test | 10 | 0.000776s | 0.000849s | 0.000793s | byte equality observed |
| make_fused_procedure.test | 10 | 0.000786s | 0.000781s | 0.000803s | byte equality observed |
| make_list.test | 10 | 0.000803s | 0.000797s | 0.000796s | byte equality observed |
| make_unfused.test | 10 | 0.000790s | 0.000793s | 0.000807s | byte equality observed |
| make_vector.test | 10 | 0.000805s | 0.000814s | 0.000793s | byte equality observed |
| map.test | 10 | 0.000794s | 0.000803s | 0.000814s | byte equality observed |
| map_comparison.test | 10 | 0.000804s | 0.000790s | 0.000799s | byte equality observed |
| map_construction.test | 10 | 0.000807s | 0.000820s | 0.000805s | byte equality observed |
| map_copy.test | 10 | 0.000776s | 0.000780s | 0.000812s | byte equality observed |
| map_misc.test | 10 | 0.000804s | 0.000816s | 0.000783s | byte equality observed |
| map_move.test | 10 | 0.000788s | 0.000828s | 0.000793s | byte equality observed |
| map_mutate.test | 10 | 0.000807s | 0.000817s | 0.000764s | byte equality observed |
| map_tie.test | 10 | 0.000810s | 0.000813s | 0.000782s | byte equality observed |
| move.test | 10 | 0.000812s | 0.000773s | 0.000776s | byte equality observed |
| nil.test | 10 | 0.000804s | 0.000790s | 0.000786s | byte equality observed |
| none.test | 10 | 0.000775s | 0.000804s | 0.000763s | byte equality observed |
| nview.test | 10 | 0.000801s | 0.000787s | 0.000789s | byte equality observed |
| pop_back.test | 10 | 0.000855s | 0.000836s | 0.000791s | byte equality observed |
| pop_front.test | 10 | 0.000850s | 0.000803s | 0.000794s | byte equality observed |
| push_back.test | 10 | 0.000824s | 0.000816s | 0.000822s | byte equality observed |
| push_front.test | 10 | 0.000819s | 0.000808s | 0.000809s | byte equality observed |
| quick.test | 10 | 0.000365s | 0.000778s | 0.000773s | byte equality observed |
| ref_vector.test | 10 | 0.000819s | 0.000784s | 0.000792s | byte equality observed |
| remove.test | 10 | 0.000826s | 0.000801s | 0.000795s | byte equality observed |
| remove_if.test | 10 | 0.000806s | 0.000812s | 0.000832s | byte equality observed |
| repetitive_view.test | 10 | 0.000763s | 0.000799s | 0.000787s | byte equality observed |
| replace.test | 10 | 0.000799s | 0.000800s | 0.000822s | byte equality observed |
| replace_if.test | 10 | 0.000801s | 0.000819s | 0.000841s | byte equality observed |
| reverse.test | 10 | 0.000803s | 0.000814s | 0.000815s | byte equality observed |
| reverse_fold.test | 10 | 0.000813s | 0.000798s | 0.000789s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.000803s | 0.000813s | 0.000789s | byte equality observed |
| reverse_view.test | 10 | 0.000833s | 0.000812s | 0.000819s | byte equality observed |
| segmented_find.test | 10 | 0.000794s | 0.000788s | 0.000816s | byte equality observed |
| segmented_find_if.test | 10 | 0.000823s | 0.000790s | 0.000782s | byte equality observed |
| segmented_fold.test | 10 | 0.000828s | 0.000813s | 0.000806s | byte equality observed |
| segmented_for_each.test | 10 | 0.000813s | 0.000805s | 0.000798s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.000836s | 0.000847s | 0.000822s | byte equality observed |
| set.test | 10 | 0.000813s | 0.000846s | 0.000814s | byte equality observed |
| single_view.test | 10 | 0.000812s | 0.000803s | 0.000810s | byte equality observed |
| std_array.test | 10 | 0.000787s | 0.000791s | 0.000816s | byte equality observed |
| std_pair.test | 10 | 0.000816s | 0.000805s | 0.000801s | byte equality observed |
| std_tuple.test | 10 | 0.000793s | 0.000805s | 0.000784s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.000801s | 0.000819s | 0.000802s | byte equality observed |
| swap.test | 10 | 0.000791s | 0.000781s | 0.000790s | byte equality observed |
| transform.test | 10 | 0.000820s | 0.000808s | 0.000790s | byte equality observed |
| transform_view.test | 10 | 0.000828s | 0.000812s | 0.000818s | byte equality observed |
| tuple_comparison.test | 10 | 0.000790s | 0.000809s | 0.000817s | byte equality observed |
| tuple_construction.test | 10 | 0.000813s | 0.000783s | 0.000774s | byte equality observed |
| tuple_conversion.test | 10 | 0.000807s | 0.000815s | 0.000792s | byte equality observed |
| tuple_copy.test | 10 | 0.000793s | 0.000839s | 0.000797s | byte equality observed |
| tuple_element.test | 10 | 0.000827s | 0.000815s | 0.000807s | byte equality observed |
| tuple_hash.test | 10 | 0.000838s | 0.000834s | 0.000812s | byte equality observed |
| tuple_make.test | 10 | 0.000812s | 0.000847s | 0.000802s | byte equality observed |
| tuple_misc.test | 10 | 0.000827s | 0.000818s | 0.000802s | byte equality observed |
| tuple_mutate.test | 10 | 0.000803s | 0.000779s | 0.000794s | byte equality observed |
| tuple_nest.test | 10 | 0.000789s | 0.000790s | 0.000809s | byte equality observed |
| tuple_tie.test | 10 | 0.000781s | 0.000780s | 0.000791s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.000804s | 0.000761s | 0.000803s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.000815s | 0.000802s | 0.000800s | byte equality observed |
| unfused.test | 10 | 0.000808s | 0.000812s | 0.000817s | byte equality observed |
| unfused_typed.test | 10 | 0.000806s | 0.000804s | 0.000822s | byte equality observed |
| vector_comparison.test | 10 | 0.000809s | 0.000818s | 0.000815s | byte equality observed |
| vector_construction.test | 10 | 0.000805s | 0.000810s | 0.000811s | byte equality observed |
| vector_conversion.test | 10 | 0.000805s | 0.000818s | 0.000787s | byte equality observed |
| vector_copy.test | 10 | 0.000818s | 0.000801s | 0.000800s | byte equality observed |
| vector_hash.test | 10 | 0.000785s | 0.000789s | 0.000791s | byte equality observed |
| vector_iterator.test | 10 | 0.000781s | 0.000806s | 0.000785s | byte equality observed |
| vector_make.test | 10 | 0.000808s | 0.000784s | 0.000800s | byte equality observed |
| vector_misc.test | 10 | 0.000785s | 0.000821s | 0.000809s | byte equality observed |
| vector_move.test | 10 | 0.000821s | 0.000786s | 0.000808s | byte equality observed |
| vector_mutate.test | 10 | 0.000800s | 0.000814s | 0.000844s | byte equality observed |
| vector_n.test | 10 | 0.000800s | 0.000788s | 0.000825s | byte equality observed |
| vector_nest.test | 10 | 0.000824s | 0.000822s | 0.000783s | byte equality observed |
| vector_tie.test | 10 | 0.000815s | 0.000800s | 0.000772s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.000797s | 0.000779s | 0.000779s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.000805s | 0.000797s | 0.000789s | byte equality observed |
| vector_value_at.test | 10 | 0.000803s | 0.000763s | 0.000823s | byte equality observed |
| zip.test | 10 | 0.000827s | 0.000799s | 0.000795s | byte equality observed |
| zip2.test | 10 | 0.000822s | 0.000800s | 0.000802s | byte equality observed |
| zip_ignore.test | 10 | 0.000796s | 0.000804s | 0.000803s | byte equality observed |
| zip_view.test | 10 | 0.000799s | 0.000784s | 0.000790s | byte equality observed |
| zip_view2.test | 10 | 0.000789s | 0.000806s | 0.000787s | byte equality observed |
| zip_view_ignore.test | 10 | 0.000774s | 0.000802s | 0.000784s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
