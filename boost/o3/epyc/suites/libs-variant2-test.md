# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.184572 | 0.358684 | 0.609493 | 0.001947 | 0.000903 | 0.002086 |
| variant_size.test | RUN | 0.301413 | 0.884438 | 1.087797 | 0.002396 | 0.002310 | 0.002182 |
| variant_alternative.test | RUN | 0.389288 | 2.708462 | 1.816969 | 0.002162 | 0.002276 | 0.002034 |
| variant_holds_alternative.test | RUN | 0.278735 | 0.665567 | 1.107740 | 0.001873 | 0.002101 | 0.001903 |
| variant_holds_alternative_cx.test | COMPILE | 0.182465 | 0.414073 | 0.655585 | — | — | — |
| variant_get_by_index.test | RUN | 0.438075 | 2.886244 | 2.218831 | 0.002230 | 0.002050 | 0.002365 |
| variant_get_by_index_cx.test | COMPILE | 0.187619 | 0.419876 | 0.672264 | — | — | — |
| variant_get_by_type.test | RUN | 0.468316 | 3.112338 | 2.372813 | 0.002086 | 0.002018 | 0.002330 |
| variant_get_by_type_cx.test | COMPILE | 0.169074 | 0.362452 | 0.569371 | — | — | — |
| variant_default_construct.test | RUN | 0.431246 | 2.335988 | 1.909598 | 0.002309 | 0.002016 | 0.001824 |
| variant_default_construct_cx.test | COMPILE | 0.199467 | 0.357719 | 0.672582 | — | — | — |
| variant_copy_construct.test | RUN | 0.655148 | 3.883062 | 3.414422 | 0.002007 | 0.002116 | 0.002180 |
| variant_copy_construct_cx.test | COMPILE | 0.214983 | 0.434363 | 0.726724 | — | — | — |
| variant_move_construct.test | RUN | 0.619348 | 3.376292 | 3.161138 | 0.001794 | 0.002316 | 0.002142 |
| variant_move_construct_cx.test | COMPILE | 0.175564 | 0.361042 | 0.572161 | — | — | — |
| variant_value_construct.test | RUN | 0.345007 | 0.901699 | 1.375644 | 0.001887 | 0.002146 | 0.002260 |
| variant_value_construct_cx.test | COMPILE | 0.197131 | 0.410787 | 0.689254 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.347112 | 0.870180 | 1.353679 | 0.002018 | 0.001968 | 0.001974 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.190624 | 0.395906 | 0.628146 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.339815 | 0.869398 | 1.405919 | 0.001946 | 0.002063 | 0.001956 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.196004 | 0.416576 | 0.704964 | — | — | — |
| variant_copy_assign.test | RUN | 0.454918 | 2.723446 | 2.114147 | 0.002193 | 0.002128 | 0.002248 |
| variant_copy_assign_cx.test | COMPILE | 0.161966 | 0.364437 | 0.553510 | — | — | — |
| variant_move_assign.test | RUN | 0.466964 | 2.679941 | 2.107712 | 0.002120 | 0.002028 | 0.001948 |
| variant_move_assign_cx.test | COMPILE | 0.176040 | 0.365937 | 0.545689 | — | — | — |
| variant_value_assign.test | RUN | 0.367198 | 0.969422 | 1.490977 | 0.002014 | 0.002120 | 0.002084 |
| variant_value_assign_cx.test | COMPILE | 0.165670 | 0.348103 | 0.569798 | — | — | — |
| variant_emplace_index.test | RUN | 0.376905 | 1.135052 | 1.615660 | 0.002164 | 0.002186 | 0.002296 |
| variant_emplace_index_cx.test | COMPILE | 0.174183 | 0.346436 | 0.521379 | — | — | — |
| variant_emplace_type.test | RUN | 0.350371 | 0.955124 | 1.512242 | 0.002042 | 0.002262 | 0.001890 |
| variant_emplace_type_cx.test | COMPILE | 0.165939 | 0.367560 | 0.572486 | — | — | — |
| variant_swap.test | RUN | 0.366414 | 1.194655 | 1.611271 | 0.002190 | 0.002016 | 0.002036 |
| variant_eq_ne.test | RUN | 0.308159 | 0.746129 | 1.148538 | 0.001958 | 0.002148 | 0.001967 |
| variant_eq_ne_cx.test | COMPILE | 0.177480 | 0.342394 | 0.571685 | — | — | — |
| variant_lt_gt.test | RUN | 0.307874 | 0.849730 | 1.242139 | 0.002026 | 0.002202 | 0.002120 |
| variant_lt_gt_cx.test | COMPILE | 0.172940 | 0.367714 | 0.540384 | — | — | — |
| variant_destroy.test | RUN | 0.328335 | 0.813680 | 1.263594 | 0.002158 | 0.002158 | 0.002174 |
| variant_visit.test | RUN | 1.930227 | 6.295317 | 18.968016 | 0.001939 | 0.002028 | 0.002182 |
| variant_convert_construct.test | RUN | 0.385268 | 1.127316 | 1.761421 | 0.002196 | 0.002236 | 0.002185 |
| variant_subset.test | RUN | 0.439006 | 1.166786 | 1.801657 | 0.002131 | 0.001966 | 0.002080 |
| variant_valueless.test | RUN | 0.291148 | 0.797969 | 1.265846 | 0.001904 | 0.001936 | 0.002262 |
| variant_copy_construct_throw.test | RUN | 0.231391 | 0.590954 | 0.843475 | 0.002074 | 0.001880 | 0.002142 |
| variant_move_construct_throw.test | RUN | 0.240419 | 0.567469 | 0.901801 | 0.001964 | 0.002164 | 0.002228 |
| variant_convert_construct_throw.test | RUN | 0.249728 | 0.614895 | 0.882595 | 0.002006 | 0.002236 | 0.002140 |
| variant_copy_assign_throw.test | RUN | 0.242748 | 0.547948 | 0.855907 | 0.002238 | 0.002314 | 0.002075 |
| variant_move_assign_throw.test | RUN | 0.235980 | 0.538049 | 0.918661 | 0.002242 | 0.002063 | 0.002044 |
| variant_get_by_index_nx.test | RUN | 0.508959 | 2.523710 | 2.129082 | 0.002222 | 0.002022 | 0.002192 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.177224 | 0.393501 | 0.685891 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.544077 | 2.858674 | 2.331855 | 0.002109 | 0.002454 | 0.002077 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.165131 | 0.371039 | 0.533890 | — | — | — |
| variant_subset_nx.test | RUN | 0.431988 | 1.168788 | 1.852441 | 0.001940 | 0.002053 | 0.002226 |
| variant_hash.test | RUN | 0.416486 | 1.284971 | 1.723778 | 0.002195 | 0.002265 | 0.002166 |
| variant_trivial.test | RUN | 2.363420 | 7.227680 | 12.440486 | 0.002262 | 0.002290 | 0.002063 |
| variant_special.test | RUN | 2.420139 | 7.839270 | 12.902611 | 0.002262 | 0.002448 | 0.002387 |
| variant_visit_derived.test | RUN | 0.286942 | 0.679745 | 1.279799 | 0.002238 | 0.002169 | 0.002166 |
| variant_many_types.test | RUN | 2.269992 | 10.012734 | 17.070460 | 0.002040 | 0.002212 | 0.002148 |
| variant_visit_r.test | RUN | 1.086432 | 3.133674 | 6.284590 | 0.001779 | 0.001834 | 0.001856 |
| variant_derived_construct.test | COMPILE | 0.183157 | 0.347792 | 0.560825 | — | — | — |
| variant_visit_by_index.test | RUN | 0.360328 | 0.975616 | 1.565834 | 0.001821 | 0.002148 | 0.001853 |
| variant_ostream_insert.test | RUN | 0.256510 | 0.719964 | 1.101232 | 0.001900 | 0.002204 | 0.002100 |
| is_output_streamable.test | RUN | 0.331196 | 1.482507 | 1.480599 | 0.002064 | 0.002342 | 0.002062 |
| variant_json_value_from.test | RUN | 0.515766 | 1.242553 | 1.945458 | 0.001948 | 0.002209 | 0.002306 |
| variant_json_value_to.test | RUN | 0.642384 | 1.646723 | 2.495593 | 0.002220 | 0.002209 | 0.002171 |
| variant_uses_double_storage.test | COMPILE | 0.181011 | 0.367029 | 0.595870 | — | — | — |
| variant_derived_construct2.test | RUN | 0.228917 | 0.610373 | 0.929501 | 0.001904 | 0.002162 | 0.002119 |
| variant_visit_cx.test | COMPILE | 0.176214 | 0.358895 | 0.556408 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.160075 | 0.372159 | 0.504207 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.170894 | 0.347245 | 0.537860 | — | — | — |
| variant_index_type_126.test | RUN | 1.558151 | 3.392958 | 7.972885 | 0.002080 | 0.002248 | 0.001840 |
| variant_index_type_127.test | RUN | 1.483727 | 3.409977 | 7.996969 | 0.001847 | 0.002274 | 0.002126 |
| variant_index_type_128.test | RUN | 1.530354 | 3.491220 | 8.098189 | 0.002136 | 0.002094 | 0.002095 |
| variant_index_type_129.test | RUN | 1.544635 | 3.440659 | 8.063985 | 0.002134 | 0.001998 | 0.001979 |
| variant_index_type_254.test | RUN | 4.951598 | 12.197407 | 23.017613 | 0.002035 | 0.002240 | 0.002140 |
| variant_index_type_255.test | RUN | 4.897968 | 12.050937 | 23.131986 | 0.001954 | 0.002202 | 0.002130 |
| variant_index_type_256.test | RUN | 4.933519 | 12.295230 | 23.297590 | 0.002132 | 0.002142 | 0.001773 |
| variant_index_type_257.test | RUN | 5.090397 | 12.434458 | 23.114399 | 0.002134 | 0.002065 | 0.002206 |
| variant_default_construct_cx_2.test | COMPILE | 0.156333 | 0.342273 | 0.508022 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.149240 | 0.352350 | 0.545607 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.162590 | 0.354959 | 0.527666 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.161336 | 0.337968 | 0.501343 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.166738 | 0.343158 | 0.554340 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.149532 | 0.326008 | 0.540004 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.116049 | 0.305895 | 0.495130 | — | — | — |
| variant_issue_55.test | RUN | 0.244870 | 0.596275 | 0.754479 | 0.001714 | 0.001650 | 0.001605 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992× | 0.988×, 0.996× | 0.988× |
| clang | 0.997× | 0.986×, 1.008× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001473s | 0.001492s | 0.001495s | byte equality observed |
| quick.test | 10 | 0.001472s | 0.000667s | 0.001463s | byte equality observed |
| variant_alternative.test | 10 | 0.001475s | 0.001516s | 0.001497s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001508s | 0.001511s | 0.001487s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001504s | 0.001543s | 0.001532s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001485s | 0.001473s | 0.001504s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001500s | 0.001483s | 0.001508s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001510s | 0.001530s | 0.001464s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001524s | 0.001563s | 0.001536s | byte equality observed |
| variant_default_construct.test | 10 | 0.001487s | 0.001498s | 0.001493s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001467s | 0.001478s | 0.001518s | byte equality observed |
| variant_destroy.test | 10 | 0.001481s | 0.001492s | 0.001533s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001499s | 0.001504s | 0.001483s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001476s | 0.001493s | 0.001511s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001474s | 0.001459s | 0.001489s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001570s | 0.001618s | 0.001546s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001485s | 0.001467s | 0.001472s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001562s | 0.001565s | 0.001588s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001497s | 0.001522s | 0.001517s | byte equality observed |
| variant_hash.test | 10 | 0.001493s | 0.001492s | 0.001502s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001481s | 0.001496s | 0.001466s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001478s | 0.001482s | 0.001516s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001488s | 0.001506s | 0.001450s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001458s | 0.001491s | 0.001462s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001489s | 0.001481s | 0.001462s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001478s | 0.001468s | 0.001487s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001485s | 0.001503s | 0.001482s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001469s | 0.001451s | 0.001492s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001479s | 0.001480s | 0.001491s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001515s | 0.001475s | 0.001468s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001495s | 0.001495s | 0.001476s | byte equality observed |
| variant_issue_55.test | 10 | 0.001518s | 0.001497s | 0.001455s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001540s | 0.001559s | 0.001530s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001514s | 0.001532s | 0.001518s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001453s | 0.001468s | 0.001503s | byte equality observed |
| variant_many_types.test | 10 | 0.001517s | 0.001506s | 0.001512s | byte equality observed |
| variant_move_assign.test | 10 | 0.001489s | 0.001490s | 0.001481s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001508s | 0.001504s | 0.001487s | byte equality observed |
| variant_move_construct.test | 10 | 0.001502s | 0.001506s | 0.001492s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001518s | 0.001530s | 0.001503s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001525s | 0.001515s | 0.001517s | byte equality observed |
| variant_size.test | 10 | 0.001463s | 0.001448s | 0.001497s | byte equality observed |
| variant_special.test | 10 | 0.001583s | 0.001557s | 0.001566s | byte equality observed |
| variant_subset.test | 10 | 0.001537s | 0.001541s | 0.001514s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001475s | 0.001488s | 0.001473s | byte equality observed |
| variant_swap.test | 10 | 0.001507s | 0.001523s | 0.001457s | byte equality observed |
| variant_trivial.test | 10 | 0.001571s | 0.001551s | 0.001504s | byte equality observed |
| variant_value_assign.test | 10 | 0.001479s | 0.001506s | 0.001464s | byte equality observed |
| variant_value_construct.test | 10 | 0.001476s | 0.001518s | 0.001501s | byte equality observed |
| variant_valueless.test | 10 | 0.001557s | 0.001520s | 0.001529s | byte equality observed |
| variant_visit.test | 10 | 0.001515s | 0.001496s | 0.001504s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001462s | 0.001462s | 0.001454s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001477s | 0.001452s | 0.001446s | byte equality observed |
| variant_visit_r.test | 10 | 0.001501s | 0.001467s | 0.001469s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
