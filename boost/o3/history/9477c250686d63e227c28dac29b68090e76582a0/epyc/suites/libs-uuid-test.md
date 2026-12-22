# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.442997 | 0.942369 | 1.463555 | 0.000708 | 0.000753 | 0.001682 |
| test_uuid.test | RUN | 0.274078 | 0.763934 | 1.001172 | 0.001848 | 0.001835 | 0.001702 |
| test_uuid_no_simd.test | RUN | 0.272801 | 0.734809 | 0.901415 | 0.001642 | 0.001536 | 0.001454 |
| test_uuid_2.test | RUN | 0.185197 | 0.554857 | 0.675341 | 0.001552 | 0.001621 | 0.001392 |
| test_uuid_3.test | RUN | 0.152979 | 0.393049 | 0.522082 | 0.001652 | 0.001821 | 0.001653 |
| test_alignment.test | RUN | 0.143398 | 0.361780 | 0.485585 | 0.001485 | 0.001377 | 0.001765 |
| test_alignment_2.test | RUN | 0.150931 | 0.329246 | 0.504925 | 0.001553 | 0.001656 | 0.001406 |
| test_attribute_packed.test | RUN | 0.143419 | 0.346360 | 0.506091 | 0.001636 | 0.001797 | 0.001356 |
| test_pragma_pack.test | RUN | 0.144913 | 0.347418 | 0.471756 | 0.001818 | 0.001760 | 0.001449 |
| test_data.test | RUN | 0.182817 | 0.622104 | 0.687190 | 0.001660 | 0.001778 | 0.001617 |
| test_comparison.test | RUN | 0.242517 | 0.726869 | 0.896183 | 0.001764 | 0.001799 | 0.001392 |
| test_comparison_no_simd.test | RUN | 0.232037 | 0.830723 | 0.857426 | 0.001703 | 0.001659 | 0.001690 |
| test_io.test | RUN | 0.333595 | 1.359030 | 1.358172 | 0.001852 | 0.001784 | 0.001778 |
| test_io_no_simd.test | RUN | 0.323681 | 1.349435 | 1.277557 | 0.001640 | 0.001905 | 0.001818 |
| test_io_2.test | RUN | 0.244622 | 1.403777 | 0.934661 | 0.001584 | 0.001718 | 0.001698 |
| test_io_2_no_simd.test | RUN | 0.221422 | 1.324760 | 0.895023 | 0.001806 | 0.001855 | 0.001578 |
| test_to_chars.test | RUN | 0.219673 | 0.879630 | 0.884779 | 0.001725 | 0.001869 | 0.001671 |
| test_to_chars_no_simd.test | RUN | 0.215598 | 0.896118 | 0.832760 | 0.001610 | 0.001720 | 0.001812 |
| test_to_chars_2.test | RUN | 0.273022 | 1.620134 | 1.055183 | 0.001748 | 0.001794 | 0.001523 |
| test_to_chars_2_no_simd.test | RUN | 0.289079 | 1.709870 | 0.954571 | 0.001607 | 0.001579 | 0.001714 |
| test_to_chars_3.test | RUN | 0.186289 | 0.587197 | 0.622170 | 0.001498 | 0.001537 | 0.001620 |
| test_from_chars.test | RUN | 0.206762 | 0.832157 | 0.747078 | 0.001623 | 0.001513 | 0.001741 |
| test_from_chars_no_simd.test | RUN | 0.168056 | 0.670445 | 0.601704 | 0.001551 | 0.001685 | 0.001520 |
| test_from_chars_2.test | RUN | 0.197325 | 0.781260 | 0.728419 | 0.001528 | 0.001740 | 0.001792 |
| test_from_chars_2_no_simd.test | RUN | 0.160055 | 0.602738 | 0.587408 | 0.001502 | 0.001607 | 0.001620 |
| test_uuid_from_string.test | RUN | 0.227298 | 0.860220 | 0.877450 | 0.001554 | 0.001606 | 0.001594 |
| test_uuid_from_string_2.test | RUN | 0.208225 | 0.786924 | 0.732177 | 0.001852 | 0.001962 | 0.001720 |
| test_uuid_from_string_3.test | RUN | 0.213536 | 0.789753 | 0.785459 | 0.001662 | 0.001738 | 0.001798 |
| test_uuid_clock.test | RUN | 0.134609 | 0.323424 | 0.472051 | 0.001348 | 0.001847 | 0.001455 |
| test_nil_generator.test | RUN | 0.158857 | 0.387247 | 0.552052 | 0.001700 | 0.001440 | 0.001682 |
| test_string_generator.test | RUN | 0.196342 | 0.642938 | 0.726429 | 0.001740 | 0.001853 | 0.001848 |
| test_string_generator_2.test | RUN | 0.212599 | 0.875620 | 0.826808 | 0.001555 | 0.001847 | 0.001722 |
| test_random_generator.test | RUN | 0.341981 | 1.723691 | 1.243125 | 0.002466 | 0.002541 | 0.002498 |
| test_random_generator_2.test | RUN | 0.234257 | 0.656111 | 0.849094 | 0.001307 | 0.001792 | 0.001742 |
| test_name_generator.test | RUN | 0.220715 | 2.165253 | 0.915838 | 0.001373 | 0.001786 | 0.001629 |
| test_namespaces.test | RUN | 0.175499 | 0.462702 | 0.630813 | 0.001695 | 0.001828 | 0.001577 |
| test_name_generator_md5.test | RUN | 0.225974 | 1.050328 | 0.868853 | 0.001694 | 0.001824 | 0.001729 |
| test_name_generator_sha1.test | RUN | 0.218128 | 3.220123 | 0.881916 | 0.001640 | 0.001548 | 0.001579 |
| test_time_generator.test | RUN | 0.229970 | 0.662651 | 0.824181 | 0.001577 | 0.001899 | 0.001670 |
| test_time_generator_v1.test | RUN | 0.258324 | 0.734830 | 0.923999 | 0.001915 | 0.002346 | 0.002302 |
| test_time_generator_v1_2.test | RUN | 0.253418 | 0.689940 | 0.888405 | 0.001868 | 0.002165 | 0.002044 |
| test_time_generator_v1_3.test | RUN | 0.274016 | 0.729491 | 0.997160 | 0.004383 | 0.004324 | 0.004586 |
| test_time_generator_v6.test | RUN | 0.258225 | 0.729382 | 0.931341 | 0.001810 | 0.002380 | 0.002019 |
| test_time_generator_v6_2.test | RUN | 0.251839 | 0.691398 | 0.893615 | 0.001726 | 0.002172 | 0.001836 |
| test_time_generator_v6_3.test | RUN | 0.283037 | 0.712215 | 0.995904 | 0.004792 | 0.004550 | 0.004398 |
| test_time_generator_v7.test | RUN | 0.241344 | 0.715245 | 0.936251 | 0.001677 | 0.002158 | 0.001637 |
| test_time_generator_v7_2.test | RUN | 0.228823 | 0.636512 | 0.827351 | 0.001642 | 0.001860 | 0.001470 |
| test_time_generator_v7_3.test | RUN | 0.241555 | 0.808104 | 0.863514 | 0.002172 | 0.002528 | 0.002386 |
| test_serialization.test | RUN | 0.421841 | 1.231646 | 1.487140 | 0.001841 | 0.001600 | 0.001818 |
| test_tagging.test | RUN | 0.233613 | 0.770588 | 0.883045 | 0.001650 | 0.001574 | 0.001666 |
| test_uuid_class.test | RUN | 0.250403 | 0.693110 | 0.922961 | 0.001560 | 0.001490 | 0.001542 |
| test_uuid_in_map.test | RUN | 0.275733 | 0.802366 | 0.952649 | 0.001596 | 0.001660 | 0.001702 |
| test_hash.test | RUN | 0.269501 | 0.730669 | 0.917198 | 0.001671 | 0.001770 | 0.001592 |
| test_hash_value.test | RUN | 0.194568 | 0.504711 | 0.675859 | 0.004705 | 0.004785 | 0.004745 |
| test_std_unordered.test | RUN | 0.255824 | 0.800874 | 0.906207 | 0.001713 | 0.001880 | 0.001574 |
| test_boost_unordered.test | RUN | 0.364742 | 1.053498 | 1.201212 | 0.001560 | 0.001759 | 0.001620 |
| test_detail_md5.test | RUN | 0.178921 | 0.511482 | 0.666725 | 0.001676 | 0.001595 | 0.001201 |
| test_detail_sha1.test | RUN | 0.162770 | 0.632096 | 0.609686 | 0.009750 | 0.009052 | 0.008548 |
| test_detail_endian.test | RUN | 0.125018 | 0.372749 | 0.457834 | 0.001726 | 0.001788 | 0.001480 |
| test_detail_chacha20.test | RUN | 0.139309 | 0.451124 | 0.471315 | 0.001685 | 0.001484 | 0.001468 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.122582 | 0.258643 | 0.373657 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.124980 | 0.264019 | 0.373834 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.211117 | 0.525660 | 0.695015 | 0.001813 | 0.001676 | 0.001753 |
| test_bench_random.test | RUN | 0.232736 | 0.664928 | 0.863722 | 0.005435 | 0.005710 | 0.005599 |
| test_entropy_error.test | RUN | 0.115270 | 0.312044 | 0.395242 | 0.001712 | 0.001669 | 0.001396 |
| test_detail_random_provider.test | RUN | 0.220101 | 0.529008 | 0.755211 | 0.001371 | 0.001589 | 0.001340 |
| test_constants.test | RUN | 0.171278 | 0.475161 | 0.594728 | 0.001596 | 0.001815 | 0.001672 |
| test_uuid_cx.test | COMPILE | 0.101585 | 0.238443 | 0.319357 | — | — | — |
| test_uuid_cx2.test | RUN | 0.184854 | 0.549198 | 0.652354 | 0.001670 | 0.001627 | 0.001627 |
| test_uuid_cx3.test | RUN | 0.165405 | 0.426536 | 0.618780 | 0.001634 | 0.001465 | 0.001515 |
| test_uuid_cx3_no_simd.test | RUN | 0.153765 | 0.407573 | 0.503745 | 0.001596 | 0.001557 | 0.001573 |
| test_hash_value_cx.test | RUN | 0.155107 | 0.388391 | 0.559990 | 0.001203 | 0.001728 | 0.001335 |
| test_string_generator_cx.test | RUN | 0.172193 | 0.474328 | 0.594914 | 0.001570 | 0.001522 | 0.001652 |
| test_string_generator_cx2.test | RUN | 0.226216 | 0.580730 | 0.683297 | 0.001508 | 0.001707 | 0.001757 |
| test_constants_cx.test | RUN | 0.147841 | 0.343871 | 0.517019 | 0.001728 | 0.001514 | 0.001499 |
| test_from_chars_cx.test | RUN | 0.196853 | 0.635586 | 0.682394 | 0.001571 | 0.001803 | 0.001592 |
| test_from_chars_cx2.test | RUN | 0.201342 | 0.789249 | 0.691948 | 0.001732 | 0.001772 | 0.001691 |
| test_to_chars_cx.test | RUN | 0.204113 | 0.723178 | 0.700509 | 0.001686 | 0.001739 | 0.001252 |
| test_uuid_from_string_cx.test | RUN | 0.211737 | 0.721389 | 0.742943 | 0.001273 | 0.001273 | 0.001218 |
| quick.test | RUN | 0.219517 | 0.570194 | 0.730119 | 0.001090 | 0.001534 | 0.000999 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.983× | 0.985×, 0.981× | 0.989× |
| clang | 1.000× | 1.001×, 0.999× | 0.972× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001126s | 0.001117s | 0.001110s | byte equality observed |
| test_alignment.test | 10 | 0.001135s | 0.001099s | 0.001125s | byte equality observed |
| test_alignment_2.test | 10 | 0.001123s | 0.001126s | 0.001115s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001102s | 0.001124s | 0.001116s | byte equality observed |
| test_bench_random.test | 4 | 0.005091s | 0.005141s | 0.005086s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001202s | 0.001159s | 0.001189s | byte equality observed |
| test_comparison.test | 10 | 0.001194s | 0.001167s | 0.001162s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001157s | 0.001165s | 0.001140s | byte equality observed |
| test_constants.test | 10 | 0.001134s | 0.001125s | 0.001125s | byte equality observed |
| test_constants_cx.test | 10 | 0.001092s | 0.001107s | 0.001082s | byte equality observed |
| test_data.test | 10 | 0.001124s | 0.001131s | 0.001126s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001103s | 0.001122s | 0.001116s | byte equality observed |
| test_detail_endian.test | 10 | 0.001105s | 0.001114s | 0.001104s | byte equality observed |
| test_detail_md5.test | 10 | 0.001138s | 0.001131s | 0.001121s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001126s | 0.001092s | 0.001116s | byte equality observed |
| test_detail_sha1.test | 3 | 0.008683s | 0.008353s | 0.007594s | byte equality observed |
| test_entropy_error.test | 10 | 0.001124s | 0.001092s | 0.001107s | byte equality observed |
| test_from_chars.test | 10 | 0.001099s | 0.001118s | 0.001122s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001109s | 0.001095s | 0.001117s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001127s | 0.001114s | 0.001132s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001121s | 0.001105s | 0.001127s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001127s | 0.001109s | 0.001121s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001113s | 0.001115s | 0.001118s | byte equality observed |
| test_hash.test | 10 | 0.001156s | 0.001142s | 0.001128s | byte equality observed |
| test_hash_value.test | 6 | 0.004155s | 0.004081s | 0.004059s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001114s | 0.001099s | 0.001107s | byte equality observed |
| test_include1.test | 10 | 0.000519s | 0.000507s | 0.001103s | byte equality observed |
| test_io.test | 10 | 0.001210s | 0.001192s | 0.001220s | byte equality observed |
| test_io_2.test | 10 | 0.001264s | 0.001272s | 0.001261s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001267s | 0.001301s | 0.001256s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001205s | 0.001217s | 0.001202s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001133s | 0.001141s | 0.001144s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001147s | 0.001168s | 0.001156s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001161s | 0.001155s | 0.001155s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001170s | 0.001154s | 0.001170s | byte equality observed |
| test_namespaces.test | 10 | 0.001130s | 0.001117s | 0.001116s | byte equality observed |
| test_nil_generator.test | 10 | 0.001129s | 0.001118s | 0.001152s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001121s | 0.001145s | 0.001115s | byte equality observed |
| test_random_generator.test | 10 | 0.001975s | 0.001968s | 0.001945s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001151s | 0.001141s | 0.001141s | byte equality observed |
| test_serialization.test | 10 | 0.001230s | 0.001261s | 0.001201s | byte equality observed |
| test_std_unordered.test | 10 | 0.001221s | 0.001192s | 0.001200s | byte equality observed |
| test_string_generator.test | 10 | 0.001234s | 0.001241s | 0.001200s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001155s | 0.001163s | 0.001154s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001151s | 0.001132s | 0.001108s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001134s | 0.001110s | 0.001141s | byte equality observed |
| test_tagging.test | 10 | 0.001137s | 0.001125s | 0.001103s | byte equality observed |
| test_time_generator.test | 10 | 0.001160s | 0.001134s | 0.001115s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001579s | 0.001656s | 0.001692s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001408s | 0.001428s | 0.001410s | byte equality observed |
| test_time_generator_v1_3.test | 6 | 0.003644s | 0.003578s | 0.003620s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001588s | 0.001648s | 0.001684s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001383s | 0.001411s | 0.001426s | byte equality observed |
| test_time_generator_v6_3.test | 6 | 0.003645s | 0.003533s | 0.003682s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001391s | 0.001422s | 0.001409s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001207s | 0.001204s | 0.001191s | byte equality observed |
| test_time_generator_v7_3.test | 10 | 0.001808s | 0.001789s | 0.001771s | byte equality observed |
| test_to_chars.test | 10 | 0.001227s | 0.001215s | 0.001211s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001166s | 0.001154s | 0.001151s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001135s | 0.001155s | 0.001124s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001138s | 0.001132s | 0.001140s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001154s | 0.001124s | 0.001128s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001189s | 0.001201s | 0.001171s | byte equality observed |
| test_uuid.test | 10 | 0.001133s | 0.001113s | 0.001106s | byte equality observed |
| test_uuid_2.test | 10 | 0.001125s | 0.001133s | 0.001113s | byte equality observed |
| test_uuid_3.test | 10 | 0.001116s | 0.001116s | 0.001117s | byte equality observed |
| test_uuid_class.test | 10 | 0.001162s | 0.001140s | 0.001141s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001138s | 0.001123s | 0.001095s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001130s | 0.001157s | 0.001144s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001125s | 0.001109s | 0.001141s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001130s | 0.001111s | 0.001115s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001141s | 0.001162s | 0.001126s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001398s | 0.001393s | 0.001440s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001224s | 0.001226s | 0.001232s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001133s | 0.001126s | 0.001088s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001133s | 0.001142s | 0.001118s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001121s | 0.001135s | 0.001116s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50994538316).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
