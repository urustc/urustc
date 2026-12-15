# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.588841 | 1.320216 | 2.283599 | 0.000932 | 0.000958 | 0.002142 |
| test_uuid.test | RUN | 0.385381 | 1.040358 | 1.544683 | 0.002052 | 0.002217 | 0.002105 |
| test_uuid_no_simd.test | RUN | 0.350776 | 1.051711 | 1.411140 | 0.001854 | 0.002062 | 0.001654 |
| test_uuid_2.test | RUN | 0.253808 | 0.736710 | 0.986198 | 0.001902 | 0.002090 | 0.002036 |
| test_uuid_3.test | RUN | 0.229024 | 0.531201 | 0.862190 | 0.002055 | 0.002115 | 0.001810 |
| test_alignment.test | RUN | 0.198161 | 0.472163 | 0.741438 | 0.002105 | 0.001968 | 0.002190 |
| test_alignment_2.test | RUN | 0.206739 | 0.490351 | 0.740594 | 0.001960 | 0.002116 | 0.001978 |
| test_attribute_packed.test | RUN | 0.214989 | 0.479222 | 0.778701 | 0.001747 | 0.002220 | 0.001632 |
| test_pragma_pack.test | RUN | 0.195469 | 0.473010 | 0.765627 | 0.001898 | 0.002034 | 0.001936 |
| test_data.test | RUN | 0.244443 | 0.873782 | 1.041911 | 0.002064 | 0.002290 | 0.002084 |
| test_comparison.test | RUN | 0.327066 | 1.023196 | 1.438077 | 0.001874 | 0.002443 | 0.001621 |
| test_comparison_no_simd.test | RUN | 0.323157 | 1.158799 | 1.308593 | 0.001938 | 0.001761 | 0.001838 |
| test_io.test | RUN | 0.427858 | 1.874835 | 2.035429 | 0.002320 | 0.002081 | 0.002200 |
| test_io_no_simd.test | RUN | 0.407689 | 1.830712 | 1.937622 | 0.002074 | 0.002030 | 0.002133 |
| test_io_2.test | RUN | 0.327158 | 1.921107 | 1.450835 | 0.002231 | 0.002152 | 0.001902 |
| test_io_2_no_simd.test | RUN | 0.298214 | 1.822094 | 1.322908 | 0.001962 | 0.002064 | 0.002066 |
| test_to_chars.test | RUN | 0.293235 | 1.220796 | 1.387369 | 0.002342 | 0.002176 | 0.001987 |
| test_to_chars_no_simd.test | RUN | 0.284702 | 1.240812 | 1.258790 | 0.001922 | 0.002093 | 0.002291 |
| test_to_chars_2.test | RUN | 0.348200 | 2.208867 | 1.643370 | 0.002180 | 0.001944 | 0.001888 |
| test_to_chars_2_no_simd.test | RUN | 0.354792 | 2.399023 | 1.441395 | 0.002124 | 0.001864 | 0.002175 |
| test_to_chars_3.test | RUN | 0.239836 | 0.816340 | 0.958814 | 0.001922 | 0.001847 | 0.002010 |
| test_from_chars.test | RUN | 0.265740 | 1.172521 | 1.149359 | 0.001898 | 0.002108 | 0.002093 |
| test_from_chars_no_simd.test | RUN | 0.224331 | 0.918465 | 0.926670 | 0.001767 | 0.002006 | 0.001735 |
| test_from_chars_2.test | RUN | 0.258697 | 1.105773 | 1.087680 | 0.002020 | 0.002057 | 0.002224 |
| test_from_chars_2_no_simd.test | RUN | 0.213617 | 0.847274 | 0.920116 | 0.001834 | 0.002191 | 0.002442 |
| test_uuid_from_string.test | RUN | 0.310057 | 1.206014 | 1.341327 | 0.001914 | 0.002188 | 0.001888 |
| test_uuid_from_string_2.test | RUN | 0.272249 | 1.084891 | 1.126586 | 0.002180 | 0.002341 | 0.002144 |
| test_uuid_from_string_3.test | RUN | 0.274464 | 1.095635 | 1.189351 | 0.001992 | 0.002224 | 0.002448 |
| test_uuid_clock.test | RUN | 0.188945 | 0.443418 | 0.732393 | 0.001763 | 0.002176 | 0.001792 |
| test_nil_generator.test | RUN | 0.216319 | 0.528855 | 0.851904 | 0.002086 | 0.002226 | 0.001949 |
| test_string_generator.test | RUN | 0.268163 | 0.875245 | 1.161423 | 0.001898 | 0.002336 | 0.001977 |
| test_string_generator_2.test | RUN | 0.330899 | 1.233032 | 1.270861 | 0.001981 | 0.001984 | 0.001984 |
| test_random_generator.test | RUN | 0.450398 | 2.375842 | 1.924211 | 0.003372 | 0.003669 | 0.003532 |
| test_random_generator_2.test | RUN | 0.333380 | 0.942307 | 1.328631 | 0.001826 | 0.002144 | 0.001930 |
| test_name_generator.test | RUN | 0.290189 | 3.124461 | 1.420153 | 0.001865 | 0.002101 | 0.001801 |
| test_namespaces.test | RUN | 0.234346 | 0.672072 | 0.919130 | 0.001816 | 0.002123 | 0.001635 |
| test_name_generator_md5.test | RUN | 0.290594 | 1.442092 | 1.329919 | 0.002024 | 0.002053 | 0.002080 |
| test_name_generator_sha1.test | RUN | 0.287028 | 4.561669 | 1.296421 | 0.001881 | 0.002142 | 0.001992 |
| test_time_generator.test | RUN | 0.314015 | 0.925958 | 1.352083 | 0.001778 | 0.002138 | 0.002089 |
| test_time_generator_v1.test | RUN | 0.346436 | 0.986406 | 1.492843 | 0.002692 | 0.002805 | 0.002793 |
| test_time_generator_v1_2.test | RUN | 0.341758 | 0.950620 | 1.325449 | 0.002306 | 0.002570 | 0.002598 |
| test_time_generator_v1_3.test | RUN | 0.382735 | 1.001702 | 1.560327 | 0.005776 | 0.005496 | 0.005658 |
| test_time_generator_v6.test | RUN | 0.350095 | 0.997046 | 1.490338 | 0.002492 | 0.002692 | 0.002896 |
| test_time_generator_v6_2.test | RUN | 0.354945 | 0.947797 | 1.389493 | 0.002342 | 0.002496 | 0.002370 |
| test_time_generator_v6_3.test | RUN | 0.395044 | 1.007867 | 1.565341 | 0.005226 | 0.005096 | 0.005950 |
| test_time_generator_v7.test | RUN | 0.339854 | 1.000734 | 1.436443 | 0.001902 | 0.002584 | 0.002252 |
| test_time_generator_v7_2.test | RUN | 0.321760 | 0.894969 | 1.297681 | 0.002022 | 0.002200 | 0.001746 |
| test_time_generator_v7_3.test | RUN | 0.322150 | 1.170678 | 1.355499 | 0.002928 | 0.003225 | 0.003043 |
| test_serialization.test | RUN | 0.576133 | 1.698607 | 2.278376 | 0.002217 | 0.002120 | 0.002431 |
| test_tagging.test | RUN | 0.333503 | 1.111183 | 1.292628 | 0.001775 | 0.001783 | 0.002112 |
| test_uuid_class.test | RUN | 0.332515 | 0.976910 | 1.464675 | 0.001889 | 0.001772 | 0.002162 |
| test_uuid_in_map.test | RUN | 0.367573 | 1.127526 | 1.579681 | 0.001886 | 0.002186 | 0.002216 |
| test_hash.test | RUN | 0.377226 | 1.023068 | 1.465506 | 0.002124 | 0.002036 | 0.002640 |
| test_hash_value.test | RUN | 0.267651 | 0.692619 | 1.042792 | 0.006045 | 0.005995 | 0.006104 |
| test_std_unordered.test | RUN | 0.337700 | 1.126794 | 1.396724 | 0.002114 | 0.002150 | 0.002228 |
| test_boost_unordered.test | RUN | 0.474574 | 1.461666 | 1.815718 | 0.001812 | 0.002424 | 0.002155 |
| test_detail_md5.test | RUN | 0.220971 | 0.704411 | 1.060470 | 0.001865 | 0.001885 | 0.002055 |
| test_detail_sha1.test | RUN | 0.211389 | 0.909280 | 0.911423 | 0.012806 | 0.011517 | 0.012015 |
| test_detail_endian.test | RUN | 0.164563 | 0.518393 | 0.657025 | 0.001769 | 0.002130 | 0.002269 |
| test_detail_chacha20.test | RUN | 0.188274 | 0.651730 | 0.677726 | 0.001886 | 0.002126 | 0.002139 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.168997 | 0.373838 | 0.528288 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.167144 | 0.378887 | 0.618131 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.290353 | 0.737992 | 1.056129 | 0.002102 | 0.002094 | 0.002077 |
| test_bench_random.test | RUN | 0.313065 | 0.959060 | 1.363198 | 0.008951 | 0.008545 | 0.009301 |
| test_entropy_error.test | RUN | 0.158568 | 0.425355 | 0.647531 | 0.001430 | 0.001951 | 0.001952 |
| test_detail_random_provider.test | RUN | 0.304411 | 0.747437 | 1.203379 | 0.002092 | 0.002206 | 0.001929 |
| test_constants.test | RUN | 0.236900 | 0.675109 | 0.896086 | 0.001826 | 0.002139 | 0.001771 |
| test_uuid_cx.test | COMPILE | 0.137841 | 0.312846 | 0.494825 | — | — | — |
| test_uuid_cx2.test | RUN | 0.247416 | 0.789108 | 1.023941 | 0.001900 | 0.001745 | 0.002144 |
| test_uuid_cx3.test | RUN | 0.225385 | 0.610806 | 0.953299 | 0.001965 | 0.002010 | 0.001820 |
| test_uuid_cx3_no_simd.test | RUN | 0.210035 | 0.552957 | 0.773464 | 0.001890 | 0.001724 | 0.001617 |
| test_hash_value_cx.test | RUN | 0.208551 | 0.542100 | 0.869134 | 0.001699 | 0.002058 | 0.002018 |
| test_string_generator_cx.test | RUN | 0.239874 | 0.671445 | 0.894510 | 0.001864 | 0.001888 | 0.001964 |
| test_string_generator_cx2.test | RUN | 0.286941 | 0.821335 | 1.072778 | 0.001819 | 0.002124 | 0.001658 |
| test_constants_cx.test | RUN | 0.208145 | 0.487302 | 0.815096 | 0.001811 | 0.001734 | 0.001804 |
| test_from_chars_cx.test | RUN | 0.249854 | 0.894399 | 1.016319 | 0.002066 | 0.002174 | 0.002049 |
| test_from_chars_cx2.test | RUN | 0.258992 | 1.103435 | 1.108322 | 0.001878 | 0.002289 | 0.002042 |
| test_to_chars_cx.test | RUN | 0.266766 | 0.999391 | 1.195331 | 0.001504 | 0.002164 | 0.001354 |
| test_uuid_from_string_cx.test | RUN | 0.271303 | 0.968501 | 1.152148 | 0.001566 | 0.001426 | 0.001177 |
| quick.test | RUN | 0.282014 | 0.720631 | 0.985717 | 0.001348 | 0.001462 | 0.001457 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.981× | 0.981×, 0.981× | 1.009× |
| clang | 0.987× | 0.973×, 1.002× | 0.989× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001431s | 0.001445s | 0.001426s | byte equality observed |
| test_alignment.test | 10 | 0.001431s | 0.001395s | 0.001434s | byte equality observed |
| test_alignment_2.test | 9 | 0.001397s | 0.001461s | 0.001451s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001403s | 0.001369s | 0.001398s | byte equality observed |
| test_bench_random.test | 3 | 0.008395s | 0.008383s | 0.008358s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001479s | 0.001445s | 0.001426s | byte equality observed |
| test_comparison.test | 10 | 0.001436s | 0.001483s | 0.001432s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001469s | 0.001466s | 0.001471s | byte equality observed |
| test_constants.test | 10 | 0.001465s | 0.001496s | 0.001417s | byte equality observed |
| test_constants_cx.test | 10 | 0.001406s | 0.001432s | 0.001414s | byte equality observed |
| test_data.test | 10 | 0.001452s | 0.001455s | 0.001417s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001426s | 0.001443s | 0.001473s | byte equality observed |
| test_detail_endian.test | 10 | 0.001436s | 0.001432s | 0.001439s | byte equality observed |
| test_detail_md5.test | 10 | 0.001457s | 0.001428s | 0.001444s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001447s | 0.001441s | 0.001478s | byte equality observed |
| test_detail_sha1.test | 3 | 0.012556s | 0.010196s | 0.010551s | byte equality observed |
| test_entropy_error.test | 10 | 0.001401s | 0.001423s | 0.001420s | byte equality observed |
| test_from_chars.test | 10 | 0.001428s | 0.001360s | 0.001405s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001422s | 0.001389s | 0.001409s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001448s | 0.001426s | 0.001426s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001450s | 0.001431s | 0.001399s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001446s | 0.001418s | 0.001469s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001440s | 0.001452s | 0.001471s | byte equality observed |
| test_hash.test | 10 | 0.001455s | 0.001447s | 0.001401s | byte equality observed |
| test_hash_value.test | 4 | 0.005513s | 0.005350s | 0.005443s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001431s | 0.001416s | 0.001423s | byte equality observed |
| test_include1.test | 10 | 0.000650s | 0.000651s | 0.001383s | byte equality observed |
| test_io.test | 10 | 0.001555s | 0.001547s | 0.001528s | byte equality observed |
| test_io_2.test | 10 | 0.001628s | 0.001600s | 0.001625s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001638s | 0.001684s | 0.001657s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001538s | 0.001519s | 0.001536s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001446s | 0.001438s | 0.001459s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001485s | 0.001492s | 0.001481s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001504s | 0.001504s | 0.001477s | byte equality observed |
| test_name_generator_sha1.test | 9 | 0.001524s | 0.001498s | 0.001502s | byte equality observed |
| test_namespaces.test | 10 | 0.001426s | 0.001442s | 0.001437s | byte equality observed |
| test_nil_generator.test | 10 | 0.001433s | 0.001365s | 0.001436s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001434s | 0.001397s | 0.001412s | byte equality observed |
| test_random_generator.test | 7 | 0.002887s | 0.002858s | 0.002897s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001488s | 0.001471s | 0.001414s | byte equality observed |
| test_serialization.test | 10 | 0.001573s | 0.001575s | 0.001588s | byte equality observed |
| test_std_unordered.test | 10 | 0.001560s | 0.001533s | 0.001562s | byte equality observed |
| test_string_generator.test | 10 | 0.001605s | 0.001572s | 0.001595s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001496s | 0.001502s | 0.001470s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001467s | 0.001465s | 0.001440s | byte equality observed |
| test_string_generator_cx2.test | 8 | 0.001454s | 0.001407s | 0.001424s | byte equality observed |
| test_tagging.test | 10 | 0.001472s | 0.001458s | 0.001467s | byte equality observed |
| test_time_generator.test | 10 | 0.001441s | 0.001470s | 0.001492s | byte equality observed |
| test_time_generator_v1.test | 9 | 0.002030s | 0.002082s | 0.002145s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001794s | 0.001821s | 0.001809s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004659s | 0.004405s | 0.004717s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.002052s | 0.002072s | 0.002222s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001778s | 0.001772s | 0.001863s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004662s | 0.004535s | 0.004730s | byte equality observed |
| test_time_generator_v7.test | 8 | 0.001794s | 0.001768s | 0.001850s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001550s | 0.001527s | 0.001523s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002508s | 0.002490s | 0.002511s | byte equality observed |
| test_to_chars.test | 10 | 0.001530s | 0.001499s | 0.001528s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001476s | 0.001491s | 0.001463s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001491s | 0.001483s | 0.001451s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001485s | 0.001474s | 0.001446s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001454s | 0.001444s | 0.001420s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001556s | 0.001546s | 0.001520s | byte equality observed |
| test_uuid.test | 9 | 0.001443s | 0.001429s | 0.001409s | byte equality observed |
| test_uuid_2.test | 10 | 0.001465s | 0.001483s | 0.001426s | byte equality observed |
| test_uuid_3.test | 10 | 0.001428s | 0.001465s | 0.001493s | byte equality observed |
| test_uuid_class.test | 10 | 0.001493s | 0.001449s | 0.001461s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001440s | 0.001454s | 0.001466s | byte equality observed |
| test_uuid_cx2.test | 9 | 0.001480s | 0.001462s | 0.001516s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001424s | 0.001454s | 0.001463s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001437s | 0.001444s | 0.001453s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001485s | 0.001483s | 0.001502s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001876s | 0.001880s | 0.001946s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001578s | 0.001606s | 0.001554s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001456s | 0.001460s | 0.001473s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001457s | 0.001501s | 0.001465s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001464s | 0.001480s | 0.001490s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49605817601).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
