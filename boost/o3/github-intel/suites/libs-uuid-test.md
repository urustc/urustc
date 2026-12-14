# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.354461 | 0.799774 | 1.068516 | 0.000576 | 0.000512 | 0.001079 |
| test_uuid.test | RUN | 0.219165 | 0.666205 | 0.769779 | 0.001457 | 0.001226 | 0.001044 |
| test_uuid_no_simd.test | RUN | 0.218162 | 0.633048 | 0.686098 | 0.001334 | 0.001057 | 0.001162 |
| test_uuid_2.test | RUN | 0.155524 | 0.482028 | 0.515581 | 0.001285 | 0.001260 | 0.001151 |
| test_uuid_3.test | RUN | 0.131805 | 0.334189 | 0.409770 | 0.001406 | 0.001191 | 0.001098 |
| test_alignment.test | RUN | 0.120709 | 0.296640 | 0.360412 | 0.001442 | 0.001210 | 0.001128 |
| test_alignment_2.test | RUN | 0.118274 | 0.287700 | 0.366832 | 0.001420 | 0.001078 | 0.001181 |
| test_attribute_packed.test | RUN | 0.122389 | 0.295560 | 0.373421 | 0.001333 | 0.001301 | 0.001200 |
| test_pragma_pack.test | RUN | 0.120069 | 0.296613 | 0.372986 | 0.001366 | 0.001268 | 0.001185 |
| test_data.test | RUN | 0.142675 | 0.554495 | 0.531650 | 0.001337 | 0.001202 | 0.001242 |
| test_comparison.test | RUN | 0.201665 | 0.637964 | 0.714093 | 0.001424 | 0.001187 | 0.001156 |
| test_comparison_no_simd.test | RUN | 0.203757 | 0.719190 | 0.658917 | 0.001419 | 0.001344 | 0.001164 |
| test_io.test | RUN | 0.266367 | 1.244828 | 1.118939 | 0.001327 | 0.001442 | 0.001311 |
| test_io_no_simd.test | RUN | 0.256624 | 1.234014 | 1.062710 | 0.001398 | 0.001296 | 0.001226 |
| test_io_2.test | RUN | 0.202933 | 1.282354 | 0.767377 | 0.001416 | 0.001311 | 0.001207 |
| test_io_2_no_simd.test | RUN | 0.185301 | 1.216699 | 0.705051 | 0.001426 | 0.001473 | 0.001342 |
| test_to_chars.test | RUN | 0.188140 | 0.810307 | 0.718463 | 0.001445 | 0.001463 | 0.001287 |
| test_to_chars_no_simd.test | RUN | 0.186557 | 0.822025 | 0.705810 | 0.001582 | 0.001336 | 0.001300 |
| test_to_chars_2.test | RUN | 0.228992 | 1.494698 | 0.862017 | 0.001274 | 0.001323 | 0.001207 |
| test_to_chars_2_no_simd.test | RUN | 0.237508 | 1.591645 | 0.781829 | 0.001215 | 0.001400 | 0.001164 |
| test_to_chars_3.test | RUN | 0.155500 | 0.512286 | 0.527678 | 0.001507 | 0.001275 | 0.001092 |
| test_from_chars.test | RUN | 0.173093 | 0.754048 | 0.597526 | 0.001382 | 0.001150 | 0.001281 |
| test_from_chars_no_simd.test | RUN | 0.137837 | 0.597809 | 0.491241 | 0.001172 | 0.001518 | 0.001078 |
| test_from_chars_2.test | RUN | 0.165238 | 0.708169 | 0.579214 | 0.001491 | 0.001182 | 0.001109 |
| test_from_chars_2_no_simd.test | RUN | 0.140907 | 0.545418 | 0.472411 | 0.001405 | 0.001354 | 0.001155 |
| test_uuid_from_string.test | RUN | 0.196335 | 0.775175 | 0.698998 | 0.001107 | 0.001261 | 0.001114 |
| test_uuid_from_string_2.test | RUN | 0.172434 | 0.714264 | 0.587796 | 0.001638 | 0.001457 | 0.001486 |
| test_uuid_from_string_3.test | RUN | 0.174652 | 0.710218 | 0.612578 | 0.001376 | 0.001325 | 0.001154 |
| test_uuid_clock.test | RUN | 0.108185 | 0.291176 | 0.353793 | 0.001110 | 0.001217 | 0.001151 |
| test_nil_generator.test | RUN | 0.128721 | 0.337862 | 0.415235 | 0.001642 | 0.001302 | 0.001080 |
| test_string_generator.test | RUN | 0.169305 | 0.563775 | 0.584030 | 0.001328 | 0.001431 | 0.001168 |
| test_string_generator_2.test | RUN | 0.209259 | 0.802721 | 0.650125 | 0.001356 | 0.001132 | 0.001145 |
| test_random_generator.test | RUN | 0.285997 | 1.535630 | 0.981462 | 0.004245 | 0.004304 | 0.004098 |
| test_random_generator_2.test | RUN | 0.204661 | 0.590122 | 0.665305 | 0.001326 | 0.001224 | 0.001260 |
| test_name_generator.test | RUN | 0.183712 | 2.013039 | 0.721307 | 0.001138 | 0.001475 | 0.001081 |
| test_namespaces.test | RUN | 0.146737 | 0.418441 | 0.470721 | 0.001190 | 0.001243 | 0.001019 |
| test_name_generator_md5.test | RUN | 0.185728 | 0.945791 | 0.698104 | 0.001322 | 0.001511 | 0.001276 |
| test_name_generator_sha1.test | RUN | 0.178238 | 2.951458 | 0.691706 | 0.001269 | 0.001192 | 0.001235 |
| test_time_generator.test | RUN | 0.189399 | 0.582715 | 0.657878 | 0.001253 | 0.001278 | 0.001198 |
| test_time_generator_v1.test | RUN | 0.215306 | 0.646611 | 0.725465 | 0.001759 | 0.001702 | 0.001668 |
| test_time_generator_v1_2.test | RUN | 0.211117 | 0.604867 | 0.698663 | 0.001576 | 0.001577 | 0.001472 |
| test_time_generator_v1_3.test | RUN | 0.231400 | 0.642119 | 0.765071 | 0.003487 | 0.004472 | 0.003602 |
| test_time_generator_v6.test | RUN | 0.213500 | 0.647187 | 0.728536 | 0.001693 | 0.001788 | 0.001530 |
| test_time_generator_v6_2.test | RUN | 0.213668 | 0.605998 | 0.694284 | 0.001566 | 0.001622 | 0.001331 |
| test_time_generator_v6_3.test | RUN | 0.232791 | 0.649768 | 0.773721 | 0.003998 | 0.003704 | 0.003921 |
| test_time_generator_v7.test | RUN | 0.204285 | 0.646306 | 0.701558 | 0.001426 | 0.001550 | 0.001318 |
| test_time_generator_v7_2.test | RUN | 0.190522 | 0.572514 | 0.645396 | 0.001416 | 0.001268 | 0.001227 |
| test_time_generator_v7_3.test | RUN | 0.194515 | 0.728971 | 0.657667 | 0.002744 | 0.002905 | 0.002577 |
| test_serialization.test | RUN | 0.347940 | 1.110473 | 1.214098 | 0.001662 | 0.001359 | 0.001344 |
| test_tagging.test | RUN | 0.197815 | 0.677021 | 0.670515 | 0.001264 | 0.001209 | 0.001314 |
| test_uuid_class.test | RUN | 0.203853 | 0.608847 | 0.699397 | 0.001241 | 0.001444 | 0.001382 |
| test_uuid_in_map.test | RUN | 0.223609 | 0.698826 | 0.775025 | 0.001280 | 0.001413 | 0.001276 |
| test_hash.test | RUN | 0.221362 | 0.626757 | 0.708934 | 0.001557 | 0.001279 | 0.001410 |
| test_hash_value.test | RUN | 0.164438 | 0.441648 | 0.526338 | 0.004364 | 0.004138 | 0.004094 |
| test_std_unordered.test | RUN | 0.210302 | 0.713870 | 0.725219 | 0.001550 | 0.001358 | 0.001282 |
| test_boost_unordered.test | RUN | 0.292978 | 0.924997 | 0.951236 | 0.001407 | 0.001216 | 0.001375 |
| test_detail_md5.test | RUN | 0.139354 | 0.440740 | 0.513485 | 0.001433 | 0.001292 | 0.001342 |
| test_detail_sha1.test | RUN | 0.133535 | 0.566676 | 0.486142 | 0.007836 | 0.008273 | 0.006868 |
| test_detail_endian.test | RUN | 0.101706 | 0.316655 | 0.344869 | 0.001423 | 0.001381 | 0.001278 |
| test_detail_chacha20.test | RUN | 0.113452 | 0.402092 | 0.359154 | 0.001163 | 0.001132 | 0.001284 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.097106 | 0.218379 | 0.289589 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.099121 | 0.218873 | 0.288853 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.164608 | 0.440346 | 0.511697 | 0.001334 | 0.001253 | 0.001267 |
| test_bench_random.test | RUN | 0.189354 | 0.582783 | 0.688388 | 0.016796 | 0.016593 | 0.016480 |
| test_entropy_error.test | RUN | 0.094802 | 0.259563 | 0.322426 | 0.001279 | 0.001351 | 0.001180 |
| test_detail_random_provider.test | RUN | 0.179778 | 0.460613 | 0.602537 | 0.001237 | 0.001149 | 0.001286 |
| test_constants.test | RUN | 0.148795 | 0.422412 | 0.494481 | 0.001221 | 0.001330 | 0.001262 |
| test_uuid_cx.test | COMPILE | 0.085071 | 0.190166 | 0.250321 | — | — | — |
| test_uuid_cx2.test | RUN | 0.154313 | 0.485337 | 0.542718 | 0.001294 | 0.001148 | 0.001335 |
| test_uuid_cx3.test | RUN | 0.130069 | 0.369409 | 0.472350 | 0.001132 | 0.001154 | 0.001125 |
| test_uuid_cx3_no_simd.test | RUN | 0.124479 | 0.352044 | 0.423161 | 0.001141 | 0.001146 | 0.001197 |
| test_hash_value_cx.test | RUN | 0.129254 | 0.333966 | 0.418976 | 0.001233 | 0.001216 | 0.001184 |
| test_string_generator_cx.test | RUN | 0.147272 | 0.422434 | 0.490698 | 0.001309 | 0.001100 | 0.001368 |
| test_string_generator_cx2.test | RUN | 0.185835 | 0.520390 | 0.555824 | 0.001321 | 0.001253 | 0.001229 |
| test_constants_cx.test | RUN | 0.121018 | 0.284142 | 0.390766 | 0.001317 | 0.001304 | 0.001147 |
| test_from_chars_cx.test | RUN | 0.151677 | 0.557400 | 0.529248 | 0.001277 | 0.001418 | 0.001153 |
| test_from_chars_cx2.test | RUN | 0.157026 | 0.694095 | 0.577732 | 0.001333 | 0.001411 | 0.001243 |
| test_to_chars_cx.test | RUN | 0.163407 | 0.647446 | 0.632296 | 0.001177 | 0.000888 | 0.000940 |
| test_uuid_from_string_cx.test | RUN | 0.168037 | 0.649659 | 0.612883 | 0.000948 | 0.000864 | 0.000954 |
| quick.test | RUN | 0.181545 | 0.497991 | 0.561727 | 0.000895 | 0.000854 | 0.000910 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.011× | 1.014×, 1.008× | 0.998× |
| clang | 1.011× | 1.010×, 1.011× | 0.997× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000793s | 0.000778s | 0.000781s | byte equality observed |
| test_alignment.test | 10 | 0.000794s | 0.000783s | 0.000801s | byte equality observed |
| test_alignment_2.test | 10 | 0.000807s | 0.000790s | 0.000815s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000745s | 0.000747s | 0.000756s | byte equality observed |
| test_bench_random.test | 2 | 0.016044s | 0.016037s | 0.016051s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000786s | 0.000791s | 0.000784s | byte equality observed |
| test_comparison.test | 10 | 0.000746s | 0.000742s | 0.000758s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000787s | 0.000797s | 0.000758s | byte equality observed |
| test_constants.test | 10 | 0.000806s | 0.000814s | 0.000768s | byte equality observed |
| test_constants_cx.test | 10 | 0.000764s | 0.000782s | 0.000807s | byte equality observed |
| test_data.test | 10 | 0.000788s | 0.000799s | 0.000810s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000784s | 0.000804s | 0.000821s | byte equality observed |
| test_detail_endian.test | 10 | 0.000803s | 0.000805s | 0.000767s | byte equality observed |
| test_detail_md5.test | 10 | 0.000807s | 0.000819s | 0.000810s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000790s | 0.000807s | 0.000801s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005550s | 0.006485s | 0.005680s | byte equality observed |
| test_entropy_error.test | 10 | 0.000756s | 0.000740s | 0.000733s | byte equality observed |
| test_from_chars.test | 10 | 0.000764s | 0.000728s | 0.000760s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000807s | 0.000778s | 0.000779s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000806s | 0.000821s | 0.000821s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000788s | 0.000828s | 0.000830s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000770s | 0.000798s | 0.000811s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000799s | 0.000810s | 0.000798s | byte equality observed |
| test_hash.test | 10 | 0.000793s | 0.000785s | 0.000792s | byte equality observed |
| test_hash_value.test | 6 | 0.003258s | 0.003168s | 0.003171s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000752s | 0.000756s | 0.000734s | byte equality observed |
| test_include1.test | 10 | 0.000326s | 0.000350s | 0.000731s | byte equality observed |
| test_io.test | 10 | 0.000826s | 0.000826s | 0.000877s | byte equality observed |
| test_io_2.test | 10 | 0.000909s | 0.000865s | 0.000899s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000888s | 0.000881s | 0.000894s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000837s | 0.000844s | 0.000826s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000783s | 0.000787s | 0.000797s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000802s | 0.000817s | 0.000819s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000822s | 0.000813s | 0.000806s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000837s | 0.000865s | 0.000826s | byte equality observed |
| test_namespaces.test | 10 | 0.000816s | 0.000813s | 0.000813s | byte equality observed |
| test_nil_generator.test | 10 | 0.000808s | 0.000784s | 0.000788s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000757s | 0.000771s | 0.000772s | byte equality observed |
| test_random_generator.test | 5 | 0.003752s | 0.003788s | 0.003781s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000758s | 0.000749s | 0.000727s | byte equality observed |
| test_serialization.test | 10 | 0.000866s | 0.000872s | 0.000851s | byte equality observed |
| test_std_unordered.test | 10 | 0.000876s | 0.000880s | 0.000840s | byte equality observed |
| test_string_generator.test | 10 | 0.000852s | 0.000850s | 0.000857s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000812s | 0.000829s | 0.000814s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000789s | 0.000770s | 0.000809s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000791s | 0.000802s | 0.000798s | byte equality observed |
| test_tagging.test | 10 | 0.000826s | 0.000804s | 0.000858s | byte equality observed |
| test_time_generator.test | 10 | 0.000837s | 0.000819s | 0.000849s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001135s | 0.001215s | 0.001221s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.000983s | 0.001021s | 0.001035s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004521s | 0.004737s | 0.004583s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001163s | 0.001234s | 0.001239s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001013s | 0.001046s | 0.001047s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.004622s | 0.004298s | 0.004977s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.000991s | 0.001034s | 0.001051s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000857s | 0.000850s | 0.000835s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002314s | 0.002312s | 0.002310s | byte equality observed |
| test_to_chars.test | 10 | 0.000813s | 0.000807s | 0.000808s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000789s | 0.000795s | 0.000793s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000802s | 0.000798s | 0.000812s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000795s | 0.000799s | 0.000847s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000803s | 0.000807s | 0.000785s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000831s | 0.000867s | 0.000819s | byte equality observed |
| test_uuid.test | 10 | 0.000809s | 0.000785s | 0.000775s | byte equality observed |
| test_uuid_2.test | 10 | 0.000805s | 0.000800s | 0.000787s | byte equality observed |
| test_uuid_3.test | 10 | 0.000799s | 0.000770s | 0.000780s | byte equality observed |
| test_uuid_class.test | 10 | 0.000815s | 0.000793s | 0.000808s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000783s | 0.000776s | 0.000782s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000801s | 0.000812s | 0.000792s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000795s | 0.000802s | 0.000826s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000812s | 0.000814s | 0.000803s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000801s | 0.000783s | 0.000826s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000956s | 0.000958s | 0.000981s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000864s | 0.000866s | 0.000877s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000789s | 0.000778s | 0.000764s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000806s | 0.000799s | 0.000787s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000783s | 0.000799s | 0.000775s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49327233373).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
