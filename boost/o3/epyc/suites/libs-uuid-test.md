# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.605161 | 1.345835 | 2.291781 | 0.000904 | 0.000939 | 0.001943 |
| test_uuid.test | RUN | 0.412381 | 1.063627 | 1.603000 | 0.002132 | 0.002145 | 0.001942 |
| test_uuid_no_simd.test | RUN | 0.358252 | 1.047127 | 1.379148 | 0.002070 | 0.002156 | 0.001946 |
| test_uuid_2.test | RUN | 0.274655 | 0.742685 | 1.014646 | 0.001962 | 0.002112 | 0.001607 |
| test_uuid_3.test | RUN | 0.224503 | 0.535691 | 0.865541 | 0.002054 | 0.002128 | 0.001728 |
| test_alignment.test | RUN | 0.215364 | 0.496653 | 0.761152 | 0.002081 | 0.001942 | 0.001956 |
| test_alignment_2.test | RUN | 0.200385 | 0.476075 | 0.716545 | 0.001888 | 0.002026 | 0.001730 |
| test_attribute_packed.test | RUN | 0.200986 | 0.497532 | 0.767600 | 0.002128 | 0.002160 | 0.001616 |
| test_pragma_pack.test | RUN | 0.220401 | 0.492357 | 0.769438 | 0.002048 | 0.002048 | 0.001946 |
| test_data.test | RUN | 0.240335 | 0.883399 | 1.023125 | 0.001985 | 0.002322 | 0.001928 |
| test_comparison.test | RUN | 0.329021 | 1.021518 | 1.468052 | 0.002198 | 0.001868 | 0.001815 |
| test_comparison_no_simd.test | RUN | 0.337487 | 1.210051 | 1.254541 | 0.001946 | 0.001762 | 0.001788 |
| test_io.test | RUN | 0.463475 | 1.866485 | 2.109672 | 0.002223 | 0.002096 | 0.002214 |
| test_io_no_simd.test | RUN | 0.459032 | 1.828157 | 1.934318 | 0.002061 | 0.001998 | 0.002133 |
| test_io_2.test | RUN | 0.353099 | 1.921808 | 1.484120 | 0.002356 | 0.002046 | 0.001854 |
| test_io_2_no_simd.test | RUN | 0.323010 | 1.829462 | 1.350289 | 0.002042 | 0.002170 | 0.001886 |
| test_to_chars.test | RUN | 0.321240 | 1.214989 | 1.343623 | 0.002252 | 0.002305 | 0.002170 |
| test_to_chars_no_simd.test | RUN | 0.319695 | 1.250266 | 1.316520 | 0.002104 | 0.001812 | 0.002337 |
| test_to_chars_2.test | RUN | 0.374788 | 2.210761 | 1.605062 | 0.002055 | 0.001984 | 0.002150 |
| test_to_chars_2_no_simd.test | RUN | 0.400273 | 2.370176 | 1.427171 | 0.002024 | 0.001810 | 0.001734 |
| test_to_chars_3.test | RUN | 0.256590 | 0.819389 | 1.029719 | 0.001939 | 0.002094 | 0.001611 |
| test_from_chars.test | RUN | 0.295909 | 1.163854 | 1.146098 | 0.001822 | 0.001895 | 0.002072 |
| test_from_chars_no_simd.test | RUN | 0.241608 | 0.932473 | 0.937104 | 0.001820 | 0.001810 | 0.001985 |
| test_from_chars_2.test | RUN | 0.274427 | 1.095227 | 1.120320 | 0.001933 | 0.001930 | 0.001972 |
| test_from_chars_2_no_simd.test | RUN | 0.232830 | 0.835809 | 0.930257 | 0.002076 | 0.001816 | 0.001906 |
| test_uuid_from_string.test | RUN | 0.326029 | 1.218232 | 1.366138 | 0.002067 | 0.002002 | 0.001844 |
| test_uuid_from_string_2.test | RUN | 0.294089 | 1.125756 | 1.170981 | 0.002340 | 0.002298 | 0.002575 |
| test_uuid_from_string_3.test | RUN | 0.296209 | 1.092652 | 1.148819 | 0.002298 | 0.002326 | 0.002237 |
| test_uuid_clock.test | RUN | 0.191822 | 0.486557 | 0.738606 | 0.001745 | 0.001976 | 0.001845 |
| test_nil_generator.test | RUN | 0.224530 | 0.546734 | 0.849155 | 0.002105 | 0.001533 | 0.002309 |
| test_string_generator.test | RUN | 0.276014 | 0.882831 | 1.161483 | 0.002172 | 0.002360 | 0.002342 |
| test_string_generator_2.test | RUN | 0.310093 | 1.248663 | 1.320072 | 0.002090 | 0.001860 | 0.002208 |
| test_random_generator.test | RUN | 0.487982 | 2.404565 | 1.885066 | 0.003506 | 0.003435 | 0.003504 |
| test_random_generator_2.test | RUN | 0.339653 | 0.950877 | 1.362700 | 0.002045 | 0.002048 | 0.001960 |
| test_name_generator.test | RUN | 0.316732 | 3.143214 | 1.362444 | 0.001888 | 0.002154 | 0.001804 |
| test_namespaces.test | RUN | 0.249453 | 0.678115 | 0.945433 | 0.001863 | 0.002278 | 0.001693 |
| test_name_generator_md5.test | RUN | 0.321395 | 1.469129 | 1.379357 | 0.002142 | 0.002238 | 0.002203 |
| test_name_generator_sha1.test | RUN | 0.312597 | 4.654985 | 1.353795 | 0.002068 | 0.002291 | 0.002030 |
| test_time_generator.test | RUN | 0.326945 | 0.934718 | 1.287557 | 0.001801 | 0.001963 | 0.001588 |
| test_time_generator_v1.test | RUN | 0.376649 | 1.026788 | 1.454560 | 0.002626 | 0.002659 | 0.002816 |
| test_time_generator_v1_2.test | RUN | 0.351007 | 0.952982 | 1.428159 | 0.002761 | 0.002391 | 0.002382 |
| test_time_generator_v1_3.test | RUN | 0.398972 | 1.007284 | 1.553101 | 0.006147 | 0.006083 | 0.006113 |
| test_time_generator_v6.test | RUN | 0.372538 | 1.027378 | 1.471272 | 0.002438 | 0.002614 | 0.002151 |
| test_time_generator_v6_2.test | RUN | 0.367306 | 0.973786 | 1.423868 | 0.002219 | 0.002573 | 0.002452 |
| test_time_generator_v6_3.test | RUN | 0.403688 | 1.005574 | 1.544110 | 0.005022 | 0.005713 | 0.005806 |
| test_time_generator_v7.test | RUN | 0.346134 | 1.033267 | 1.436728 | 0.002231 | 0.002688 | 0.002036 |
| test_time_generator_v7_2.test | RUN | 0.333282 | 0.885914 | 1.306732 | 0.002124 | 0.002218 | 0.001708 |
| test_time_generator_v7_3.test | RUN | 0.336891 | 1.153195 | 1.376541 | 0.002823 | 0.003354 | 0.003121 |
| test_serialization.test | RUN | 0.599989 | 1.726227 | 2.364456 | 0.002246 | 0.001858 | 0.002342 |
| test_tagging.test | RUN | 0.345789 | 1.114242 | 1.387480 | 0.002178 | 0.002136 | 0.001998 |
| test_uuid_class.test | RUN | 0.346609 | 0.970093 | 1.443781 | 0.001843 | 0.002028 | 0.002044 |
| test_uuid_in_map.test | RUN | 0.389684 | 1.143120 | 1.523507 | 0.002100 | 0.001950 | 0.002135 |
| test_hash.test | RUN | 0.385157 | 1.016920 | 1.471048 | 0.002060 | 0.001985 | 0.002118 |
| test_hash_value.test | RUN | 0.283489 | 0.692840 | 1.074337 | 0.006079 | 0.006196 | 0.006135 |
| test_std_unordered.test | RUN | 0.379097 | 1.116912 | 1.446251 | 0.001992 | 0.002145 | 0.002242 |
| test_boost_unordered.test | RUN | 0.500486 | 1.461831 | 1.830491 | 0.001816 | 0.002080 | 0.001896 |
| test_detail_md5.test | RUN | 0.247818 | 0.722256 | 1.074870 | 0.002112 | 0.002012 | 0.002196 |
| test_detail_sha1.test | RUN | 0.226040 | 0.914357 | 0.866315 | 0.013156 | 0.010947 | 0.012186 |
| test_detail_endian.test | RUN | 0.188763 | 0.508233 | 0.703675 | 0.001915 | 0.002186 | 0.002140 |
| test_detail_chacha20.test | RUN | 0.196579 | 0.638036 | 0.746564 | 0.001568 | 0.002018 | 0.002066 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.171546 | 0.365090 | 0.576144 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.166287 | 0.376849 | 0.598323 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.291398 | 0.686292 | 1.047263 | 0.002121 | 0.002157 | 0.002078 |
| test_bench_random.test | RUN | 0.329004 | 0.935085 | 1.371786 | 0.009242 | 0.009003 | 0.008986 |
| test_entropy_error.test | RUN | 0.165678 | 0.427950 | 0.632318 | 0.001995 | 0.001978 | 0.002078 |
| test_detail_random_provider.test | RUN | 0.316677 | 0.726409 | 1.233971 | 0.001870 | 0.001978 | 0.001700 |
| test_constants.test | RUN | 0.235859 | 0.677332 | 0.932537 | 0.001964 | 0.002230 | 0.002061 |
| test_uuid_cx.test | COMPILE | 0.137017 | 0.338136 | 0.496181 | — | — | — |
| test_uuid_cx2.test | RUN | 0.258013 | 0.745680 | 1.002485 | 0.002120 | 0.002096 | 0.002086 |
| test_uuid_cx3.test | RUN | 0.231931 | 0.605968 | 0.938242 | 0.001813 | 0.001753 | 0.001878 |
| test_uuid_cx3_no_simd.test | RUN | 0.214654 | 0.581886 | 0.852463 | 0.002026 | 0.001950 | 0.001952 |
| test_hash_value_cx.test | RUN | 0.217176 | 0.545310 | 0.831240 | 0.001591 | 0.001939 | 0.001667 |
| test_string_generator_cx.test | RUN | 0.237944 | 0.681529 | 0.978089 | 0.002012 | 0.002120 | 0.002068 |
| test_string_generator_cx2.test | RUN | 0.308863 | 0.823371 | 1.084547 | 0.001859 | 0.001976 | 0.001699 |
| test_constants_cx.test | RUN | 0.204859 | 0.473735 | 0.815297 | 0.001932 | 0.001623 | 0.001782 |
| test_from_chars_cx.test | RUN | 0.267366 | 0.898464 | 1.024485 | 0.002026 | 0.002249 | 0.002046 |
| test_from_chars_cx2.test | RUN | 0.277467 | 1.079996 | 1.119550 | 0.002051 | 0.001420 | 0.002106 |
| test_to_chars_cx.test | RUN | 0.284703 | 0.988739 | 1.178543 | 0.001616 | 0.002200 | 0.001316 |
| test_uuid_from_string_cx.test | RUN | 0.274890 | 1.048917 | 1.114434 | 0.001590 | 0.001986 | 0.001408 |
| quick.test | RUN | 0.290096 | 0.795770 | 1.096544 | 0.001506 | 0.001566 | 0.001311 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.983× | 0.982×, 0.985× | 0.997× |
| clang | 0.986× | 0.990×, 0.983× | 0.993× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001446s | 0.001447s | 0.001439s | byte equality observed |
| test_alignment.test | 10 | 0.001449s | 0.001444s | 0.001445s | byte equality observed |
| test_alignment_2.test | 10 | 0.001432s | 0.001423s | 0.001440s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001408s | 0.001393s | 0.001400s | byte equality observed |
| test_bench_random.test | 3 | 0.008454s | 0.008450s | 0.008376s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001471s | 0.001460s | 0.001454s | byte equality observed |
| test_comparison.test | 10 | 0.001455s | 0.001466s | 0.001473s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001492s | 0.001500s | 0.001467s | byte equality observed |
| test_constants.test | 10 | 0.001453s | 0.001484s | 0.001424s | byte equality observed |
| test_constants_cx.test | 10 | 0.001420s | 0.001434s | 0.001428s | byte equality observed |
| test_data.test | 10 | 0.001442s | 0.001445s | 0.001482s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001456s | 0.001430s | 0.001463s | byte equality observed |
| test_detail_endian.test | 10 | 0.001413s | 0.001465s | 0.001422s | byte equality observed |
| test_detail_md5.test | 10 | 0.001462s | 0.001508s | 0.001435s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001474s | 0.001475s | 0.001443s | byte equality observed |
| test_detail_sha1.test | 3 | 0.012467s | 0.010136s | 0.010073s | byte equality observed |
| test_entropy_error.test | 10 | 0.001428s | 0.001425s | 0.001379s | byte equality observed |
| test_from_chars.test | 10 | 0.001417s | 0.001372s | 0.001430s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001414s | 0.001427s | 0.001460s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001463s | 0.001442s | 0.001459s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001445s | 0.001444s | 0.001494s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001472s | 0.001454s | 0.001385s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001448s | 0.001460s | 0.001445s | byte equality observed |
| test_hash.test | 10 | 0.001462s | 0.001481s | 0.001470s | byte equality observed |
| test_hash_value.test | 5 | 0.005405s | 0.005413s | 0.005272s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001447s | 0.001426s | 0.001420s | byte equality observed |
| test_include1.test | 10 | 0.000644s | 0.000661s | 0.001397s | byte equality observed |
| test_io.test | 10 | 0.001547s | 0.001563s | 0.001508s | byte equality observed |
| test_io_2.test | 10 | 0.001600s | 0.001645s | 0.001616s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001641s | 0.001651s | 0.001645s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001578s | 0.001557s | 0.001539s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001472s | 0.001422s | 0.001460s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001507s | 0.001542s | 0.001494s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001513s | 0.001505s | 0.001476s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001538s | 0.001526s | 0.001495s | byte equality observed |
| test_namespaces.test | 10 | 0.001450s | 0.001445s | 0.001474s | byte equality observed |
| test_nil_generator.test | 10 | 0.001445s | 0.001420s | 0.001455s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001422s | 0.001422s | 0.001429s | byte equality observed |
| test_random_generator.test | 7 | 0.002909s | 0.002880s | 0.002921s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001466s | 0.001477s | 0.001439s | byte equality observed |
| test_serialization.test | 10 | 0.001605s | 0.001595s | 0.001553s | byte equality observed |
| test_std_unordered.test | 10 | 0.001555s | 0.001547s | 0.001557s | byte equality observed |
| test_string_generator.test | 10 | 0.001622s | 0.001579s | 0.001627s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001503s | 0.001490s | 0.001465s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001473s | 0.001485s | 0.001482s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001446s | 0.001489s | 0.001448s | byte equality observed |
| test_tagging.test | 10 | 0.001489s | 0.001479s | 0.001474s | byte equality observed |
| test_time_generator.test | 10 | 0.001504s | 0.001502s | 0.001493s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.002052s | 0.002106s | 0.002165s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001786s | 0.001863s | 0.001783s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004700s | 0.004486s | 0.004454s | byte equality observed |
| test_time_generator_v6.test | 7 | 0.002044s | 0.002110s | 0.002164s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001794s | 0.001832s | 0.001866s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.004657s | 0.004701s | 0.004833s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001810s | 0.001790s | 0.001848s | byte equality observed |
| test_time_generator_v7_2.test | 9 | 0.001548s | 0.001528s | 0.001495s | byte equality observed |
| test_time_generator_v7_3.test | 7 | 0.002518s | 0.002489s | 0.002498s | byte equality observed |
| test_to_chars.test | 10 | 0.001539s | 0.001547s | 0.001528s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001474s | 0.001487s | 0.001431s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001516s | 0.001474s | 0.001485s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001490s | 0.001450s | 0.001455s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001468s | 0.001448s | 0.001469s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001584s | 0.001553s | 0.001532s | byte equality observed |
| test_uuid.test | 10 | 0.001440s | 0.001425s | 0.001484s | byte equality observed |
| test_uuid_2.test | 10 | 0.001464s | 0.001453s | 0.001466s | byte equality observed |
| test_uuid_3.test | 10 | 0.001436s | 0.001473s | 0.001454s | byte equality observed |
| test_uuid_class.test | 10 | 0.001478s | 0.001456s | 0.001478s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001433s | 0.001473s | 0.001448s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001481s | 0.001462s | 0.001448s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001476s | 0.001476s | 0.001461s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001471s | 0.001441s | 0.001457s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001490s | 0.001481s | 0.001458s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001876s | 0.001844s | 0.001888s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001551s | 0.001565s | 0.001539s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001453s | 0.001471s | 0.001464s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001487s | 0.001467s | 0.001459s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001444s | 0.001444s | 0.001468s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50725813871).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
