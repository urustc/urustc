# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.397822 | 0.901654 | 1.215724 | 0.000680 | 0.000739 | 0.001661 |
| test_uuid.test | RUN | 0.263543 | 0.750330 | 0.864954 | 0.001553 | 0.001468 | 0.001538 |
| test_uuid_no_simd.test | RUN | 0.247892 | 0.719027 | 0.795136 | 0.001707 | 0.001472 | 0.001414 |
| test_uuid_2.test | RUN | 0.179548 | 0.542361 | 0.569718 | 0.001590 | 0.001332 | 0.001358 |
| test_uuid_3.test | RUN | 0.151359 | 0.369058 | 0.463071 | 0.001496 | 0.001559 | 0.001254 |
| test_alignment.test | RUN | 0.136140 | 0.329051 | 0.417257 | 0.001624 | 0.001381 | 0.001590 |
| test_alignment_2.test | RUN | 0.137540 | 0.330708 | 0.416548 | 0.001642 | 0.001367 | 0.001320 |
| test_attribute_packed.test | RUN | 0.139300 | 0.337057 | 0.419371 | 0.001558 | 0.001401 | 0.001330 |
| test_pragma_pack.test | RUN | 0.138656 | 0.337133 | 0.421043 | 0.001548 | 0.001616 | 0.001282 |
| test_data.test | RUN | 0.165014 | 0.616609 | 0.600454 | 0.001573 | 0.001564 | 0.001562 |
| test_comparison.test | RUN | 0.228882 | 0.714413 | 0.808914 | 0.001662 | 0.001765 | 0.001318 |
| test_comparison_no_simd.test | RUN | 0.226072 | 0.819795 | 0.731697 | 0.001620 | 0.001491 | 0.001302 |
| test_io.test | RUN | 0.319533 | 1.404170 | 1.231252 | 0.001823 | 0.001780 | 0.001624 |
| test_io_no_simd.test | RUN | 0.318662 | 1.398444 | 1.176561 | 0.001480 | 0.001612 | 0.001641 |
| test_io_2.test | RUN | 0.239726 | 1.437591 | 0.861861 | 0.001352 | 0.001706 | 0.001726 |
| test_io_2_no_simd.test | RUN | 0.223625 | 1.352171 | 0.794724 | 0.001770 | 0.001520 | 0.001652 |
| test_to_chars.test | RUN | 0.213747 | 0.917253 | 0.814846 | 0.001666 | 0.001656 | 0.001554 |
| test_to_chars_no_simd.test | RUN | 0.213564 | 0.925268 | 0.795939 | 0.001672 | 0.001413 | 0.001735 |
| test_to_chars_2.test | RUN | 0.267038 | 1.682778 | 0.976576 | 0.001757 | 0.001544 | 0.001505 |
| test_to_chars_2_no_simd.test | RUN | 0.295532 | 1.784015 | 0.889583 | 0.001385 | 0.001590 | 0.001527 |
| test_to_chars_3.test | RUN | 0.176008 | 0.583526 | 0.586679 | 0.001378 | 0.001578 | 0.001235 |
| test_from_chars.test | RUN | 0.201689 | 0.864071 | 0.655856 | 0.001201 | 0.001379 | 0.001453 |
| test_from_chars_no_simd.test | RUN | 0.158970 | 0.684209 | 0.547391 | 0.001524 | 0.001556 | 0.001394 |
| test_from_chars_2.test | RUN | 0.189642 | 0.773979 | 0.648264 | 0.001448 | 0.001306 | 0.001302 |
| test_from_chars_2_no_simd.test | RUN | 0.152892 | 0.596019 | 0.528796 | 0.001344 | 0.001594 | 0.001470 |
| test_uuid_from_string.test | RUN | 0.225771 | 0.867271 | 0.774440 | 0.001254 | 0.001550 | 0.001401 |
| test_uuid_from_string_2.test | RUN | 0.205330 | 0.784867 | 0.678342 | 0.002064 | 0.001636 | 0.001754 |
| test_uuid_from_string_3.test | RUN | 0.205321 | 0.791467 | 0.698998 | 0.001511 | 0.001732 | 0.001683 |
| test_uuid_clock.test | RUN | 0.121844 | 0.317268 | 0.402108 | 0.001172 | 0.001630 | 0.001280 |
| test_nil_generator.test | RUN | 0.147346 | 0.384836 | 0.478280 | 0.001551 | 0.001222 | 0.001524 |
| test_string_generator.test | RUN | 0.188924 | 0.658196 | 0.659057 | 0.001562 | 0.001672 | 0.001782 |
| test_string_generator_2.test | RUN | 0.205852 | 0.895451 | 0.730202 | 0.001412 | 0.001716 | 0.001656 |
| test_random_generator.test | RUN | 0.332767 | 1.712361 | 1.102007 | 0.004802 | 0.004423 | 0.004573 |
| test_random_generator_2.test | RUN | 0.229180 | 0.648527 | 0.749591 | 0.001435 | 0.001483 | 0.001494 |
| test_name_generator.test | RUN | 0.215271 | 2.229631 | 0.795931 | 0.001395 | 0.001693 | 0.001493 |
| test_namespaces.test | RUN | 0.161620 | 0.471764 | 0.523447 | 0.001399 | 0.001620 | 0.001480 |
| test_name_generator_md5.test | RUN | 0.242878 | 1.038987 | 0.796025 | 0.001484 | 0.001468 | 0.001650 |
| test_name_generator_sha1.test | RUN | 0.225863 | 3.286027 | 0.777915 | 0.001447 | 0.001542 | 0.001507 |
| test_time_generator.test | RUN | 0.234413 | 0.642081 | 0.732970 | 0.001526 | 0.001593 | 0.001338 |
| test_time_generator_v1.test | RUN | 0.259949 | 0.719010 | 0.812400 | 0.001820 | 0.002106 | 0.002122 |
| test_time_generator_v1_2.test | RUN | 0.240648 | 0.674224 | 0.782678 | 0.002077 | 0.001935 | 0.001974 |
| test_time_generator_v1_3.test | RUN | 0.264346 | 0.717646 | 0.874475 | 0.003747 | 0.004810 | 0.004473 |
| test_time_generator_v6.test | RUN | 0.248125 | 0.718575 | 0.834555 | 0.001748 | 0.002153 | 0.001933 |
| test_time_generator_v6_2.test | RUN | 0.241887 | 0.680150 | 0.806413 | 0.001614 | 0.001920 | 0.001848 |
| test_time_generator_v6_3.test | RUN | 0.267948 | 0.745165 | 0.879916 | 0.006742 | 0.004491 | 0.004452 |
| test_time_generator_v7.test | RUN | 0.236831 | 0.741891 | 0.791477 | 0.001431 | 0.001806 | 0.001742 |
| test_time_generator_v7_2.test | RUN | 0.219598 | 0.640536 | 0.723173 | 0.001269 | 0.001730 | 0.001368 |
| test_time_generator_v7_3.test | RUN | 0.221381 | 0.809136 | 0.730224 | 0.002983 | 0.003304 | 0.002934 |
| test_serialization.test | RUN | 0.398897 | 1.238398 | 1.366726 | 0.001923 | 0.001622 | 0.001796 |
| test_tagging.test | RUN | 0.222129 | 0.749815 | 0.733854 | 0.001528 | 0.001279 | 0.001660 |
| test_uuid_class.test | RUN | 0.228097 | 0.673548 | 0.781969 | 0.001389 | 0.001624 | 0.001411 |
| test_uuid_in_map.test | RUN | 0.253791 | 0.776900 | 0.858331 | 0.001535 | 0.001546 | 0.001490 |
| test_hash.test | RUN | 0.260275 | 0.689827 | 0.789854 | 0.001633 | 0.001582 | 0.001514 |
| test_hash_value.test | RUN | 0.182215 | 0.483051 | 0.580575 | 0.004758 | 0.004670 | 0.004583 |
| test_std_unordered.test | RUN | 0.252975 | 0.787695 | 0.811054 | 0.001533 | 0.001802 | 0.001814 |
| test_boost_unordered.test | RUN | 0.339454 | 1.005720 | 1.051627 | 0.001740 | 0.001510 | 0.001718 |
| test_detail_md5.test | RUN | 0.165250 | 0.494263 | 0.563700 | 0.001512 | 0.001656 | 0.001560 |
| test_detail_sha1.test | RUN | 0.152444 | 0.630924 | 0.521582 | 0.008742 | 0.009238 | 0.007603 |
| test_detail_endian.test | RUN | 0.121302 | 0.361370 | 0.388832 | 0.001466 | 0.001544 | 0.001492 |
| test_detail_chacha20.test | RUN | 0.129595 | 0.443553 | 0.394491 | 0.001672 | 0.001300 | 0.001569 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.114345 | 0.254878 | 0.319265 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.112292 | 0.245841 | 0.314155 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.191245 | 0.492739 | 0.568097 | 0.001517 | 0.001549 | 0.001418 |
| test_bench_random.test | RUN | 0.220492 | 0.656828 | 0.749790 | 0.016678 | 0.016382 | 0.016289 |
| test_entropy_error.test | RUN | 0.107295 | 0.290452 | 0.347394 | 0.001480 | 0.001573 | 0.001523 |
| test_detail_random_provider.test | RUN | 0.211071 | 0.506447 | 0.653537 | 0.001500 | 0.001395 | 0.001399 |
| test_constants.test | RUN | 0.164110 | 0.467866 | 0.527133 | 0.001472 | 0.001442 | 0.001275 |
| test_uuid_cx.test | COMPILE | 0.096017 | 0.206712 | 0.265962 | — | — | — |
| test_uuid_cx2.test | RUN | 0.176562 | 0.526817 | 0.565324 | 0.001292 | 0.001337 | 0.001639 |
| test_uuid_cx3.test | RUN | 0.158514 | 0.417666 | 0.523274 | 0.001318 | 0.001481 | 0.001273 |
| test_uuid_cx3_no_simd.test | RUN | 0.141950 | 0.381026 | 0.461171 | 0.001502 | 0.001258 | 0.001580 |
| test_hash_value_cx.test | RUN | 0.141400 | 0.386618 | 0.449175 | 0.001522 | 0.001490 | 0.001454 |
| test_string_generator_cx.test | RUN | 0.163499 | 0.471458 | 0.532642 | 0.001378 | 0.001530 | 0.001375 |
| test_string_generator_cx2.test | RUN | 0.213867 | 0.563008 | 0.617970 | 0.001325 | 0.001515 | 0.001616 |
| test_constants_cx.test | RUN | 0.134645 | 0.314192 | 0.433628 | 0.001396 | 0.001158 | 0.001439 |
| test_from_chars_cx.test | RUN | 0.186703 | 0.621801 | 0.579765 | 0.001567 | 0.001450 | 0.001436 |
| test_from_chars_cx2.test | RUN | 0.192292 | 0.763534 | 0.645191 | 0.001602 | 0.001525 | 0.001502 |
| test_to_chars_cx.test | RUN | 0.196193 | 0.714297 | 0.683299 | 0.001666 | 0.001436 | 0.001116 |
| test_uuid_from_string_cx.test | RUN | 0.198138 | 0.705881 | 0.677700 | 0.001108 | 0.001124 | 0.001142 |
| quick.test | RUN | 0.206619 | 0.537313 | 0.627785 | 0.001009 | 0.001088 | 0.001045 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.005× | 1.007×, 1.003× | 0.992× |
| clang | 0.994× | 0.999×, 0.990× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000983s | 0.000965s | 0.000946s | byte equality observed |
| test_alignment.test | 10 | 0.000977s | 0.000972s | 0.000957s | byte equality observed |
| test_alignment_2.test | 10 | 0.000985s | 0.000946s | 0.000944s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000948s | 0.000935s | 0.000953s | byte equality observed |
| test_bench_random.test | 2 | 0.015986s | 0.015977s | 0.015924s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001015s | 0.000996s | 0.001010s | byte equality observed |
| test_comparison.test | 10 | 0.000969s | 0.000979s | 0.000965s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000990s | 0.000974s | 0.000979s | byte equality observed |
| test_constants.test | 10 | 0.000992s | 0.000974s | 0.000972s | byte equality observed |
| test_constants_cx.test | 10 | 0.000959s | 0.000950s | 0.000957s | byte equality observed |
| test_data.test | 10 | 0.000999s | 0.000972s | 0.000988s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000991s | 0.000987s | 0.000987s | byte equality observed |
| test_detail_endian.test | 10 | 0.000975s | 0.000968s | 0.000984s | byte equality observed |
| test_detail_md5.test | 10 | 0.001014s | 0.000996s | 0.001005s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000998s | 0.000995s | 0.001018s | byte equality observed |
| test_detail_sha1.test | 3 | 0.007489s | 0.007976s | 0.006962s | byte equality observed |
| test_entropy_error.test | 10 | 0.001002s | 0.000984s | 0.000990s | byte equality observed |
| test_from_chars.test | 10 | 0.000994s | 0.000981s | 0.000993s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000994s | 0.000983s | 0.000992s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000992s | 0.000985s | 0.000983s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000983s | 0.000954s | 0.000977s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000968s | 0.000983s | 0.000986s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000978s | 0.000983s | 0.000998s | byte equality observed |
| test_hash.test | 10 | 0.001009s | 0.001000s | 0.001022s | byte equality observed |
| test_hash_value.test | 5 | 0.004037s | 0.003957s | 0.003906s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000978s | 0.000977s | 0.000976s | byte equality observed |
| test_include1.test | 10 | 0.000439s | 0.000431s | 0.000962s | byte equality observed |
| test_io.test | 10 | 0.001057s | 0.001045s | 0.001053s | byte equality observed |
| test_io_2.test | 10 | 0.001088s | 0.001100s | 0.001098s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001112s | 0.001110s | 0.001120s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001038s | 0.001059s | 0.001048s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000987s | 0.000994s | 0.001006s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001015s | 0.001030s | 0.001018s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001021s | 0.001005s | 0.001027s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001002s | 0.001012s | 0.001026s | byte equality observed |
| test_namespaces.test | 10 | 0.000978s | 0.000972s | 0.000994s | byte equality observed |
| test_nil_generator.test | 10 | 0.000967s | 0.000965s | 0.001000s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000957s | 0.000969s | 0.000972s | byte equality observed |
| test_random_generator.test | 5 | 0.003899s | 0.003862s | 0.003937s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000983s | 0.000951s | 0.000986s | byte equality observed |
| test_serialization.test | 10 | 0.001083s | 0.001080s | 0.001072s | byte equality observed |
| test_std_unordered.test | 10 | 0.001036s | 0.001061s | 0.001079s | byte equality observed |
| test_string_generator.test | 10 | 0.001077s | 0.001068s | 0.001073s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001010s | 0.001007s | 0.000985s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000993s | 0.000994s | 0.000976s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001016s | 0.000990s | 0.001002s | byte equality observed |
| test_tagging.test | 10 | 0.000985s | 0.000984s | 0.001009s | byte equality observed |
| test_time_generator.test | 10 | 0.001032s | 0.001021s | 0.001013s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001398s | 0.001513s | 0.001510s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001235s | 0.001258s | 0.001285s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004265s | 0.004215s | 0.003919s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001408s | 0.001440s | 0.001499s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001240s | 0.001264s | 0.001278s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004281s | 0.004402s | 0.004050s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001227s | 0.001266s | 0.001276s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001048s | 0.001028s | 0.001042s | byte equality observed |
| test_time_generator_v7_3.test | 7 | 0.002481s | 0.002511s | 0.002493s | byte equality observed |
| test_to_chars.test | 10 | 0.001030s | 0.001030s | 0.001014s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001013s | 0.000997s | 0.001001s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000999s | 0.001012s | 0.001006s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000994s | 0.000997s | 0.000985s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001003s | 0.000996s | 0.000984s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001045s | 0.001066s | 0.001042s | byte equality observed |
| test_uuid.test | 10 | 0.000980s | 0.000976s | 0.000969s | byte equality observed |
| test_uuid_2.test | 10 | 0.001000s | 0.000999s | 0.000997s | byte equality observed |
| test_uuid_3.test | 10 | 0.001003s | 0.000974s | 0.000977s | byte equality observed |
| test_uuid_class.test | 10 | 0.001005s | 0.001002s | 0.001023s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000973s | 0.000982s | 0.000984s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001003s | 0.001011s | 0.000981s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000986s | 0.001003s | 0.000977s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000991s | 0.000962s | 0.000988s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001006s | 0.001010s | 0.000995s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001217s | 0.001209s | 0.001258s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001095s | 0.001065s | 0.001064s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000992s | 0.000991s | 0.001009s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000993s | 0.001000s | 0.000989s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000994s | 0.000996s | 0.001000s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50957530582).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
