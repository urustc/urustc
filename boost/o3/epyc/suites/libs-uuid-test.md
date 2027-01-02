# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.347152 | 0.751279 | 0.903697 | 0.000814 | 0.000671 | 0.001508 |
| test_uuid.test | RUN | 0.212668 | 0.622768 | 0.662302 | 0.001697 | 0.001635 | 0.001495 |
| test_uuid_no_simd.test | RUN | 0.200790 | 0.565605 | 0.601805 | 0.001468 | 0.001284 | 0.001445 |
| test_uuid_2.test | RUN | 0.146849 | 0.431832 | 0.454980 | 0.001669 | 0.001457 | 0.001199 |
| test_uuid_3.test | RUN | 0.125153 | 0.323603 | 0.343153 | 0.001295 | 0.001702 | 0.001346 |
| test_alignment.test | RUN | 0.117681 | 0.273878 | 0.313771 | 0.001530 | 0.001496 | 0.001521 |
| test_alignment_2.test | RUN | 0.111267 | 0.267201 | 0.327949 | 0.001633 | 0.001228 | 0.001447 |
| test_attribute_packed.test | RUN | 0.114640 | 0.265501 | 0.325253 | 0.001469 | 0.001728 | 0.001060 |
| test_pragma_pack.test | RUN | 0.114887 | 0.259902 | 0.308803 | 0.001471 | 0.001402 | 0.001154 |
| test_data.test | RUN | 0.138727 | 0.465965 | 0.456052 | 0.001460 | 0.001541 | 0.001471 |
| test_comparison.test | RUN | 0.185247 | 0.561464 | 0.629455 | 0.001766 | 0.001678 | 0.001671 |
| test_comparison_no_simd.test | RUN | 0.184275 | 0.625275 | 0.543862 | 0.001536 | 0.001408 | 0.001215 |
| test_io.test | RUN | 0.257034 | 1.069750 | 0.940677 | 0.001802 | 0.001696 | 0.001658 |
| test_io_no_simd.test | RUN | 0.253587 | 1.050182 | 0.922084 | 0.001562 | 0.001644 | 0.001462 |
| test_io_2.test | RUN | 0.190223 | 1.077362 | 0.674027 | 0.001899 | 0.002841 | 0.001392 |
| test_io_2_no_simd.test | RUN | 0.174792 | 1.014740 | 0.617346 | 0.001694 | 0.003988 | 0.001550 |
| test_to_chars.test | RUN | 0.179582 | 0.709432 | 0.632292 | 0.001722 | 0.001646 | 0.001721 |
| test_to_chars_no_simd.test | RUN | 0.171916 | 0.739919 | 0.612050 | 0.001476 | 0.001568 | 0.001546 |
| test_to_chars_2.test | RUN | 0.220798 | 1.270054 | 0.745028 | 0.001561 | 0.001562 | 0.001367 |
| test_to_chars_2_no_simd.test | RUN | 0.221415 | 1.315402 | 0.686623 | 0.001445 | 0.001338 | 0.001475 |
| test_to_chars_3.test | RUN | 0.147026 | 0.454009 | 0.456677 | 0.001477 | 0.001299 | 0.001402 |
| test_from_chars.test | RUN | 0.159024 | 0.645112 | 0.511280 | 0.001412 | 0.001451 | 0.001610 |
| test_from_chars_no_simd.test | RUN | 0.135357 | 0.517349 | 0.440292 | 0.001574 | 0.001345 | 0.001155 |
| test_from_chars_2.test | RUN | 0.156285 | 0.584318 | 0.503929 | 0.001440 | 0.001447 | 0.001323 |
| test_from_chars_2_no_simd.test | RUN | 0.132526 | 0.444844 | 0.422171 | 0.001422 | 0.001293 | 0.001409 |
| test_uuid_from_string.test | RUN | 0.180380 | 0.660653 | 0.592811 | 0.001600 | 0.001404 | 0.001338 |
| test_uuid_from_string_2.test | RUN | 0.162923 | 0.606628 | 0.520330 | 0.001431 | 0.001549 | 0.001622 |
| test_uuid_from_string_3.test | RUN | 0.166221 | 0.591264 | 0.536237 | 0.001760 | 0.001565 | 0.001584 |
| test_uuid_clock.test | RUN | 0.102226 | 0.255887 | 0.317122 | 0.001375 | 0.001568 | 0.001490 |
| test_nil_generator.test | RUN | 0.121730 | 0.289121 | 0.364158 | 0.001590 | 0.001583 | 0.001490 |
| test_string_generator.test | RUN | 0.151899 | 0.476322 | 0.489058 | 0.001766 | 0.001719 | 0.001625 |
| test_string_generator_2.test | RUN | 0.170131 | 0.674482 | 0.567987 | 0.001409 | 0.001441 | 0.001556 |
| test_random_generator.test | RUN | 0.274113 | 1.352284 | 0.867342 | 0.057538 | 0.059016 | 0.059280 |
| test_random_generator_2.test | RUN | 0.188027 | 0.546045 | 0.549513 | 0.001330 | 0.001700 | 0.001604 |
| test_name_generator.test | RUN | 0.173131 | 1.716362 | 0.641449 | 0.001259 | 0.001593 | 0.001287 |
| test_namespaces.test | RUN | 0.136293 | 0.412975 | 0.426124 | 0.001302 | 0.001555 | 0.001444 |
| test_name_generator_md5.test | RUN | 0.172793 | 0.795978 | 0.611747 | 0.001536 | 0.001665 | 0.001557 |
| test_name_generator_sha1.test | RUN | 0.166452 | 2.386568 | 0.604007 | 0.001493 | 0.001482 | 0.001345 |
| test_time_generator.test | RUN | 0.175905 | 0.509858 | 0.553765 | 0.001317 | 0.001724 | 0.001393 |
| test_time_generator_v1.test | RUN | 0.199248 | 0.574398 | 0.629624 | 0.001870 | 0.002053 | 0.002022 |
| test_time_generator_v1_2.test | RUN | 0.198273 | 0.523367 | 0.620945 | 0.002039 | 0.002038 | 0.001883 |
| test_time_generator_v1_3.test | RUN | 0.214093 | 0.562465 | 0.677763 | 0.004123 | 0.003712 | 0.003868 |
| test_time_generator_v6.test | RUN | 0.202038 | 0.561798 | 0.622348 | 0.001894 | 0.002120 | 0.001737 |
| test_time_generator_v6_2.test | RUN | 0.195402 | 0.516640 | 0.615804 | 0.001520 | 0.001776 | 0.001734 |
| test_time_generator_v6_3.test | RUN | 0.227226 | 0.559467 | 0.651683 | 0.004016 | 0.003937 | 0.003884 |
| test_time_generator_v7.test | RUN | 0.203189 | 0.565920 | 0.614808 | 0.002104 | 0.001876 | 0.001699 |
| test_time_generator_v7_2.test | RUN | 0.190192 | 0.488486 | 0.545984 | 0.001513 | 0.001704 | 0.001542 |
| test_time_generator_v7_3.test | RUN | 0.188884 | 0.609795 | 0.572504 | 0.030016 | 0.030253 | 0.030219 |
| test_serialization.test | RUN | 0.327022 | 0.961564 | 1.042389 | 0.001886 | 0.002158 | 0.001675 |
| test_tagging.test | RUN | 0.186313 | 0.590290 | 0.577042 | 0.001653 | 0.001220 | 0.001546 |
| test_uuid_class.test | RUN | 0.193829 | 0.515066 | 0.583762 | 0.001582 | 0.001516 | 0.001590 |
| test_uuid_in_map.test | RUN | 0.212210 | 0.614255 | 0.653583 | 0.001381 | 0.001666 | 0.001706 |
| test_hash.test | RUN | 0.221128 | 0.531010 | 0.608437 | 0.001677 | 0.001519 | 0.001600 |
| test_hash_value.test | RUN | 0.153286 | 0.371350 | 0.457208 | 0.004248 | 0.003910 | 0.003905 |
| test_std_unordered.test | RUN | 0.208007 | 0.597832 | 0.616394 | 0.001769 | 0.001682 | 0.001716 |
| test_boost_unordered.test | RUN | 0.299433 | 0.826708 | 0.831337 | 0.001539 | 0.001408 | 0.001638 |
| test_detail_md5.test | RUN | 0.143713 | 0.439334 | 0.444752 | 0.001472 | 0.001469 | 0.001601 |
| test_detail_sha1.test | RUN | 0.129878 | 0.505990 | 0.430035 | 0.008037 | 0.007283 | 0.006274 |
| test_detail_endian.test | RUN | 0.101855 | 0.287180 | 0.307006 | 0.001440 | 0.001406 | 0.001652 |
| test_detail_chacha20.test | RUN | 0.108779 | 0.351925 | 0.316331 | 0.001786 | 0.001399 | 0.001658 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.094196 | 0.200419 | 0.243322 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.096184 | 0.195870 | 0.251743 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.166332 | 0.399768 | 0.433311 | 0.001674 | 0.001567 | 0.001705 |
| test_bench_random.test | RUN | 0.179446 | 0.504960 | 0.602065 | 0.310589 | 0.311246 | 0.312365 |
| test_entropy_error.test | RUN | 0.091449 | 0.223583 | 0.278693 | 0.001771 | 0.001572 | 0.001466 |
| test_detail_random_provider.test | RUN | 0.168540 | 0.366559 | 0.518708 | 0.002883 | 0.003106 | 0.003061 |
| test_constants.test | RUN | 0.132007 | 0.383089 | 0.413336 | 0.001054 | 0.001690 | 0.001257 |
| test_uuid_cx.test | COMPILE | 0.076282 | 0.186179 | 0.158416 | — | — | — |
| test_uuid_cx2.test | RUN | 0.141012 | 0.431768 | 0.437143 | 0.001324 | 0.001321 | 0.001587 |
| test_uuid_cx3.test | RUN | 0.112862 | 0.332347 | 0.399208 | 0.001558 | 0.001494 | 0.001283 |
| test_uuid_cx3_no_simd.test | RUN | 0.115220 | 0.318123 | 0.354098 | 0.001318 | 0.001379 | 0.001253 |
| test_hash_value_cx.test | RUN | 0.123156 | 0.304423 | 0.344456 | 0.001627 | 0.001586 | 0.001408 |
| test_string_generator_cx.test | RUN | 0.134701 | 0.369829 | 0.423646 | 0.001599 | 0.001371 | 0.001239 |
| test_string_generator_cx2.test | RUN | 0.178306 | 0.466764 | 0.487725 | 0.001443 | 0.001512 | 0.001389 |
| test_constants_cx.test | RUN | 0.113536 | 0.248897 | 0.337864 | 0.001442 | 0.001542 | 0.001267 |
| test_from_chars_cx.test | RUN | 0.151998 | 0.489162 | 0.460026 | 0.001838 | 0.001649 | 0.001373 |
| test_from_chars_cx2.test | RUN | 0.162328 | 0.608328 | 0.518034 | 0.001696 | 0.001373 | 0.001476 |
| test_to_chars_cx.test | RUN | 0.165596 | 0.566561 | 0.565067 | 0.001582 | 0.001513 | 0.001680 |
| test_uuid_from_string_cx.test | RUN | 0.164849 | 0.560777 | 0.536708 | 0.001425 | 0.001063 | 0.001051 |
| quick.test | RUN | 0.170190 | 0.462388 | 0.535839 | 0.001212 | 0.001143 | 0.001162 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 1.014×, 1.001× | 0.993× |
| clang | 1.037× | 1.021×, 1.052× | 1.015× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000903s | 0.000886s | 0.000943s | byte equality observed |
| test_alignment.test | 10 | 0.000896s | 0.000875s | 0.000924s | byte equality observed |
| test_alignment_2.test | 10 | 0.000901s | 0.000857s | 0.000909s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000872s | 0.000833s | 0.000899s | byte equality observed |
| test_bench_random.test | 1 | 0.323364s | 0.323530s | 0.329363s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001443s | 0.001389s | 0.001622s | byte equality observed |
| test_comparison.test | 10 | 0.000872s | 0.000826s | 0.001013s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000868s | 0.000830s | 0.001023s | byte equality observed |
| test_constants.test | 10 | 0.000864s | 0.000814s | 0.000921s | byte equality observed |
| test_constants_cx.test | 10 | 0.000841s | 0.000792s | 0.000849s | byte equality observed |
| test_data.test | 10 | 0.000888s | 0.000812s | 0.000870s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000882s | 0.000804s | 0.000868s | byte equality observed |
| test_detail_endian.test | 10 | 0.000845s | 0.000819s | 0.000886s | byte equality observed |
| test_detail_md5.test | 10 | 0.000880s | 0.000832s | 0.000945s | byte equality observed |
| test_detail_random_provider.test | 8 | 0.002499s | 0.002422s | 0.002629s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005286s | 0.005638s | 0.005455s | byte equality observed |
| test_entropy_error.test | 10 | 0.000911s | 0.000886s | 0.001071s | byte equality observed |
| test_from_chars.test | 10 | 0.000853s | 0.000828s | 0.001040s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000881s | 0.000825s | 0.001018s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000859s | 0.000834s | 0.001023s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000862s | 0.000821s | 0.001010s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000863s | 0.000833s | 0.001014s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000873s | 0.000820s | 0.001020s | byte equality observed |
| test_hash.test | 10 | 0.001410s | 0.001386s | 0.001550s | byte equality observed |
| test_hash_value.test | 7 | 0.002889s | 0.002918s | 0.003370s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000855s | 0.000884s | 0.001025s | byte equality observed |
| test_include1.test | 10 | 0.000410s | 0.000412s | 0.000982s | byte equality observed |
| test_io.test | 10 | 0.000950s | 0.001000s | 0.001081s | byte equality observed |
| test_io_2.test | 10 | 0.001013s | 0.000987s | 0.001130s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000991s | 0.001010s | 0.001118s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000963s | 0.000984s | 0.001069s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000948s | 0.000910s | 0.001032s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000938s | 0.000941s | 0.001041s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000970s | 0.000934s | 0.001044s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000950s | 0.000963s | 0.001054s | byte equality observed |
| test_namespaces.test | 10 | 0.000929s | 0.000900s | 0.001009s | byte equality observed |
| test_nil_generator.test | 10 | 0.000912s | 0.000875s | 0.001006s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000940s | 0.000859s | 0.000996s | byte equality observed |
| test_random_generator.test | 1 | 0.061600s | 0.061634s | 0.074840s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000877s | 0.000835s | 0.000994s | byte equality observed |
| test_serialization.test | 10 | 0.000958s | 0.000974s | 0.001084s | byte equality observed |
| test_std_unordered.test | 10 | 0.001444s | 0.001507s | 0.001699s | byte equality observed |
| test_string_generator.test | 10 | 0.000947s | 0.000937s | 0.001086s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000910s | 0.000939s | 0.001007s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000906s | 0.000904s | 0.000979s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000934s | 0.000920s | 0.000978s | byte equality observed |
| test_tagging.test | 10 | 0.000996s | 0.000915s | 0.001993s | byte equality observed |
| test_time_generator.test | 10 | 0.000923s | 0.000924s | 0.001592s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001202s | 0.001304s | 0.001563s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001109s | 0.001125s | 0.001277s | byte equality observed |
| test_time_generator_v1_3.test | 7 | 0.003300s | 0.003116s | 0.003321s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001283s | 0.001344s | 0.001566s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001108s | 0.001169s | 0.001351s | byte equality observed |
| test_time_generator_v6_3.test | 7 | 0.003342s | 0.003264s | 0.003445s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001156s | 0.001156s | 0.001577s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001138s | 0.001204s | 0.001519s | byte equality observed |
| test_time_generator_v7_3.test | 1 | 0.030724s | 0.031174s | 0.032374s | byte equality observed |
| test_to_chars.test | 10 | 0.000910s | 0.000928s | 0.001041s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000915s | 0.000916s | 0.001030s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000979s | 0.000951s | 0.001043s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000967s | 0.000966s | 0.001021s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000929s | 0.000944s | 0.001033s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000952s | 0.000992s | 0.001074s | byte equality observed |
| test_uuid.test | 10 | 0.000885s | 0.000878s | 0.001035s | byte equality observed |
| test_uuid_2.test | 10 | 0.000894s | 0.000945s | 0.001023s | byte equality observed |
| test_uuid_3.test | 10 | 0.000878s | 0.000908s | 0.001044s | byte equality observed |
| test_uuid_class.test | 10 | 0.000914s | 0.000937s | 0.001056s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000897s | 0.000922s | 0.001030s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000905s | 0.000926s | 0.001034s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000912s | 0.000909s | 0.001034s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000886s | 0.000880s | 0.001024s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000939s | 0.000907s | 0.001040s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001101s | 0.001031s | 0.001255s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001010s | 0.000951s | 0.001128s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000948s | 0.000901s | 0.001039s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000980s | 0.000942s | 0.001045s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000945s | 0.000914s | 0.001020s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53267618561).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
