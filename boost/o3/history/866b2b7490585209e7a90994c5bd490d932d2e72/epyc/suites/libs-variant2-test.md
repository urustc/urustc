# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.175167 | 0.338933 | 0.576989 | 0.002064 | 0.000834 | 0.002022 |
| variant_size.test | RUN | 0.279836 | 0.839662 | 1.062122 | 0.002010 | 0.002009 | 0.002093 |
| variant_alternative.test | RUN | 0.375393 | 2.544915 | 1.806403 | 0.002083 | 0.002086 | 0.001868 |
| variant_holds_alternative.test | RUN | 0.274625 | 0.618825 | 1.027661 | 0.001908 | 0.002012 | 0.001941 |
| variant_holds_alternative_cx.test | COMPILE | 0.178285 | 0.363653 | 0.602663 | — | — | — |
| variant_get_by_index.test | RUN | 0.435747 | 2.812092 | 2.129664 | 0.002184 | 0.001932 | 0.002193 |
| variant_get_by_index_cx.test | COMPILE | 0.184884 | 0.401331 | 0.658407 | — | — | — |
| variant_get_by_type.test | RUN | 0.441756 | 2.994367 | 2.283583 | 0.002154 | 0.001924 | 0.001914 |
| variant_get_by_type_cx.test | COMPILE | 0.165933 | 0.330416 | 0.562326 | — | — | — |
| variant_default_construct.test | RUN | 0.414973 | 2.229861 | 1.918799 | 0.002083 | 0.002042 | 0.002098 |
| variant_default_construct_cx.test | COMPILE | 0.186386 | 0.366307 | 0.589062 | — | — | — |
| variant_copy_construct.test | RUN | 0.638041 | 3.706195 | 3.356501 | 0.001863 | 0.001816 | 0.002105 |
| variant_copy_construct_cx.test | COMPILE | 0.200395 | 0.426107 | 0.751449 | — | — | — |
| variant_move_construct.test | RUN | 0.609020 | 3.227533 | 3.052508 | 0.002056 | 0.001659 | 0.001946 |
| variant_move_construct_cx.test | COMPILE | 0.167548 | 0.355982 | 0.538736 | — | — | — |
| variant_value_construct.test | RUN | 0.337545 | 0.828938 | 1.331146 | 0.001814 | 0.001948 | 0.002052 |
| variant_value_construct_cx.test | COMPILE | 0.183892 | 0.383195 | 0.642375 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.345752 | 0.830350 | 1.338049 | 0.001929 | 0.001816 | 0.002097 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.183914 | 0.400292 | 0.612563 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.343643 | 0.834139 | 1.333443 | 0.002062 | 0.001880 | 0.001675 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.186428 | 0.393299 | 0.633492 | — | — | — |
| variant_copy_assign.test | RUN | 0.439524 | 2.575598 | 2.097851 | 0.002119 | 0.001906 | 0.002071 |
| variant_copy_assign_cx.test | COMPILE | 0.168049 | 0.328116 | 0.519691 | — | — | — |
| variant_move_assign.test | RUN | 0.438588 | 2.592962 | 2.040894 | 0.002136 | 0.001962 | 0.001706 |
| variant_move_assign_cx.test | COMPILE | 0.163799 | 0.345044 | 0.540343 | — | — | — |
| variant_value_assign.test | RUN | 0.341747 | 0.942114 | 1.475854 | 0.001788 | 0.001772 | 0.001992 |
| variant_value_assign_cx.test | COMPILE | 0.163727 | 0.324168 | 0.556699 | — | — | — |
| variant_emplace_index.test | RUN | 0.377328 | 1.069870 | 1.606708 | 0.002028 | 0.001896 | 0.002122 |
| variant_emplace_index_cx.test | COMPILE | 0.162067 | 0.326299 | 0.513406 | — | — | — |
| variant_emplace_type.test | RUN | 0.350387 | 0.935869 | 1.459156 | 0.001812 | 0.002060 | 0.002174 |
| variant_emplace_type_cx.test | COMPILE | 0.162108 | 0.354008 | 0.561938 | — | — | — |
| variant_swap.test | RUN | 0.371503 | 1.141263 | 1.543040 | 0.001858 | 0.001873 | 0.001866 |
| variant_eq_ne.test | RUN | 0.297768 | 0.729649 | 1.072457 | 0.001752 | 0.001795 | 0.002016 |
| variant_eq_ne_cx.test | COMPILE | 0.154940 | 0.326809 | 0.503323 | — | — | — |
| variant_lt_gt.test | RUN | 0.327584 | 0.799139 | 1.184979 | 0.002066 | 0.002064 | 0.002156 |
| variant_lt_gt_cx.test | COMPILE | 0.160368 | 0.339834 | 0.523990 | — | — | — |
| variant_destroy.test | RUN | 0.309504 | 0.782806 | 1.196452 | 0.001956 | 0.002042 | 0.002142 |
| variant_visit.test | RUN | 1.817594 | 6.009596 | 18.311436 | 0.001859 | 0.001882 | 0.002036 |
| variant_convert_construct.test | RUN | 0.392564 | 1.051298 | 1.673490 | 0.002084 | 0.002090 | 0.001784 |
| variant_subset.test | RUN | 0.392183 | 1.102620 | 1.718961 | 0.002154 | 0.001881 | 0.002082 |
| variant_valueless.test | RUN | 0.319234 | 0.756739 | 1.219803 | 0.002077 | 0.002062 | 0.001846 |
| variant_copy_construct_throw.test | RUN | 0.221003 | 0.569455 | 0.871647 | 0.001897 | 0.001762 | 0.002201 |
| variant_move_construct_throw.test | RUN | 0.230515 | 0.551619 | 0.852852 | 0.001975 | 0.002014 | 0.002024 |
| variant_convert_construct_throw.test | RUN | 0.234401 | 0.601226 | 0.881022 | 0.001846 | 0.001932 | 0.002144 |
| variant_copy_assign_throw.test | RUN | 0.221161 | 0.535192 | 0.858466 | 0.001838 | 0.002104 | 0.002174 |
| variant_move_assign_throw.test | RUN | 0.227581 | 0.499455 | 0.825308 | 0.002019 | 0.001968 | 0.002210 |
| variant_get_by_index_nx.test | RUN | 0.524714 | 2.473472 | 2.166869 | 0.001986 | 0.002027 | 0.002085 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.188686 | 0.375305 | 0.586722 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.539867 | 2.709400 | 2.250441 | 0.001970 | 0.001942 | 0.002157 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.151182 | 0.354356 | 0.557064 | — | — | — |
| variant_subset_nx.test | RUN | 0.415759 | 1.109129 | 1.754936 | 0.001801 | 0.001937 | 0.002065 |
| variant_hash.test | RUN | 0.398319 | 1.266583 | 1.701513 | 0.002045 | 0.002035 | 0.002034 |
| variant_trivial.test | RUN | 2.326340 | 6.792547 | 12.422448 | 0.002101 | 0.002042 | 0.002014 |
| variant_special.test | RUN | 2.318465 | 7.384776 | 12.610249 | 0.002326 | 0.002310 | 0.002115 |
| variant_visit_derived.test | RUN | 0.287346 | 0.660536 | 1.216222 | 0.002069 | 0.001996 | 0.002077 |
| variant_many_types.test | RUN | 2.216877 | 9.561328 | 15.941047 | 0.001903 | 0.002134 | 0.001687 |
| variant_visit_r.test | RUN | 1.036079 | 3.010662 | 5.867554 | 0.002079 | 0.002102 | 0.001938 |
| variant_derived_construct.test | COMPILE | 0.157742 | 0.368275 | 0.523539 | — | — | — |
| variant_visit_by_index.test | RUN | 0.360592 | 0.921421 | 1.555162 | 0.001841 | 0.002010 | 0.002038 |
| variant_ostream_insert.test | RUN | 0.254385 | 0.699998 | 1.081759 | 0.002127 | 0.002060 | 0.002159 |
| is_output_streamable.test | RUN | 0.313241 | 1.435345 | 1.385130 | 0.001936 | 0.001911 | 0.001952 |
| variant_json_value_from.test | RUN | 0.499242 | 1.190647 | 1.786440 | 0.002191 | 0.002064 | 0.002045 |
| variant_json_value_to.test | RUN | 0.614114 | 1.573066 | 2.395266 | 0.002077 | 0.002154 | 0.001936 |
| variant_uses_double_storage.test | COMPILE | 0.178825 | 0.350746 | 0.615751 | — | — | — |
| variant_derived_construct2.test | RUN | 0.237194 | 0.574078 | 0.897335 | 0.001776 | 0.001982 | 0.001535 |
| variant_visit_cx.test | COMPILE | 0.154645 | 0.347620 | 0.470897 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.162043 | 0.353267 | 0.535658 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.162441 | 0.353611 | 0.532541 | — | — | — |
| variant_index_type_126.test | RUN | 1.473798 | 3.244023 | 7.576245 | 0.002072 | 0.001853 | 0.001819 |
| variant_index_type_127.test | RUN | 1.457841 | 3.346032 | 7.628005 | 0.001912 | 0.001962 | 0.001822 |
| variant_index_type_128.test | RUN | 1.478422 | 3.335517 | 7.731871 | 0.002116 | 0.002114 | 0.001911 |
| variant_index_type_129.test | RUN | 1.497448 | 3.374567 | 7.625779 | 0.002152 | 0.002092 | 0.001802 |
| variant_index_type_254.test | RUN | 4.956356 | 11.782708 | 22.198258 | 0.002228 | 0.001964 | 0.002004 |
| variant_index_type_255.test | RUN | 4.855810 | 11.713196 | 21.951030 | 0.002058 | 0.002091 | 0.001703 |
| variant_index_type_256.test | RUN | 4.932379 | 12.102235 | 22.076117 | 0.002213 | 0.002042 | 0.001942 |
| variant_index_type_257.test | RUN | 4.888013 | 12.187023 | 22.209656 | 0.002097 | 0.001828 | 0.001780 |
| variant_default_construct_cx_2.test | COMPILE | 0.153859 | 0.324021 | 0.545961 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.152902 | 0.330097 | 0.526849 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.159967 | 0.345674 | 0.511866 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.158051 | 0.329038 | 0.523148 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.158658 | 0.328864 | 0.435524 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.155302 | 0.341676 | 0.363294 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.111787 | 0.248704 | 0.383972 | — | — | — |
| variant_issue_55.test | RUN | 0.187989 | 0.512989 | 0.766593 | 0.001431 | 0.001379 | 0.001329 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.998×, 0.976× | 1.005× |
| clang | 0.994× | 0.997×, 0.991× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001420s | 0.001471s | 0.001426s | byte equality observed |
| quick.test | 10 | 0.001413s | 0.000668s | 0.001401s | byte equality observed |
| variant_alternative.test | 10 | 0.001412s | 0.001501s | 0.001446s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001453s | 0.001431s | 0.001461s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001500s | 0.001495s | 0.001502s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001454s | 0.001482s | 0.001452s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001493s | 0.001473s | 0.001457s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001474s | 0.001493s | 0.001456s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001458s | 0.001522s | 0.001461s | byte equality observed |
| variant_default_construct.test | 10 | 0.001464s | 0.001458s | 0.001423s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001448s | 0.001483s | 0.001474s | byte equality observed |
| variant_destroy.test | 10 | 0.001459s | 0.001446s | 0.001438s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001467s | 0.001440s | 0.001456s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001427s | 0.001467s | 0.001426s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001402s | 0.001444s | 0.001446s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001564s | 0.001551s | 0.001595s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001466s | 0.001456s | 0.001445s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001507s | 0.001552s | 0.001540s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001477s | 0.001454s | 0.001482s | byte equality observed |
| variant_hash.test | 10 | 0.001448s | 0.001465s | 0.001465s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001469s | 0.001464s | 0.001440s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001464s | 0.001434s | 0.001450s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001482s | 0.001480s | 0.001454s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001477s | 0.001449s | 0.001497s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001434s | 0.001455s | 0.001447s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001427s | 0.001409s | 0.001453s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001461s | 0.001444s | 0.001453s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001456s | 0.001440s | 0.001465s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001463s | 0.001429s | 0.001446s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001450s | 0.001447s | 0.001475s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001452s | 0.001422s | 0.001439s | byte equality observed |
| variant_issue_55.test | 10 | 0.001474s | 0.001483s | 0.001463s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001529s | 0.001499s | 0.001496s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001477s | 0.001513s | 0.001434s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001445s | 0.001445s | 0.001435s | byte equality observed |
| variant_many_types.test | 10 | 0.001506s | 0.001490s | 0.001480s | byte equality observed |
| variant_move_assign.test | 10 | 0.001460s | 0.001470s | 0.001460s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001461s | 0.001485s | 0.001513s | byte equality observed |
| variant_move_construct.test | 10 | 0.001488s | 0.001488s | 0.001412s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001452s | 0.001495s | 0.001467s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001474s | 0.001482s | 0.001487s | byte equality observed |
| variant_size.test | 10 | 0.001427s | 0.001457s | 0.001454s | byte equality observed |
| variant_special.test | 10 | 0.001547s | 0.001503s | 0.001527s | byte equality observed |
| variant_subset.test | 9 | 0.001481s | 0.001508s | 0.001529s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001417s | 0.001459s | 0.001419s | byte equality observed |
| variant_swap.test | 10 | 0.001472s | 0.001463s | 0.001460s | byte equality observed |
| variant_trivial.test | 10 | 0.001506s | 0.001507s | 0.001489s | byte equality observed |
| variant_value_assign.test | 10 | 0.001471s | 0.001481s | 0.001445s | byte equality observed |
| variant_value_construct.test | 8 | 0.001472s | 0.001467s | 0.001478s | byte equality observed |
| variant_valueless.test | 10 | 0.001525s | 0.001540s | 0.001495s | byte equality observed |
| variant_visit.test | 10 | 0.001485s | 0.001446s | 0.001477s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001435s | 0.001426s | 0.001444s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001478s | 0.001428s | 0.001440s | byte equality observed |
| variant_visit_r.test | 10 | 0.001456s | 0.001436s | 0.001401s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
