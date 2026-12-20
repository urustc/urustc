# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.645180 | 1.337599 | 2.327668 | 0.001019 | 0.000836 | 0.002144 |
| test_uuid.test | RUN | 0.370413 | 1.112836 | 1.611682 | 0.002143 | 0.002108 | 0.002141 |
| test_uuid_no_simd.test | RUN | 0.367340 | 1.041834 | 1.455413 | 0.002065 | 0.001782 | 0.002144 |
| test_uuid_2.test | RUN | 0.267982 | 0.793423 | 1.006064 | 0.002200 | 0.001949 | 0.002056 |
| test_uuid_3.test | RUN | 0.213666 | 0.581985 | 0.887243 | 0.002128 | 0.002266 | 0.001791 |
| test_alignment.test | RUN | 0.218389 | 0.492949 | 0.734003 | 0.002087 | 0.001941 | 0.002144 |
| test_alignment_2.test | RUN | 0.210239 | 0.510766 | 0.773003 | 0.002332 | 0.002004 | 0.001990 |
| test_attribute_packed.test | RUN | 0.210782 | 0.503044 | 0.751206 | 0.002253 | 0.002125 | 0.001809 |
| test_pragma_pack.test | RUN | 0.206831 | 0.505919 | 0.779723 | 0.001913 | 0.002172 | 0.002214 |
| test_data.test | RUN | 0.239984 | 0.896361 | 1.068138 | 0.002054 | 0.002064 | 0.001982 |
| test_comparison.test | RUN | 0.365706 | 1.057431 | 1.521896 | 0.002228 | 0.002116 | 0.002074 |
| test_comparison_no_simd.test | RUN | 0.334272 | 1.214587 | 1.261291 | 0.002195 | 0.002237 | 0.001922 |
| test_io.test | RUN | 0.454865 | 1.944976 | 2.163095 | 0.002288 | 0.002327 | 0.002344 |
| test_io_no_simd.test | RUN | 0.427998 | 1.901714 | 1.944791 | 0.002136 | 0.002168 | 0.002280 |
| test_io_2.test | RUN | 0.338489 | 1.991728 | 1.464196 | 0.001950 | 0.002108 | 0.002166 |
| test_io_2_no_simd.test | RUN | 0.309773 | 1.874442 | 1.361200 | 0.002090 | 0.002189 | 0.002202 |
| test_to_chars.test | RUN | 0.306859 | 1.258144 | 1.399422 | 0.002227 | 0.002256 | 0.002282 |
| test_to_chars_no_simd.test | RUN | 0.304033 | 1.287102 | 1.326341 | 0.002121 | 0.002261 | 0.002168 |
| test_to_chars_2.test | RUN | 0.377426 | 2.278128 | 1.642887 | 0.002306 | 0.001931 | 0.001735 |
| test_to_chars_2_no_simd.test | RUN | 0.390731 | 2.436264 | 1.468993 | 0.002020 | 0.002130 | 0.002072 |
| test_to_chars_3.test | RUN | 0.261209 | 0.849014 | 1.031892 | 0.001896 | 0.002046 | 0.002030 |
| test_from_chars.test | RUN | 0.282359 | 1.192868 | 1.167954 | 0.001984 | 0.001826 | 0.002202 |
| test_from_chars_no_simd.test | RUN | 0.238905 | 0.949671 | 0.976662 | 0.001871 | 0.002072 | 0.001812 |
| test_from_chars_2.test | RUN | 0.270499 | 1.115750 | 1.094445 | 0.001924 | 0.002056 | 0.002196 |
| test_from_chars_2_no_simd.test | RUN | 0.231205 | 0.863715 | 0.920619 | 0.001918 | 0.002222 | 0.002156 |
| test_uuid_from_string.test | RUN | 0.323643 | 1.227482 | 1.358107 | 0.001956 | 0.002168 | 0.001938 |
| test_uuid_from_string_2.test | RUN | 0.290495 | 1.108820 | 1.139703 | 0.002215 | 0.002729 | 0.002438 |
| test_uuid_from_string_3.test | RUN | 0.289338 | 1.104544 | 1.226186 | 0.001986 | 0.002116 | 0.002364 |
| test_uuid_clock.test | RUN | 0.194291 | 0.467299 | 0.746837 | 0.001823 | 0.002228 | 0.001825 |
| test_nil_generator.test | RUN | 0.231572 | 0.579139 | 0.872247 | 0.001884 | 0.002224 | 0.002252 |
| test_string_generator.test | RUN | 0.264916 | 0.902191 | 1.160833 | 0.002172 | 0.002392 | 0.002158 |
| test_string_generator_2.test | RUN | 0.305697 | 1.270164 | 1.296456 | 0.002144 | 0.002118 | 0.002048 |
| test_random_generator.test | RUN | 0.491424 | 2.432331 | 1.977442 | 0.003240 | 0.003493 | 0.003641 |
| test_random_generator_2.test | RUN | 0.339652 | 0.958418 | 1.344078 | 0.002076 | 0.002314 | 0.002140 |
| test_name_generator.test | RUN | 0.292375 | 3.292146 | 1.440177 | 0.001962 | 0.001940 | 0.001806 |
| test_namespaces.test | RUN | 0.233787 | 0.677996 | 0.936425 | 0.002012 | 0.002088 | 0.002172 |
| test_name_generator_md5.test | RUN | 0.309558 | 1.476614 | 1.315405 | 0.002496 | 0.002207 | 0.001949 |
| test_name_generator_sha1.test | RUN | 0.308700 | 4.742196 | 1.330304 | 0.001986 | 0.002123 | 0.002101 |
| test_time_generator.test | RUN | 0.331397 | 0.960753 | 1.339440 | 0.001998 | 0.002168 | 0.002196 |
| test_time_generator_v1.test | RUN | 0.380107 | 1.005507 | 1.461782 | 0.002350 | 0.002446 | 0.002941 |
| test_time_generator_v1_2.test | RUN | 0.368464 | 0.976857 | 1.417293 | 0.002330 | 0.002345 | 0.002459 |
| test_time_generator_v1_3.test | RUN | 0.409019 | 1.026906 | 1.552479 | 0.005577 | 0.005366 | 0.005854 |
| test_time_generator_v6.test | RUN | 0.366825 | 1.039685 | 1.476970 | 0.002643 | 0.002502 | 0.002689 |
| test_time_generator_v6_2.test | RUN | 0.361671 | 0.982891 | 1.433089 | 0.002241 | 0.002624 | 0.002529 |
| test_time_generator_v6_3.test | RUN | 0.399187 | 1.016287 | 1.550735 | 0.005434 | 0.006161 | 0.006083 |
| test_time_generator_v7.test | RUN | 0.359600 | 1.041896 | 1.466355 | 0.002440 | 0.002160 | 0.002205 |
| test_time_generator_v7_2.test | RUN | 0.332551 | 0.943788 | 1.337241 | 0.002010 | 0.002352 | 0.002172 |
| test_time_generator_v7_3.test | RUN | 0.340314 | 1.188205 | 1.332193 | 0.003194 | 0.002925 | 0.003223 |
| test_serialization.test | RUN | 0.614253 | 1.746552 | 2.319908 | 0.002367 | 0.002034 | 0.002338 |
| test_tagging.test | RUN | 0.343081 | 1.109015 | 1.394550 | 0.002046 | 0.001936 | 0.002011 |
| test_uuid_class.test | RUN | 0.352168 | 0.990931 | 1.469587 | 0.001790 | 0.002010 | 0.002176 |
| test_uuid_in_map.test | RUN | 0.385861 | 1.143835 | 1.561211 | 0.001950 | 0.002233 | 0.002221 |
| test_hash.test | RUN | 0.400104 | 1.038344 | 1.469596 | 0.002108 | 0.001844 | 0.002209 |
| test_hash_value.test | RUN | 0.282191 | 0.693520 | 1.093725 | 0.006101 | 0.006198 | 0.006039 |
| test_std_unordered.test | RUN | 0.368294 | 1.143037 | 1.479337 | 0.002146 | 0.002098 | 0.002166 |
| test_boost_unordered.test | RUN | 0.506307 | 1.485055 | 1.826006 | 0.002165 | 0.001776 | 0.002193 |
| test_detail_md5.test | RUN | 0.246955 | 0.735130 | 1.074494 | 0.001898 | 0.001954 | 0.002172 |
| test_detail_sha1.test | RUN | 0.219109 | 0.914972 | 0.943218 | 0.013781 | 0.011476 | 0.012286 |
| test_detail_endian.test | RUN | 0.171542 | 0.546245 | 0.667050 | 0.002026 | 0.001866 | 0.002119 |
| test_detail_chacha20.test | RUN | 0.198395 | 0.647431 | 0.691507 | 0.001884 | 0.002125 | 0.002063 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.175518 | 0.382917 | 0.587593 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.179458 | 0.370104 | 0.566909 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.298236 | 0.737340 | 1.073939 | 0.002082 | 0.002315 | 0.002170 |
| test_bench_random.test | RUN | 0.330812 | 0.960192 | 1.360192 | 0.008836 | 0.009016 | 0.008417 |
| test_entropy_error.test | RUN | 0.173071 | 0.432472 | 0.637159 | 0.001812 | 0.002196 | 0.001808 |
| test_detail_random_provider.test | RUN | 0.329143 | 0.748827 | 1.259849 | 0.002066 | 0.001966 | 0.001698 |
| test_constants.test | RUN | 0.241162 | 0.674539 | 0.987009 | 0.001920 | 0.002252 | 0.002030 |
| test_uuid_cx.test | COMPILE | 0.145082 | 0.331213 | 0.516458 | — | — | — |
| test_uuid_cx2.test | RUN | 0.249462 | 0.788152 | 1.041927 | 0.002236 | 0.001977 | 0.002092 |
| test_uuid_cx3.test | RUN | 0.225033 | 0.604116 | 0.971315 | 0.002096 | 0.001822 | 0.001838 |
| test_uuid_cx3_no_simd.test | RUN | 0.220806 | 0.582205 | 0.805346 | 0.001862 | 0.001794 | 0.002210 |
| test_hash_value_cx.test | RUN | 0.224417 | 0.556200 | 0.883147 | 0.001743 | 0.002004 | 0.001778 |
| test_string_generator_cx.test | RUN | 0.235555 | 0.689436 | 0.942766 | 0.002194 | 0.001896 | 0.002156 |
| test_string_generator_cx2.test | RUN | 0.255042 | 0.830887 | 1.102113 | 0.001896 | 0.002256 | 0.002162 |
| test_constants_cx.test | RUN | 0.217457 | 0.480902 | 0.803401 | 0.001879 | 0.002070 | 0.002141 |
| test_from_chars_cx.test | RUN | 0.263723 | 0.908402 | 1.046986 | 0.001613 | 0.002093 | 0.002146 |
| test_from_chars_cx2.test | RUN | 0.262209 | 1.123923 | 1.124283 | 0.002231 | 0.002197 | 0.002224 |
| test_to_chars_cx.test | RUN | 0.283217 | 1.040582 | 1.218992 | 0.001983 | 0.002122 | 0.001855 |
| test_uuid_from_string_cx.test | RUN | 0.275936 | 1.027786 | 0.981706 | 0.001497 | 0.001574 | 0.001508 |
| quick.test | RUN | 0.317327 | 0.814749 | 1.158315 | 0.001542 | 0.001632 | 0.001433 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.986× | 0.991×, 0.981× | 0.986× |
| clang | 0.993× | 0.990×, 0.997× | 0.999× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001462s | 0.001493s | 0.001446s | byte equality observed |
| test_alignment.test | 10 | 0.001478s | 0.001461s | 0.001464s | byte equality observed |
| test_alignment_2.test | 10 | 0.001474s | 0.001434s | 0.001467s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001416s | 0.001444s | 0.001419s | byte equality observed |
| test_bench_random.test | 3 | 0.008307s | 0.008322s | 0.008253s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001476s | 0.001471s | 0.001494s | byte equality observed |
| test_comparison.test | 10 | 0.001486s | 0.001489s | 0.001474s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001503s | 0.001497s | 0.001484s | byte equality observed |
| test_constants.test | 10 | 0.001502s | 0.001519s | 0.001467s | byte equality observed |
| test_constants_cx.test | 10 | 0.001452s | 0.001497s | 0.001450s | byte equality observed |
| test_data.test | 10 | 0.001472s | 0.001501s | 0.001478s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001495s | 0.001468s | 0.001464s | byte equality observed |
| test_detail_endian.test | 10 | 0.001484s | 0.001467s | 0.001472s | byte equality observed |
| test_detail_md5.test | 9 | 0.001501s | 0.001507s | 0.001502s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001443s | 0.001467s | 0.001475s | byte equality observed |
| test_detail_sha1.test | 3 | 0.012351s | 0.010490s | 0.011032s | byte equality observed |
| test_entropy_error.test | 10 | 0.001447s | 0.001455s | 0.001422s | byte equality observed |
| test_from_chars.test | 10 | 0.001432s | 0.001403s | 0.001484s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001457s | 0.001448s | 0.001450s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001474s | 0.001463s | 0.001486s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001476s | 0.001467s | 0.001457s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001464s | 0.001443s | 0.001444s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001481s | 0.001497s | 0.001489s | byte equality observed |
| test_hash.test | 10 | 0.001501s | 0.001502s | 0.001458s | byte equality observed |
| test_hash_value.test | 5 | 0.005488s | 0.005294s | 0.005239s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001436s | 0.001469s | 0.001447s | byte equality observed |
| test_include1.test | 10 | 0.000664s | 0.000662s | 0.001439s | byte equality observed |
| test_io.test | 10 | 0.001571s | 0.001555s | 0.001525s | byte equality observed |
| test_io_2.test | 10 | 0.001624s | 0.001663s | 0.001618s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001653s | 0.001680s | 0.001652s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001577s | 0.001615s | 0.001592s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001471s | 0.001454s | 0.001475s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001512s | 0.001520s | 0.001499s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001521s | 0.001530s | 0.001500s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001551s | 0.001547s | 0.001534s | byte equality observed |
| test_namespaces.test | 10 | 0.001463s | 0.001500s | 0.001501s | byte equality observed |
| test_nil_generator.test | 10 | 0.001446s | 0.001446s | 0.001455s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001451s | 0.001437s | 0.001448s | byte equality observed |
| test_random_generator.test | 8 | 0.002885s | 0.002906s | 0.002849s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001507s | 0.001509s | 0.001475s | byte equality observed |
| test_serialization.test | 9 | 0.001625s | 0.001642s | 0.001595s | byte equality observed |
| test_std_unordered.test | 10 | 0.001596s | 0.001543s | 0.001572s | byte equality observed |
| test_string_generator.test | 10 | 0.001657s | 0.001637s | 0.001654s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001508s | 0.001525s | 0.001484s | byte equality observed |
| test_string_generator_cx.test | 6 | 0.001507s | 0.001462s | 0.001463s | byte equality observed |
| test_string_generator_cx2.test | 9 | 0.001507s | 0.001480s | 0.001490s | byte equality observed |
| test_tagging.test | 10 | 0.001506s | 0.001485s | 0.001463s | byte equality observed |
| test_time_generator.test | 10 | 0.001501s | 0.001526s | 0.001518s | byte equality observed |
| test_time_generator_v1.test | 8 | 0.002045s | 0.002182s | 0.002225s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001810s | 0.001821s | 0.001873s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004775s | 0.004677s | 0.004937s | byte equality observed |
| test_time_generator_v6.test | 9 | 0.002036s | 0.002095s | 0.002171s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001812s | 0.001840s | 0.001856s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.004868s | 0.004719s | 0.004833s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001816s | 0.001834s | 0.001849s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001555s | 0.001538s | 0.001535s | byte equality observed |
| test_time_generator_v7_3.test | 7 | 0.002543s | 0.002538s | 0.002515s | byte equality observed |
| test_to_chars.test | 10 | 0.001577s | 0.001541s | 0.001548s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001518s | 0.001515s | 0.001486s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001511s | 0.001513s | 0.001491s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001488s | 0.001479s | 0.001485s | byte equality observed |
| test_to_chars_cx.test | 8 | 0.001498s | 0.001502s | 0.001506s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001590s | 0.001600s | 0.001602s | byte equality observed |
| test_uuid.test | 10 | 0.001514s | 0.001508s | 0.001484s | byte equality observed |
| test_uuid_2.test | 10 | 0.001481s | 0.001467s | 0.001483s | byte equality observed |
| test_uuid_3.test | 10 | 0.001484s | 0.001447s | 0.001473s | byte equality observed |
| test_uuid_class.test | 10 | 0.001509s | 0.001513s | 0.001496s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001488s | 0.001479s | 0.001487s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001512s | 0.001484s | 0.001473s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001483s | 0.001465s | 0.001469s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001470s | 0.001500s | 0.001484s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001520s | 0.001477s | 0.001478s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001880s | 0.001841s | 0.001910s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001599s | 0.001609s | 0.001592s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001513s | 0.001489s | 0.001491s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001515s | 0.001533s | 0.001510s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001462s | 0.001483s | 0.001454s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50562709296).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
