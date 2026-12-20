# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.453556 | 0.954584 | 1.485689 | 0.000793 | 0.000774 | 0.001582 |
| test_uuid.test | RUN | 0.270717 | 0.756415 | 1.016462 | 0.001813 | 0.001678 | 0.001853 |
| test_uuid_no_simd.test | RUN | 0.257868 | 0.734329 | 0.883744 | 0.001814 | 0.001843 | 0.001722 |
| test_uuid_2.test | RUN | 0.187375 | 0.568238 | 0.685645 | 0.001676 | 0.001608 | 0.001345 |
| test_uuid_3.test | RUN | 0.153103 | 0.382991 | 0.569623 | 0.001692 | 0.001772 | 0.001518 |
| test_alignment.test | RUN | 0.145007 | 0.366428 | 0.478418 | 0.001918 | 0.001668 | 0.001696 |
| test_alignment_2.test | RUN | 0.151485 | 0.332671 | 0.481732 | 0.001828 | 0.001536 | 0.001760 |
| test_attribute_packed.test | RUN | 0.143769 | 0.357891 | 0.507260 | 0.001699 | 0.001824 | 0.001372 |
| test_pragma_pack.test | RUN | 0.144162 | 0.341786 | 0.502373 | 0.001774 | 0.001847 | 0.001624 |
| test_data.test | RUN | 0.175476 | 0.625918 | 0.679142 | 0.001678 | 0.001783 | 0.001785 |
| test_comparison.test | RUN | 0.237000 | 0.729155 | 0.904659 | 0.001769 | 0.001754 | 0.001470 |
| test_comparison_no_simd.test | RUN | 0.237159 | 0.818926 | 0.870360 | 0.001784 | 0.001546 | 0.001581 |
| test_io.test | RUN | 0.300081 | 1.366351 | 1.414019 | 0.002054 | 0.001892 | 0.001892 |
| test_io_no_simd.test | RUN | 0.302211 | 1.343116 | 1.304866 | 0.001669 | 0.001506 | 0.001994 |
| test_io_2.test | RUN | 0.235817 | 1.401333 | 0.959200 | 0.001932 | 0.001948 | 0.001679 |
| test_io_2_no_simd.test | RUN | 0.215584 | 1.321144 | 0.902744 | 0.001532 | 0.001700 | 0.001948 |
| test_to_chars.test | RUN | 0.219717 | 0.881491 | 0.917783 | 0.001788 | 0.001934 | 0.001868 |
| test_to_chars_no_simd.test | RUN | 0.213186 | 0.895980 | 0.852106 | 0.001377 | 0.001789 | 0.001860 |
| test_to_chars_2.test | RUN | 0.261703 | 1.614966 | 1.068139 | 0.001546 | 0.001675 | 0.001713 |
| test_to_chars_2_no_simd.test | RUN | 0.276859 | 1.734576 | 0.978290 | 0.001638 | 0.001580 | 0.001824 |
| test_to_chars_3.test | RUN | 0.183869 | 0.584360 | 0.637383 | 0.001563 | 0.001594 | 0.001572 |
| test_from_chars.test | RUN | 0.197790 | 0.834542 | 0.724487 | 0.001545 | 0.001730 | 0.001748 |
| test_from_chars_no_simd.test | RUN | 0.161817 | 0.677150 | 0.639548 | 0.001318 | 0.001652 | 0.001785 |
| test_from_chars_2.test | RUN | 0.191821 | 0.782880 | 0.745776 | 0.001638 | 0.001614 | 0.001577 |
| test_from_chars_2_no_simd.test | RUN | 0.158481 | 0.612409 | 0.567631 | 0.001746 | 0.001736 | 0.001770 |
| test_uuid_from_string.test | RUN | 0.229914 | 0.858199 | 0.882157 | 0.001542 | 0.001615 | 0.001701 |
| test_uuid_from_string_2.test | RUN | 0.204445 | 0.786887 | 0.758697 | 0.001860 | 0.002090 | 0.002076 |
| test_uuid_from_string_3.test | RUN | 0.204187 | 0.780816 | 0.797590 | 0.001750 | 0.001708 | 0.001936 |
| test_uuid_clock.test | RUN | 0.133330 | 0.323897 | 0.485308 | 0.001494 | 0.001799 | 0.001765 |
| test_nil_generator.test | RUN | 0.158205 | 0.400396 | 0.569306 | 0.001677 | 0.001558 | 0.001718 |
| test_string_generator.test | RUN | 0.184258 | 0.628852 | 0.751222 | 0.001760 | 0.001917 | 0.001885 |
| test_string_generator_2.test | RUN | 0.210898 | 0.891613 | 0.829095 | 0.001538 | 0.001562 | 0.001764 |
| test_random_generator.test | RUN | 0.345029 | 1.715640 | 1.285305 | 0.002455 | 0.002578 | 0.002600 |
| test_random_generator_2.test | RUN | 0.234464 | 0.660585 | 0.850842 | 0.001347 | 0.001786 | 0.001772 |
| test_name_generator.test | RUN | 0.201669 | 2.189976 | 0.938916 | 0.001714 | 0.001759 | 0.001636 |
| test_namespaces.test | RUN | 0.169388 | 0.471547 | 0.634995 | 0.001241 | 0.001826 | 0.001774 |
| test_name_generator_md5.test | RUN | 0.217712 | 1.057579 | 0.858759 | 0.001642 | 0.001845 | 0.001850 |
| test_name_generator_sha1.test | RUN | 0.209352 | 3.265223 | 0.883096 | 0.001674 | 0.001897 | 0.001474 |
| test_time_generator.test | RUN | 0.230813 | 0.667465 | 0.883082 | 0.001541 | 0.001786 | 0.001918 |
| test_time_generator_v1.test | RUN | 0.253712 | 0.733852 | 0.925948 | 0.001954 | 0.002256 | 0.002343 |
| test_time_generator_v1_2.test | RUN | 0.258996 | 0.696404 | 0.860355 | 0.001991 | 0.002048 | 0.002138 |
| test_time_generator_v1_3.test | RUN | 0.279646 | 0.730830 | 0.982934 | 0.004748 | 0.004468 | 0.003412 |
| test_time_generator_v6.test | RUN | 0.262711 | 0.750980 | 0.991604 | 0.001900 | 0.002280 | 0.002218 |
| test_time_generator_v6_2.test | RUN | 0.253672 | 0.692819 | 0.928196 | 0.001704 | 0.002134 | 0.001691 |
| test_time_generator_v6_3.test | RUN | 0.278157 | 0.734132 | 0.974823 | 0.004603 | 0.004425 | 0.004422 |
| test_time_generator_v7.test | RUN | 0.246454 | 0.743570 | 0.934732 | 0.001731 | 0.002018 | 0.002154 |
| test_time_generator_v7_2.test | RUN | 0.231366 | 0.645981 | 0.862917 | 0.001726 | 0.001895 | 0.001417 |
| test_time_generator_v7_3.test | RUN | 0.232856 | 0.811451 | 0.832301 | 0.002104 | 0.002564 | 0.002288 |
| test_serialization.test | RUN | 0.431947 | 1.265487 | 1.511362 | 0.001962 | 0.001675 | 0.001963 |
| test_tagging.test | RUN | 0.235569 | 0.776361 | 0.897429 | 0.001704 | 0.001504 | 0.001700 |
| test_uuid_class.test | RUN | 0.242551 | 0.687484 | 0.922469 | 0.001549 | 0.001657 | 0.001538 |
| test_uuid_in_map.test | RUN | 0.267961 | 0.810450 | 0.986141 | 0.001523 | 0.001834 | 0.001814 |
| test_hash.test | RUN | 0.273517 | 0.719051 | 0.958641 | 0.001699 | 0.001795 | 0.001784 |
| test_hash_value.test | RUN | 0.191678 | 0.503392 | 0.664500 | 0.004843 | 0.005038 | 0.004859 |
| test_std_unordered.test | RUN | 0.252887 | 0.810599 | 0.945479 | 0.001768 | 0.001821 | 0.001718 |
| test_boost_unordered.test | RUN | 0.349675 | 1.036006 | 1.167842 | 0.001794 | 0.001596 | 0.001617 |
| test_detail_md5.test | RUN | 0.169552 | 0.501797 | 0.665090 | 0.001550 | 0.001638 | 0.001807 |
| test_detail_sha1.test | RUN | 0.155534 | 0.644736 | 0.622802 | 0.009306 | 0.008870 | 0.008770 |
| test_detail_endian.test | RUN | 0.121193 | 0.383156 | 0.443631 | 0.001550 | 0.001606 | 0.001756 |
| test_detail_chacha20.test | RUN | 0.134155 | 0.459522 | 0.473065 | 0.001794 | 0.001856 | 0.001745 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.122806 | 0.269261 | 0.350781 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.124906 | 0.221520 | 0.342290 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.207126 | 0.513536 | 0.694989 | 0.001764 | 0.001932 | 0.001722 |
| test_bench_random.test | RUN | 0.234253 | 0.666594 | 0.887277 | 0.005665 | 0.005682 | 0.005717 |
| test_entropy_error.test | RUN | 0.113141 | 0.307969 | 0.402732 | 0.001501 | 0.001470 | 0.001638 |
| test_detail_random_provider.test | RUN | 0.221743 | 0.531654 | 0.763571 | 0.001470 | 0.001560 | 0.001562 |
| test_constants.test | RUN | 0.168045 | 0.489966 | 0.598522 | 0.001538 | 0.001672 | 0.001516 |
| test_uuid_cx.test | COMPILE | 0.098820 | 0.222012 | 0.305201 | — | — | — |
| test_uuid_cx2.test | RUN | 0.172891 | 0.550157 | 0.653066 | 0.001612 | 0.001603 | 0.001727 |
| test_uuid_cx3.test | RUN | 0.159594 | 0.430279 | 0.622144 | 0.001257 | 0.001682 | 0.001435 |
| test_uuid_cx3_no_simd.test | RUN | 0.150609 | 0.402585 | 0.554032 | 0.001708 | 0.001625 | 0.001576 |
| test_hash_value_cx.test | RUN | 0.152648 | 0.397427 | 0.521978 | 0.001344 | 0.001824 | 0.001351 |
| test_string_generator_cx.test | RUN | 0.165887 | 0.450014 | 0.613931 | 0.001638 | 0.001650 | 0.001753 |
| test_string_generator_cx2.test | RUN | 0.186071 | 0.584589 | 0.722276 | 0.001535 | 0.001807 | 0.001565 |
| test_constants_cx.test | RUN | 0.148845 | 0.347030 | 0.533807 | 0.001658 | 0.001519 | 0.001276 |
| test_from_chars_cx.test | RUN | 0.186213 | 0.631530 | 0.648064 | 0.001433 | 0.001827 | 0.001588 |
| test_from_chars_cx2.test | RUN | 0.189929 | 0.791712 | 0.726920 | 0.001640 | 0.001825 | 0.001820 |
| test_to_chars_cx.test | RUN | 0.201556 | 0.719679 | 0.794744 | 0.001411 | 0.001858 | 0.001356 |
| test_uuid_from_string_cx.test | RUN | 0.204522 | 0.711922 | 0.694320 | 0.001272 | 0.001305 | 0.001210 |
| quick.test | RUN | 0.214145 | 0.540529 | 0.751268 | 0.001052 | 0.001241 | 0.001203 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 0.989×, 1.016× | 0.998× |
| clang | 0.999× | 1.003×, 0.996× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001097s | 0.001097s | 0.001086s | byte equality observed |
| test_alignment.test | 10 | 0.001110s | 0.001103s | 0.001126s | byte equality observed |
| test_alignment_2.test | 10 | 0.001130s | 0.001110s | 0.001110s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001089s | 0.001127s | 0.001101s | byte equality observed |
| test_bench_random.test | 4 | 0.005088s | 0.005118s | 0.005141s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001186s | 0.001199s | 0.001173s | byte equality observed |
| test_comparison.test | 10 | 0.001168s | 0.001125s | 0.001175s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001166s | 0.001156s | 0.001166s | byte equality observed |
| test_constants.test | 10 | 0.001110s | 0.001141s | 0.001110s | byte equality observed |
| test_constants_cx.test | 10 | 0.001097s | 0.001110s | 0.001083s | byte equality observed |
| test_data.test | 10 | 0.001119s | 0.001137s | 0.001107s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001117s | 0.001112s | 0.001116s | byte equality observed |
| test_detail_endian.test | 10 | 0.001133s | 0.001103s | 0.001116s | byte equality observed |
| test_detail_md5.test | 10 | 0.001146s | 0.001130s | 0.001148s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001129s | 0.001097s | 0.001126s | byte equality observed |
| test_detail_sha1.test | 3 | 0.008911s | 0.007980s | 0.007519s | byte equality observed |
| test_entropy_error.test | 10 | 0.001102s | 0.001095s | 0.001119s | byte equality observed |
| test_from_chars.test | 10 | 0.001094s | 0.001094s | 0.001147s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001098s | 0.001134s | 0.001115s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001120s | 0.001133s | 0.001097s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001090s | 0.001146s | 0.001135s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001126s | 0.001140s | 0.001121s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001087s | 0.001133s | 0.001112s | byte equality observed |
| test_hash.test | 10 | 0.001126s | 0.001143s | 0.001105s | byte equality observed |
| test_hash_value.test | 6 | 0.004032s | 0.004113s | 0.004047s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001101s | 0.001110s | 0.001103s | byte equality observed |
| test_include1.test | 10 | 0.000502s | 0.000516s | 0.001105s | byte equality observed |
| test_io.test | 10 | 0.001167s | 0.001193s | 0.001159s | byte equality observed |
| test_io_2.test | 10 | 0.001230s | 0.001242s | 0.001244s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001235s | 0.001271s | 0.001285s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001187s | 0.001200s | 0.001192s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001111s | 0.001126s | 0.001111s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001162s | 0.001169s | 0.001124s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001158s | 0.001157s | 0.001137s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001159s | 0.001159s | 0.001142s | byte equality observed |
| test_namespaces.test | 10 | 0.001130s | 0.001136s | 0.001113s | byte equality observed |
| test_nil_generator.test | 10 | 0.001122s | 0.001121s | 0.001133s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001132s | 0.001103s | 0.001100s | byte equality observed |
| test_random_generator.test | 10 | 0.001971s | 0.001944s | 0.001958s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001143s | 0.001134s | 0.001105s | byte equality observed |
| test_serialization.test | 10 | 0.001243s | 0.001212s | 0.001238s | byte equality observed |
| test_std_unordered.test | 10 | 0.001219s | 0.001202s | 0.001190s | byte equality observed |
| test_string_generator.test | 10 | 0.001208s | 0.001240s | 0.001263s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001139s | 0.001081s | 0.001138s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001128s | 0.001145s | 0.001127s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001123s | 0.001117s | 0.001088s | byte equality observed |
| test_tagging.test | 10 | 0.001136s | 0.001102s | 0.001130s | byte equality observed |
| test_time_generator.test | 10 | 0.001147s | 0.001077s | 0.001157s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001574s | 0.001672s | 0.001694s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001393s | 0.001419s | 0.001427s | byte equality observed |
| test_time_generator_v1_3.test | 6 | 0.003577s | 0.003619s | 0.003597s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001583s | 0.001681s | 0.001697s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001397s | 0.001427s | 0.001431s | byte equality observed |
| test_time_generator_v6_3.test | 6 | 0.003585s | 0.003780s | 0.003654s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001407s | 0.001445s | 0.001433s | byte equality observed |
| test_time_generator_v7_2.test | 9 | 0.001210s | 0.001213s | 0.001207s | byte equality observed |
| test_time_generator_v7_3.test | 10 | 0.001787s | 0.001808s | 0.001783s | byte equality observed |
| test_to_chars.test | 10 | 0.001200s | 0.001224s | 0.001183s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001151s | 0.001183s | 0.001122s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001134s | 0.001177s | 0.001161s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001122s | 0.001179s | 0.001136s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001130s | 0.001107s | 0.001120s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001182s | 0.001184s | 0.001202s | byte equality observed |
| test_uuid.test | 10 | 0.001119s | 0.001134s | 0.001134s | byte equality observed |
| test_uuid_2.test | 10 | 0.001120s | 0.001109s | 0.001110s | byte equality observed |
| test_uuid_3.test | 10 | 0.001116s | 0.001102s | 0.001128s | byte equality observed |
| test_uuid_class.test | 10 | 0.001127s | 0.001147s | 0.001146s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001120s | 0.001130s | 0.001103s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001127s | 0.001142s | 0.001101s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001141s | 0.001097s | 0.001112s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001124s | 0.001122s | 0.001123s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001133s | 0.001117s | 0.001139s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001397s | 0.001370s | 0.001424s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001195s | 0.001210s | 0.001223s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001112s | 0.001149s | 0.001113s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001143s | 0.001131s | 0.001142s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001114s | 0.001131s | 0.001148s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50567680370).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
