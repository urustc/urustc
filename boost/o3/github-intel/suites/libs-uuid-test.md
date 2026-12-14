# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.341898 | 0.795776 | 1.093901 | 0.000534 | 0.000537 | 0.001202 |
| test_uuid.test | RUN | 0.215978 | 0.659297 | 0.804369 | 0.001251 | 0.001222 | 0.001237 |
| test_uuid_no_simd.test | RUN | 0.208311 | 0.642185 | 0.709579 | 0.001296 | 0.001237 | 0.001077 |
| test_uuid_2.test | RUN | 0.148418 | 0.481169 | 0.524218 | 0.001232 | 0.001191 | 0.001282 |
| test_uuid_3.test | RUN | 0.125848 | 0.328327 | 0.428666 | 0.001294 | 0.001297 | 0.001244 |
| test_alignment.test | RUN | 0.117890 | 0.299396 | 0.384375 | 0.001304 | 0.001245 | 0.001335 |
| test_alignment_2.test | RUN | 0.111502 | 0.284757 | 0.385609 | 0.001255 | 0.001096 | 0.001093 |
| test_attribute_packed.test | RUN | 0.115521 | 0.301085 | 0.380133 | 0.001302 | 0.001328 | 0.001125 |
| test_pragma_pack.test | RUN | 0.113848 | 0.296068 | 0.385392 | 0.001198 | 0.001222 | 0.001184 |
| test_data.test | RUN | 0.138111 | 0.554980 | 0.542383 | 0.001295 | 0.001235 | 0.001230 |
| test_comparison.test | RUN | 0.196353 | 0.637521 | 0.737632 | 0.001375 | 0.001368 | 0.001244 |
| test_comparison_no_simd.test | RUN | 0.196828 | 0.732439 | 0.668972 | 0.001310 | 0.001186 | 0.001303 |
| test_io.test | RUN | 0.256951 | 1.239794 | 1.123735 | 0.001357 | 0.001364 | 0.001544 |
| test_io_no_simd.test | RUN | 0.250130 | 1.242653 | 1.078265 | 0.001188 | 0.001343 | 0.001414 |
| test_io_2.test | RUN | 0.200462 | 1.299550 | 0.796792 | 0.001370 | 0.001306 | 0.001316 |
| test_io_2_no_simd.test | RUN | 0.181553 | 1.218184 | 0.731928 | 0.001400 | 0.001385 | 0.001146 |
| test_to_chars.test | RUN | 0.178109 | 0.805593 | 0.735144 | 0.001341 | 0.001399 | 0.001192 |
| test_to_chars_no_simd.test | RUN | 0.180283 | 0.815296 | 0.695768 | 0.001385 | 0.001338 | 0.001328 |
| test_to_chars_2.test | RUN | 0.222750 | 1.491250 | 0.876009 | 0.001384 | 0.001238 | 0.001278 |
| test_to_chars_2_no_simd.test | RUN | 0.231911 | 1.581482 | 0.797426 | 0.001247 | 0.001256 | 0.001288 |
| test_to_chars_3.test | RUN | 0.149906 | 0.520641 | 0.513065 | 0.001249 | 0.001306 | 0.001196 |
| test_from_chars.test | RUN | 0.166193 | 0.753081 | 0.596442 | 0.001254 | 0.001132 | 0.001128 |
| test_from_chars_no_simd.test | RUN | 0.135380 | 0.600420 | 0.502284 | 0.001228 | 0.001232 | 0.001110 |
| test_from_chars_2.test | RUN | 0.160631 | 0.696383 | 0.577244 | 0.001048 | 0.001151 | 0.001085 |
| test_from_chars_2_no_simd.test | RUN | 0.130858 | 0.531981 | 0.480199 | 0.001206 | 0.001230 | 0.001280 |
| test_uuid_from_string.test | RUN | 0.186153 | 0.775401 | 0.715771 | 0.001329 | 0.001193 | 0.001227 |
| test_uuid_from_string_2.test | RUN | 0.165776 | 0.708236 | 0.607172 | 0.001286 | 0.001762 | 0.001498 |
| test_uuid_from_string_3.test | RUN | 0.166149 | 0.707768 | 0.627907 | 0.001188 | 0.001470 | 0.001491 |
| test_uuid_clock.test | RUN | 0.105333 | 0.288569 | 0.369238 | 0.001031 | 0.001243 | 0.001231 |
| test_nil_generator.test | RUN | 0.121346 | 0.336023 | 0.428651 | 0.001228 | 0.001271 | 0.001375 |
| test_string_generator.test | RUN | 0.162698 | 0.569129 | 0.603286 | 0.001434 | 0.001274 | 0.001211 |
| test_string_generator_2.test | RUN | 0.199964 | 0.803734 | 0.663740 | 0.001163 | 0.001204 | 0.001153 |
| test_random_generator.test | RUN | 0.271091 | 1.530167 | 1.004785 | 0.004453 | 0.004461 | 0.004553 |
| test_random_generator_2.test | RUN | 0.195312 | 0.585774 | 0.677995 | 0.001270 | 0.001324 | 0.001378 |
| test_name_generator.test | RUN | 0.179443 | 2.005738 | 0.734758 | 0.001293 | 0.001243 | 0.001183 |
| test_namespaces.test | RUN | 0.143203 | 0.421373 | 0.475582 | 0.001173 | 0.001238 | 0.001143 |
| test_name_generator_md5.test | RUN | 0.181044 | 0.947502 | 0.721309 | 0.001225 | 0.001154 | 0.001227 |
| test_name_generator_sha1.test | RUN | 0.173632 | 2.938800 | 0.702155 | 0.001185 | 0.001383 | 0.001276 |
| test_time_generator.test | RUN | 0.184348 | 0.586242 | 0.666281 | 0.001017 | 0.001368 | 0.001160 |
| test_time_generator_v1.test | RUN | 0.208661 | 0.643874 | 0.738949 | 0.001544 | 0.001692 | 0.001776 |
| test_time_generator_v1_2.test | RUN | 0.202468 | 0.600269 | 0.702046 | 0.001596 | 0.001659 | 0.001775 |
| test_time_generator_v1_3.test | RUN | 0.221917 | 0.638660 | 0.782125 | 0.003370 | 0.003656 | 0.004471 |
| test_time_generator_v6.test | RUN | 0.207290 | 0.644504 | 0.745901 | 0.001646 | 0.001772 | 0.001718 |
| test_time_generator_v6_2.test | RUN | 0.202789 | 0.606561 | 0.696484 | 0.001382 | 0.001516 | 0.001384 |
| test_time_generator_v6_3.test | RUN | 0.221051 | 0.642486 | 0.788704 | 0.003754 | 0.003212 | 0.005434 |
| test_time_generator_v7.test | RUN | 0.196484 | 0.635435 | 0.727664 | 0.001103 | 0.001405 | 0.001327 |
| test_time_generator_v7_2.test | RUN | 0.186236 | 0.562159 | 0.673955 | 0.001353 | 0.001430 | 0.001263 |
| test_time_generator_v7_3.test | RUN | 0.185508 | 0.719775 | 0.659138 | 0.002716 | 0.002914 | 0.002764 |
| test_serialization.test | RUN | 0.337009 | 1.099640 | 1.257402 | 0.001336 | 0.001512 | 0.001352 |
| test_tagging.test | RUN | 0.188091 | 0.675848 | 0.676893 | 0.001135 | 0.001220 | 0.001503 |
| test_uuid_class.test | RUN | 0.195946 | 0.599040 | 0.704657 | 0.001133 | 0.001149 | 0.001389 |
| test_uuid_in_map.test | RUN | 0.216917 | 0.691197 | 0.786217 | 0.001255 | 0.001319 | 0.001298 |
| test_hash.test | RUN | 0.219265 | 0.617994 | 0.730799 | 0.001206 | 0.001343 | 0.001326 |
| test_hash_value.test | RUN | 0.154554 | 0.435466 | 0.541401 | 0.003765 | 0.004135 | 0.004142 |
| test_std_unordered.test | RUN | 0.206549 | 0.708322 | 0.726077 | 0.001328 | 0.001272 | 0.001427 |
| test_boost_unordered.test | RUN | 0.282777 | 0.913046 | 0.950898 | 0.001293 | 0.001294 | 0.001096 |
| test_detail_md5.test | RUN | 0.133632 | 0.434218 | 0.534244 | 0.001164 | 0.001289 | 0.001371 |
| test_detail_sha1.test | RUN | 0.127117 | 0.564122 | 0.474762 | 0.008676 | 0.008296 | 0.007244 |
| test_detail_endian.test | RUN | 0.094254 | 0.313673 | 0.341430 | 0.001191 | 0.001222 | 0.001273 |
| test_detail_chacha20.test | RUN | 0.109167 | 0.391098 | 0.358220 | 0.001133 | 0.001184 | 0.001365 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.093992 | 0.215127 | 0.284650 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.093516 | 0.218005 | 0.288844 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.164927 | 0.436690 | 0.527466 | 0.001288 | 0.001379 | 0.001202 |
| test_bench_random.test | RUN | 0.181916 | 0.572693 | 0.683621 | 0.017406 | 0.017368 | 0.017324 |
| test_entropy_error.test | RUN | 0.093310 | 0.259089 | 0.316187 | 0.001270 | 0.001130 | 0.001198 |
| test_detail_random_provider.test | RUN | 0.182091 | 0.448687 | 0.591614 | 0.001301 | 0.001388 | 0.001086 |
| test_constants.test | RUN | 0.138318 | 0.417742 | 0.486602 | 0.001194 | 0.001259 | 0.001178 |
| test_uuid_cx.test | COMPILE | 0.081464 | 0.192933 | 0.238148 | — | — | — |
| test_uuid_cx2.test | RUN | 0.149590 | 0.484808 | 0.520730 | 0.001241 | 0.001285 | 0.001242 |
| test_uuid_cx3.test | RUN | 0.128579 | 0.364574 | 0.475410 | 0.001269 | 0.001111 | 0.001098 |
| test_uuid_cx3_no_simd.test | RUN | 0.127666 | 0.351355 | 0.421399 | 0.001074 | 0.001205 | 0.001211 |
| test_hash_value_cx.test | RUN | 0.123187 | 0.324874 | 0.409544 | 0.001123 | 0.001272 | 0.001098 |
| test_string_generator_cx.test | RUN | 0.144059 | 0.418116 | 0.494643 | 0.001185 | 0.001116 | 0.001170 |
| test_string_generator_cx2.test | RUN | 0.178908 | 0.525123 | 0.555585 | 0.001151 | 0.001256 | 0.001141 |
| test_constants_cx.test | RUN | 0.116895 | 0.283338 | 0.388805 | 0.001269 | 0.001222 | 0.001276 |
| test_from_chars_cx.test | RUN | 0.150264 | 0.544982 | 0.521915 | 0.001136 | 0.001383 | 0.001222 |
| test_from_chars_cx2.test | RUN | 0.154251 | 0.692700 | 0.573207 | 0.001347 | 0.001171 | 0.001176 |
| test_to_chars_cx.test | RUN | 0.157173 | 0.639336 | 0.625320 | 0.001346 | 0.001407 | 0.001199 |
| test_uuid_from_string_cx.test | RUN | 0.161634 | 0.656905 | 0.609780 | 0.000872 | 0.000855 | 0.000854 |
| quick.test | RUN | 0.177148 | 0.509564 | 0.559722 | 0.000836 | 0.000821 | 0.000866 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 0.996×, 1.008× | 1.003× |
| clang | 1.004× | 1.006×, 1.002× | 1.002× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000812s | 0.000801s | 0.000793s | byte equality observed |
| test_alignment.test | 10 | 0.000789s | 0.000801s | 0.000811s | byte equality observed |
| test_alignment_2.test | 10 | 0.000796s | 0.000774s | 0.000821s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000752s | 0.000760s | 0.000761s | byte equality observed |
| test_bench_random.test | 2 | 0.016877s | 0.016861s | 0.016893s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000806s | 0.000803s | 0.000803s | byte equality observed |
| test_comparison.test | 10 | 0.000763s | 0.000749s | 0.000750s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000796s | 0.000767s | 0.000827s | byte equality observed |
| test_constants.test | 10 | 0.000817s | 0.000795s | 0.000834s | byte equality observed |
| test_constants_cx.test | 10 | 0.000785s | 0.000801s | 0.000807s | byte equality observed |
| test_data.test | 10 | 0.000807s | 0.000812s | 0.000801s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000812s | 0.000822s | 0.000785s | byte equality observed |
| test_detail_endian.test | 10 | 0.000818s | 0.000806s | 0.000804s | byte equality observed |
| test_detail_md5.test | 10 | 0.000847s | 0.000802s | 0.000832s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000805s | 0.000806s | 0.000834s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005498s | 0.006404s | 0.005747s | byte equality observed |
| test_entropy_error.test | 10 | 0.000767s | 0.000755s | 0.000767s | byte equality observed |
| test_from_chars.test | 10 | 0.000779s | 0.000747s | 0.000769s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000796s | 0.000794s | 0.000816s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000816s | 0.000812s | 0.000828s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000798s | 0.000807s | 0.000831s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000816s | 0.000834s | 0.000829s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000848s | 0.000849s | 0.000855s | byte equality observed |
| test_hash.test | 10 | 0.000815s | 0.000838s | 0.000851s | byte equality observed |
| test_hash_value.test | 6 | 0.003246s | 0.003212s | 0.003182s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000767s | 0.000756s | 0.000762s | byte equality observed |
| test_include1.test | 10 | 0.000351s | 0.000336s | 0.000751s | byte equality observed |
| test_io.test | 10 | 0.000850s | 0.000869s | 0.000890s | byte equality observed |
| test_io_2.test | 10 | 0.000907s | 0.000886s | 0.000891s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000912s | 0.000898s | 0.000895s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000877s | 0.000871s | 0.000831s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000815s | 0.000797s | 0.000809s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000847s | 0.000819s | 0.000837s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000833s | 0.000822s | 0.000830s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000846s | 0.000844s | 0.000828s | byte equality observed |
| test_namespaces.test | 10 | 0.000816s | 0.000815s | 0.000811s | byte equality observed |
| test_nil_generator.test | 10 | 0.000829s | 0.000827s | 0.000803s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000767s | 0.000782s | 0.000769s | byte equality observed |
| test_random_generator.test | 5 | 0.003949s | 0.003928s | 0.003917s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000763s | 0.000756s | 0.000759s | byte equality observed |
| test_serialization.test | 10 | 0.000873s | 0.000866s | 0.000894s | byte equality observed |
| test_std_unordered.test | 10 | 0.000890s | 0.000845s | 0.000870s | byte equality observed |
| test_string_generator.test | 10 | 0.000889s | 0.000872s | 0.000891s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000805s | 0.000847s | 0.000834s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000816s | 0.000797s | 0.000822s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000830s | 0.000812s | 0.000830s | byte equality observed |
| test_tagging.test | 10 | 0.000847s | 0.000831s | 0.000843s | byte equality observed |
| test_time_generator.test | 10 | 0.000840s | 0.000822s | 0.000840s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001140s | 0.001222s | 0.001249s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001001s | 0.001041s | 0.001044s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004569s | 0.004556s | 0.004409s | byte equality observed |
| test_time_generator_v6.test | 9 | 0.001193s | 0.001249s | 0.001264s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001023s | 0.001075s | 0.001072s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004731s | 0.004531s | 0.004811s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001011s | 0.001043s | 0.001037s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000854s | 0.000855s | 0.000879s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002423s | 0.002406s | 0.002412s | byte equality observed |
| test_to_chars.test | 10 | 0.000830s | 0.000831s | 0.000824s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000793s | 0.000807s | 0.000788s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000835s | 0.000818s | 0.000813s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000813s | 0.000861s | 0.000842s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000838s | 0.000824s | 0.000813s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000871s | 0.000856s | 0.000847s | byte equality observed |
| test_uuid.test | 10 | 0.000832s | 0.000816s | 0.000834s | byte equality observed |
| test_uuid_2.test | 10 | 0.000828s | 0.000796s | 0.000829s | byte equality observed |
| test_uuid_3.test | 10 | 0.000823s | 0.000798s | 0.000814s | byte equality observed |
| test_uuid_class.test | 10 | 0.000847s | 0.000821s | 0.000838s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000834s | 0.000827s | 0.000852s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000844s | 0.000844s | 0.000838s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000825s | 0.000819s | 0.000821s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000814s | 0.000822s | 0.000825s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000834s | 0.000817s | 0.000808s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000987s | 0.000970s | 0.000994s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000881s | 0.000867s | 0.000877s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000816s | 0.000825s | 0.000819s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000815s | 0.000805s | 0.000830s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000834s | 0.000797s | 0.000821s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49204635767).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
