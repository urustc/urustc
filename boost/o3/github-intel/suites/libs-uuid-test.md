# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.348276 | 0.801700 | 1.089371 | 0.000598 | 0.000555 | 0.001356 |
| test_uuid.test | RUN | 0.225292 | 0.666326 | 0.777886 | 0.001278 | 0.001311 | 0.001170 |
| test_uuid_no_simd.test | RUN | 0.216277 | 0.642320 | 0.708636 | 0.001341 | 0.001027 | 0.001310 |
| test_uuid_2.test | RUN | 0.155435 | 0.488304 | 0.513924 | 0.001305 | 0.001347 | 0.001268 |
| test_uuid_3.test | RUN | 0.132152 | 0.336287 | 0.419142 | 0.001400 | 0.001215 | 0.001162 |
| test_alignment.test | RUN | 0.121188 | 0.298886 | 0.369763 | 0.001420 | 0.001095 | 0.001268 |
| test_alignment_2.test | RUN | 0.118114 | 0.288055 | 0.377537 | 0.001226 | 0.001130 | 0.001102 |
| test_attribute_packed.test | RUN | 0.122377 | 0.303548 | 0.375088 | 0.001324 | 0.001282 | 0.001099 |
| test_pragma_pack.test | RUN | 0.119815 | 0.303809 | 0.378349 | 0.001279 | 0.001379 | 0.001239 |
| test_data.test | RUN | 0.143788 | 0.559339 | 0.543049 | 0.001293 | 0.001229 | 0.001250 |
| test_comparison.test | RUN | 0.201171 | 0.645421 | 0.734561 | 0.001330 | 0.001298 | 0.001100 |
| test_comparison_no_simd.test | RUN | 0.196513 | 0.735611 | 0.660720 | 0.001579 | 0.001240 | 0.001267 |
| test_io.test | RUN | 0.276765 | 1.264768 | 1.113711 | 0.001500 | 0.001540 | 0.001251 |
| test_io_no_simd.test | RUN | 0.278348 | 1.248168 | 1.067992 | 0.001263 | 0.001302 | 0.001351 |
| test_io_2.test | RUN | 0.211503 | 1.308347 | 0.781833 | 0.001394 | 0.001341 | 0.001189 |
| test_io_2_no_simd.test | RUN | 0.194004 | 1.235191 | 0.711658 | 0.001508 | 0.001429 | 0.001202 |
| test_to_chars.test | RUN | 0.188900 | 0.824448 | 0.720555 | 0.001421 | 0.001381 | 0.001327 |
| test_to_chars_no_simd.test | RUN | 0.185749 | 0.824852 | 0.701736 | 0.001336 | 0.001258 | 0.001228 |
| test_to_chars_2.test | RUN | 0.240423 | 1.507519 | 0.864123 | 0.001294 | 0.001190 | 0.001295 |
| test_to_chars_2_no_simd.test | RUN | 0.241917 | 1.611920 | 0.791398 | 0.001181 | 0.001284 | 0.001351 |
| test_to_chars_3.test | RUN | 0.153203 | 0.525105 | 0.528188 | 0.001296 | 0.001396 | 0.001227 |
| test_from_chars.test | RUN | 0.173806 | 0.757387 | 0.597059 | 0.001359 | 0.001184 | 0.001228 |
| test_from_chars_no_simd.test | RUN | 0.140553 | 0.606497 | 0.493647 | 0.001223 | 0.001237 | 0.001248 |
| test_from_chars_2.test | RUN | 0.162243 | 0.712262 | 0.581219 | 0.001507 | 0.001061 | 0.001173 |
| test_from_chars_2_no_simd.test | RUN | 0.139141 | 0.539671 | 0.475895 | 0.001207 | 0.001234 | 0.001212 |
| test_uuid_from_string.test | RUN | 0.193819 | 0.772443 | 0.705579 | 0.001239 | 0.001280 | 0.001146 |
| test_uuid_from_string_2.test | RUN | 0.175749 | 0.710707 | 0.591338 | 0.001400 | 0.001688 | 0.001486 |
| test_uuid_from_string_3.test | RUN | 0.177126 | 0.714034 | 0.623690 | 0.001252 | 0.001479 | 0.001427 |
| test_uuid_clock.test | RUN | 0.107207 | 0.288569 | 0.364674 | 0.001174 | 0.001325 | 0.001194 |
| test_nil_generator.test | RUN | 0.129533 | 0.334691 | 0.423066 | 0.001352 | 0.001260 | 0.001319 |
| test_string_generator.test | RUN | 0.164192 | 0.569298 | 0.598040 | 0.001298 | 0.001317 | 0.001333 |
| test_string_generator_2.test | RUN | 0.179382 | 0.796758 | 0.669341 | 0.001140 | 0.001262 | 0.001346 |
| test_random_generator.test | RUN | 0.271790 | 1.527300 | 0.997488 | 0.004252 | 0.004320 | 0.004185 |
| test_random_generator_2.test | RUN | 0.197258 | 0.581347 | 0.672809 | 0.001121 | 0.001282 | 0.001166 |
| test_name_generator.test | RUN | 0.190284 | 2.039344 | 0.734211 | 0.001099 | 0.001284 | 0.001260 |
| test_namespaces.test | RUN | 0.143200 | 0.422169 | 0.476887 | 0.001183 | 0.001332 | 0.001141 |
| test_name_generator_md5.test | RUN | 0.184361 | 0.948585 | 0.712600 | 0.001284 | 0.001346 | 0.001233 |
| test_name_generator_sha1.test | RUN | 0.174661 | 2.985687 | 0.701526 | 0.001417 | 0.001492 | 0.001248 |
| test_time_generator.test | RUN | 0.190499 | 0.582469 | 0.663796 | 0.001163 | 0.001521 | 0.001214 |
| test_time_generator_v1.test | RUN | 0.216168 | 0.649176 | 0.733549 | 0.001624 | 0.001757 | 0.001764 |
| test_time_generator_v1_2.test | RUN | 0.210228 | 0.616801 | 0.702020 | 0.001788 | 0.001653 | 0.001538 |
| test_time_generator_v1_3.test | RUN | 0.230341 | 0.638744 | 0.783311 | 0.003848 | 0.003770 | 0.003945 |
| test_time_generator_v6.test | RUN | 0.214886 | 0.647648 | 0.741713 | 0.001628 | 0.001663 | 0.001761 |
| test_time_generator_v6_2.test | RUN | 0.214010 | 0.611891 | 0.696924 | 0.001511 | 0.001589 | 0.001471 |
| test_time_generator_v6_3.test | RUN | 0.234459 | 0.640348 | 0.783105 | 0.004176 | 0.003823 | 0.003946 |
| test_time_generator_v7.test | RUN | 0.204976 | 0.641201 | 0.714594 | 0.001524 | 0.001643 | 0.001495 |
| test_time_generator_v7_2.test | RUN | 0.189527 | 0.575050 | 0.656329 | 0.001180 | 0.001457 | 0.001190 |
| test_time_generator_v7_3.test | RUN | 0.193545 | 0.736781 | 0.655338 | 0.002815 | 0.002839 | 0.002719 |
| test_serialization.test | RUN | 0.342139 | 1.114587 | 1.244086 | 0.001461 | 0.001540 | 0.001405 |
| test_tagging.test | RUN | 0.196377 | 0.680877 | 0.675066 | 0.001338 | 0.001456 | 0.001139 |
| test_uuid_class.test | RUN | 0.202293 | 0.606616 | 0.711221 | 0.001206 | 0.001215 | 0.001207 |
| test_uuid_in_map.test | RUN | 0.225483 | 0.701671 | 0.774316 | 0.001225 | 0.001274 | 0.001253 |
| test_hash.test | RUN | 0.217969 | 0.629841 | 0.713214 | 0.001402 | 0.001275 | 0.001176 |
| test_hash_value.test | RUN | 0.158835 | 0.442715 | 0.531996 | 0.004380 | 0.004301 | 0.004161 |
| test_std_unordered.test | RUN | 0.212352 | 0.702631 | 0.721936 | 0.001253 | 0.001423 | 0.001392 |
| test_boost_unordered.test | RUN | 0.299220 | 0.928248 | 0.925634 | 0.001419 | 0.001342 | 0.001336 |
| test_detail_md5.test | RUN | 0.141945 | 0.434203 | 0.512570 | 0.001168 | 0.001192 | 0.001190 |
| test_detail_sha1.test | RUN | 0.137783 | 0.562083 | 0.473423 | 0.007816 | 0.007584 | 0.006918 |
| test_detail_endian.test | RUN | 0.103515 | 0.320829 | 0.350920 | 0.001205 | 0.001405 | 0.001326 |
| test_detail_chacha20.test | RUN | 0.113187 | 0.393330 | 0.366149 | 0.001468 | 0.001152 | 0.001238 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.098583 | 0.219150 | 0.279902 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.097284 | 0.217504 | 0.286941 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.168656 | 0.440865 | 0.517614 | 0.001477 | 0.001263 | 0.001222 |
| test_bench_random.test | RUN | 0.191095 | 0.579798 | 0.686132 | 0.016395 | 0.016316 | 0.016189 |
| test_entropy_error.test | RUN | 0.094123 | 0.261928 | 0.313907 | 0.001499 | 0.001289 | 0.001222 |
| test_detail_random_provider.test | RUN | 0.182268 | 0.448076 | 0.590485 | 0.001276 | 0.001314 | 0.001163 |
| test_constants.test | RUN | 0.142899 | 0.421802 | 0.477644 | 0.001302 | 0.001352 | 0.001093 |
| test_uuid_cx.test | COMPILE | 0.081132 | 0.190901 | 0.237309 | — | — | — |
| test_uuid_cx2.test | RUN | 0.153080 | 0.482438 | 0.523240 | 0.001106 | 0.001308 | 0.001161 |
| test_uuid_cx3.test | RUN | 0.136323 | 0.374158 | 0.471411 | 0.001121 | 0.001258 | 0.001163 |
| test_uuid_cx3_no_simd.test | RUN | 0.123525 | 0.351891 | 0.407528 | 0.001359 | 0.001205 | 0.001140 |
| test_hash_value_cx.test | RUN | 0.126290 | 0.335792 | 0.420769 | 0.001262 | 0.001275 | 0.000788 |
| test_string_generator_cx.test | RUN | 0.140192 | 0.423186 | 0.483405 | 0.001626 | 0.001189 | 0.001431 |
| test_string_generator_cx2.test | RUN | 0.198571 | 0.519472 | 0.552815 | 0.001161 | 0.001302 | 0.001091 |
| test_constants_cx.test | RUN | 0.120339 | 0.286487 | 0.381301 | 0.001222 | 0.001228 | 0.001217 |
| test_from_chars_cx.test | RUN | 0.161321 | 0.562123 | 0.517062 | 0.001414 | 0.001269 | 0.001191 |
| test_from_chars_cx2.test | RUN | 0.163547 | 0.697064 | 0.585207 | 0.001318 | 0.001173 | 0.001214 |
| test_to_chars_cx.test | RUN | 0.165849 | 0.648984 | 0.607991 | 0.000870 | 0.001195 | 0.000874 |
| test_uuid_from_string_cx.test | RUN | 0.175692 | 0.651846 | 0.608361 | 0.001142 | 0.000922 | 0.000863 |
| quick.test | RUN | 0.179667 | 0.486844 | 0.597401 | 0.000930 | 0.000896 | 0.000818 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008× | 1.007×, 1.009× | 0.996× |
| clang | 1.000× | 0.998×, 1.003× | 1.001× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000783s | 0.000804s | 0.000788s | byte equality observed |
| test_alignment.test | 10 | 0.000820s | 0.000819s | 0.000806s | byte equality observed |
| test_alignment_2.test | 10 | 0.000841s | 0.000820s | 0.000796s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000744s | 0.000741s | 0.000759s | byte equality observed |
| test_bench_random.test | 2 | 0.015779s | 0.015773s | 0.015770s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000804s | 0.000805s | 0.000809s | byte equality observed |
| test_comparison.test | 10 | 0.000756s | 0.000763s | 0.000755s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000812s | 0.000803s | 0.000842s | byte equality observed |
| test_constants.test | 10 | 0.000819s | 0.000801s | 0.000838s | byte equality observed |
| test_constants_cx.test | 10 | 0.000801s | 0.000771s | 0.000783s | byte equality observed |
| test_data.test | 10 | 0.000813s | 0.000788s | 0.000805s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000810s | 0.000825s | 0.000794s | byte equality observed |
| test_detail_endian.test | 10 | 0.000824s | 0.000817s | 0.000795s | byte equality observed |
| test_detail_md5.test | 10 | 0.000837s | 0.000795s | 0.000824s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000845s | 0.000819s | 0.000828s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005443s | 0.006383s | 0.005780s | byte equality observed |
| test_entropy_error.test | 10 | 0.000773s | 0.000758s | 0.000750s | byte equality observed |
| test_from_chars.test | 10 | 0.000751s | 0.000754s | 0.000753s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000840s | 0.000790s | 0.000805s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000842s | 0.000861s | 0.000845s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000842s | 0.000801s | 0.000829s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000821s | 0.000823s | 0.000838s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000816s | 0.000818s | 0.000805s | byte equality observed |
| test_hash.test | 10 | 0.000826s | 0.000802s | 0.000810s | byte equality observed |
| test_hash_value.test | 6 | 0.003258s | 0.003230s | 0.003148s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000766s | 0.000751s | 0.000769s | byte equality observed |
| test_include1.test | 10 | 0.000369s | 0.000360s | 0.000760s | byte equality observed |
| test_io.test | 10 | 0.000859s | 0.000875s | 0.000860s | byte equality observed |
| test_io_2.test | 10 | 0.000878s | 0.000922s | 0.000890s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000914s | 0.000901s | 0.000924s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000856s | 0.000850s | 0.000862s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000818s | 0.000793s | 0.000810s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000844s | 0.000806s | 0.000821s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000855s | 0.000840s | 0.000871s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000848s | 0.000840s | 0.000832s | byte equality observed |
| test_namespaces.test | 10 | 0.000817s | 0.000823s | 0.000835s | byte equality observed |
| test_nil_generator.test | 10 | 0.000816s | 0.000812s | 0.000827s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000760s | 0.000778s | 0.000790s | byte equality observed |
| test_random_generator.test | 5 | 0.003739s | 0.003709s | 0.003706s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000769s | 0.000765s | 0.000776s | byte equality observed |
| test_serialization.test | 10 | 0.000874s | 0.000888s | 0.000850s | byte equality observed |
| test_std_unordered.test | 10 | 0.000895s | 0.000874s | 0.000879s | byte equality observed |
| test_string_generator.test | 10 | 0.000892s | 0.000859s | 0.000860s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000837s | 0.000815s | 0.000804s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000843s | 0.000818s | 0.000816s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000846s | 0.000837s | 0.000830s | byte equality observed |
| test_tagging.test | 10 | 0.000814s | 0.000809s | 0.000850s | byte equality observed |
| test_time_generator.test | 10 | 0.000851s | 0.000859s | 0.000867s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001141s | 0.001224s | 0.001235s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001009s | 0.001043s | 0.001040s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004503s | 0.004525s | 0.004700s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001164s | 0.001248s | 0.001278s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001020s | 0.001052s | 0.001058s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004854s | 0.004766s | 0.004413s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001007s | 0.001034s | 0.001080s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000880s | 0.000855s | 0.000862s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002323s | 0.002316s | 0.002296s | byte equality observed |
| test_to_chars.test | 10 | 0.000808s | 0.000821s | 0.000824s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000788s | 0.000804s | 0.000814s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000843s | 0.000813s | 0.000836s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000846s | 0.000824s | 0.000870s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000832s | 0.000817s | 0.000831s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000875s | 0.000856s | 0.000857s | byte equality observed |
| test_uuid.test | 10 | 0.000817s | 0.000818s | 0.000800s | byte equality observed |
| test_uuid_2.test | 10 | 0.000843s | 0.000842s | 0.000792s | byte equality observed |
| test_uuid_3.test | 10 | 0.000826s | 0.000790s | 0.000823s | byte equality observed |
| test_uuid_class.test | 10 | 0.000827s | 0.000806s | 0.000835s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000836s | 0.000824s | 0.000827s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000811s | 0.000808s | 0.000845s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000832s | 0.000823s | 0.000826s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000806s | 0.000823s | 0.000812s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000816s | 0.000824s | 0.000821s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000963s | 0.000972s | 0.000983s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000894s | 0.000852s | 0.000888s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000809s | 0.000810s | 0.000829s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000837s | 0.000817s | 0.000810s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000840s | 0.000827s | 0.000806s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53255742887).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
