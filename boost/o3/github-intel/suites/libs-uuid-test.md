# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.333213 | 0.774578 | 1.063646 | 0.000499 | 0.000507 | 0.001126 |
| test_uuid.test | RUN | 0.203736 | 0.646732 | 0.780170 | 0.001163 | 0.001256 | 0.001152 |
| test_uuid_no_simd.test | RUN | 0.202383 | 0.632872 | 0.693695 | 0.001135 | 0.001213 | 0.001110 |
| test_uuid_2.test | RUN | 0.141832 | 0.466454 | 0.512866 | 0.001161 | 0.001322 | 0.001223 |
| test_uuid_3.test | RUN | 0.117476 | 0.323085 | 0.408096 | 0.001119 | 0.001188 | 0.000966 |
| test_alignment.test | RUN | 0.109668 | 0.293213 | 0.372134 | 0.001248 | 0.001239 | 0.001058 |
| test_alignment_2.test | RUN | 0.103582 | 0.278880 | 0.373959 | 0.001155 | 0.001159 | 0.001038 |
| test_attribute_packed.test | RUN | 0.110667 | 0.292126 | 0.371513 | 0.001027 | 0.001221 | 0.001225 |
| test_pragma_pack.test | RUN | 0.104294 | 0.295270 | 0.369786 | 0.001141 | 0.001208 | 0.001191 |
| test_data.test | RUN | 0.132614 | 0.548633 | 0.536891 | 0.001069 | 0.001267 | 0.001147 |
| test_comparison.test | RUN | 0.189070 | 0.629169 | 0.728707 | 0.001183 | 0.001136 | 0.001219 |
| test_comparison_no_simd.test | RUN | 0.180567 | 0.722638 | 0.644133 | 0.001174 | 0.001207 | 0.001251 |
| test_io.test | RUN | 0.246532 | 1.226250 | 1.112700 | 0.001187 | 0.001247 | 0.001391 |
| test_io_no_simd.test | RUN | 0.242266 | 1.215165 | 1.044015 | 0.001056 | 0.001355 | 0.001234 |
| test_io_2.test | RUN | 0.190307 | 1.268754 | 0.767646 | 0.001225 | 0.001137 | 0.001297 |
| test_io_2_no_simd.test | RUN | 0.175383 | 1.209423 | 0.702167 | 0.001274 | 0.001359 | 0.001193 |
| test_to_chars.test | RUN | 0.175842 | 0.793635 | 0.717047 | 0.001105 | 0.001220 | 0.001159 |
| test_to_chars_no_simd.test | RUN | 0.171448 | 0.802414 | 0.696343 | 0.001201 | 0.001323 | 0.001254 |
| test_to_chars_2.test | RUN | 0.214022 | 1.464982 | 0.859364 | 0.001155 | 0.001292 | 0.001266 |
| test_to_chars_2_no_simd.test | RUN | 0.225278 | 1.556916 | 0.778926 | 0.001013 | 0.001195 | 0.001146 |
| test_to_chars_3.test | RUN | 0.137657 | 0.500847 | 0.517066 | 0.001056 | 0.001080 | 0.001110 |
| test_from_chars.test | RUN | 0.160536 | 0.739257 | 0.585655 | 0.001096 | 0.001061 | 0.001260 |
| test_from_chars_no_simd.test | RUN | 0.128502 | 0.582952 | 0.487734 | 0.001151 | 0.001167 | 0.001074 |
| test_from_chars_2.test | RUN | 0.154262 | 0.683561 | 0.571549 | 0.001199 | 0.001205 | 0.001032 |
| test_from_chars_2_no_simd.test | RUN | 0.122123 | 0.517885 | 0.468885 | 0.001110 | 0.001152 | 0.001118 |
| test_uuid_from_string.test | RUN | 0.180966 | 0.768599 | 0.699364 | 0.001250 | 0.001231 | 0.001071 |
| test_uuid_from_string_2.test | RUN | 0.158696 | 0.691661 | 0.590745 | 0.001382 | 0.001432 | 0.001429 |
| test_uuid_from_string_3.test | RUN | 0.163742 | 0.687398 | 0.605459 | 0.001152 | 0.001202 | 0.001092 |
| test_uuid_clock.test | RUN | 0.099095 | 0.277025 | 0.357568 | 0.001053 | 0.001299 | 0.001113 |
| test_nil_generator.test | RUN | 0.117503 | 0.321658 | 0.425134 | 0.001118 | 0.001274 | 0.001243 |
| test_string_generator.test | RUN | 0.154723 | 0.554508 | 0.583128 | 0.001214 | 0.001298 | 0.001286 |
| test_string_generator_2.test | RUN | 0.194240 | 0.777825 | 0.656466 | 0.001095 | 0.001144 | 0.001117 |
| test_random_generator.test | RUN | 0.262283 | 1.493030 | 0.995188 | 0.004095 | 0.004047 | 0.004043 |
| test_random_generator_2.test | RUN | 0.188746 | 0.569258 | 0.670639 | 0.001236 | 0.001268 | 0.001185 |
| test_name_generator.test | RUN | 0.168039 | 1.973748 | 0.724500 | 0.001027 | 0.001350 | 0.001143 |
| test_namespaces.test | RUN | 0.132498 | 0.410237 | 0.476894 | 0.001073 | 0.001108 | 0.001132 |
| test_name_generator_md5.test | RUN | 0.168693 | 0.919526 | 0.706157 | 0.001212 | 0.001318 | 0.001262 |
| test_name_generator_sha1.test | RUN | 0.170689 | 2.896262 | 0.693247 | 0.001319 | 0.001248 | 0.001263 |
| test_time_generator.test | RUN | 0.178616 | 0.565971 | 0.653453 | 0.001089 | 0.001292 | 0.001198 |
| test_time_generator_v1.test | RUN | 0.193898 | 0.624186 | 0.721030 | 0.001505 | 0.001640 | 0.001716 |
| test_time_generator_v1_2.test | RUN | 0.195169 | 0.591653 | 0.699805 | 0.001496 | 0.001448 | 0.001445 |
| test_time_generator_v1_3.test | RUN | 0.211232 | 0.611415 | 0.761276 | 0.003750 | 0.003400 | 0.003462 |
| test_time_generator_v6.test | RUN | 0.198952 | 0.630798 | 0.728935 | 0.001504 | 0.001593 | 0.001325 |
| test_time_generator_v6_2.test | RUN | 0.194417 | 0.593265 | 0.698242 | 0.001326 | 0.001504 | 0.001418 |
| test_time_generator_v6_3.test | RUN | 0.215714 | 0.619472 | 0.772057 | 0.004265 | 0.003923 | 0.003193 |
| test_time_generator_v7.test | RUN | 0.190720 | 0.624703 | 0.703600 | 0.001498 | 0.001339 | 0.001407 |
| test_time_generator_v7_2.test | RUN | 0.182174 | 0.546019 | 0.646365 | 0.001165 | 0.001315 | 0.001213 |
| test_time_generator_v7_3.test | RUN | 0.179777 | 0.708972 | 0.661014 | 0.002545 | 0.002583 | 0.002563 |
| test_serialization.test | RUN | 0.323541 | 1.072938 | 1.219347 | 0.001254 | 0.001150 | 0.001239 |
| test_tagging.test | RUN | 0.183127 | 0.667560 | 0.656153 | 0.001151 | 0.001106 | 0.001146 |
| test_uuid_class.test | RUN | 0.189754 | 0.589909 | 0.693060 | 0.001204 | 0.001126 | 0.001088 |
| test_uuid_in_map.test | RUN | 0.212183 | 0.684133 | 0.763014 | 0.001090 | 0.001126 | 0.001079 |
| test_hash.test | RUN | 0.200604 | 0.611474 | 0.704117 | 0.001092 | 0.001091 | 0.001202 |
| test_hash_value.test | RUN | 0.145101 | 0.426067 | 0.519851 | 0.004006 | 0.004198 | 0.004075 |
| test_std_unordered.test | RUN | 0.199688 | 0.690588 | 0.716412 | 0.001232 | 0.001278 | 0.001230 |
| test_boost_unordered.test | RUN | 0.272522 | 0.891786 | 0.930951 | 0.001140 | 0.001154 | 0.001226 |
| test_detail_md5.test | RUN | 0.128099 | 0.430979 | 0.507634 | 0.001127 | 0.001212 | 0.001181 |
| test_detail_sha1.test | RUN | 0.119875 | 0.558796 | 0.482025 | 0.007606 | 0.008126 | 0.007363 |
| test_detail_endian.test | RUN | 0.093035 | 0.306815 | 0.334276 | 0.001083 | 0.001119 | 0.001089 |
| test_detail_chacha20.test | RUN | 0.101376 | 0.387506 | 0.353163 | 0.001081 | 0.001228 | 0.001091 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.088949 | 0.206677 | 0.272374 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.089844 | 0.213162 | 0.277493 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.153593 | 0.423397 | 0.511111 | 0.001085 | 0.001214 | 0.001227 |
| test_bench_random.test | RUN | 0.171884 | 0.562320 | 0.676450 | 0.016151 | 0.016123 | 0.016017 |
| test_entropy_error.test | RUN | 0.086682 | 0.250738 | 0.314569 | 0.001082 | 0.001132 | 0.001135 |
| test_detail_random_provider.test | RUN | 0.169535 | 0.432721 | 0.574800 | 0.001098 | 0.001163 | 0.001237 |
| test_constants.test | RUN | 0.133749 | 0.412013 | 0.464660 | 0.001076 | 0.001137 | 0.001126 |
| test_uuid_cx.test | COMPILE | 0.073710 | 0.183147 | 0.239170 | — | — | — |
| test_uuid_cx2.test | RUN | 0.143879 | 0.476969 | 0.523301 | 0.001008 | 0.001177 | 0.001258 |
| test_uuid_cx3.test | RUN | 0.120561 | 0.361374 | 0.455667 | 0.001072 | 0.001155 | 0.001012 |
| test_uuid_cx3_no_simd.test | RUN | 0.113694 | 0.341745 | 0.409214 | 0.001109 | 0.001057 | 0.001122 |
| test_hash_value_cx.test | RUN | 0.121543 | 0.318167 | 0.408483 | 0.000968 | 0.001201 | 0.001121 |
| test_string_generator_cx.test | RUN | 0.129934 | 0.407562 | 0.476070 | 0.001290 | 0.000849 | 0.001188 |
| test_string_generator_cx2.test | RUN | 0.172740 | 0.512903 | 0.548769 | 0.001100 | 0.001065 | 0.001148 |
| test_constants_cx.test | RUN | 0.109893 | 0.278676 | 0.383225 | 0.001161 | 0.001340 | 0.001086 |
| test_from_chars_cx.test | RUN | 0.145394 | 0.544650 | 0.508599 | 0.001028 | 0.001179 | 0.001183 |
| test_from_chars_cx2.test | RUN | 0.143906 | 0.678193 | 0.574874 | 0.001067 | 0.001143 | 0.001070 |
| test_to_chars_cx.test | RUN | 0.150735 | 0.628566 | 0.612609 | 0.001134 | 0.000833 | 0.000839 |
| test_uuid_from_string_cx.test | RUN | 0.156396 | 0.634113 | 0.597407 | 0.000813 | 0.000835 | 0.000917 |
| quick.test | RUN | 0.170353 | 0.481456 | 0.588670 | 0.000856 | 0.000785 | 0.000823 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 1.009×, 1.009× | 1.004× |
| clang | 1.007× | 1.004×, 1.010× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000782s | 0.000786s | 0.000775s | byte equality observed |
| test_alignment.test | 10 | 0.000793s | 0.000824s | 0.000756s | byte equality observed |
| test_alignment_2.test | 10 | 0.000780s | 0.000835s | 0.000795s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000705s | 0.000742s | 0.000751s | byte equality observed |
| test_bench_random.test | 2 | 0.015736s | 0.015762s | 0.015742s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000779s | 0.000762s | 0.000767s | byte equality observed |
| test_comparison.test | 10 | 0.000727s | 0.000737s | 0.000733s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000786s | 0.000812s | 0.000779s | byte equality observed |
| test_constants.test | 10 | 0.000797s | 0.000794s | 0.000805s | byte equality observed |
| test_constants_cx.test | 10 | 0.000785s | 0.000762s | 0.000773s | byte equality observed |
| test_data.test | 10 | 0.000801s | 0.000772s | 0.000774s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000806s | 0.000775s | 0.000774s | byte equality observed |
| test_detail_endian.test | 10 | 0.000823s | 0.000769s | 0.000774s | byte equality observed |
| test_detail_md5.test | 10 | 0.000853s | 0.000819s | 0.000806s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000826s | 0.000821s | 0.000773s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005550s | 0.006341s | 0.005661s | byte equality observed |
| test_entropy_error.test | 10 | 0.000753s | 0.000755s | 0.000734s | byte equality observed |
| test_from_chars.test | 10 | 0.000738s | 0.000734s | 0.000735s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000779s | 0.000798s | 0.000810s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000800s | 0.000814s | 0.000813s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000803s | 0.000786s | 0.000801s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000788s | 0.000786s | 0.000811s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000784s | 0.000757s | 0.000795s | byte equality observed |
| test_hash.test | 10 | 0.000816s | 0.000788s | 0.000815s | byte equality observed |
| test_hash_value.test | 6 | 0.003216s | 0.003200s | 0.003103s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000738s | 0.000735s | 0.000744s | byte equality observed |
| test_include1.test | 10 | 0.000352s | 0.000330s | 0.000739s | byte equality observed |
| test_io.test | 10 | 0.000834s | 0.000854s | 0.000817s | byte equality observed |
| test_io_2.test | 10 | 0.000876s | 0.000892s | 0.000840s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000900s | 0.000878s | 0.000879s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000856s | 0.000863s | 0.000838s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000815s | 0.000798s | 0.000798s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000830s | 0.000801s | 0.000795s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000832s | 0.000829s | 0.000814s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000817s | 0.000834s | 0.000821s | byte equality observed |
| test_namespaces.test | 10 | 0.000798s | 0.000790s | 0.000817s | byte equality observed |
| test_nil_generator.test | 10 | 0.000793s | 0.000798s | 0.000816s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000762s | 0.000756s | 0.000757s | byte equality observed |
| test_random_generator.test | 5 | 0.003705s | 0.003730s | 0.003730s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000768s | 0.000735s | 0.000719s | byte equality observed |
| test_serialization.test | 10 | 0.000864s | 0.000853s | 0.000852s | byte equality observed |
| test_std_unordered.test | 10 | 0.000858s | 0.000841s | 0.000855s | byte equality observed |
| test_string_generator.test | 10 | 0.000851s | 0.000837s | 0.000843s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000816s | 0.000779s | 0.000798s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000782s | 0.000788s | 0.000785s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000808s | 0.000815s | 0.000821s | byte equality observed |
| test_tagging.test | 10 | 0.000839s | 0.000798s | 0.000822s | byte equality observed |
| test_time_generator.test | 10 | 0.000829s | 0.000814s | 0.000814s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001119s | 0.001190s | 0.001230s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.000985s | 0.001023s | 0.001028s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004737s | 0.004890s | 0.004714s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001151s | 0.001215s | 0.001249s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001011s | 0.001028s | 0.001043s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004727s | 0.004515s | 0.004567s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.000969s | 0.000997s | 0.001015s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000854s | 0.000875s | 0.000850s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002294s | 0.002287s | 0.002283s | byte equality observed |
| test_to_chars.test | 10 | 0.000815s | 0.000802s | 0.000791s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000773s | 0.000793s | 0.000781s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000811s | 0.000830s | 0.000837s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000782s | 0.000825s | 0.000801s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000783s | 0.000784s | 0.000795s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000834s | 0.000854s | 0.000808s | byte equality observed |
| test_uuid.test | 10 | 0.000790s | 0.000771s | 0.000793s | byte equality observed |
| test_uuid_2.test | 10 | 0.000793s | 0.000789s | 0.000810s | byte equality observed |
| test_uuid_3.test | 10 | 0.000787s | 0.000758s | 0.000803s | byte equality observed |
| test_uuid_class.test | 10 | 0.000800s | 0.000808s | 0.000806s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000786s | 0.000799s | 0.000815s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000800s | 0.000809s | 0.000825s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000777s | 0.000822s | 0.000806s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000783s | 0.000805s | 0.000845s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000811s | 0.000810s | 0.000784s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000959s | 0.000952s | 0.000982s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000841s | 0.000855s | 0.000853s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000803s | 0.000795s | 0.000786s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000782s | 0.000790s | 0.000799s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000802s | 0.000800s | 0.000805s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49231396938).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
