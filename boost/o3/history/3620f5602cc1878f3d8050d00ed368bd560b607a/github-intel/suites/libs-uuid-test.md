# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.330398 | 0.787034 | 1.067185 | 0.000449 | 0.000479 | 0.001126 |
| test_uuid.test | RUN | 0.205069 | 0.658513 | 0.762268 | 0.001261 | 0.001302 | 0.001186 |
| test_uuid_no_simd.test | RUN | 0.206106 | 0.634910 | 0.693834 | 0.001193 | 0.001123 | 0.001101 |
| test_uuid_2.test | RUN | 0.145724 | 0.477537 | 0.510335 | 0.001114 | 0.001277 | 0.001253 |
| test_uuid_3.test | RUN | 0.119769 | 0.334182 | 0.398985 | 0.001072 | 0.001176 | 0.001062 |
| test_alignment.test | RUN | 0.109256 | 0.296606 | 0.364432 | 0.001198 | 0.001210 | 0.001059 |
| test_alignment_2.test | RUN | 0.110183 | 0.285682 | 0.370458 | 0.001073 | 0.001287 | 0.001156 |
| test_attribute_packed.test | RUN | 0.109149 | 0.295726 | 0.352260 | 0.001116 | 0.001301 | 0.001086 |
| test_pragma_pack.test | RUN | 0.104488 | 0.300620 | 0.366893 | 0.001130 | 0.000946 | 0.001069 |
| test_data.test | RUN | 0.131880 | 0.545691 | 0.524362 | 0.001116 | 0.001308 | 0.001087 |
| test_comparison.test | RUN | 0.188115 | 0.635055 | 0.720285 | 0.001090 | 0.001295 | 0.001040 |
| test_comparison_no_simd.test | RUN | 0.187025 | 0.726271 | 0.648171 | 0.001194 | 0.001222 | 0.001262 |
| test_io.test | RUN | 0.252454 | 1.239965 | 1.076585 | 0.001421 | 0.001416 | 0.001133 |
| test_io_no_simd.test | RUN | 0.243993 | 1.241054 | 1.033861 | 0.001150 | 0.001198 | 0.001212 |
| test_io_2.test | RUN | 0.192525 | 1.266886 | 0.766048 | 0.001050 | 0.001373 | 0.001237 |
| test_io_2_no_simd.test | RUN | 0.176449 | 1.206145 | 0.693339 | 0.001313 | 0.001317 | 0.001437 |
| test_to_chars.test | RUN | 0.174410 | 0.809024 | 0.707882 | 0.001227 | 0.001371 | 0.001268 |
| test_to_chars_no_simd.test | RUN | 0.172047 | 0.808256 | 0.686516 | 0.001308 | 0.001275 | 0.001181 |
| test_to_chars_2.test | RUN | 0.221218 | 1.459587 | 0.848357 | 0.001200 | 0.001272 | 0.001339 |
| test_to_chars_2_no_simd.test | RUN | 0.226465 | 1.569436 | 0.768168 | 0.001094 | 0.001325 | 0.001047 |
| test_to_chars_3.test | RUN | 0.144833 | 0.508974 | 0.515002 | 0.001131 | 0.001295 | 0.001100 |
| test_from_chars.test | RUN | 0.158744 | 0.744425 | 0.583251 | 0.001118 | 0.001135 | 0.001099 |
| test_from_chars_no_simd.test | RUN | 0.132875 | 0.588549 | 0.486697 | 0.001092 | 0.001237 | 0.001188 |
| test_from_chars_2.test | RUN | 0.156777 | 0.698740 | 0.574470 | 0.001172 | 0.001183 | 0.001085 |
| test_from_chars_2_no_simd.test | RUN | 0.127375 | 0.526666 | 0.459398 | 0.001143 | 0.001181 | 0.001020 |
| test_uuid_from_string.test | RUN | 0.184029 | 0.765165 | 0.694010 | 0.001060 | 0.001243 | 0.001080 |
| test_uuid_from_string_2.test | RUN | 0.160088 | 0.693919 | 0.589222 | 0.001274 | 0.001510 | 0.001283 |
| test_uuid_from_string_3.test | RUN | 0.165452 | 0.697929 | 0.611676 | 0.001195 | 0.001292 | 0.001209 |
| test_uuid_clock.test | RUN | 0.102613 | 0.277424 | 0.357125 | 0.001154 | 0.001370 | 0.001164 |
| test_nil_generator.test | RUN | 0.119560 | 0.331376 | 0.409052 | 0.001130 | 0.001166 | 0.001299 |
| test_string_generator.test | RUN | 0.159118 | 0.559657 | 0.591731 | 0.001240 | 0.001252 | 0.001272 |
| test_string_generator_2.test | RUN | 0.199220 | 0.781840 | 0.654632 | 0.001218 | 0.001322 | 0.001224 |
| test_random_generator.test | RUN | 0.261844 | 1.510752 | 0.973307 | 0.004166 | 0.004124 | 0.004266 |
| test_random_generator_2.test | RUN | 0.193448 | 0.577047 | 0.658687 | 0.001166 | 0.001226 | 0.001080 |
| test_name_generator.test | RUN | 0.173222 | 1.972921 | 0.714811 | 0.001175 | 0.001351 | 0.001105 |
| test_namespaces.test | RUN | 0.138487 | 0.413718 | 0.464822 | 0.001215 | 0.001205 | 0.001097 |
| test_name_generator_md5.test | RUN | 0.171906 | 0.928185 | 0.707883 | 0.001181 | 0.001237 | 0.001166 |
| test_name_generator_sha1.test | RUN | 0.171504 | 2.906136 | 0.687412 | 0.001065 | 0.001483 | 0.001154 |
| test_time_generator.test | RUN | 0.183205 | 0.569624 | 0.642068 | 0.001191 | 0.001264 | 0.001169 |
| test_time_generator_v1.test | RUN | 0.203595 | 0.638072 | 0.721490 | 0.001625 | 0.001734 | 0.001724 |
| test_time_generator_v1_2.test | RUN | 0.203878 | 0.599996 | 0.682636 | 0.001558 | 0.001594 | 0.001460 |
| test_time_generator_v1_3.test | RUN | 0.220667 | 0.626513 | 0.749825 | 0.003523 | 0.003306 | 0.002727 |
| test_time_generator_v6.test | RUN | 0.205794 | 0.634681 | 0.726393 | 0.001682 | 0.001867 | 0.001678 |
| test_time_generator_v6_2.test | RUN | 0.206491 | 0.591909 | 0.683546 | 0.001448 | 0.001512 | 0.001476 |
| test_time_generator_v6_3.test | RUN | 0.219836 | 0.626807 | 0.765187 | 0.004576 | 0.003412 | 0.005521 |
| test_time_generator_v7.test | RUN | 0.196933 | 0.629868 | 0.700329 | 0.001536 | 0.001448 | 0.001423 |
| test_time_generator_v7_2.test | RUN | 0.184829 | 0.551454 | 0.640510 | 0.001348 | 0.001416 | 0.001235 |
| test_time_generator_v7_3.test | RUN | 0.187912 | 0.710979 | 0.659800 | 0.002605 | 0.002730 | 0.002644 |
| test_serialization.test | RUN | 0.332438 | 1.075654 | 1.206329 | 0.001275 | 0.001277 | 0.001362 |
| test_tagging.test | RUN | 0.186611 | 0.674319 | 0.647946 | 0.001195 | 0.001156 | 0.001192 |
| test_uuid_class.test | RUN | 0.192144 | 0.596323 | 0.703632 | 0.001166 | 0.001133 | 0.001217 |
| test_uuid_in_map.test | RUN | 0.213652 | 0.685440 | 0.754106 | 0.001072 | 0.001138 | 0.001173 |
| test_hash.test | RUN | 0.208046 | 0.619715 | 0.697341 | 0.001215 | 0.001283 | 0.001206 |
| test_hash_value.test | RUN | 0.146649 | 0.426658 | 0.516925 | 0.004276 | 0.004140 | 0.003952 |
| test_std_unordered.test | RUN | 0.198379 | 0.700504 | 0.711745 | 0.001415 | 0.001336 | 0.001394 |
| test_boost_unordered.test | RUN | 0.272261 | 0.894768 | 0.934581 | 0.001326 | 0.001292 | 0.001177 |
| test_detail_md5.test | RUN | 0.130983 | 0.428359 | 0.515035 | 0.001241 | 0.001256 | 0.001240 |
| test_detail_sha1.test | RUN | 0.118995 | 0.557603 | 0.470486 | 0.007538 | 0.008052 | 0.006841 |
| test_detail_endian.test | RUN | 0.095487 | 0.315936 | 0.355185 | 0.001208 | 0.001201 | 0.001153 |
| test_detail_chacha20.test | RUN | 0.104331 | 0.390283 | 0.349257 | 0.001149 | 0.001154 | 0.001137 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.092075 | 0.216642 | 0.284331 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.089896 | 0.217447 | 0.285515 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.159222 | 0.420554 | 0.485743 | 0.001128 | 0.001104 | 0.001262 |
| test_bench_random.test | RUN | 0.179983 | 0.570479 | 0.672284 | 0.016300 | 0.016446 | 0.016239 |
| test_entropy_error.test | RUN | 0.089285 | 0.258195 | 0.307403 | 0.001226 | 0.001121 | 0.001219 |
| test_detail_random_provider.test | RUN | 0.177120 | 0.443743 | 0.580182 | 0.001127 | 0.001275 | 0.001220 |
| test_constants.test | RUN | 0.138585 | 0.415487 | 0.467180 | 0.001139 | 0.001294 | 0.001089 |
| test_uuid_cx.test | COMPILE | 0.077997 | 0.189961 | 0.233528 | — | — | — |
| test_uuid_cx2.test | RUN | 0.146858 | 0.476280 | 0.515410 | 0.001378 | 0.001165 | 0.001139 |
| test_uuid_cx3.test | RUN | 0.123137 | 0.368861 | 0.465677 | 0.001222 | 0.001315 | 0.001039 |
| test_uuid_cx3_no_simd.test | RUN | 0.117373 | 0.347275 | 0.406496 | 0.001070 | 0.001068 | 0.001075 |
| test_hash_value_cx.test | RUN | 0.120619 | 0.323236 | 0.415741 | 0.001076 | 0.001124 | 0.001072 |
| test_string_generator_cx.test | RUN | 0.138243 | 0.415689 | 0.475944 | 0.001363 | 0.001112 | 0.001155 |
| test_string_generator_cx2.test | RUN | 0.177398 | 0.511831 | 0.552788 | 0.001232 | 0.001143 | 0.001078 |
| test_constants_cx.test | RUN | 0.115421 | 0.278992 | 0.383862 | 0.001098 | 0.001303 | 0.001065 |
| test_from_chars_cx.test | RUN | 0.144680 | 0.552855 | 0.504241 | 0.001118 | 0.001224 | 0.001116 |
| test_from_chars_cx2.test | RUN | 0.150125 | 0.683640 | 0.561954 | 0.001344 | 0.001046 | 0.001205 |
| test_to_chars_cx.test | RUN | 0.158173 | 0.632055 | 0.614205 | 0.001249 | 0.001252 | 0.000827 |
| test_uuid_from_string_cx.test | RUN | 0.161249 | 0.639084 | 0.590147 | 0.000844 | 0.000871 | 0.000826 |
| quick.test | RUN | 0.177575 | 0.484944 | 0.547824 | 0.000819 | 0.000768 | 0.000815 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008× | 1.006×, 1.009× | 0.992× |
| clang | 1.007× | 1.002×, 1.012× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000781s | 0.000769s | 0.000801s | byte equality observed |
| test_alignment.test | 10 | 0.000777s | 0.000755s | 0.000780s | byte equality observed |
| test_alignment_2.test | 10 | 0.000767s | 0.000758s | 0.000809s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000714s | 0.000732s | 0.000756s | byte equality observed |
| test_bench_random.test | 2 | 0.015781s | 0.015787s | 0.015790s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000773s | 0.000750s | 0.000766s | byte equality observed |
| test_comparison.test | 10 | 0.000723s | 0.000719s | 0.000725s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000781s | 0.000732s | 0.000755s | byte equality observed |
| test_constants.test | 10 | 0.000807s | 0.000779s | 0.000785s | byte equality observed |
| test_constants_cx.test | 10 | 0.000755s | 0.000735s | 0.000775s | byte equality observed |
| test_data.test | 10 | 0.000778s | 0.000766s | 0.000795s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000769s | 0.000778s | 0.000806s | byte equality observed |
| test_detail_endian.test | 10 | 0.000777s | 0.000793s | 0.000786s | byte equality observed |
| test_detail_md5.test | 10 | 0.000788s | 0.000823s | 0.000800s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000794s | 0.000777s | 0.000789s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005557s | 0.006419s | 0.005688s | byte equality observed |
| test_entropy_error.test | 10 | 0.000730s | 0.000717s | 0.000737s | byte equality observed |
| test_from_chars.test | 10 | 0.000733s | 0.000722s | 0.000731s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000774s | 0.000779s | 0.000797s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000784s | 0.000797s | 0.000814s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000788s | 0.000827s | 0.000811s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000800s | 0.000841s | 0.000790s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000806s | 0.000817s | 0.000778s | byte equality observed |
| test_hash.test | 10 | 0.000797s | 0.000838s | 0.000795s | byte equality observed |
| test_hash_value.test | 6 | 0.003216s | 0.003202s | 0.003139s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000740s | 0.000732s | 0.000732s | byte equality observed |
| test_include1.test | 10 | 0.000345s | 0.000345s | 0.000735s | byte equality observed |
| test_io.test | 10 | 0.000837s | 0.000839s | 0.000840s | byte equality observed |
| test_io_2.test | 10 | 0.000840s | 0.000881s | 0.000878s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000877s | 0.000880s | 0.000887s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000832s | 0.000868s | 0.000840s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000803s | 0.000798s | 0.000791s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000825s | 0.000817s | 0.000811s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000843s | 0.000812s | 0.000808s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000823s | 0.000827s | 0.000833s | byte equality observed |
| test_namespaces.test | 10 | 0.000817s | 0.000773s | 0.000809s | byte equality observed |
| test_nil_generator.test | 10 | 0.000790s | 0.000776s | 0.000803s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000747s | 0.000727s | 0.000745s | byte equality observed |
| test_random_generator.test | 5 | 0.003698s | 0.003701s | 0.003693s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000757s | 0.000721s | 0.000736s | byte equality observed |
| test_serialization.test | 10 | 0.000847s | 0.000829s | 0.000845s | byte equality observed |
| test_std_unordered.test | 10 | 0.000818s | 0.000841s | 0.000845s | byte equality observed |
| test_string_generator.test | 10 | 0.000839s | 0.000850s | 0.000861s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000804s | 0.000793s | 0.000790s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000783s | 0.000776s | 0.000772s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000797s | 0.000803s | 0.000783s | byte equality observed |
| test_tagging.test | 10 | 0.000818s | 0.000801s | 0.000802s | byte equality observed |
| test_time_generator.test | 10 | 0.000824s | 0.000815s | 0.000815s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001115s | 0.001216s | 0.001219s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.000975s | 0.000982s | 0.001017s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004464s | 0.004106s | 0.004730s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001138s | 0.001193s | 0.001231s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.000991s | 0.001010s | 0.001030s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.004761s | 0.004575s | 0.004542s | byte equality observed |
| test_time_generator_v7.test | 7 | 0.000977s | 0.001021s | 0.001024s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000827s | 0.000815s | 0.000823s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002297s | 0.002313s | 0.002285s | byte equality observed |
| test_to_chars.test | 10 | 0.000801s | 0.000806s | 0.000798s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000798s | 0.000825s | 0.000778s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000779s | 0.000827s | 0.000796s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000803s | 0.000809s | 0.000800s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000794s | 0.000807s | 0.000793s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000823s | 0.000826s | 0.000832s | byte equality observed |
| test_uuid.test | 10 | 0.000787s | 0.000781s | 0.000777s | byte equality observed |
| test_uuid_2.test | 10 | 0.000780s | 0.000803s | 0.000812s | byte equality observed |
| test_uuid_3.test | 10 | 0.000764s | 0.000804s | 0.000800s | byte equality observed |
| test_uuid_class.test | 10 | 0.000802s | 0.000801s | 0.000843s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000774s | 0.000769s | 0.000814s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000811s | 0.000791s | 0.000795s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000778s | 0.000790s | 0.000759s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000767s | 0.000806s | 0.000790s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000800s | 0.000771s | 0.000802s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000959s | 0.000921s | 0.000975s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000844s | 0.000849s | 0.000852s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000784s | 0.000773s | 0.000761s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000812s | 0.000775s | 0.000771s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000783s | 0.000806s | 0.000759s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49331661399).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
