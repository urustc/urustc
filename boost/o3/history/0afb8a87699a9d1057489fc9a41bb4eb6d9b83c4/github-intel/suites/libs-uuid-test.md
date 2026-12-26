# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.343301 | 0.812633 | 1.085789 | 0.000570 | 0.000518 | 0.001374 |
| test_uuid.test | RUN | 0.223638 | 0.665734 | 0.797451 | 0.001167 | 0.001286 | 0.001257 |
| test_uuid_no_simd.test | RUN | 0.217562 | 0.659208 | 0.715769 | 0.001262 | 0.001313 | 0.001022 |
| test_uuid_2.test | RUN | 0.155517 | 0.489983 | 0.526136 | 0.001288 | 0.001256 | 0.001009 |
| test_uuid_3.test | RUN | 0.126721 | 0.335726 | 0.420281 | 0.001278 | 0.001278 | 0.001200 |
| test_alignment.test | RUN | 0.120003 | 0.308476 | 0.379384 | 0.001251 | 0.001213 | 0.001292 |
| test_alignment_2.test | RUN | 0.117125 | 0.292008 | 0.380533 | 0.001226 | 0.001202 | 0.001206 |
| test_attribute_packed.test | RUN | 0.117417 | 0.307959 | 0.374906 | 0.001316 | 0.001284 | 0.001542 |
| test_pragma_pack.test | RUN | 0.119962 | 0.307612 | 0.382522 | 0.001326 | 0.001280 | 0.001134 |
| test_data.test | RUN | 0.141260 | 0.557014 | 0.549934 | 0.001236 | 0.000955 | 0.001196 |
| test_comparison.test | RUN | 0.188823 | 0.647816 | 0.728512 | 0.001355 | 0.001470 | 0.001165 |
| test_comparison_no_simd.test | RUN | 0.199127 | 0.743914 | 0.678912 | 0.001262 | 0.001413 | 0.001422 |
| test_io.test | RUN | 0.275499 | 1.272313 | 1.125235 | 0.001455 | 0.001274 | 0.001343 |
| test_io_no_simd.test | RUN | 0.277984 | 1.264233 | 1.055880 | 0.001207 | 0.001300 | 0.001372 |
| test_io_2.test | RUN | 0.207183 | 1.305859 | 0.783764 | 0.001322 | 0.001384 | 0.001287 |
| test_io_2_no_simd.test | RUN | 0.191688 | 1.234883 | 0.713817 | 0.001344 | 0.001321 | 0.001364 |
| test_to_chars.test | RUN | 0.190395 | 0.815760 | 0.732797 | 0.001392 | 0.001475 | 0.001371 |
| test_to_chars_no_simd.test | RUN | 0.186328 | 0.833128 | 0.704801 | 0.001262 | 0.001311 | 0.001244 |
| test_to_chars_2.test | RUN | 0.241685 | 1.517322 | 0.867021 | 0.001413 | 0.001199 | 0.001111 |
| test_to_chars_2_no_simd.test | RUN | 0.254130 | 1.607384 | 0.791278 | 0.001189 | 0.001324 | 0.001083 |
| test_to_chars_3.test | RUN | 0.154061 | 0.522199 | 0.514239 | 0.001131 | 0.001268 | 0.001098 |
| test_from_chars.test | RUN | 0.173827 | 0.750211 | 0.596558 | 0.001194 | 0.001144 | 0.001125 |
| test_from_chars_no_simd.test | RUN | 0.136305 | 0.608242 | 0.492864 | 0.001243 | 0.001154 | 0.001401 |
| test_from_chars_2.test | RUN | 0.163629 | 0.712691 | 0.575658 | 0.001261 | 0.001154 | 0.001141 |
| test_from_chars_2_no_simd.test | RUN | 0.134385 | 0.540336 | 0.474175 | 0.001193 | 0.001213 | 0.001068 |
| test_uuid_from_string.test | RUN | 0.196355 | 0.784109 | 0.703603 | 0.001209 | 0.001394 | 0.001100 |
| test_uuid_from_string_2.test | RUN | 0.178538 | 0.711315 | 0.598137 | 0.001338 | 0.001640 | 0.001296 |
| test_uuid_from_string_3.test | RUN | 0.178737 | 0.712909 | 0.618135 | 0.001236 | 0.001284 | 0.001282 |
| test_uuid_clock.test | RUN | 0.105806 | 0.288974 | 0.362756 | 0.001138 | 0.001417 | 0.001174 |
| test_nil_generator.test | RUN | 0.127261 | 0.350755 | 0.431799 | 0.001268 | 0.001200 | 0.001258 |
| test_string_generator.test | RUN | 0.162444 | 0.573214 | 0.594864 | 0.001306 | 0.001318 | 0.001257 |
| test_string_generator_2.test | RUN | 0.176589 | 0.806846 | 0.668337 | 0.001257 | 0.001323 | 0.001125 |
| test_random_generator.test | RUN | 0.286937 | 1.547635 | 1.009448 | 0.004197 | 0.004420 | 0.004160 |
| test_random_generator_2.test | RUN | 0.196017 | 0.593597 | 0.673323 | 0.001246 | 0.001321 | 0.001389 |
| test_name_generator.test | RUN | 0.186215 | 2.038369 | 0.727394 | 0.001145 | 0.001509 | 0.001126 |
| test_namespaces.test | RUN | 0.143227 | 0.424071 | 0.475614 | 0.001262 | 0.001197 | 0.001132 |
| test_name_generator_md5.test | RUN | 0.199013 | 0.954446 | 0.716765 | 0.001355 | 0.001459 | 0.001179 |
| test_name_generator_sha1.test | RUN | 0.185143 | 2.990841 | 0.702106 | 0.001356 | 0.001296 | 0.001234 |
| test_time_generator.test | RUN | 0.186857 | 0.587535 | 0.652370 | 0.001065 | 0.001369 | 0.001292 |
| test_time_generator_v1.test | RUN | 0.212790 | 0.648373 | 0.743294 | 0.001626 | 0.001849 | 0.001742 |
| test_time_generator_v1_2.test | RUN | 0.208165 | 0.614336 | 0.694276 | 0.001594 | 0.001603 | 0.001546 |
| test_time_generator_v1_3.test | RUN | 0.226887 | 0.634610 | 0.763880 | 0.004544 | 0.003312 | 0.003921 |
| test_time_generator_v6.test | RUN | 0.213639 | 0.651900 | 0.731996 | 0.001834 | 0.001681 | 0.001316 |
| test_time_generator_v6_2.test | RUN | 0.209364 | 0.617134 | 0.704476 | 0.001452 | 0.001626 | 0.001478 |
| test_time_generator_v6_3.test | RUN | 0.229864 | 0.642571 | 0.777219 | 0.005344 | 0.003879 | 0.003404 |
| test_time_generator_v7.test | RUN | 0.205946 | 0.649181 | 0.714680 | 0.001396 | 0.001556 | 0.001377 |
| test_time_generator_v7_2.test | RUN | 0.189104 | 0.567748 | 0.659429 | 0.001304 | 0.001491 | 0.001365 |
| test_time_generator_v7_3.test | RUN | 0.190372 | 0.728768 | 0.667958 | 0.003297 | 0.002781 | 0.002675 |
| test_serialization.test | RUN | 0.344561 | 1.110959 | 1.238821 | 0.001445 | 0.001652 | 0.001527 |
| test_tagging.test | RUN | 0.193370 | 0.692258 | 0.674544 | 0.001434 | 0.001483 | 0.001418 |
| test_uuid_class.test | RUN | 0.197970 | 0.615389 | 0.708007 | 0.001105 | 0.001272 | 0.001353 |
| test_uuid_in_map.test | RUN | 0.223862 | 0.713089 | 0.782325 | 0.001200 | 0.001214 | 0.001172 |
| test_hash.test | RUN | 0.220361 | 0.637116 | 0.719649 | 0.001301 | 0.001476 | 0.001266 |
| test_hash_value.test | RUN | 0.158331 | 0.443073 | 0.525273 | 0.003914 | 0.004262 | 0.004128 |
| test_std_unordered.test | RUN | 0.209377 | 0.724693 | 0.732216 | 0.001254 | 0.001528 | 0.001341 |
| test_boost_unordered.test | RUN | 0.291656 | 0.933250 | 0.951298 | 0.001394 | 0.001549 | 0.001134 |
| test_detail_md5.test | RUN | 0.136916 | 0.443977 | 0.517259 | 0.001231 | 0.001252 | 0.001362 |
| test_detail_sha1.test | RUN | 0.131090 | 0.573304 | 0.489205 | 0.008264 | 0.008050 | 0.007101 |
| test_detail_endian.test | RUN | 0.103371 | 0.325975 | 0.342585 | 0.001163 | 0.001328 | 0.001181 |
| test_detail_chacha20.test | RUN | 0.113719 | 0.402674 | 0.356806 | 0.001261 | 0.001211 | 0.001226 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.093625 | 0.223462 | 0.285000 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.095423 | 0.223921 | 0.284942 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.167095 | 0.438418 | 0.513971 | 0.001259 | 0.001345 | 0.001171 |
| test_bench_random.test | RUN | 0.190175 | 0.587519 | 0.701234 | 0.016566 | 0.016680 | 0.016455 |
| test_entropy_error.test | RUN | 0.092588 | 0.267683 | 0.318151 | 0.001202 | 0.001460 | 0.001346 |
| test_detail_random_provider.test | RUN | 0.182705 | 0.458897 | 0.592293 | 0.001312 | 0.001344 | 0.001388 |
| test_constants.test | RUN | 0.143349 | 0.429305 | 0.481738 | 0.001108 | 0.001370 | 0.001189 |
| test_uuid_cx.test | COMPILE | 0.079553 | 0.192833 | 0.235876 | — | — | — |
| test_uuid_cx2.test | RUN | 0.154294 | 0.491417 | 0.525378 | 0.001096 | 0.001348 | 0.001191 |
| test_uuid_cx3.test | RUN | 0.135358 | 0.375197 | 0.472533 | 0.001124 | 0.001439 | 0.001194 |
| test_uuid_cx3_no_simd.test | RUN | 0.125586 | 0.356760 | 0.412219 | 0.001161 | 0.001214 | 0.001243 |
| test_hash_value_cx.test | RUN | 0.126643 | 0.341634 | 0.420386 | 0.001149 | 0.001361 | 0.001090 |
| test_string_generator_cx.test | RUN | 0.143054 | 0.430780 | 0.488510 | 0.001313 | 0.001272 | 0.001280 |
| test_string_generator_cx2.test | RUN | 0.190386 | 0.526126 | 0.565784 | 0.001179 | 0.001380 | 0.001178 |
| test_constants_cx.test | RUN | 0.118222 | 0.289448 | 0.392646 | 0.001135 | 0.001110 | 0.001140 |
| test_from_chars_cx.test | RUN | 0.161813 | 0.563686 | 0.521408 | 0.001263 | 0.001226 | 0.001124 |
| test_from_chars_cx2.test | RUN | 0.164947 | 0.701202 | 0.577036 | 0.001428 | 0.001192 | 0.001205 |
| test_to_chars_cx.test | RUN | 0.164582 | 0.657718 | 0.621008 | 0.000854 | 0.000921 | 0.001179 |
| test_uuid_from_string_cx.test | RUN | 0.172142 | 0.659395 | 0.603014 | 0.000865 | 0.000906 | 0.000848 |
| quick.test | RUN | 0.183971 | 0.494808 | 0.556204 | 0.000840 | 0.000872 | 0.000832 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.008× | 1.008×, 1.007× | 1.008× |
| clang | 1.006× | 1.009×, 1.003× | 1.008× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000827s | 0.000803s | 0.000794s | byte equality observed |
| test_alignment.test | 10 | 0.000813s | 0.000805s | 0.000827s | byte equality observed |
| test_alignment_2.test | 10 | 0.000810s | 0.000803s | 0.000859s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000746s | 0.000764s | 0.000754s | byte equality observed |
| test_bench_random.test | 2 | 0.016059s | 0.016099s | 0.016058s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000803s | 0.000808s | 0.000782s | byte equality observed |
| test_comparison.test | 10 | 0.000758s | 0.000767s | 0.000757s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000805s | 0.000849s | 0.000802s | byte equality observed |
| test_constants.test | 10 | 0.000827s | 0.000845s | 0.000810s | byte equality observed |
| test_constants_cx.test | 10 | 0.000794s | 0.000794s | 0.000778s | byte equality observed |
| test_data.test | 10 | 0.000788s | 0.000816s | 0.000786s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000813s | 0.000823s | 0.000795s | byte equality observed |
| test_detail_endian.test | 10 | 0.000830s | 0.000798s | 0.000809s | byte equality observed |
| test_detail_md5.test | 10 | 0.000831s | 0.000825s | 0.000848s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000820s | 0.000811s | 0.000813s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005619s | 0.006419s | 0.005697s | byte equality observed |
| test_entropy_error.test | 10 | 0.000755s | 0.000748s | 0.000744s | byte equality observed |
| test_from_chars.test | 10 | 0.000758s | 0.000762s | 0.000746s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000808s | 0.000802s | 0.000824s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000822s | 0.000841s | 0.000843s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000844s | 0.000826s | 0.000829s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000843s | 0.000838s | 0.000826s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000835s | 0.000852s | 0.000814s | byte equality observed |
| test_hash.test | 10 | 0.000839s | 0.000815s | 0.000812s | byte equality observed |
| test_hash_value.test | 6 | 0.003228s | 0.003215s | 0.003123s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000760s | 0.000750s | 0.000760s | byte equality observed |
| test_include1.test | 10 | 0.000354s | 0.000367s | 0.000763s | byte equality observed |
| test_io.test | 10 | 0.000880s | 0.000882s | 0.000850s | byte equality observed |
| test_io_2.test | 10 | 0.000905s | 0.000925s | 0.000919s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000897s | 0.000898s | 0.000866s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000865s | 0.000875s | 0.000870s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000800s | 0.000843s | 0.000770s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000827s | 0.000838s | 0.000805s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000808s | 0.000861s | 0.000840s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000834s | 0.000883s | 0.000868s | byte equality observed |
| test_namespaces.test | 10 | 0.000813s | 0.000833s | 0.000817s | byte equality observed |
| test_nil_generator.test | 10 | 0.000819s | 0.000847s | 0.000838s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000771s | 0.000757s | 0.000763s | byte equality observed |
| test_random_generator.test | 5 | 0.003812s | 0.003782s | 0.003769s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000777s | 0.000772s | 0.000758s | byte equality observed |
| test_serialization.test | 10 | 0.000870s | 0.000900s | 0.000871s | byte equality observed |
| test_std_unordered.test | 10 | 0.000874s | 0.000844s | 0.000887s | byte equality observed |
| test_string_generator.test | 10 | 0.000869s | 0.000865s | 0.000892s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000818s | 0.000829s | 0.000810s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000837s | 0.000826s | 0.000776s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000853s | 0.000860s | 0.000794s | byte equality observed |
| test_tagging.test | 10 | 0.000852s | 0.000810s | 0.000838s | byte equality observed |
| test_time_generator.test | 10 | 0.000865s | 0.000838s | 0.000813s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001138s | 0.001249s | 0.001271s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.000988s | 0.001043s | 0.001007s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004754s | 0.004582s | 0.004847s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001154s | 0.001218s | 0.001266s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001009s | 0.001046s | 0.001057s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.004643s | 0.004712s | 0.004684s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001008s | 0.001040s | 0.001037s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000857s | 0.000862s | 0.000841s | byte equality observed |
| test_time_generator_v7_3.test | 7 | 0.002329s | 0.002360s | 0.002347s | byte equality observed |
| test_to_chars.test | 10 | 0.000819s | 0.000811s | 0.000818s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000825s | 0.000843s | 0.000809s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000853s | 0.000855s | 0.000843s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000844s | 0.000798s | 0.000836s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000824s | 0.000824s | 0.000840s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000873s | 0.000858s | 0.000849s | byte equality observed |
| test_uuid.test | 10 | 0.000830s | 0.000798s | 0.000818s | byte equality observed |
| test_uuid_2.test | 10 | 0.000839s | 0.000793s | 0.000793s | byte equality observed |
| test_uuid_3.test | 10 | 0.000808s | 0.000786s | 0.000826s | byte equality observed |
| test_uuid_class.test | 10 | 0.000830s | 0.000847s | 0.000802s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000789s | 0.000809s | 0.000777s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000825s | 0.000827s | 0.000791s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000806s | 0.000818s | 0.000788s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000821s | 0.000819s | 0.000833s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000846s | 0.000816s | 0.000811s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000984s | 0.000980s | 0.000969s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000869s | 0.000858s | 0.000868s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000846s | 0.000845s | 0.000812s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000850s | 0.000856s | 0.000831s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000825s | 0.000848s | 0.000790s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51878710923).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
