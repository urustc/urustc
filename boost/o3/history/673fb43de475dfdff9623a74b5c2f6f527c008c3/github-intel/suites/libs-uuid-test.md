# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.525423 | 1.207758 | 1.749023 | 0.000740 | 0.000745 | 0.001574 |
| test_uuid.test | RUN | 0.334395 | 1.021642 | 1.226609 | 0.001645 | 0.001668 | 0.001646 |
| test_uuid_no_simd.test | RUN | 0.325593 | 0.962255 | 1.097097 | 0.001661 | 0.001398 | 0.001403 |
| test_uuid_2.test | RUN | 0.224433 | 0.717670 | 0.816709 | 0.001546 | 0.001534 | 0.001589 |
| test_uuid_3.test | RUN | 0.188905 | 0.518038 | 0.669661 | 0.001706 | 0.001693 | 0.001359 |
| test_alignment.test | RUN | 0.173409 | 0.455725 | 0.573767 | 0.001586 | 0.001454 | 0.001602 |
| test_alignment_2.test | RUN | 0.177487 | 0.441687 | 0.592486 | 0.001462 | 0.001456 | 0.001657 |
| test_attribute_packed.test | RUN | 0.175266 | 0.458235 | 0.591293 | 0.001624 | 0.001699 | 0.001574 |
| test_pragma_pack.test | RUN | 0.174108 | 0.456011 | 0.579776 | 0.001730 | 0.001624 | 0.001452 |
| test_data.test | RUN | 0.214162 | 0.839549 | 0.836563 | 0.001700 | 0.001664 | 0.001632 |
| test_comparison.test | RUN | 0.289694 | 0.964138 | 1.153702 | 0.001687 | 0.001702 | 0.001576 |
| test_comparison_no_simd.test | RUN | 0.299578 | 1.109000 | 1.038833 | 0.001528 | 0.001454 | 0.001617 |
| test_io.test | RUN | 0.395773 | 1.814267 | 1.691648 | 0.001740 | 0.001786 | 0.001692 |
| test_io_no_simd.test | RUN | 0.403662 | 1.805097 | 1.601356 | 0.001571 | 0.001783 | 0.001776 |
| test_io_2.test | RUN | 0.306357 | 1.888064 | 1.194700 | 0.001300 | 0.001782 | 0.001538 |
| test_io_2_no_simd.test | RUN | 0.279241 | 1.777563 | 1.085959 | 0.001722 | 0.001978 | 0.001711 |
| test_to_chars.test | RUN | 0.272307 | 1.189433 | 1.117035 | 0.001774 | 0.001772 | 0.001746 |
| test_to_chars_no_simd.test | RUN | 0.272222 | 1.200916 | 1.086457 | 0.001840 | 0.001711 | 0.001696 |
| test_to_chars_2.test | RUN | 0.341471 | 2.148694 | 1.337351 | 0.001687 | 0.001707 | 0.001593 |
| test_to_chars_2_no_simd.test | RUN | 0.356824 | 2.333006 | 1.185814 | 0.001458 | 0.001512 | 0.001676 |
| test_to_chars_3.test | RUN | 0.220787 | 0.766094 | 0.805719 | 0.001719 | 0.001687 | 0.001522 |
| test_from_chars.test | RUN | 0.247416 | 1.115584 | 0.919845 | 0.001655 | 0.001548 | 0.001588 |
| test_from_chars_no_simd.test | RUN | 0.208953 | 0.896813 | 0.753670 | 0.001484 | 0.001450 | 0.001732 |
| test_from_chars_2.test | RUN | 0.242234 | 1.053878 | 0.896376 | 0.001627 | 0.001675 | 0.001511 |
| test_from_chars_2_no_simd.test | RUN | 0.196259 | 0.797269 | 0.721121 | 0.001530 | 0.001651 | 0.001353 |
| test_uuid_from_string.test | RUN | 0.280034 | 1.151699 | 1.080889 | 0.001710 | 0.001728 | 0.001449 |
| test_uuid_from_string_2.test | RUN | 0.256102 | 1.053315 | 0.911254 | 0.001878 | 0.002118 | 0.002151 |
| test_uuid_from_string_3.test | RUN | 0.257558 | 1.045660 | 0.957492 | 0.001511 | 0.001718 | 0.001764 |
| test_uuid_clock.test | RUN | 0.157521 | 0.428933 | 0.566249 | 0.001411 | 0.001658 | 0.001540 |
| test_nil_generator.test | RUN | 0.193064 | 0.516132 | 0.672461 | 0.001714 | 0.001693 | 0.001619 |
| test_string_generator.test | RUN | 0.240279 | 0.833333 | 0.918834 | 0.001608 | 0.001822 | 0.001704 |
| test_string_generator_2.test | RUN | 0.263064 | 1.171909 | 1.015240 | 0.001555 | 0.001656 | 0.001603 |
| test_random_generator.test | RUN | 0.408565 | 2.301687 | 1.546529 | 0.004184 | 0.004265 | 0.004189 |
| test_random_generator_2.test | RUN | 0.289188 | 0.871477 | 1.064051 | 0.001505 | 0.001779 | 0.001418 |
| test_name_generator.test | RUN | 0.271717 | 3.063012 | 1.130069 | 0.001486 | 0.001622 | 0.001421 |
| test_namespaces.test | RUN | 0.210799 | 0.625055 | 0.753161 | 0.001380 | 0.001663 | 0.001690 |
| test_name_generator_md5.test | RUN | 0.281146 | 1.383885 | 1.082704 | 0.001666 | 0.001764 | 0.001625 |
| test_name_generator_sha1.test | RUN | 0.266197 | 4.491804 | 1.050173 | 0.001578 | 0.001759 | 0.001588 |
| test_time_generator.test | RUN | 0.282097 | 0.879998 | 1.037552 | 0.001634 | 0.001743 | 0.001595 |
| test_time_generator_v1.test | RUN | 0.313307 | 0.958074 | 1.154079 | 0.002121 | 0.002236 | 0.002272 |
| test_time_generator_v1_2.test | RUN | 0.306077 | 0.908618 | 1.078764 | 0.001950 | 0.002060 | 0.001978 |
| test_time_generator_v1_3.test | RUN | 0.335985 | 0.942499 | 1.194349 | 0.005889 | 0.005077 | 0.006705 |
| test_time_generator_v6.test | RUN | 0.315431 | 0.976613 | 1.156222 | 0.002010 | 0.002374 | 0.002250 |
| test_time_generator_v6_2.test | RUN | 0.309104 | 0.911291 | 1.102557 | 0.001826 | 0.002028 | 0.001998 |
| test_time_generator_v6_3.test | RUN | 0.336558 | 0.956862 | 1.185095 | 0.005435 | 0.004562 | 0.006000 |
| test_time_generator_v7.test | RUN | 0.303173 | 0.966737 | 1.110131 | 0.001437 | 0.002028 | 0.001713 |
| test_time_generator_v7_2.test | RUN | 0.283003 | 0.853098 | 1.020093 | 0.001701 | 0.001754 | 0.001608 |
| test_time_generator_v7_3.test | RUN | 0.284658 | 1.105324 | 1.023803 | 0.003070 | 0.002998 | 0.002994 |
| test_serialization.test | RUN | 0.506262 | 1.620277 | 1.837164 | 0.001964 | 0.001521 | 0.001791 |
| test_tagging.test | RUN | 0.293331 | 1.046715 | 1.040771 | 0.001481 | 0.001491 | 0.001481 |
| test_uuid_class.test | RUN | 0.302522 | 0.928207 | 1.099645 | 0.001692 | 0.001665 | 0.001800 |
| test_uuid_in_map.test | RUN | 0.334849 | 1.061625 | 1.217781 | 0.001687 | 0.001638 | 0.001658 |
| test_hash.test | RUN | 0.315121 | 0.964157 | 1.132821 | 0.001664 | 0.001666 | 0.001628 |
| test_hash_value.test | RUN | 0.233702 | 0.655209 | 0.821909 | 0.005662 | 0.005737 | 0.005325 |
| test_std_unordered.test | RUN | 0.308873 | 1.072873 | 1.121515 | 0.001730 | 0.001759 | 0.001736 |
| test_boost_unordered.test | RUN | 0.430691 | 1.395936 | 1.450761 | 0.001487 | 0.001657 | 0.001617 |
| test_detail_md5.test | RUN | 0.206290 | 0.664823 | 0.817279 | 0.001749 | 0.001670 | 0.001515 |
| test_detail_sha1.test | RUN | 0.193282 | 0.870687 | 0.727590 | 0.011443 | 0.010597 | 0.010010 |
| test_detail_endian.test | RUN | 0.151520 | 0.488118 | 0.540951 | 0.001452 | 0.001676 | 0.001624 |
| test_detail_chacha20.test | RUN | 0.164151 | 0.598996 | 0.574103 | 0.001725 | 0.001648 | 0.001609 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.144082 | 0.342872 | 0.470875 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.143601 | 0.343103 | 0.440297 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.251091 | 0.649036 | 0.813053 | 0.001644 | 0.001686 | 0.001678 |
| test_bench_random.test | RUN | 0.276938 | 0.887074 | 1.064258 | 0.014710 | 0.014714 | 0.014681 |
| test_entropy_error.test | RUN | 0.138874 | 0.402306 | 0.493701 | 0.001395 | 0.001661 | 0.001541 |
| test_detail_random_provider.test | RUN | 0.273565 | 0.682514 | 0.951378 | 0.001401 | 0.001626 | 0.001576 |
| test_constants.test | RUN | 0.215211 | 0.628819 | 0.735247 | 0.001391 | 0.001714 | 0.001368 |
| test_uuid_cx.test | COMPILE | 0.125171 | 0.301009 | 0.379340 | — | — | — |
| test_uuid_cx2.test | RUN | 0.227319 | 0.714347 | 0.819558 | 0.001707 | 0.001533 | 0.001684 |
| test_uuid_cx3.test | RUN | 0.202449 | 0.558110 | 0.742628 | 0.001139 | 0.001690 | 0.001385 |
| test_uuid_cx3_no_simd.test | RUN | 0.187581 | 0.525469 | 0.640639 | 0.001479 | 0.001541 | 0.001618 |
| test_hash_value_cx.test | RUN | 0.185195 | 0.509513 | 0.653346 | 0.001504 | 0.001641 | 0.001486 |
| test_string_generator_cx.test | RUN | 0.205966 | 0.625237 | 0.750990 | 0.001716 | 0.001602 | 0.001689 |
| test_string_generator_cx2.test | RUN | 0.277451 | 0.771275 | 0.852044 | 0.001484 | 0.001706 | 0.001642 |
| test_constants_cx.test | RUN | 0.178602 | 0.429990 | 0.607981 | 0.001546 | 0.001468 | 0.001543 |
| test_from_chars_cx.test | RUN | 0.236893 | 0.848922 | 0.822418 | 0.001571 | 0.001674 | 0.001515 |
| test_from_chars_cx2.test | RUN | 0.241165 | 1.046593 | 0.914219 | 0.001510 | 0.001655 | 0.001607 |
| test_to_chars_cx.test | RUN | 0.243598 | 0.961238 | 0.952758 | 0.001700 | 0.001714 | 0.001596 |
| test_uuid_from_string_cx.test | RUN | 0.250125 | 0.954718 | 0.880041 | 0.001101 | 0.001161 | 0.001169 |
| quick.test | RUN | 0.256393 | 0.702107 | 0.913126 | 0.001129 | 0.001163 | 0.001174 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.992× | 1.001×, 0.983× | 1.010× |
| clang | 0.997× | 1.002×, 0.993× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001135s | 0.001122s | 0.001131s | byte equality observed |
| test_alignment.test | 10 | 0.001131s | 0.001147s | 0.001111s | byte equality observed |
| test_alignment_2.test | 10 | 0.001116s | 0.001126s | 0.001091s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001104s | 0.001103s | 0.001129s | byte equality observed |
| test_bench_random.test | 2 | 0.014313s | 0.014292s | 0.014289s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001167s | 0.001149s | 0.001153s | byte equality observed |
| test_comparison.test | 10 | 0.001167s | 0.001163s | 0.001151s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001186s | 0.001170s | 0.001184s | byte equality observed |
| test_constants.test | 10 | 0.001134s | 0.001148s | 0.001141s | byte equality observed |
| test_constants_cx.test | 10 | 0.001134s | 0.001148s | 0.001131s | byte equality observed |
| test_data.test | 10 | 0.001159s | 0.001171s | 0.001142s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001126s | 0.001148s | 0.001153s | byte equality observed |
| test_detail_endian.test | 10 | 0.001141s | 0.001151s | 0.001137s | byte equality observed |
| test_detail_md5.test | 10 | 0.001199s | 0.001186s | 0.001163s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001182s | 0.001177s | 0.001205s | byte equality observed |
| test_detail_sha1.test | 3 | 0.010436s | 0.009806s | 0.009188s | byte equality observed |
| test_entropy_error.test | 10 | 0.001161s | 0.001139s | 0.001168s | byte equality observed |
| test_from_chars.test | 10 | 0.001149s | 0.001171s | 0.001169s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001155s | 0.001139s | 0.001170s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001148s | 0.001152s | 0.001165s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001135s | 0.001148s | 0.001125s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001171s | 0.001155s | 0.001170s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001154s | 0.001158s | 0.001177s | byte equality observed |
| test_hash.test | 10 | 0.001172s | 0.001166s | 0.001163s | byte equality observed |
| test_hash_value.test | 5 | 0.004937s | 0.004738s | 0.004713s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001144s | 0.001155s | 0.001156s | byte equality observed |
| test_include1.test | 10 | 0.000493s | 0.000504s | 0.001113s | byte equality observed |
| test_io.test | 10 | 0.001239s | 0.001235s | 0.001235s | byte equality observed |
| test_io_2.test | 10 | 0.001295s | 0.001323s | 0.001346s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001333s | 0.001328s | 0.001278s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001237s | 0.001281s | 0.001243s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001159s | 0.001138s | 0.001161s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001193s | 0.001175s | 0.001179s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001186s | 0.001185s | 0.001178s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001186s | 0.001229s | 0.001189s | byte equality observed |
| test_namespaces.test | 10 | 0.001150s | 0.001148s | 0.001136s | byte equality observed |
| test_nil_generator.test | 10 | 0.001111s | 0.001117s | 0.001133s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001125s | 0.001103s | 0.001141s | byte equality observed |
| test_random_generator.test | 5 | 0.003747s | 0.003717s | 0.003695s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001152s | 0.001146s | 0.001130s | byte equality observed |
| test_serialization.test | 10 | 0.001260s | 0.001264s | 0.001242s | byte equality observed |
| test_std_unordered.test | 10 | 0.001235s | 0.001260s | 0.001237s | byte equality observed |
| test_string_generator.test | 10 | 0.001294s | 0.001282s | 0.001293s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001188s | 0.001204s | 0.001166s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001159s | 0.001157s | 0.001153s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001166s | 0.001169s | 0.001148s | byte equality observed |
| test_tagging.test | 10 | 0.001167s | 0.001163s | 0.001172s | byte equality observed |
| test_time_generator.test | 10 | 0.001181s | 0.001167s | 0.001169s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001703s | 0.001751s | 0.001797s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001496s | 0.001498s | 0.001537s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004349s | 0.004153s | 0.004565s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001717s | 0.001779s | 0.001777s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001502s | 0.001492s | 0.001480s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004268s | 0.004452s | 0.004354s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001483s | 0.001477s | 0.001510s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001243s | 0.001226s | 0.001201s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002465s | 0.002475s | 0.002450s | byte equality observed |
| test_to_chars.test | 10 | 0.001205s | 0.001214s | 0.001248s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001165s | 0.001170s | 0.001184s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001170s | 0.001183s | 0.001181s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001190s | 0.001149s | 0.001160s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001161s | 0.001156s | 0.001155s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001240s | 0.001242s | 0.001246s | byte equality observed |
| test_uuid.test | 10 | 0.001154s | 0.001153s | 0.001140s | byte equality observed |
| test_uuid_2.test | 10 | 0.001151s | 0.001136s | 0.001160s | byte equality observed |
| test_uuid_3.test | 10 | 0.001154s | 0.001153s | 0.001121s | byte equality observed |
| test_uuid_class.test | 10 | 0.001177s | 0.001173s | 0.001168s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001146s | 0.001141s | 0.001152s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001149s | 0.001179s | 0.001154s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001158s | 0.001137s | 0.001137s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001151s | 0.001145s | 0.001147s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001182s | 0.001184s | 0.001171s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001512s | 0.001500s | 0.001519s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001257s | 0.001281s | 0.001274s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001177s | 0.001158s | 0.001137s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001161s | 0.001180s | 0.001168s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001160s | 0.001149s | 0.001167s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51842999843).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
