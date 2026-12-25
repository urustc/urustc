# libs/variant2/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| quick.test | RUN | 0.142275 | 0.342805 | 0.436637 | 0.001386 | 0.000719 | 0.001577 |
| variant_size.test | RUN | 0.244767 | 0.793514 | 0.849768 | 0.001569 | 0.001715 | 0.001524 |
| variant_alternative.test | RUN | 0.309215 | 2.543709 | 1.399929 | 0.001714 | 0.001746 | 0.001577 |
| variant_holds_alternative.test | RUN | 0.231406 | 0.598127 | 0.805319 | 0.001664 | 0.001700 | 0.001586 |
| variant_holds_alternative_cx.test | COMPILE | 0.147623 | 0.358484 | 0.463056 | — | — | — |
| variant_get_by_index.test | RUN | 0.365901 | 2.788239 | 1.731040 | 0.001740 | 0.001843 | 0.001667 |
| variant_get_by_index_cx.test | COMPILE | 0.155527 | 0.367819 | 0.487931 | — | — | — |
| variant_get_by_type.test | RUN | 0.377748 | 2.950458 | 1.843141 | 0.001760 | 0.001628 | 0.001616 |
| variant_get_by_type_cx.test | COMPILE | 0.139007 | 0.319333 | 0.418707 | — | — | — |
| variant_default_construct.test | RUN | 0.352080 | 2.201351 | 1.492355 | 0.001470 | 0.001508 | 0.001554 |
| variant_default_construct_cx.test | COMPILE | 0.154464 | 0.352686 | 0.480655 | — | — | — |
| variant_copy_construct.test | RUN | 0.544187 | 3.622815 | 2.689978 | 0.001604 | 0.001662 | 0.001646 |
| variant_copy_construct_cx.test | COMPILE | 0.177471 | 0.403599 | 0.578663 | — | — | — |
| variant_move_construct.test | RUN | 0.515611 | 3.134094 | 2.467761 | 0.001501 | 0.001468 | 0.001606 |
| variant_move_construct_cx.test | COMPILE | 0.137332 | 0.323876 | 0.415264 | — | — | — |
| variant_value_construct.test | RUN | 0.290870 | 0.820225 | 1.059353 | 0.001722 | 0.001670 | 0.001564 |
| variant_value_construct_cx.test | COMPILE | 0.158575 | 0.377206 | 0.505144 | — | — | — |
| variant_in_place_index_construct.test | RUN | 0.281835 | 0.825723 | 1.068810 | 0.001632 | 0.001638 | 0.001571 |
| variant_in_place_index_construct_cx.test | COMPILE | 0.157337 | 0.356350 | 0.482034 | — | — | — |
| variant_in_place_type_construct.test | RUN | 0.288802 | 0.820878 | 1.067065 | 0.001503 | 0.001599 | 0.001392 |
| variant_in_place_type_construct_cx.test | COMPILE | 0.157350 | 0.360952 | 0.484778 | — | — | — |
| variant_copy_assign.test | RUN | 0.375577 | 2.516088 | 1.651656 | 0.001595 | 0.001480 | 0.001332 |
| variant_copy_assign_cx.test | COMPILE | 0.137751 | 0.318654 | 0.408209 | — | — | — |
| variant_move_assign.test | RUN | 0.365013 | 2.518504 | 1.630190 | 0.001403 | 0.001690 | 0.001502 |
| variant_move_assign_cx.test | COMPILE | 0.139052 | 0.320463 | 0.404958 | — | — | — |
| variant_value_assign.test | RUN | 0.291026 | 0.912123 | 1.149414 | 0.001646 | 0.001715 | 0.001387 |
| variant_value_assign_cx.test | COMPILE | 0.137657 | 0.313063 | 0.414857 | — | — | — |
| variant_emplace_index.test | RUN | 0.325157 | 1.057768 | 1.274177 | 0.001363 | 0.001455 | 0.001666 |
| variant_emplace_index_cx.test | COMPILE | 0.136924 | 0.317073 | 0.403950 | — | — | — |
| variant_emplace_type.test | RUN | 0.301191 | 0.894607 | 1.121923 | 0.001700 | 0.001578 | 0.001618 |
| variant_emplace_type_cx.test | COMPILE | 0.136045 | 0.320065 | 0.401300 | — | — | — |
| variant_swap.test | RUN | 0.310406 | 1.113760 | 1.201183 | 0.001768 | 0.001619 | 0.001588 |
| variant_eq_ne.test | RUN | 0.249296 | 0.673789 | 0.873232 | 0.001422 | 0.001619 | 0.001590 |
| variant_eq_ne_cx.test | COMPILE | 0.137652 | 0.310139 | 0.389217 | — | — | — |
| variant_lt_gt.test | RUN | 0.276406 | 0.771680 | 0.926834 | 0.001692 | 0.001681 | 0.001581 |
| variant_lt_gt_cx.test | COMPILE | 0.138878 | 0.318921 | 0.411195 | — | — | — |
| variant_destroy.test | RUN | 0.266156 | 0.758809 | 0.930598 | 0.001548 | 0.001738 | 0.001592 |
| variant_visit.test | RUN | 1.541760 | 5.718125 | 15.408246 | 0.001429 | 0.001696 | 0.001588 |
| variant_convert_construct.test | RUN | 0.335930 | 0.995259 | 1.307917 | 0.001652 | 0.001690 | 0.001571 |
| variant_subset.test | RUN | 0.339514 | 1.073703 | 1.384701 | 0.001660 | 0.001723 | 0.001569 |
| variant_valueless.test | RUN | 0.258313 | 0.700848 | 0.905863 | 0.001867 | 0.001765 | 0.001506 |
| variant_copy_construct_throw.test | RUN | 0.199194 | 0.509686 | 0.654305 | 0.001514 | 0.001771 | 0.001643 |
| variant_move_construct_throw.test | RUN | 0.193315 | 0.502880 | 0.645329 | 0.001626 | 0.001657 | 0.001657 |
| variant_convert_construct_throw.test | RUN | 0.204799 | 0.556937 | 0.685690 | 0.001750 | 0.001809 | 0.001684 |
| variant_copy_assign_throw.test | RUN | 0.194301 | 0.491288 | 0.649488 | 0.001444 | 0.001724 | 0.001611 |
| variant_move_assign_throw.test | RUN | 0.194430 | 0.490474 | 0.658484 | 0.001555 | 0.001580 | 0.001624 |
| variant_get_by_index_nx.test | RUN | 0.423463 | 2.376515 | 1.665583 | 0.001588 | 0.001540 | 0.001627 |
| variant_get_by_index_cx_nx.test | COMPILE | 0.154563 | 0.368452 | 0.490745 | — | — | — |
| variant_get_by_type_nx.test | RUN | 0.441232 | 2.627384 | 1.772800 | 0.001724 | 0.001689 | 0.001573 |
| variant_get_by_type_cx_nx.test | COMPILE | 0.137193 | 0.317114 | 0.413033 | — | — | — |
| variant_subset_nx.test | RUN | 0.364876 | 1.056038 | 1.387616 | 0.001540 | 0.001744 | 0.001590 |
| variant_hash.test | RUN | 0.348130 | 1.205448 | 1.286963 | 0.001721 | 0.001682 | 0.001639 |
| variant_trivial.test | RUN | 1.959003 | 6.496653 | 9.584146 | 0.001578 | 0.001780 | 0.001460 |
| variant_special.test | RUN | 1.923987 | 7.008144 | 9.967190 | 0.001874 | 0.001808 | 0.001764 |
| variant_visit_derived.test | RUN | 0.233992 | 0.627906 | 0.938120 | 0.001619 | 0.001702 | 0.001618 |
| variant_many_types.test | RUN | 1.956975 | 9.066016 | 13.378184 | 0.001667 | 0.001446 | 0.001651 |
| variant_visit_r.test | RUN | 0.822945 | 2.885104 | 5.051808 | 0.001578 | 0.001666 | 0.001558 |
| variant_derived_construct.test | COMPILE | 0.141062 | 0.327276 | 0.434041 | — | — | — |
| variant_visit_by_index.test | RUN | 0.318377 | 0.851446 | 1.227655 | 0.001410 | 0.001657 | 0.001374 |
| variant_ostream_insert.test | RUN | 0.232481 | 0.668000 | 0.823842 | 0.001677 | 0.001732 | 0.001567 |
| is_output_streamable.test | RUN | 0.275651 | 1.362504 | 1.120174 | 0.001408 | 0.001750 | 0.001632 |
| variant_json_value_from.test | RUN | 0.429149 | 1.118003 | 1.455334 | 0.001674 | 0.001748 | 0.001698 |
| variant_json_value_to.test | RUN | 0.541017 | 1.544163 | 1.929926 | 0.001721 | 0.001752 | 0.001638 |
| variant_uses_double_storage.test | COMPILE | 0.147104 | 0.324181 | 0.478419 | — | — | — |
| variant_derived_construct2.test | RUN | 0.206043 | 0.533585 | 0.710774 | 0.001479 | 0.001640 | 0.001376 |
| variant_visit_cx.test | COMPILE | 0.134168 | 0.315588 | 0.393496 | — | — | — |
| variant_visit_cx_2.test | COMPILE | 0.135915 | 0.309542 | 0.404545 | — | — | — |
| variant_visit_r_cx.test | COMPILE | 0.135953 | 0.311362 | 0.403235 | — | — | — |
| variant_index_type_126.test | RUN | 1.234836 | 3.013393 | 6.114526 | 0.001595 | 0.001594 | 0.001626 |
| variant_index_type_127.test | RUN | 1.240495 | 3.060412 | 6.204301 | 0.001583 | 0.001656 | 0.001626 |
| variant_index_type_128.test | RUN | 1.256638 | 3.149638 | 6.321121 | 0.001590 | 0.001733 | 0.001643 |
| variant_index_type_129.test | RUN | 1.275711 | 3.124437 | 6.235752 | 0.001614 | 0.001583 | 0.001602 |
| variant_index_type_254.test | RUN | 4.273959 | 11.373662 | 19.166369 | 0.001580 | 0.001689 | 0.001691 |
| variant_index_type_255.test | RUN | 4.466335 | 11.380521 | 19.671129 | 0.001676 | 0.001692 | 0.001332 |
| variant_index_type_256.test | RUN | 4.483320 | 11.815395 | 19.415631 | 0.001719 | 0.001328 | 0.001563 |
| variant_index_type_257.test | RUN | 4.416931 | 11.957403 | 19.823674 | 0.001576 | 0.001674 | 0.001550 |
| variant_default_construct_cx_2.test | COMPILE | 0.131693 | 0.303806 | 0.438243 | — | — | — |
| variant_default_construct_cx_3.test | COMPILE | 0.127350 | 0.310534 | 0.393193 | — | — | — |
| variant_default_construct_cx_4.test | COMPILE | 0.137494 | 0.311217 | 0.395610 | — | — | — |
| variant_default_construct_cx_5.test | COMPILE | 0.136359 | 0.311530 | 0.407332 | — | — | — |
| variant_value_construct_cx_2.test | COMPILE | 0.135592 | 0.309889 | 0.408022 | — | — | — |
| variant_value_construct_cx_3.test | COMPILE | 0.128152 | 0.304337 | 0.361094 | — | — | — |
| variant_value_construct_cx_4.test | COMPILE | 0.107261 | 0.250982 | 0.317569 | — | — | — |
| variant_issue_55.test | RUN | 0.176129 | 0.579647 | 0.605034 | 0.001222 | 0.001187 | 0.001175 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992× | 0.996×, 0.988× | 1.001× |
| clang | 0.991× | 0.989×, 0.994× | 1.006× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| is_output_streamable.test | 10 | 0.001140s | 0.001164s | 0.001124s | byte equality observed |
| quick.test | 10 | 0.001123s | 0.000499s | 0.001145s | byte equality observed |
| variant_alternative.test | 10 | 0.001165s | 0.001164s | 0.001159s | byte equality observed |
| variant_convert_construct.test | 10 | 0.001156s | 0.001168s | 0.001133s | byte equality observed |
| variant_convert_construct_throw.test | 10 | 0.001176s | 0.001171s | 0.001197s | byte equality observed |
| variant_copy_assign.test | 10 | 0.001162s | 0.001179s | 0.001136s | byte equality observed |
| variant_copy_assign_throw.test | 10 | 0.001195s | 0.001168s | 0.001168s | byte equality observed |
| variant_copy_construct.test | 10 | 0.001151s | 0.001196s | 0.001141s | byte equality observed |
| variant_copy_construct_throw.test | 10 | 0.001166s | 0.001180s | 0.001181s | byte equality observed |
| variant_default_construct.test | 10 | 0.001159s | 0.001169s | 0.001163s | byte equality observed |
| variant_derived_construct2.test | 10 | 0.001159s | 0.001162s | 0.001145s | byte equality observed |
| variant_destroy.test | 10 | 0.001155s | 0.001135s | 0.001168s | byte equality observed |
| variant_emplace_index.test | 10 | 0.001166s | 0.001170s | 0.001146s | byte equality observed |
| variant_emplace_type.test | 10 | 0.001154s | 0.001160s | 0.001157s | byte equality observed |
| variant_eq_ne.test | 10 | 0.001145s | 0.001169s | 0.001160s | byte equality observed |
| variant_get_by_index.test | 10 | 0.001233s | 0.001252s | 0.001227s | byte equality observed |
| variant_get_by_index_nx.test | 10 | 0.001159s | 0.001156s | 0.001147s | byte equality observed |
| variant_get_by_type.test | 10 | 0.001231s | 0.001218s | 0.001194s | byte equality observed |
| variant_get_by_type_nx.test | 10 | 0.001160s | 0.001164s | 0.001145s | byte equality observed |
| variant_hash.test | 10 | 0.001166s | 0.001184s | 0.001120s | byte equality observed |
| variant_holds_alternative.test | 10 | 0.001137s | 0.001164s | 0.001147s | byte equality observed |
| variant_in_place_index_construct.test | 10 | 0.001169s | 0.001162s | 0.001156s | byte equality observed |
| variant_in_place_type_construct.test | 10 | 0.001161s | 0.001167s | 0.001134s | byte equality observed |
| variant_index_type_126.test | 10 | 0.001147s | 0.001156s | 0.001147s | byte equality observed |
| variant_index_type_127.test | 10 | 0.001159s | 0.001126s | 0.001160s | byte equality observed |
| variant_index_type_128.test | 10 | 0.001156s | 0.001141s | 0.001133s | byte equality observed |
| variant_index_type_129.test | 10 | 0.001145s | 0.001129s | 0.001172s | byte equality observed |
| variant_index_type_254.test | 10 | 0.001154s | 0.001159s | 0.001145s | byte equality observed |
| variant_index_type_255.test | 10 | 0.001155s | 0.001139s | 0.001126s | byte equality observed |
| variant_index_type_256.test | 10 | 0.001152s | 0.001131s | 0.001164s | byte equality observed |
| variant_index_type_257.test | 10 | 0.001145s | 0.001142s | 0.001158s | byte equality observed |
| variant_issue_55.test | 10 | 0.001161s | 0.001184s | 0.001156s | byte equality observed |
| variant_json_value_from.test | 10 | 0.001200s | 0.001205s | 0.001141s | byte equality observed |
| variant_json_value_to.test | 10 | 0.001177s | 0.001199s | 0.001181s | byte equality observed |
| variant_lt_gt.test | 10 | 0.001151s | 0.001144s | 0.001130s | byte equality observed |
| variant_many_types.test | 10 | 0.001178s | 0.001162s | 0.001182s | byte equality observed |
| variant_move_assign.test | 10 | 0.001172s | 0.001167s | 0.001154s | byte equality observed |
| variant_move_assign_throw.test | 10 | 0.001177s | 0.001139s | 0.001159s | byte equality observed |
| variant_move_construct.test | 10 | 0.001182s | 0.001160s | 0.001160s | byte equality observed |
| variant_move_construct_throw.test | 10 | 0.001199s | 0.001178s | 0.001200s | byte equality observed |
| variant_ostream_insert.test | 10 | 0.001186s | 0.001196s | 0.001151s | byte equality observed |
| variant_size.test | 10 | 0.001152s | 0.001162s | 0.001160s | byte equality observed |
| variant_special.test | 10 | 0.001237s | 0.001218s | 0.001199s | byte equality observed |
| variant_subset.test | 10 | 0.001192s | 0.001201s | 0.001188s | byte equality observed |
| variant_subset_nx.test | 10 | 0.001162s | 0.001174s | 0.001157s | byte equality observed |
| variant_swap.test | 10 | 0.001163s | 0.001164s | 0.001160s | byte equality observed |
| variant_trivial.test | 10 | 0.001194s | 0.001210s | 0.001163s | byte equality observed |
| variant_value_assign.test | 10 | 0.001164s | 0.001176s | 0.001162s | byte equality observed |
| variant_value_construct.test | 10 | 0.001173s | 0.001177s | 0.001168s | byte equality observed |
| variant_valueless.test | 10 | 0.001194s | 0.001190s | 0.001169s | byte equality observed |
| variant_visit.test | 10 | 0.001175s | 0.001182s | 0.001165s | byte equality observed |
| variant_visit_by_index.test | 10 | 0.001143s | 0.001175s | 0.001156s | byte equality observed |
| variant_visit_derived.test | 10 | 0.001167s | 0.001131s | 0.001170s | byte equality observed |
| variant_visit_r.test | 10 | 0.001184s | 0.001161s | 0.001156s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
