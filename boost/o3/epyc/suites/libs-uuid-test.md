# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.430229 | 0.955733 | 1.435640 | 0.000730 | 0.000724 | 0.001654 |
| test_uuid.test | RUN | 0.287936 | 0.754012 | 0.992622 | 0.001769 | 0.001758 | 0.001700 |
| test_uuid_no_simd.test | RUN | 0.265636 | 0.726362 | 0.915440 | 0.001642 | 0.001529 | 0.001460 |
| test_uuid_2.test | RUN | 0.189971 | 0.563061 | 0.627199 | 0.001387 | 0.001558 | 0.001601 |
| test_uuid_3.test | RUN | 0.163549 | 0.382724 | 0.559347 | 0.001794 | 0.001790 | 0.001304 |
| test_alignment.test | RUN | 0.153900 | 0.338591 | 0.472513 | 0.001720 | 0.001810 | 0.001658 |
| test_alignment_2.test | RUN | 0.136814 | 0.356548 | 0.468923 | 0.001544 | 0.001601 | 0.001716 |
| test_attribute_packed.test | RUN | 0.143169 | 0.350153 | 0.497897 | 0.001761 | 0.001774 | 0.001586 |
| test_pragma_pack.test | RUN | 0.154205 | 0.343602 | 0.499875 | 0.001598 | 0.001768 | 0.001548 |
| test_data.test | RUN | 0.172673 | 0.622166 | 0.673433 | 0.001581 | 0.001727 | 0.001699 |
| test_comparison.test | RUN | 0.244694 | 0.726694 | 0.945805 | 0.001913 | 0.001765 | 0.001515 |
| test_comparison_no_simd.test | RUN | 0.235057 | 0.824281 | 0.852124 | 0.001620 | 0.001604 | 0.001629 |
| test_io.test | RUN | 0.330476 | 1.370833 | 1.301259 | 0.001908 | 0.001810 | 0.001724 |
| test_io_no_simd.test | RUN | 0.327118 | 1.344824 | 1.272465 | 0.001640 | 0.001714 | 0.001660 |
| test_io_2.test | RUN | 0.239459 | 1.399043 | 0.966051 | 0.001454 | 0.001618 | 0.001670 |
| test_io_2_no_simd.test | RUN | 0.224486 | 1.322522 | 0.889378 | 0.001870 | 0.001844 | 0.001755 |
| test_to_chars.test | RUN | 0.224444 | 0.881131 | 0.900354 | 0.001898 | 0.001877 | 0.001676 |
| test_to_chars_no_simd.test | RUN | 0.216713 | 0.891237 | 0.879444 | 0.001806 | 0.001573 | 0.001688 |
| test_to_chars_2.test | RUN | 0.273578 | 1.605305 | 1.050504 | 0.001645 | 0.001487 | 0.001501 |
| test_to_chars_2_no_simd.test | RUN | 0.290337 | 1.709051 | 0.986051 | 0.001363 | 0.001545 | 0.001670 |
| test_to_chars_3.test | RUN | 0.178755 | 0.582947 | 0.674942 | 0.001723 | 0.001508 | 0.001528 |
| test_from_chars.test | RUN | 0.208975 | 0.834873 | 0.730362 | 0.001634 | 0.001664 | 0.001692 |
| test_from_chars_no_simd.test | RUN | 0.172148 | 0.668116 | 0.632073 | 0.001514 | 0.001577 | 0.001465 |
| test_from_chars_2.test | RUN | 0.197960 | 0.782114 | 0.738928 | 0.001520 | 0.001474 | 0.001557 |
| test_from_chars_2_no_simd.test | RUN | 0.160350 | 0.608618 | 0.565262 | 0.001698 | 0.001702 | 0.001584 |
| test_uuid_from_string.test | RUN | 0.235914 | 0.864073 | 0.850977 | 0.001541 | 0.001719 | 0.001488 |
| test_uuid_from_string_2.test | RUN | 0.212635 | 0.796669 | 0.754385 | 0.001908 | 0.001863 | 0.001584 |
| test_uuid_from_string_3.test | RUN | 0.212746 | 0.781164 | 0.776678 | 0.001690 | 0.001734 | 0.001757 |
| test_uuid_clock.test | RUN | 0.136681 | 0.339333 | 0.467190 | 0.001539 | 0.001794 | 0.001470 |
| test_nil_generator.test | RUN | 0.159323 | 0.389346 | 0.532885 | 0.001534 | 0.001800 | 0.001631 |
| test_string_generator.test | RUN | 0.195125 | 0.630980 | 0.754051 | 0.001857 | 0.001899 | 0.001677 |
| test_string_generator_2.test | RUN | 0.212566 | 0.894668 | 0.826798 | 0.001677 | 0.001588 | 0.001615 |
| test_random_generator.test | RUN | 0.351006 | 1.710004 | 1.235241 | 0.002536 | 0.002559 | 0.002504 |
| test_random_generator_2.test | RUN | 0.240274 | 0.673110 | 0.861943 | 0.001605 | 0.001791 | 0.001491 |
| test_name_generator.test | RUN | 0.219217 | 2.207193 | 0.916412 | 0.001574 | 0.001727 | 0.001232 |
| test_namespaces.test | RUN | 0.176203 | 0.477201 | 0.591479 | 0.001336 | 0.001754 | 0.001558 |
| test_name_generator_md5.test | RUN | 0.230680 | 1.048164 | 0.887345 | 0.001654 | 0.001780 | 0.001772 |
| test_name_generator_sha1.test | RUN | 0.225239 | 3.248295 | 0.845489 | 0.001592 | 0.001556 | 0.001686 |
| test_time_generator.test | RUN | 0.236336 | 0.666693 | 0.858814 | 0.001590 | 0.001801 | 0.001790 |
| test_time_generator_v1.test | RUN | 0.261353 | 0.711133 | 0.942972 | 0.002064 | 0.002242 | 0.002275 |
| test_time_generator_v1_2.test | RUN | 0.251393 | 0.692618 | 0.849936 | 0.001966 | 0.002156 | 0.002084 |
| test_time_generator_v1_3.test | RUN | 0.279312 | 0.718986 | 1.001113 | 0.003944 | 0.004973 | 0.004011 |
| test_time_generator_v6.test | RUN | 0.261873 | 0.752485 | 0.917461 | 0.002012 | 0.002210 | 0.002160 |
| test_time_generator_v6_2.test | RUN | 0.261037 | 0.691546 | 0.912408 | 0.001703 | 0.002070 | 0.001882 |
| test_time_generator_v6_3.test | RUN | 0.279536 | 0.724284 | 0.980681 | 0.004200 | 0.004465 | 0.004931 |
| test_time_generator_v7.test | RUN | 0.252706 | 0.732539 | 0.919452 | 0.001778 | 0.002266 | 0.001904 |
| test_time_generator_v7_2.test | RUN | 0.233763 | 0.647171 | 0.852678 | 0.001652 | 0.001792 | 0.001574 |
| test_time_generator_v7_3.test | RUN | 0.235169 | 0.824953 | 0.823995 | 0.002286 | 0.002521 | 0.002030 |
| test_serialization.test | RUN | 0.432496 | 1.244726 | 1.506634 | 0.001939 | 0.001620 | 0.001788 |
| test_tagging.test | RUN | 0.264680 | 0.773561 | 0.879768 | 0.001738 | 0.001656 | 0.001677 |
| test_uuid_class.test | RUN | 0.258485 | 0.685584 | 0.917598 | 0.001638 | 0.001531 | 0.001641 |
| test_uuid_in_map.test | RUN | 0.278932 | 0.793328 | 0.961087 | 0.001576 | 0.001686 | 0.001723 |
| test_hash.test | RUN | 0.279077 | 0.726372 | 0.903801 | 0.001694 | 0.001744 | 0.001714 |
| test_hash_value.test | RUN | 0.195186 | 0.506622 | 0.694685 | 0.004925 | 0.004789 | 0.004796 |
| test_std_unordered.test | RUN | 0.258416 | 0.797084 | 0.920481 | 0.001811 | 0.001864 | 0.001800 |
| test_boost_unordered.test | RUN | 0.363028 | 1.049773 | 1.148562 | 0.001632 | 0.001782 | 0.001721 |
| test_detail_md5.test | RUN | 0.175149 | 0.508987 | 0.678467 | 0.001517 | 0.001525 | 0.001706 |
| test_detail_sha1.test | RUN | 0.163269 | 0.647071 | 0.583056 | 0.009873 | 0.009272 | 0.007958 |
| test_detail_endian.test | RUN | 0.127439 | 0.365289 | 0.442952 | 0.001583 | 0.001602 | 0.001667 |
| test_detail_chacha20.test | RUN | 0.138113 | 0.445568 | 0.456968 | 0.001528 | 0.001668 | 0.001294 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.123188 | 0.271038 | 0.372289 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.122600 | 0.244441 | 0.361515 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.211009 | 0.501536 | 0.684792 | 0.001802 | 0.001768 | 0.001564 |
| test_bench_random.test | RUN | 0.239715 | 0.665893 | 0.856005 | 0.005773 | 0.005658 | 0.005367 |
| test_entropy_error.test | RUN | 0.117145 | 0.297065 | 0.389869 | 0.001541 | 0.001645 | 0.001678 |
| test_detail_random_provider.test | RUN | 0.227610 | 0.525380 | 0.749943 | 0.001693 | 0.001728 | 0.001393 |
| test_constants.test | RUN | 0.177466 | 0.469280 | 0.593142 | 0.001488 | 0.001646 | 0.001358 |
| test_uuid_cx.test | COMPILE | 0.101992 | 0.217899 | 0.304683 | — | — | — |
| test_uuid_cx2.test | RUN | 0.187648 | 0.550767 | 0.644001 | 0.001613 | 0.001713 | 0.001672 |
| test_uuid_cx3.test | RUN | 0.169133 | 0.430684 | 0.616869 | 0.001616 | 0.001539 | 0.001405 |
| test_uuid_cx3_no_simd.test | RUN | 0.151434 | 0.400242 | 0.508872 | 0.001503 | 0.001518 | 0.001564 |
| test_hash_value_cx.test | RUN | 0.158943 | 0.393539 | 0.561397 | 0.001419 | 0.001622 | 0.001649 |
| test_string_generator_cx.test | RUN | 0.174989 | 0.481748 | 0.595450 | 0.001678 | 0.001725 | 0.001690 |
| test_string_generator_cx2.test | RUN | 0.229085 | 0.589770 | 0.709976 | 0.001538 | 0.001721 | 0.001573 |
| test_constants_cx.test | RUN | 0.148275 | 0.325637 | 0.491154 | 0.001694 | 0.001567 | 0.001645 |
| test_from_chars_cx.test | RUN | 0.200866 | 0.611470 | 0.664189 | 0.001638 | 0.001760 | 0.001491 |
| test_from_chars_cx2.test | RUN | 0.199745 | 0.786250 | 0.742253 | 0.001706 | 0.001691 | 0.001676 |
| test_to_chars_cx.test | RUN | 0.201088 | 0.713262 | 0.788642 | 0.001774 | 0.001452 | 0.001264 |
| test_uuid_from_string_cx.test | RUN | 0.209644 | 0.741836 | 0.729513 | 0.001118 | 0.001276 | 0.001250 |
| quick.test | RUN | 0.219473 | 0.587738 | 0.678328 | 0.001321 | 0.001229 | 0.000963 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.995× | 0.998×, 0.991× | 1.003× |
| clang | 1.001× | 0.996×, 1.006× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001096s | 0.001118s | 0.001089s | byte equality observed |
| test_alignment.test | 10 | 0.001110s | 0.001098s | 0.001125s | byte equality observed |
| test_alignment_2.test | 10 | 0.001104s | 0.001106s | 0.001100s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001100s | 0.001119s | 0.001160s | byte equality observed |
| test_bench_random.test | 4 | 0.005086s | 0.005110s | 0.005078s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001192s | 0.001194s | 0.001202s | byte equality observed |
| test_comparison.test | 10 | 0.001170s | 0.001126s | 0.001149s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001113s | 0.001156s | 0.001148s | byte equality observed |
| test_constants.test | 10 | 0.001095s | 0.001146s | 0.001113s | byte equality observed |
| test_constants_cx.test | 10 | 0.001108s | 0.001063s | 0.001098s | byte equality observed |
| test_data.test | 10 | 0.001123s | 0.001106s | 0.001116s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001094s | 0.001123s | 0.001123s | byte equality observed |
| test_detail_endian.test | 10 | 0.001109s | 0.001091s | 0.001122s | byte equality observed |
| test_detail_md5.test | 10 | 0.001132s | 0.001133s | 0.001133s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001122s | 0.001138s | 0.001148s | byte equality observed |
| test_detail_sha1.test | 3 | 0.008821s | 0.008397s | 0.007507s | byte equality observed |
| test_entropy_error.test | 10 | 0.001104s | 0.001100s | 0.001112s | byte equality observed |
| test_from_chars.test | 6 | 0.001095s | 0.001101s | 0.001122s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001092s | 0.001113s | 0.001114s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001113s | 0.001114s | 0.001112s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001113s | 0.001113s | 0.001127s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001116s | 0.001096s | 0.001143s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001136s | 0.001118s | 0.001117s | byte equality observed |
| test_hash.test | 10 | 0.001129s | 0.001121s | 0.001111s | byte equality observed |
| test_hash_value.test | 5 | 0.004176s | 0.004018s | 0.004023s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001118s | 0.001112s | 0.001100s | byte equality observed |
| test_include1.test | 10 | 0.000513s | 0.000507s | 0.001114s | byte equality observed |
| test_io.test | 10 | 0.001207s | 0.001176s | 0.001193s | byte equality observed |
| test_io_2.test | 10 | 0.001241s | 0.001222s | 0.001243s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001242s | 0.001266s | 0.001250s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001198s | 0.001190s | 0.001208s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001134s | 0.001123s | 0.001122s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001164s | 0.001162s | 0.001147s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001135s | 0.001135s | 0.001145s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001159s | 0.001166s | 0.001176s | byte equality observed |
| test_namespaces.test | 10 | 0.001118s | 0.001122s | 0.001121s | byte equality observed |
| test_nil_generator.test | 10 | 0.001107s | 0.001108s | 0.001134s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001127s | 0.001125s | 0.001109s | byte equality observed |
| test_random_generator.test | 10 | 0.001966s | 0.001975s | 0.001969s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001136s | 0.001143s | 0.001131s | byte equality observed |
| test_serialization.test | 10 | 0.001229s | 0.001228s | 0.001230s | byte equality observed |
| test_std_unordered.test | 10 | 0.001183s | 0.001199s | 0.001191s | byte equality observed |
| test_string_generator.test | 10 | 0.001232s | 0.001235s | 0.001221s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001144s | 0.001169s | 0.001157s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001126s | 0.001118s | 0.001127s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001134s | 0.001123s | 0.001141s | byte equality observed |
| test_tagging.test | 10 | 0.001117s | 0.001116s | 0.001111s | byte equality observed |
| test_time_generator.test | 10 | 0.001137s | 0.001126s | 0.001149s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001567s | 0.001621s | 0.001665s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001391s | 0.001411s | 0.001452s | byte equality observed |
| test_time_generator_v1_3.test | 6 | 0.003610s | 0.003456s | 0.003657s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001569s | 0.001666s | 0.001669s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001379s | 0.001396s | 0.001443s | byte equality observed |
| test_time_generator_v6_3.test | 6 | 0.003833s | 0.003521s | 0.003643s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001405s | 0.001446s | 0.001452s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001200s | 0.001198s | 0.001200s | byte equality observed |
| test_time_generator_v7_3.test | 10 | 0.001794s | 0.001780s | 0.001778s | byte equality observed |
| test_to_chars.test | 10 | 0.001174s | 0.001221s | 0.001185s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001146s | 0.001160s | 0.001142s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001133s | 0.001166s | 0.001142s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001119s | 0.001131s | 0.001133s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001136s | 0.001148s | 0.001136s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001193s | 0.001184s | 0.001155s | byte equality observed |
| test_uuid.test | 10 | 0.001135s | 0.001124s | 0.001106s | byte equality observed |
| test_uuid_2.test | 10 | 0.001136s | 0.001127s | 0.001098s | byte equality observed |
| test_uuid_3.test | 10 | 0.001117s | 0.001126s | 0.001116s | byte equality observed |
| test_uuid_class.test | 10 | 0.001141s | 0.001137s | 0.001136s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001105s | 0.001110s | 0.001117s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001133s | 0.001127s | 0.001128s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001118s | 0.001091s | 0.001110s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001126s | 0.001114s | 0.001116s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001134s | 0.001146s | 0.001128s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001400s | 0.001389s | 0.001441s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001206s | 0.001204s | 0.001207s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001131s | 0.001132s | 0.001110s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001116s | 0.001115s | 0.001133s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001137s | 0.001132s | 0.001113s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
