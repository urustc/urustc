# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.540583 | 1.213522 | 1.876244 | 0.000880 | 0.000938 | 0.001994 |
| test_uuid.test | RUN | 0.360168 | 0.972996 | 1.337696 | 0.002140 | 0.002178 | 0.002046 |
| test_uuid_no_simd.test | RUN | 0.328761 | 0.936539 | 1.141940 | 0.002018 | 0.001818 | 0.001732 |
| test_uuid_2.test | RUN | 0.237662 | 0.719553 | 0.875699 | 0.002008 | 0.001894 | 0.001756 |
| test_uuid_3.test | RUN | 0.205534 | 0.523372 | 0.732689 | 0.002152 | 0.002141 | 0.001951 |
| test_alignment.test | RUN | 0.185268 | 0.454455 | 0.611798 | 0.002140 | 0.001924 | 0.002183 |
| test_alignment_2.test | RUN | 0.183519 | 0.445228 | 0.664290 | 0.001927 | 0.001831 | 0.001440 |
| test_attribute_packed.test | RUN | 0.191035 | 0.455432 | 0.664510 | 0.002041 | 0.002130 | 0.001982 |
| test_pragma_pack.test | RUN | 0.186746 | 0.455117 | 0.620532 | 0.002086 | 0.002028 | 0.002098 |
| test_data.test | RUN | 0.223529 | 0.816404 | 0.895642 | 0.002084 | 0.001852 | 0.002122 |
| test_comparison.test | RUN | 0.301513 | 0.946495 | 1.252458 | 0.002077 | 0.002271 | 0.001900 |
| test_comparison_no_simd.test | RUN | 0.298775 | 1.082057 | 1.132562 | 0.002090 | 0.001945 | 0.001998 |
| test_io.test | RUN | 0.416974 | 1.787796 | 1.705661 | 0.002197 | 0.002324 | 0.002240 |
| test_io_no_simd.test | RUN | 0.404466 | 1.740991 | 1.671124 | 0.001922 | 0.002213 | 0.002250 |
| test_io_2.test | RUN | 0.301834 | 1.800723 | 1.257592 | 0.002145 | 0.002213 | 0.002070 |
| test_io_2_no_simd.test | RUN | 0.278467 | 1.693282 | 1.139962 | 0.002168 | 0.002232 | 0.002254 |
| test_to_chars.test | RUN | 0.282149 | 1.138081 | 1.178909 | 0.002120 | 0.002258 | 0.001876 |
| test_to_chars_no_simd.test | RUN | 0.282453 | 1.161993 | 1.095191 | 0.002144 | 0.001815 | 0.002214 |
| test_to_chars_2.test | RUN | 0.341703 | 2.090323 | 1.330236 | 0.002145 | 0.001830 | 0.002105 |
| test_to_chars_2_no_simd.test | RUN | 0.364306 | 2.233635 | 1.247721 | 0.001857 | 0.002118 | 0.002094 |
| test_to_chars_3.test | RUN | 0.235452 | 0.763881 | 0.881565 | 0.001872 | 0.001958 | 0.001986 |
| test_from_chars.test | RUN | 0.254383 | 1.088563 | 0.974527 | 0.001994 | 0.002158 | 0.001930 |
| test_from_chars_no_simd.test | RUN | 0.211967 | 0.866322 | 0.815542 | 0.001767 | 0.001988 | 0.001921 |
| test_from_chars_2.test | RUN | 0.247057 | 1.043333 | 0.931039 | 0.001616 | 0.002053 | 0.001874 |
| test_from_chars_2_no_simd.test | RUN | 0.198744 | 0.793132 | 0.759904 | 0.001906 | 0.001731 | 0.001742 |
| test_uuid_from_string.test | RUN | 0.288174 | 1.138756 | 1.152765 | 0.001966 | 0.002024 | 0.001836 |
| test_uuid_from_string_2.test | RUN | 0.262718 | 1.030693 | 1.001339 | 0.002210 | 0.002461 | 0.002070 |
| test_uuid_from_string_3.test | RUN | 0.262717 | 1.019891 | 0.998435 | 0.002002 | 0.002204 | 0.002268 |
| test_uuid_clock.test | RUN | 0.167563 | 0.425035 | 0.625896 | 0.001864 | 0.002112 | 0.002068 |
| test_nil_generator.test | RUN | 0.198048 | 0.504675 | 0.723730 | 0.002018 | 0.002015 | 0.002100 |
| test_string_generator.test | RUN | 0.242769 | 0.813704 | 0.953577 | 0.002182 | 0.002330 | 0.002087 |
| test_string_generator_2.test | RUN | 0.267169 | 1.161505 | 1.102064 | 0.001963 | 0.001953 | 0.002085 |
| test_random_generator.test | RUN | 0.437225 | 2.192454 | 1.652691 | 0.002892 | 0.003076 | 0.002998 |
| test_random_generator_2.test | RUN | 0.299606 | 0.848424 | 1.079761 | 0.001944 | 0.002150 | 0.002235 |
| test_name_generator.test | RUN | 0.283057 | 2.813158 | 1.198966 | 0.001822 | 0.002128 | 0.001951 |
| test_namespaces.test | RUN | 0.219420 | 0.601565 | 0.820139 | 0.001836 | 0.002235 | 0.002056 |
| test_name_generator_md5.test | RUN | 0.288092 | 1.325085 | 1.091325 | 0.001781 | 0.002218 | 0.002060 |
| test_name_generator_sha1.test | RUN | 0.274632 | 4.138576 | 1.117230 | 0.001992 | 0.002253 | 0.002160 |
| test_time_generator.test | RUN | 0.294088 | 0.845797 | 1.069322 | 0.001974 | 0.002134 | 0.001992 |
| test_time_generator_v1.test | RUN | 0.325597 | 0.943133 | 1.210069 | 0.002398 | 0.002898 | 0.002736 |
| test_time_generator_v1_2.test | RUN | 0.331947 | 0.897642 | 1.170213 | 0.002323 | 0.002545 | 0.002617 |
| test_time_generator_v1_3.test | RUN | 0.359540 | 0.930910 | 1.295269 | 0.005281 | 0.006267 | 0.004986 |
| test_time_generator_v6.test | RUN | 0.325450 | 0.937754 | 1.242721 | 0.002682 | 0.002810 | 0.002754 |
| test_time_generator_v6_2.test | RUN | 0.323017 | 0.883056 | 1.205183 | 0.002272 | 0.002610 | 0.002610 |
| test_time_generator_v6_3.test | RUN | 0.361265 | 0.923487 | 1.318687 | 0.005412 | 0.006128 | 0.006021 |
| test_time_generator_v7.test | RUN | 0.318136 | 0.928381 | 1.177270 | 0.002012 | 0.002554 | 0.002538 |
| test_time_generator_v7_2.test | RUN | 0.296558 | 0.820962 | 1.118158 | 0.002136 | 0.002380 | 0.001658 |
| test_time_generator_v7_3.test | RUN | 0.306745 | 1.076826 | 1.131523 | 0.002651 | 0.002946 | 0.002913 |
| test_serialization.test | RUN | 0.535628 | 1.591222 | 1.935048 | 0.002314 | 0.002170 | 0.002160 |
| test_tagging.test | RUN | 0.297490 | 0.993989 | 1.146435 | 0.001840 | 0.001954 | 0.001639 |
| test_uuid_class.test | RUN | 0.314668 | 0.892910 | 1.192260 | 0.001834 | 0.001916 | 0.001768 |
| test_uuid_in_map.test | RUN | 0.350560 | 1.015270 | 1.243780 | 0.001983 | 0.002090 | 0.001725 |
| test_hash.test | RUN | 0.339710 | 0.926087 | 1.217218 | 0.002030 | 0.002078 | 0.002198 |
| test_hash_value.test | RUN | 0.250336 | 0.625942 | 0.857129 | 0.006066 | 0.006162 | 0.006094 |
| test_std_unordered.test | RUN | 0.323281 | 1.031628 | 1.226825 | 0.001990 | 0.002298 | 0.002256 |
| test_boost_unordered.test | RUN | 0.472063 | 1.334873 | 1.532039 | 0.001853 | 0.001892 | 0.002174 |
| test_detail_md5.test | RUN | 0.221872 | 0.661897 | 0.822340 | 0.001938 | 0.001937 | 0.002164 |
| test_detail_sha1.test | RUN | 0.200157 | 0.819439 | 0.777889 | 0.012086 | 0.011650 | 0.011182 |
| test_detail_endian.test | RUN | 0.159185 | 0.471786 | 0.561190 | 0.001840 | 0.002336 | 0.002032 |
| test_detail_chacha20.test | RUN | 0.176380 | 0.588495 | 0.596298 | 0.001893 | 0.001784 | 0.002040 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.155716 | 0.337911 | 0.432092 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.157511 | 0.337301 | 0.450082 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.262816 | 0.662404 | 0.901176 | 0.002132 | 0.001976 | 0.002139 |
| test_bench_random.test | RUN | 0.291130 | 0.850031 | 1.127118 | 0.006056 | 0.006361 | 0.006379 |
| test_entropy_error.test | RUN | 0.149228 | 0.404336 | 0.511787 | 0.002185 | 0.001927 | 0.001723 |
| test_detail_random_provider.test | RUN | 0.284916 | 0.664320 | 0.985026 | 0.001850 | 0.001951 | 0.001948 |
| test_constants.test | RUN | 0.217185 | 0.612689 | 0.778097 | 0.001773 | 0.002205 | 0.001852 |
| test_uuid_cx.test | COMPILE | 0.125435 | 0.298934 | 0.411909 | — | — | — |
| test_uuid_cx2.test | RUN | 0.231298 | 0.702992 | 0.854938 | 0.001854 | 0.002040 | 0.002058 |
| test_uuid_cx3.test | RUN | 0.209775 | 0.546913 | 0.817898 | 0.002014 | 0.002017 | 0.002158 |
| test_uuid_cx3_no_simd.test | RUN | 0.193686 | 0.522030 | 0.668090 | 0.001581 | 0.002012 | 0.001816 |
| test_hash_value_cx.test | RUN | 0.191756 | 0.502344 | 0.703618 | 0.001714 | 0.002186 | 0.001922 |
| test_string_generator_cx.test | RUN | 0.213438 | 0.614972 | 0.760328 | 0.002081 | 0.001774 | 0.002037 |
| test_string_generator_cx2.test | RUN | 0.281988 | 0.761450 | 0.918298 | 0.001826 | 0.002174 | 0.001949 |
| test_constants_cx.test | RUN | 0.186002 | 0.446938 | 0.681536 | 0.002070 | 0.001706 | 0.001885 |
| test_from_chars_cx.test | RUN | 0.242600 | 0.840295 | 0.840035 | 0.001644 | 0.002184 | 0.001878 |
| test_from_chars_cx2.test | RUN | 0.256649 | 0.988554 | 0.937177 | 0.002122 | 0.002068 | 0.002248 |
| test_to_chars_cx.test | RUN | 0.253789 | 0.940715 | 1.013375 | 0.001724 | 0.002008 | 0.001473 |
| test_uuid_from_string_cx.test | RUN | 0.262465 | 0.954114 | 0.804226 | 0.001607 | 0.001552 | 0.002092 |
| quick.test | RUN | 0.275983 | 0.708150 | 0.947162 | 0.001562 | 0.001484 | 0.001444 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.996× | 0.990×, 1.002× | 1.001× |
| clang | 1.000× | 1.005×, 0.995× | 0.995× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001461s | 0.001470s | 0.001451s | byte equality observed |
| test_alignment.test | 10 | 0.001468s | 0.001451s | 0.001459s | byte equality observed |
| test_alignment_2.test | 10 | 0.001473s | 0.001471s | 0.001468s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001462s | 0.001493s | 0.001490s | byte equality observed |
| test_bench_random.test | 4 | 0.005701s | 0.005710s | 0.005730s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001571s | 0.001532s | 0.001570s | byte equality observed |
| test_comparison.test | 10 | 0.001519s | 0.001490s | 0.001498s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001536s | 0.001506s | 0.001526s | byte equality observed |
| test_constants.test | 10 | 0.001464s | 0.001457s | 0.001468s | byte equality observed |
| test_constants_cx.test | 10 | 0.001442s | 0.001444s | 0.001464s | byte equality observed |
| test_data.test | 10 | 0.001458s | 0.001463s | 0.001468s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001450s | 0.001492s | 0.001473s | byte equality observed |
| test_detail_endian.test | 10 | 0.001461s | 0.001467s | 0.001479s | byte equality observed |
| test_detail_md5.test | 10 | 0.001488s | 0.001471s | 0.001526s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001464s | 0.001475s | 0.001464s | byte equality observed |
| test_detail_sha1.test | 2 | 0.011508s | 0.010821s | 0.009979s | byte equality observed |
| test_entropy_error.test | 10 | 0.001450s | 0.001453s | 0.001472s | byte equality observed |
| test_from_chars.test | 10 | 0.001439s | 0.001442s | 0.001466s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001473s | 0.001451s | 0.001489s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001480s | 0.001488s | 0.001493s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001462s | 0.001487s | 0.001485s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001472s | 0.001471s | 0.001482s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001450s | 0.001489s | 0.001467s | byte equality observed |
| test_hash.test | 10 | 0.001501s | 0.001492s | 0.001479s | byte equality observed |
| test_hash_value.test | 4 | 0.005390s | 0.005386s | 0.005276s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001466s | 0.001458s | 0.001449s | byte equality observed |
| test_include1.test | 10 | 0.000654s | 0.000661s | 0.001435s | byte equality observed |
| test_io.test | 10 | 0.001529s | 0.001588s | 0.001552s | byte equality observed |
| test_io_2.test | 10 | 0.001643s | 0.001641s | 0.001664s | byte equality observed |
| test_io_2_no_simd.test | 9 | 0.001643s | 0.001683s | 0.001682s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001580s | 0.001570s | 0.001554s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001480s | 0.001491s | 0.001497s | native test oracle; output varies |
| test_name_generator.test | 9 | 0.001493s | 0.001530s | 0.001499s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001529s | 0.001513s | 0.001541s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001529s | 0.001566s | 0.001491s | byte equality observed |
| test_namespaces.test | 10 | 0.001457s | 0.001483s | 0.001481s | byte equality observed |
| test_nil_generator.test | 10 | 0.001465s | 0.001456s | 0.001463s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001492s | 0.001481s | 0.001454s | byte equality observed |
| test_random_generator.test | 6 | 0.002369s | 0.002390s | 0.002381s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001487s | 0.001474s | 0.001476s | byte equality observed |
| test_serialization.test | 10 | 0.001597s | 0.001624s | 0.001577s | byte equality observed |
| test_std_unordered.test | 10 | 0.001585s | 0.001576s | 0.001558s | byte equality observed |
| test_string_generator.test | 10 | 0.001614s | 0.001608s | 0.001610s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001502s | 0.001509s | 0.001515s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001473s | 0.001484s | 0.001462s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001493s | 0.001486s | 0.001498s | byte equality observed |
| test_tagging.test | 10 | 0.001474s | 0.001474s | 0.001461s | byte equality observed |
| test_time_generator.test | 10 | 0.001494s | 0.001515s | 0.001503s | byte equality observed |
| test_time_generator_v1.test | 9 | 0.002056s | 0.002173s | 0.002212s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001830s | 0.001829s | 0.001845s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004755s | 0.004500s | 0.004796s | byte equality observed |
| test_time_generator_v6.test | 8 | 0.002032s | 0.002141s | 0.002160s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001819s | 0.001861s | 0.001850s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.004813s | 0.004677s | 0.004762s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001866s | 0.001864s | 0.001861s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001577s | 0.001567s | 0.001551s | byte equality observed |
| test_time_generator_v7_3.test | 9 | 0.002241s | 0.002238s | 0.002237s | byte equality observed |
| test_to_chars.test | 10 | 0.001555s | 0.001576s | 0.001576s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001512s | 0.001507s | 0.001514s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001512s | 0.001507s | 0.001503s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001494s | 0.001496s | 0.001461s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001497s | 0.001493s | 0.001480s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001568s | 0.001570s | 0.001560s | byte equality observed |
| test_uuid.test | 10 | 0.001489s | 0.001481s | 0.001472s | byte equality observed |
| test_uuid_2.test | 10 | 0.001482s | 0.001497s | 0.001453s | byte equality observed |
| test_uuid_3.test | 10 | 0.001472s | 0.001473s | 0.001478s | byte equality observed |
| test_uuid_class.test | 10 | 0.001470s | 0.001504s | 0.001480s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001478s | 0.001444s | 0.001458s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001487s | 0.001480s | 0.001477s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001474s | 0.001488s | 0.001489s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001463s | 0.001461s | 0.001467s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001500s | 0.001509s | 0.001498s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001835s | 0.001875s | 0.001831s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001600s | 0.001622s | 0.001596s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001484s | 0.001484s | 0.001498s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001476s | 0.001474s | 0.001465s | byte equality observed |
| test_uuid_no_simd.test | 8 | 0.001484s | 0.001522s | 0.001472s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
