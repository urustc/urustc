# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.503973 | 1.046464 | 1.598981 | 0.001914 | 0.002076 | 0.001828 |
| any.test | RUN | 0.479773 | 0.999884 | 1.567841 | 0.001998 | 0.001969 | 0.001932 |
| clear.test | RUN | 0.352706 | 0.892054 | 1.216764 | 0.001822 | 0.001876 | 0.002113 |
| copy.test | RUN | 0.302329 | 0.664572 | 0.979391 | 0.001907 | 0.002208 | 0.002196 |
| count.test | RUN | 0.342009 | 0.752750 | 1.088226 | 0.002088 | 0.002042 | 0.002042 |
| count_if.test | RUN | 0.318498 | 0.717495 | 1.029638 | 0.002121 | 0.002033 | 0.001966 |
| erase.test | RUN | 0.443077 | 1.220941 | 1.625231 | 0.002024 | 0.002252 | 0.002162 |
| erase_key.test | RUN | 0.442302 | 1.206909 | 1.554421 | 0.002002 | 0.002272 | 0.001804 |
| filter.test | RUN | 0.393994 | 1.026643 | 1.404049 | 0.002252 | 0.002232 | 0.002124 |
| filter_if.test | RUN | 0.452571 | 1.217477 | 1.672030 | 0.001988 | 0.002290 | 0.002150 |
| find.test | RUN | 0.395381 | 0.843769 | 1.282966 | 0.001945 | 0.002040 | 0.002227 |
| find_if.test | RUN | 0.356250 | 0.802474 | 1.180468 | 0.002204 | 0.002240 | 0.002064 |
| fold.test | RUN | 0.407037 | 0.964906 | 1.442625 | 0.002290 | 0.002258 | 0.002210 |
| for_each.test | RUN | 0.371412 | 0.870808 | 1.225027 | 0.001974 | 0.002075 | 0.002170 |
| insert.test | RUN | 0.521458 | 1.532061 | 2.008352 | 0.001956 | 0.001968 | 0.001954 |
| insert_range.test | RUN | 0.519676 | 1.538094 | 2.013059 | 0.001924 | 0.002074 | 0.001803 |
| iter_fold.test | RUN | 0.622555 | 1.515651 | 2.403484 | 0.002252 | 0.002282 | 0.002100 |
| move.test | RUN | 0.311697 | 0.704820 | 1.086659 | 0.002130 | 0.002066 | 0.001739 |
| none.test | RUN | 0.493137 | 1.018521 | 1.627574 | 0.002130 | 0.002050 | 0.002090 |
| pop_back.test | RUN | 0.506759 | 1.337047 | 1.792536 | 0.001927 | 0.002244 | 0.002181 |
| pop_front.test | RUN | 0.422668 | 1.072291 | 1.451981 | 0.002093 | 0.002102 | 0.001946 |
| push_back.test | RUN | 0.508315 | 1.552711 | 1.953032 | 0.002236 | 0.002274 | 0.002284 |
| push_front.test | RUN | 0.448690 | 1.282617 | 1.630556 | 0.002292 | 0.002215 | 0.002136 |
| remove.test | RUN | 0.502100 | 1.486401 | 2.028061 | 0.002102 | 0.002004 | 0.002268 |
| remove_if.test | RUN | 0.448434 | 1.201021 | 1.670606 | 0.002144 | 0.002307 | 0.002158 |
| replace.test | RUN | 0.424061 | 1.179733 | 1.526037 | 0.002094 | 0.002320 | 0.002108 |
| replace_if.test | RUN | 0.430301 | 1.142516 | 1.497461 | 0.002245 | 0.002207 | 0.002262 |
| reverse_fold.test | RUN | 0.656062 | 1.704261 | 2.648105 | 0.002197 | 0.002278 | 0.001793 |
| reverse_iter_fold.test | RUN | 0.718215 | 1.765485 | 2.739062 | 0.001990 | 0.001953 | 0.002183 |
| reverse.test | RUN | 0.441503 | 1.245126 | 1.566649 | 0.001920 | 0.002204 | 0.002078 |
| segmented_for_each.test | RUN | 0.740017 | 2.295649 | 3.139292 | 0.002064 | 0.001827 | 0.002200 |
| segmented_find.test | RUN | 0.479757 | 1.215268 | 1.805945 | 0.001984 | 0.002056 | 0.002094 |
| segmented_find_if.test | RUN | 0.452822 | 1.232216 | 1.795749 | 0.001934 | 0.002036 | 0.001922 |
| segmented_fold.test | RUN | 0.582842 | 1.616733 | 2.275520 | 0.002228 | 0.002209 | 0.001957 |
| transform.test | RUN | 0.452618 | 1.244207 | 1.635889 | 0.001826 | 0.002240 | 0.002352 |
| join.test | RUN | 0.345635 | 0.797484 | 1.145667 | 0.001850 | 0.002157 | 0.002295 |
| zip.test | RUN | 0.592068 | 1.460043 | 2.218024 | 0.002082 | 0.002190 | 0.001940 |
| zip2.test | RUN | 0.580264 | 1.478902 | 2.109900 | 0.001964 | 0.001918 | 0.002069 |
| zip_ignore.test | RUN | 0.426949 | 0.991607 | 1.446619 | 0.001770 | 0.001817 | 0.002091 |
| flatten.test | RUN | 0.410304 | 1.073215 | 1.463688 | 0.001965 | 0.002002 | 0.002102 |
| ticket-5490.test | COMPILE | 0.210438 | 0.498885 | 0.619062 | — | — | — |
| as_deque.test | RUN | 0.413579 | 1.016876 | 1.514447 | 0.002034 | 0.002114 | 0.002218 |
| as_list.test | RUN | 0.451965 | 1.232407 | 1.627361 | 0.002142 | 0.002048 | 0.001892 |
| as_map.test | RUN | 0.448365 | 1.209315 | 1.622642 | 0.001826 | 0.001856 | 0.002107 |
| as_map_assoc.test | RUN | 0.443860 | 1.162012 | 1.529856 | 0.001844 | 0.002017 | 0.001973 |
| as_set.test | RUN | 0.519023 | 1.444269 | 1.924165 | 0.001880 | 0.002095 | 0.001751 |
| as_vector.test | RUN | 0.456606 | 1.305985 | 1.640683 | 0.002266 | 0.001855 | 0.002214 |
| boost_tuple.test | RUN | 0.471792 | 1.218220 | 1.696616 | 0.001936 | 0.001934 | 0.002074 |
| boost_tuple_iterator.test | RUN | 0.316155 | 0.756035 | 1.041866 | 0.001950 | 0.001968 | 0.002114 |
| cons.test | RUN | 0.588800 | 1.391312 | 1.995673 | 0.002184 | 0.001924 | 0.002039 |
| convert_boost_tuple.test | RUN | 0.375836 | 1.071209 | 1.313977 | 0.001989 | 0.001859 | 0.001685 |
| convert_deque.test | RUN | 0.374751 | 1.065876 | 1.298418 | 0.001998 | 0.001864 | 0.001798 |
| convert_list.test | RUN | 0.376918 | 1.095091 | 1.307960 | 0.001856 | 0.001971 | 0.001772 |
| convert_std_pair.test | RUN | 0.389215 | 1.091819 | 1.327231 | 0.001969 | 0.001958 | 0.001787 |
| convert_std_tuple.test | RUN | 0.378343 | 1.064036 | 1.309732 | 0.001967 | 0.001876 | 0.001682 |
| convert_vector.test | RUN | 0.366472 | 1.077938 | 1.300266 | 0.001924 | 0.001820 | 0.002025 |
| filter_view.test | RUN | 0.444748 | 1.140070 | 1.545227 | 0.002216 | 0.002024 | 0.002198 |
| hash.test | RUN | 0.439117 | 1.021717 | 1.548827 | 0.002254 | 0.002095 | 0.001924 |
| io.test | RUN | 0.461160 | 1.413517 | 1.750860 | 0.001952 | 0.002378 | 0.002481 |
| iterator_range.test | RUN | 0.412054 | 1.091010 | 1.433003 | 0.001876 | 0.002196 | 0.002030 |
| joint_view.test | RUN | 0.560401 | 1.794064 | 2.193650 | 0.002238 | 0.002111 | 0.002173 |
| list_comparison.test | RUN | 0.324195 | 0.776705 | 1.083658 | 0.002088 | 0.002016 | 0.001926 |
| list_construction.test | RUN | 0.323771 | 0.752886 | 1.046008 | 0.001921 | 0.002100 | 0.001680 |
| list_copy.test | RUN | 0.485934 | 1.293566 | 1.856848 | 0.002116 | 0.002211 | 0.001906 |
| list_iterator.test | RUN | 0.309522 | 0.735819 | 1.045520 | 0.002068 | 0.002188 | 0.002028 |
| list_hash.test | RUN | 0.423119 | 1.404571 | 1.522826 | 0.002038 | 0.002260 | 0.002137 |
| list_make.test | RUN | 0.339054 | 0.820625 | 1.129484 | 0.002108 | 0.001992 | 0.002110 |
| list_misc.test | RUN | 0.434533 | 0.939050 | 1.400055 | 0.001762 | 0.002242 | 0.002158 |
| list_mutate.test | RUN | 0.300000 | 0.644712 | 0.922398 | 0.001952 | 0.002135 | 0.002096 |
| list_nest.test | RUN | 0.590576 | 1.813609 | 2.551751 | 0.002010 | 0.002206 | 0.001752 |
| list_tie.test | RUN | 0.320976 | 0.728702 | 1.028876 | 0.002186 | 0.002172 | 0.002120 |
| list_value_at.test | RUN | 0.307275 | 0.730461 | 0.979028 | 0.001876 | 0.002184 | 0.002211 |
| deque_comparison.test | RUN | 0.322401 | 0.779198 | 1.146489 | 0.001695 | 0.002246 | 0.001945 |
| deque_construction.test | RUN | 0.326946 | 0.737072 | 1.063891 | 0.002114 | 0.002292 | 0.002178 |
| deque_copy.test | RUN | 0.473588 | 1.226321 | 1.676265 | 0.001762 | 0.001980 | 0.001946 |
| deque_iterator.test | RUN | 0.316315 | 0.819875 | 1.079275 | 0.002124 | 0.001815 | 0.002036 |
| deque_hash.test | RUN | 0.439868 | 1.324267 | 1.525551 | 0.001932 | 0.002234 | 0.001973 |
| deque_is_constructible.test | COMPILE | 0.172114 | 0.364418 | 0.499475 | — | — | — |
| deque_make.test | RUN | 0.327866 | 0.776450 | 1.090662 | 0.001958 | 0.001934 | 0.002094 |
| deque_misc.test | RUN | 0.408921 | 0.956507 | 1.351133 | 0.001784 | 0.001814 | 0.001963 |
| deque_move.test | RUN | 0.322183 | 0.799772 | 1.058274 | 0.002049 | 0.002029 | 0.002150 |
| deque_mutate.test | RUN | 0.301315 | 0.657975 | 0.946526 | 0.001610 | 0.002148 | 0.001887 |
| deque_nest.test | RUN | 0.870092 | 2.832081 | 3.869978 | 0.002114 | 0.002041 | 0.002072 |
| deque_tie.test | RUN | 0.305367 | 0.678983 | 0.992307 | 0.001928 | 0.002274 | 0.002162 |
| deque_value_at.test | RUN | 0.314803 | 0.665495 | 0.952950 | 0.001794 | 0.002007 | 0.002108 |
| front_extended_deque.test | RUN | 0.422706 | 0.987647 | 1.479318 | 0.002002 | 0.002290 | 0.002079 |
| back_extended_deque.test | RUN | 0.431069 | 1.007232 | 1.421466 | 0.002171 | 0.001984 | 0.001758 |
| make_list.test | RUN | 0.341073 | 0.832707 | 1.151219 | 0.001946 | 0.002098 | 0.001850 |
| make_vector.test | RUN | 0.337627 | 0.864905 | 1.139557 | 0.001956 | 0.002200 | 0.002145 |
| map.test | RUN | 0.453072 | 1.194933 | 1.571575 | 0.002251 | 0.002256 | 0.002100 |
| map_comparison.test | RUN | 0.338997 | 0.799342 | 1.142706 | 0.001993 | 0.002000 | 0.002144 |
| map_construction.test | RUN | 0.339411 | 0.763052 | 1.063245 | 0.001812 | 0.002124 | 0.001967 |
| map_copy.test | RUN | 0.392995 | 0.992274 | 1.315280 | 0.002046 | 0.001984 | 0.001990 |
| map_misc.test | RUN | 0.418144 | 0.962585 | 1.340922 | 0.001934 | 0.001850 | 0.001940 |
| map_move.test | RUN | 0.338917 | 0.811817 | 1.092938 | 0.001987 | 0.002010 | 0.002052 |
| map_mutate.test | RUN | 0.306062 | 0.640575 | 0.947205 | 0.001823 | 0.002012 | 0.001838 |
| map_tie.test | RUN | 0.310508 | 0.667291 | 0.953478 | 0.002022 | 0.002178 | 0.002042 |
| nil.test | RUN | 0.207973 | 0.456478 | 0.687810 | 0.001932 | 0.002242 | 0.002116 |
| nview.test | RUN | 0.398359 | 0.951817 | 1.373075 | 0.002074 | 0.002200 | 0.002171 |
| reverse_view.test | RUN | 0.555379 | 1.584523 | 2.039159 | 0.002288 | 0.002167 | 0.002045 |
| segmented_iterator_range.test | RUN | 0.626033 | 1.846440 | 2.500187 | 0.002127 | 0.002188 | 0.002082 |
| set.test | RUN | 0.399638 | 1.044430 | 1.408136 | 0.002215 | 0.002307 | 0.002043 |
| single_view.test | RUN | 0.367053 | 0.968280 | 1.311186 | 0.002216 | 0.002110 | 0.002160 |
| std_pair.test | RUN | 0.468665 | 1.230044 | 1.632831 | 0.002247 | 0.001892 | 0.002233 |
| boost_array.test | RUN | 0.391680 | 0.845784 | 1.277340 | 0.001950 | 0.002044 | 0.001784 |
| array.test | RUN | 0.392647 | 0.894886 | 1.217297 | 0.001973 | 0.002033 | 0.001815 |
| std_array.test | RUN | 0.392781 | 0.847849 | 1.224046 | 0.002050 | 0.002118 | 0.002181 |
| tuple_comparison.test | RUN | 0.343931 | 0.818391 | 1.166420 | 0.002084 | 0.002146 | 0.002138 |
| tuple_construction.test | RUN | 0.360259 | 0.807577 | 1.185418 | 0.002210 | 0.002182 | 0.002114 |
| tuple_conversion.test | RUN | 0.746216 | 2.425206 | 3.669168 | 0.001762 | 0.002092 | 0.002024 |
| tuple_copy.test | RUN | 0.504185 | 1.442825 | 1.977060 | 0.001768 | 0.002112 | 0.001887 |
| tuple_element.test | RUN | 0.350597 | 0.777528 | 1.066221 | 0.001976 | 0.002247 | 0.002126 |
| tuple_make.test | RUN | 0.360557 | 0.848365 | 1.171952 | 0.001651 | 0.001995 | 0.002294 |
| tuple_misc.test | RUN | 0.460852 | 1.062597 | 1.418857 | 0.002070 | 0.001971 | 0.002204 |
| tuple_mutate.test | RUN | 0.317842 | 0.675246 | 1.072082 | 0.002043 | 0.001882 | 0.002104 |
| tuple_nest.test | RUN | 1.228494 | 4.870562 | 6.751807 | 0.001902 | 0.002132 | 0.002024 |
| tuple_hash.test | RUN | 0.482045 | 1.402294 | 1.589936 | 0.002148 | 0.002175 | 0.002050 |
| tuple_tie.test | RUN | 0.337267 | 0.787889 | 1.131346 | 0.002090 | 0.002204 | 0.002154 |
| tuple_traits__maybe_variadic.test | RUN | 0.373995 | 0.939287 | 1.195378 | 0.001853 | 0.001974 | 0.001788 |
| tuple_traits__no_variadic.test | RUN | 0.405389 | 0.972630 | 1.368531 | 0.002190 | 0.002142 | 0.001880 |
| transform_view.test | RUN | 0.532812 | 1.561127 | 2.017004 | 0.002112 | 0.002056 | 0.001878 |
| identity_view.test | RUN | 0.508868 | 1.492640 | 1.917287 | 0.002083 | 0.001956 | 0.001736 |
| vector_comparison.test | RUN | 0.331296 | 0.800632 | 1.147069 | 0.001786 | 0.002016 | 0.002170 |
| vector_construction.test | RUN | 0.331521 | 0.734855 | 1.088485 | 0.001845 | 0.002223 | 0.002129 |
| vector_conversion.test | RUN | 0.883675 | 3.210612 | 4.651317 | 0.002099 | 0.001908 | 0.002175 |
| vector_copy.test | RUN | 0.512031 | 1.394121 | 1.961107 | 0.001926 | 0.002189 | 0.001950 |
| vector_iterator.test | RUN | 0.330374 | 0.797684 | 1.101440 | 0.002069 | 0.002110 | 0.002321 |
| vector_make.test | RUN | 0.352500 | 0.825798 | 1.094091 | 0.001907 | 0.002375 | 0.002234 |
| vector_misc.test | RUN | 0.419375 | 0.968546 | 1.419571 | 0.002055 | 0.001728 | 0.001931 |
| vector_move.test | RUN | 0.330386 | 0.811995 | 1.075338 | 0.001886 | 0.001643 | 0.002209 |
| vector_mutate.test | RUN | 0.307777 | 0.702436 | 0.940041 | 0.002182 | 0.001840 | 0.002080 |
| vector_n.test | RUN | 0.369217 | 0.831955 | 1.276862 | 0.002186 | 0.002309 | 0.002272 |
| vector_nest.test | RUN | 1.286117 | 5.028907 | 6.831444 | 0.002130 | 0.001909 | 0.002212 |
| vector_hash.test | RUN | 0.414594 | 1.326473 | 1.476106 | 0.001838 | 0.002290 | 0.001729 |
| vector_tie.test | RUN | 0.321145 | 0.769055 | 1.083138 | 0.002113 | 0.002017 | 0.001981 |
| vector_traits__maybe_variadic.test | RUN | 0.361544 | 0.834183 | 1.156081 | 0.002191 | 0.002219 | 0.002226 |
| vector_traits__no_variadic.test | RUN | 0.358419 | 0.914981 | 1.150224 | 0.001882 | 0.001670 | 0.002003 |
| vector_value_at.test | RUN | 0.304820 | 0.666639 | 0.996720 | 0.001952 | 0.001851 | 0.001767 |
| zip_view.test | RUN | 0.653862 | 1.641394 | 2.557710 | 0.001906 | 0.001883 | 0.002098 |
| zip_view2.test | RUN | 0.522018 | 1.351517 | 1.858970 | 0.001836 | 0.002099 | 0.001692 |
| zip_view_ignore.test | RUN | 0.493275 | 1.196542 | 1.653880 | 0.001849 | 0.002138 | 0.001842 |
| repetitive_view.test | RUN | 0.804513 | 2.124865 | 3.169242 | 0.002009 | 0.002237 | 0.001948 |
| deduce_sequence.test | RUN | 0.399739 | 0.906727 | 1.293792 | 0.001890 | 0.002118 | 0.002180 |
| adapt_adt_named.test | RUN | 0.452245 | 1.254454 | 1.633356 | 0.001842 | 0.002371 | 0.002138 |
| adapt_adt_named_empty.test | RUN | 0.398520 | 1.003050 | 1.370754 | 0.002056 | 0.002058 | 0.001910 |
| adapt_adt.test | RUN | 0.509928 | 1.616985 | 1.927078 | 0.001760 | 0.002217 | 0.001560 |
| adapt_adt_empty.test | RUN | 0.398045 | 0.996994 | 1.366230 | 0.002168 | 0.002304 | 0.001553 |
| adapt_assoc_adt_named.test | RUN | 0.514598 | 1.285147 | 1.783399 | 0.002100 | 0.002263 | 0.002222 |
| adapt_assoc_adt_named_empty.test | RUN | 0.394431 | 0.988041 | 1.365190 | 0.002160 | 0.002223 | 0.002202 |
| adapt_assoc_adt.test | RUN | 0.512921 | 1.342083 | 1.840489 | 0.001996 | 0.002236 | 0.002180 |
| adapt_assoc_adt_empty.test | RUN | 0.395621 | 0.995187 | 1.329262 | 0.002119 | 0.002173 | 0.002070 |
| adapt_assoc_struct_named.test | RUN | 0.497240 | 1.265017 | 1.697148 | 0.002102 | 0.002093 | 0.001673 |
| adapt_assoc_struct_named_empty.test | RUN | 0.396272 | 0.989562 | 1.347879 | 0.002210 | 0.002162 | 0.001849 |
| adapt_assoc_struct.test | RUN | 0.447703 | 1.196416 | 1.586446 | 0.001940 | 0.002274 | 0.002264 |
| adapt_assoc_struct_empty.test | RUN | 0.390194 | 0.975072 | 1.346206 | 0.001746 | 0.002032 | 0.002102 |
| adapt_assoc_tpl_adt.test | RUN | 0.522874 | 1.388431 | 1.861855 | 0.001905 | 0.002290 | 0.002100 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.398840 | 0.997571 | 1.355899 | 0.001967 | 0.002260 | 0.001971 |
| adapt_assoc_tpl_struct.test | RUN | 0.429271 | 1.203751 | 1.546014 | 0.001833 | 0.002114 | 0.001866 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.391007 | 1.000392 | 1.363791 | 0.001906 | 0.002184 | 0.001782 |
| adapt_struct_named.test | RUN | 0.459323 | 1.214130 | 1.547691 | 0.002140 | 0.002214 | 0.002132 |
| adapt_struct_named_empty.test | RUN | 0.412296 | 0.975381 | 1.303901 | 0.001871 | 0.002076 | 0.002150 |
| adapt_struct.test | RUN | 0.479432 | 1.389467 | 1.741781 | 0.002168 | 0.002498 | 0.002186 |
| adapt_struct_empty.test | RUN | 0.395272 | 1.004763 | 1.363054 | 0.001666 | 0.002228 | 0.002241 |
| adapt_tpl_adt.test | RUN | 0.505086 | 1.607886 | 1.815253 | 0.001891 | 0.002102 | 0.002158 |
| adapt_tpl_adt_empty.test | RUN | 0.400677 | 0.994315 | 1.325571 | 0.001990 | 0.002219 | 0.002247 |
| adapt_tpl_struct.test | RUN | 0.413751 | 1.112655 | 1.463074 | 0.002132 | 0.002087 | 0.002194 |
| adapt_tpl_struct_empty.test | RUN | 0.396921 | 1.023447 | 1.343175 | 0.001864 | 0.002024 | 0.002221 |
| adt_attribute_proxy.test | RUN | 0.446040 | 1.001205 | 1.429788 | 0.001976 | 0.002160 | 0.002078 |
| define_struct.test | RUN | 0.542631 | 1.369439 | 1.824981 | 0.002034 | 0.002166 | 0.002054 |
| define_struct_empty.test | RUN | 0.476570 | 1.146143 | 1.519098 | 0.002031 | 0.002095 | 0.002013 |
| define_struct_move.test | RUN | 0.308859 | 0.655478 | 0.944652 | 0.002009 | 0.002008 | 0.002120 |
| define_struct_inline.test | RUN | 0.577369 | 1.651599 | 2.024508 | 0.001986 | 0.002002 | 0.002226 |
| define_struct_inline_empty.test | RUN | 0.459384 | 1.185409 | 1.516880 | 0.001852 | 0.002258 | 0.002214 |
| define_struct_inline_move.test | RUN | 0.320112 | 0.622763 | 0.957791 | 0.001952 | 0.002125 | 0.002088 |
| define_assoc_struct.test | RUN | 0.532074 | 1.311672 | 1.761660 | 0.002176 | 0.002247 | 0.002214 |
| define_assoc_struct_empty.test | RUN | 0.472233 | 1.098374 | 1.513813 | 0.002146 | 0.002228 | 0.002054 |
| define_assoc_struct_move.test | RUN | 0.304722 | 0.639755 | 0.928676 | 0.002237 | 0.002399 | 0.001923 |
| define_tpl_struct.test | RUN | 0.520446 | 1.327175 | 1.750167 | 0.002161 | 0.001921 | 0.002178 |
| define_tpl_struct_empty.test | RUN | 0.461936 | 1.126302 | 1.542060 | 0.002233 | 0.002285 | 0.002298 |
| define_tpl_struct_move.test | RUN | 0.308294 | 0.663014 | 0.940844 | 0.002078 | 0.002094 | 0.001970 |
| define_tpl_struct_inline.test | RUN | 0.530988 | 1.557600 | 1.936170 | 0.001664 | 0.002219 | 0.002116 |
| define_tpl_struct_inline_empty.test | RUN | 0.477364 | 1.117387 | 1.524655 | 0.001965 | 0.001950 | 0.002002 |
| define_tpl_struct_inline_move.test | RUN | 0.324761 | 0.657749 | 0.969784 | 0.001884 | 0.002036 | 0.001706 |
| define_assoc_tpl_struct.test | RUN | 0.526714 | 1.327169 | 1.808597 | 0.002080 | 0.002198 | 0.002160 |
| define_assoc_tpl_struct_empty.test | RUN | 0.474966 | 1.106815 | 1.539289 | 0.001985 | 0.002015 | 0.002125 |
| define_assoc_tpl_struct_move.test | RUN | 0.311063 | 0.654048 | 0.955806 | 0.001687 | 0.002105 | 0.002098 |
| std_tuple.test | RUN | 0.316170 | 0.718861 | 1.021847 | 0.001864 | 0.002079 | 0.001972 |
| std_tuple_iterator.test | RUN | 0.318952 | 0.761014 | 1.016537 | 0.001969 | 0.002008 | 0.002116 |
| ref_vector.test | RUN | 0.352200 | 0.778430 | 1.109656 | 0.002047 | 0.002082 | 0.002214 |
| flatten_view.test | RUN | 0.384281 | 0.945684 | 1.315659 | 0.002165 | 0.002220 | 0.002135 |
| github-159.test | COMPILE | 0.170176 | 0.363100 | 0.459803 | — | — | — |
| github-176.test | RUN | 0.358047 | 0.857396 | 1.156962 | 0.002136 | 0.002171 | 0.001974 |
| size.test | COMPILE | 0.306419 | 0.601289 | 0.912443 | — | — | — |
| fused.test | RUN | 0.415090 | 0.898398 | 1.346563 | 0.001887 | 0.001974 | 0.002133 |
| fused_function_object.test | RUN | 0.316208 | 0.685648 | 1.007990 | 0.001789 | 0.002154 | 0.002170 |
| fused_procedure.test | RUN | 0.401800 | 0.900221 | 1.232855 | 0.002098 | 0.002016 | 0.001777 |
| unfused.test | RUN | 0.328663 | 0.711123 | 1.024878 | 0.001996 | 0.002220 | 0.001736 |
| unfused_typed.test | RUN | 0.328616 | 0.771955 | 1.105636 | 0.002156 | 0.001987 | 0.002066 |
| make_fused.test | RUN | 0.423446 | 0.906453 | 1.341287 | 0.001993 | 0.002086 | 0.001994 |
| make_fused_function_object.test | RUN | 0.314603 | 0.680441 | 1.018760 | 0.002143 | 0.001788 | 0.001932 |
| make_fused_procedure.test | RUN | 0.422203 | 0.894207 | 1.284094 | 0.002006 | 0.002286 | 0.001910 |
| make_unfused.test | RUN | 0.338664 | 0.698699 | 0.992906 | 0.002046 | 0.002056 | 0.002054 |
| invoke.test | RUN | 0.813612 | 2.565641 | 3.485320 | 0.002026 | 0.001837 | 0.002212 |
| invoke_function_object.test | RUN | 0.409168 | 0.901207 | 1.271547 | 0.002161 | 0.002214 | 0.002106 |
| invoke_procedure.test | RUN | 0.643006 | 1.876902 | 2.592569 | 0.001789 | 0.002121 | 0.002058 |
| swap.test | RUN | 0.485564 | 1.192624 | 1.664967 | 0.001798 | 0.002163 | 0.002281 |
| is_sequence.test | COMPILE | 0.088742 | 0.168203 | 0.209312 | — | — | — |
| is_view.test | COMPILE | 0.078387 | 0.170319 | 0.209462 | — | — | — |
| pair_deque.test | COMPILE | 0.176290 | 0.390002 | 0.533943 | — | — | — |
| pair_list.test | COMPILE | 0.171522 | 0.359092 | 0.534219 | — | — | — |
| pair_map.test | COMPILE | 0.177997 | 0.373342 | 0.481360 | — | — | — |
| pair_set.test | COMPILE | 0.180087 | 0.379316 | 0.505056 | — | — | — |
| pair_vector.test | COMPILE | 0.177171 | 0.373916 | 0.486332 | — | — | — |
| pair_nest.test | COMPILE | 0.075225 | 0.149056 | 0.200256 | — | — | — |
| index_sequence.test | COMPILE | 0.062483 | 0.107670 | 0.145295 | — | — | — |
| and.test | COMPILE | 0.047520 | 0.085048 | 0.102585 | — | — | — |
| tag_of.test | COMPILE | 0.082128 | 0.159314 | 0.190773 | — | — | — |
| unused.test | COMPILE | 0.043378 | 0.101574 | 0.120132 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.076261 | 0.137193 | 0.194405 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.060785 | 0.148449 | 0.156103 | — | — | — |
| quick.test | RUN | 0.206682 | 0.474794 | 0.635759 | 0.000779 | 0.001686 | 0.001654 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 1.013×, 1.000× | 0.983× |
| clang | 1.009× | 1.013×, 1.004× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001240s | 0.001293s | 0.001284s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001232s | 0.001277s | 0.001290s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001263s | 0.001295s | 0.001297s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001248s | 0.001280s | 0.001301s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001254s | 0.001274s | 0.001304s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001275s | 0.001308s | 0.001242s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001271s | 0.001266s | 0.001305s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001290s | 0.001233s | 0.001316s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001296s | 0.001235s | 0.001275s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001294s | 0.001295s | 0.001312s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001253s | 0.001358s | 0.001243s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001217s | 0.001336s | 0.001248s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001300s | 0.001323s | 0.001229s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001279s | 0.001300s | 0.001276s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001288s | 0.001281s | 0.001342s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001291s | 0.001294s | 0.001262s | byte equality observed |
| adapt_struct.test | 10 | 0.001257s | 0.001299s | 0.001286s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001225s | 0.001277s | 0.001342s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001273s | 0.001331s | 0.001348s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001253s | 0.001242s | 0.001341s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001277s | 0.001274s | 0.001265s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001274s | 0.001276s | 0.001288s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001263s | 0.001293s | 0.001283s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001282s | 0.001301s | 0.001267s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.001249s | 0.001276s | 0.001262s | byte equality observed |
| all.test | 10 | 0.001231s | 0.001282s | 0.001246s | byte equality observed |
| any.test | 10 | 0.001241s | 0.001212s | 0.001230s | byte equality observed |
| array.test | 10 | 0.001223s | 0.001298s | 0.001215s | byte equality observed |
| as_deque.test | 10 | 0.001211s | 0.001227s | 0.001232s | byte equality observed |
| as_list.test | 10 | 0.001260s | 0.001310s | 0.001300s | byte equality observed |
| as_map.test | 10 | 0.001213s | 0.001279s | 0.001367s | byte equality observed |
| as_map_assoc.test | 10 | 0.001265s | 0.001293s | 0.001281s | byte equality observed |
| as_set.test | 10 | 0.001291s | 0.001325s | 0.001278s | byte equality observed |
| as_vector.test | 10 | 0.001301s | 0.001275s | 0.001304s | byte equality observed |
| back_extended_deque.test | 10 | 0.001214s | 0.001239s | 0.001251s | byte equality observed |
| boost_array.test | 10 | 0.001240s | 0.001210s | 0.001252s | byte equality observed |
| boost_tuple.test | 10 | 0.001259s | 0.001260s | 0.001269s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001214s | 0.001239s | 0.001220s | byte equality observed |
| clear.test | 10 | 0.001265s | 0.001238s | 0.001267s | byte equality observed |
| cons.test | 10 | 0.001301s | 0.001277s | 0.001296s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001320s | 0.001216s | 0.001234s | byte equality observed |
| convert_deque.test | 10 | 0.001273s | 0.001237s | 0.001263s | byte equality observed |
| convert_list.test | 10 | 0.001254s | 0.001291s | 0.001270s | byte equality observed |
| convert_std_pair.test | 10 | 0.001277s | 0.001260s | 0.001254s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001261s | 0.001249s | 0.001238s | byte equality observed |
| convert_vector.test | 10 | 0.001240s | 0.001272s | 0.001269s | byte equality observed |
| copy.test | 9 | 0.001217s | 0.001253s | 0.001265s | byte equality observed |
| count.test | 10 | 0.001239s | 0.001247s | 0.001251s | byte equality observed |
| count_if.test | 10 | 0.001241s | 0.001271s | 0.001266s | byte equality observed |
| deduce_sequence.test | 10 | 0.001237s | 0.001232s | 0.001282s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001277s | 0.001270s | 0.001299s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001284s | 0.001268s | 0.001325s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001256s | 0.001227s | 0.001281s | byte equality observed |
| define_assoc_tpl_struct.test | 8 | 0.001258s | 0.001266s | 0.001282s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001248s | 0.001264s | 0.001281s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.001235s | 0.001251s | 0.001226s | byte equality observed |
| define_struct.test | 10 | 0.001276s | 0.001243s | 0.001332s | byte equality observed |
| define_struct_empty.test | 10 | 0.001345s | 0.001294s | 0.001265s | byte equality observed |
| define_struct_inline.test | 10 | 0.001297s | 0.001282s | 0.001282s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001323s | 0.001296s | 0.001254s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001261s | 0.001227s | 0.001228s | byte equality observed |
| define_struct_move.test | 10 | 0.001236s | 0.001221s | 0.001270s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001286s | 0.001261s | 0.001282s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001332s | 0.001324s | 0.001256s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001291s | 0.001266s | 0.001271s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001295s | 0.001365s | 0.001253s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001229s | 0.001222s | 0.001299s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001236s | 0.001237s | 0.001258s | byte equality observed |
| deque_comparison.test | 10 | 0.001254s | 0.001277s | 0.001236s | byte equality observed |
| deque_construction.test | 10 | 0.001285s | 0.001241s | 0.001272s | byte equality observed |
| deque_copy.test | 10 | 0.001271s | 0.001246s | 0.001301s | byte equality observed |
| deque_hash.test | 10 | 0.001281s | 0.001231s | 0.001265s | byte equality observed |
| deque_iterator.test | 10 | 0.001284s | 0.001249s | 0.001237s | byte equality observed |
| deque_make.test | 10 | 0.001243s | 0.001241s | 0.001228s | byte equality observed |
| deque_misc.test | 10 | 0.001268s | 0.001254s | 0.001211s | byte equality observed |
| deque_move.test | 10 | 0.001265s | 0.001236s | 0.001241s | byte equality observed |
| deque_mutate.test | 9 | 0.001235s | 0.001240s | 0.001277s | byte equality observed |
| deque_nest.test | 8 | 0.001212s | 0.001258s | 0.001274s | byte equality observed |
| deque_tie.test | 9 | 0.001220s | 0.001258s | 0.001223s | byte equality observed |
| deque_value_at.test | 10 | 0.001230s | 0.001268s | 0.001240s | byte equality observed |
| erase.test | 10 | 0.001278s | 0.001272s | 0.001290s | byte equality observed |
| erase_key.test | 10 | 0.001353s | 0.001239s | 0.001273s | byte equality observed |
| filter.test | 10 | 0.001312s | 0.001268s | 0.001261s | byte equality observed |
| filter_if.test | 10 | 0.001292s | 0.001298s | 0.001326s | byte equality observed |
| filter_view.test | 10 | 0.001244s | 0.001312s | 0.001352s | byte equality observed |
| find.test | 10 | 0.001261s | 0.001309s | 0.001320s | byte equality observed |
| find_if.test | 10 | 0.001250s | 0.001291s | 0.001323s | byte equality observed |
| flatten.test | 10 | 0.001264s | 0.001291s | 0.001284s | byte equality observed |
| flatten_view.test | 10 | 0.001277s | 0.001350s | 0.001252s | byte equality observed |
| fold.test | 10 | 0.001258s | 0.001315s | 0.001235s | byte equality observed |
| for_each.test | 10 | 0.001300s | 0.001272s | 0.001270s | byte equality observed |
| front_extended_deque.test | 10 | 0.001229s | 0.001306s | 0.001256s | byte equality observed |
| fused.test | 10 | 0.001226s | 0.001254s | 0.001242s | byte equality observed |
| fused_function_object.test | 10 | 0.001254s | 0.001242s | 0.001282s | byte equality observed |
| fused_procedure.test | 10 | 0.001232s | 0.001301s | 0.001253s | byte equality observed |
| github-176.test | 10 | 0.001236s | 0.001234s | 0.001268s | byte equality observed |
| hash.test | 10 | 0.001244s | 0.001276s | 0.001242s | byte equality observed |
| identity_view.test | 10 | 0.001270s | 0.001268s | 0.001294s | byte equality observed |
| insert.test | 10 | 0.001293s | 0.001339s | 0.001248s | byte equality observed |
| insert_range.test | 10 | 0.001331s | 0.001288s | 0.001260s | byte equality observed |
| invoke.test | 10 | 0.001222s | 0.001223s | 0.001286s | byte equality observed |
| invoke_function_object.test | 10 | 0.001215s | 0.001208s | 0.001251s | byte equality observed |
| invoke_procedure.test | 10 | 0.001229s | 0.001201s | 0.001216s | byte equality observed |
| io.test | 10 | 0.001413s | 0.001391s | 0.001429s | byte equality observed |
| iter_fold.test | 10 | 0.001310s | 0.001323s | 0.001314s | byte equality observed |
| iterator_range.test | 10 | 0.001280s | 0.001287s | 0.001274s | byte equality observed |
| join.test | 10 | 0.001231s | 0.001293s | 0.001249s | byte equality observed |
| joint_view.test | 10 | 0.001294s | 0.001311s | 0.001311s | byte equality observed |
| list_comparison.test | 10 | 0.001267s | 0.001243s | 0.001261s | byte equality observed |
| list_construction.test | 8 | 0.001229s | 0.001205s | 0.001282s | byte equality observed |
| list_copy.test | 9 | 0.001274s | 0.001209s | 0.001269s | byte equality observed |
| list_hash.test | 10 | 0.001265s | 0.001257s | 0.001258s | byte equality observed |
| list_iterator.test | 10 | 0.001282s | 0.001237s | 0.001292s | byte equality observed |
| list_make.test | 10 | 0.001250s | 0.001247s | 0.001237s | byte equality observed |
| list_misc.test | 9 | 0.001245s | 0.001240s | 0.001284s | byte equality observed |
| list_mutate.test | 10 | 0.001249s | 0.001214s | 0.001216s | byte equality observed |
| list_nest.test | 10 | 0.001276s | 0.001267s | 0.001206s | byte equality observed |
| list_tie.test | 10 | 0.001256s | 0.001237s | 0.001256s | byte equality observed |
| list_value_at.test | 10 | 0.001241s | 0.001276s | 0.001243s | byte equality observed |
| make_fused.test | 10 | 0.001244s | 0.001261s | 0.001281s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001215s | 0.001229s | 0.001314s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001223s | 0.001301s | 0.001196s | byte equality observed |
| make_list.test | 10 | 0.001252s | 0.001228s | 0.001252s | byte equality observed |
| make_unfused.test | 10 | 0.001278s | 0.001235s | 0.001263s | byte equality observed |
| make_vector.test | 10 | 0.001214s | 0.001275s | 0.001283s | byte equality observed |
| map.test | 10 | 0.001239s | 0.001253s | 0.001256s | byte equality observed |
| map_comparison.test | 10 | 0.001190s | 0.001253s | 0.001284s | byte equality observed |
| map_construction.test | 10 | 0.001242s | 0.001275s | 0.001233s | byte equality observed |
| map_copy.test | 10 | 0.001246s | 0.001279s | 0.001257s | byte equality observed |
| map_misc.test | 10 | 0.001307s | 0.001251s | 0.001199s | byte equality observed |
| map_move.test | 10 | 0.001260s | 0.001238s | 0.001258s | byte equality observed |
| map_mutate.test | 10 | 0.001251s | 0.001217s | 0.001271s | byte equality observed |
| map_tie.test | 10 | 0.001225s | 0.001207s | 0.001245s | byte equality observed |
| move.test | 10 | 0.001277s | 0.001233s | 0.001221s | byte equality observed |
| nil.test | 10 | 0.001200s | 0.001256s | 0.001266s | byte equality observed |
| none.test | 10 | 0.001224s | 0.001227s | 0.001218s | byte equality observed |
| nview.test | 10 | 0.001251s | 0.001275s | 0.001276s | byte equality observed |
| pop_back.test | 10 | 0.001269s | 0.001243s | 0.001307s | byte equality observed |
| pop_front.test | 10 | 0.001284s | 0.001279s | 0.001271s | byte equality observed |
| push_back.test | 10 | 0.001279s | 0.001313s | 0.001326s | byte equality observed |
| push_front.test | 10 | 0.001292s | 0.001311s | 0.001220s | byte equality observed |
| quick.test | 10 | 0.000576s | 0.001193s | 0.001199s | byte equality observed |
| ref_vector.test | 10 | 0.001278s | 0.001261s | 0.001232s | byte equality observed |
| remove.test | 10 | 0.001287s | 0.001275s | 0.001290s | byte equality observed |
| remove_if.test | 10 | 0.001298s | 0.001259s | 0.001321s | byte equality observed |
| repetitive_view.test | 10 | 0.001221s | 0.001219s | 0.001219s | byte equality observed |
| replace.test | 10 | 0.001271s | 0.001263s | 0.001237s | byte equality observed |
| replace_if.test | 10 | 0.001263s | 0.001284s | 0.001276s | byte equality observed |
| reverse.test | 10 | 0.001283s | 0.001359s | 0.001258s | byte equality observed |
| reverse_fold.test | 10 | 0.001306s | 0.001337s | 0.001277s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001277s | 0.001322s | 0.001294s | byte equality observed |
| reverse_view.test | 10 | 0.001293s | 0.001284s | 0.001276s | byte equality observed |
| segmented_find.test | 10 | 0.001277s | 0.001235s | 0.001267s | byte equality observed |
| segmented_find_if.test | 10 | 0.001221s | 0.001284s | 0.001259s | byte equality observed |
| segmented_fold.test | 10 | 0.001288s | 0.001278s | 0.001244s | byte equality observed |
| segmented_for_each.test | 10 | 0.001272s | 0.001279s | 0.001298s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001341s | 0.001375s | 0.001307s | byte equality observed |
| set.test | 10 | 0.001309s | 0.001308s | 0.001275s | byte equality observed |
| single_view.test | 10 | 0.001291s | 0.001317s | 0.001246s | byte equality observed |
| std_array.test | 10 | 0.001211s | 0.001236s | 0.001214s | byte equality observed |
| std_pair.test | 10 | 0.001265s | 0.001286s | 0.001238s | byte equality observed |
| std_tuple.test | 10 | 0.001264s | 0.001230s | 0.001208s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001225s | 0.001205s | 0.001262s | byte equality observed |
| swap.test | 10 | 0.001269s | 0.001280s | 0.001204s | byte equality observed |
| transform.test | 10 | 0.001283s | 0.001276s | 0.001264s | byte equality observed |
| transform_view.test | 10 | 0.001272s | 0.001326s | 0.001268s | byte equality observed |
| tuple_comparison.test | 10 | 0.001258s | 0.001283s | 0.001225s | byte equality observed |
| tuple_construction.test | 10 | 0.001232s | 0.001249s | 0.001198s | byte equality observed |
| tuple_conversion.test | 10 | 0.001250s | 0.001275s | 0.001235s | byte equality observed |
| tuple_copy.test | 10 | 0.001251s | 0.001250s | 0.001270s | byte equality observed |
| tuple_element.test | 10 | 0.001242s | 0.001244s | 0.001245s | byte equality observed |
| tuple_hash.test | 10 | 0.001269s | 0.001247s | 0.001225s | byte equality observed |
| tuple_make.test | 10 | 0.001265s | 0.001292s | 0.001244s | byte equality observed |
| tuple_misc.test | 10 | 0.001203s | 0.001253s | 0.001263s | byte equality observed |
| tuple_mutate.test | 10 | 0.001226s | 0.001237s | 0.001237s | byte equality observed |
| tuple_nest.test | 10 | 0.001247s | 0.001228s | 0.001221s | byte equality observed |
| tuple_tie.test | 10 | 0.001220s | 0.001230s | 0.001224s | byte equality observed |
| tuple_traits__maybe_variadic.test | 8 | 0.001256s | 0.001171s | 0.001261s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001270s | 0.001211s | 0.001269s | byte equality observed |
| unfused.test | 10 | 0.001253s | 0.001239s | 0.001278s | byte equality observed |
| unfused_typed.test | 10 | 0.001250s | 0.001211s | 0.001220s | byte equality observed |
| vector_comparison.test | 10 | 0.001262s | 0.001249s | 0.001253s | byte equality observed |
| vector_construction.test | 10 | 0.001253s | 0.001263s | 0.001267s | byte equality observed |
| vector_conversion.test | 10 | 0.001277s | 0.001259s | 0.001260s | byte equality observed |
| vector_copy.test | 10 | 0.001270s | 0.001253s | 0.001281s | byte equality observed |
| vector_hash.test | 10 | 0.001288s | 0.001257s | 0.001188s | byte equality observed |
| vector_iterator.test | 10 | 0.001233s | 0.001249s | 0.001173s | byte equality observed |
| vector_make.test | 10 | 0.001232s | 0.001247s | 0.001226s | byte equality observed |
| vector_misc.test | 10 | 0.001276s | 0.001302s | 0.001250s | byte equality observed |
| vector_move.test | 9 | 0.001265s | 0.001254s | 0.001258s | byte equality observed |
| vector_mutate.test | 10 | 0.001228s | 0.001282s | 0.001275s | byte equality observed |
| vector_n.test | 10 | 0.001252s | 0.001255s | 0.001242s | byte equality observed |
| vector_nest.test | 10 | 0.001229s | 0.001254s | 0.001261s | byte equality observed |
| vector_tie.test | 10 | 0.001245s | 0.001213s | 0.001285s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001204s | 0.001239s | 0.001272s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001294s | 0.001215s | 0.001251s | byte equality observed |
| vector_value_at.test | 10 | 0.001253s | 0.001240s | 0.001286s | byte equality observed |
| zip.test | 10 | 0.001218s | 0.001239s | 0.001241s | byte equality observed |
| zip2.test | 10 | 0.001229s | 0.001240s | 0.001278s | byte equality observed |
| zip_ignore.test | 10 | 0.001239s | 0.001252s | 0.001278s | byte equality observed |
| zip_view.test | 10 | 0.001206s | 0.001252s | 0.001243s | byte equality observed |
| zip_view2.test | 10 | 0.001236s | 0.001268s | 0.001256s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001216s | 0.001213s | 0.001225s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
