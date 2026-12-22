# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.488228 | 1.030394 | 1.570104 | 0.001823 | 0.001754 | 0.001624 |
| any.test | RUN | 0.476561 | 0.970469 | 1.516903 | 0.002088 | 0.001764 | 0.001973 |
| clear.test | RUN | 0.344990 | 0.868401 | 1.209902 | 0.001952 | 0.001623 | 0.002019 |
| copy.test | RUN | 0.291419 | 0.655083 | 0.957468 | 0.001976 | 0.002130 | 0.001949 |
| count.test | RUN | 0.329918 | 0.718292 | 1.099608 | 0.002438 | 0.002052 | 0.001692 |
| count_if.test | RUN | 0.310028 | 0.674005 | 0.970702 | 0.002322 | 0.001907 | 0.001640 |
| erase.test | RUN | 0.442520 | 1.187673 | 1.601125 | 0.002089 | 0.001964 | 0.001615 |
| erase_key.test | RUN | 0.432984 | 1.165762 | 1.497113 | 0.001856 | 0.001750 | 0.001650 |
| filter.test | RUN | 0.384616 | 0.979069 | 1.353970 | 0.002120 | 0.002175 | 0.002071 |
| filter_if.test | RUN | 0.424684 | 1.174285 | 1.585495 | 0.002092 | 0.002000 | 0.002038 |
| find.test | RUN | 0.375679 | 0.815376 | 1.227616 | 0.002172 | 0.001780 | 0.001710 |
| find_if.test | RUN | 0.359707 | 0.761853 | 1.154788 | 0.001969 | 0.002070 | 0.001957 |
| fold.test | RUN | 0.394005 | 0.931461 | 1.351650 | 0.002060 | 0.002123 | 0.001838 |
| for_each.test | RUN | 0.344327 | 0.872291 | 1.220504 | 0.002176 | 0.001973 | 0.002046 |
| insert.test | RUN | 0.517279 | 1.460536 | 1.912501 | 0.002162 | 0.001934 | 0.001740 |
| insert_range.test | RUN | 0.517523 | 1.470477 | 1.935756 | 0.001836 | 0.001803 | 0.001819 |
| iter_fold.test | RUN | 0.611825 | 1.415834 | 2.242161 | 0.002095 | 0.002176 | 0.002061 |
| move.test | RUN | 0.306165 | 0.690223 | 0.995957 | 0.001998 | 0.001750 | 0.001786 |
| none.test | RUN | 0.515263 | 1.002449 | 1.570114 | 0.001837 | 0.001940 | 0.001641 |
| pop_back.test | RUN | 0.480647 | 1.282411 | 1.724925 | 0.002065 | 0.002123 | 0.001949 |
| pop_front.test | RUN | 0.395189 | 1.046498 | 1.368531 | 0.002136 | 0.001912 | 0.001694 |
| push_back.test | RUN | 0.493469 | 1.505481 | 1.813065 | 0.002046 | 0.002086 | 0.001968 |
| push_front.test | RUN | 0.445714 | 1.218599 | 1.549451 | 0.001906 | 0.002170 | 0.001949 |
| remove.test | RUN | 0.504703 | 1.434653 | 1.855899 | 0.001920 | 0.001783 | 0.002018 |
| remove_if.test | RUN | 0.441879 | 1.182748 | 1.617228 | 0.001799 | 0.002069 | 0.001737 |
| replace.test | RUN | 0.425122 | 1.139666 | 1.383579 | 0.002102 | 0.002164 | 0.001790 |
| replace_if.test | RUN | 0.416966 | 1.121131 | 1.428018 | 0.002282 | 0.002264 | 0.001958 |
| reverse_fold.test | RUN | 0.642934 | 1.637845 | 2.467965 | 0.002121 | 0.001844 | 0.001801 |
| reverse_iter_fold.test | RUN | 0.666920 | 1.651692 | 2.605909 | 0.001819 | 0.001785 | 0.001684 |
| reverse.test | RUN | 0.422912 | 1.194268 | 1.505868 | 0.002277 | 0.002176 | 0.001675 |
| segmented_for_each.test | RUN | 0.712487 | 2.247376 | 2.977381 | 0.001954 | 0.002192 | 0.001704 |
| segmented_find.test | RUN | 0.450113 | 1.140635 | 1.748130 | 0.002019 | 0.001752 | 0.001604 |
| segmented_find_if.test | RUN | 0.450242 | 1.141912 | 1.711811 | 0.001748 | 0.001709 | 0.001588 |
| segmented_fold.test | RUN | 0.541190 | 1.580051 | 2.172821 | 0.002113 | 0.001928 | 0.001863 |
| transform.test | RUN | 0.438469 | 1.226044 | 1.562977 | 0.001828 | 0.001937 | 0.001928 |
| join.test | RUN | 0.324194 | 0.765655 | 1.113162 | 0.002114 | 0.002020 | 0.001920 |
| zip.test | RUN | 0.562451 | 1.431600 | 2.067858 | 0.002074 | 0.002064 | 0.001866 |
| zip2.test | RUN | 0.534219 | 1.415669 | 1.987607 | 0.001961 | 0.002158 | 0.001890 |
| zip_ignore.test | RUN | 0.416496 | 0.935947 | 1.341637 | 0.001519 | 0.001922 | 0.002024 |
| flatten.test | RUN | 0.393035 | 1.061085 | 1.360360 | 0.002043 | 0.002008 | 0.001878 |
| ticket-5490.test | COMPILE | 0.203800 | 0.459229 | 0.625653 | — | — | — |
| as_deque.test | RUN | 0.394113 | 1.012585 | 1.461009 | 0.001841 | 0.002184 | 0.001947 |
| as_list.test | RUN | 0.452563 | 1.221765 | 1.555830 | 0.002051 | 0.002178 | 0.002172 |
| as_map.test | RUN | 0.438499 | 1.212525 | 1.556552 | 0.001990 | 0.001882 | 0.001894 |
| as_map_assoc.test | RUN | 0.434057 | 1.130810 | 1.453795 | 0.001628 | 0.002188 | 0.002003 |
| as_set.test | RUN | 0.486687 | 1.397247 | 1.843139 | 0.001892 | 0.001788 | 0.001861 |
| as_vector.test | RUN | 0.444194 | 1.227627 | 1.578810 | 0.001837 | 0.002018 | 0.001673 |
| boost_tuple.test | RUN | 0.454281 | 1.240941 | 1.591057 | 0.002008 | 0.002004 | 0.001686 |
| boost_tuple_iterator.test | RUN | 0.311584 | 0.752629 | 0.997228 | 0.001846 | 0.001962 | 0.002124 |
| cons.test | RUN | 0.561622 | 1.375729 | 1.923157 | 0.001888 | 0.001846 | 0.002100 |
| convert_boost_tuple.test | RUN | 0.356710 | 1.042429 | 1.254444 | 0.001898 | 0.001942 | 0.001978 |
| convert_deque.test | RUN | 0.363484 | 1.058335 | 1.236851 | 0.001830 | 0.001810 | 0.001812 |
| convert_list.test | RUN | 0.357903 | 1.073865 | 1.248507 | 0.001891 | 0.001698 | 0.001710 |
| convert_std_pair.test | RUN | 0.373238 | 1.061838 | 1.250652 | 0.001598 | 0.001871 | 0.001608 |
| convert_std_tuple.test | RUN | 0.362544 | 1.047890 | 1.252413 | 0.001768 | 0.001899 | 0.001916 |
| convert_vector.test | RUN | 0.361408 | 1.035677 | 1.234360 | 0.001834 | 0.001916 | 0.001583 |
| filter_view.test | RUN | 0.433447 | 1.098679 | 1.466034 | 0.001954 | 0.002022 | 0.001908 |
| hash.test | RUN | 0.424664 | 0.995711 | 1.487961 | 0.001865 | 0.002090 | 0.001648 |
| io.test | RUN | 0.475461 | 1.374426 | 1.719351 | 0.002052 | 0.002366 | 0.002056 |
| iterator_range.test | RUN | 0.406502 | 1.065943 | 1.388722 | 0.001846 | 0.002124 | 0.001660 |
| joint_view.test | RUN | 0.554211 | 1.769717 | 2.110509 | 0.002198 | 0.002138 | 0.002018 |
| list_comparison.test | RUN | 0.311164 | 0.732004 | 1.064701 | 0.002094 | 0.002126 | 0.001673 |
| list_construction.test | RUN | 0.311283 | 0.722714 | 0.992201 | 0.001748 | 0.002171 | 0.001803 |
| list_copy.test | RUN | 0.466832 | 1.274685 | 1.726902 | 0.001896 | 0.001613 | 0.001834 |
| list_iterator.test | RUN | 0.309453 | 0.719425 | 0.962141 | 0.002092 | 0.002042 | 0.001944 |
| list_hash.test | RUN | 0.432261 | 1.381350 | 1.535182 | 0.002308 | 0.001940 | 0.002193 |
| list_make.test | RUN | 0.327945 | 0.809719 | 1.128031 | 0.001883 | 0.001858 | 0.002014 |
| list_misc.test | RUN | 0.430812 | 0.932112 | 1.333679 | 0.001864 | 0.002136 | 0.001537 |
| list_mutate.test | RUN | 0.295273 | 0.613360 | 0.911374 | 0.002103 | 0.002048 | 0.002076 |
| list_nest.test | RUN | 0.576436 | 1.735848 | 2.444104 | 0.001774 | 0.002160 | 0.002015 |
| list_tie.test | RUN | 0.311854 | 0.700079 | 1.013362 | 0.002092 | 0.002070 | 0.001970 |
| list_value_at.test | RUN | 0.319153 | 0.707069 | 0.960662 | 0.001791 | 0.001930 | 0.002103 |
| deque_comparison.test | RUN | 0.309175 | 0.742068 | 1.118668 | 0.001925 | 0.002102 | 0.001808 |
| deque_construction.test | RUN | 0.312635 | 0.708706 | 1.035011 | 0.001974 | 0.002116 | 0.002017 |
| deque_copy.test | RUN | 0.444302 | 1.204117 | 1.615008 | 0.001772 | 0.001877 | 0.001934 |
| deque_iterator.test | RUN | 0.310106 | 0.759698 | 1.024692 | 0.001916 | 0.002048 | 0.002060 |
| deque_hash.test | RUN | 0.426825 | 1.342371 | 1.467415 | 0.001702 | 0.002227 | 0.002016 |
| deque_is_constructible.test | COMPILE | 0.161696 | 0.336881 | 0.471588 | — | — | — |
| deque_make.test | RUN | 0.322260 | 0.757441 | 1.062919 | 0.002020 | 0.002058 | 0.001773 |
| deque_misc.test | RUN | 0.412661 | 0.921634 | 1.241301 | 0.001892 | 0.001732 | 0.001793 |
| deque_move.test | RUN | 0.316893 | 0.801671 | 1.073121 | 0.001942 | 0.002192 | 0.002038 |
| deque_mutate.test | RUN | 0.287300 | 0.625407 | 0.894005 | 0.001770 | 0.002144 | 0.001728 |
| deque_nest.test | RUN | 0.821389 | 2.770358 | 3.802537 | 0.002002 | 0.001580 | 0.002164 |
| deque_tie.test | RUN | 0.292313 | 0.666094 | 1.014414 | 0.001971 | 0.001889 | 0.002020 |
| deque_value_at.test | RUN | 0.288121 | 0.689388 | 0.940831 | 0.001680 | 0.001958 | 0.001768 |
| front_extended_deque.test | RUN | 0.428267 | 0.934970 | 1.399508 | 0.002024 | 0.002098 | 0.002032 |
| back_extended_deque.test | RUN | 0.419484 | 1.015539 | 1.349441 | 0.001961 | 0.002132 | 0.001805 |
| make_list.test | RUN | 0.334830 | 0.794300 | 1.132353 | 0.001964 | 0.001959 | 0.002042 |
| make_vector.test | RUN | 0.316297 | 0.762048 | 1.037050 | 0.001951 | 0.001700 | 0.002074 |
| map.test | RUN | 0.452346 | 1.210348 | 1.541719 | 0.002015 | 0.001911 | 0.001735 |
| map_comparison.test | RUN | 0.329982 | 0.773054 | 1.035548 | 0.001848 | 0.002000 | 0.002104 |
| map_construction.test | RUN | 0.325019 | 0.727384 | 1.083053 | 0.001962 | 0.002052 | 0.001800 |
| map_copy.test | RUN | 0.389329 | 0.935266 | 1.284440 | 0.001906 | 0.001964 | 0.002066 |
| map_misc.test | RUN | 0.413585 | 0.940385 | 1.296571 | 0.001798 | 0.001875 | 0.001688 |
| map_move.test | RUN | 0.326217 | 0.784736 | 1.046655 | 0.001962 | 0.001964 | 0.001846 |
| map_mutate.test | RUN | 0.303260 | 0.633585 | 0.924047 | 0.001467 | 0.001795 | 0.001893 |
| map_tie.test | RUN | 0.302254 | 0.659511 | 0.929056 | 0.002046 | 0.001933 | 0.001968 |
| nil.test | RUN | 0.206882 | 0.441490 | 0.625280 | 0.002186 | 0.002122 | 0.001987 |
| nview.test | RUN | 0.395502 | 0.916211 | 1.350889 | 0.001620 | 0.002207 | 0.002082 |
| reverse_view.test | RUN | 0.536196 | 1.508262 | 1.947365 | 0.002021 | 0.002142 | 0.002150 |
| segmented_iterator_range.test | RUN | 0.608962 | 1.774954 | 2.394037 | 0.002084 | 0.002051 | 0.002023 |
| set.test | RUN | 0.378602 | 1.033174 | 1.404146 | 0.002082 | 0.002170 | 0.002056 |
| single_view.test | RUN | 0.357442 | 0.936228 | 1.218536 | 0.002044 | 0.001934 | 0.001642 |
| std_pair.test | RUN | 0.463212 | 1.176065 | 1.556778 | 0.001938 | 0.001786 | 0.001892 |
| boost_array.test | RUN | 0.375104 | 0.817126 | 1.199979 | 0.001939 | 0.002251 | 0.001425 |
| array.test | RUN | 0.388268 | 0.853413 | 1.173918 | 0.001890 | 0.001726 | 0.001798 |
| std_array.test | RUN | 0.366404 | 0.864928 | 1.185441 | 0.002060 | 0.001662 | 0.001459 |
| tuple_comparison.test | RUN | 0.334311 | 0.779801 | 1.110743 | 0.001926 | 0.002092 | 0.001717 |
| tuple_construction.test | RUN | 0.343941 | 0.777696 | 1.138371 | 0.001914 | 0.002201 | 0.001566 |
| tuple_conversion.test | RUN | 0.706760 | 2.365485 | 3.522795 | 0.001852 | 0.002132 | 0.001780 |
| tuple_copy.test | RUN | 0.502282 | 1.402247 | 1.914299 | 0.001866 | 0.001762 | 0.001647 |
| tuple_element.test | RUN | 0.306333 | 0.746908 | 1.015313 | 0.001695 | 0.001740 | 0.001708 |
| tuple_make.test | RUN | 0.335516 | 0.854560 | 1.124905 | 0.001948 | 0.002112 | 0.001954 |
| tuple_misc.test | RUN | 0.419770 | 1.007152 | 1.379471 | 0.001865 | 0.001867 | 0.001608 |
| tuple_mutate.test | RUN | 0.296460 | 0.662016 | 0.995996 | 0.001864 | 0.001847 | 0.001970 |
| tuple_nest.test | RUN | 1.153132 | 4.634412 | 6.597133 | 0.002020 | 0.001904 | 0.001843 |
| tuple_hash.test | RUN | 0.451970 | 1.332742 | 1.588115 | 0.002130 | 0.001839 | 0.001924 |
| tuple_tie.test | RUN | 0.324450 | 0.773783 | 1.088243 | 0.002040 | 0.002085 | 0.001716 |
| tuple_traits__maybe_variadic.test | RUN | 0.350296 | 0.896976 | 1.139376 | 0.002040 | 0.001760 | 0.001686 |
| tuple_traits__no_variadic.test | RUN | 0.399018 | 0.928970 | 1.244368 | 0.002076 | 0.002168 | 0.002024 |
| transform_view.test | RUN | 0.520740 | 1.481544 | 1.935135 | 0.001936 | 0.001864 | 0.001910 |
| identity_view.test | RUN | 0.504434 | 1.395475 | 1.799936 | 0.002027 | 0.001778 | 0.001990 |
| vector_comparison.test | RUN | 0.314499 | 0.823607 | 1.051406 | 0.001793 | 0.002106 | 0.001817 |
| vector_construction.test | RUN | 0.326815 | 0.724522 | 1.098055 | 0.001773 | 0.002082 | 0.001958 |
| vector_conversion.test | RUN | 0.824969 | 3.087471 | 4.370023 | 0.002074 | 0.001972 | 0.001708 |
| vector_copy.test | RUN | 0.468803 | 1.348552 | 1.815861 | 0.001713 | 0.002166 | 0.001862 |
| vector_iterator.test | RUN | 0.309963 | 0.781608 | 1.043659 | 0.001804 | 0.001908 | 0.001746 |
| vector_make.test | RUN | 0.327548 | 0.789059 | 1.053050 | 0.001768 | 0.001944 | 0.001928 |
| vector_misc.test | RUN | 0.403298 | 0.955823 | 1.273971 | 0.001726 | 0.001870 | 0.001723 |
| vector_move.test | RUN | 0.312206 | 0.769956 | 1.062565 | 0.001814 | 0.001726 | 0.001957 |
| vector_mutate.test | RUN | 0.280125 | 0.674894 | 0.912363 | 0.001690 | 0.001822 | 0.001895 |
| vector_n.test | RUN | 0.349966 | 0.806758 | 1.250024 | 0.002006 | 0.002016 | 0.002140 |
| vector_nest.test | RUN | 1.191747 | 4.858264 | 6.471780 | 0.001972 | 0.001974 | 0.001744 |
| vector_hash.test | RUN | 0.410007 | 1.333225 | 1.419380 | 0.001683 | 0.002121 | 0.002064 |
| vector_tie.test | RUN | 0.309653 | 0.719378 | 1.056219 | 0.001906 | 0.001956 | 0.001837 |
| vector_traits__maybe_variadic.test | RUN | 0.350008 | 0.840935 | 1.020191 | 0.002208 | 0.001926 | 0.002024 |
| vector_traits__no_variadic.test | RUN | 0.351768 | 0.897082 | 1.099144 | 0.001632 | 0.001876 | 0.001836 |
| vector_value_at.test | RUN | 0.293822 | 0.681458 | 0.971570 | 0.001928 | 0.001996 | 0.001873 |
| zip_view.test | RUN | 0.617778 | 1.544104 | 2.282526 | 0.001927 | 0.001800 | 0.001956 |
| zip_view2.test | RUN | 0.515365 | 1.247918 | 1.790711 | 0.001807 | 0.002014 | 0.001613 |
| zip_view_ignore.test | RUN | 0.447451 | 1.193774 | 1.641363 | 0.001856 | 0.001846 | 0.001986 |
| repetitive_view.test | RUN | 0.794442 | 2.056247 | 2.942965 | 0.001889 | 0.002032 | 0.001602 |
| deduce_sequence.test | RUN | 0.384318 | 0.882317 | 1.304214 | 0.001469 | 0.001699 | 0.001919 |
| adapt_adt_named.test | RUN | 0.439333 | 1.202780 | 1.489789 | 0.001902 | 0.002162 | 0.001930 |
| adapt_adt_named_empty.test | RUN | 0.387863 | 0.963885 | 1.280900 | 0.001846 | 0.001926 | 0.001710 |
| adapt_adt.test | RUN | 0.502541 | 1.565906 | 1.802374 | 0.001826 | 0.002217 | 0.001635 |
| adapt_adt_empty.test | RUN | 0.383459 | 0.977107 | 1.314292 | 0.002088 | 0.001938 | 0.001568 |
| adapt_assoc_adt_named.test | RUN | 0.487132 | 1.256723 | 1.650080 | 0.001902 | 0.002162 | 0.001932 |
| adapt_assoc_adt_named_empty.test | RUN | 0.389032 | 0.950726 | 1.291524 | 0.001868 | 0.002154 | 0.001959 |
| adapt_assoc_adt.test | RUN | 0.509831 | 1.302791 | 1.702289 | 0.001740 | 0.001781 | 0.001907 |
| adapt_assoc_adt_empty.test | RUN | 0.382722 | 0.993127 | 1.283348 | 0.001769 | 0.001922 | 0.001932 |
| adapt_assoc_struct_named.test | RUN | 0.481294 | 1.232720 | 1.610759 | 0.001838 | 0.001931 | 0.001624 |
| adapt_assoc_struct_named_empty.test | RUN | 0.397352 | 0.948024 | 1.267001 | 0.001970 | 0.002073 | 0.001787 |
| adapt_assoc_struct.test | RUN | 0.447492 | 1.172300 | 1.502400 | 0.001862 | 0.002098 | 0.001822 |
| adapt_assoc_struct_empty.test | RUN | 0.377767 | 0.979601 | 1.279902 | 0.002016 | 0.001926 | 0.001756 |
| adapt_assoc_tpl_adt.test | RUN | 0.513786 | 1.333014 | 1.763851 | 0.001958 | 0.002078 | 0.001964 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.384708 | 0.953955 | 1.289524 | 0.001854 | 0.002161 | 0.002034 |
| adapt_assoc_tpl_struct.test | RUN | 0.421057 | 1.143032 | 1.469252 | 0.001761 | 0.001717 | 0.001874 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.379032 | 0.998057 | 1.301622 | 0.001982 | 0.001931 | 0.001582 |
| adapt_struct_named.test | RUN | 0.436305 | 1.181340 | 1.477389 | 0.002016 | 0.002057 | 0.001953 |
| adapt_struct_named_empty.test | RUN | 0.385891 | 0.954662 | 1.268832 | 0.001806 | 0.002098 | 0.002032 |
| adapt_struct.test | RUN | 0.477683 | 1.342787 | 1.675657 | 0.002010 | 0.002310 | 0.001956 |
| adapt_struct_empty.test | RUN | 0.379386 | 0.995800 | 1.267474 | 0.002230 | 0.001884 | 0.001792 |
| adapt_tpl_adt.test | RUN | 0.496822 | 1.513499 | 1.725215 | 0.001929 | 0.001927 | 0.001738 |
| adapt_tpl_adt_empty.test | RUN | 0.385681 | 0.988311 | 1.304442 | 0.001971 | 0.002122 | 0.002049 |
| adapt_tpl_struct.test | RUN | 0.401415 | 1.100215 | 1.392551 | 0.002110 | 0.001603 | 0.001858 |
| adapt_tpl_struct_empty.test | RUN | 0.376864 | 0.984486 | 1.293740 | 0.001794 | 0.001976 | 0.001938 |
| adt_attribute_proxy.test | RUN | 0.431602 | 0.942836 | 1.352904 | 0.001931 | 0.001954 | 0.001695 |
| define_struct.test | RUN | 0.528884 | 1.309782 | 1.783882 | 0.002028 | 0.001887 | 0.002184 |
| define_struct_empty.test | RUN | 0.445974 | 1.106315 | 1.507113 | 0.002018 | 0.001940 | 0.001920 |
| define_struct_move.test | RUN | 0.294513 | 0.636884 | 0.886348 | 0.002092 | 0.001990 | 0.001674 |
| define_struct_inline.test | RUN | 0.544325 | 1.594568 | 1.985227 | 0.001998 | 0.001984 | 0.001983 |
| define_struct_inline_empty.test | RUN | 0.453632 | 1.064698 | 1.475697 | 0.002144 | 0.002142 | 0.002030 |
| define_struct_inline_move.test | RUN | 0.306745 | 0.661383 | 0.911060 | 0.001613 | 0.001926 | 0.001691 |
| define_assoc_struct.test | RUN | 0.493797 | 1.286450 | 1.699744 | 0.002040 | 0.002146 | 0.001886 |
| define_assoc_struct_empty.test | RUN | 0.459606 | 1.064843 | 1.493884 | 0.001938 | 0.001979 | 0.002085 |
| define_assoc_struct_move.test | RUN | 0.290267 | 0.630964 | 0.893939 | 0.002130 | 0.001893 | 0.001874 |
| define_tpl_struct.test | RUN | 0.511831 | 1.320796 | 1.664400 | 0.002010 | 0.001843 | 0.001856 |
| define_tpl_struct_empty.test | RUN | 0.463010 | 1.114055 | 1.481733 | 0.002006 | 0.001825 | 0.001983 |
| define_tpl_struct_move.test | RUN | 0.289947 | 0.606502 | 0.904181 | 0.001844 | 0.002106 | 0.001586 |
| define_tpl_struct_inline.test | RUN | 0.523657 | 1.497703 | 1.883161 | 0.002066 | 0.002076 | 0.002196 |
| define_tpl_struct_inline_empty.test | RUN | 0.460407 | 1.123218 | 1.496802 | 0.002086 | 0.001853 | 0.002074 |
| define_tpl_struct_inline_move.test | RUN | 0.291841 | 0.605208 | 0.912965 | 0.001809 | 0.002077 | 0.001778 |
| define_assoc_tpl_struct.test | RUN | 0.528082 | 1.277679 | 1.703442 | 0.002280 | 0.002156 | 0.001504 |
| define_assoc_tpl_struct_empty.test | RUN | 0.462454 | 1.107725 | 1.498079 | 0.001640 | 0.002164 | 0.001678 |
| define_assoc_tpl_struct_move.test | RUN | 0.297530 | 0.613491 | 0.899170 | 0.001886 | 0.002302 | 0.002124 |
| std_tuple.test | RUN | 0.309892 | 0.718666 | 1.019378 | 0.001702 | 0.001831 | 0.001677 |
| std_tuple_iterator.test | RUN | 0.302107 | 0.750121 | 1.058439 | 0.001825 | 0.002081 | 0.001867 |
| ref_vector.test | RUN | 0.342665 | 0.749052 | 1.110935 | 0.001990 | 0.001992 | 0.002206 |
| flatten_view.test | RUN | 0.363118 | 0.938783 | 1.262072 | 0.001733 | 0.002146 | 0.002074 |
| github-159.test | COMPILE | 0.160912 | 0.363541 | 0.462502 | — | — | — |
| github-176.test | RUN | 0.341063 | 0.824972 | 1.092914 | 0.002002 | 0.002048 | 0.002074 |
| size.test | COMPILE | 0.291230 | 0.589305 | 0.893230 | — | — | — |
| fused.test | RUN | 0.400457 | 0.884165 | 1.283139 | 0.001885 | 0.002078 | 0.001646 |
| fused_function_object.test | RUN | 0.299024 | 0.673310 | 0.976934 | 0.001812 | 0.001922 | 0.002038 |
| fused_procedure.test | RUN | 0.391511 | 0.849225 | 1.237158 | 0.001920 | 0.001881 | 0.001812 |
| unfused.test | RUN | 0.321045 | 0.715069 | 1.010275 | 0.001972 | 0.001883 | 0.001736 |
| unfused_typed.test | RUN | 0.314589 | 0.759984 | 1.027379 | 0.001930 | 0.002096 | 0.001912 |
| make_fused.test | RUN | 0.402556 | 0.866912 | 1.259405 | 0.001614 | 0.002036 | 0.001462 |
| make_fused_function_object.test | RUN | 0.301975 | 0.678754 | 0.967291 | 0.001966 | 0.001740 | 0.001822 |
| make_fused_procedure.test | RUN | 0.391827 | 0.865953 | 1.224613 | 0.002006 | 0.001786 | 0.001351 |
| make_unfused.test | RUN | 0.302565 | 0.678099 | 0.964802 | 0.001896 | 0.002148 | 0.001853 |
| invoke.test | RUN | 0.780223 | 2.414749 | 3.276510 | 0.001690 | 0.001802 | 0.001660 |
| invoke_function_object.test | RUN | 0.375787 | 0.879799 | 1.245955 | 0.002095 | 0.002086 | 0.001959 |
| invoke_procedure.test | RUN | 0.622613 | 1.853713 | 2.443808 | 0.001708 | 0.001974 | 0.002010 |
| swap.test | RUN | 0.479984 | 1.100764 | 1.635174 | 0.001874 | 0.001874 | 0.001936 |
| is_sequence.test | COMPILE | 0.080094 | 0.164773 | 0.199035 | — | — | — |
| is_view.test | COMPILE | 0.073023 | 0.167310 | 0.196923 | — | — | — |
| pair_deque.test | COMPILE | 0.168709 | 0.355820 | 0.505858 | — | — | — |
| pair_list.test | COMPILE | 0.167176 | 0.351968 | 0.481942 | — | — | — |
| pair_map.test | COMPILE | 0.172553 | 0.374604 | 0.478029 | — | — | — |
| pair_set.test | COMPILE | 0.174939 | 0.371835 | 0.457671 | — | — | — |
| pair_vector.test | COMPILE | 0.169242 | 0.368726 | 0.468463 | — | — | — |
| pair_nest.test | COMPILE | 0.071092 | 0.148524 | 0.189101 | — | — | — |
| index_sequence.test | COMPILE | 0.060645 | 0.107365 | 0.144163 | — | — | — |
| and.test | COMPILE | 0.045163 | 0.084735 | 0.095427 | — | — | — |
| tag_of.test | COMPILE | 0.076288 | 0.157651 | 0.185534 | — | — | — |
| unused.test | COMPILE | 0.043967 | 0.096353 | 0.118627 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.078011 | 0.100565 | 0.176938 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.068005 | 0.137435 | 0.121994 | — | — | — |
| quick.test | RUN | 0.195554 | 0.489155 | 0.599022 | 0.000741 | 0.001375 | 0.001244 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.018× | 1.024×, 1.012× | 1.003× |
| clang | 1.012× | 1.009×, 1.014× | 1.018× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001253s | 0.001246s | 0.001216s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001245s | 0.001255s | 0.001248s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001261s | 0.001312s | 0.001258s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001283s | 0.001250s | 0.001255s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001254s | 0.001306s | 0.001287s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001249s | 0.001287s | 0.001268s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001261s | 0.001266s | 0.001265s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001263s | 0.001310s | 0.001266s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001251s | 0.001267s | 0.001255s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001239s | 0.001250s | 0.001265s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001257s | 0.001236s | 0.001234s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001212s | 0.001232s | 0.001245s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001239s | 0.001312s | 0.001263s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001208s | 0.001256s | 0.001250s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001246s | 0.001277s | 0.001248s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001214s | 0.001327s | 0.001231s | byte equality observed |
| adapt_struct.test | 10 | 0.001272s | 0.001272s | 0.001285s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001258s | 0.001275s | 0.001284s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001274s | 0.001290s | 0.001256s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001245s | 0.001293s | 0.001217s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001218s | 0.001269s | 0.001254s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001228s | 0.001265s | 0.001285s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001259s | 0.001242s | 0.001230s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001238s | 0.001261s | 0.001323s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.001257s | 0.001263s | 0.001250s | byte equality observed |
| all.test | 10 | 0.001241s | 0.001232s | 0.001218s | byte equality observed |
| any.test | 10 | 0.001202s | 0.001267s | 0.001227s | byte equality observed |
| array.test | 10 | 0.001234s | 0.001269s | 0.001201s | byte equality observed |
| as_deque.test | 10 | 0.001226s | 0.001230s | 0.001207s | byte equality observed |
| as_list.test | 10 | 0.001251s | 0.001237s | 0.001259s | byte equality observed |
| as_map.test | 10 | 0.001262s | 0.001320s | 0.001234s | byte equality observed |
| as_map_assoc.test | 10 | 0.001250s | 0.001307s | 0.001259s | byte equality observed |
| as_set.test | 10 | 0.001241s | 0.001274s | 0.001248s | byte equality observed |
| as_vector.test | 10 | 0.001290s | 0.001243s | 0.001254s | byte equality observed |
| back_extended_deque.test | 10 | 0.001189s | 0.001239s | 0.001217s | byte equality observed |
| boost_array.test | 10 | 0.001187s | 0.001259s | 0.001208s | byte equality observed |
| boost_tuple.test | 10 | 0.001244s | 0.001252s | 0.001238s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001199s | 0.001282s | 0.001201s | byte equality observed |
| clear.test | 10 | 0.001261s | 0.001232s | 0.001236s | byte equality observed |
| cons.test | 10 | 0.001240s | 0.001346s | 0.001226s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001231s | 0.001194s | 0.001254s | byte equality observed |
| convert_deque.test | 10 | 0.001221s | 0.001209s | 0.001233s | byte equality observed |
| convert_list.test | 10 | 0.001193s | 0.001219s | 0.001246s | byte equality observed |
| convert_std_pair.test | 10 | 0.001191s | 0.001272s | 0.001250s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001225s | 0.001261s | 0.001234s | byte equality observed |
| convert_vector.test | 10 | 0.001238s | 0.001257s | 0.001215s | byte equality observed |
| copy.test | 10 | 0.001246s | 0.001239s | 0.001203s | byte equality observed |
| count.test | 10 | 0.001195s | 0.001197s | 0.001187s | byte equality observed |
| count_if.test | 10 | 0.001213s | 0.001250s | 0.001247s | byte equality observed |
| deduce_sequence.test | 10 | 0.001232s | 0.001249s | 0.001222s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001242s | 0.001254s | 0.001266s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001259s | 0.001277s | 0.001263s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001189s | 0.001199s | 0.001210s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001234s | 0.001309s | 0.001229s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001236s | 0.001260s | 0.001276s | byte equality observed |
| define_assoc_tpl_struct_move.test | 10 | 0.001201s | 0.001230s | 0.001220s | byte equality observed |
| define_struct.test | 10 | 0.001276s | 0.001257s | 0.001239s | byte equality observed |
| define_struct_empty.test | 10 | 0.001226s | 0.001259s | 0.001201s | byte equality observed |
| define_struct_inline.test | 10 | 0.001277s | 0.001278s | 0.001275s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001244s | 0.001272s | 0.001217s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001220s | 0.001263s | 0.001210s | byte equality observed |
| define_struct_move.test | 10 | 0.001211s | 0.001267s | 0.001269s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001281s | 0.001243s | 0.001274s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001268s | 0.001255s | 0.001266s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001243s | 0.001270s | 0.001293s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001252s | 0.001256s | 0.001277s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001197s | 0.001199s | 0.001237s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001211s | 0.001251s | 0.001177s | byte equality observed |
| deque_comparison.test | 9 | 0.001229s | 0.001257s | 0.001218s | byte equality observed |
| deque_construction.test | 10 | 0.001193s | 0.001258s | 0.001239s | byte equality observed |
| deque_copy.test | 10 | 0.001255s | 0.001217s | 0.001227s | byte equality observed |
| deque_hash.test | 10 | 0.001235s | 0.001239s | 0.001221s | byte equality observed |
| deque_iterator.test | 10 | 0.001249s | 0.001240s | 0.001248s | byte equality observed |
| deque_make.test | 10 | 0.001216s | 0.001210s | 0.001266s | byte equality observed |
| deque_misc.test | 10 | 0.001226s | 0.001283s | 0.001292s | byte equality observed |
| deque_move.test | 10 | 0.001223s | 0.001224s | 0.001247s | byte equality observed |
| deque_mutate.test | 10 | 0.001177s | 0.001224s | 0.001259s | byte equality observed |
| deque_nest.test | 10 | 0.001192s | 0.001194s | 0.001256s | byte equality observed |
| deque_tie.test | 10 | 0.001187s | 0.001193s | 0.001249s | byte equality observed |
| deque_value_at.test | 10 | 0.001238s | 0.001267s | 0.001283s | byte equality observed |
| erase.test | 10 | 0.001220s | 0.001262s | 0.001297s | byte equality observed |
| erase_key.test | 10 | 0.001237s | 0.001316s | 0.001274s | byte equality observed |
| filter.test | 10 | 0.001248s | 0.001267s | 0.001286s | byte equality observed |
| filter_if.test | 10 | 0.001258s | 0.001326s | 0.001303s | byte equality observed |
| filter_view.test | 8 | 0.001254s | 0.001257s | 0.001273s | byte equality observed |
| find.test | 10 | 0.001264s | 0.001275s | 0.001303s | byte equality observed |
| find_if.test | 10 | 0.001217s | 0.001272s | 0.001203s | byte equality observed |
| flatten.test | 10 | 0.001225s | 0.001235s | 0.001220s | byte equality observed |
| flatten_view.test | 10 | 0.001292s | 0.001279s | 0.001253s | byte equality observed |
| fold.test | 10 | 0.001245s | 0.001306s | 0.001254s | byte equality observed |
| for_each.test | 10 | 0.001294s | 0.001243s | 0.001254s | byte equality observed |
| front_extended_deque.test | 10 | 0.001182s | 0.001195s | 0.001207s | byte equality observed |
| fused.test | 10 | 0.001201s | 0.001188s | 0.001246s | byte equality observed |
| fused_function_object.test | 10 | 0.001204s | 0.001198s | 0.001211s | byte equality observed |
| fused_procedure.test | 10 | 0.001239s | 0.001280s | 0.001200s | byte equality observed |
| github-176.test | 10 | 0.001184s | 0.001215s | 0.001254s | byte equality observed |
| hash.test | 10 | 0.001204s | 0.001216s | 0.001224s | byte equality observed |
| identity_view.test | 10 | 0.001242s | 0.001293s | 0.001255s | byte equality observed |
| insert.test | 10 | 0.001266s | 0.001277s | 0.001315s | byte equality observed |
| insert_range.test | 10 | 0.001280s | 0.001282s | 0.001253s | byte equality observed |
| invoke.test | 10 | 0.001185s | 0.001189s | 0.001210s | byte equality observed |
| invoke_function_object.test | 10 | 0.001203s | 0.001238s | 0.001255s | byte equality observed |
| invoke_procedure.test | 10 | 0.001204s | 0.001195s | 0.001222s | byte equality observed |
| io.test | 10 | 0.001388s | 0.001345s | 0.001445s | byte equality observed |
| iter_fold.test | 10 | 0.001196s | 0.001218s | 0.001279s | byte equality observed |
| iterator_range.test | 10 | 0.001224s | 0.001251s | 0.001244s | byte equality observed |
| join.test | 10 | 0.001178s | 0.001235s | 0.001224s | byte equality observed |
| joint_view.test | 10 | 0.001268s | 0.001271s | 0.001288s | byte equality observed |
| list_comparison.test | 10 | 0.001177s | 0.001310s | 0.001234s | byte equality observed |
| list_construction.test | 10 | 0.001209s | 0.001252s | 0.001217s | byte equality observed |
| list_copy.test | 10 | 0.001220s | 0.001204s | 0.001247s | byte equality observed |
| list_hash.test | 10 | 0.001218s | 0.001222s | 0.001271s | byte equality observed |
| list_iterator.test | 9 | 0.001179s | 0.001236s | 0.001227s | byte equality observed |
| list_make.test | 10 | 0.001186s | 0.001215s | 0.001290s | byte equality observed |
| list_misc.test | 10 | 0.001221s | 0.001226s | 0.001196s | byte equality observed |
| list_mutate.test | 10 | 0.001202s | 0.001226s | 0.001251s | byte equality observed |
| list_nest.test | 10 | 0.001233s | 0.001284s | 0.001213s | byte equality observed |
| list_tie.test | 10 | 0.001218s | 0.001240s | 0.001275s | byte equality observed |
| list_value_at.test | 10 | 0.001220s | 0.001242s | 0.001218s | byte equality observed |
| make_fused.test | 10 | 0.001228s | 0.001259s | 0.001255s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001224s | 0.001216s | 0.001197s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001219s | 0.001228s | 0.001264s | byte equality observed |
| make_list.test | 10 | 0.001234s | 0.001296s | 0.001231s | byte equality observed |
| make_unfused.test | 10 | 0.001234s | 0.001280s | 0.001204s | byte equality observed |
| make_vector.test | 10 | 0.001222s | 0.001272s | 0.001217s | byte equality observed |
| map.test | 10 | 0.001219s | 0.001268s | 0.001245s | byte equality observed |
| map_comparison.test | 10 | 0.001169s | 0.001208s | 0.001215s | byte equality observed |
| map_construction.test | 10 | 0.001230s | 0.001191s | 0.001282s | byte equality observed |
| map_copy.test | 10 | 0.001189s | 0.001239s | 0.001235s | byte equality observed |
| map_misc.test | 10 | 0.001207s | 0.001228s | 0.001275s | byte equality observed |
| map_move.test | 10 | 0.001226s | 0.001226s | 0.001256s | byte equality observed |
| map_mutate.test | 8 | 0.001171s | 0.001222s | 0.001341s | byte equality observed |
| map_tie.test | 10 | 0.001185s | 0.001254s | 0.001252s | byte equality observed |
| move.test | 10 | 0.001205s | 0.001207s | 0.001252s | byte equality observed |
| nil.test | 10 | 0.001236s | 0.001226s | 0.001273s | byte equality observed |
| none.test | 10 | 0.001249s | 0.001235s | 0.001252s | byte equality observed |
| nview.test | 10 | 0.001213s | 0.001230s | 0.001254s | byte equality observed |
| pop_back.test | 10 | 0.001239s | 0.001305s | 0.001301s | byte equality observed |
| pop_front.test | 10 | 0.001232s | 0.001279s | 0.001260s | byte equality observed |
| push_back.test | 10 | 0.001310s | 0.001307s | 0.001277s | byte equality observed |
| push_front.test | 10 | 0.001274s | 0.001289s | 0.001319s | byte equality observed |
| quick.test | 10 | 0.000579s | 0.001227s | 0.001168s | byte equality observed |
| ref_vector.test | 10 | 0.001216s | 0.001234s | 0.001241s | byte equality observed |
| remove.test | 10 | 0.001241s | 0.001251s | 0.001274s | byte equality observed |
| remove_if.test | 10 | 0.001254s | 0.001284s | 0.001284s | byte equality observed |
| repetitive_view.test | 10 | 0.001234s | 0.001201s | 0.001238s | byte equality observed |
| replace.test | 10 | 0.001280s | 0.001191s | 0.001235s | byte equality observed |
| replace_if.test | 10 | 0.001267s | 0.001256s | 0.001280s | byte equality observed |
| reverse.test | 10 | 0.001273s | 0.001279s | 0.001313s | byte equality observed |
| reverse_fold.test | 10 | 0.001236s | 0.001262s | 0.001269s | byte equality observed |
| reverse_iter_fold.test | 8 | 0.001285s | 0.001283s | 0.001258s | byte equality observed |
| reverse_view.test | 9 | 0.001263s | 0.001273s | 0.001250s | byte equality observed |
| segmented_find.test | 10 | 0.001262s | 0.001208s | 0.001181s | byte equality observed |
| segmented_find_if.test | 10 | 0.001267s | 0.001189s | 0.001261s | byte equality observed |
| segmented_fold.test | 10 | 0.001269s | 0.001241s | 0.001264s | byte equality observed |
| segmented_for_each.test | 10 | 0.001249s | 0.001315s | 0.001284s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001267s | 0.001333s | 0.001311s | byte equality observed |
| set.test | 10 | 0.001267s | 0.001312s | 0.001273s | byte equality observed |
| single_view.test | 10 | 0.001256s | 0.001272s | 0.001254s | byte equality observed |
| std_array.test | 10 | 0.001200s | 0.001223s | 0.001258s | byte equality observed |
| std_pair.test | 10 | 0.001227s | 0.001258s | 0.001259s | byte equality observed |
| std_tuple.test | 10 | 0.001190s | 0.001264s | 0.001264s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001240s | 0.001241s | 0.001209s | byte equality observed |
| swap.test | 10 | 0.001214s | 0.001281s | 0.001214s | byte equality observed |
| transform.test | 10 | 0.001305s | 0.001246s | 0.001263s | byte equality observed |
| transform_view.test | 10 | 0.001292s | 0.001305s | 0.001274s | byte equality observed |
| tuple_comparison.test | 10 | 0.001190s | 0.001220s | 0.001217s | byte equality observed |
| tuple_construction.test | 8 | 0.001213s | 0.001193s | 0.001242s | byte equality observed |
| tuple_conversion.test | 10 | 0.001201s | 0.001211s | 0.001287s | byte equality observed |
| tuple_copy.test | 10 | 0.001213s | 0.001210s | 0.001220s | byte equality observed |
| tuple_element.test | 10 | 0.001246s | 0.001243s | 0.001244s | byte equality observed |
| tuple_hash.test | 10 | 0.001218s | 0.001252s | 0.001279s | byte equality observed |
| tuple_make.test | 10 | 0.001186s | 0.001280s | 0.001259s | byte equality observed |
| tuple_misc.test | 10 | 0.001196s | 0.001215s | 0.001227s | byte equality observed |
| tuple_mutate.test | 10 | 0.001184s | 0.001177s | 0.001248s | byte equality observed |
| tuple_nest.test | 8 | 0.001236s | 0.001196s | 0.001227s | byte equality observed |
| tuple_tie.test | 10 | 0.001234s | 0.001264s | 0.001237s | byte equality observed |
| tuple_traits__maybe_variadic.test | 8 | 0.001221s | 0.001201s | 0.001234s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001201s | 0.001270s | 0.001204s | byte equality observed |
| unfused.test | 10 | 0.001194s | 0.001204s | 0.001329s | byte equality observed |
| unfused_typed.test | 10 | 0.001234s | 0.001210s | 0.001188s | byte equality observed |
| vector_comparison.test | 10 | 0.001223s | 0.001230s | 0.001197s | byte equality observed |
| vector_construction.test | 9 | 0.001253s | 0.001305s | 0.001298s | byte equality observed |
| vector_conversion.test | 10 | 0.001263s | 0.001233s | 0.001242s | byte equality observed |
| vector_copy.test | 10 | 0.001210s | 0.001218s | 0.001237s | byte equality observed |
| vector_hash.test | 10 | 0.001220s | 0.001226s | 0.001260s | byte equality observed |
| vector_iterator.test | 9 | 0.001225s | 0.001190s | 0.001233s | byte equality observed |
| vector_make.test | 10 | 0.001244s | 0.001256s | 0.001278s | byte equality observed |
| vector_misc.test | 9 | 0.001208s | 0.001215s | 0.001262s | byte equality observed |
| vector_move.test | 10 | 0.001220s | 0.001218s | 0.001204s | byte equality observed |
| vector_mutate.test | 10 | 0.001237s | 0.001242s | 0.001267s | byte equality observed |
| vector_n.test | 10 | 0.001235s | 0.001221s | 0.001277s | byte equality observed |
| vector_nest.test | 10 | 0.001196s | 0.001230s | 0.001207s | byte equality observed |
| vector_tie.test | 10 | 0.001234s | 0.001184s | 0.001234s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001225s | 0.001266s | 0.001204s | byte equality observed |
| vector_traits__no_variadic.test | 8 | 0.001252s | 0.001288s | 0.001216s | byte equality observed |
| vector_value_at.test | 10 | 0.001232s | 0.001230s | 0.001271s | byte equality observed |
| zip.test | 10 | 0.001183s | 0.001216s | 0.001196s | byte equality observed |
| zip2.test | 10 | 0.001200s | 0.001220s | 0.001187s | byte equality observed |
| zip_ignore.test | 10 | 0.001204s | 0.001246s | 0.001260s | byte equality observed |
| zip_view.test | 10 | 0.001245s | 0.001248s | 0.001224s | byte equality observed |
| zip_view2.test | 10 | 0.001230s | 0.001208s | 0.001278s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001198s | 0.001187s | 0.001182s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
