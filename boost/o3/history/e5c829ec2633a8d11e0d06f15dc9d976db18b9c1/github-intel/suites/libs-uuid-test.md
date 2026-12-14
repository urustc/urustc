# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.328966 | 0.798654 | 1.090111 | 0.000507 | 0.000521 | 0.001268 |
| test_uuid.test | RUN | 0.206128 | 0.659219 | 0.788370 | 0.001191 | 0.001205 | 0.001229 |
| test_uuid_no_simd.test | RUN | 0.205081 | 0.643543 | 0.699913 | 0.001270 | 0.001371 | 0.001039 |
| test_uuid_2.test | RUN | 0.146917 | 0.490140 | 0.525284 | 0.001252 | 0.001205 | 0.001137 |
| test_uuid_3.test | RUN | 0.120282 | 0.329086 | 0.420001 | 0.001166 | 0.001258 | 0.001111 |
| test_alignment.test | RUN | 0.110248 | 0.295949 | 0.367599 | 0.001255 | 0.001167 | 0.001319 |
| test_alignment_2.test | RUN | 0.110180 | 0.296195 | 0.379695 | 0.001138 | 0.001127 | 0.001148 |
| test_attribute_packed.test | RUN | 0.111395 | 0.298205 | 0.362943 | 0.001057 | 0.001457 | 0.001260 |
| test_pragma_pack.test | RUN | 0.109805 | 0.299342 | 0.392711 | 0.001225 | 0.001456 | 0.001189 |
| test_data.test | RUN | 0.132721 | 0.560303 | 0.525581 | 0.001153 | 0.001325 | 0.001312 |
| test_comparison.test | RUN | 0.192951 | 0.649791 | 0.705644 | 0.001171 | 0.001285 | 0.001111 |
| test_comparison_no_simd.test | RUN | 0.189404 | 0.732722 | 0.669271 | 0.001268 | 0.001221 | 0.001168 |
| test_io.test | RUN | 0.245962 | 1.252321 | 1.135983 | 0.001248 | 0.001574 | 0.001286 |
| test_io_no_simd.test | RUN | 0.246534 | 1.248988 | 1.051518 | 0.001136 | 0.001378 | 0.001407 |
| test_io_2.test | RUN | 0.193838 | 1.296484 | 0.778992 | 0.001170 | 0.001542 | 0.001377 |
| test_io_2_no_simd.test | RUN | 0.176517 | 1.232768 | 0.710149 | 0.001286 | 0.001334 | 0.001215 |
| test_to_chars.test | RUN | 0.174186 | 0.818846 | 0.718117 | 0.001217 | 0.001475 | 0.001401 |
| test_to_chars_no_simd.test | RUN | 0.172079 | 0.821770 | 0.695114 | 0.001236 | 0.001285 | 0.001294 |
| test_to_chars_2.test | RUN | 0.215917 | 1.521529 | 0.860976 | 0.001195 | 0.001415 | 0.001316 |
| test_to_chars_2_no_simd.test | RUN | 0.223605 | 1.598523 | 0.787028 | 0.001229 | 0.001077 | 0.001046 |
| test_to_chars_3.test | RUN | 0.142108 | 0.517264 | 0.558877 | 0.001260 | 0.001451 | 0.001194 |
| test_from_chars.test | RUN | 0.158150 | 0.767863 | 0.599226 | 0.001155 | 0.001259 | 0.001260 |
| test_from_chars_no_simd.test | RUN | 0.132365 | 0.601418 | 0.493189 | 0.001052 | 0.000962 | 0.001334 |
| test_from_chars_2.test | RUN | 0.153267 | 0.716867 | 0.633414 | 0.001046 | 0.001200 | 0.000946 |
| test_from_chars_2_no_simd.test | RUN | 0.128793 | 0.537423 | 0.474859 | 0.001178 | 0.001468 | 0.001219 |
| test_uuid_from_string.test | RUN | 0.183739 | 0.792145 | 0.713958 | 0.001272 | 0.001270 | 0.001265 |
| test_uuid_from_string_2.test | RUN | 0.163613 | 0.719583 | 0.599184 | 0.001404 | 0.001587 | 0.001726 |
| test_uuid_from_string_3.test | RUN | 0.165567 | 0.715419 | 0.628925 | 0.001201 | 0.001526 | 0.001258 |
| test_uuid_clock.test | RUN | 0.101046 | 0.291530 | 0.363401 | 0.001097 | 0.001375 | 0.001355 |
| test_nil_generator.test | RUN | 0.122346 | 0.339700 | 0.416039 | 0.001137 | 0.001208 | 0.001210 |
| test_string_generator.test | RUN | 0.157038 | 0.566094 | 0.599587 | 0.001319 | 0.001422 | 0.001249 |
| test_string_generator_2.test | RUN | 0.196225 | 0.794901 | 0.664790 | 0.001218 | 0.001097 | 0.001123 |
| test_random_generator.test | RUN | 0.266593 | 1.537158 | 0.994069 | 0.004215 | 0.004406 | 0.004344 |
| test_random_generator_2.test | RUN | 0.190503 | 0.586724 | 0.680021 | 0.001260 | 0.001402 | 0.001075 |
| test_name_generator.test | RUN | 0.174552 | 2.013590 | 0.739995 | 0.001116 | 0.001428 | 0.001170 |
| test_namespaces.test | RUN | 0.135471 | 0.424065 | 0.470117 | 0.001212 | 0.001430 | 0.001207 |
| test_name_generator_md5.test | RUN | 0.176405 | 0.945539 | 0.709379 | 0.001243 | 0.001498 | 0.001312 |
| test_name_generator_sha1.test | RUN | 0.167135 | 2.941960 | 0.700354 | 0.001244 | 0.001166 | 0.001143 |
| test_time_generator.test | RUN | 0.184422 | 0.583065 | 0.665146 | 0.001208 | 0.001397 | 0.001281 |
| test_time_generator_v1.test | RUN | 0.203483 | 0.647337 | 0.723053 | 0.001596 | 0.001902 | 0.001664 |
| test_time_generator_v1_2.test | RUN | 0.197070 | 0.611531 | 0.694645 | 0.001512 | 0.001634 | 0.001543 |
| test_time_generator_v1_3.test | RUN | 0.219102 | 0.633297 | 0.782437 | 0.004606 | 0.004588 | 0.005156 |
| test_time_generator_v6.test | RUN | 0.200043 | 0.643842 | 0.741210 | 0.001574 | 0.001784 | 0.001673 |
| test_time_generator_v6_2.test | RUN | 0.200441 | 0.608184 | 0.690763 | 0.001416 | 0.001620 | 0.001458 |
| test_time_generator_v6_3.test | RUN | 0.215982 | 0.639227 | 0.772924 | 0.003990 | 0.003454 | 0.003711 |
| test_time_generator_v7.test | RUN | 0.187622 | 0.636335 | 0.708679 | 0.001538 | 0.001427 | 0.001554 |
| test_time_generator_v7_2.test | RUN | 0.182426 | 0.564154 | 0.652416 | 0.001276 | 0.001323 | 0.001340 |
| test_time_generator_v7_3.test | RUN | 0.181713 | 0.708285 | 0.650932 | 0.002633 | 0.002891 | 0.002644 |
| test_serialization.test | RUN | 0.321155 | 1.097633 | 1.229181 | 0.001304 | 0.001410 | 0.001330 |
| test_tagging.test | RUN | 0.185650 | 0.680349 | 0.702497 | 0.001215 | 0.001296 | 0.001156 |
| test_uuid_class.test | RUN | 0.193011 | 0.603407 | 0.687329 | 0.001154 | 0.001212 | 0.000863 |
| test_uuid_in_map.test | RUN | 0.213177 | 0.703765 | 0.761854 | 0.001148 | 0.001232 | 0.001145 |
| test_hash.test | RUN | 0.209214 | 0.632031 | 0.701188 | 0.001173 | 0.001436 | 0.001189 |
| test_hash_value.test | RUN | 0.153364 | 0.436054 | 0.524702 | 0.004050 | 0.004387 | 0.004049 |
| test_std_unordered.test | RUN | 0.203337 | 0.708667 | 0.711696 | 0.001239 | 0.001564 | 0.001373 |
| test_boost_unordered.test | RUN | 0.279829 | 0.908546 | 0.943431 | 0.001276 | 0.001339 | 0.001202 |
| test_detail_md5.test | RUN | 0.131859 | 0.438974 | 0.505162 | 0.001229 | 0.001280 | 0.001222 |
| test_detail_sha1.test | RUN | 0.124404 | 0.571403 | 0.482427 | 0.008526 | 0.008407 | 0.006854 |
| test_detail_endian.test | RUN | 0.095944 | 0.327989 | 0.337087 | 0.001161 | 0.000937 | 0.001254 |
| test_detail_chacha20.test | RUN | 0.107411 | 0.399361 | 0.353394 | 0.001279 | 0.001319 | 0.001108 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.092822 | 0.218728 | 0.283486 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.093742 | 0.221518 | 0.284402 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.159322 | 0.436445 | 0.500602 | 0.001257 | 0.001236 | 0.001211 |
| test_bench_random.test | RUN | 0.181325 | 0.578563 | 0.669893 | 0.016563 | 0.016745 | 0.016638 |
| test_entropy_error.test | RUN | 0.090181 | 0.263407 | 0.314240 | 0.001164 | 0.001404 | 0.001359 |
| test_detail_random_provider.test | RUN | 0.174009 | 0.456504 | 0.593642 | 0.001203 | 0.001325 | 0.001296 |
| test_constants.test | RUN | 0.143883 | 0.416716 | 0.488354 | 0.001138 | 0.001407 | 0.001190 |
| test_uuid_cx.test | COMPILE | 0.077709 | 0.190506 | 0.238449 | — | — | — |
| test_uuid_cx2.test | RUN | 0.146160 | 0.480821 | 0.529733 | 0.001078 | 0.001386 | 0.001249 |
| test_uuid_cx3.test | RUN | 0.121025 | 0.374224 | 0.464832 | 0.001076 | 0.001169 | 0.001161 |
| test_uuid_cx3_no_simd.test | RUN | 0.122321 | 0.352270 | 0.411872 | 0.001229 | 0.001275 | 0.001192 |
| test_hash_value_cx.test | RUN | 0.120345 | 0.332351 | 0.411115 | 0.001144 | 0.001302 | 0.001203 |
| test_string_generator_cx.test | RUN | 0.138122 | 0.423656 | 0.481181 | 0.001279 | 0.001164 | 0.001330 |
| test_string_generator_cx2.test | RUN | 0.177142 | 0.521830 | 0.548004 | 0.001211 | 0.001392 | 0.001104 |
| test_constants_cx.test | RUN | 0.112212 | 0.287349 | 0.379392 | 0.001057 | 0.001302 | 0.001177 |
| test_from_chars_cx.test | RUN | 0.146641 | 0.554074 | 0.517548 | 0.001134 | 0.001291 | 0.001132 |
| test_from_chars_cx2.test | RUN | 0.150533 | 0.702699 | 0.567744 | 0.001398 | 0.001181 | 0.001240 |
| test_to_chars_cx.test | RUN | 0.155924 | 0.643850 | 0.605199 | 0.001210 | 0.001256 | 0.001351 |
| test_uuid_from_string_cx.test | RUN | 0.159871 | 0.651672 | 0.580298 | 0.001049 | 0.000955 | 0.000897 |
| quick.test | RUN | 0.180672 | 0.497570 | 0.582729 | 0.000799 | 0.000837 | 0.000847 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.005×, 1.000× | 1.012× |
| clang | 1.009× | 1.004×, 1.014× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000809s | 0.000783s | 0.000796s | byte equality observed |
| test_alignment.test | 10 | 0.000793s | 0.000809s | 0.000824s | byte equality observed |
| test_alignment_2.test | 10 | 0.000803s | 0.000802s | 0.000774s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000721s | 0.000742s | 0.000755s | byte equality observed |
| test_bench_random.test | 2 | 0.016132s | 0.016132s | 0.016141s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000783s | 0.000768s | 0.000771s | byte equality observed |
| test_comparison.test | 10 | 0.000747s | 0.000738s | 0.000744s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000786s | 0.000770s | 0.000801s | byte equality observed |
| test_constants.test | 10 | 0.000782s | 0.000805s | 0.000815s | byte equality observed |
| test_constants_cx.test | 10 | 0.000773s | 0.000774s | 0.000797s | byte equality observed |
| test_data.test | 10 | 0.000807s | 0.000803s | 0.000790s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000812s | 0.000820s | 0.000811s | byte equality observed |
| test_detail_endian.test | 10 | 0.000801s | 0.000789s | 0.000817s | byte equality observed |
| test_detail_md5.test | 10 | 0.000834s | 0.000817s | 0.000857s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000804s | 0.000768s | 0.000801s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005578s | 0.006538s | 0.005664s | byte equality observed |
| test_entropy_error.test | 10 | 0.000739s | 0.000721s | 0.000741s | byte equality observed |
| test_from_chars.test | 10 | 0.000730s | 0.000717s | 0.000744s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000783s | 0.000768s | 0.000797s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000791s | 0.000779s | 0.000786s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000774s | 0.000800s | 0.000797s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000798s | 0.000791s | 0.000797s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000787s | 0.000822s | 0.000801s | byte equality observed |
| test_hash.test | 10 | 0.000791s | 0.000823s | 0.000786s | byte equality observed |
| test_hash_value.test | 6 | 0.003219s | 0.003171s | 0.003173s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000753s | 0.000752s | 0.000752s | byte equality observed |
| test_include1.test | 10 | 0.000352s | 0.000324s | 0.000728s | byte equality observed |
| test_io.test | 10 | 0.000840s | 0.000847s | 0.000867s | byte equality observed |
| test_io_2.test | 10 | 0.000870s | 0.000884s | 0.000887s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000877s | 0.000901s | 0.000893s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000838s | 0.000833s | 0.000873s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000800s | 0.000789s | 0.000804s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000825s | 0.000811s | 0.000826s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000825s | 0.000811s | 0.000822s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000835s | 0.000831s | 0.000828s | byte equality observed |
| test_namespaces.test | 10 | 0.000819s | 0.000774s | 0.000807s | byte equality observed |
| test_nil_generator.test | 10 | 0.000794s | 0.000795s | 0.000793s | byte equality observed |
| test_pragma_pack.test | 9 | 0.000775s | 0.000747s | 0.000762s | byte equality observed |
| test_random_generator.test | 4 | 0.003766s | 0.003740s | 0.003784s | native test oracle; output varies |
| test_random_generator_2.test | 9 | 0.000759s | 0.000745s | 0.000753s | byte equality observed |
| test_serialization.test | 10 | 0.000886s | 0.000873s | 0.000871s | byte equality observed |
| test_std_unordered.test | 10 | 0.000849s | 0.000841s | 0.000862s | byte equality observed |
| test_string_generator.test | 10 | 0.000870s | 0.000855s | 0.000860s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000800s | 0.000834s | 0.000795s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000819s | 0.000804s | 0.000810s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000796s | 0.000801s | 0.000821s | byte equality observed |
| test_tagging.test | 10 | 0.000811s | 0.000802s | 0.000786s | byte equality observed |
| test_time_generator.test | 10 | 0.000837s | 0.000793s | 0.000840s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001109s | 0.001196s | 0.001216s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.000984s | 0.001020s | 0.001038s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004500s | 0.004304s | 0.004662s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001167s | 0.001232s | 0.001236s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001010s | 0.001031s | 0.001029s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004608s | 0.004322s | 0.004527s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.000969s | 0.001022s | 0.001039s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000844s | 0.000843s | 0.000846s | byte equality observed |
| test_time_generator_v7_3.test | 7 | 0.002337s | 0.002314s | 0.002330s | byte equality observed |
| test_to_chars.test | 10 | 0.000801s | 0.000800s | 0.000808s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000775s | 0.000790s | 0.000781s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000821s | 0.000802s | 0.000835s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000824s | 0.000803s | 0.000781s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000806s | 0.000814s | 0.000799s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000849s | 0.000828s | 0.000842s | byte equality observed |
| test_uuid.test | 10 | 0.000800s | 0.000778s | 0.000802s | byte equality observed |
| test_uuid_2.test | 10 | 0.000815s | 0.000793s | 0.000790s | byte equality observed |
| test_uuid_3.test | 10 | 0.000804s | 0.000828s | 0.000796s | byte equality observed |
| test_uuid_class.test | 10 | 0.000811s | 0.000827s | 0.000827s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000779s | 0.000840s | 0.000773s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000795s | 0.000774s | 0.000771s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000791s | 0.000786s | 0.000772s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000806s | 0.000763s | 0.000785s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000793s | 0.000790s | 0.000808s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000955s | 0.000942s | 0.000995s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000844s | 0.000852s | 0.000874s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000814s | 0.000784s | 0.000786s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000813s | 0.000778s | 0.000808s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000799s | 0.000787s | 0.000816s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49200625083).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
