# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.347691 | 0.797511 | 1.102967 | 0.000487 | 0.000583 | 0.001492 |
| test_uuid.test | RUN | 0.215248 | 0.649875 | 0.809267 | 0.001421 | 0.001155 | 0.001527 |
| test_uuid_no_simd.test | RUN | 0.215176 | 0.659843 | 0.716975 | 0.001283 | 0.001218 | 0.001233 |
| test_uuid_2.test | RUN | 0.152328 | 0.504034 | 0.529044 | 0.001258 | 0.001348 | 0.001314 |
| test_uuid_3.test | RUN | 0.125218 | 0.290510 | 0.416651 | 0.001361 | 0.001349 | 0.001356 |
| test_alignment.test | RUN | 0.116917 | 0.266290 | 0.356182 | 0.001384 | 0.001138 | 0.001372 |
| test_alignment_2.test | RUN | 0.115611 | 0.287932 | 0.383803 | 0.001102 | 0.001289 | 0.001334 |
| test_attribute_packed.test | RUN | 0.118547 | 0.302587 | 0.384699 | 0.001223 | 0.001135 | 0.001465 |
| test_pragma_pack.test | RUN | 0.118016 | 0.306488 | 0.386282 | 0.001298 | 0.001316 | 0.001346 |
| test_data.test | RUN | 0.129006 | 0.557529 | 0.553100 | 0.001290 | 0.001374 | 0.001564 |
| test_comparison.test | RUN | 0.198472 | 0.645352 | 0.769450 | 0.001342 | 0.001326 | 0.001303 |
| test_comparison_no_simd.test | RUN | 0.197865 | 0.720676 | 0.666286 | 0.001314 | 0.001295 | 0.000984 |
| test_io.test | RUN | 0.258346 | 1.259217 | 1.152856 | 0.001456 | 0.001341 | 0.001488 |
| test_io_no_simd.test | RUN | 0.251281 | 1.245797 | 1.092903 | 0.001251 | 0.001027 | 0.001499 |
| test_io_2.test | RUN | 0.203419 | 1.297577 | 0.797403 | 0.001240 | 0.001279 | 0.001426 |
| test_io_2_no_simd.test | RUN | 0.184985 | 1.222515 | 0.730656 | 0.001394 | 0.001350 | 0.001612 |
| test_to_chars.test | RUN | 0.185125 | 0.811381 | 0.750750 | 0.001439 | 0.001358 | 0.001537 |
| test_to_chars_no_simd.test | RUN | 0.179256 | 0.816289 | 0.720022 | 0.001436 | 0.001228 | 0.001702 |
| test_to_chars_2.test | RUN | 0.224460 | 1.495936 | 0.891234 | 0.001196 | 0.001300 | 0.001293 |
| test_to_chars_2_no_simd.test | RUN | 0.229705 | 1.594672 | 0.808249 | 0.001124 | 0.001283 | 0.001547 |
| test_to_chars_3.test | RUN | 0.151182 | 0.520167 | 0.528534 | 0.001173 | 0.001461 | 0.001404 |
| test_from_chars.test | RUN | 0.161084 | 0.752922 | 0.601395 | 0.001269 | 0.001243 | 0.001531 |
| test_from_chars_no_simd.test | RUN | 0.132235 | 0.594761 | 0.506493 | 0.001185 | 0.001276 | 0.001292 |
| test_from_chars_2.test | RUN | 0.157617 | 0.703987 | 0.591023 | 0.001176 | 0.001268 | 0.001087 |
| test_from_chars_2_no_simd.test | RUN | 0.129228 | 0.533521 | 0.475235 | 0.001193 | 0.001404 | 0.001286 |
| test_uuid_from_string.test | RUN | 0.191367 | 0.789739 | 0.723443 | 0.001231 | 0.001421 | 0.001487 |
| test_uuid_from_string_2.test | RUN | 0.167627 | 0.712150 | 0.611463 | 0.001090 | 0.001676 | 0.001506 |
| test_uuid_from_string_3.test | RUN | 0.171162 | 0.707564 | 0.631709 | 0.001208 | 0.001574 | 0.001396 |
| test_uuid_clock.test | RUN | 0.106778 | 0.292147 | 0.373570 | 0.001078 | 0.001419 | 0.001284 |
| test_nil_generator.test | RUN | 0.125580 | 0.333989 | 0.429318 | 0.001088 | 0.001238 | 0.001501 |
| test_string_generator.test | RUN | 0.164415 | 0.568273 | 0.611722 | 0.001356 | 0.001467 | 0.001343 |
| test_string_generator_2.test | RUN | 0.204584 | 0.798844 | 0.677292 | 0.001304 | 0.001238 | 0.001517 |
| test_random_generator.test | RUN | 0.272380 | 1.538835 | 1.016655 | 0.004268 | 0.004351 | 0.004517 |
| test_random_generator_2.test | RUN | 0.197079 | 0.585879 | 0.686639 | 0.001260 | 0.001323 | 0.001340 |
| test_name_generator.test | RUN | 0.178652 | 2.028747 | 0.747744 | 0.001227 | 0.001331 | 0.001446 |
| test_namespaces.test | RUN | 0.142187 | 0.425778 | 0.482537 | 0.001190 | 0.001546 | 0.001252 |
| test_name_generator_md5.test | RUN | 0.182593 | 0.948993 | 0.735654 | 0.001257 | 0.001358 | 0.001606 |
| test_name_generator_sha1.test | RUN | 0.174537 | 2.956287 | 0.717489 | 0.001235 | 0.001343 | 0.001433 |
| test_time_generator.test | RUN | 0.186698 | 0.577142 | 0.668710 | 0.001264 | 0.001443 | 0.001278 |
| test_time_generator_v1.test | RUN | 0.210786 | 0.652947 | 0.762121 | 0.001440 | 0.001936 | 0.002026 |
| test_time_generator_v1_2.test | RUN | 0.202225 | 0.611165 | 0.712034 | 0.001565 | 0.001643 | 0.001780 |
| test_time_generator_v1_3.test | RUN | 0.227381 | 0.644685 | 0.794539 | 0.005089 | 0.003517 | 0.003246 |
| test_time_generator_v6.test | RUN | 0.209634 | 0.651455 | 0.753074 | 0.001699 | 0.001905 | 0.001847 |
| test_time_generator_v6_2.test | RUN | 0.204049 | 0.608971 | 0.714956 | 0.001485 | 0.001638 | 0.001739 |
| test_time_generator_v6_3.test | RUN | 0.224925 | 0.647475 | 0.809287 | 0.003935 | 0.002335 | 0.004810 |
| test_time_generator_v7.test | RUN | 0.200622 | 0.650580 | 0.719053 | 0.001526 | 0.001637 | 0.001593 |
| test_time_generator_v7_2.test | RUN | 0.184695 | 0.567661 | 0.677218 | 0.001237 | 0.001433 | 0.001337 |
| test_time_generator_v7_3.test | RUN | 0.187276 | 0.726608 | 0.686726 | 0.002627 | 0.002848 | 0.002871 |
| test_serialization.test | RUN | 0.338772 | 1.111637 | 1.255948 | 0.001395 | 0.001415 | 0.001573 |
| test_tagging.test | RUN | 0.189739 | 0.681012 | 0.685161 | 0.001243 | 0.001238 | 0.001358 |
| test_uuid_class.test | RUN | 0.194756 | 0.608912 | 0.717566 | 0.001376 | 0.001158 | 0.001421 |
| test_uuid_in_map.test | RUN | 0.217321 | 0.699679 | 0.778274 | 0.001114 | 0.001119 | 0.001558 |
| test_hash.test | RUN | 0.209543 | 0.626319 | 0.722642 | 0.001206 | 0.001418 | 0.001534 |
| test_hash_value.test | RUN | 0.154508 | 0.442806 | 0.542761 | 0.004301 | 0.004312 | 0.004074 |
| test_std_unordered.test | RUN | 0.204523 | 0.712827 | 0.738838 | 0.001480 | 0.001485 | 0.001552 |
| test_boost_unordered.test | RUN | 0.279428 | 0.917997 | 0.947521 | 0.001280 | 0.001386 | 0.001509 |
| test_detail_md5.test | RUN | 0.131238 | 0.447419 | 0.528249 | 0.001105 | 0.001261 | 0.001398 |
| test_detail_sha1.test | RUN | 0.128344 | 0.566840 | 0.475364 | 0.008019 | 0.008432 | 0.007262 |
| test_detail_endian.test | RUN | 0.098700 | 0.318060 | 0.354476 | 0.001178 | 0.001408 | 0.001405 |
| test_detail_chacha20.test | RUN | 0.109419 | 0.400588 | 0.365918 | 0.001276 | 0.001100 | 0.001475 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.095192 | 0.222739 | 0.295569 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.094598 | 0.220828 | 0.288873 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.163126 | 0.430538 | 0.525161 | 0.001247 | 0.001351 | 0.001587 |
| test_bench_random.test | RUN | 0.182347 | 0.582361 | 0.697248 | 0.016433 | 0.016760 | 0.016834 |
| test_entropy_error.test | RUN | 0.090842 | 0.261993 | 0.322392 | 0.001267 | 0.001400 | 0.001324 |
| test_detail_random_provider.test | RUN | 0.180068 | 0.450458 | 0.605041 | 0.001255 | 0.001429 | 0.001181 |
| test_constants.test | RUN | 0.141245 | 0.421492 | 0.477962 | 0.001201 | 0.001292 | 0.000961 |
| test_uuid_cx.test | COMPILE | 0.078724 | 0.191310 | 0.242451 | — | — | — |
| test_uuid_cx2.test | RUN | 0.149393 | 0.482398 | 0.530612 | 0.001235 | 0.001533 | 0.001567 |
| test_uuid_cx3.test | RUN | 0.129663 | 0.376943 | 0.468845 | 0.001395 | 0.001260 | 0.001206 |
| test_uuid_cx3_no_simd.test | RUN | 0.122550 | 0.353002 | 0.421763 | 0.001387 | 0.001183 | 0.001125 |
| test_hash_value_cx.test | RUN | 0.129643 | 0.335504 | 0.422612 | 0.001157 | 0.001498 | 0.001118 |
| test_string_generator_cx.test | RUN | 0.143255 | 0.424552 | 0.491880 | 0.001378 | 0.001259 | 0.001441 |
| test_string_generator_cx2.test | RUN | 0.180187 | 0.524004 | 0.558301 | 0.001266 | 0.001404 | 0.001288 |
| test_constants_cx.test | RUN | 0.116820 | 0.290384 | 0.394859 | 0.001170 | 0.001270 | 0.001300 |
| test_from_chars_cx.test | RUN | 0.148148 | 0.560717 | 0.517772 | 0.001178 | 0.001431 | 0.001323 |
| test_from_chars_cx2.test | RUN | 0.150373 | 0.693699 | 0.579636 | 0.001299 | 0.001218 | 0.001468 |
| test_to_chars_cx.test | RUN | 0.155176 | 0.652553 | 0.634644 | 0.001257 | 0.001285 | 0.001105 |
| test_uuid_from_string_cx.test | RUN | 0.160202 | 0.648733 | 0.614976 | 0.000838 | 0.000927 | 0.000913 |
| quick.test | RUN | 0.174062 | 0.495748 | 0.568295 | 0.000875 | 0.000933 | 0.000938 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.005×, 1.001× | 1.006× |
| clang | 1.004× | 1.005×, 1.004× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000815s | 0.000782s | 0.000796s | byte equality observed |
| test_alignment.test | 10 | 0.000812s | 0.000777s | 0.000787s | byte equality observed |
| test_alignment_2.test | 10 | 0.000818s | 0.000797s | 0.000765s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000734s | 0.000735s | 0.000749s | byte equality observed |
| test_bench_random.test | 2 | 0.016185s | 0.016162s | 0.016126s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000786s | 0.000763s | 0.000786s | byte equality observed |
| test_comparison.test | 10 | 0.000745s | 0.000732s | 0.000753s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000813s | 0.000744s | 0.000784s | byte equality observed |
| test_constants.test | 10 | 0.000812s | 0.000773s | 0.000792s | byte equality observed |
| test_constants_cx.test | 10 | 0.000784s | 0.000743s | 0.000791s | byte equality observed |
| test_data.test | 10 | 0.000788s | 0.000782s | 0.000811s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000811s | 0.000783s | 0.000820s | byte equality observed |
| test_detail_endian.test | 10 | 0.000801s | 0.000789s | 0.000825s | byte equality observed |
| test_detail_md5.test | 10 | 0.000822s | 0.000825s | 0.000814s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000813s | 0.000784s | 0.000816s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005495s | 0.006365s | 0.005628s | byte equality observed |
| test_entropy_error.test | 10 | 0.000745s | 0.000728s | 0.000752s | byte equality observed |
| test_from_chars.test | 10 | 0.000751s | 0.000741s | 0.000755s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000801s | 0.000780s | 0.000812s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000801s | 0.000800s | 0.000794s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000787s | 0.000768s | 0.000801s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000810s | 0.000795s | 0.000812s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000798s | 0.000769s | 0.000842s | byte equality observed |
| test_hash.test | 10 | 0.000781s | 0.000791s | 0.000822s | byte equality observed |
| test_hash_value.test | 6 | 0.003222s | 0.003174s | 0.003103s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000751s | 0.000729s | 0.000750s | byte equality observed |
| test_include1.test | 10 | 0.000347s | 0.000350s | 0.000734s | byte equality observed |
| test_io.test | 10 | 0.000832s | 0.000864s | 0.000861s | byte equality observed |
| test_io_2.test | 10 | 0.000852s | 0.000901s | 0.000887s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000877s | 0.000912s | 0.000920s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000847s | 0.000834s | 0.000856s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000813s | 0.000802s | 0.000817s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000791s | 0.000834s | 0.000863s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000824s | 0.000842s | 0.000801s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000845s | 0.000837s | 0.000824s | byte equality observed |
| test_namespaces.test | 10 | 0.000818s | 0.000824s | 0.000822s | byte equality observed |
| test_nil_generator.test | 10 | 0.000800s | 0.000771s | 0.000793s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000753s | 0.000736s | 0.000771s | byte equality observed |
| test_random_generator.test | 5 | 0.003783s | 0.003757s | 0.003767s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000751s | 0.000744s | 0.000751s | byte equality observed |
| test_serialization.test | 10 | 0.000846s | 0.000876s | 0.000865s | byte equality observed |
| test_std_unordered.test | 10 | 0.000835s | 0.000864s | 0.000880s | byte equality observed |
| test_string_generator.test | 10 | 0.000853s | 0.000830s | 0.000856s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000813s | 0.000816s | 0.000805s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000811s | 0.000777s | 0.000807s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000824s | 0.000789s | 0.000820s | byte equality observed |
| test_tagging.test | 10 | 0.000824s | 0.000817s | 0.000820s | byte equality observed |
| test_time_generator.test | 10 | 0.000801s | 0.000789s | 0.000811s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001126s | 0.001198s | 0.001240s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.000991s | 0.001014s | 0.001020s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004596s | 0.004226s | 0.004655s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001155s | 0.001230s | 0.001257s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001016s | 0.001021s | 0.001044s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004553s | 0.004498s | 0.004712s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.000999s | 0.001011s | 0.001041s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000848s | 0.000833s | 0.000850s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002330s | 0.002350s | 0.002332s | byte equality observed |
| test_to_chars.test | 10 | 0.000813s | 0.000798s | 0.000803s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000782s | 0.000772s | 0.000783s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000819s | 0.000806s | 0.000815s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000816s | 0.000809s | 0.000790s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000830s | 0.000815s | 0.000810s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000842s | 0.000834s | 0.000840s | byte equality observed |
| test_uuid.test | 10 | 0.000806s | 0.000787s | 0.000808s | byte equality observed |
| test_uuid_2.test | 10 | 0.000813s | 0.000819s | 0.000795s | byte equality observed |
| test_uuid_3.test | 10 | 0.000811s | 0.000790s | 0.000769s | byte equality observed |
| test_uuid_class.test | 10 | 0.000836s | 0.000808s | 0.000823s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000793s | 0.000752s | 0.000772s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000788s | 0.000787s | 0.000802s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000795s | 0.000765s | 0.000791s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000802s | 0.000762s | 0.000795s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000829s | 0.000788s | 0.000797s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000957s | 0.000917s | 0.000988s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000865s | 0.000864s | 0.000855s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000798s | 0.000776s | 0.000779s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000793s | 0.000802s | 0.000787s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000786s | 0.000790s | 0.000842s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50502673873).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
