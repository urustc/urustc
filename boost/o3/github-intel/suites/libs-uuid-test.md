# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.340971 | 0.803396 | 1.098375 | 0.000509 | 0.000687 | 0.001255 |
| test_uuid.test | RUN | 0.220061 | 0.683677 | 0.780315 | 0.001196 | 0.001545 | 0.001126 |
| test_uuid_no_simd.test | RUN | 0.220796 | 0.658498 | 0.690121 | 0.001367 | 0.001238 | 0.001225 |
| test_uuid_2.test | RUN | 0.148538 | 0.489951 | 0.526025 | 0.001121 | 0.001442 | 0.001268 |
| test_uuid_3.test | RUN | 0.125032 | 0.341863 | 0.417924 | 0.001285 | 0.001340 | 0.001056 |
| test_alignment.test | RUN | 0.110702 | 0.307631 | 0.362325 | 0.001192 | 0.001242 | 0.001074 |
| test_alignment_2.test | RUN | 0.116124 | 0.299387 | 0.371140 | 0.001118 | 0.001160 | 0.000849 |
| test_attribute_packed.test | RUN | 0.115890 | 0.307348 | 0.373602 | 0.001241 | 0.001428 | 0.001226 |
| test_pragma_pack.test | RUN | 0.117812 | 0.308469 | 0.368900 | 0.001420 | 0.001344 | 0.001098 |
| test_data.test | RUN | 0.134825 | 0.571931 | 0.543195 | 0.000921 | 0.001280 | 0.001164 |
| test_comparison.test | RUN | 0.200373 | 0.654929 | 0.718570 | 0.001314 | 0.001490 | 0.001157 |
| test_comparison_no_simd.test | RUN | 0.195081 | 0.756759 | 0.658203 | 0.001333 | 0.001382 | 0.001260 |
| test_io.test | RUN | 0.277656 | 1.289909 | 1.115985 | 0.001440 | 0.001682 | 0.001250 |
| test_io_no_simd.test | RUN | 0.285628 | 1.288507 | 1.061019 | 0.001197 | 0.001670 | 0.001209 |
| test_io_2.test | RUN | 0.210358 | 1.326277 | 0.780539 | 0.001189 | 0.001598 | 0.001547 |
| test_io_2_no_simd.test | RUN | 0.190534 | 1.255211 | 0.729708 | 0.001336 | 0.001838 | 0.001155 |
| test_to_chars.test | RUN | 0.194335 | 0.843114 | 0.717723 | 0.001440 | 0.001485 | 0.001280 |
| test_to_chars_no_simd.test | RUN | 0.186401 | 0.838969 | 0.710770 | 0.001275 | 0.001317 | 0.001336 |
| test_to_chars_2.test | RUN | 0.237626 | 1.530098 | 0.857418 | 0.001362 | 0.001406 | 0.001170 |
| test_to_chars_2_no_simd.test | RUN | 0.255998 | 1.636538 | 0.775961 | 0.001215 | 0.001093 | 0.001264 |
| test_to_chars_3.test | RUN | 0.154784 | 0.536106 | 0.519827 | 0.001134 | 0.001411 | 0.001232 |
| test_from_chars.test | RUN | 0.178391 | 0.764081 | 0.605329 | 0.001272 | 0.001179 | 0.001192 |
| test_from_chars_no_simd.test | RUN | 0.135873 | 0.610679 | 0.484537 | 0.001383 | 0.001209 | 0.001077 |
| test_from_chars_2.test | RUN | 0.164353 | 0.715252 | 0.576638 | 0.001067 | 0.001207 | 0.001092 |
| test_from_chars_2_no_simd.test | RUN | 0.132362 | 0.549236 | 0.473300 | 0.001242 | 0.001360 | 0.001196 |
| test_uuid_from_string.test | RUN | 0.196786 | 0.800290 | 0.705865 | 0.001256 | 0.001331 | 0.001153 |
| test_uuid_from_string_2.test | RUN | 0.180489 | 0.718179 | 0.589777 | 0.001439 | 0.001747 | 0.001556 |
| test_uuid_from_string_3.test | RUN | 0.180644 | 0.724508 | 0.620020 | 0.001288 | 0.001424 | 0.001276 |
| test_uuid_clock.test | RUN | 0.107888 | 0.294599 | 0.362496 | 0.001175 | 0.001427 | 0.001289 |
| test_nil_generator.test | RUN | 0.124172 | 0.341898 | 0.424857 | 0.001344 | 0.001454 | 0.001239 |
| test_string_generator.test | RUN | 0.161860 | 0.582835 | 0.589596 | 0.001307 | 0.001692 | 0.001364 |
| test_string_generator_2.test | RUN | 0.177267 | 0.814110 | 0.656744 | 0.001131 | 0.001370 | 0.001379 |
| test_random_generator.test | RUN | 0.280561 | 1.566719 | 0.988657 | 0.004145 | 0.004613 | 0.004364 |
| test_random_generator_2.test | RUN | 0.191390 | 0.601202 | 0.674159 | 0.001195 | 0.001611 | 0.001253 |
| test_name_generator.test | RUN | 0.182495 | 2.080018 | 0.741207 | 0.001242 | 0.001502 | 0.001206 |
| test_namespaces.test | RUN | 0.138091 | 0.431932 | 0.463487 | 0.001143 | 0.001453 | 0.001239 |
| test_name_generator_md5.test | RUN | 0.191636 | 0.974141 | 0.711058 | 0.001261 | 0.001515 | 0.001192 |
| test_name_generator_sha1.test | RUN | 0.181078 | 3.008189 | 0.693083 | 0.001428 | 0.001565 | 0.001192 |
| test_time_generator.test | RUN | 0.182136 | 0.604510 | 0.656375 | 0.001239 | 0.001475 | 0.001229 |
| test_time_generator_v1.test | RUN | 0.204514 | 0.668462 | 0.730593 | 0.001437 | 0.001994 | 0.001848 |
| test_time_generator_v1_2.test | RUN | 0.200557 | 0.617198 | 0.699175 | 0.001481 | 0.001724 | 0.001572 |
| test_time_generator_v1_3.test | RUN | 0.218408 | 0.650405 | 0.761683 | 0.004642 | 0.004563 | 0.004210 |
| test_time_generator_v6.test | RUN | 0.203444 | 0.657327 | 0.730441 | 0.001588 | 0.001830 | 0.001654 |
| test_time_generator_v6_2.test | RUN | 0.200643 | 0.618104 | 0.696321 | 0.001232 | 0.001767 | 0.001514 |
| test_time_generator_v6_3.test | RUN | 0.217621 | 0.660902 | 0.780914 | 0.004195 | 0.003924 | 0.003718 |
| test_time_generator_v7.test | RUN | 0.201961 | 0.655400 | 0.706862 | 0.001572 | 0.001613 | 0.001490 |
| test_time_generator_v7_2.test | RUN | 0.181190 | 0.579032 | 0.644398 | 0.001268 | 0.001478 | 0.001389 |
| test_time_generator_v7_3.test | RUN | 0.186243 | 0.732825 | 0.670757 | 0.002554 | 0.003150 | 0.002759 |
| test_serialization.test | RUN | 0.336682 | 1.124534 | 1.241990 | 0.001244 | 0.001514 | 0.001225 |
| test_tagging.test | RUN | 0.185889 | 0.700287 | 0.673579 | 0.001228 | 0.001218 | 0.001232 |
| test_uuid_class.test | RUN | 0.196604 | 0.617676 | 0.693076 | 0.001127 | 0.001209 | 0.001241 |
| test_uuid_in_map.test | RUN | 0.216895 | 0.723397 | 0.771629 | 0.001218 | 0.001521 | 0.001236 |
| test_hash.test | RUN | 0.216239 | 0.642328 | 0.706676 | 0.001289 | 0.001636 | 0.001313 |
| test_hash_value.test | RUN | 0.154668 | 0.444079 | 0.517488 | 0.004305 | 0.004286 | 0.004093 |
| test_std_unordered.test | RUN | 0.205307 | 0.727466 | 0.730270 | 0.001284 | 0.001473 | 0.001304 |
| test_boost_unordered.test | RUN | 0.293689 | 0.949046 | 0.944038 | 0.001278 | 0.001642 | 0.001202 |
| test_detail_md5.test | RUN | 0.137287 | 0.448439 | 0.506079 | 0.001173 | 0.001481 | 0.001202 |
| test_detail_sha1.test | RUN | 0.130165 | 0.582044 | 0.467647 | 0.007768 | 0.008267 | 0.007053 |
| test_detail_endian.test | RUN | 0.102383 | 0.325078 | 0.348537 | 0.001088 | 0.001338 | 0.001196 |
| test_detail_chacha20.test | RUN | 0.106891 | 0.401548 | 0.364950 | 0.001195 | 0.001539 | 0.001270 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.091598 | 0.221582 | 0.279190 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.093776 | 0.225255 | 0.280890 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.156608 | 0.448256 | 0.516922 | 0.001125 | 0.001579 | 0.001168 |
| test_bench_random.test | RUN | 0.184168 | 0.592815 | 0.683502 | 0.016665 | 0.017123 | 0.016922 |
| test_entropy_error.test | RUN | 0.088512 | 0.265401 | 0.316199 | 0.001144 | 0.001437 | 0.001267 |
| test_detail_random_provider.test | RUN | 0.177683 | 0.464816 | 0.588121 | 0.001413 | 0.001341 | 0.001255 |
| test_constants.test | RUN | 0.138560 | 0.424545 | 0.472246 | 0.001104 | 0.001535 | 0.000870 |
| test_uuid_cx.test | COMPILE | 0.076752 | 0.191574 | 0.234290 | — | — | — |
| test_uuid_cx2.test | RUN | 0.149310 | 0.493168 | 0.511471 | 0.001253 | 0.001394 | 0.001166 |
| test_uuid_cx3.test | RUN | 0.127412 | 0.372651 | 0.466130 | 0.001071 | 0.001331 | 0.001069 |
| test_uuid_cx3_no_simd.test | RUN | 0.120973 | 0.352613 | 0.406217 | 0.001098 | 0.001147 | 0.001100 |
| test_hash_value_cx.test | RUN | 0.121686 | 0.343152 | 0.418218 | 0.001154 | 0.001486 | 0.001111 |
| test_string_generator_cx.test | RUN | 0.141480 | 0.429816 | 0.479613 | 0.001186 | 0.001265 | 0.001125 |
| test_string_generator_cx2.test | RUN | 0.189186 | 0.537391 | 0.557241 | 0.001205 | 0.001453 | 0.001142 |
| test_constants_cx.test | RUN | 0.117331 | 0.292253 | 0.386194 | 0.001214 | 0.001491 | 0.001101 |
| test_from_chars_cx.test | RUN | 0.162225 | 0.569377 | 0.507510 | 0.001155 | 0.001392 | 0.001142 |
| test_from_chars_cx2.test | RUN | 0.167431 | 0.697609 | 0.563570 | 0.001312 | 0.000853 | 0.001225 |
| test_to_chars_cx.test | RUN | 0.164770 | 0.658029 | 0.617961 | 0.001160 | 0.001288 | 0.000839 |
| test_uuid_from_string_cx.test | RUN | 0.174604 | 0.665294 | 0.571292 | 0.000808 | 0.001007 | 0.000801 |
| quick.test | RUN | 0.176662 | 0.516438 | 0.539390 | 0.000898 | 0.000954 | 0.000833 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.010× | 1.009×, 1.011× | 0.996× |
| clang | 1.000× | 1.000×, 1.001× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000797s | 0.000821s | 0.000761s | byte equality observed |
| test_alignment.test | 10 | 0.000786s | 0.000795s | 0.000785s | byte equality observed |
| test_alignment_2.test | 10 | 0.000783s | 0.000779s | 0.000819s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000742s | 0.000749s | 0.000733s | byte equality observed |
| test_bench_random.test | 2 | 0.016460s | 0.016488s | 0.016510s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000799s | 0.000774s | 0.000769s | byte equality observed |
| test_comparison.test | 10 | 0.000750s | 0.000732s | 0.000733s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000809s | 0.000760s | 0.000798s | byte equality observed |
| test_constants.test | 10 | 0.000842s | 0.000807s | 0.000835s | byte equality observed |
| test_constants_cx.test | 10 | 0.000782s | 0.000799s | 0.000759s | byte equality observed |
| test_data.test | 10 | 0.000814s | 0.000799s | 0.000800s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000809s | 0.000815s | 0.000808s | byte equality observed |
| test_detail_endian.test | 10 | 0.000809s | 0.000803s | 0.000813s | byte equality observed |
| test_detail_md5.test | 10 | 0.000837s | 0.000835s | 0.000806s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000824s | 0.000789s | 0.000799s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005665s | 0.006421s | 0.005772s | byte equality observed |
| test_entropy_error.test | 10 | 0.000759s | 0.000728s | 0.000744s | byte equality observed |
| test_from_chars.test | 10 | 0.000747s | 0.000740s | 0.000748s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000806s | 0.000804s | 0.000827s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000836s | 0.000814s | 0.000860s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000815s | 0.000811s | 0.000819s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000804s | 0.000816s | 0.000790s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000816s | 0.000836s | 0.000807s | byte equality observed |
| test_hash.test | 10 | 0.000800s | 0.000821s | 0.000811s | byte equality observed |
| test_hash_value.test | 6 | 0.003247s | 0.003203s | 0.003125s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000748s | 0.000754s | 0.000768s | byte equality observed |
| test_include1.test | 10 | 0.000345s | 0.000348s | 0.000755s | byte equality observed |
| test_io.test | 10 | 0.000859s | 0.000850s | 0.000863s | byte equality observed |
| test_io_2.test | 10 | 0.000886s | 0.000882s | 0.000901s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000905s | 0.000890s | 0.000923s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000871s | 0.000857s | 0.000853s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000819s | 0.000785s | 0.000799s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000830s | 0.000803s | 0.000823s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000813s | 0.000825s | 0.000825s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000835s | 0.000845s | 0.000834s | byte equality observed |
| test_namespaces.test | 10 | 0.000821s | 0.000823s | 0.000798s | byte equality observed |
| test_nil_generator.test | 10 | 0.000785s | 0.000821s | 0.000802s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000759s | 0.000767s | 0.000780s | byte equality observed |
| test_random_generator.test | 5 | 0.003844s | 0.003827s | 0.003838s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000766s | 0.000746s | 0.000740s | byte equality observed |
| test_serialization.test | 10 | 0.000869s | 0.000875s | 0.000848s | byte equality observed |
| test_std_unordered.test | 10 | 0.000855s | 0.000888s | 0.000832s | byte equality observed |
| test_string_generator.test | 10 | 0.000861s | 0.000888s | 0.000861s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000800s | 0.000810s | 0.000806s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000798s | 0.000823s | 0.000826s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000796s | 0.000818s | 0.000842s | byte equality observed |
| test_tagging.test | 10 | 0.000831s | 0.000822s | 0.000819s | byte equality observed |
| test_time_generator.test | 10 | 0.000834s | 0.000812s | 0.000828s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001133s | 0.001223s | 0.001236s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.000998s | 0.001032s | 0.001029s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004453s | 0.004737s | 0.004128s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001177s | 0.001241s | 0.001253s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001018s | 0.001039s | 0.001063s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.004958s | 0.004444s | 0.004757s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001000s | 0.001034s | 0.001058s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000860s | 0.000848s | 0.000845s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002377s | 0.002354s | 0.002378s | byte equality observed |
| test_to_chars.test | 10 | 0.000808s | 0.000814s | 0.000819s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000793s | 0.000817s | 0.000807s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000819s | 0.000818s | 0.000816s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000821s | 0.000821s | 0.000793s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000815s | 0.000777s | 0.000825s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000856s | 0.000837s | 0.000840s | byte equality observed |
| test_uuid.test | 10 | 0.000808s | 0.000766s | 0.000812s | byte equality observed |
| test_uuid_2.test | 10 | 0.000794s | 0.000789s | 0.000834s | byte equality observed |
| test_uuid_3.test | 10 | 0.000793s | 0.000798s | 0.000789s | byte equality observed |
| test_uuid_class.test | 10 | 0.000819s | 0.000827s | 0.000812s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000803s | 0.000809s | 0.000812s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000832s | 0.000826s | 0.000799s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000818s | 0.000814s | 0.000837s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000794s | 0.000807s | 0.000826s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000804s | 0.000789s | 0.000812s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000949s | 0.000962s | 0.000979s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000853s | 0.000853s | 0.000868s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000801s | 0.000789s | 0.000787s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000787s | 0.000798s | 0.000839s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000787s | 0.000798s | 0.000805s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50993737526).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
