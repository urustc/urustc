# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.338127 | 0.791512 | 1.075546 | 0.000497 | 0.000531 | 0.001159 |
| test_uuid.test | RUN | 0.223290 | 0.660657 | 0.771101 | 0.001171 | 0.001145 | 0.001023 |
| test_uuid_no_simd.test | RUN | 0.217303 | 0.642425 | 0.684625 | 0.001257 | 0.001222 | 0.001012 |
| test_uuid_2.test | RUN | 0.152087 | 0.485002 | 0.514007 | 0.001439 | 0.001240 | 0.001000 |
| test_uuid_3.test | RUN | 0.120957 | 0.329135 | 0.411750 | 0.001414 | 0.001327 | 0.000992 |
| test_alignment.test | RUN | 0.119331 | 0.299697 | 0.353132 | 0.001190 | 0.001126 | 0.001016 |
| test_alignment_2.test | RUN | 0.113954 | 0.292230 | 0.366706 | 0.001256 | 0.001203 | 0.001237 |
| test_attribute_packed.test | RUN | 0.117555 | 0.301155 | 0.367023 | 0.001307 | 0.001346 | 0.001037 |
| test_pragma_pack.test | RUN | 0.118989 | 0.300892 | 0.362449 | 0.001224 | 0.001231 | 0.001025 |
| test_data.test | RUN | 0.140267 | 0.554650 | 0.526916 | 0.001244 | 0.001340 | 0.000999 |
| test_comparison.test | RUN | 0.194972 | 0.644437 | 0.722991 | 0.001397 | 0.001208 | 0.000848 |
| test_comparison_no_simd.test | RUN | 0.194693 | 0.728199 | 0.641557 | 0.001122 | 0.001302 | 0.001006 |
| test_io.test | RUN | 0.277368 | 1.239278 | 1.111230 | 0.001398 | 0.001246 | 0.001142 |
| test_io_no_simd.test | RUN | 0.281567 | 1.235480 | 1.038851 | 0.001162 | 0.001414 | 0.001104 |
| test_io_2.test | RUN | 0.211494 | 1.284171 | 0.764025 | 0.001299 | 0.001352 | 0.001227 |
| test_io_2_no_simd.test | RUN | 0.192208 | 1.235707 | 0.712917 | 0.001182 | 0.001314 | 0.001197 |
| test_to_chars.test | RUN | 0.189648 | 0.810144 | 0.710897 | 0.001269 | 0.001326 | 0.001103 |
| test_to_chars_no_simd.test | RUN | 0.188608 | 0.810036 | 0.681676 | 0.001390 | 0.001124 | 0.001107 |
| test_to_chars_2.test | RUN | 0.239971 | 1.485803 | 0.857686 | 0.001260 | 0.001111 | 0.001056 |
| test_to_chars_2_no_simd.test | RUN | 0.258412 | 1.596592 | 0.772905 | 0.001278 | 0.001243 | 0.001026 |
| test_to_chars_3.test | RUN | 0.149085 | 0.512660 | 0.509892 | 0.001084 | 0.001142 | 0.001038 |
| test_from_chars.test | RUN | 0.176318 | 0.751596 | 0.580804 | 0.001044 | 0.001156 | 0.001107 |
| test_from_chars_no_simd.test | RUN | 0.140441 | 0.594123 | 0.493800 | 0.001306 | 0.001233 | 0.001111 |
| test_from_chars_2.test | RUN | 0.167913 | 0.706091 | 0.585420 | 0.001093 | 0.001314 | 0.001056 |
| test_from_chars_2_no_simd.test | RUN | 0.133549 | 0.531595 | 0.454922 | 0.001169 | 0.001249 | 0.001023 |
| test_uuid_from_string.test | RUN | 0.194652 | 0.775824 | 0.703829 | 0.001358 | 0.001345 | 0.001157 |
| test_uuid_from_string_2.test | RUN | 0.179550 | 0.709644 | 0.591278 | 0.001548 | 0.001463 | 0.001368 |
| test_uuid_from_string_3.test | RUN | 0.177359 | 0.707291 | 0.604368 | 0.001146 | 0.001403 | 0.001126 |
| test_uuid_clock.test | RUN | 0.103304 | 0.286791 | 0.357062 | 0.001021 | 0.001358 | 0.001003 |
| test_nil_generator.test | RUN | 0.125099 | 0.332866 | 0.418955 | 0.001309 | 0.001234 | 0.001134 |
| test_string_generator.test | RUN | 0.159753 | 0.568924 | 0.584709 | 0.001300 | 0.001379 | 0.001085 |
| test_string_generator_2.test | RUN | 0.177572 | 0.798695 | 0.645463 | 0.001132 | 0.001128 | 0.001003 |
| test_random_generator.test | RUN | 0.284529 | 1.525705 | 0.990424 | 0.004324 | 0.004370 | 0.004087 |
| test_random_generator_2.test | RUN | 0.190013 | 0.578464 | 0.660728 | 0.001268 | 0.001220 | 0.000980 |
| test_name_generator.test | RUN | 0.182853 | 1.995848 | 0.716311 | 0.001211 | 0.001199 | 0.001059 |
| test_namespaces.test | RUN | 0.142018 | 0.422305 | 0.469640 | 0.001167 | 0.001235 | 0.001030 |
| test_name_generator_md5.test | RUN | 0.200761 | 0.937552 | 0.708909 | 0.001485 | 0.001384 | 0.001077 |
| test_name_generator_sha1.test | RUN | 0.188383 | 2.952954 | 0.689438 | 0.001256 | 0.001383 | 0.001103 |
| test_time_generator.test | RUN | 0.189076 | 0.579678 | 0.647168 | 0.001338 | 0.001383 | 0.001082 |
| test_time_generator_v1.test | RUN | 0.212095 | 0.634930 | 0.711565 | 0.001605 | 0.001640 | 0.001576 |
| test_time_generator_v1_2.test | RUN | 0.208029 | 0.606067 | 0.687145 | 0.001700 | 0.001606 | 0.001386 |
| test_time_generator_v1_3.test | RUN | 0.224634 | 0.629748 | 0.755695 | 0.004318 | 0.003532 | 0.004026 |
| test_time_generator_v6.test | RUN | 0.213384 | 0.640075 | 0.717689 | 0.001743 | 0.001643 | 0.001552 |
| test_time_generator_v6_2.test | RUN | 0.207581 | 0.607593 | 0.684593 | 0.001378 | 0.001484 | 0.001308 |
| test_time_generator_v6_3.test | RUN | 0.227469 | 0.634166 | 0.762873 | 0.005022 | 0.002794 | 0.003474 |
| test_time_generator_v7.test | RUN | 0.200782 | 0.635591 | 0.692155 | 0.001280 | 0.001468 | 0.001433 |
| test_time_generator_v7_2.test | RUN | 0.187278 | 0.558515 | 0.639863 | 0.001224 | 0.001306 | 0.001178 |
| test_time_generator_v7_3.test | RUN | 0.189788 | 0.715654 | 0.649537 | 0.002551 | 0.002903 | 0.002616 |
| test_serialization.test | RUN | 0.343796 | 1.093971 | 1.216649 | 0.001310 | 0.001426 | 0.001151 |
| test_tagging.test | RUN | 0.192400 | 0.673908 | 0.660540 | 0.001244 | 0.001380 | 0.001100 |
| test_uuid_class.test | RUN | 0.193281 | 0.602200 | 0.690081 | 0.001240 | 0.001168 | 0.001022 |
| test_uuid_in_map.test | RUN | 0.217837 | 0.691129 | 0.758816 | 0.001141 | 0.001115 | 0.001020 |
| test_hash.test | RUN | 0.207353 | 0.620457 | 0.693546 | 0.001236 | 0.001167 | 0.001091 |
| test_hash_value.test | RUN | 0.152158 | 0.439709 | 0.506585 | 0.004173 | 0.004379 | 0.003884 |
| test_std_unordered.test | RUN | 0.198420 | 0.705688 | 0.708973 | 0.001288 | 0.001272 | 0.001090 |
| test_boost_unordered.test | RUN | 0.285627 | 0.909741 | 0.920914 | 0.001471 | 0.001221 | 0.001063 |
| test_detail_md5.test | RUN | 0.135824 | 0.433579 | 0.502735 | 0.001176 | 0.001270 | 0.001069 |
| test_detail_sha1.test | RUN | 0.129643 | 0.564906 | 0.470107 | 0.007915 | 0.008425 | 0.007001 |
| test_detail_endian.test | RUN | 0.102046 | 0.317605 | 0.330760 | 0.001115 | 0.001170 | 0.001099 |
| test_detail_chacha20.test | RUN | 0.105876 | 0.395527 | 0.356945 | 0.001072 | 0.001236 | 0.001052 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.090439 | 0.219983 | 0.277907 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.090142 | 0.219039 | 0.272459 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.153861 | 0.433624 | 0.489163 | 0.001182 | 0.001233 | 0.001036 |
| test_bench_random.test | RUN | 0.175992 | 0.571818 | 0.671482 | 0.016681 | 0.016790 | 0.016537 |
| test_entropy_error.test | RUN | 0.087959 | 0.254715 | 0.300047 | 0.001181 | 0.001176 | 0.001055 |
| test_detail_random_provider.test | RUN | 0.172384 | 0.450242 | 0.581656 | 0.001276 | 0.001240 | 0.001083 |
| test_constants.test | RUN | 0.134809 | 0.418041 | 0.470798 | 0.001073 | 0.001299 | 0.001016 |
| test_uuid_cx.test | COMPILE | 0.076555 | 0.189902 | 0.236545 | — | — | — |
| test_uuid_cx2.test | RUN | 0.148782 | 0.484437 | 0.514187 | 0.001225 | 0.001150 | 0.001091 |
| test_uuid_cx3.test | RUN | 0.129702 | 0.371538 | 0.457029 | 0.001052 | 0.001276 | 0.001105 |
| test_uuid_cx3_no_simd.test | RUN | 0.124118 | 0.347604 | 0.399158 | 0.001060 | 0.001149 | 0.001064 |
| test_hash_value_cx.test | RUN | 0.119282 | 0.330863 | 0.399473 | 0.001274 | 0.001173 | 0.001005 |
| test_string_generator_cx.test | RUN | 0.132049 | 0.420291 | 0.474118 | 0.001227 | 0.001171 | 0.001062 |
| test_string_generator_cx2.test | RUN | 0.189170 | 0.520975 | 0.541299 | 0.001095 | 0.001195 | 0.000971 |
| test_constants_cx.test | RUN | 0.115192 | 0.284254 | 0.382288 | 0.001303 | 0.001318 | 0.000969 |
| test_from_chars_cx.test | RUN | 0.158786 | 0.556963 | 0.509514 | 0.001123 | 0.001248 | 0.000931 |
| test_from_chars_cx2.test | RUN | 0.165968 | 0.686634 | 0.571176 | 0.001118 | 0.001149 | 0.001119 |
| test_to_chars_cx.test | RUN | 0.163860 | 0.643554 | 0.596495 | 0.001079 | 0.000884 | 0.000773 |
| test_uuid_from_string_cx.test | RUN | 0.167882 | 0.645189 | 0.597087 | 0.000843 | 0.000901 | 0.000789 |
| quick.test | RUN | 0.169926 | 0.491965 | 0.573572 | 0.000777 | 0.000805 | 0.000742 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.002× | 1.009×, 0.996× | 0.999× |
| clang | 1.000× | 1.002×, 0.999× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.000788s | 0.000786s | 0.000784s | byte equality observed |
| test_alignment.test | 10 | 0.000779s | 0.000814s | 0.000798s | byte equality observed |
| test_alignment_2.test | 10 | 0.000811s | 0.000796s | 0.000792s | byte equality observed |
| test_attribute_packed.test | 10 | 0.000752s | 0.000735s | 0.000732s | byte equality observed |
| test_bench_random.test | 2 | 0.016287s | 0.016309s | 0.016288s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.000793s | 0.000778s | 0.000778s | byte equality observed |
| test_comparison.test | 10 | 0.000757s | 0.000724s | 0.000732s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.000797s | 0.000780s | 0.000759s | byte equality observed |
| test_constants.test | 10 | 0.000788s | 0.000803s | 0.000795s | byte equality observed |
| test_constants_cx.test | 10 | 0.000793s | 0.000783s | 0.000770s | byte equality observed |
| test_data.test | 10 | 0.000810s | 0.000794s | 0.000793s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.000787s | 0.000792s | 0.000794s | byte equality observed |
| test_detail_endian.test | 10 | 0.000809s | 0.000785s | 0.000776s | byte equality observed |
| test_detail_md5.test | 10 | 0.000850s | 0.000815s | 0.000819s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.000824s | 0.000793s | 0.000798s | byte equality observed |
| test_detail_sha1.test | 4 | 0.005663s | 0.006402s | 0.005756s | byte equality observed |
| test_entropy_error.test | 10 | 0.000749s | 0.000750s | 0.000741s | byte equality observed |
| test_from_chars.test | 10 | 0.000741s | 0.000746s | 0.000735s | byte equality observed |
| test_from_chars_2.test | 10 | 0.000789s | 0.000772s | 0.000794s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.000776s | 0.000790s | 0.000803s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.000806s | 0.000805s | 0.000818s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.000801s | 0.000781s | 0.000831s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.000799s | 0.000796s | 0.000832s | byte equality observed |
| test_hash.test | 10 | 0.000826s | 0.000797s | 0.000796s | byte equality observed |
| test_hash_value.test | 6 | 0.003238s | 0.003230s | 0.003150s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.000754s | 0.000747s | 0.000733s | byte equality observed |
| test_include1.test | 10 | 0.000339s | 0.000346s | 0.000726s | byte equality observed |
| test_io.test | 10 | 0.000828s | 0.000838s | 0.000848s | byte equality observed |
| test_io_2.test | 10 | 0.000878s | 0.000903s | 0.000860s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.000877s | 0.000902s | 0.000867s | byte equality observed |
| test_io_no_simd.test | 10 | 0.000881s | 0.000862s | 0.000848s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.000800s | 0.000791s | 0.000825s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.000822s | 0.000810s | 0.000828s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.000828s | 0.000813s | 0.000847s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.000850s | 0.000848s | 0.000827s | byte equality observed |
| test_namespaces.test | 10 | 0.000813s | 0.000794s | 0.000799s | byte equality observed |
| test_nil_generator.test | 10 | 0.000797s | 0.000783s | 0.000785s | byte equality observed |
| test_pragma_pack.test | 10 | 0.000781s | 0.000752s | 0.000754s | byte equality observed |
| test_random_generator.test | 5 | 0.003819s | 0.003801s | 0.003785s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.000765s | 0.000754s | 0.000750s | byte equality observed |
| test_serialization.test | 10 | 0.000881s | 0.000884s | 0.000861s | byte equality observed |
| test_std_unordered.test | 10 | 0.000845s | 0.000852s | 0.000852s | byte equality observed |
| test_string_generator.test | 10 | 0.000857s | 0.000858s | 0.000887s | byte equality observed |
| test_string_generator_2.test | 10 | 0.000799s | 0.000823s | 0.000801s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.000793s | 0.000804s | 0.000770s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.000828s | 0.000786s | 0.000793s | byte equality observed |
| test_tagging.test | 10 | 0.000809s | 0.000833s | 0.000787s | byte equality observed |
| test_time_generator.test | 10 | 0.000829s | 0.000835s | 0.000820s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001115s | 0.001209s | 0.001221s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.000997s | 0.001025s | 0.001031s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004367s | 0.004250s | 0.004553s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001169s | 0.001222s | 0.001238s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001019s | 0.001031s | 0.001046s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004773s | 0.004547s | 0.004553s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.000981s | 0.001038s | 0.001028s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.000852s | 0.000867s | 0.000835s | byte equality observed |
| test_time_generator_v7_3.test | 7 | 0.002350s | 0.002339s | 0.002364s | byte equality observed |
| test_to_chars.test | 10 | 0.000803s | 0.000809s | 0.000799s | byte equality observed |
| test_to_chars_2.test | 10 | 0.000765s | 0.000808s | 0.000793s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.000830s | 0.000813s | 0.000793s | byte equality observed |
| test_to_chars_3.test | 10 | 0.000816s | 0.000818s | 0.000783s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.000793s | 0.000810s | 0.000796s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.000847s | 0.000831s | 0.000801s | byte equality observed |
| test_uuid.test | 10 | 0.000800s | 0.000791s | 0.000801s | byte equality observed |
| test_uuid_2.test | 10 | 0.000813s | 0.000794s | 0.000807s | byte equality observed |
| test_uuid_3.test | 10 | 0.000822s | 0.000836s | 0.000809s | byte equality observed |
| test_uuid_class.test | 10 | 0.000831s | 0.000831s | 0.000829s | byte equality observed |
| test_uuid_clock.test | 10 | 0.000801s | 0.000810s | 0.000804s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.000814s | 0.000786s | 0.000807s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.000816s | 0.000774s | 0.000803s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.000827s | 0.000806s | 0.000801s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.000826s | 0.000802s | 0.000791s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.000954s | 0.000947s | 0.000995s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.000875s | 0.000883s | 0.000860s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.000795s | 0.000808s | 0.000781s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.000832s | 0.000806s | 0.000805s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.000813s | 0.000801s | 0.000806s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50729114862).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
