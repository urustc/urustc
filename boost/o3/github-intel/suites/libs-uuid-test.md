# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.331224 | 0.797454 | 1.070376 | 0.000488 | 0.000527 | 0.001126 |
| test_uuid.test | RUN | 0.226200 | 0.662457 | 0.780262 | 0.001370 | 0.001288 | 0.001240 |
| test_uuid_no_simd.test | RUN | 0.215044 | 0.647330 | 0.699419 | 0.001187 | 0.001294 | 0.001120 |
| test_uuid_2.test | RUN | 0.151333 | 0.473445 | 0.515582 | 0.001259 | 0.001588 | 0.001168 |
| test_uuid_3.test | RUN | 0.122972 | 0.332812 | 0.403922 | 0.001292 | 0.001245 | 0.000975 |
| test_alignment.test | RUN | 0.116786 | 0.300580 | 0.366618 | 0.001225 | 0.001266 | 0.001072 |
| test_alignment_2.test | RUN | 0.107585 | 0.290686 | 0.371719 | 0.001262 | 0.001154 | 0.001108 |
| test_attribute_packed.test | RUN | 0.114474 | 0.300147 | 0.368539 | 0.001299 | 0.001217 | 0.000844 |
| test_pragma_pack.test | RUN | 0.116750 | 0.298515 | 0.362022 | 0.001059 | 0.001358 | 0.001086 |
| test_data.test | RUN | 0.137292 | 0.559212 | 0.532934 | 0.001114 | 0.001185 | 0.001160 |
| test_comparison.test | RUN | 0.196533 | 0.641409 | 0.704545 | 0.001251 | 0.001359 | 0.001030 |
| test_comparison_no_simd.test | RUN | 0.192343 | 0.726494 | 0.656871 | 0.001274 | 0.001212 | 0.001139 |
| test_io.test | RUN | 0.274357 | 1.246468 | 1.108337 | 0.001363 | 0.001451 | 0.001331 |
| test_io_no_simd.test | RUN | 0.277930 | 1.236027 | 1.046332 | 0.001223 | 0.001625 | 0.001346 |
| test_io_2.test | RUN | 0.209800 | 1.287468 | 0.774655 | 0.001396 | 0.001390 | 0.001369 |
| test_io_2_no_simd.test | RUN | 0.193271 | 1.223953 | 0.701198 | 0.001386 | 0.001294 | 0.001170 |
| test_to_chars.test | RUN | 0.185381 | 0.811331 | 0.716259 | 0.001291 | 0.001395 | 0.001324 |
| test_to_chars_no_simd.test | RUN | 0.187291 | 0.823513 | 0.695575 | 0.001387 | 0.001392 | 0.001373 |
| test_to_chars_2.test | RUN | 0.235990 | 1.487370 | 0.855064 | 0.001388 | 0.001266 | 0.001272 |
| test_to_chars_2_no_simd.test | RUN | 0.255022 | 1.588665 | 0.782061 | 0.001372 | 0.001147 | 0.001303 |
| test_to_chars_3.test | RUN | 0.146065 | 0.515787 | 0.529226 | 0.001269 | 0.001405 | 0.001028 |
| test_from_chars.test | RUN | 0.174416 | 0.755015 | 0.597259 | 0.001153 | 0.001202 | 0.001291 |
| test_from_chars_no_simd.test | RUN | 0.136439 | 0.595435 | 0.491271 | 0.001118 | 0.001338 | 0.001417 |
| test_from_chars_2.test | RUN | 0.167066 | 0.705407 | 0.579512 | 0.001261 | 0.001157 | 0.001242 |
| test_from_chars_2_no_simd.test | RUN | 0.131277 | 0.528557 | 0.473593 | 0.001134 | 0.001198 | 0.001130 |
| test_uuid_from_string.test | RUN | 0.198398 | 0.771963 | 0.692957 | 0.001236 | 0.001277 | 0.001098 |
| test_uuid_from_string_2.test | RUN | 0.179575 | 0.705308 | 0.595904 | 0.001396 | 0.001590 | 0.001451 |
| test_uuid_from_string_3.test | RUN | 0.178855 | 0.703062 | 0.612931 | 0.001266 | 0.001360 | 0.001306 |
| test_uuid_clock.test | RUN | 0.104793 | 0.281731 | 0.355724 | 0.001073 | 0.001389 | 0.001053 |
| test_nil_generator.test | RUN | 0.126355 | 0.336179 | 0.424773 | 0.001220 | 0.001112 | 0.001286 |
| test_string_generator.test | RUN | 0.163627 | 0.565668 | 0.582639 | 0.001306 | 0.001405 | 0.001312 |
| test_string_generator_2.test | RUN | 0.177013 | 0.794343 | 0.657051 | 0.001155 | 0.001326 | 0.001194 |
| test_random_generator.test | RUN | 0.279673 | 1.522265 | 1.003451 | 0.004146 | 0.004428 | 0.004217 |
| test_random_generator_2.test | RUN | 0.192815 | 0.580084 | 0.673010 | 0.001236 | 0.001254 | 0.001161 |
| test_name_generator.test | RUN | 0.186187 | 1.973817 | 0.724298 | 0.001214 | 0.001269 | 0.001275 |
| test_namespaces.test | RUN | 0.139985 | 0.422608 | 0.476015 | 0.001146 | 0.001285 | 0.001150 |
| test_name_generator_md5.test | RUN | 0.199238 | 0.951607 | 0.700584 | 0.001402 | 0.001239 | 0.001217 |
| test_name_generator_sha1.test | RUN | 0.182988 | 2.945381 | 0.696715 | 0.000901 | 0.001328 | 0.001361 |
| test_time_generator.test | RUN | 0.188774 | 0.587268 | 0.658612 | 0.001211 | 0.001334 | 0.001244 |
| test_time_generator_v1.test | RUN | 0.205600 | 0.654058 | 0.731675 | 0.001568 | 0.001796 | 0.001756 |
| test_time_generator_v1_2.test | RUN | 0.203308 | 0.604757 | 0.698520 | 0.001446 | 0.001586 | 0.001483 |
| test_time_generator_v1_3.test | RUN | 0.220540 | 0.628298 | 0.760392 | 0.003792 | 0.004007 | 0.003698 |
| test_time_generator_v6.test | RUN | 0.207450 | 0.643415 | 0.726759 | 0.001592 | 0.001761 | 0.001712 |
| test_time_generator_v6_2.test | RUN | 0.203075 | 0.603142 | 0.691151 | 0.001383 | 0.001570 | 0.001496 |
| test_time_generator_v6_3.test | RUN | 0.224088 | 0.634723 | 0.775796 | 0.005620 | 0.003553 | 0.003607 |
| test_time_generator_v7.test | RUN | 0.199488 | 0.641034 | 0.703345 | 0.001275 | 0.001551 | 0.001400 |
| test_time_generator_v7_2.test | RUN | 0.185835 | 0.558839 | 0.648515 | 0.001037 | 0.001421 | 0.001214 |
| test_time_generator_v7_3.test | RUN | 0.189523 | 0.718025 | 0.658783 | 0.002727 | 0.002886 | 0.002644 |
| test_serialization.test | RUN | 0.339115 | 1.111532 | 1.208604 | 0.001394 | 0.001376 | 0.001387 |
| test_tagging.test | RUN | 0.192350 | 0.673825 | 0.658035 | 0.001145 | 0.001137 | 0.001095 |
| test_uuid_class.test | RUN | 0.199092 | 0.603580 | 0.686052 | 0.001191 | 0.001197 | 0.001130 |
| test_uuid_in_map.test | RUN | 0.216315 | 0.699967 | 0.752233 | 0.001147 | 0.001445 | 0.001209 |
| test_hash.test | RUN | 0.208040 | 0.624124 | 0.699054 | 0.001296 | 0.001265 | 0.001171 |
| test_hash_value.test | RUN | 0.154946 | 0.438154 | 0.510281 | 0.004242 | 0.004375 | 0.004226 |
| test_std_unordered.test | RUN | 0.205086 | 0.710756 | 0.710651 | 0.001287 | 0.001393 | 0.001155 |
| test_boost_unordered.test | RUN | 0.293165 | 0.909165 | 0.923163 | 0.001210 | 0.001165 | 0.001116 |
| test_detail_md5.test | RUN | 0.140933 | 0.437993 | 0.500198 | 0.001392 | 0.001180 | 0.001190 |
| test_detail_sha1.test | RUN | 0.126059 | 0.560345 | 0.474286 | 0.008200 | 0.008253 | 0.007036 |
| test_detail_endian.test | RUN | 0.098644 | 0.313132 | 0.338893 | 0.001195 | 0.001253 | 0.001115 |
| test_detail_chacha20.test | RUN | 0.111837 | 0.399183 | 0.349783 | 0.001204 | 0.001295 | 0.001078 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.093001 | 0.219217 | 0.280994 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.094177 | 0.217501 | 0.277056 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.160150 | 0.438263 | 0.499308 | 0.001234 | 0.001233 | 0.001238 |
| test_bench_random.test | RUN | 0.182297 | 0.578280 | 0.671526 | 0.016277 | 0.016429 | 0.016156 |
| test_entropy_error.test | RUN | 0.089821 | 0.263336 | 0.303121 | 0.001149 | 0.001241 | 0.001108 |
| test_detail_random_provider.test | RUN | 0.177217 | 0.447517 | 0.588775 | 0.001311 | 0.001366 | 0.001185 |
| test_constants.test | RUN | 0.141376 | 0.420475 | 0.476703 | 0.001356 | 0.001243 | 0.001107 |
| test_uuid_cx.test | COMPILE | 0.079476 | 0.189928 | 0.239524 | — | — | — |
| test_uuid_cx2.test | RUN | 0.153036 | 0.481259 | 0.518216 | 0.001275 | 0.001260 | 0.001264 |
| test_uuid_cx3.test | RUN | 0.136417 | 0.369288 | 0.463661 | 0.001053 | 0.001275 | 0.000929 |
| test_uuid_cx3_no_simd.test | RUN | 0.124893 | 0.352266 | 0.409024 | 0.001320 | 0.001134 | 0.001205 |
| test_hash_value_cx.test | RUN | 0.123044 | 0.332626 | 0.399918 | 0.001245 | 0.001217 | 0.001128 |
| test_string_generator_cx.test | RUN | 0.142814 | 0.420846 | 0.467413 | 0.001184 | 0.001269 | 0.001163 |
| test_string_generator_cx2.test | RUN | 0.189319 | 0.512109 | 0.547852 | 0.001132 | 0.001268 | 0.001094 |
| test_constants_cx.test | RUN | 0.119314 | 0.287843 | 0.380370 | 0.001162 | 0.001154 | 0.001123 |
| test_from_chars_cx.test | RUN | 0.157624 | 0.551927 | 0.506221 | 0.001175 | 0.001388 | 0.001128 |
| test_from_chars_cx2.test | RUN | 0.164782 | 0.693111 | 0.555783 | 0.001071 | 0.001025 | 0.001282 |
| test_to_chars_cx.test | RUN | 0.164895 | 0.640036 | 0.610373 | 0.001341 | 0.001411 | 0.001146 |
| test_uuid_from_string_cx.test | RUN | 0.170963 | 0.654042 | 0.566275 | 0.000885 | 0.000902 | 0.000782 |
| quick.test | RUN | 0.169904 | 0.488189 | 0.530343 | 0.000795 | 0.000902 | 0.000858 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.014× | 1.024×, 1.005× | 0.997× |
| clang | 1.003× | 0.995×, 1.010× | 0.994× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000788s | 0.000766s | 0.000775s | byte equality observed |
| test_alignment.test | 10 | 0.000782s | 0.000779s | 0.000804s | byte equality observed |
| test_alignment_2.test | 10 | 0.000775s | 0.000769s | 0.000769s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000713s | 0.000712s | 0.000723s | byte equality observed |
| test_bench_random.test | 2 | 0.015863s | 0.015810s | 0.015799s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000771s | 0.000769s | 0.000758s | byte equality observed |
| test_comparison.test | 10 | 0.000722s | 0.000736s | 0.000727s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000774s | 0.000764s | 0.000817s | byte equality observed |
| test_constants.test | 10 | 0.000815s | 0.000770s | 0.000820s | byte equality observed |
| test_constants_cx.test | 10 | 0.000761s | 0.000745s | 0.000781s | byte equality observed |
| test_data.test | 10 | 0.000789s | 0.000782s | 0.000788s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000761s | 0.000783s | 0.000806s | byte equality observed |
| test_detail_endian.test | 10 | 0.000780s | 0.000793s | 0.000778s | byte equality observed |
| test_detail_md5.test | 10 | 0.000814s | 0.000816s | 0.000788s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000805s | 0.000796s | 0.000776s | byte equality observed |
| test_detail_sha1.test | 3 | 0.005544s | 0.006529s | 0.005580s | byte equality observed |
| test_entropy_error.test | 10 | 0.000753s | 0.000744s | 0.000725s | byte equality observed |
| test_from_chars.test | 10 | 0.000796s | 0.000780s | 0.000800s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000807s | 0.000824s | 0.000839s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000820s | 0.000824s | 0.000808s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000790s | 0.000831s | 0.000798s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000810s | 0.000817s | 0.000765s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000802s | 0.000814s | 0.000795s | byte equality observed |
| test_hash.test | 10 | 0.000775s | 0.000798s | 0.000761s | byte equality observed |
| test_hash_value.test | 5 | 0.003207s | 0.003177s | 0.003112s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000749s | 0.000758s | 0.000740s | byte equality observed |
| test_include1.test | 10 | 0.000356s | 0.000345s | 0.000785s | byte equality observed |
| test_io.test | 10 | 0.000833s | 0.000841s | 0.000813s | byte equality observed |
| test_io_2.test | 10 | 0.000865s | 0.000886s | 0.000873s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000885s | 0.000893s | 0.000899s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000866s | 0.000853s | 0.000847s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000790s | 0.000801s | 0.000782s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000813s | 0.000820s | 0.000822s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000835s | 0.000832s | 0.000797s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000849s | 0.000806s | 0.000828s | byte equality observed |
| test_namespaces.test | 10 | 0.000792s | 0.000773s | 0.000772s | byte equality observed |
| test_nil_generator.test | 10 | 0.000776s | 0.000768s | 0.000764s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000760s | 0.000749s | 0.000763s | byte equality observed |
| test_random_generator.test | 5 | 0.003712s | 0.003711s | 0.003707s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000757s | 0.000744s | 0.000723s | byte equality observed |
| test_serialization.test | 10 | 0.000856s | 0.000879s | 0.000807s | byte equality observed |
| test_std_unordered.test | 10 | 0.000850s | 0.000849s | 0.000855s | byte equality observed |
| test_string_generator.test | 10 | 0.000853s | 0.000866s | 0.000864s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000804s | 0.000777s | 0.000829s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000806s | 0.000780s | 0.000772s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000827s | 0.000775s | 0.000785s | byte equality observed |
| test_tagging.test | 10 | 0.000821s | 0.000831s | 0.000803s | byte equality observed |
| test_time_generator.test | 10 | 0.000806s | 0.000795s | 0.000814s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001130s | 0.001215s | 0.001232s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.000998s | 0.001008s | 0.001038s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004430s | 0.004334s | 0.004667s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001149s | 0.001238s | 0.001233s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.000995s | 0.001042s | 0.001025s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004636s | 0.004524s | 0.004477s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.000963s | 0.001026s | 0.001022s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000843s | 0.000853s | 0.000829s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002289s | 0.002284s | 0.002297s | byte equality observed |
| test_to_chars.test | 10 | 0.000795s | 0.000806s | 0.000802s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000781s | 0.000783s | 0.000777s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000827s | 0.000828s | 0.000814s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000822s | 0.000803s | 0.000800s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000788s | 0.000814s | 0.000778s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000813s | 0.000837s | 0.000841s | byte equality observed |
| test_uuid.test | 10 | 0.000791s | 0.000830s | 0.000766s | byte equality observed |
| test_uuid_2.test | 10 | 0.000814s | 0.000819s | 0.000782s | byte equality observed |
| test_uuid_3.test | 10 | 0.000791s | 0.000786s | 0.000757s | byte equality observed |
| test_uuid_class.test | 10 | 0.000808s | 0.000820s | 0.000791s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000788s | 0.000772s | 0.000791s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000789s | 0.000773s | 0.000811s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000784s | 0.000780s | 0.000797s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000775s | 0.000784s | 0.000794s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000793s | 0.000807s | 0.000794s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000959s | 0.000948s | 0.000959s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000849s | 0.000855s | 0.000861s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000786s | 0.000789s | 0.000804s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000777s | 0.000805s | 0.000816s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000801s | 0.000783s | 0.000809s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51314049146).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
