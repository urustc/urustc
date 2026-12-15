# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.167375 | 0.382042 | 0.587929 | 0.001798 | 0.001022 | 0.002033 |
| variant_size.test | RUN | 0.271904 | 0.851019 | 1.041591 | 0.002014 | 0.002138 | 0.002046 |
| variant_alternative.test | RUN | 0.356576 | 2.651742 | 1.735973 | 0.001948 | 0.001937 | 0.001808 |
| variant_holds_alternative.test | RUN | 0.266613 | 0.648815 | 1.084625 | 0.001964 | 0.002222 | 0.001801 |
| variant_holds_alternative_cx.test | COMPILE | 0.172911 | 0.404735 | 0.638981 | — | — | — |
| variant_get_by_index.test | RUN | 0.409410 | 2.870209 | 2.155226 | 0.002052 | 0.002264 | 0.002234 |
| variant_get_by_index_cx.test | COMPILE | 0.190921 | 0.405006 | 0.638402 | — | — | — |
| variant_get_by_type.test | RUN | 0.423155 | 3.045408 | 2.306415 | 0.001984 | 0.002362 | 0.001978 |
| variant_get_by_type_cx.test | COMPILE | 0.169098 | 0.347046 | 0.557818 | — | — | — |
| variant_default_construct.test | RUN | 0.428510 | 2.298800 | 1.833664 | 0.001922 | 0.002013 | 0.002208 |
| variant_default_construct_cx.test | COMPILE | 0.171314 | 0.376917 | 0.636243 | — | — | — |
| variant_copy_construct.test | RUN | 0.617975 | 3.774917 | 3.337885 | 0.001718 | 0.001599 | 0.002070 |
| variant_copy_construct_cx.test | COMPILE | 0.200493 | 0.434823 | 0.750740 | — | — | — |
| variant_move_construct.test | RUN | 0.582908 | 3.309888 | 2.995522 | 0.001957 | 0.002051 | 0.001908 |
| variant_move_construct_cx.test | COMPILE | 0.165810 | 0.365120 | 0.541633 | — | — | — |
| variant_value_construct.test | RUN | 0.332452 | 0.859058 | 1.317350 | 0.001714 | 0.002090 | 0.001954 |
| variant_value_construct_cx.test | COMPILE | 0.171425 | 0.390883 | 0.643386 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.323607 | 0.850890 | 1.346105 | 0.001998 | 0.001815 | 0.002026 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.189128 | 0.394914 | 0.658931 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.334642 | 0.879043 | 1.330752 | 0.002106 | 0.002075 | 0.002040 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.182427 | 0.397423 | 0.621093 | — | — | — |
| variant_copy_assign.test | RUN | 0.434011 | 2.659277 | 2.090740 | 0.001937 | 0.001974 | 0.002098 |
| variant_copy_assign_cx.test | COMPILE | 0.160855 | 0.357982 | 0.537805 | — | — | — |
| variant_move_assign.test | RUN | 0.426575 | 2.611267 | 2.105193 | 0.001718 | 0.002222 | 0.001730 |
| variant_move_assign_cx.test | COMPILE | 0.168046 | 0.349863 | 0.553643 | — | — | — |
| variant_value_assign.test | RUN | 0.325499 | 0.958132 | 1.491036 | 0.001924 | 0.001548 | 0.001733 |
| variant_value_assign_cx.test | COMPILE | 0.160470 | 0.332792 | 0.532785 | — | — | — |
| variant_emplace_index.test | RUN | 0.361435 | 1.127079 | 1.624927 | 0.001862 | 0.001864 | 0.002122 |
| variant_emplace_index_cx.test | COMPILE | 0.154309 | 0.357960 | 0.564270 | — | — | — |
| variant_emplace_type.test | RUN | 0.329752 | 0.941648 | 1.497567 | 0.002224 | 0.002177 | 0.002306 |
| variant_emplace_type_cx.test | COMPILE | 0.158299 | 0.337862 | 0.567410 | — | — | — |
| variant_swap.test | RUN | 0.351814 | 1.170318 | 1.554997 | 0.002060 | 0.002127 | 0.002200 |
| variant_eq_ne.test | RUN | 0.291699 | 0.710313 | 1.109696 | 0.001773 | 0.002070 | 0.002108 |
| variant_eq_ne_cx.test | COMPILE | 0.151979 | 0.359580 | 0.534990 | — | — | — |
| variant_lt_gt.test | RUN | 0.288362 | 0.818784 | 1.185015 | 0.002104 | 0.002178 | 0.002092 |
| variant_lt_gt_cx.test | COMPILE | 0.154184 | 0.346602 | 0.518681 | — | — | — |
| variant_destroy.test | RUN | 0.292932 | 0.799370 | 1.244533 | 0.001927 | 0.002164 | 0.002106 |
| variant_visit.test | RUN | 1.834459 | 6.218326 | 18.296115 | 0.001926 | 0.001912 | 0.001730 |
| variant_convert_construct.test | RUN | 0.373001 | 1.051407 | 1.719368 | 0.002021 | 0.002063 | 0.002113 |
| variant_subset.test | RUN | 0.384276 | 1.130504 | 1.769657 | 0.002328 | 0.002154 | 0.002141 |
| variant_valueless.test | RUN | 0.300954 | 0.760108 | 1.191558 | 0.001909 | 0.002026 | 0.002224 |
| variant_copy_construct_throw.test | RUN | 0.216723 | 0.532656 | 0.836609 | 0.001776 | 0.001845 | 0.002203 |
| variant_move_construct_throw.test | RUN | 0.226484 | 0.528588 | 0.861707 | 0.001924 | 0.002120 | 0.002053 |
| variant_convert_construct_throw.test | RUN | 0.236781 | 0.597307 | 0.878149 | 0.001888 | 0.002090 | 0.002144 |
| variant_copy_assign_throw.test | RUN | 0.223188 | 0.509458 | 0.839609 | 0.001763 | 0.002240 | 0.002234 |
| variant_move_assign_throw.test | RUN | 0.224121 | 0.559575 | 0.888913 | 0.002030 | 0.002173 | 0.002169 |
| variant_get_by_index_nx.test | RUN | 0.480782 | 2.474432 | 2.092126 | 0.002082 | 0.002100 | 0.002070 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.179371 | 0.407813 | 0.659491 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.504636 | 2.803898 | 2.271298 | 0.001866 | 0.001891 | 0.002024 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.156987 | 0.346414 | 0.540252 | — | — | — |
| variant_subset_nx.test | RUN | 0.413552 | 1.133195 | 1.765872 | 0.001863 | 0.002133 | 0.002040 |
| variant_hash.test | RUN | 0.394199 | 1.272006 | 1.665891 | 0.002106 | 0.002081 | 0.001992 |
| variant_trivial.test | RUN | 2.369987 | 6.926134 | 12.339512 | 0.002170 | 0.002324 | 0.002027 |
| variant_special.test | RUN | 2.275191 | 7.618187 | 12.415013 | 0.002329 | 0.002113 | 0.001940 |
| variant_visit_derived.test | RUN | 0.278717 | 0.695083 | 1.229998 | 0.002044 | 0.002135 | 0.002102 |
| variant_many_types.test | RUN | 2.257026 | 9.800608 | 16.409622 | 0.001727 | 0.002163 | 0.002200 |
| variant_visit_r.test | RUN | 1.017511 | 3.033818 | 6.174132 | 0.002234 | 0.002202 | 0.001626 |
| variant_derived_construct.test | COMPILE | 0.168266 | 0.365902 | 0.564589 | — | — | — |
| variant_visit_by_index.test | RUN | 0.359406 | 0.889133 | 1.661808 | 0.001950 | 0.002090 | 0.002110 |
| variant_ostream_insert.test | RUN | 0.243254 | 0.704533 | 1.020803 | 0.002047 | 0.002230 | 0.002072 |
| is_output_streamable.test | RUN | 0.305176 | 1.428042 | 1.387024 | 0.001924 | 0.001907 | 0.002118 |
| variant_json_value_from.test | RUN | 0.495966 | 1.287757 | 1.874205 | 0.001848 | 0.002181 | 0.002136 |
| variant_json_value_to.test | RUN | 0.613670 | 1.601602 | 2.534735 | 0.002073 | 0.002014 | 0.002218 |
| variant_uses_double_storage.test | COMPILE | 0.172269 | 0.352367 | 0.658585 | — | — | — |
| variant_derived_construct2.test | RUN | 0.235648 | 0.569330 | 0.904793 | 0.001873 | 0.002044 | 0.001713 |
| variant_visit_cx.test | COMPILE | 0.160463 | 0.352130 | 0.559382 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.158906 | 0.330829 | 0.494126 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.161428 | 0.336314 | 0.526104 | — | — | — |
| variant_index_type_126.test | RUN | 1.529142 | 3.353427 | 7.606130 | 0.001984 | 0.002222 | 0.002135 |
| variant_index_type_127.test | RUN | 1.485817 | 3.403956 | 7.836584 | 0.001830 | 0.002158 | 0.001831 |
| variant_index_type_128.test | RUN | 1.519533 | 3.437786 | 7.888690 | 0.001628 | 0.002292 | 0.001660 |
| variant_index_type_129.test | RUN | 1.489727 | 3.413039 | 7.929193 | 0.001935 | 0.002139 | 0.002098 |
| variant_index_type_254.test | RUN | 5.101155 | 12.053603 | 22.535545 | 0.001739 | 0.002076 | 0.002006 |
| variant_index_type_255.test | RUN | 5.031107 | 12.059629 | 22.689022 | 0.001766 | 0.002079 | 0.002123 |
| variant_index_type_256.test | RUN | 5.011023 | 12.321774 | 23.002937 | 0.001766 | 0.002254 | 0.002178 |
| variant_index_type_257.test | RUN | 5.107460 | 12.435416 | 22.787119 | 0.001718 | 0.001884 | 0.002212 |
| variant_default_construct_cx_2.test | COMPILE | 0.149948 | 0.334323 | 0.521212 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.155569 | 0.341019 | 0.555584 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.155947 | 0.343485 | 0.530116 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.157689 | 0.336802 | 0.536858 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.156037 | 0.351868 | 0.506575 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.156549 | 0.329814 | 0.512934 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.153459 | 0.249120 | 0.444391 | — | — | — |
| variant_issue_55.test | RUN | 0.184029 | 0.514868 | 0.783954 | 0.001596 | 0.001610 | 0.001430 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.997×, 0.990× | 1.002× |
| clang | 0.992× | 0.993×, 0.991× | 0.984× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001431s | 0.001502s | 0.001456s | byte equality observed |
| quick.test | 10 | 0.001426s | 0.000665s | 0.001393s | byte equality observed |
| variant_alternative.test | 10 | 0.001429s | 0.001463s | 0.001453s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001482s | 0.001474s | 0.001452s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001493s | 0.001505s | 0.001450s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001464s | 0.001463s | 0.001454s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001472s | 0.001502s | 0.001453s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001477s | 0.001480s | 0.001428s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001513s | 0.001486s | 0.001483s | byte equality observed |
| variant_default_construct.test | 10 | 0.001442s | 0.001500s | 0.001466s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001459s | 0.001452s | 0.001460s | byte equality observed |
| variant_destroy.test | 10 | 0.001445s | 0.001473s | 0.001439s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001469s | 0.001443s | 0.001478s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001473s | 0.001446s | 0.001444s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001463s | 0.001490s | 0.001464s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001522s | 0.001608s | 0.001540s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001452s | 0.001459s | 0.001423s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001497s | 0.001547s | 0.001549s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001475s | 0.001496s | 0.001430s | byte equality observed |
| variant_hash.test | 10 | 0.001433s | 0.001445s | 0.001426s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001470s | 0.001463s | 0.001501s | byte equality observed |
| variant_in_place_index_construct.test | 8 | 0.001459s | 0.001421s | 0.001453s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001458s | 0.001501s | 0.001439s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001448s | 0.001425s | 0.001476s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001449s | 0.001444s | 0.001422s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001455s | 0.001467s | 0.001454s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001457s | 0.001463s | 0.001417s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001441s | 0.001476s | 0.001456s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001438s | 0.001419s | 0.001467s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001473s | 0.001454s | 0.001438s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001456s | 0.001470s | 0.001458s | byte equality observed |
| variant_issue_55.test | 10 | 0.001479s | 0.001500s | 0.001456s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001518s | 0.001522s | 0.001493s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001510s | 0.001527s | 0.001521s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001456s | 0.001402s | 0.001451s | byte equality observed |
| variant_many_types.test | 10 | 0.001514s | 0.001474s | 0.001470s | byte equality observed |
| variant_move_assign.test | 10 | 0.001476s | 0.001459s | 0.001399s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001502s | 0.001480s | 0.001480s | byte equality observed |
| variant_move_construct.test | 10 | 0.001461s | 0.001440s | 0.001436s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001484s | 0.001512s | 0.001478s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001507s | 0.001472s | 0.001458s | byte equality observed |
| variant_size.test | 10 | 0.001425s | 0.001457s | 0.001447s | byte equality observed |
| variant_special.test | 10 | 0.001551s | 0.001518s | 0.001537s | byte equality observed |
| variant_subset.test | 10 | 0.001482s | 0.001500s | 0.001488s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001456s | 0.001447s | 0.001468s | byte equality observed |
| variant_swap.test | 10 | 0.001470s | 0.001489s | 0.001472s | byte equality observed |
| variant_trivial.test | 10 | 0.001553s | 0.001484s | 0.001451s | byte equality observed |
| variant_value_assign.test | 10 | 0.001478s | 0.001429s | 0.001449s | byte equality observed |
| variant_value_construct.test | 10 | 0.001451s | 0.001435s | 0.001451s | byte equality observed |
| variant_valueless.test | 10 | 0.001515s | 0.001486s | 0.001488s | byte equality observed |
| variant_visit.test | 10 | 0.001470s | 0.001426s | 0.001472s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001445s | 0.001400s | 0.001433s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001451s | 0.001447s | 0.001459s | byte equality observed |
| variant_visit_r.test | 10 | 0.001428s | 0.001432s | 0.001456s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
