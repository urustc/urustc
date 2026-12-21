# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.340089 | 0.789116 | 1.083783 | 0.000478 | 0.000499 | 0.001079 |
| test_uuid.test | RUN | 0.221952 | 0.659508 | 0.781715 | 0.001144 | 0.001409 | 0.001286 |
| test_uuid_no_simd.test | RUN | 0.217140 | 0.643344 | 0.702568 | 0.001246 | 0.001224 | 0.001134 |
| test_uuid_2.test | RUN | 0.154537 | 0.486285 | 0.517964 | 0.001160 | 0.001233 | 0.001122 |
| test_uuid_3.test | RUN | 0.128693 | 0.334329 | 0.414301 | 0.001280 | 0.001246 | 0.001194 |
| test_alignment.test | RUN | 0.119921 | 0.301122 | 0.367298 | 0.001202 | 0.001182 | 0.001094 |
| test_alignment_2.test | RUN | 0.112942 | 0.292642 | 0.371815 | 0.001383 | 0.001209 | 0.001001 |
| test_attribute_packed.test | RUN | 0.120771 | 0.300298 | 0.370390 | 0.001306 | 0.001252 | 0.001015 |
| test_pragma_pack.test | RUN | 0.116674 | 0.300795 | 0.370282 | 0.001371 | 0.001386 | 0.001076 |
| test_data.test | RUN | 0.141376 | 0.559151 | 0.539348 | 0.001244 | 0.001296 | 0.001145 |
| test_comparison.test | RUN | 0.197133 | 0.645913 | 0.714824 | 0.001164 | 0.001205 | 0.001144 |
| test_comparison_no_simd.test | RUN | 0.192807 | 0.737224 | 0.660649 | 0.001253 | 0.001308 | 0.001239 |
| test_io.test | RUN | 0.278336 | 1.268437 | 1.099184 | 0.001253 | 0.001514 | 0.001246 |
| test_io_no_simd.test | RUN | 0.280993 | 1.233824 | 1.058096 | 0.001138 | 0.001337 | 0.001307 |
| test_io_2.test | RUN | 0.213670 | 1.311520 | 0.785860 | 0.001294 | 0.001466 | 0.001236 |
| test_io_2_no_simd.test | RUN | 0.189332 | 1.220967 | 0.701109 | 0.001405 | 0.001282 | 0.001308 |
| test_to_chars.test | RUN | 0.190469 | 0.823212 | 0.714920 | 0.001423 | 0.001371 | 0.001184 |
| test_to_chars_no_simd.test | RUN | 0.185535 | 0.821739 | 0.689835 | 0.001292 | 0.001342 | 0.001195 |
| test_to_chars_2.test | RUN | 0.236831 | 1.502114 | 0.843791 | 0.001258 | 0.001296 | 0.001186 |
| test_to_chars_2_no_simd.test | RUN | 0.252843 | 1.595721 | 0.781961 | 0.001189 | 0.001181 | 0.001202 |
| test_to_chars_3.test | RUN | 0.149334 | 0.523030 | 0.523017 | 0.001231 | 0.001283 | 0.001096 |
| test_from_chars.test | RUN | 0.173449 | 0.751696 | 0.602485 | 0.001146 | 0.001180 | 0.001207 |
| test_from_chars_no_simd.test | RUN | 0.136789 | 0.605369 | 0.497729 | 0.001217 | 0.001103 | 0.001093 |
| test_from_chars_2.test | RUN | 0.163132 | 0.703275 | 0.573618 | 0.001112 | 0.001080 | 0.001144 |
| test_from_chars_2_no_simd.test | RUN | 0.136267 | 0.532978 | 0.470114 | 0.001152 | 0.001177 | 0.001123 |
| test_uuid_from_string.test | RUN | 0.186733 | 0.776885 | 0.698117 | 0.001231 | 0.001219 | 0.001110 |
| test_uuid_from_string_2.test | RUN | 0.180432 | 0.712100 | 0.593704 | 0.001467 | 0.001604 | 0.001445 |
| test_uuid_from_string_3.test | RUN | 0.175854 | 0.699607 | 0.610961 | 0.001266 | 0.001311 | 0.001155 |
| test_uuid_clock.test | RUN | 0.106277 | 0.284051 | 0.360963 | 0.001286 | 0.001356 | 0.001145 |
| test_nil_generator.test | RUN | 0.126938 | 0.331444 | 0.420786 | 0.001157 | 0.001220 | 0.001372 |
| test_string_generator.test | RUN | 0.164001 | 0.565274 | 0.593000 | 0.001272 | 0.001328 | 0.001242 |
| test_string_generator_2.test | RUN | 0.177343 | 0.792390 | 0.654079 | 0.001200 | 0.001065 | 0.001145 |
| test_random_generator.test | RUN | 0.287697 | 1.533109 | 0.999828 | 0.004260 | 0.004179 | 0.004155 |
| test_random_generator_2.test | RUN | 0.193701 | 0.590945 | 0.673195 | 0.001281 | 0.001256 | 0.001240 |
| test_name_generator.test | RUN | 0.185913 | 1.989716 | 0.734456 | 0.001081 | 0.001238 | 0.001268 |
| test_namespaces.test | RUN | 0.143607 | 0.415496 | 0.474029 | 0.001147 | 0.001198 | 0.001083 |
| test_name_generator_md5.test | RUN | 0.195912 | 0.948355 | 0.719304 | 0.001077 | 0.001251 | 0.001291 |
| test_name_generator_sha1.test | RUN | 0.186318 | 2.925749 | 0.701135 | 0.001340 | 0.001270 | 0.001158 |
| test_time_generator.test | RUN | 0.186305 | 0.581554 | 0.660582 | 0.001068 | 0.001396 | 0.001173 |
| test_time_generator_v1.test | RUN | 0.210161 | 0.646956 | 0.734655 | 0.001478 | 0.001804 | 0.001674 |
| test_time_generator_v1_2.test | RUN | 0.203456 | 0.608629 | 0.686384 | 0.001415 | 0.001584 | 0.001575 |
| test_time_generator_v1_3.test | RUN | 0.221452 | 0.632354 | 0.748126 | 0.003434 | 0.003555 | 0.003994 |
| test_time_generator_v6.test | RUN | 0.210740 | 0.645652 | 0.735445 | 0.001811 | 0.001735 | 0.001758 |
| test_time_generator_v6_2.test | RUN | 0.208528 | 0.603715 | 0.710026 | 0.001452 | 0.001664 | 0.001500 |
| test_time_generator_v6_3.test | RUN | 0.228988 | 0.634708 | 0.773303 | 0.003222 | 0.003128 | 0.003585 |
| test_time_generator_v7.test | RUN | 0.197897 | 0.641176 | 0.714498 | 0.001231 | 0.001528 | 0.001432 |
| test_time_generator_v7_2.test | RUN | 0.181764 | 0.564793 | 0.652065 | 0.001170 | 0.001422 | 0.001302 |
| test_time_generator_v7_3.test | RUN | 0.190743 | 0.711586 | 0.657688 | 0.002710 | 0.002767 | 0.002662 |
| test_serialization.test | RUN | 0.340662 | 1.102133 | 1.210954 | 0.001532 | 0.001453 | 0.001449 |
| test_tagging.test | RUN | 0.193173 | 0.677452 | 0.667903 | 0.001283 | 0.001257 | 0.001224 |
| test_uuid_class.test | RUN | 0.201699 | 0.600615 | 0.692111 | 0.001257 | 0.001024 | 0.001175 |
| test_uuid_in_map.test | RUN | 0.218393 | 0.695962 | 0.770026 | 0.001110 | 0.001186 | 0.001242 |
| test_hash.test | RUN | 0.215821 | 0.620312 | 0.704346 | 0.001204 | 0.001344 | 0.001129 |
| test_hash_value.test | RUN | 0.153139 | 0.434640 | 0.524335 | 0.004122 | 0.004180 | 0.004076 |
| test_std_unordered.test | RUN | 0.208062 | 0.715036 | 0.714875 | 0.001258 | 0.001277 | 0.001222 |
| test_boost_unordered.test | RUN | 0.292874 | 0.914708 | 0.932911 | 0.001412 | 0.001229 | 0.001117 |
| test_detail_md5.test | RUN | 0.143162 | 0.436519 | 0.502483 | 0.001222 | 0.001403 | 0.001352 |
| test_detail_sha1.test | RUN | 0.129993 | 0.558325 | 0.482612 | 0.008007 | 0.008189 | 0.007249 |
| test_detail_endian.test | RUN | 0.105559 | 0.324112 | 0.338922 | 0.001135 | 0.001238 | 0.001171 |
| test_detail_chacha20.test | RUN | 0.112954 | 0.397760 | 0.356678 | 0.001157 | 0.001143 | 0.001292 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.094511 | 0.216109 | 0.297170 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.095401 | 0.217024 | 0.295618 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.160823 | 0.429336 | 0.511539 | 0.001300 | 0.001273 | 0.001234 |
| test_bench_random.test | RUN | 0.183619 | 0.575442 | 0.687984 | 0.016434 | 0.016550 | 0.016544 |
| test_entropy_error.test | RUN | 0.091454 | 0.257144 | 0.317537 | 0.001213 | 0.001233 | 0.000934 |
| test_detail_random_provider.test | RUN | 0.174041 | 0.442046 | 0.597007 | 0.001279 | 0.001239 | 0.001120 |
| test_constants.test | RUN | 0.146115 | 0.421640 | 0.488654 | 0.001171 | 0.001191 | 0.001303 |
| test_uuid_cx.test | COMPILE | 0.081802 | 0.188269 | 0.254170 | — | — | — |
| test_uuid_cx2.test | RUN | 0.152998 | 0.479763 | 0.542156 | 0.001304 | 0.001346 | 0.001197 |
| test_uuid_cx3.test | RUN | 0.135741 | 0.362705 | 0.464568 | 0.001299 | 0.001197 | 0.001176 |
| test_uuid_cx3_no_simd.test | RUN | 0.123498 | 0.350644 | 0.419576 | 0.001247 | 0.001128 | 0.001117 |
| test_hash_value_cx.test | RUN | 0.120506 | 0.325743 | 0.414759 | 0.001067 | 0.001209 | 0.001087 |
| test_string_generator_cx.test | RUN | 0.115835 | 0.418619 | 0.487483 | 0.001325 | 0.001075 | 0.001133 |
| test_string_generator_cx2.test | RUN | 0.190306 | 0.522740 | 0.556756 | 0.001077 | 0.001262 | 0.001261 |
| test_constants_cx.test | RUN | 0.116514 | 0.285866 | 0.384778 | 0.001245 | 0.001139 | 0.001177 |
| test_from_chars_cx.test | RUN | 0.162372 | 0.555291 | 0.518058 | 0.001160 | 0.001118 | 0.001312 |
| test_from_chars_cx2.test | RUN | 0.169151 | 0.689563 | 0.589187 | 0.001229 | 0.000848 | 0.001252 |
| test_to_chars_cx.test | RUN | 0.164624 | 0.632819 | 0.622842 | 0.000900 | 0.001422 | 0.000894 |
| test_uuid_from_string_cx.test | RUN | 0.160167 | 0.653814 | 0.608183 | 0.000871 | 0.000901 | 0.000872 |
| quick.test | RUN | 0.158201 | 0.502793 | 0.604163 | 0.000806 | 0.000829 | 0.000871 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.001× | 0.999×, 1.004× | 1.000× |
| clang | 1.006× | 1.005×, 1.006× | 1.007× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000777s | 0.000788s | 0.000796s | byte equality observed |
| test_alignment.test | 10 | 0.000781s | 0.000800s | 0.000799s | byte equality observed |
| test_alignment_2.test | 10 | 0.000784s | 0.000790s | 0.000807s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000731s | 0.000728s | 0.000733s | byte equality observed |
| test_bench_random.test | 2 | 0.015995s | 0.015957s | 0.015922s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000790s | 0.000784s | 0.000770s | byte equality observed |
| test_comparison.test | 10 | 0.000739s | 0.000749s | 0.000741s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000790s | 0.000788s | 0.000798s | byte equality observed |
| test_constants.test | 10 | 0.000798s | 0.000791s | 0.000792s | byte equality observed |
| test_constants_cx.test | 10 | 0.000784s | 0.000759s | 0.000763s | byte equality observed |
| test_data.test | 10 | 0.000790s | 0.000788s | 0.000772s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000810s | 0.000799s | 0.000813s | byte equality observed |
| test_detail_endian.test | 10 | 0.000813s | 0.000799s | 0.000803s | byte equality observed |
| test_detail_md5.test | 10 | 0.000838s | 0.000821s | 0.000826s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000822s | 0.000815s | 0.000798s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005629s | 0.006466s | 0.005693s | byte equality observed |
| test_entropy_error.test | 10 | 0.000754s | 0.000711s | 0.000728s | byte equality observed |
| test_from_chars.test | 10 | 0.000736s | 0.000729s | 0.000743s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000808s | 0.000807s | 0.000807s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000797s | 0.000819s | 0.000792s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000821s | 0.000800s | 0.000807s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000819s | 0.000788s | 0.000790s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000825s | 0.000801s | 0.000809s | byte equality observed |
| test_hash.test | 10 | 0.000804s | 0.000804s | 0.000819s | byte equality observed |
| test_hash_value.test | 6 | 0.003222s | 0.003173s | 0.003128s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000753s | 0.000754s | 0.000728s | byte equality observed |
| test_include1.test | 10 | 0.000356s | 0.000346s | 0.000733s | byte equality observed |
| test_io.test | 10 | 0.000830s | 0.000851s | 0.000855s | byte equality observed |
| test_io_2.test | 10 | 0.000875s | 0.000900s | 0.000874s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000886s | 0.000903s | 0.000874s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000844s | 0.000852s | 0.000843s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000786s | 0.000776s | 0.000784s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000824s | 0.000821s | 0.000813s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000823s | 0.000811s | 0.000824s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000821s | 0.000843s | 0.000808s | byte equality observed |
| test_namespaces.test | 10 | 0.000786s | 0.000784s | 0.000794s | byte equality observed |
| test_nil_generator.test | 10 | 0.000792s | 0.000775s | 0.000798s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000752s | 0.000776s | 0.000756s | byte equality observed |
| test_random_generator.test | 5 | 0.003748s | 0.003712s | 0.003711s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000755s | 0.000755s | 0.000740s | byte equality observed |
| test_serialization.test | 10 | 0.000883s | 0.000857s | 0.000869s | byte equality observed |
| test_std_unordered.test | 10 | 0.000880s | 0.000856s | 0.000871s | byte equality observed |
| test_string_generator.test | 10 | 0.000861s | 0.000867s | 0.000864s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000820s | 0.000818s | 0.000830s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000817s | 0.000783s | 0.000798s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000815s | 0.000806s | 0.000829s | byte equality observed |
| test_tagging.test | 10 | 0.000821s | 0.000817s | 0.000812s | byte equality observed |
| test_time_generator.test | 10 | 0.000828s | 0.000830s | 0.000829s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001118s | 0.001225s | 0.001216s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001006s | 0.001009s | 0.001027s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004270s | 0.004169s | 0.004540s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001153s | 0.001254s | 0.001260s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001007s | 0.001034s | 0.001030s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004785s | 0.004532s | 0.004606s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.000985s | 0.001019s | 0.001049s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000852s | 0.000853s | 0.000864s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002313s | 0.002324s | 0.002319s | byte equality observed |
| test_to_chars.test | 8 | 0.000801s | 0.000802s | 0.000800s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000783s | 0.000774s | 0.000773s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000816s | 0.000807s | 0.000792s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000789s | 0.000815s | 0.000794s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000787s | 0.000771s | 0.000800s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000855s | 0.000826s | 0.000871s | byte equality observed |
| test_uuid.test | 10 | 0.000824s | 0.000803s | 0.000798s | byte equality observed |
| test_uuid_2.test | 10 | 0.000847s | 0.000835s | 0.000807s | byte equality observed |
| test_uuid_3.test | 10 | 0.000790s | 0.000786s | 0.000805s | byte equality observed |
| test_uuid_class.test | 10 | 0.000817s | 0.000806s | 0.000811s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000808s | 0.000800s | 0.000800s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000806s | 0.000812s | 0.000825s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000816s | 0.000805s | 0.000790s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000794s | 0.000799s | 0.000779s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000803s | 0.000813s | 0.000789s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000959s | 0.000939s | 0.000960s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000854s | 0.000841s | 0.000876s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000790s | 0.000781s | 0.000815s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000801s | 0.000839s | 0.000810s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000802s | 0.000782s | 0.000789s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50687365954).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
