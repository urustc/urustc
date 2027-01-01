# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.332470 | 0.729769 | 1.010866 | 0.000496 | 0.000736 | 0.001564 |
| test_uuid.test | RUN | 0.204089 | 0.576453 | 0.686717 | 0.001538 | 0.001454 | 0.001583 |
| test_uuid_no_simd.test | RUN | 0.205767 | 0.556032 | 0.630952 | 0.001440 | 0.001455 | 0.001385 |
| test_uuid_2.test | RUN | 0.142324 | 0.435238 | 0.456373 | 0.001492 | 0.001512 | 0.001510 |
| test_uuid_3.test | RUN | 0.120565 | 0.298147 | 0.370001 | 0.001449 | 0.001394 | 0.001291 |
| test_alignment.test | RUN | 0.115830 | 0.253226 | 0.325380 | 0.001644 | 0.001261 | 0.001568 |
| test_alignment_2.test | RUN | 0.111280 | 0.243689 | 0.330606 | 0.001360 | 0.001539 | 0.001550 |
| test_attribute_packed.test | RUN | 0.117753 | 0.265153 | 0.324141 | 0.001509 | 0.001486 | 0.001302 |
| test_pragma_pack.test | RUN | 0.118688 | 0.266564 | 0.329483 | 0.001516 | 0.001315 | 0.001178 |
| test_data.test | RUN | 0.130760 | 0.476469 | 0.468836 | 0.001511 | 0.001588 | 0.001551 |
| test_comparison.test | RUN | 0.191737 | 0.555807 | 0.635114 | 0.001622 | 0.001410 | 0.001562 |
| test_comparison_no_simd.test | RUN | 0.188887 | 0.623647 | 0.598235 | 0.001326 | 0.001488 | 0.001345 |
| test_io.test | RUN | 0.254249 | 1.060061 | 0.971645 | 0.001767 | 0.001719 | 0.001796 |
| test_io_no_simd.test | RUN | 0.249408 | 1.043797 | 0.945813 | 0.001572 | 0.001584 | 0.001507 |
| test_io_2.test | RUN | 0.189145 | 1.076200 | 0.682558 | 0.001697 | 0.001349 | 0.001639 |
| test_io_2_no_simd.test | RUN | 0.175872 | 1.013528 | 0.659079 | 0.001541 | 0.001640 | 0.001533 |
| test_to_chars.test | RUN | 0.177878 | 0.692458 | 0.651338 | 0.001654 | 0.001545 | 0.001480 |
| test_to_chars_no_simd.test | RUN | 0.167751 | 0.722011 | 0.619566 | 0.001627 | 0.001714 | 0.001544 |
| test_to_chars_2.test | RUN | 0.211960 | 1.344428 | 0.780619 | 0.001627 | 0.001524 | 0.001427 |
| test_to_chars_2_no_simd.test | RUN | 0.214137 | 1.408285 | 0.716921 | 0.001476 | 0.001517 | 0.001683 |
| test_to_chars_3.test | RUN | 0.144477 | 0.477846 | 0.446820 | 0.001326 | 0.001568 | 0.001700 |
| test_from_chars.test | RUN | 0.156831 | 0.705586 | 0.529974 | 0.001412 | 0.001479 | 0.001467 |
| test_from_chars_no_simd.test | RUN | 0.132314 | 0.575043 | 0.449468 | 0.001432 | 0.001348 | 0.001310 |
| test_from_chars_2.test | RUN | 0.150253 | 0.595120 | 0.518086 | 0.001285 | 0.001268 | 0.001400 |
| test_from_chars_2_no_simd.test | RUN | 0.127415 | 0.450038 | 0.435962 | 0.001409 | 0.001601 | 0.001420 |
| test_uuid_from_string.test | RUN | 0.179335 | 0.656781 | 0.642441 | 0.001560 | 0.001399 | 0.001187 |
| test_uuid_from_string_2.test | RUN | 0.161240 | 0.603673 | 0.548309 | 0.001594 | 0.001872 | 0.001483 |
| test_uuid_from_string_3.test | RUN | 0.166319 | 0.619337 | 0.544418 | 0.001593 | 0.001704 | 0.001566 |
| test_uuid_clock.test | RUN | 0.104215 | 0.253868 | 0.334123 | 0.001219 | 0.001690 | 0.001383 |
| test_nil_generator.test | RUN | 0.119746 | 0.311906 | 0.383887 | 0.001682 | 0.001498 | 0.001580 |
| test_string_generator.test | RUN | 0.150425 | 0.498452 | 0.514265 | 0.001702 | 0.001813 | 0.001695 |
| test_string_generator_2.test | RUN | 0.168043 | 0.711919 | 0.579039 | 0.001437 | 0.001423 | 0.001570 |
| test_random_generator.test | RUN | 0.266217 | 1.332943 | 0.874273 | 0.059126 | 0.059488 | 0.059360 |
| test_random_generator_2.test | RUN | 0.185796 | 0.531831 | 0.594763 | 0.001362 | 0.001621 | 0.001471 |
| test_name_generator.test | RUN | 0.170716 | 1.694783 | 0.622434 | 0.001243 | 0.001705 | 0.001536 |
| test_namespaces.test | RUN | 0.135259 | 0.373788 | 0.430236 | 0.001378 | 0.001642 | 0.001305 |
| test_name_generator_md5.test | RUN | 0.171402 | 0.843073 | 0.647218 | 0.001563 | 0.001708 | 0.001687 |
| test_name_generator_sha1.test | RUN | 0.164598 | 2.453187 | 0.626616 | 0.001457 | 0.001639 | 0.001584 |
| test_time_generator.test | RUN | 0.175884 | 0.526937 | 0.598867 | 0.001362 | 0.001687 | 0.001694 |
| test_time_generator_v1.test | RUN | 0.197425 | 0.566413 | 0.656646 | 0.001675 | 0.002013 | 0.001936 |
| test_time_generator_v1_2.test | RUN | 0.198808 | 0.545864 | 0.624796 | 0.001894 | 0.001935 | 0.001974 |
| test_time_generator_v1_3.test | RUN | 0.214796 | 0.562032 | 0.694177 | 0.003493 | 0.003692 | 0.003729 |
| test_time_generator_v6.test | RUN | 0.200480 | 0.576155 | 0.652069 | 0.001696 | 0.002050 | 0.001985 |
| test_time_generator_v6_2.test | RUN | 0.197531 | 0.537392 | 0.642120 | 0.001550 | 0.001623 | 0.001758 |
| test_time_generator_v6_3.test | RUN | 0.213762 | 0.577126 | 0.687316 | 0.003927 | 0.003509 | 0.003996 |
| test_time_generator_v7.test | RUN | 0.190623 | 0.576698 | 0.627559 | 0.001635 | 0.001889 | 0.001374 |
| test_time_generator_v7_2.test | RUN | 0.178829 | 0.488818 | 0.587699 | 0.001424 | 0.001763 | 0.001450 |
| test_time_generator_v7_3.test | RUN | 0.178540 | 0.641668 | 0.618265 | 0.030012 | 0.030371 | 0.030181 |
| test_serialization.test | RUN | 0.327262 | 0.977060 | 1.086352 | 0.001863 | 0.001617 | 0.001673 |
| test_tagging.test | RUN | 0.184935 | 0.585380 | 0.572339 | 0.001290 | 0.001544 | 0.001669 |
| test_uuid_class.test | RUN | 0.189884 | 0.520954 | 0.599926 | 0.001584 | 0.001431 | 0.002793 |
| test_uuid_in_map.test | RUN | 0.213384 | 0.605898 | 0.714367 | 0.001479 | 0.001624 | 0.001628 |
| test_hash.test | RUN | 0.215060 | 0.531237 | 0.693915 | 0.001544 | 0.001610 | 0.001411 |
| test_hash_value.test | RUN | 0.150912 | 0.376883 | 0.476390 | 0.004304 | 0.003929 | 0.003814 |
| test_std_unordered.test | RUN | 0.198529 | 0.609345 | 0.634273 | 0.001591 | 0.001707 | 0.001614 |
| test_boost_unordered.test | RUN | 0.284590 | 0.786320 | 0.833201 | 0.001657 | 0.001436 | 0.001349 |
| test_detail_md5.test | RUN | 0.134707 | 0.379599 | 0.445431 | 0.001484 | 0.001510 | 0.001527 |
| test_detail_sha1.test | RUN | 0.128432 | 0.483036 | 0.442696 | 0.007602 | 0.006938 | 0.005978 |
| test_detail_endian.test | RUN | 0.097423 | 0.276704 | 0.298326 | 0.001431 | 0.001618 | 0.001686 |
| test_detail_chacha20.test | RUN | 0.105821 | 0.342832 | 0.316750 | 0.001444 | 0.001340 | 0.001298 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.092267 | 0.191637 | 0.249650 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.092602 | 0.191464 | 0.257231 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.161387 | 0.393500 | 0.455376 | 0.001714 | 0.001725 | 0.001568 |
| test_bench_random.test | RUN | 0.181190 | 0.509341 | 0.601037 | 0.311270 | 0.309414 | 0.310888 |
| test_entropy_error.test | RUN | 0.090490 | 0.225385 | 0.290892 | 0.001450 | 0.001632 | 0.001628 |
| test_detail_random_provider.test | RUN | 0.170849 | 0.378090 | 0.520804 | 0.003012 | 0.003015 | 0.001404 |
| test_constants.test | RUN | 0.137222 | 0.372446 | 0.373481 | 0.001330 | 0.001491 | 0.001683 |
| test_uuid_cx.test | COMPILE | 0.078645 | 0.179373 | 0.208080 | — | — | — |
| test_uuid_cx2.test | RUN | 0.141934 | 0.424636 | 0.455683 | 0.001508 | 0.001502 | 0.001135 |
| test_uuid_cx3.test | RUN | 0.127137 | 0.319714 | 0.408634 | 0.001368 | 0.001466 | 0.001219 |
| test_uuid_cx3_no_simd.test | RUN | 0.097883 | 0.310526 | 0.377045 | 0.001370 | 0.001286 | 0.001182 |
| test_hash_value_cx.test | RUN | 0.119119 | 0.307359 | 0.364833 | 0.001480 | 0.001377 | 0.001492 |
| test_string_generator_cx.test | RUN | 0.131795 | 0.377969 | 0.439433 | 0.001379 | 0.001472 | 0.001726 |
| test_string_generator_cx2.test | RUN | 0.178105 | 0.466971 | 0.507483 | 0.001340 | 0.001521 | 0.001396 |
| test_constants_cx.test | RUN | 0.117511 | 0.250438 | 0.357623 | 0.001470 | 0.001561 | 0.001416 |
| test_from_chars_cx.test | RUN | 0.151172 | 0.492401 | 0.479784 | 0.001499 | 0.001598 | 0.001587 |
| test_from_chars_cx2.test | RUN | 0.146488 | 0.605456 | 0.519553 | 0.001357 | 0.001345 | 0.001504 |
| test_to_chars_cx.test | RUN | 0.156255 | 0.569431 | 0.558582 | 0.001609 | 0.001576 | 0.001435 |
| test_uuid_from_string_cx.test | RUN | 0.166854 | 0.567001 | 0.543313 | 0.001220 | 0.001060 | 0.001279 |
| quick.test | RUN | 0.126201 | 0.465591 | 0.540361 | 0.001184 | 0.001208 | 0.001294 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.073×† | 1.149×, 0.997× | 1.141× |
| clang | 0.993× | 1.010×, 0.977× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000917s | 0.001015s | 0.000900s | byte equality observed |
| test_alignment.test | 10 | 0.000895s | 0.001017s | 0.000904s | byte equality observed |
| test_alignment_2.test | 10 | 0.000946s | 0.000986s | 0.000878s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000899s | 0.000956s | 0.000849s | byte equality observed |
| test_bench_random.test | 1 | 0.323664s | 0.384589s | 0.323461s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001444s | 0.001467s | 0.001410s | byte equality observed |
| test_comparison.test | 10 | 0.000946s | 0.001017s | 0.000848s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000936s | 0.000990s | 0.000865s | byte equality observed |
| test_constants.test | 10 | 0.000893s | 0.001003s | 0.000843s | byte equality observed |
| test_constants_cx.test | 10 | 0.000853s | 0.000974s | 0.000828s | byte equality observed |
| test_data.test | 10 | 0.000901s | 0.000982s | 0.000844s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000893s | 0.000973s | 0.000849s | byte equality observed |
| test_detail_endian.test | 10 | 0.000880s | 0.001015s | 0.000857s | byte equality observed |
| test_detail_md5.test | 10 | 0.000915s | 0.001035s | 0.000867s | byte equality observed |
| test_detail_random_provider.test | 8 | 0.002497s | 0.002540s | 0.002432s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005587s | 0.006373s | 0.004309s | byte equality observed |
| test_entropy_error.test | 10 | 0.000927s | 0.001034s | 0.000858s | byte equality observed |
| test_from_chars.test | 10 | 0.000917s | 0.000992s | 0.000856s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000930s | 0.001014s | 0.000863s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000922s | 0.001016s | 0.000848s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000897s | 0.001009s | 0.000832s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000913s | 0.000988s | 0.000845s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000949s | 0.001017s | 0.000874s | byte equality observed |
| test_hash.test | 10 | 0.001485s | 0.001592s | 0.001406s | byte equality observed |
| test_hash_value.test | 7 | 0.003297s | 0.003407s | 0.002939s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000951s | 0.001048s | 0.000877s | byte equality observed |
| test_include1.test | 10 | 0.000459s | 0.000483s | 0.000861s | byte equality observed |
| test_io.test | 10 | 0.001046s | 0.001151s | 0.000929s | byte equality observed |
| test_io_2.test | 10 | 0.001074s | 0.001190s | 0.001032s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001080s | 0.001178s | 0.001021s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001039s | 0.001112s | 0.000963s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000976s | 0.001065s | 0.000915s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000999s | 0.001050s | 0.000903s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001008s | 0.001051s | 0.000886s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001026s | 0.001061s | 0.000906s | byte equality observed |
| test_namespaces.test | 10 | 0.000996s | 0.001006s | 0.000891s | byte equality observed |
| test_nil_generator.test | 10 | 0.000959s | 0.001001s | 0.000909s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000948s | 0.000993s | 0.000896s | byte equality observed |
| test_random_generator.test | 1 | 0.065833s | 0.128519s | 0.061504s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000961s | 0.001013s | 0.000844s | byte equality observed |
| test_serialization.test | 10 | 0.001047s | 0.001109s | 0.000960s | byte equality observed |
| test_std_unordered.test | 10 | 0.001600s | 0.001824s | 0.001422s | byte equality observed |
| test_string_generator.test | 10 | 0.001041s | 0.001097s | 0.000963s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000984s | 0.001052s | 0.000903s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000945s | 0.001022s | 0.000908s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000974s | 0.001038s | 0.000908s | byte equality observed |
| test_tagging.test | 9 | 0.001678s | 0.002693s | 0.000902s | byte equality observed |
| test_time_generator.test | 10 | 0.001415s | 0.002137s | 0.000916s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001440s | 0.001608s | 0.001291s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001229s | 0.001311s | 0.001122s | byte equality observed |
| test_time_generator_v1_3.test | 7 | 0.003299s | 0.003254s | 0.003097s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001437s | 0.001546s | 0.001312s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001227s | 0.001341s | 0.001159s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.003258s | 0.003368s | 0.003187s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001541s | 0.001763s | 0.001472s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001477s | 0.001570s | 0.001258s | byte equality observed |
| test_time_generator_v7_3.test | 1 | 0.032664s | 0.033689s | 0.031448s | byte equality observed |
| test_to_chars.test | 10 | 0.001046s | 0.001092s | 0.000953s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000999s | 0.001077s | 0.000944s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001000s | 0.001073s | 0.000933s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001029s | 0.001048s | 0.000908s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001031s | 0.001093s | 0.000933s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001094s | 0.001108s | 0.000967s | byte equality observed |
| test_uuid.test | 10 | 0.001045s | 0.001049s | 0.000949s | byte equality observed |
| test_uuid_2.test | 10 | 0.001039s | 0.001053s | 0.000912s | byte equality observed |
| test_uuid_3.test | 10 | 0.001012s | 0.001063s | 0.000915s | byte equality observed |
| test_uuid_class.test | 10 | 0.001064s | 0.001081s | 0.000975s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000996s | 0.001055s | 0.000904s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001018s | 0.001079s | 0.000901s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000977s | 0.001052s | 0.000893s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001005s | 0.001029s | 0.000914s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001017s | 0.001070s | 0.000918s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001206s | 0.001263s | 0.001103s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001068s | 0.001143s | 0.000951s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001003s | 0.001056s | 0.000908s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001044s | 0.001087s | 0.000918s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000994s | 0.001069s | 0.000911s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
