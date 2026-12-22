# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.449731 | 0.964422 | 1.490663 | 0.000761 | 0.000854 | 0.001833 |
| test_uuid.test | RUN | 0.275279 | 0.760725 | 1.027224 | 0.001781 | 0.001888 | 0.001804 |
| test_uuid_no_simd.test | RUN | 0.280758 | 0.785450 | 0.911381 | 0.001715 | 0.001837 | 0.001305 |
| test_uuid_2.test | RUN | 0.185721 | 0.546975 | 0.649713 | 0.001636 | 0.002000 | 0.001587 |
| test_uuid_3.test | RUN | 0.159020 | 0.394882 | 0.568444 | 0.001738 | 0.001902 | 0.001465 |
| test_alignment.test | RUN | 0.157432 | 0.368845 | 0.481724 | 0.001645 | 0.001725 | 0.001862 |
| test_alignment_2.test | RUN | 0.147609 | 0.362725 | 0.479901 | 0.001580 | 0.001792 | 0.001671 |
| test_attribute_packed.test | RUN | 0.149044 | 0.356214 | 0.504520 | 0.001788 | 0.001648 | 0.001463 |
| test_pragma_pack.test | RUN | 0.161570 | 0.354154 | 0.498133 | 0.001843 | 0.001835 | 0.001506 |
| test_data.test | RUN | 0.171889 | 0.640851 | 0.695629 | 0.001555 | 0.001924 | 0.001766 |
| test_comparison.test | RUN | 0.243456 | 0.759461 | 0.984506 | 0.001852 | 0.001889 | 0.001612 |
| test_comparison_no_simd.test | RUN | 0.239727 | 0.853447 | 0.803286 | 0.001561 | 0.001369 | 0.001428 |
| test_io.test | RUN | 0.333458 | 1.424966 | 1.419538 | 0.001913 | 0.001866 | 0.001901 |
| test_io_no_simd.test | RUN | 0.327428 | 1.367435 | 1.313021 | 0.001732 | 0.001894 | 0.002033 |
| test_io_2.test | RUN | 0.246890 | 1.429127 | 1.004301 | 0.001794 | 0.001972 | 0.001801 |
| test_io_2_no_simd.test | RUN | 0.227711 | 1.344970 | 0.870471 | 0.001842 | 0.001752 | 0.001672 |
| test_to_chars.test | RUN | 0.228722 | 0.907190 | 0.907111 | 0.001861 | 0.001784 | 0.001861 |
| test_to_chars_no_simd.test | RUN | 0.221974 | 0.920074 | 0.905709 | 0.001725 | 0.001781 | 0.001825 |
| test_to_chars_2.test | RUN | 0.270891 | 1.644757 | 1.060224 | 0.001807 | 0.001820 | 0.001791 |
| test_to_chars_2_no_simd.test | RUN | 0.284787 | 1.729661 | 0.971343 | 0.001662 | 0.001665 | 0.001479 |
| test_to_chars_3.test | RUN | 0.186963 | 0.605529 | 0.691192 | 0.001604 | 0.001771 | 0.001443 |
| test_from_chars.test | RUN | 0.207300 | 0.856465 | 0.755047 | 0.001649 | 0.001960 | 0.001624 |
| test_from_chars_no_simd.test | RUN | 0.170394 | 0.681806 | 0.624272 | 0.001590 | 0.001558 | 0.001664 |
| test_from_chars_2.test | RUN | 0.201488 | 0.814305 | 0.758321 | 0.001354 | 0.001654 | 0.001688 |
| test_from_chars_2_no_simd.test | RUN | 0.162889 | 0.620069 | 0.626594 | 0.001726 | 0.002006 | 0.001550 |
| test_uuid_from_string.test | RUN | 0.234760 | 0.882931 | 0.880262 | 0.001659 | 0.001728 | 0.001570 |
| test_uuid_from_string_2.test | RUN | 0.213572 | 0.807254 | 0.776392 | 0.001601 | 0.001914 | 0.001860 |
| test_uuid_from_string_3.test | RUN | 0.215647 | 0.809163 | 0.804762 | 0.001850 | 0.001952 | 0.002099 |
| test_uuid_clock.test | RUN | 0.135704 | 0.346732 | 0.485154 | 0.001491 | 0.001932 | 0.001340 |
| test_nil_generator.test | RUN | 0.162703 | 0.411551 | 0.539944 | 0.001737 | 0.001798 | 0.001998 |
| test_string_generator.test | RUN | 0.197583 | 0.643637 | 0.789728 | 0.001630 | 0.002024 | 0.001700 |
| test_string_generator_2.test | RUN | 0.217173 | 0.918233 | 0.867914 | 0.001668 | 0.001737 | 0.001872 |
| test_random_generator.test | RUN | 0.345916 | 1.731750 | 1.260587 | 0.002470 | 0.002633 | 0.002661 |
| test_random_generator_2.test | RUN | 0.245425 | 0.688738 | 0.888014 | 0.001588 | 0.001888 | 0.001714 |
| test_name_generator.test | RUN | 0.219952 | 2.326948 | 0.943426 | 0.001589 | 0.001889 | 0.001726 |
| test_namespaces.test | RUN | 0.178113 | 0.500771 | 0.613804 | 0.001512 | 0.001772 | 0.001759 |
| test_name_generator_md5.test | RUN | 0.230607 | 1.032146 | 0.901665 | 0.001562 | 0.001849 | 0.001734 |
| test_name_generator_sha1.test | RUN | 0.223100 | 3.321103 | 0.889463 | 0.001803 | 0.001868 | 0.001817 |
| test_time_generator.test | RUN | 0.237656 | 0.678304 | 0.832674 | 0.001617 | 0.002055 | 0.001712 |
| test_time_generator_v1.test | RUN | 0.263930 | 0.757491 | 0.956899 | 0.002011 | 0.002266 | 0.002422 |
| test_time_generator_v1_2.test | RUN | 0.259967 | 0.697163 | 0.897807 | 0.001924 | 0.002200 | 0.002093 |
| test_time_generator_v1_3.test | RUN | 0.282350 | 0.732492 | 0.986499 | 0.003940 | 0.003942 | 0.004696 |
| test_time_generator_v6.test | RUN | 0.262974 | 0.751501 | 0.983706 | 0.001964 | 0.002222 | 0.002103 |
| test_time_generator_v6_2.test | RUN | 0.259116 | 0.700648 | 0.942491 | 0.001610 | 0.002209 | 0.002242 |
| test_time_generator_v6_3.test | RUN | 0.288327 | 0.738245 | 1.022999 | 0.004396 | 0.003798 | 0.005169 |
| test_time_generator_v7.test | RUN | 0.249819 | 0.738360 | 0.917414 | 0.001816 | 0.001814 | 0.002020 |
| test_time_generator_v7_2.test | RUN | 0.232868 | 0.663583 | 0.877275 | 0.001623 | 0.001945 | 0.001792 |
| test_time_generator_v7_3.test | RUN | 0.246983 | 0.832673 | 0.895421 | 0.002230 | 0.002646 | 0.002467 |
| test_serialization.test | RUN | 0.433356 | 1.292562 | 1.516352 | 0.001900 | 0.001695 | 0.002024 |
| test_tagging.test | RUN | 0.244875 | 0.804487 | 0.839592 | 0.001594 | 0.001814 | 0.001956 |
| test_uuid_class.test | RUN | 0.247155 | 0.710961 | 0.974396 | 0.001586 | 0.001572 | 0.001628 |
| test_uuid_in_map.test | RUN | 0.285543 | 0.819587 | 1.039881 | 0.001788 | 0.001893 | 0.001494 |
| test_hash.test | RUN | 0.281683 | 0.735085 | 0.928081 | 0.001710 | 0.001734 | 0.001879 |
| test_hash_value.test | RUN | 0.200401 | 0.492204 | 0.689661 | 0.004764 | 0.004820 | 0.004916 |
| test_std_unordered.test | RUN | 0.254475 | 0.831006 | 0.955951 | 0.001874 | 0.001960 | 0.001821 |
| test_boost_unordered.test | RUN | 0.373048 | 1.069088 | 1.223782 | 0.001576 | 0.001572 | 0.001835 |
| test_detail_md5.test | RUN | 0.176248 | 0.512716 | 0.675236 | 0.001873 | 0.001757 | 0.001966 |
| test_detail_sha1.test | RUN | 0.164622 | 0.663328 | 0.647984 | 0.010177 | 0.009346 | 0.008361 |
| test_detail_endian.test | RUN | 0.130682 | 0.383554 | 0.426979 | 0.001550 | 0.001797 | 0.001778 |
| test_detail_chacha20.test | RUN | 0.140579 | 0.463048 | 0.455858 | 0.001519 | 0.001565 | 0.001748 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.124595 | 0.269855 | 0.354503 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.124943 | 0.262973 | 0.355397 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.210242 | 0.521656 | 0.706299 | 0.001710 | 0.001763 | 0.001549 |
| test_bench_random.test | RUN | 0.236501 | 0.677691 | 0.897067 | 0.005695 | 0.006097 | 0.005674 |
| test_entropy_error.test | RUN | 0.120026 | 0.310856 | 0.418232 | 0.001668 | 0.001755 | 0.001539 |
| test_detail_random_provider.test | RUN | 0.224471 | 0.533154 | 0.801680 | 0.001671 | 0.001818 | 0.001664 |
| test_constants.test | RUN | 0.180039 | 0.471301 | 0.658349 | 0.001502 | 0.001870 | 0.001814 |
| test_uuid_cx.test | COMPILE | 0.100936 | 0.238039 | 0.338289 | — | — | — |
| test_uuid_cx2.test | RUN | 0.191957 | 0.534874 | 0.664317 | 0.001725 | 0.001727 | 0.001872 |
| test_uuid_cx3.test | RUN | 0.167535 | 0.445249 | 0.614390 | 0.001256 | 0.001581 | 0.001510 |
| test_uuid_cx3_no_simd.test | RUN | 0.157799 | 0.419202 | 0.557542 | 0.001766 | 0.001507 | 0.001645 |
| test_hash_value_cx.test | RUN | 0.157819 | 0.399889 | 0.529319 | 0.001282 | 0.001702 | 0.001309 |
| test_string_generator_cx.test | RUN | 0.175218 | 0.499297 | 0.629641 | 0.001659 | 0.001418 | 0.001870 |
| test_string_generator_cx2.test | RUN | 0.223566 | 0.605368 | 0.714779 | 0.001627 | 0.002130 | 0.001498 |
| test_constants_cx.test | RUN | 0.151164 | 0.336305 | 0.535945 | 0.001698 | 0.001407 | 0.001493 |
| test_from_chars_cx.test | RUN | 0.190712 | 0.665531 | 0.690846 | 0.001523 | 0.001956 | 0.001392 |
| test_from_chars_cx2.test | RUN | 0.202306 | 0.799698 | 0.748025 | 0.001805 | 0.001861 | 0.001753 |
| test_to_chars_cx.test | RUN | 0.202923 | 0.750325 | 0.829033 | 0.001686 | 0.001980 | 0.001348 |
| test_uuid_from_string_cx.test | RUN | 0.206521 | 0.739143 | 0.781031 | 0.001305 | 0.001394 | 0.001241 |
| quick.test | RUN | 0.228993 | 0.588227 | 0.664740 | 0.001368 | 0.001345 | 0.001702 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.997× | 1.000×, 0.994× | 0.984× |
| clang | 0.989× | 0.969×, 1.009× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001095s | 0.001158s | 0.001139s | byte equality observed |
| test_alignment.test | 10 | 0.001129s | 0.001120s | 0.001153s | byte equality observed |
| test_alignment_2.test | 10 | 0.001124s | 0.001137s | 0.001116s | byte equality observed |
| test_attribute_packed.test | 8 | 0.001135s | 0.001113s | 0.001120s | byte equality observed |
| test_bench_random.test | 4 | 0.005157s | 0.005256s | 0.005101s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001144s | 0.001174s | 0.001166s | byte equality observed |
| test_comparison.test | 10 | 0.001164s | 0.001173s | 0.001162s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001164s | 0.001171s | 0.001148s | byte equality observed |
| test_constants.test | 10 | 0.001151s | 0.001148s | 0.001139s | byte equality observed |
| test_constants_cx.test | 10 | 0.001112s | 0.001086s | 0.001114s | byte equality observed |
| test_data.test | 10 | 0.001140s | 0.001115s | 0.001130s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001137s | 0.001116s | 0.001144s | byte equality observed |
| test_detail_endian.test | 10 | 0.001132s | 0.001139s | 0.001103s | byte equality observed |
| test_detail_md5.test | 10 | 0.001159s | 0.001130s | 0.001144s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001133s | 0.001127s | 0.001105s | byte equality observed |
| test_detail_sha1.test | 3 | 0.008694s | 0.008056s | 0.007363s | byte equality observed |
| test_entropy_error.test | 10 | 0.001141s | 0.001071s | 0.001135s | byte equality observed |
| test_from_chars.test | 10 | 0.001111s | 0.001109s | 0.001125s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001120s | 0.001138s | 0.001126s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001126s | 0.001133s | 0.001114s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001055s | 0.001140s | 0.001134s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001136s | 0.001153s | 0.001127s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001132s | 0.001144s | 0.001092s | byte equality observed |
| test_hash.test | 10 | 0.001107s | 0.001146s | 0.001095s | byte equality observed |
| test_hash_value.test | 6 | 0.004184s | 0.004065s | 0.004061s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001138s | 0.001134s | 0.001124s | byte equality observed |
| test_include1.test | 10 | 0.000515s | 0.000521s | 0.001120s | byte equality observed |
| test_io.test | 10 | 0.001206s | 0.001199s | 0.001204s | byte equality observed |
| test_io_2.test | 10 | 0.001280s | 0.001266s | 0.001251s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001284s | 0.001270s | 0.001235s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001194s | 0.001221s | 0.001224s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001152s | 0.001137s | 0.001152s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001170s | 0.001167s | 0.001164s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001168s | 0.001161s | 0.001168s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001172s | 0.001146s | 0.001167s | byte equality observed |
| test_namespaces.test | 10 | 0.001149s | 0.001143s | 0.001054s | byte equality observed |
| test_nil_generator.test | 10 | 0.001108s | 0.001124s | 0.001104s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001133s | 0.001126s | 0.001017s | byte equality observed |
| test_random_generator.test | 10 | 0.002018s | 0.001977s | 0.001965s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001148s | 0.001154s | 0.001119s | byte equality observed |
| test_serialization.test | 10 | 0.001254s | 0.001241s | 0.001238s | byte equality observed |
| test_std_unordered.test | 10 | 0.001215s | 0.001206s | 0.001180s | byte equality observed |
| test_string_generator.test | 10 | 0.001263s | 0.001251s | 0.001211s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001180s | 0.001153s | 0.001127s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001155s | 0.001160s | 0.001127s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001129s | 0.001138s | 0.001102s | byte equality observed |
| test_tagging.test | 10 | 0.001160s | 0.001159s | 0.001140s | byte equality observed |
| test_time_generator.test | 10 | 0.001163s | 0.001152s | 0.001167s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001561s | 0.001663s | 0.001651s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001408s | 0.001430s | 0.001418s | byte equality observed |
| test_time_generator_v1_3.test | 6 | 0.003662s | 0.003556s | 0.003744s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001605s | 0.001673s | 0.001670s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001388s | 0.001352s | 0.001434s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.003797s | 0.003465s | 0.003801s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001400s | 0.001446s | 0.001463s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001247s | 0.001204s | 0.001217s | byte equality observed |
| test_time_generator_v7_3.test | 10 | 0.001826s | 0.001842s | 0.001796s | byte equality observed |
| test_to_chars.test | 10 | 0.001221s | 0.001246s | 0.001213s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001135s | 0.001159s | 0.001148s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001155s | 0.001164s | 0.001169s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001155s | 0.001154s | 0.001145s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001156s | 0.001152s | 0.001137s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001216s | 0.001195s | 0.001197s | byte equality observed |
| test_uuid.test | 10 | 0.001141s | 0.001120s | 0.001128s | byte equality observed |
| test_uuid_2.test | 10 | 0.001147s | 0.001123s | 0.001155s | byte equality observed |
| test_uuid_3.test | 10 | 0.001134s | 0.001093s | 0.001116s | byte equality observed |
| test_uuid_class.test | 10 | 0.001133s | 0.001112s | 0.001066s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001134s | 0.001128s | 0.001105s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001131s | 0.001140s | 0.001119s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001116s | 0.001113s | 0.001119s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001118s | 0.001135s | 0.001087s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001140s | 0.001145s | 0.001171s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001399s | 0.001392s | 0.001470s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001187s | 0.001219s | 0.001228s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001138s | 0.001145s | 0.001098s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001127s | 0.001139s | 0.001127s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001134s | 0.001138s | 0.001129s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50959888631).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
