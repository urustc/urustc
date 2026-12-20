# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.455490 | 0.948203 | 1.480112 | 0.000812 | 0.000718 | 0.001642 |
| test_uuid.test | RUN | 0.290031 | 0.771848 | 1.075570 | 0.001812 | 0.001684 | 0.001796 |
| test_uuid_no_simd.test | RUN | 0.271156 | 0.728132 | 0.916289 | 0.001809 | 0.001414 | 0.001612 |
| test_uuid_2.test | RUN | 0.199236 | 0.551572 | 0.701622 | 0.001859 | 0.001564 | 0.001397 |
| test_uuid_3.test | RUN | 0.159429 | 0.398381 | 0.584811 | 0.001810 | 0.001778 | 0.001578 |
| test_alignment.test | RUN | 0.158324 | 0.352211 | 0.485979 | 0.001814 | 0.001618 | 0.001918 |
| test_alignment_2.test | RUN | 0.149641 | 0.342334 | 0.520332 | 0.001503 | 0.001452 | 0.001415 |
| test_attribute_packed.test | RUN | 0.149117 | 0.341435 | 0.525039 | 0.001755 | 0.001638 | 0.001953 |
| test_pragma_pack.test | RUN | 0.159213 | 0.349084 | 0.482955 | 0.001876 | 0.001846 | 0.001428 |
| test_data.test | RUN | 0.179056 | 0.633066 | 0.692251 | 0.001684 | 0.001811 | 0.001786 |
| test_comparison.test | RUN | 0.251402 | 0.746605 | 0.992686 | 0.001809 | 0.001756 | 0.001573 |
| test_comparison_no_simd.test | RUN | 0.243583 | 0.831061 | 0.860418 | 0.001722 | 0.001601 | 0.001575 |
| test_io.test | RUN | 0.333475 | 1.362237 | 1.385845 | 0.001886 | 0.001826 | 0.001918 |
| test_io_no_simd.test | RUN | 0.332534 | 1.349371 | 1.322704 | 0.001592 | 0.001828 | 0.002016 |
| test_io_2.test | RUN | 0.250764 | 1.400162 | 1.005458 | 0.001668 | 0.001725 | 0.001825 |
| test_io_2_no_simd.test | RUN | 0.229432 | 1.327390 | 0.876819 | 0.001971 | 0.001822 | 0.001717 |
| test_to_chars.test | RUN | 0.225592 | 0.899848 | 0.911421 | 0.001842 | 0.001886 | 0.001952 |
| test_to_chars_no_simd.test | RUN | 0.221123 | 0.901641 | 0.881041 | 0.001606 | 0.001586 | 0.001866 |
| test_to_chars_2.test | RUN | 0.282501 | 1.609794 | 1.087119 | 0.001831 | 0.001447 | 0.001678 |
| test_to_chars_2_no_simd.test | RUN | 0.296817 | 1.720105 | 0.967370 | 0.001566 | 0.001534 | 0.001584 |
| test_to_chars_3.test | RUN | 0.190084 | 0.594182 | 0.693150 | 0.001613 | 0.001718 | 0.001687 |
| test_from_chars.test | RUN | 0.211193 | 0.836152 | 0.752277 | 0.001791 | 0.001669 | 0.001849 |
| test_from_chars_no_simd.test | RUN | 0.172788 | 0.668785 | 0.650327 | 0.001446 | 0.001637 | 0.001400 |
| test_from_chars_2.test | RUN | 0.201172 | 0.783870 | 0.766238 | 0.001514 | 0.001570 | 0.001809 |
| test_from_chars_2_no_simd.test | RUN | 0.164623 | 0.612030 | 0.594086 | 0.001659 | 0.001771 | 0.001497 |
| test_uuid_from_string.test | RUN | 0.238102 | 0.866131 | 0.911960 | 0.001394 | 0.001707 | 0.001597 |
| test_uuid_from_string_2.test | RUN | 0.214403 | 0.802646 | 0.785528 | 0.001679 | 0.001836 | 0.001829 |
| test_uuid_from_string_3.test | RUN | 0.217828 | 0.766348 | 0.776104 | 0.001788 | 0.001825 | 0.001645 |
| test_uuid_clock.test | RUN | 0.139091 | 0.338774 | 0.495074 | 0.001764 | 0.001707 | 0.001526 |
| test_nil_generator.test | RUN | 0.162604 | 0.385334 | 0.570750 | 0.001660 | 0.001462 | 0.001802 |
| test_string_generator.test | RUN | 0.199477 | 0.634138 | 0.793364 | 0.001798 | 0.001936 | 0.001898 |
| test_string_generator_2.test | RUN | 0.217677 | 0.895280 | 0.855165 | 0.001604 | 0.001623 | 0.001826 |
| test_random_generator.test | RUN | 0.349138 | 1.722245 | 1.292878 | 0.002464 | 0.002563 | 0.002740 |
| test_random_generator_2.test | RUN | 0.244346 | 0.676844 | 0.849171 | 0.001363 | 0.001837 | 0.001625 |
| test_name_generator.test | RUN | 0.222538 | 2.185782 | 0.941739 | 0.001738 | 0.001756 | 0.001424 |
| test_namespaces.test | RUN | 0.176600 | 0.477861 | 0.647740 | 0.001420 | 0.001708 | 0.001597 |
| test_name_generator_md5.test | RUN | 0.232910 | 1.042916 | 0.901755 | 0.001808 | 0.001829 | 0.001792 |
| test_name_generator_sha1.test | RUN | 0.222074 | 3.236564 | 0.874262 | 0.001732 | 0.001650 | 0.001621 |
| test_time_generator.test | RUN | 0.235821 | 0.662827 | 0.895508 | 0.001574 | 0.001707 | 0.001618 |
| test_time_generator_v1.test | RUN | 0.268817 | 0.735150 | 0.984798 | 0.002040 | 0.002345 | 0.002395 |
| test_time_generator_v1_2.test | RUN | 0.258842 | 0.649906 | 0.904815 | 0.002016 | 0.002006 | 0.002144 |
| test_time_generator_v1_3.test | RUN | 0.283698 | 0.723048 | 1.019188 | 0.003822 | 0.004228 | 0.004388 |
| test_time_generator_v6.test | RUN | 0.264389 | 0.716225 | 0.989290 | 0.002036 | 0.002208 | 0.002124 |
| test_time_generator_v6_2.test | RUN | 0.266884 | 0.697044 | 0.952249 | 0.001784 | 0.002088 | 0.001930 |
| test_time_generator_v6_3.test | RUN | 0.290068 | 0.712442 | 1.023576 | 0.004645 | 0.003936 | 0.005270 |
| test_time_generator_v7.test | RUN | 0.249872 | 0.713549 | 0.934939 | 0.001549 | 0.001960 | 0.002144 |
| test_time_generator_v7_2.test | RUN | 0.244305 | 0.642967 | 0.881100 | 0.001591 | 0.001897 | 0.001673 |
| test_time_generator_v7_3.test | RUN | 0.239322 | 0.806558 | 0.895326 | 0.002311 | 0.002545 | 0.002493 |
| test_serialization.test | RUN | 0.438729 | 1.226897 | 1.552884 | 0.001934 | 0.001726 | 0.001918 |
| test_tagging.test | RUN | 0.247262 | 0.792014 | 0.895843 | 0.001671 | 0.001721 | 0.001857 |
| test_uuid_class.test | RUN | 0.247768 | 0.692796 | 0.895339 | 0.001704 | 0.001626 | 0.001720 |
| test_uuid_in_map.test | RUN | 0.280063 | 0.817719 | 1.027546 | 0.001675 | 0.001859 | 0.001890 |
| test_hash.test | RUN | 0.277664 | 0.709881 | 0.940975 | 0.001854 | 0.001794 | 0.001877 |
| test_hash_value.test | RUN | 0.199094 | 0.497107 | 0.714294 | 0.004933 | 0.004770 | 0.004822 |
| test_std_unordered.test | RUN | 0.260367 | 0.805727 | 0.945047 | 0.001744 | 0.001893 | 0.001926 |
| test_boost_unordered.test | RUN | 0.371877 | 1.039668 | 1.206360 | 0.001571 | 0.001736 | 0.001745 |
| test_detail_md5.test | RUN | 0.171821 | 0.505881 | 0.668540 | 0.001672 | 0.001695 | 0.001792 |
| test_detail_sha1.test | RUN | 0.164852 | 0.641389 | 0.594157 | 0.009904 | 0.008723 | 0.008896 |
| test_detail_endian.test | RUN | 0.134314 | 0.380395 | 0.437750 | 0.001460 | 0.001701 | 0.001608 |
| test_detail_chacha20.test | RUN | 0.144768 | 0.459060 | 0.461227 | 0.001751 | 0.001431 | 0.001801 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.127560 | 0.272719 | 0.348542 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.126122 | 0.257473 | 0.396983 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.212084 | 0.513583 | 0.716976 | 0.001782 | 0.001768 | 0.001898 |
| test_bench_random.test | RUN | 0.238102 | 0.610586 | 0.886239 | 0.005530 | 0.005785 | 0.005463 |
| test_entropy_error.test | RUN | 0.124630 | 0.304723 | 0.421463 | 0.001482 | 0.001719 | 0.001451 |
| test_detail_random_provider.test | RUN | 0.230895 | 0.518571 | 0.801761 | 0.001426 | 0.001504 | 0.001706 |
| test_constants.test | RUN | 0.179943 | 0.478928 | 0.662749 | 0.001639 | 0.001836 | 0.001405 |
| test_uuid_cx.test | COMPILE | 0.103659 | 0.218541 | 0.341640 | — | — | — |
| test_uuid_cx2.test | RUN | 0.191938 | 0.550141 | 0.710507 | 0.001629 | 0.001741 | 0.001746 |
| test_uuid_cx3.test | RUN | 0.171381 | 0.418909 | 0.600177 | 0.001438 | 0.001684 | 0.001738 |
| test_uuid_cx3_no_simd.test | RUN | 0.157092 | 0.402877 | 0.567213 | 0.001288 | 0.001281 | 0.001790 |
| test_hash_value_cx.test | RUN | 0.159095 | 0.393506 | 0.577229 | 0.001773 | 0.001732 | 0.001452 |
| test_string_generator_cx.test | RUN | 0.173866 | 0.478717 | 0.600455 | 0.001646 | 0.001610 | 0.001811 |
| test_string_generator_cx2.test | RUN | 0.225101 | 0.591705 | 0.746817 | 0.001606 | 0.001734 | 0.001553 |
| test_constants_cx.test | RUN | 0.153991 | 0.328606 | 0.489740 | 0.001649 | 0.001762 | 0.001829 |
| test_from_chars_cx.test | RUN | 0.192941 | 0.640933 | 0.710066 | 0.001565 | 0.001768 | 0.001318 |
| test_from_chars_cx2.test | RUN | 0.205178 | 0.780231 | 0.713182 | 0.001594 | 0.001403 | 0.001756 |
| test_to_chars_cx.test | RUN | 0.206749 | 0.726490 | 0.723040 | 0.001692 | 0.001780 | 0.001910 |
| test_uuid_from_string_cx.test | RUN | 0.214081 | 0.729765 | 0.729730 | 0.001420 | 0.001288 | 0.001360 |
| quick.test | RUN | 0.219398 | 0.551437 | 0.728847 | 0.001220 | 0.001233 | 0.001285 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 1.016×, 0.997× | 0.982× |
| clang | 1.001× | 1.008×, 0.994× | 0.977× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001109s | 0.001124s | 0.001115s | byte equality observed |
| test_alignment.test | 10 | 0.001128s | 0.001115s | 0.001129s | byte equality observed |
| test_alignment_2.test | 10 | 0.001136s | 0.001143s | 0.001128s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001119s | 0.001159s | 0.001131s | byte equality observed |
| test_bench_random.test | 4 | 0.005144s | 0.005161s | 0.005186s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001186s | 0.001214s | 0.001197s | byte equality observed |
| test_comparison.test | 10 | 0.001164s | 0.001179s | 0.001196s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001172s | 0.001182s | 0.001169s | byte equality observed |
| test_constants.test | 10 | 0.001139s | 0.001147s | 0.001123s | byte equality observed |
| test_constants_cx.test | 10 | 0.001113s | 0.001129s | 0.001106s | byte equality observed |
| test_data.test | 10 | 0.001127s | 0.001143s | 0.001142s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001113s | 0.001138s | 0.001129s | byte equality observed |
| test_detail_endian.test | 10 | 0.001133s | 0.001120s | 0.001139s | byte equality observed |
| test_detail_md5.test | 10 | 0.001133s | 0.001161s | 0.001128s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001147s | 0.001122s | 0.001141s | byte equality observed |
| test_detail_sha1.test | 3 | 0.008670s | 0.008493s | 0.007562s | byte equality observed |
| test_entropy_error.test | 10 | 0.001119s | 0.001122s | 0.001119s | byte equality observed |
| test_from_chars.test | 10 | 0.001116s | 0.001094s | 0.001141s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001123s | 0.001103s | 0.001117s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001118s | 0.001145s | 0.001149s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001108s | 0.001138s | 0.001136s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001135s | 0.001129s | 0.001117s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001127s | 0.001158s | 0.001108s | byte equality observed |
| test_hash.test | 10 | 0.001147s | 0.001163s | 0.001137s | byte equality observed |
| test_hash_value.test | 6 | 0.004203s | 0.004067s | 0.003988s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001113s | 0.001141s | 0.001136s | byte equality observed |
| test_include1.test | 10 | 0.000510s | 0.000516s | 0.001092s | byte equality observed |
| test_io.test | 10 | 0.001212s | 0.001214s | 0.001197s | byte equality observed |
| test_io_2.test | 10 | 0.001249s | 0.001264s | 0.001252s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001254s | 0.001273s | 0.001267s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001201s | 0.001232s | 0.001207s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001138s | 0.001143s | 0.001120s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001154s | 0.001177s | 0.001153s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001165s | 0.001163s | 0.001147s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001171s | 0.001190s | 0.001165s | byte equality observed |
| test_namespaces.test | 10 | 0.001152s | 0.001150s | 0.001137s | byte equality observed |
| test_nil_generator.test | 10 | 0.001115s | 0.001141s | 0.001118s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001132s | 0.001116s | 0.001112s | byte equality observed |
| test_random_generator.test | 9 | 0.001975s | 0.001979s | 0.001980s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001139s | 0.001141s | 0.001125s | byte equality observed |
| test_serialization.test | 10 | 0.001259s | 0.001261s | 0.001232s | byte equality observed |
| test_std_unordered.test | 10 | 0.001193s | 0.001206s | 0.001206s | byte equality observed |
| test_string_generator.test | 10 | 0.001224s | 0.001239s | 0.001220s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001167s | 0.001158s | 0.001152s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001128s | 0.001132s | 0.001125s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001128s | 0.001143s | 0.001133s | byte equality observed |
| test_tagging.test | 10 | 0.001148s | 0.001134s | 0.001160s | byte equality observed |
| test_time_generator.test | 10 | 0.001151s | 0.001132s | 0.001148s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001571s | 0.001645s | 0.001659s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001405s | 0.001436s | 0.001417s | byte equality observed |
| test_time_generator_v1_3.test | 6 | 0.003696s | 0.003463s | 0.003691s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001590s | 0.001693s | 0.001674s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001386s | 0.001421s | 0.001434s | byte equality observed |
| test_time_generator_v6_3.test | 6 | 0.003775s | 0.003661s | 0.003738s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001418s | 0.001445s | 0.001484s | byte equality observed |
| test_time_generator_v7_2.test | 7 | 0.001216s | 0.001229s | 0.001196s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.001787s | 0.001802s | 0.001769s | byte equality observed |
| test_to_chars.test | 10 | 0.001212s | 0.001172s | 0.001216s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001148s | 0.001150s | 0.001144s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001154s | 0.001167s | 0.001171s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001129s | 0.001145s | 0.001151s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001141s | 0.001157s | 0.001137s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001208s | 0.001210s | 0.001211s | byte equality observed |
| test_uuid.test | 10 | 0.001123s | 0.001132s | 0.001135s | byte equality observed |
| test_uuid_2.test | 10 | 0.001142s | 0.001131s | 0.001138s | byte equality observed |
| test_uuid_3.test | 10 | 0.001125s | 0.001120s | 0.001123s | byte equality observed |
| test_uuid_class.test | 10 | 0.001143s | 0.001160s | 0.001126s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001123s | 0.001141s | 0.001136s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001137s | 0.001139s | 0.001119s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001127s | 0.001114s | 0.001103s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001126s | 0.001137s | 0.001111s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001136s | 0.001133s | 0.001164s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001382s | 0.001373s | 0.001443s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001246s | 0.001217s | 0.001224s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001140s | 0.001113s | 0.001126s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001145s | 0.001136s | 0.001148s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001130s | 0.001135s | 0.001130s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50676103268).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
