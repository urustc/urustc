# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.150418 | 0.341866 | 0.490174 | 0.002181 | 0.000908 | 0.001950 |
| variant_size.test | RUN | 0.274068 | 0.786411 | 0.907302 | 0.002140 | 0.002120 | 0.002066 |
| variant_alternative.test | RUN | 0.338592 | 2.492033 | 1.533910 | 0.002200 | 0.002208 | 0.002014 |
| variant_holds_alternative.test | RUN | 0.244760 | 0.595063 | 0.915311 | 0.002158 | 0.002263 | 0.002126 |
| variant_holds_alternative_cx.test | COMPILE | 0.165635 | 0.364808 | 0.524106 | — | — | — |
| variant_get_by_index.test | RUN | 0.381280 | 2.693290 | 1.861208 | 0.002176 | 0.002130 | 0.002217 |
| variant_get_by_index_cx.test | COMPILE | 0.171949 | 0.375486 | 0.548247 | — | — | — |
| variant_get_by_type.test | RUN | 0.407569 | 2.906767 | 1.957861 | 0.002320 | 0.001904 | 0.002070 |
| variant_get_by_type_cx.test | COMPILE | 0.152089 | 0.326094 | 0.421315 | — | — | — |
| variant_default_construct.test | RUN | 0.386436 | 2.184854 | 1.648888 | 0.002118 | 0.001838 | 0.002070 |
| variant_default_construct_cx.test | COMPILE | 0.166803 | 0.314762 | 0.492780 | — | — | — |
| variant_copy_construct.test | RUN | 0.562736 | 3.602973 | 2.853287 | 0.001886 | 0.001896 | 0.002180 |
| variant_copy_construct_cx.test | COMPILE | 0.184257 | 0.387133 | 0.650004 | — | — | — |
| variant_move_construct.test | RUN | 0.526167 | 3.055589 | 2.592215 | 0.001962 | 0.001945 | 0.001969 |
| variant_move_construct_cx.test | COMPILE | 0.150497 | 0.321930 | 0.463767 | — | — | — |
| variant_value_construct.test | RUN | 0.303357 | 0.808028 | 1.144710 | 0.001844 | 0.002054 | 0.001989 |
| variant_value_construct_cx.test | COMPILE | 0.174469 | 0.359032 | 0.516089 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.299895 | 0.787419 | 1.155540 | 0.001863 | 0.001936 | 0.002133 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.163933 | 0.364750 | 0.557309 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.307484 | 0.794966 | 1.123729 | 0.002032 | 0.002287 | 0.002236 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.167990 | 0.370202 | 0.498698 | — | — | — |
| variant_copy_assign.test | RUN | 0.391944 | 2.464840 | 1.769680 | 0.002012 | 0.001931 | 0.001688 |
| variant_copy_assign_cx.test | COMPILE | 0.150439 | 0.318225 | 0.439209 | — | — | — |
| variant_move_assign.test | RUN | 0.388633 | 2.435240 | 1.774097 | 0.002056 | 0.002095 | 0.001778 |
| variant_move_assign_cx.test | COMPILE | 0.145419 | 0.318855 | 0.460295 | — | — | — |
| variant_value_assign.test | RUN | 0.306331 | 0.879805 | 1.266012 | 0.001851 | 0.001875 | 0.001760 |
| variant_value_assign_cx.test | COMPILE | 0.149170 | 0.306155 | 0.426872 | — | — | — |
| variant_emplace_index.test | RUN | 0.340710 | 1.004982 | 1.391319 | 0.001952 | 0.002042 | 0.002148 |
| variant_emplace_index_cx.test | COMPILE | 0.147598 | 0.304192 | 0.468074 | — | — | — |
| variant_emplace_type.test | RUN | 0.310276 | 0.880381 | 1.226349 | 0.001934 | 0.002269 | 0.002094 |
| variant_emplace_type_cx.test | COMPILE | 0.146111 | 0.325217 | 0.456451 | — | — | — |
| variant_swap.test | RUN | 0.323886 | 1.082319 | 1.301826 | 0.002064 | 0.002040 | 0.001962 |
| variant_eq_ne.test | RUN | 0.263184 | 0.654195 | 0.937990 | 0.001867 | 0.001981 | 0.001935 |
| variant_eq_ne_cx.test | COMPILE | 0.150031 | 0.328724 | 0.432887 | — | — | — |
| variant_lt_gt.test | RUN | 0.289713 | 0.753556 | 0.989987 | 0.002169 | 0.002148 | 0.002120 |
| variant_lt_gt_cx.test | COMPILE | 0.142836 | 0.311589 | 0.455131 | — | — | — |
| variant_destroy.test | RUN | 0.273091 | 0.742162 | 1.043726 | 0.001968 | 0.002243 | 0.002170 |
| variant_visit.test | RUN | 1.578765 | 5.655094 | 16.046171 | 0.002072 | 0.002244 | 0.002185 |
| variant_convert_construct.test | RUN | 0.347832 | 0.962738 | 1.422801 | 0.002186 | 0.002194 | 0.002215 |
| variant_subset.test | RUN | 0.353037 | 1.081693 | 1.508046 | 0.002102 | 0.002196 | 0.002148 |
| variant_valueless.test | RUN | 0.273121 | 0.671615 | 1.011254 | 0.002030 | 0.002086 | 0.002069 |
| variant_copy_construct_throw.test | RUN | 0.224036 | 0.506250 | 0.679588 | 0.002049 | 0.002195 | 0.002031 |
| variant_move_construct_throw.test | RUN | 0.218401 | 0.503531 | 0.678357 | 0.002163 | 0.002177 | 0.002188 |
| variant_convert_construct_throw.test | RUN | 0.223221 | 0.524191 | 0.783274 | 0.001958 | 0.002001 | 0.002169 |
| variant_copy_assign_throw.test | RUN | 0.219040 | 0.484211 | 0.682653 | 0.002148 | 0.002047 | 0.002228 |
| variant_move_assign_throw.test | RUN | 0.209747 | 0.522944 | 0.687686 | 0.002306 | 0.002208 | 0.002145 |
| variant_get_by_index_nx.test | RUN | 0.478226 | 2.271474 | 1.820987 | 0.002153 | 0.001996 | 0.002134 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.167812 | 0.369835 | 0.501771 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.504601 | 2.555051 | 1.899768 | 0.001906 | 0.002178 | 0.002256 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.151636 | 0.324536 | 0.465874 | — | — | — |
| variant_subset_nx.test | RUN | 0.370053 | 1.055753 | 1.557039 | 0.001910 | 0.002038 | 0.001945 |
| variant_hash.test | RUN | 0.353178 | 1.153645 | 1.356710 | 0.002096 | 0.002160 | 0.002117 |
| variant_trivial.test | RUN | 2.187297 | 6.492155 | 10.346212 | 0.002080 | 0.002304 | 0.002158 |
| variant_special.test | RUN | 2.066693 | 6.873127 | 11.065742 | 0.002237 | 0.002340 | 0.002226 |
| variant_visit_derived.test | RUN | 0.243357 | 0.638047 | 1.033142 | 0.002118 | 0.002120 | 0.002057 |
| variant_many_types.test | RUN | 1.927191 | 9.001876 | 14.183002 | 0.002186 | 0.002096 | 0.002240 |
| variant_visit_r.test | RUN | 0.827162 | 2.779031 | 5.324296 | 0.001980 | 0.002102 | 0.002132 |
| variant_derived_construct.test | COMPILE | 0.161794 | 0.334523 | 0.495135 | — | — | — |
| variant_visit_by_index.test | RUN | 0.342600 | 0.849926 | 1.377653 | 0.001964 | 0.002124 | 0.002234 |
| variant_ostream_insert.test | RUN | 0.231193 | 0.652149 | 0.887168 | 0.002048 | 0.002218 | 0.002234 |
| is_output_streamable.test | RUN | 0.288002 | 1.332492 | 1.192671 | 0.001686 | 0.002188 | 0.002137 |
| variant_json_value_from.test | RUN | 0.453629 | 1.084919 | 1.556025 | 0.002170 | 0.002195 | 0.002147 |
| variant_json_value_to.test | RUN | 0.564587 | 1.451265 | 2.058110 | 0.002277 | 0.002110 | 0.002126 |
| variant_uses_double_storage.test | COMPILE | 0.158169 | 0.336165 | 0.524630 | — | — | — |
| variant_derived_construct2.test | RUN | 0.205021 | 0.537336 | 0.751671 | 0.001926 | 0.002134 | 0.001949 |
| variant_visit_cx.test | COMPILE | 0.140944 | 0.319806 | 0.454144 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.155401 | 0.318250 | 0.413625 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.143086 | 0.311565 | 0.464234 | — | — | — |
| variant_index_type_126.test | RUN | 1.297874 | 3.028716 | 6.657341 | 0.001979 | 0.002110 | 0.001872 |
| variant_index_type_127.test | RUN | 1.304730 | 3.057484 | 6.660241 | 0.001998 | 0.002220 | 0.002120 |
| variant_index_type_128.test | RUN | 1.323262 | 3.100955 | 6.810531 | 0.002094 | 0.002080 | 0.002230 |
| variant_index_type_129.test | RUN | 1.326792 | 3.118010 | 6.746870 | 0.001944 | 0.002140 | 0.002178 |
| variant_index_type_254.test | RUN | 4.497609 | 11.378708 | 20.307748 | 0.002120 | 0.002053 | 0.002004 |
| variant_index_type_255.test | RUN | 4.522885 | 11.289438 | 20.211780 | 0.001868 | 0.001959 | 0.001644 |
| variant_index_type_256.test | RUN | 4.559307 | 11.507846 | 20.364453 | 0.002010 | 0.002014 | 0.001920 |
| variant_index_type_257.test | RUN | 4.616206 | 11.661976 | 20.532547 | 0.001920 | 0.001725 | 0.001814 |
| variant_default_construct_cx_2.test | COMPILE | 0.136877 | 0.339284 | 0.452672 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.135414 | 0.299807 | 0.446571 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.138817 | 0.313204 | 0.458299 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.145156 | 0.311882 | 0.459147 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.145518 | 0.299724 | 0.392441 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.134853 | 0.284661 | 0.392802 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.114967 | 0.208547 | 0.439219 | — | — | — |
| variant_issue_55.test | RUN | 0.204571 | 0.585372 | 0.671377 | 0.001511 | 0.001516 | 0.001493 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.986×, 1.005× | 1.009× |
| clang | 0.997× | 1.001×, 0.993× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 8 | 0.001460s | 0.001488s | 0.001519s | byte equality observed |
| quick.test | 10 | 0.001439s | 0.000677s | 0.001452s | byte equality observed |
| variant_alternative.test | 10 | 0.001467s | 0.001530s | 0.001489s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001494s | 0.001506s | 0.001483s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001496s | 0.001516s | 0.001511s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001468s | 0.001488s | 0.001486s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001490s | 0.001530s | 0.001514s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001466s | 0.001511s | 0.001469s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001504s | 0.001527s | 0.001546s | byte equality observed |
| variant_default_construct.test | 10 | 0.001475s | 0.001513s | 0.001467s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001471s | 0.001495s | 0.001466s | byte equality observed |
| variant_destroy.test | 10 | 0.001462s | 0.001473s | 0.001489s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001501s | 0.001475s | 0.001461s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001471s | 0.001482s | 0.001495s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001453s | 0.001463s | 0.001468s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001552s | 0.001589s | 0.001526s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001478s | 0.001508s | 0.001485s | byte equality observed |
| variant_get_by_type.test | 9 | 0.001547s | 0.001575s | 0.001557s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001472s | 0.001502s | 0.001458s | byte equality observed |
| variant_hash.test | 10 | 0.001476s | 0.001488s | 0.001450s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001476s | 0.001471s | 0.001453s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001477s | 0.001459s | 0.001455s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001476s | 0.001477s | 0.001480s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001466s | 0.001470s | 0.001458s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001457s | 0.001492s | 0.001442s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001486s | 0.001467s | 0.001463s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001465s | 0.001474s | 0.001473s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001470s | 0.001487s | 0.001473s | byte equality observed |
| variant_index_type_255.test | 9 | 0.001460s | 0.001466s | 0.001470s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001479s | 0.001435s | 0.001474s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001478s | 0.001432s | 0.001473s | byte equality observed |
| variant_issue_55.test | 10 | 0.001499s | 0.001491s | 0.001473s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001527s | 0.001528s | 0.001515s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001533s | 0.001522s | 0.001506s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001459s | 0.001456s | 0.001475s | byte equality observed |
| variant_many_types.test | 10 | 0.001540s | 0.001507s | 0.001508s | byte equality observed |
| variant_move_assign.test | 8 | 0.001480s | 0.001501s | 0.001490s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001525s | 0.001504s | 0.001519s | byte equality observed |
| variant_move_construct.test | 10 | 0.001478s | 0.001478s | 0.001462s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001483s | 0.001521s | 0.001482s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001510s | 0.001509s | 0.001492s | byte equality observed |
| variant_size.test | 10 | 0.001462s | 0.001491s | 0.001468s | byte equality observed |
| variant_special.test | 10 | 0.001566s | 0.001531s | 0.001550s | byte equality observed |
| variant_subset.test | 10 | 0.001524s | 0.001529s | 0.001527s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001462s | 0.001463s | 0.001486s | byte equality observed |
| variant_swap.test | 10 | 0.001465s | 0.001476s | 0.001460s | byte equality observed |
| variant_trivial.test | 8 | 0.001559s | 0.001520s | 0.001488s | byte equality observed |
| variant_value_assign.test | 10 | 0.001479s | 0.001469s | 0.001482s | byte equality observed |
| variant_value_construct.test | 10 | 0.001468s | 0.001469s | 0.001471s | byte equality observed |
| variant_valueless.test | 10 | 0.001541s | 0.001537s | 0.001526s | byte equality observed |
| variant_visit.test | 9 | 0.001511s | 0.001462s | 0.001508s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001448s | 0.001464s | 0.001438s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001467s | 0.001451s | 0.001452s | byte equality observed |
| variant_visit_r.test | 10 | 0.001478s | 0.001443s | 0.001469s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
