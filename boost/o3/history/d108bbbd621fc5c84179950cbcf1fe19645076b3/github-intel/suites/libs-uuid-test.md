# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.471202 | 1.077978 | 1.418914 | 0.000689 | 0.000617 | 0.001327 |
| test_uuid.test | RUN | 0.304044 | 0.908731 | 1.013651 | 0.001633 | 0.001559 | 0.001403 |
| test_uuid_no_simd.test | RUN | 0.295764 | 0.874212 | 0.899857 | 0.001440 | 0.001411 | 0.001236 |
| test_uuid_2.test | RUN | 0.209018 | 0.656238 | 0.678090 | 0.001402 | 0.001691 | 0.001325 |
| test_uuid_3.test | RUN | 0.171268 | 0.458146 | 0.527753 | 0.001634 | 0.001584 | 0.001394 |
| test_alignment.test | RUN | 0.157489 | 0.407655 | 0.476849 | 0.001509 | 0.001457 | 0.001510 |
| test_alignment_2.test | RUN | 0.161944 | 0.394657 | 0.487186 | 0.001515 | 0.001435 | 0.001488 |
| test_attribute_packed.test | RUN | 0.156404 | 0.402915 | 0.483342 | 0.001441 | 0.001531 | 0.001394 |
| test_pragma_pack.test | RUN | 0.160642 | 0.400922 | 0.479788 | 0.001503 | 0.001613 | 0.001355 |
| test_data.test | RUN | 0.187084 | 0.747740 | 0.705475 | 0.001507 | 0.001497 | 0.001678 |
| test_comparison.test | RUN | 0.264414 | 0.864442 | 0.960472 | 0.001488 | 0.001512 | 0.001391 |
| test_comparison_no_simd.test | RUN | 0.266243 | 0.995526 | 0.869598 | 0.001787 | 0.001490 | 0.001395 |
| test_io.test | RUN | 0.367129 | 1.663815 | 1.424456 | 0.001570 | 0.001760 | 0.001530 |
| test_io_no_simd.test | RUN | 0.376348 | 1.645102 | 1.363956 | 0.001437 | 0.001601 | 0.001476 |
| test_io_2.test | RUN | 0.279831 | 1.706243 | 0.999772 | 0.001728 | 0.001591 | 0.001464 |
| test_io_2_no_simd.test | RUN | 0.258104 | 1.614491 | 0.918538 | 0.001703 | 0.001764 | 0.001573 |
| test_to_chars.test | RUN | 0.251422 | 1.073179 | 0.949211 | 0.001668 | 0.001679 | 0.001451 |
| test_to_chars_no_simd.test | RUN | 0.252144 | 1.099022 | 0.892899 | 0.001609 | 0.001611 | 0.001552 |
| test_to_chars_2.test | RUN | 0.320895 | 1.972216 | 1.117907 | 0.001603 | 0.001596 | 0.001466 |
| test_to_chars_2_no_simd.test | RUN | 0.345718 | 2.128858 | 1.011417 | 0.001512 | 0.001497 | 0.001490 |
| test_to_chars_3.test | RUN | 0.205584 | 0.690714 | 0.644832 | 0.001513 | 0.001470 | 0.001405 |
| test_from_chars.test | RUN | 0.226775 | 0.995891 | 0.780810 | 0.001435 | 0.001512 | 0.001374 |
| test_from_chars_no_simd.test | RUN | 0.181694 | 0.785039 | 0.643399 | 0.001425 | 0.001457 | 0.001321 |
| test_from_chars_2.test | RUN | 0.218381 | 0.937155 | 0.751410 | 0.001522 | 0.001493 | 0.001384 |
| test_from_chars_2_no_simd.test | RUN | 0.180417 | 0.702151 | 0.614672 | 0.001409 | 0.001521 | 0.001365 |
| test_uuid_from_string.test | RUN | 0.256585 | 1.031022 | 0.901951 | 0.001466 | 0.001512 | 0.001371 |
| test_uuid_from_string_2.test | RUN | 0.235690 | 0.941368 | 0.773196 | 0.001808 | 0.001745 | 0.001877 |
| test_uuid_from_string_3.test | RUN | 0.239251 | 0.927927 | 0.786017 | 0.001542 | 0.001703 | 0.001388 |
| test_uuid_clock.test | RUN | 0.144404 | 0.368916 | 0.459482 | 0.001374 | 0.001588 | 0.001376 |
| test_nil_generator.test | RUN | 0.171313 | 0.435005 | 0.546915 | 0.001542 | 0.001495 | 0.001441 |
| test_string_generator.test | RUN | 0.222975 | 0.739927 | 0.752935 | 0.001591 | 0.001709 | 0.001559 |
| test_string_generator_2.test | RUN | 0.240664 | 1.049338 | 0.846789 | 0.001512 | 0.001547 | 0.001384 |
| test_random_generator.test | RUN | 0.375023 | 2.074600 | 1.277045 | 0.003661 | 0.003712 | 0.003726 |
| test_random_generator_2.test | RUN | 0.255909 | 0.785564 | 0.866771 | 0.001651 | 0.001621 | 0.001382 |
| test_name_generator.test | RUN | 0.245415 | 2.688292 | 0.944681 | 0.001414 | 0.001505 | 0.001450 |
| test_namespaces.test | RUN | 0.187425 | 0.564532 | 0.628887 | 0.001394 | 0.001476 | 0.001412 |
| test_name_generator_md5.test | RUN | 0.259922 | 1.270823 | 0.914213 | 0.001443 | 0.001698 | 0.001526 |
| test_name_generator_sha1.test | RUN | 0.244186 | 3.969360 | 0.893153 | 0.001552 | 0.001504 | 0.001430 |
| test_time_generator.test | RUN | 0.248546 | 0.787043 | 0.829237 | 0.001578 | 0.001579 | 0.001364 |
| test_time_generator_v1.test | RUN | 0.280009 | 0.856902 | 0.941439 | 0.002078 | 0.002044 | 0.002103 |
| test_time_generator_v1_2.test | RUN | 0.275375 | 0.810311 | 0.895971 | 0.001714 | 0.001725 | 0.001894 |
| test_time_generator_v1_3.test | RUN | 0.300529 | 0.840307 | 0.993603 | 0.005428 | 0.004218 | 0.004908 |
| test_time_generator_v6.test | RUN | 0.278223 | 0.862239 | 0.952005 | 0.002292 | 0.002152 | 0.001683 |
| test_time_generator_v6_2.test | RUN | 0.281312 | 0.811816 | 0.909613 | 0.001806 | 0.001873 | 0.001647 |
| test_time_generator_v6_3.test | RUN | 0.310296 | 0.844731 | 0.995819 | 0.004778 | 0.004562 | 0.004440 |
| test_time_generator_v7.test | RUN | 0.269322 | 0.856546 | 0.895558 | 0.001776 | 0.001814 | 0.001704 |
| test_time_generator_v7_2.test | RUN | 0.251082 | 0.760274 | 0.837777 | 0.001533 | 0.001620 | 0.001574 |
| test_time_generator_v7_3.test | RUN | 0.256677 | 0.984987 | 0.842910 | 0.002593 | 0.002610 | 0.002540 |
| test_serialization.test | RUN | 0.457443 | 1.471680 | 1.546381 | 0.001690 | 0.001585 | 0.001575 |
| test_tagging.test | RUN | 0.262627 | 0.935779 | 0.856952 | 0.001556 | 0.001421 | 0.001320 |
| test_uuid_class.test | RUN | 0.267100 | 0.824916 | 0.902510 | 0.001501 | 0.001089 | 0.001241 |
| test_uuid_in_map.test | RUN | 0.304498 | 0.947745 | 0.972090 | 0.001447 | 0.001529 | 0.001455 |
| test_hash.test | RUN | 0.291992 | 0.850632 | 0.915873 | 0.001540 | 0.001686 | 0.001469 |
| test_hash_value.test | RUN | 0.211149 | 0.578286 | 0.670735 | 0.005627 | 0.005523 | 0.005200 |
| test_std_unordered.test | RUN | 0.280975 | 0.968608 | 0.904428 | 0.001481 | 0.001598 | 0.001610 |
| test_boost_unordered.test | RUN | 0.390040 | 1.235710 | 1.204131 | 0.001488 | 0.001451 | 0.001600 |
| test_detail_md5.test | RUN | 0.185015 | 0.594868 | 0.651973 | 0.001597 | 0.001584 | 0.001392 |
| test_detail_sha1.test | RUN | 0.178996 | 0.766071 | 0.620733 | 0.010994 | 0.009457 | 0.010425 |
| test_detail_endian.test | RUN | 0.140674 | 0.434158 | 0.442524 | 0.001432 | 0.001473 | 0.001386 |
| test_detail_chacha20.test | RUN | 0.149429 | 0.547363 | 0.459637 | 0.001408 | 0.001550 | 0.001380 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.132830 | 0.307094 | 0.365331 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.127878 | 0.303938 | 0.366895 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.218449 | 0.586838 | 0.637723 | 0.001593 | 0.001378 | 0.001430 |
| test_bench_random.test | RUN | 0.248710 | 0.792470 | 0.869629 | 0.012459 | 0.012518 | 0.012468 |
| test_entropy_error.test | RUN | 0.125259 | 0.359992 | 0.396830 | 0.001396 | 0.001446 | 0.001449 |
| test_detail_random_provider.test | RUN | 0.235809 | 0.603975 | 0.751622 | 0.001536 | 0.001475 | 0.001412 |
| test_constants.test | RUN | 0.188259 | 0.565414 | 0.609618 | 0.001232 | 0.001525 | 0.001401 |
| test_uuid_cx.test | COMPILE | 0.109235 | 0.258573 | 0.292478 | — | — | — |
| test_uuid_cx2.test | RUN | 0.211728 | 0.642111 | 0.652666 | 0.001556 | 0.001584 | 0.001451 |
| test_uuid_cx3.test | RUN | 0.180946 | 0.500575 | 0.600550 | 0.001461 | 0.001646 | 0.001256 |
| test_uuid_cx3_no_simd.test | RUN | 0.165818 | 0.468647 | 0.512142 | 0.001338 | 0.001360 | 0.001293 |
| test_hash_value_cx.test | RUN | 0.167263 | 0.445876 | 0.529772 | 0.001406 | 0.001544 | 0.001200 |
| test_string_generator_cx.test | RUN | 0.184908 | 0.568328 | 0.607045 | 0.001514 | 0.001491 | 0.001443 |
| test_string_generator_cx2.test | RUN | 0.250841 | 0.705701 | 0.704589 | 0.001308 | 0.001584 | 0.001458 |
| test_constants_cx.test | RUN | 0.158460 | 0.380846 | 0.491454 | 0.001594 | 0.001582 | 0.001357 |
| test_from_chars_cx.test | RUN | 0.215279 | 0.763430 | 0.667469 | 0.001346 | 0.001400 | 0.001418 |
| test_from_chars_cx2.test | RUN | 0.217784 | 0.922023 | 0.719634 | 0.001488 | 0.001353 | 0.001484 |
| test_to_chars_cx.test | RUN | 0.221102 | 0.858826 | 0.775651 | 0.001560 | 0.001488 | 0.001083 |
| test_uuid_from_string_cx.test | RUN | 0.233108 | 0.850446 | 0.710030 | 0.001072 | 0.001089 | 0.001058 |
| quick.test | RUN | 0.235199 | 0.627003 | 0.702887 | 0.000955 | 0.001110 | 0.000952 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 0.998×, 1.013× | 1.014× |
| clang | 0.987× | 0.987×, 0.987× | 1.012× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001111s | 0.001120s | 0.001122s | byte equality observed |
| test_alignment.test | 10 | 0.001122s | 0.001104s | 0.001131s | byte equality observed |
| test_alignment_2.test | 10 | 0.001084s | 0.001122s | 0.001097s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001079s | 0.001108s | 0.001087s | byte equality observed |
| test_bench_random.test | 2 | 0.012125s | 0.012117s | 0.012170s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001136s | 0.001138s | 0.001160s | byte equality observed |
| test_comparison.test | 10 | 0.001115s | 0.001107s | 0.001138s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001170s | 0.001146s | 0.001128s | byte equality observed |
| test_constants.test | 10 | 0.001126s | 0.001118s | 0.001097s | byte equality observed |
| test_constants_cx.test | 10 | 0.001101s | 0.001098s | 0.001074s | byte equality observed |
| test_data.test | 10 | 0.001127s | 0.001112s | 0.001086s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001126s | 0.001110s | 0.001086s | byte equality observed |
| test_detail_endian.test | 10 | 0.001111s | 0.001112s | 0.001108s | byte equality observed |
| test_detail_md5.test | 10 | 0.001152s | 0.001146s | 0.001131s | byte equality observed |
| test_detail_random_provider.test | 9 | 0.001163s | 0.001165s | 0.001158s | byte equality observed |
| test_detail_sha1.test | 3 | 0.008857s | 0.009237s | 0.008540s | byte equality observed |
| test_entropy_error.test | 10 | 0.001115s | 0.001155s | 0.001143s | byte equality observed |
| test_from_chars.test | 10 | 0.001108s | 0.001122s | 0.001122s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001122s | 0.001123s | 0.001138s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001096s | 0.001131s | 0.001061s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001114s | 0.001094s | 0.001091s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001108s | 0.001124s | 0.001111s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001112s | 0.001121s | 0.001115s | byte equality observed |
| test_hash.test | 10 | 0.001121s | 0.001154s | 0.001140s | byte equality observed |
| test_hash_value.test | 5 | 0.004697s | 0.004706s | 0.004563s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001097s | 0.001145s | 0.001132s | byte equality observed |
| test_include1.test | 10 | 0.000487s | 0.000509s | 0.001109s | byte equality observed |
| test_io.test | 10 | 0.001215s | 0.001240s | 0.001208s | byte equality observed |
| test_io_2.test | 10 | 0.001290s | 0.001293s | 0.001239s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001279s | 0.001325s | 0.001260s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001199s | 0.001242s | 0.001208s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001122s | 0.001157s | 0.001093s | native test oracle; output varies |
| test_name_generator.test | 6 | 0.001168s | 0.001182s | 0.001132s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001147s | 0.001132s | 0.001121s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001165s | 0.001221s | 0.001145s | byte equality observed |
| test_namespaces.test | 10 | 0.001131s | 0.001148s | 0.001108s | byte equality observed |
| test_nil_generator.test | 10 | 0.001116s | 0.001122s | 0.001112s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001105s | 0.001106s | 0.001073s | byte equality observed |
| test_random_generator.test | 6 | 0.003316s | 0.003305s | 0.003287s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001132s | 0.001126s | 0.001068s | byte equality observed |
| test_serialization.test | 10 | 0.001236s | 0.001236s | 0.001177s | byte equality observed |
| test_std_unordered.test | 10 | 0.001203s | 0.001175s | 0.001184s | byte equality observed |
| test_string_generator.test | 10 | 0.001247s | 0.001262s | 0.001255s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001153s | 0.001161s | 0.001132s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001152s | 0.001135s | 0.001115s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001156s | 0.001124s | 0.001109s | byte equality observed |
| test_tagging.test | 10 | 0.001154s | 0.001140s | 0.001116s | byte equality observed |
| test_time_generator.test | 10 | 0.001173s | 0.001173s | 0.001135s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001629s | 0.001695s | 0.001694s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001438s | 0.001402s | 0.001457s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004119s | 0.004131s | 0.004178s | byte equality observed |
| test_time_generator_v6.test | 9 | 0.001609s | 0.001689s | 0.001729s | byte equality observed |
| test_time_generator_v6_2.test | 9 | 0.001461s | 0.001426s | 0.001459s | byte equality observed |
| test_time_generator_v6_3.test | 3 | 0.004571s | 0.004416s | 0.004696s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001407s | 0.001412s | 0.001410s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001177s | 0.001158s | 0.001166s | byte equality observed |
| test_time_generator_v7_3.test | 9 | 0.002214s | 0.002250s | 0.002224s | byte equality observed |
| test_to_chars.test | 10 | 0.001174s | 0.001189s | 0.001190s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001158s | 0.001150s | 0.001156s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001155s | 0.001169s | 0.001141s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001151s | 0.001128s | 0.001108s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001135s | 0.001123s | 0.001123s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001212s | 0.001213s | 0.001187s | byte equality observed |
| test_uuid.test | 10 | 0.001139s | 0.001141s | 0.001093s | byte equality observed |
| test_uuid_2.test | 10 | 0.001163s | 0.001146s | 0.001133s | byte equality observed |
| test_uuid_3.test | 10 | 0.001143s | 0.001142s | 0.001115s | byte equality observed |
| test_uuid_class.test | 10 | 0.001147s | 0.001151s | 0.001126s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001136s | 0.001133s | 0.001090s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001130s | 0.001150s | 0.001126s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001148s | 0.001121s | 0.001127s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001130s | 0.001123s | 0.001134s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001167s | 0.001164s | 0.001142s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001428s | 0.001440s | 0.001456s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001239s | 0.001248s | 0.001165s | byte equality observed |
| test_uuid_from_string_cx.test | 5 | 0.001160s | 0.001140s | 0.001129s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001157s | 0.001163s | 0.001086s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001121s | 0.001150s | 0.001072s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50647166146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
