# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.499331 | 0.962184 | 1.600508 | 0.001774 | 0.001828 | 0.001622 |
| any.test | RUN | 0.476313 | 0.893888 | 1.523642 | 0.001786 | 0.001868 | 0.001832 |
| clear.test | RUN | 0.347953 | 0.877797 | 1.208588 | 0.001901 | 0.001892 | 0.002054 |
| copy.test | RUN | 0.293457 | 0.649687 | 0.968766 | 0.002010 | 0.002065 | 0.002042 |
| count.test | RUN | 0.326169 | 0.722406 | 1.115938 | 0.001889 | 0.002068 | 0.001511 |
| count_if.test | RUN | 0.316478 | 0.689192 | 1.010627 | 0.002034 | 0.001962 | 0.001976 |
| erase.test | RUN | 0.444679 | 1.205659 | 1.620478 | 0.002042 | 0.002128 | 0.001704 |
| erase_key.test | RUN | 0.440163 | 1.187682 | 1.536939 | 0.001950 | 0.002020 | 0.001690 |
| filter.test | RUN | 0.393924 | 0.989251 | 1.376200 | 0.001886 | 0.002168 | 0.002041 |
| filter_if.test | RUN | 0.434566 | 1.187376 | 1.595427 | 0.002108 | 0.001774 | 0.002154 |
| find.test | RUN | 0.394156 | 0.812690 | 1.233998 | 0.001862 | 0.002128 | 0.001670 |
| find_if.test | RUN | 0.370828 | 0.781825 | 1.159376 | 0.001882 | 0.001779 | 0.002002 |
| fold.test | RUN | 0.391144 | 0.920240 | 1.380135 | 0.002061 | 0.002117 | 0.001866 |
| for_each.test | RUN | 0.356137 | 0.848509 | 1.194318 | 0.002158 | 0.002231 | 0.002115 |
| insert.test | RUN | 0.508972 | 1.490718 | 1.928770 | 0.002147 | 0.002113 | 0.001672 |
| insert_range.test | RUN | 0.490279 | 1.465730 | 1.924621 | 0.001875 | 0.001792 | 0.002028 |
| iter_fold.test | RUN | 0.586666 | 1.450113 | 2.284371 | 0.002117 | 0.002216 | 0.002050 |
| move.test | RUN | 0.303649 | 0.688915 | 0.989102 | 0.001845 | 0.001854 | 0.001666 |
| none.test | RUN | 0.488151 | 0.985647 | 1.604635 | 0.001863 | 0.002057 | 0.001700 |
| pop_back.test | RUN | 0.453829 | 1.291372 | 1.761065 | 0.002080 | 0.002122 | 0.002108 |
| pop_front.test | RUN | 0.394675 | 1.052220 | 1.427556 | 0.001853 | 0.001989 | 0.001889 |
| push_back.test | RUN | 0.476085 | 1.490456 | 1.849573 | 0.002092 | 0.002138 | 0.002146 |
| push_front.test | RUN | 0.442860 | 1.237000 | 1.597151 | 0.001932 | 0.002212 | 0.002139 |
| remove.test | RUN | 0.480308 | 1.407003 | 1.941139 | 0.001885 | 0.002199 | 0.002155 |
| remove_if.test | RUN | 0.432045 | 1.209392 | 1.614688 | 0.001977 | 0.001603 | 0.002030 |
| replace.test | RUN | 0.429482 | 1.137939 | 1.518458 | 0.001963 | 0.002214 | 0.001923 |
| replace_if.test | RUN | 0.413895 | 1.124161 | 1.460898 | 0.002655 | 0.002124 | 0.002044 |
| reverse_fold.test | RUN | 0.657698 | 1.652523 | 2.543707 | 0.002063 | 0.002084 | 0.002209 |
| reverse_iter_fold.test | RUN | 0.668770 | 1.681334 | 2.671698 | 0.001936 | 0.001599 | 0.001996 |
| reverse.test | RUN | 0.420385 | 1.187161 | 1.555654 | 0.001696 | 0.001973 | 0.001958 |
| segmented_for_each.test | RUN | 0.694567 | 2.208942 | 3.081055 | 0.001920 | 0.001944 | 0.001810 |
| segmented_find.test | RUN | 0.458602 | 1.222877 | 1.771817 | 0.001956 | 0.001998 | 0.001413 |
| segmented_find_if.test | RUN | 0.468162 | 1.181800 | 1.763380 | 0.001884 | 0.002039 | 0.001912 |
| segmented_fold.test | RUN | 0.560739 | 1.547846 | 2.224180 | 0.002096 | 0.001999 | 0.002036 |
| transform.test | RUN | 0.443273 | 1.210631 | 1.613033 | 0.002530 | 0.001976 | 0.002059 |
| join.test | RUN | 0.341378 | 0.768889 | 1.142104 | 0.001904 | 0.002176 | 0.002017 |
| zip.test | RUN | 0.581202 | 1.417475 | 2.138379 | 0.001960 | 0.002049 | 0.001937 |
| zip2.test | RUN | 0.565355 | 1.410094 | 2.020173 | 0.001876 | 0.002146 | 0.002031 |
| zip_ignore.test | RUN | 0.427089 | 0.927670 | 1.401001 | 0.001508 | 0.001846 | 0.002087 |
| flatten.test | RUN | 0.395371 | 1.055050 | 1.429014 | 0.001823 | 0.002144 | 0.002076 |
| ticket-5490.test | COMPILE | 0.211734 | 0.459512 | 0.640891 | — | — | — |
| as_deque.test | RUN | 0.400994 | 0.999224 | 1.491470 | 0.002145 | 0.002002 | 0.001982 |
| as_list.test | RUN | 0.436839 | 1.204467 | 1.613278 | 0.002061 | 0.001943 | 0.002104 |
| as_map.test | RUN | 0.435212 | 1.196994 | 1.595222 | 0.001754 | 0.001913 | 0.001948 |
| as_map_assoc.test | RUN | 0.426551 | 1.134397 | 1.526364 | 0.001725 | 0.002143 | 0.001926 |
| as_set.test | RUN | 0.497381 | 1.380586 | 1.814880 | 0.002013 | 0.001884 | 0.001761 |
| as_vector.test | RUN | 0.447635 | 1.223810 | 1.679244 | 0.001778 | 0.001904 | 0.001901 |
| boost_tuple.test | RUN | 0.458728 | 1.255928 | 1.649384 | 0.001844 | 0.001786 | 0.001924 |
| boost_tuple_iterator.test | RUN | 0.307167 | 0.756031 | 1.051395 | 0.001942 | 0.001890 | 0.001415 |
| cons.test | RUN | 0.562242 | 1.390108 | 1.969478 | 0.001829 | 0.001934 | 0.001886 |
| convert_boost_tuple.test | RUN | 0.353914 | 1.064027 | 1.305143 | 0.001744 | 0.001935 | 0.001926 |
| convert_deque.test | RUN | 0.366479 | 1.031417 | 1.278468 | 0.001726 | 0.001742 | 0.001763 |
| convert_list.test | RUN | 0.359852 | 1.068334 | 1.285143 | 0.001910 | 0.001863 | 0.001919 |
| convert_std_pair.test | RUN | 0.375006 | 1.053771 | 1.287790 | 0.001910 | 0.001800 | 0.001768 |
| convert_std_tuple.test | RUN | 0.356108 | 1.025971 | 1.279313 | 0.001768 | 0.001861 | 0.001616 |
| convert_vector.test | RUN | 0.360984 | 1.052047 | 1.249767 | 0.001744 | 0.001766 | 0.001795 |
| filter_view.test | RUN | 0.429492 | 1.103147 | 1.531287 | 0.001970 | 0.001969 | 0.002037 |
| hash.test | RUN | 0.425399 | 1.005358 | 1.465275 | 0.001777 | 0.002028 | 0.001734 |
| io.test | RUN | 0.455935 | 1.373532 | 1.733665 | 0.002096 | 0.002308 | 0.002349 |
| iterator_range.test | RUN | 0.397867 | 1.051117 | 1.444515 | 0.001749 | 0.001747 | 0.002049 |
| joint_view.test | RUN | 0.541851 | 1.725735 | 2.115945 | 0.002114 | 0.002036 | 0.001828 |
| list_comparison.test | RUN | 0.316650 | 0.728985 | 1.070925 | 0.002004 | 0.002008 | 0.001825 |
| list_construction.test | RUN | 0.308202 | 0.740675 | 1.058035 | 0.001812 | 0.001902 | 0.001930 |
| list_copy.test | RUN | 0.468571 | 1.278604 | 1.773959 | 0.001864 | 0.002136 | 0.002090 |
| list_iterator.test | RUN | 0.307789 | 0.710799 | 0.992180 | 0.001691 | 0.001912 | 0.001992 |
| list_hash.test | RUN | 0.417814 | 1.370584 | 1.489483 | 0.001904 | 0.002098 | 0.002036 |
| list_make.test | RUN | 0.334678 | 0.806330 | 1.133886 | 0.001801 | 0.001839 | 0.001986 |
| list_misc.test | RUN | 0.416739 | 0.913706 | 1.350309 | 0.001776 | 0.001943 | 0.001964 |
| list_mutate.test | RUN | 0.286350 | 0.605243 | 0.915524 | 0.002054 | 0.002084 | 0.002026 |
| list_nest.test | RUN | 0.575883 | 1.732772 | 2.494835 | 0.001813 | 0.002026 | 0.001901 |
| list_tie.test | RUN | 0.310867 | 0.743553 | 1.017938 | 0.001922 | 0.002153 | 0.002090 |
| list_value_at.test | RUN | 0.322251 | 0.654491 | 0.950308 | 0.001852 | 0.002058 | 0.002222 |
| deque_comparison.test | RUN | 0.306294 | 0.760524 | 1.134720 | 0.001778 | 0.001809 | 0.001692 |
| deque_construction.test | RUN | 0.316650 | 0.703874 | 1.053220 | 0.002194 | 0.001982 | 0.001886 |
| deque_copy.test | RUN | 0.461694 | 1.198226 | 1.617032 | 0.001732 | 0.001882 | 0.002082 |
| deque_iterator.test | RUN | 0.308828 | 0.796620 | 1.029431 | 0.001852 | 0.001742 | 0.002019 |
| deque_hash.test | RUN | 0.430230 | 1.306908 | 1.456153 | 0.001748 | 0.002128 | 0.002090 |
| deque_is_constructible.test | COMPILE | 0.162521 | 0.352018 | 0.473491 | — | — | — |
| deque_make.test | RUN | 0.317792 | 0.730399 | 1.107670 | 0.001827 | 0.001954 | 0.002009 |
| deque_misc.test | RUN | 0.402785 | 0.947427 | 1.339962 | 0.001674 | 0.002066 | 0.001812 |
| deque_move.test | RUN | 0.320046 | 0.774155 | 1.041538 | 0.001814 | 0.002136 | 0.002020 |
| deque_mutate.test | RUN | 0.284654 | 0.622432 | 0.937444 | 0.002034 | 0.001856 | 0.002021 |
| deque_nest.test | RUN | 0.808669 | 2.777386 | 3.750319 | 0.001936 | 0.002093 | 0.001858 |
| deque_tie.test | RUN | 0.291813 | 0.708632 | 0.984733 | 0.002078 | 0.001753 | 0.001988 |
| deque_value_at.test | RUN | 0.286090 | 0.635500 | 0.973916 | 0.001373 | 0.002116 | 0.001802 |
| front_extended_deque.test | RUN | 0.431459 | 0.965324 | 1.453218 | 0.002104 | 0.002043 | 0.002125 |
| back_extended_deque.test | RUN | 0.419627 | 1.035795 | 1.441073 | 0.002096 | 0.001892 | 0.002074 |
| make_list.test | RUN | 0.325731 | 0.787679 | 1.142810 | 0.001725 | 0.002136 | 0.002217 |
| make_vector.test | RUN | 0.310630 | 0.771281 | 1.080715 | 0.001730 | 0.002134 | 0.002023 |
| map.test | RUN | 0.437734 | 1.151779 | 1.565120 | 0.002004 | 0.001936 | 0.001868 |
| map_comparison.test | RUN | 0.328368 | 0.764351 | 1.026848 | 0.001852 | 0.001919 | 0.002028 |
| map_construction.test | RUN | 0.313735 | 0.765493 | 1.063192 | 0.001352 | 0.002170 | 0.001764 |
| map_copy.test | RUN | 0.372584 | 0.969085 | 1.321542 | 0.001930 | 0.001884 | 0.002006 |
| map_misc.test | RUN | 0.405049 | 0.929665 | 1.334655 | 0.001785 | 0.001517 | 0.001608 |
| map_move.test | RUN | 0.321957 | 0.789604 | 1.074392 | 0.001700 | 0.002214 | 0.001618 |
| map_mutate.test | RUN | 0.293865 | 0.620646 | 0.953268 | 0.001819 | 0.001845 | 0.001717 |
| map_tie.test | RUN | 0.305064 | 0.654124 | 0.943843 | 0.001992 | 0.001905 | 0.002026 |
| nil.test | RUN | 0.207276 | 0.446633 | 0.679240 | 0.001971 | 0.002222 | 0.002078 |
| nview.test | RUN | 0.394390 | 0.947181 | 1.347886 | 0.001814 | 0.002106 | 0.001970 |
| reverse_view.test | RUN | 0.515226 | 1.520279 | 1.967916 | 0.001952 | 0.001974 | 0.001911 |
| segmented_iterator_range.test | RUN | 0.621505 | 1.798020 | 2.445359 | 0.001989 | 0.002047 | 0.001836 |
| set.test | RUN | 0.408795 | 1.055925 | 1.360377 | 0.001837 | 0.001892 | 0.002002 |
| single_view.test | RUN | 0.363280 | 0.977548 | 1.257142 | 0.002080 | 0.002242 | 0.002212 |
| std_pair.test | RUN | 0.463000 | 1.179394 | 1.597594 | 0.002062 | 0.002144 | 0.001726 |
| boost_array.test | RUN | 0.367749 | 0.818672 | 1.208015 | 0.001776 | 0.002086 | 0.001930 |
| array.test | RUN | 0.379808 | 0.854921 | 1.213260 | 0.001974 | 0.002057 | 0.001976 |
| std_array.test | RUN | 0.374483 | 0.851530 | 1.178701 | 0.002040 | 0.002134 | 0.001976 |
| tuple_comparison.test | RUN | 0.338552 | 0.791834 | 1.104306 | 0.001918 | 0.002088 | 0.001801 |
| tuple_construction.test | RUN | 0.343518 | 0.786773 | 1.134587 | 0.001912 | 0.001945 | 0.001727 |
| tuple_conversion.test | RUN | 0.723705 | 2.376260 | 3.557083 | 0.001748 | 0.002034 | 0.001918 |
| tuple_copy.test | RUN | 0.506466 | 1.388262 | 1.886265 | 0.001847 | 0.001803 | 0.001864 |
| tuple_element.test | RUN | 0.324862 | 0.751612 | 1.084165 | 0.001938 | 0.001890 | 0.001496 |
| tuple_make.test | RUN | 0.352799 | 0.853433 | 1.178816 | 0.002029 | 0.002116 | 0.001708 |
| tuple_misc.test | RUN | 0.429227 | 0.988651 | 1.375794 | 0.002236 | 0.001944 | 0.001994 |
| tuple_mutate.test | RUN | 0.308209 | 0.664976 | 1.012532 | 0.002136 | 0.001711 | 0.001949 |
| tuple_nest.test | RUN | 1.164973 | 4.720207 | 6.564117 | 0.001626 | 0.001979 | 0.002004 |
| tuple_hash.test | RUN | 0.438828 | 1.355037 | 1.505846 | 0.002068 | 0.002154 | 0.001826 |
| tuple_tie.test | RUN | 0.331246 | 0.770496 | 1.107843 | 0.001867 | 0.002078 | 0.002019 |
| tuple_traits__maybe_variadic.test | RUN | 0.373312 | 0.907797 | 1.208530 | 0.001898 | 0.002002 | 0.001534 |
| tuple_traits__no_variadic.test | RUN | 0.373404 | 0.949286 | 1.247210 | 0.001695 | 0.002046 | 0.002052 |
| transform_view.test | RUN | 0.516258 | 1.532581 | 1.924041 | 0.001826 | 0.001989 | 0.002034 |
| identity_view.test | RUN | 0.500439 | 1.378755 | 1.890772 | 0.001722 | 0.001794 | 0.001861 |
| vector_comparison.test | RUN | 0.313801 | 0.790865 | 1.062847 | 0.001666 | 0.001856 | 0.001475 |
| vector_construction.test | RUN | 0.323164 | 0.708717 | 1.125648 | 0.001835 | 0.002120 | 0.001942 |
| vector_conversion.test | RUN | 0.829488 | 3.113256 | 4.593296 | 0.002051 | 0.001889 | 0.002020 |
| vector_copy.test | RUN | 0.481622 | 1.378917 | 1.931340 | 0.002130 | 0.002104 | 0.001880 |
| vector_iterator.test | RUN | 0.302814 | 0.773443 | 1.014614 | 0.001731 | 0.001989 | 0.001644 |
| vector_make.test | RUN | 0.317969 | 0.811394 | 1.084278 | 0.001703 | 0.002104 | 0.001878 |
| vector_misc.test | RUN | 0.406993 | 1.028008 | 1.376023 | 0.001830 | 0.001812 | 0.002103 |
| vector_move.test | RUN | 0.316574 | 0.774073 | 1.074283 | 0.001984 | 0.001789 | 0.001800 |
| vector_mutate.test | RUN | 0.290673 | 0.643153 | 0.948623 | 0.001645 | 0.001874 | 0.001846 |
| vector_n.test | RUN | 0.358065 | 0.803973 | 1.242041 | 0.002089 | 0.002205 | 0.002088 |
| vector_nest.test | RUN | 1.219286 | 4.917097 | 6.745719 | 0.001868 | 0.001937 | 0.001726 |
| vector_hash.test | RUN | 0.420916 | 1.369613 | 1.461722 | 0.002053 | 0.002203 | 0.001451 |
| vector_tie.test | RUN | 0.308594 | 0.728945 | 1.057651 | 0.001898 | 0.001920 | 0.001865 |
| vector_traits__maybe_variadic.test | RUN | 0.356180 | 0.859916 | 1.031194 | 0.002124 | 0.002002 | 0.001993 |
| vector_traits__no_variadic.test | RUN | 0.356404 | 0.911079 | 1.184619 | 0.002006 | 0.002012 | 0.001910 |
| vector_value_at.test | RUN | 0.300007 | 0.676970 | 0.969770 | 0.001886 | 0.001950 | 0.001972 |
| zip_view.test | RUN | 0.638324 | 1.574187 | 2.411301 | 0.002042 | 0.001766 | 0.001728 |
| zip_view2.test | RUN | 0.484899 | 1.317442 | 1.871985 | 0.002373 | 0.001801 | 0.001884 |
| zip_view_ignore.test | RUN | 0.476444 | 1.159478 | 1.653798 | 0.001954 | 0.001914 | 0.002164 |
| repetitive_view.test | RUN | 0.806009 | 2.047167 | 3.087103 | 0.001930 | 0.002236 | 0.001773 |
| deduce_sequence.test | RUN | 0.368129 | 0.864245 | 1.348390 | 0.001641 | 0.001784 | 0.002074 |
| adapt_adt_named.test | RUN | 0.453646 | 1.225438 | 1.545032 | 0.001648 | 0.002144 | 0.002040 |
| adapt_adt_named_empty.test | RUN | 0.403192 | 0.986455 | 1.315454 | 0.001966 | 0.001922 | 0.001693 |
| adapt_adt.test | RUN | 0.497116 | 1.608561 | 1.881308 | 0.002112 | 0.002218 | 0.001924 |
| adapt_adt_empty.test | RUN | 0.376974 | 0.975668 | 1.339013 | 0.001804 | 0.001838 | 0.002096 |
| adapt_assoc_adt_named.test | RUN | 0.496475 | 1.234878 | 1.727554 | 0.001866 | 0.002130 | 0.002146 |
| adapt_assoc_adt_named_empty.test | RUN | 0.383409 | 0.949866 | 1.317242 | 0.001893 | 0.002120 | 0.002091 |
| adapt_assoc_adt.test | RUN | 0.504761 | 1.316272 | 1.749514 | 0.001753 | 0.002090 | 0.001702 |
| adapt_assoc_adt_empty.test | RUN | 0.382592 | 0.960288 | 1.327417 | 0.001972 | 0.002050 | 0.002138 |
| adapt_assoc_struct_named.test | RUN | 0.491838 | 1.253529 | 1.672593 | 0.002001 | 0.002042 | 0.001834 |
| adapt_assoc_struct_named_empty.test | RUN | 0.393705 | 0.965113 | 1.305161 | 0.001731 | 0.002224 | 0.002044 |
| adapt_assoc_struct.test | RUN | 0.443847 | 1.178577 | 1.557599 | 0.001889 | 0.001756 | 0.001977 |
| adapt_assoc_struct_empty.test | RUN | 0.371656 | 0.962407 | 1.307510 | 0.002038 | 0.002148 | 0.002088 |
| adapt_assoc_tpl_adt.test | RUN | 0.511633 | 1.385836 | 1.820402 | 0.001879 | 0.002220 | 0.001540 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.398994 | 1.007149 | 1.298843 | 0.001925 | 0.002154 | 0.002134 |
| adapt_assoc_tpl_struct.test | RUN | 0.421477 | 1.129904 | 1.517342 | 0.002009 | 0.002066 | 0.001739 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.382326 | 0.959778 | 1.311188 | 0.001917 | 0.002058 | 0.001762 |
| adapt_struct_named.test | RUN | 0.434151 | 1.175274 | 1.535555 | 0.002142 | 0.002128 | 0.001841 |
| adapt_struct_named_empty.test | RUN | 0.385726 | 0.963248 | 1.324935 | 0.001760 | 0.002014 | 0.002074 |
| adapt_struct.test | RUN | 0.475364 | 1.360247 | 1.743014 | 0.002018 | 0.002152 | 0.002061 |
| adapt_struct_empty.test | RUN | 0.380964 | 0.979430 | 1.298762 | 0.002094 | 0.001970 | 0.001974 |
| adapt_tpl_adt.test | RUN | 0.503109 | 1.560465 | 1.807607 | 0.001736 | 0.001944 | 0.001887 |
| adapt_tpl_adt_empty.test | RUN | 0.391271 | 0.959316 | 1.326090 | 0.001849 | 0.002126 | 0.002030 |
| adapt_tpl_struct.test | RUN | 0.404490 | 1.130572 | 1.423851 | 0.001874 | 0.001719 | 0.001952 |
| adapt_tpl_struct_empty.test | RUN | 0.382373 | 0.969654 | 1.303594 | 0.001746 | 0.002084 | 0.002100 |
| adt_attribute_proxy.test | RUN | 0.429365 | 0.992010 | 1.380976 | 0.002060 | 0.002146 | 0.001893 |
| define_struct.test | RUN | 0.515109 | 1.333353 | 1.826297 | 0.001968 | 0.002054 | 0.001935 |
| define_struct_empty.test | RUN | 0.460371 | 1.077562 | 1.543202 | 0.001926 | 0.002176 | 0.001818 |
| define_struct_move.test | RUN | 0.293351 | 0.638679 | 0.918333 | 0.001733 | 0.002157 | 0.001666 |
| define_struct_inline.test | RUN | 0.544129 | 1.606068 | 2.025638 | 0.001868 | 0.001890 | 0.002074 |
| define_struct_inline_empty.test | RUN | 0.459161 | 1.157792 | 1.546746 | 0.001813 | 0.001858 | 0.002122 |
| define_struct_inline_move.test | RUN | 0.296097 | 0.614271 | 0.954007 | 0.002077 | 0.001956 | 0.001968 |
| define_assoc_struct.test | RUN | 0.492356 | 1.280744 | 1.767965 | 0.002110 | 0.002143 | 0.002086 |
| define_assoc_struct_empty.test | RUN | 0.451646 | 1.122394 | 1.537968 | 0.001979 | 0.001916 | 0.002101 |
| define_assoc_struct_move.test | RUN | 0.291296 | 0.603169 | 0.901975 | 0.001790 | 0.002128 | 0.002086 |
| define_tpl_struct.test | RUN | 0.513815 | 1.274334 | 1.730073 | 0.002108 | 0.001880 | 0.001577 |
| define_tpl_struct_empty.test | RUN | 0.473477 | 1.118962 | 1.531878 | 0.001976 | 0.001928 | 0.002131 |
| define_tpl_struct_move.test | RUN | 0.303155 | 0.661588 | 0.952912 | 0.002163 | 0.001950 | 0.001731 |
| define_tpl_struct_inline.test | RUN | 0.532555 | 1.517665 | 1.891748 | 0.001909 | 0.001855 | 0.001936 |
| define_tpl_struct_inline_empty.test | RUN | 0.462061 | 1.053554 | 1.504840 | 0.002084 | 0.001768 | 0.002037 |
| define_tpl_struct_inline_move.test | RUN | 0.304619 | 0.676377 | 0.972721 | 0.002001 | 0.001734 | 0.001942 |
| define_assoc_tpl_struct.test | RUN | 0.503376 | 1.292384 | 1.758704 | 0.002120 | 0.002043 | 0.001942 |
| define_assoc_tpl_struct_empty.test | RUN | 0.450483 | 1.113329 | 1.541594 | 0.001888 | 0.002378 | 0.001840 |
| define_assoc_tpl_struct_move.test | RUN | 0.297507 | 0.631937 | 0.928560 | 0.001907 | 0.001939 | 0.002118 |
| std_tuple.test | RUN | 0.321198 | 0.707125 | 0.986397 | 0.002006 | 0.001884 | 0.002208 |
| std_tuple_iterator.test | RUN | 0.307738 | 0.758152 | 1.036987 | 0.002001 | 0.001702 | 0.001978 |
| ref_vector.test | RUN | 0.349908 | 0.766722 | 1.059870 | 0.001904 | 0.001902 | 0.001910 |
| flatten_view.test | RUN | 0.365301 | 0.939207 | 1.307951 | 0.001585 | 0.002075 | 0.002022 |
| github-159.test | COMPILE | 0.172515 | 0.349754 | 0.470500 | — | — | — |
| github-176.test | RUN | 0.341192 | 0.836848 | 1.093414 | 0.001968 | 0.002118 | 0.001930 |
| size.test | COMPILE | 0.289645 | 0.571436 | 0.871622 | — | — | — |
| fused.test | RUN | 0.419218 | 0.892587 | 1.319456 | 0.001979 | 0.001828 | 0.002030 |
| fused_function_object.test | RUN | 0.301616 | 0.689717 | 0.980453 | 0.002014 | 0.001991 | 0.002058 |
| fused_procedure.test | RUN | 0.384412 | 0.860931 | 1.267805 | 0.002061 | 0.002132 | 0.001714 |
| unfused.test | RUN | 0.322005 | 0.677853 | 0.986638 | 0.001838 | 0.001888 | 0.001820 |
| unfused_typed.test | RUN | 0.319810 | 0.759619 | 1.048666 | 0.002026 | 0.002154 | 0.002090 |
| make_fused.test | RUN | 0.410399 | 0.922845 | 1.301453 | 0.001768 | 0.001807 | 0.001288 |
| make_fused_function_object.test | RUN | 0.312187 | 0.660299 | 1.020054 | 0.001808 | 0.002092 | 0.001686 |
| make_fused_procedure.test | RUN | 0.397653 | 0.877650 | 1.279255 | 0.002026 | 0.001972 | 0.002173 |
| make_unfused.test | RUN | 0.308204 | 0.665024 | 0.993669 | 0.002006 | 0.002022 | 0.002068 |
| invoke.test | RUN | 0.766820 | 2.459956 | 3.372434 | 0.001760 | 0.001731 | 0.001905 |
| invoke_function_object.test | RUN | 0.387065 | 0.869020 | 1.315860 | 0.002092 | 0.002088 | 0.002134 |
| invoke_procedure.test | RUN | 0.615094 | 1.822284 | 2.526362 | 0.001740 | 0.001522 | 0.002050 |
| swap.test | RUN | 0.484343 | 1.157993 | 1.674204 | 0.001796 | 0.001946 | 0.002132 |
| is_sequence.test | COMPILE | 0.079033 | 0.165575 | 0.200537 | — | — | — |
| is_view.test | COMPILE | 0.079926 | 0.163874 | 0.201886 | — | — | — |
| pair_deque.test | COMPILE | 0.164921 | 0.390135 | 0.509030 | — | — | — |
| pair_list.test | COMPILE | 0.166624 | 0.347122 | 0.457746 | — | — | — |
| pair_map.test | COMPILE | 0.171084 | 0.369333 | 0.537205 | — | — | — |
| pair_set.test | COMPILE | 0.176536 | 0.367553 | 0.504449 | — | — | — |
| pair_vector.test | COMPILE | 0.172162 | 0.367866 | 0.489040 | — | — | — |
| pair_nest.test | COMPILE | 0.069095 | 0.144427 | 0.188753 | — | — | — |
| index_sequence.test | COMPILE | 0.059475 | 0.105802 | 0.137976 | — | — | — |
| and.test | COMPILE | 0.046688 | 0.080177 | 0.093487 | — | — | — |
| tag_of.test | COMPILE | 0.077107 | 0.155893 | 0.190001 | — | — | — |
| unused.test | COMPILE | 0.043135 | 0.101965 | 0.114740 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.072330 | 0.144057 | 0.158156 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.046876 | 0.108551 | 0.177300 | — | — | — |
| quick.test | RUN | 0.196065 | 0.477604 | 0.606813 | 0.000728 | 0.001381 | 0.001531 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.004×, 1.001× | 1.001× |
| clang | 1.000× | 0.999×, 1.000× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001239s | 0.001244s | 0.001239s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001220s | 0.001252s | 0.001267s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001197s | 0.001253s | 0.001279s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001192s | 0.001217s | 0.001260s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001215s | 0.001268s | 0.001266s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001264s | 0.001284s | 0.001241s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001254s | 0.001238s | 0.001239s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001259s | 0.001214s | 0.001250s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001240s | 0.001300s | 0.001233s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001211s | 0.001276s | 0.001195s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001248s | 0.001270s | 0.001227s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001249s | 0.001286s | 0.001221s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001225s | 0.001230s | 0.001226s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001213s | 0.001248s | 0.001223s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001223s | 0.001288s | 0.001243s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001222s | 0.001242s | 0.001234s | byte equality observed |
| adapt_struct.test | 10 | 0.001227s | 0.001251s | 0.001235s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001226s | 0.001298s | 0.001243s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001238s | 0.001297s | 0.001280s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001265s | 0.001265s | 0.001208s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001230s | 0.001237s | 0.001268s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001275s | 0.001275s | 0.001250s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001265s | 0.001206s | 0.001270s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001226s | 0.001235s | 0.001273s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.001229s | 0.001156s | 0.001208s | byte equality observed |
| all.test | 10 | 0.001201s | 0.001215s | 0.001247s | byte equality observed |
| any.test | 10 | 0.001217s | 0.001202s | 0.001234s | byte equality observed |
| array.test | 10 | 0.001211s | 0.001230s | 0.001213s | byte equality observed |
| as_deque.test | 10 | 0.001219s | 0.001233s | 0.001218s | byte equality observed |
| as_list.test | 10 | 0.001220s | 0.001232s | 0.001243s | byte equality observed |
| as_map.test | 10 | 0.001284s | 0.001289s | 0.001271s | byte equality observed |
| as_map_assoc.test | 10 | 0.001278s | 0.001242s | 0.001238s | byte equality observed |
| as_set.test | 10 | 0.001241s | 0.001259s | 0.001243s | byte equality observed |
| as_vector.test | 10 | 0.001276s | 0.001270s | 0.001220s | byte equality observed |
| back_extended_deque.test | 10 | 0.001224s | 0.001205s | 0.001184s | byte equality observed |
| boost_array.test | 10 | 0.001218s | 0.001139s | 0.001197s | byte equality observed |
| boost_tuple.test | 10 | 0.001227s | 0.001252s | 0.001225s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001291s | 0.001204s | 0.001240s | byte equality observed |
| clear.test | 10 | 0.001226s | 0.001203s | 0.001231s | byte equality observed |
| cons.test | 10 | 0.001222s | 0.001271s | 0.001303s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001181s | 0.001250s | 0.001226s | byte equality observed |
| convert_deque.test | 10 | 0.001213s | 0.001207s | 0.001205s | byte equality observed |
| convert_list.test | 10 | 0.001209s | 0.001231s | 0.001233s | byte equality observed |
| convert_std_pair.test | 10 | 0.001215s | 0.001253s | 0.001222s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001209s | 0.001193s | 0.001216s | byte equality observed |
| convert_vector.test | 8 | 0.001228s | 0.001250s | 0.001261s | byte equality observed |
| copy.test | 9 | 0.001216s | 0.001255s | 0.001247s | byte equality observed |
| count.test | 10 | 0.001219s | 0.001184s | 0.001175s | byte equality observed |
| count_if.test | 10 | 0.001223s | 0.001196s | 0.001202s | byte equality observed |
| deduce_sequence.test | 10 | 0.001195s | 0.001242s | 0.001251s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001254s | 0.001255s | 0.001248s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001231s | 0.001212s | 0.001254s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001219s | 0.001259s | 0.001238s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001217s | 0.001252s | 0.001230s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001215s | 0.001249s | 0.001223s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.001240s | 0.001209s | 0.001195s | byte equality observed |
| define_struct.test | 10 | 0.001253s | 0.001255s | 0.001255s | byte equality observed |
| define_struct_empty.test | 10 | 0.001255s | 0.001283s | 0.001237s | byte equality observed |
| define_struct_inline.test | 10 | 0.001281s | 0.001274s | 0.001234s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001274s | 0.001217s | 0.001224s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001217s | 0.001277s | 0.001204s | byte equality observed |
| define_struct_move.test | 10 | 0.001196s | 0.001218s | 0.001200s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001275s | 0.001241s | 0.001276s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001277s | 0.001277s | 0.001253s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001242s | 0.001260s | 0.001231s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001207s | 0.001211s | 0.001265s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001184s | 0.001206s | 0.001260s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001256s | 0.001228s | 0.001198s | byte equality observed |
| deque_comparison.test | 10 | 0.001231s | 0.001248s | 0.001206s | byte equality observed |
| deque_construction.test | 10 | 0.001220s | 0.001227s | 0.001199s | byte equality observed |
| deque_copy.test | 10 | 0.001205s | 0.001260s | 0.001214s | byte equality observed |
| deque_hash.test | 10 | 0.001235s | 0.001243s | 0.001266s | byte equality observed |
| deque_iterator.test | 10 | 0.001213s | 0.001209s | 0.001220s | byte equality observed |
| deque_make.test | 10 | 0.001246s | 0.001208s | 0.001209s | byte equality observed |
| deque_misc.test | 10 | 0.001205s | 0.001250s | 0.001219s | byte equality observed |
| deque_move.test | 8 | 0.001208s | 0.001221s | 0.001215s | byte equality observed |
| deque_mutate.test | 8 | 0.001199s | 0.001169s | 0.001207s | byte equality observed |
| deque_nest.test | 10 | 0.001207s | 0.001164s | 0.001210s | byte equality observed |
| deque_tie.test | 10 | 0.001269s | 0.001191s | 0.001174s | byte equality observed |
| deque_value_at.test | 10 | 0.001199s | 0.001189s | 0.001235s | byte equality observed |
| erase.test | 8 | 0.001224s | 0.001295s | 0.001254s | byte equality observed |
| erase_key.test | 10 | 0.001261s | 0.001300s | 0.001280s | byte equality observed |
| filter.test | 10 | 0.001209s | 0.001262s | 0.001311s | byte equality observed |
| filter_if.test | 10 | 0.001258s | 0.001273s | 0.001274s | byte equality observed |
| filter_view.test | 10 | 0.001235s | 0.001260s | 0.001256s | byte equality observed |
| find.test | 9 | 0.001235s | 0.001277s | 0.001270s | byte equality observed |
| find_if.test | 10 | 0.001267s | 0.001243s | 0.001290s | byte equality observed |
| flatten.test | 10 | 0.001234s | 0.001225s | 0.001261s | byte equality observed |
| flatten_view.test | 10 | 0.001222s | 0.001247s | 0.001264s | byte equality observed |
| fold.test | 9 | 0.001214s | 0.001226s | 0.001313s | byte equality observed |
| for_each.test | 10 | 0.001253s | 0.001202s | 0.001256s | byte equality observed |
| front_extended_deque.test | 10 | 0.001180s | 0.001223s | 0.001216s | byte equality observed |
| fused.test | 10 | 0.001231s | 0.001241s | 0.001244s | byte equality observed |
| fused_function_object.test | 10 | 0.001216s | 0.001189s | 0.001230s | byte equality observed |
| fused_procedure.test | 10 | 0.001225s | 0.001162s | 0.001263s | byte equality observed |
| github-176.test | 10 | 0.001207s | 0.001153s | 0.001217s | byte equality observed |
| hash.test | 10 | 0.001205s | 0.001182s | 0.001206s | byte equality observed |
| identity_view.test | 10 | 0.001255s | 0.001219s | 0.001234s | byte equality observed |
| insert.test | 10 | 0.001281s | 0.001225s | 0.001272s | byte equality observed |
| insert_range.test | 10 | 0.001246s | 0.001203s | 0.001292s | byte equality observed |
| invoke.test | 10 | 0.001205s | 0.001200s | 0.001175s | byte equality observed |
| invoke_function_object.test | 10 | 0.001227s | 0.001188s | 0.001168s | byte equality observed |
| invoke_procedure.test | 10 | 0.001194s | 0.001185s | 0.001173s | byte equality observed |
| io.test | 10 | 0.001358s | 0.001345s | 0.001348s | byte equality observed |
| iter_fold.test | 9 | 0.001261s | 0.001239s | 0.001234s | byte equality observed |
| iterator_range.test | 10 | 0.001228s | 0.001260s | 0.001218s | byte equality observed |
| join.test | 10 | 0.001175s | 0.001194s | 0.001213s | byte equality observed |
| joint_view.test | 10 | 0.001269s | 0.001240s | 0.001251s | byte equality observed |
| list_comparison.test | 10 | 0.001238s | 0.001193s | 0.001212s | byte equality observed |
| list_construction.test | 10 | 0.001189s | 0.001222s | 0.001227s | byte equality observed |
| list_copy.test | 10 | 0.001245s | 0.001202s | 0.001209s | byte equality observed |
| list_hash.test | 10 | 0.001238s | 0.001247s | 0.001198s | byte equality observed |
| list_iterator.test | 10 | 0.001204s | 0.001176s | 0.001236s | byte equality observed |
| list_make.test | 10 | 0.001213s | 0.001235s | 0.001179s | byte equality observed |
| list_misc.test | 10 | 0.001240s | 0.001280s | 0.001196s | byte equality observed |
| list_mutate.test | 10 | 0.001261s | 0.001231s | 0.001234s | byte equality observed |
| list_nest.test | 10 | 0.001185s | 0.001214s | 0.001191s | byte equality observed |
| list_tie.test | 10 | 0.001188s | 0.001208s | 0.001255s | byte equality observed |
| list_value_at.test | 10 | 0.001205s | 0.001188s | 0.001211s | byte equality observed |
| make_fused.test | 10 | 0.001233s | 0.001273s | 0.001184s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001204s | 0.001240s | 0.001177s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001188s | 0.001227s | 0.001258s | byte equality observed |
| make_list.test | 10 | 0.001211s | 0.001196s | 0.001264s | byte equality observed |
| make_unfused.test | 10 | 0.001223s | 0.001201s | 0.001169s | byte equality observed |
| make_vector.test | 10 | 0.001229s | 0.001217s | 0.001159s | byte equality observed |
| map.test | 10 | 0.001232s | 0.001203s | 0.001263s | byte equality observed |
| map_comparison.test | 10 | 0.001247s | 0.001281s | 0.001193s | byte equality observed |
| map_construction.test | 10 | 0.001253s | 0.001192s | 0.001179s | byte equality observed |
| map_copy.test | 10 | 0.001213s | 0.001210s | 0.001165s | byte equality observed |
| map_misc.test | 10 | 0.001225s | 0.001250s | 0.001148s | byte equality observed |
| map_move.test | 10 | 0.001208s | 0.001199s | 0.001215s | byte equality observed |
| map_mutate.test | 10 | 0.001185s | 0.001210s | 0.001202s | byte equality observed |
| map_tie.test | 10 | 0.001255s | 0.001198s | 0.001189s | byte equality observed |
| move.test | 10 | 0.001220s | 0.001212s | 0.001235s | byte equality observed |
| nil.test | 10 | 0.001205s | 0.001217s | 0.001196s | byte equality observed |
| none.test | 10 | 0.001226s | 0.001217s | 0.001247s | byte equality observed |
| nview.test | 10 | 0.001218s | 0.001205s | 0.001214s | byte equality observed |
| pop_back.test | 10 | 0.001267s | 0.001321s | 0.001268s | byte equality observed |
| pop_front.test | 10 | 0.001267s | 0.001295s | 0.001277s | byte equality observed |
| push_back.test | 10 | 0.001295s | 0.001260s | 0.001272s | byte equality observed |
| push_front.test | 10 | 0.001257s | 0.001287s | 0.001235s | byte equality observed |
| quick.test | 10 | 0.000574s | 0.001195s | 0.001171s | byte equality observed |
| ref_vector.test | 10 | 0.001213s | 0.001201s | 0.001144s | byte equality observed |
| remove.test | 10 | 0.001248s | 0.001217s | 0.001208s | byte equality observed |
| remove_if.test | 10 | 0.001251s | 0.001201s | 0.001219s | byte equality observed |
| repetitive_view.test | 10 | 0.001189s | 0.001169s | 0.001166s | byte equality observed |
| replace.test | 10 | 0.001263s | 0.001210s | 0.001247s | byte equality observed |
| replace_if.test | 10 | 0.001263s | 0.001200s | 0.001237s | byte equality observed |
| reverse.test | 10 | 0.001270s | 0.001215s | 0.001216s | byte equality observed |
| reverse_fold.test | 10 | 0.001259s | 0.001265s | 0.001191s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001270s | 0.001232s | 0.001250s | byte equality observed |
| reverse_view.test | 10 | 0.001294s | 0.001236s | 0.001242s | byte equality observed |
| segmented_find.test | 10 | 0.001229s | 0.001176s | 0.001250s | byte equality observed |
| segmented_find_if.test | 10 | 0.001216s | 0.001199s | 0.001239s | byte equality observed |
| segmented_fold.test | 10 | 0.001218s | 0.001249s | 0.001216s | byte equality observed |
| segmented_for_each.test | 10 | 0.001229s | 0.001258s | 0.001210s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001256s | 0.001274s | 0.001279s | byte equality observed |
| set.test | 10 | 0.001247s | 0.001235s | 0.001209s | byte equality observed |
| single_view.test | 10 | 0.001231s | 0.001252s | 0.001209s | byte equality observed |
| std_array.test | 10 | 0.001206s | 0.001204s | 0.001204s | byte equality observed |
| std_pair.test | 10 | 0.001228s | 0.001257s | 0.001242s | byte equality observed |
| std_tuple.test | 10 | 0.001225s | 0.001184s | 0.001174s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001213s | 0.001198s | 0.001238s | byte equality observed |
| swap.test | 10 | 0.001273s | 0.001231s | 0.001272s | byte equality observed |
| transform.test | 10 | 0.001249s | 0.001207s | 0.001215s | byte equality observed |
| transform_view.test | 10 | 0.001255s | 0.001294s | 0.001267s | byte equality observed |
| tuple_comparison.test | 10 | 0.001188s | 0.001185s | 0.001205s | byte equality observed |
| tuple_construction.test | 10 | 0.001186s | 0.001197s | 0.001182s | byte equality observed |
| tuple_conversion.test | 10 | 0.001200s | 0.001182s | 0.001204s | byte equality observed |
| tuple_copy.test | 10 | 0.001228s | 0.001208s | 0.001209s | byte equality observed |
| tuple_element.test | 10 | 0.001254s | 0.001252s | 0.001245s | byte equality observed |
| tuple_hash.test | 10 | 0.001209s | 0.001258s | 0.001271s | byte equality observed |
| tuple_make.test | 10 | 0.001239s | 0.001200s | 0.001200s | byte equality observed |
| tuple_misc.test | 10 | 0.001216s | 0.001227s | 0.001238s | byte equality observed |
| tuple_mutate.test | 10 | 0.001208s | 0.001198s | 0.001268s | byte equality observed |
| tuple_nest.test | 10 | 0.001208s | 0.001228s | 0.001220s | byte equality observed |
| tuple_tie.test | 10 | 0.001260s | 0.001190s | 0.001184s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001220s | 0.001237s | 0.001187s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001230s | 0.001200s | 0.001254s | byte equality observed |
| unfused.test | 10 | 0.001198s | 0.001195s | 0.001245s | byte equality observed |
| unfused_typed.test | 10 | 0.001239s | 0.001263s | 0.001177s | byte equality observed |
| vector_comparison.test | 10 | 0.001203s | 0.001206s | 0.001197s | byte equality observed |
| vector_construction.test | 10 | 0.001192s | 0.001207s | 0.001228s | byte equality observed |
| vector_conversion.test | 10 | 0.001230s | 0.001229s | 0.001215s | byte equality observed |
| vector_copy.test | 10 | 0.001241s | 0.001238s | 0.001211s | byte equality observed |
| vector_hash.test | 10 | 0.001182s | 0.001224s | 0.001225s | byte equality observed |
| vector_iterator.test | 10 | 0.001186s | 0.001181s | 0.001222s | byte equality observed |
| vector_make.test | 10 | 0.001199s | 0.001210s | 0.001239s | byte equality observed |
| vector_misc.test | 9 | 0.001208s | 0.001222s | 0.001215s | byte equality observed |
| vector_move.test | 10 | 0.001239s | 0.001205s | 0.001219s | byte equality observed |
| vector_mutate.test | 10 | 0.001176s | 0.001170s | 0.001188s | byte equality observed |
| vector_n.test | 10 | 0.001219s | 0.001223s | 0.001225s | byte equality observed |
| vector_nest.test | 10 | 0.001220s | 0.001176s | 0.001162s | byte equality observed |
| vector_tie.test | 8 | 0.001202s | 0.001168s | 0.001171s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001206s | 0.001210s | 0.001217s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001221s | 0.001214s | 0.001186s | byte equality observed |
| vector_value_at.test | 10 | 0.001186s | 0.001270s | 0.001204s | byte equality observed |
| zip.test | 10 | 0.001223s | 0.001202s | 0.001191s | byte equality observed |
| zip2.test | 10 | 0.001239s | 0.001197s | 0.001194s | byte equality observed |
| zip_ignore.test | 10 | 0.001220s | 0.001198s | 0.001192s | byte equality observed |
| zip_view.test | 10 | 0.001205s | 0.001202s | 0.001222s | byte equality observed |
| zip_view2.test | 10 | 0.001190s | 0.001191s | 0.001223s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001163s | 0.001182s | 0.001198s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
