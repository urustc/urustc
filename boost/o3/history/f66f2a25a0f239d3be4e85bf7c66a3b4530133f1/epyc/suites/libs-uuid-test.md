# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.439127 | 0.957677 | 1.448441 | 0.000652 | 0.000793 | 0.001631 |
| test_uuid.test | RUN | 0.259226 | 0.769120 | 0.998546 | 0.001893 | 0.001475 | 0.001654 |
| test_uuid_no_simd.test | RUN | 0.261159 | 0.769335 | 0.909266 | 0.001718 | 0.001670 | 0.001383 |
| test_uuid_2.test | RUN | 0.185486 | 0.543780 | 0.630254 | 0.001666 | 0.001898 | 0.001481 |
| test_uuid_3.test | RUN | 0.153359 | 0.387285 | 0.554320 | 0.001661 | 0.001849 | 0.001467 |
| test_alignment.test | RUN | 0.144356 | 0.345333 | 0.472018 | 0.001757 | 0.001744 | 0.001730 |
| test_alignment_2.test | RUN | 0.148400 | 0.357553 | 0.472291 | 0.001484 | 0.001803 | 0.001360 |
| test_attribute_packed.test | RUN | 0.143110 | 0.353650 | 0.504840 | 0.001834 | 0.001866 | 0.001588 |
| test_pragma_pack.test | RUN | 0.148163 | 0.355125 | 0.504535 | 0.001850 | 0.001866 | 0.001358 |
| test_data.test | RUN | 0.170507 | 0.642464 | 0.673773 | 0.001816 | 0.001868 | 0.001713 |
| test_comparison.test | RUN | 0.248906 | 0.736241 | 0.894678 | 0.001732 | 0.001877 | 0.001486 |
| test_comparison_no_simd.test | RUN | 0.245877 | 0.830727 | 0.862240 | 0.001547 | 0.001696 | 0.001410 |
| test_io.test | RUN | 0.297184 | 1.400182 | 1.383474 | 0.001830 | 0.001867 | 0.001898 |
| test_io_no_simd.test | RUN | 0.291145 | 1.380705 | 1.288342 | 0.001562 | 0.001836 | 0.001696 |
| test_io_2.test | RUN | 0.230817 | 1.413952 | 0.982077 | 0.001578 | 0.001624 | 0.001608 |
| test_io_2_no_simd.test | RUN | 0.217057 | 1.333693 | 0.845905 | 0.001801 | 0.001976 | 0.001822 |
| test_to_chars.test | RUN | 0.215406 | 0.895565 | 0.893605 | 0.001844 | 0.001914 | 0.001633 |
| test_to_chars_no_simd.test | RUN | 0.211699 | 0.913312 | 0.836062 | 0.001734 | 0.001862 | 0.001743 |
| test_to_chars_2.test | RUN | 0.248498 | 1.614812 | 1.038431 | 0.001574 | 0.001679 | 0.001742 |
| test_to_chars_2_no_simd.test | RUN | 0.258985 | 1.756287 | 0.956610 | 0.001585 | 0.001534 | 0.001722 |
| test_to_chars_3.test | RUN | 0.181002 | 0.597794 | 0.623724 | 0.001695 | 0.001642 | 0.001587 |
| test_from_chars.test | RUN | 0.192959 | 0.856632 | 0.741444 | 0.001640 | 0.001862 | 0.001640 |
| test_from_chars_no_simd.test | RUN | 0.159755 | 0.674183 | 0.593422 | 0.001562 | 0.001734 | 0.001475 |
| test_from_chars_2.test | RUN | 0.188214 | 0.810721 | 0.725899 | 0.001603 | 0.001600 | 0.001628 |
| test_from_chars_2_no_simd.test | RUN | 0.158610 | 0.611180 | 0.592559 | 0.001554 | 0.001841 | 0.001608 |
| test_uuid_from_string.test | RUN | 0.230398 | 0.886681 | 0.866018 | 0.001410 | 0.001882 | 0.001268 |
| test_uuid_from_string_2.test | RUN | 0.202050 | 0.810530 | 0.746435 | 0.002018 | 0.002171 | 0.001820 |
| test_uuid_from_string_3.test | RUN | 0.204860 | 0.805339 | 0.778732 | 0.001566 | 0.002004 | 0.001850 |
| test_uuid_clock.test | RUN | 0.132487 | 0.326046 | 0.477631 | 0.001386 | 0.001912 | 0.001539 |
| test_nil_generator.test | RUN | 0.155733 | 0.390023 | 0.528255 | 0.001671 | 0.001777 | 0.001729 |
| test_string_generator.test | RUN | 0.195322 | 0.641090 | 0.755171 | 0.001539 | 0.002008 | 0.001654 |
| test_string_generator_2.test | RUN | 0.236307 | 0.890734 | 0.838818 | 0.001484 | 0.001695 | 0.001723 |
| test_random_generator.test | RUN | 0.333087 | 1.746866 | 1.248535 | 0.002560 | 0.002788 | 0.002662 |
| test_random_generator_2.test | RUN | 0.241316 | 0.675110 | 0.861211 | 0.001597 | 0.001832 | 0.001712 |
| test_name_generator.test | RUN | 0.208653 | 2.286733 | 0.899476 | 0.001463 | 0.001880 | 0.001579 |
| test_namespaces.test | RUN | 0.174446 | 0.476820 | 0.601998 | 0.001501 | 0.001891 | 0.001542 |
| test_name_generator_md5.test | RUN | 0.213803 | 1.055819 | 0.874014 | 0.001640 | 0.001818 | 0.001665 |
| test_name_generator_sha1.test | RUN | 0.207654 | 3.315851 | 0.848955 | 0.001552 | 0.001952 | 0.001840 |
| test_time_generator.test | RUN | 0.231639 | 0.682906 | 0.825283 | 0.001447 | 0.001905 | 0.001874 |
| test_time_generator_v1.test | RUN | 0.253571 | 0.734841 | 0.947727 | 0.002006 | 0.002378 | 0.002393 |
| test_time_generator_v1_2.test | RUN | 0.253432 | 0.692682 | 0.866262 | 0.001906 | 0.002142 | 0.001933 |
| test_time_generator_v1_3.test | RUN | 0.271869 | 0.754907 | 0.970251 | 0.004254 | 0.004558 | 0.004443 |
| test_time_generator_v6.test | RUN | 0.255762 | 0.737541 | 0.962031 | 0.002026 | 0.002295 | 0.002062 |
| test_time_generator_v6_2.test | RUN | 0.260235 | 0.709499 | 0.919408 | 0.001776 | 0.002140 | 0.001836 |
| test_time_generator_v6_3.test | RUN | 0.277274 | 0.749094 | 0.982686 | 0.003792 | 0.004330 | 0.004588 |
| test_time_generator_v7.test | RUN | 0.245376 | 0.747366 | 0.897266 | 0.001863 | 0.002026 | 0.001776 |
| test_time_generator_v7_2.test | RUN | 0.231406 | 0.652955 | 0.853305 | 0.001580 | 0.001837 | 0.001671 |
| test_time_generator_v7_3.test | RUN | 0.234300 | 0.837111 | 0.866372 | 0.002268 | 0.002595 | 0.002321 |
| test_serialization.test | RUN | 0.425221 | 1.247202 | 1.467474 | 0.001979 | 0.001700 | 0.001718 |
| test_tagging.test | RUN | 0.239572 | 0.793509 | 0.872792 | 0.001796 | 0.001588 | 0.001496 |
| test_uuid_class.test | RUN | 0.245363 | 0.715055 | 0.869389 | 0.001286 | 0.001497 | 0.001590 |
| test_uuid_in_map.test | RUN | 0.272385 | 0.805628 | 0.997296 | 0.001520 | 0.001997 | 0.001750 |
| test_hash.test | RUN | 0.273186 | 0.736924 | 0.913677 | 0.001809 | 0.001766 | 0.001734 |
| test_hash_value.test | RUN | 0.194980 | 0.511970 | 0.659613 | 0.004316 | 0.004859 | 0.004634 |
| test_std_unordered.test | RUN | 0.249789 | 0.801616 | 0.933927 | 0.001668 | 0.001901 | 0.001559 |
| test_boost_unordered.test | RUN | 0.354934 | 1.060402 | 1.197320 | 0.001656 | 0.001722 | 0.001576 |
| test_detail_md5.test | RUN | 0.169646 | 0.505372 | 0.663092 | 0.001542 | 0.001810 | 0.001571 |
| test_detail_sha1.test | RUN | 0.154925 | 0.650130 | 0.613209 | 0.009761 | 0.009333 | 0.008036 |
| test_detail_endian.test | RUN | 0.124317 | 0.374000 | 0.452080 | 0.001542 | 0.001819 | 0.001366 |
| test_detail_chacha20.test | RUN | 0.135716 | 0.458765 | 0.469566 | 0.001775 | 0.001646 | 0.001659 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.116208 | 0.264660 | 0.377803 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.116841 | 0.267074 | 0.382996 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.207737 | 0.524030 | 0.696056 | 0.001688 | 0.001900 | 0.001640 |
| test_bench_random.test | RUN | 0.233447 | 0.675454 | 0.870050 | 0.005645 | 0.005790 | 0.005555 |
| test_entropy_error.test | RUN | 0.120224 | 0.301056 | 0.394502 | 0.001536 | 0.001763 | 0.001745 |
| test_detail_random_provider.test | RUN | 0.223696 | 0.534796 | 0.750713 | 0.001511 | 0.001736 | 0.001522 |
| test_constants.test | RUN | 0.175356 | 0.504752 | 0.593566 | 0.001453 | 0.001736 | 0.001281 |
| test_uuid_cx.test | COMPILE | 0.104076 | 0.224333 | 0.319902 | — | — | — |
| test_uuid_cx2.test | RUN | 0.182964 | 0.550415 | 0.642048 | 0.001569 | 0.001609 | 0.001616 |
| test_uuid_cx3.test | RUN | 0.162858 | 0.432971 | 0.619206 | 0.001294 | 0.001746 | 0.001500 |
| test_uuid_cx3_no_simd.test | RUN | 0.147534 | 0.407925 | 0.501651 | 0.001292 | 0.001642 | 0.001804 |
| test_hash_value_cx.test | RUN | 0.153629 | 0.398873 | 0.557461 | 0.001701 | 0.001831 | 0.001356 |
| test_string_generator_cx.test | RUN | 0.173972 | 0.478265 | 0.603194 | 0.001641 | 0.001578 | 0.001652 |
| test_string_generator_cx2.test | RUN | 0.212748 | 0.589304 | 0.698685 | 0.001590 | 0.001731 | 0.001529 |
| test_constants_cx.test | RUN | 0.149413 | 0.351243 | 0.524121 | 0.001558 | 0.001544 | 0.001568 |
| test_from_chars_cx.test | RUN | 0.176596 | 0.632966 | 0.671698 | 0.001483 | 0.001834 | 0.001645 |
| test_from_chars_cx2.test | RUN | 0.186818 | 0.794589 | 0.707677 | 0.001610 | 0.001341 | 0.001736 |
| test_to_chars_cx.test | RUN | 0.196764 | 0.736276 | 0.785404 | 0.001770 | 0.001600 | 0.001504 |
| test_uuid_from_string_cx.test | RUN | 0.197230 | 0.743311 | 0.640731 | 0.001354 | 0.001371 | 0.001085 |
| quick.test | RUN | 0.215671 | 0.577007 | 0.749536 | 0.001172 | 0.001305 | 0.001203 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.999× | 1.001×, 0.997× | 0.994× |
| clang | 0.999× | 1.001×, 0.996× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001113s | 0.001114s | 0.001105s | byte equality observed |
| test_alignment.test | 10 | 0.001113s | 0.001120s | 0.001132s | byte equality observed |
| test_alignment_2.test | 10 | 0.001107s | 0.001109s | 0.001123s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001120s | 0.001095s | 0.001094s | byte equality observed |
| test_bench_random.test | 4 | 0.005093s | 0.005080s | 0.005096s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001180s | 0.001193s | 0.001204s | byte equality observed |
| test_comparison.test | 10 | 0.001161s | 0.001173s | 0.001149s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001158s | 0.001138s | 0.001166s | byte equality observed |
| test_constants.test | 10 | 0.001119s | 0.001109s | 0.001096s | byte equality observed |
| test_constants_cx.test | 10 | 0.001083s | 0.001098s | 0.001089s | byte equality observed |
| test_data.test | 10 | 0.001099s | 0.001110s | 0.001116s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001114s | 0.001121s | 0.001131s | byte equality observed |
| test_detail_endian.test | 10 | 0.001105s | 0.001106s | 0.001112s | byte equality observed |
| test_detail_md5.test | 10 | 0.001129s | 0.001119s | 0.001128s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001117s | 0.001110s | 0.001119s | byte equality observed |
| test_detail_sha1.test | 3 | 0.008703s | 0.008396s | 0.007556s | byte equality observed |
| test_entropy_error.test | 10 | 0.001107s | 0.001109s | 0.001092s | byte equality observed |
| test_from_chars.test | 10 | 0.001103s | 0.001108s | 0.001123s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001099s | 0.001088s | 0.001136s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001105s | 0.001115s | 0.001106s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001115s | 0.001114s | 0.001116s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001110s | 0.001110s | 0.001139s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001109s | 0.001108s | 0.001119s | byte equality observed |
| test_hash.test | 10 | 0.001135s | 0.001120s | 0.001119s | byte equality observed |
| test_hash_value.test | 6 | 0.004164s | 0.004095s | 0.004046s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001099s | 0.001107s | 0.001121s | byte equality observed |
| test_include1.test | 10 | 0.000500s | 0.000514s | 0.001099s | byte equality observed |
| test_io.test | 10 | 0.001187s | 0.001206s | 0.001172s | byte equality observed |
| test_io_2.test | 10 | 0.001245s | 0.001236s | 0.001255s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001256s | 0.001229s | 0.001260s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001180s | 0.001228s | 0.001187s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001114s | 0.001100s | 0.001117s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001134s | 0.001161s | 0.001128s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001148s | 0.001144s | 0.001141s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001149s | 0.001175s | 0.001157s | byte equality observed |
| test_namespaces.test | 10 | 0.001145s | 0.001128s | 0.001118s | byte equality observed |
| test_nil_generator.test | 10 | 0.001105s | 0.001093s | 0.001111s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001108s | 0.001115s | 0.001127s | byte equality observed |
| test_random_generator.test | 9 | 0.001963s | 0.001959s | 0.001965s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001145s | 0.001133s | 0.001136s | byte equality observed |
| test_serialization.test | 10 | 0.001222s | 0.001232s | 0.001208s | byte equality observed |
| test_std_unordered.test | 10 | 0.001181s | 0.001200s | 0.001171s | byte equality observed |
| test_string_generator.test | 10 | 0.001213s | 0.001218s | 0.001224s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001139s | 0.001130s | 0.001125s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001132s | 0.001127s | 0.001111s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001132s | 0.001130s | 0.001127s | byte equality observed |
| test_tagging.test | 10 | 0.001138s | 0.001138s | 0.001127s | byte equality observed |
| test_time_generator.test | 10 | 0.001153s | 0.001139s | 0.001131s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001549s | 0.001664s | 0.001672s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001381s | 0.001393s | 0.001427s | byte equality observed |
| test_time_generator_v1_3.test | 6 | 0.003562s | 0.003488s | 0.003606s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001552s | 0.001632s | 0.001672s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001394s | 0.001396s | 0.001408s | byte equality observed |
| test_time_generator_v6_3.test | 6 | 0.003567s | 0.003557s | 0.003640s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001393s | 0.001403s | 0.001444s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001198s | 0.001183s | 0.001189s | byte equality observed |
| test_time_generator_v7_3.test | 10 | 0.001803s | 0.001791s | 0.001787s | byte equality observed |
| test_to_chars.test | 10 | 0.001211s | 0.001193s | 0.001198s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001146s | 0.001133s | 0.001155s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001144s | 0.001142s | 0.001173s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001139s | 0.001134s | 0.001142s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001128s | 0.001142s | 0.001129s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001192s | 0.001201s | 0.001193s | byte equality observed |
| test_uuid.test | 10 | 0.001115s | 0.001122s | 0.001115s | byte equality observed |
| test_uuid_2.test | 10 | 0.001140s | 0.001122s | 0.001141s | byte equality observed |
| test_uuid_3.test | 10 | 0.001112s | 0.001114s | 0.001104s | byte equality observed |
| test_uuid_class.test | 10 | 0.001142s | 0.001145s | 0.001144s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001107s | 0.001127s | 0.001104s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001124s | 0.001125s | 0.001136s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001121s | 0.001111s | 0.001115s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001103s | 0.001107s | 0.001105s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001113s | 0.001127s | 0.001114s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001407s | 0.001374s | 0.001417s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001204s | 0.001197s | 0.001200s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001116s | 0.001147s | 0.001137s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001135s | 0.001139s | 0.001139s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001125s | 0.001136s | 0.001107s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50464197108).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
