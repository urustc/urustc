# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.333632 | 0.787213 | 1.057794 | 0.000499 | 0.000494 | 0.001028 |
| test_uuid.test | RUN | 0.223704 | 0.655450 | 0.751293 | 0.001263 | 0.001139 | 0.001036 |
| test_uuid_no_simd.test | RUN | 0.213080 | 0.634178 | 0.680991 | 0.001223 | 0.001322 | 0.001003 |
| test_uuid_2.test | RUN | 0.150561 | 0.484479 | 0.502052 | 0.001289 | 0.001188 | 0.001064 |
| test_uuid_3.test | RUN | 0.122179 | 0.325248 | 0.396821 | 0.001194 | 0.001340 | 0.000977 |
| test_alignment.test | RUN | 0.115669 | 0.300994 | 0.359678 | 0.001276 | 0.001360 | 0.000942 |
| test_alignment_2.test | RUN | 0.115730 | 0.281746 | 0.366507 | 0.001164 | 0.001342 | 0.001050 |
| test_attribute_packed.test | RUN | 0.114883 | 0.296075 | 0.362196 | 0.001158 | 0.001344 | 0.001063 |
| test_pragma_pack.test | RUN | 0.107976 | 0.294045 | 0.361472 | 0.001176 | 0.001419 | 0.000729 |
| test_data.test | RUN | 0.139691 | 0.564280 | 0.498231 | 0.001118 | 0.001188 | 0.001046 |
| test_comparison.test | RUN | 0.197109 | 0.642164 | 0.707429 | 0.001252 | 0.001361 | 0.001059 |
| test_comparison_no_simd.test | RUN | 0.196449 | 0.728283 | 0.649473 | 0.001222 | 0.001372 | 0.001203 |
| test_io.test | RUN | 0.270496 | 1.268344 | 1.094903 | 0.001252 | 0.001477 | 0.001196 |
| test_io_no_simd.test | RUN | 0.278271 | 1.248093 | 1.031483 | 0.001184 | 0.001311 | 0.001126 |
| test_io_2.test | RUN | 0.209241 | 1.293598 | 0.761201 | 0.001367 | 0.001265 | 0.001118 |
| test_io_2_no_simd.test | RUN | 0.189414 | 1.228841 | 0.692552 | 0.001401 | 0.001399 | 0.001228 |
| test_to_chars.test | RUN | 0.186347 | 0.807932 | 0.699192 | 0.001336 | 0.001474 | 0.001172 |
| test_to_chars_no_simd.test | RUN | 0.185954 | 0.811166 | 0.679981 | 0.001277 | 0.001360 | 0.001207 |
| test_to_chars_2.test | RUN | 0.239692 | 1.497684 | 0.844432 | 0.001286 | 0.001406 | 0.001011 |
| test_to_chars_2_no_simd.test | RUN | 0.253425 | 1.584105 | 0.765602 | 0.001276 | 0.001526 | 0.001031 |
| test_to_chars_3.test | RUN | 0.150426 | 0.514172 | 0.507558 | 0.001203 | 0.001443 | 0.000972 |
| test_from_chars.test | RUN | 0.174176 | 0.746901 | 0.577731 | 0.001187 | 0.001287 | 0.000997 |
| test_from_chars_no_simd.test | RUN | 0.139316 | 0.600286 | 0.471076 | 0.001320 | 0.001153 | 0.001004 |
| test_from_chars_2.test | RUN | 0.167900 | 0.702276 | 0.560174 | 0.001104 | 0.001258 | 0.001090 |
| test_from_chars_2_no_simd.test | RUN | 0.132707 | 0.532210 | 0.456863 | 0.001230 | 0.001283 | 0.001044 |
| test_uuid_from_string.test | RUN | 0.193424 | 0.782706 | 0.685749 | 0.001381 | 0.001280 | 0.001072 |
| test_uuid_from_string_2.test | RUN | 0.174529 | 0.710421 | 0.578396 | 0.001381 | 0.001580 | 0.001348 |
| test_uuid_from_string_3.test | RUN | 0.179643 | 0.710374 | 0.602050 | 0.001302 | 0.001504 | 0.001130 |
| test_uuid_clock.test | RUN | 0.105283 | 0.285404 | 0.346745 | 0.001056 | 0.001423 | 0.001242 |
| test_nil_generator.test | RUN | 0.125358 | 0.332639 | 0.405091 | 0.001273 | 0.001366 | 0.001064 |
| test_string_generator.test | RUN | 0.160950 | 0.571593 | 0.575471 | 0.001466 | 0.001437 | 0.001144 |
| test_string_generator_2.test | RUN | 0.172398 | 0.800531 | 0.649320 | 0.001133 | 0.001306 | 0.001020 |
| test_random_generator.test | RUN | 0.280790 | 1.545411 | 0.960167 | 0.004321 | 0.004603 | 0.004102 |
| test_random_generator_2.test | RUN | 0.192906 | 0.589010 | 0.656538 | 0.001343 | 0.001398 | 0.001107 |
| test_name_generator.test | RUN | 0.184650 | 2.031596 | 0.716607 | 0.001214 | 0.001551 | 0.001042 |
| test_namespaces.test | RUN | 0.140407 | 0.417308 | 0.456390 | 0.001087 | 0.001442 | 0.001054 |
| test_name_generator_md5.test | RUN | 0.193129 | 0.950961 | 0.688171 | 0.001368 | 0.001324 | 0.001114 |
| test_name_generator_sha1.test | RUN | 0.183163 | 2.979373 | 0.682550 | 0.001169 | 0.001333 | 0.001209 |
| test_time_generator.test | RUN | 0.186289 | 0.588465 | 0.634960 | 0.001412 | 0.001405 | 0.001128 |
| test_time_generator_v1.test | RUN | 0.214591 | 0.653753 | 0.715142 | 0.001569 | 0.001836 | 0.001594 |
| test_time_generator_v1_2.test | RUN | 0.205399 | 0.598576 | 0.681881 | 0.001538 | 0.001722 | 0.001450 |
| test_time_generator_v1_3.test | RUN | 0.227917 | 0.634933 | 0.753907 | 0.003942 | 0.003737 | 0.003298 |
| test_time_generator_v6.test | RUN | 0.210568 | 0.647694 | 0.718580 | 0.001602 | 0.001887 | 0.001604 |
| test_time_generator_v6_2.test | RUN | 0.203537 | 0.601619 | 0.688109 | 0.001447 | 0.001670 | 0.001316 |
| test_time_generator_v6_3.test | RUN | 0.226789 | 0.640757 | 0.755177 | 0.003634 | 0.004532 | 0.004112 |
| test_time_generator_v7.test | RUN | 0.196107 | 0.640161 | 0.690216 | 0.001602 | 0.001533 | 0.001305 |
| test_time_generator_v7_2.test | RUN | 0.184610 | 0.569612 | 0.635879 | 0.001240 | 0.001347 | 0.001208 |
| test_time_generator_v7_3.test | RUN | 0.191735 | 0.717226 | 0.639751 | 0.002777 | 0.002985 | 0.002626 |
| test_serialization.test | RUN | 0.338889 | 1.092035 | 1.196211 | 0.001398 | 0.001485 | 0.001271 |
| test_tagging.test | RUN | 0.192289 | 0.679237 | 0.645524 | 0.001325 | 0.001207 | 0.001073 |
| test_uuid_class.test | RUN | 0.194686 | 0.605656 | 0.681582 | 0.001135 | 0.001244 | 0.001057 |
| test_uuid_in_map.test | RUN | 0.217299 | 0.703161 | 0.747483 | 0.001215 | 0.001113 | 0.001018 |
| test_hash.test | RUN | 0.218451 | 0.619694 | 0.694022 | 0.001285 | 0.001334 | 0.001057 |
| test_hash_value.test | RUN | 0.155662 | 0.444242 | 0.511680 | 0.004327 | 0.003973 | 0.003938 |
| test_std_unordered.test | RUN | 0.207917 | 0.706173 | 0.719217 | 0.001322 | 0.001211 | 0.001126 |
| test_boost_unordered.test | RUN | 0.292887 | 0.917773 | 0.923213 | 0.001317 | 0.001206 | 0.001155 |
| test_detail_md5.test | RUN | 0.136668 | 0.434294 | 0.507939 | 0.001106 | 0.001200 | 0.001005 |
| test_detail_sha1.test | RUN | 0.128239 | 0.566420 | 0.464880 | 0.007077 | 0.008337 | 0.006690 |
| test_detail_endian.test | RUN | 0.103788 | 0.320475 | 0.334795 | 0.001089 | 0.001211 | 0.001069 |
| test_detail_chacha20.test | RUN | 0.109897 | 0.396685 | 0.354363 | 0.001052 | 0.001190 | 0.001046 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.093381 | 0.218697 | 0.268380 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.093906 | 0.222950 | 0.278695 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.161726 | 0.439215 | 0.499588 | 0.001214 | 0.001368 | 0.001047 |
| test_bench_random.test | RUN | 0.184535 | 0.586112 | 0.659620 | 0.017363 | 0.017317 | 0.017232 |
| test_entropy_error.test | RUN | 0.093366 | 0.258239 | 0.301085 | 0.001096 | 0.001372 | 0.001203 |
| test_detail_random_provider.test | RUN | 0.177650 | 0.449270 | 0.576327 | 0.001340 | 0.001180 | 0.001067 |
| test_constants.test | RUN | 0.141819 | 0.418690 | 0.454599 | 0.001139 | 0.001404 | 0.000957 |
| test_uuid_cx.test | COMPILE | 0.078744 | 0.190267 | 0.233025 | — | — | — |
| test_uuid_cx2.test | RUN | 0.155522 | 0.479344 | 0.514655 | 0.001174 | 0.001222 | 0.001026 |
| test_uuid_cx3.test | RUN | 0.134916 | 0.371649 | 0.455518 | 0.001123 | 0.001121 | 0.001044 |
| test_uuid_cx3_no_simd.test | RUN | 0.125989 | 0.350898 | 0.403012 | 0.001132 | 0.001150 | 0.001078 |
| test_hash_value_cx.test | RUN | 0.122508 | 0.332236 | 0.403506 | 0.000988 | 0.001214 | 0.000981 |
| test_string_generator_cx.test | RUN | 0.139283 | 0.419679 | 0.469463 | 0.001196 | 0.001210 | 0.001110 |
| test_string_generator_cx2.test | RUN | 0.187283 | 0.520617 | 0.552628 | 0.001187 | 0.001390 | 0.001089 |
| test_constants_cx.test | RUN | 0.115056 | 0.282849 | 0.370244 | 0.001237 | 0.001227 | 0.001009 |
| test_from_chars_cx.test | RUN | 0.160390 | 0.560140 | 0.510353 | 0.001196 | 0.001353 | 0.000968 |
| test_from_chars_cx2.test | RUN | 0.167801 | 0.694702 | 0.569814 | 0.001308 | 0.001214 | 0.001169 |
| test_to_chars_cx.test | RUN | 0.164458 | 0.640382 | 0.593515 | 0.000845 | 0.001201 | 0.000848 |
| test_uuid_from_string_cx.test | RUN | 0.173889 | 0.636544 | 0.590881 | 0.000895 | 0.000904 | 0.000786 |
| quick.test | RUN | 0.171352 | 0.488169 | 0.583011 | 0.000824 | 0.000863 | 0.000715 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.012× | 1.003×, 1.021× | 0.991× |
| clang | 1.012× | 1.011×, 1.014× | 0.983× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000781s | 0.000820s | 0.000781s | byte equality observed |
| test_alignment.test | 10 | 0.000797s | 0.000826s | 0.000811s | byte equality observed |
| test_alignment_2.test | 10 | 0.000790s | 0.000821s | 0.000785s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000737s | 0.000744s | 0.000759s | byte equality observed |
| test_bench_random.test | 2 | 0.016878s | 0.016895s | 0.016875s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000768s | 0.000787s | 0.000775s | byte equality observed |
| test_comparison.test | 10 | 0.000744s | 0.000723s | 0.000739s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000766s | 0.000749s | 0.000776s | byte equality observed |
| test_constants.test | 10 | 0.000786s | 0.000762s | 0.000792s | byte equality observed |
| test_constants_cx.test | 10 | 0.000771s | 0.000773s | 0.000783s | byte equality observed |
| test_data.test | 10 | 0.000811s | 0.000826s | 0.000778s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000810s | 0.000813s | 0.000797s | byte equality observed |
| test_detail_endian.test | 10 | 0.000789s | 0.000830s | 0.000793s | byte equality observed |
| test_detail_md5.test | 10 | 0.000801s | 0.000792s | 0.000771s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000793s | 0.000785s | 0.000794s | byte equality observed |
| test_detail_sha1.test | 3 | 0.005554s | 0.006444s | 0.005654s | byte equality observed |
| test_entropy_error.test | 10 | 0.000744s | 0.000750s | 0.000747s | byte equality observed |
| test_from_chars.test | 10 | 0.000766s | 0.000763s | 0.000780s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000773s | 0.000789s | 0.000778s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000810s | 0.000793s | 0.000799s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000809s | 0.000802s | 0.000798s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000821s | 0.000806s | 0.000801s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000800s | 0.000820s | 0.000804s | byte equality observed |
| test_hash.test | 10 | 0.000757s | 0.000787s | 0.000755s | byte equality observed |
| test_hash_value.test | 6 | 0.003213s | 0.003175s | 0.003104s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000744s | 0.000747s | 0.000745s | byte equality observed |
| test_include1.test | 10 | 0.000352s | 0.000367s | 0.000774s | byte equality observed |
| test_io.test | 10 | 0.000842s | 0.000872s | 0.000852s | byte equality observed |
| test_io_2.test | 10 | 0.000855s | 0.000889s | 0.000870s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000859s | 0.000896s | 0.000878s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000834s | 0.000874s | 0.000832s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000775s | 0.000773s | 0.000808s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000816s | 0.000823s | 0.000818s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000829s | 0.000809s | 0.000825s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000825s | 0.000827s | 0.000826s | byte equality observed |
| test_namespaces.test | 10 | 0.000806s | 0.000793s | 0.000772s | byte equality observed |
| test_nil_generator.test | 10 | 0.000802s | 0.000816s | 0.000773s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000750s | 0.000744s | 0.000774s | byte equality observed |
| test_random_generator.test | 5 | 0.003909s | 0.003916s | 0.003879s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000758s | 0.000747s | 0.000750s | byte equality observed |
| test_serialization.test | 10 | 0.000841s | 0.000870s | 0.000806s | byte equality observed |
| test_std_unordered.test | 10 | 0.000840s | 0.000869s | 0.000825s | byte equality observed |
| test_string_generator.test | 10 | 0.000852s | 0.000860s | 0.000835s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000794s | 0.000796s | 0.000794s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000785s | 0.000797s | 0.000797s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000812s | 0.000800s | 0.000819s | byte equality observed |
| test_tagging.test | 10 | 0.000803s | 0.000821s | 0.000808s | byte equality observed |
| test_time_generator.test | 10 | 0.000822s | 0.000800s | 0.000792s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001093s | 0.001214s | 0.001216s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.000986s | 0.001009s | 0.001029s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004904s | 0.004733s | 0.005121s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001137s | 0.001221s | 0.001238s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.000985s | 0.001016s | 0.001017s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004625s | 0.004433s | 0.004389s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.000974s | 0.001050s | 0.001037s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000831s | 0.000847s | 0.000829s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002390s | 0.002422s | 0.002402s | byte equality observed |
| test_to_chars.test | 10 | 0.000795s | 0.000808s | 0.000800s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000771s | 0.000782s | 0.000789s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000793s | 0.000840s | 0.000799s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000787s | 0.000814s | 0.000769s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000786s | 0.000811s | 0.000763s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000814s | 0.000838s | 0.000816s | byte equality observed |
| test_uuid.test | 10 | 0.000793s | 0.000782s | 0.000776s | byte equality observed |
| test_uuid_2.test | 10 | 0.000815s | 0.000792s | 0.000779s | byte equality observed |
| test_uuid_3.test | 10 | 0.000785s | 0.000796s | 0.000804s | byte equality observed |
| test_uuid_class.test | 10 | 0.000809s | 0.000825s | 0.000806s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000782s | 0.000770s | 0.000783s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000795s | 0.000809s | 0.000790s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000787s | 0.000799s | 0.000812s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000799s | 0.000802s | 0.000787s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000807s | 0.000813s | 0.000833s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000931s | 0.000951s | 0.000968s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000853s | 0.000850s | 0.000874s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000791s | 0.000786s | 0.000786s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000793s | 0.000783s | 0.000811s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000804s | 0.000784s | 0.000838s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50806026466).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
