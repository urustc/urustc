# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.590774 | 1.327015 | 2.293119 | 0.000879 | 0.000848 | 0.001792 |
| test_uuid.test | RUN | 0.387381 | 1.096050 | 1.582135 | 0.001959 | 0.002166 | 0.002036 |
| test_uuid_no_simd.test | RUN | 0.357164 | 1.031142 | 1.391728 | 0.001914 | 0.001768 | 0.001586 |
| test_uuid_2.test | RUN | 0.248484 | 0.781464 | 1.033778 | 0.001680 | 0.001968 | 0.001696 |
| test_uuid_3.test | RUN | 0.229032 | 0.576578 | 0.867234 | 0.001950 | 0.002116 | 0.001792 |
| test_alignment.test | RUN | 0.205064 | 0.491565 | 0.749998 | 0.002050 | 0.002141 | 0.002138 |
| test_alignment_2.test | RUN | 0.203640 | 0.479420 | 0.799932 | 0.001697 | 0.001944 | 0.001553 |
| test_attribute_packed.test | RUN | 0.204204 | 0.494841 | 0.799855 | 0.002182 | 0.001704 | 0.001849 |
| test_pragma_pack.test | RUN | 0.200561 | 0.484248 | 0.759765 | 0.001937 | 0.001927 | 0.001616 |
| test_data.test | RUN | 0.233469 | 0.924716 | 1.062681 | 0.001993 | 0.001953 | 0.002056 |
| test_comparison.test | RUN | 0.353335 | 1.058867 | 1.429068 | 0.002059 | 0.002170 | 0.001868 |
| test_comparison_no_simd.test | RUN | 0.332406 | 1.182428 | 1.302380 | 0.002079 | 0.001741 | 0.002051 |
| test_io.test | RUN | 0.419743 | 1.907113 | 2.104711 | 0.002124 | 0.002204 | 0.002136 |
| test_io_no_simd.test | RUN | 0.419747 | 1.858881 | 1.969041 | 0.002278 | 0.002149 | 0.002218 |
| test_io_2.test | RUN | 0.320005 | 1.940037 | 1.426546 | 0.001861 | 0.002174 | 0.001930 |
| test_io_2_no_simd.test | RUN | 0.298554 | 1.829714 | 1.366501 | 0.002135 | 0.002125 | 0.001912 |
| test_to_chars.test | RUN | 0.292639 | 1.226399 | 1.376689 | 0.002000 | 0.002074 | 0.002283 |
| test_to_chars_no_simd.test | RUN | 0.300807 | 1.253810 | 1.286483 | 0.001835 | 0.002112 | 0.002077 |
| test_to_chars_2.test | RUN | 0.358240 | 2.225206 | 1.583869 | 0.001780 | 0.002026 | 0.001707 |
| test_to_chars_2_no_simd.test | RUN | 0.380608 | 2.355649 | 1.471340 | 0.001850 | 0.001978 | 0.002066 |
| test_to_chars_3.test | RUN | 0.260685 | 0.824952 | 0.987502 | 0.001913 | 0.001650 | 0.002023 |
| test_from_chars.test | RUN | 0.268157 | 1.149459 | 1.165723 | 0.001894 | 0.001936 | 0.001928 |
| test_from_chars_no_simd.test | RUN | 0.222916 | 0.914483 | 0.917930 | 0.001661 | 0.001814 | 0.001630 |
| test_from_chars_2.test | RUN | 0.267009 | 1.121249 | 1.141650 | 0.001841 | 0.002011 | 0.002023 |
| test_from_chars_2_no_simd.test | RUN | 0.213907 | 0.847867 | 0.936785 | 0.001888 | 0.002024 | 0.001764 |
| test_uuid_from_string.test | RUN | 0.319886 | 1.209839 | 1.337004 | 0.001722 | 0.001786 | 0.001956 |
| test_uuid_from_string_2.test | RUN | 0.277570 | 1.111284 | 1.162596 | 0.002560 | 0.002292 | 0.001994 |
| test_uuid_from_string_3.test | RUN | 0.285095 | 1.088904 | 1.163563 | 0.001952 | 0.001942 | 0.002210 |
| test_uuid_clock.test | RUN | 0.181652 | 0.485220 | 0.739033 | 0.001745 | 0.001921 | 0.001764 |
| test_nil_generator.test | RUN | 0.220624 | 0.546819 | 0.858737 | 0.001846 | 0.001828 | 0.001978 |
| test_string_generator.test | RUN | 0.256083 | 0.901444 | 1.126638 | 0.002270 | 0.002232 | 0.002313 |
| test_string_generator_2.test | RUN | 0.298312 | 1.235146 | 1.280068 | 0.001818 | 0.002135 | 0.002109 |
| test_random_generator.test | RUN | 0.474303 | 2.402307 | 1.947197 | 0.003255 | 0.003362 | 0.003462 |
| test_random_generator_2.test | RUN | 0.328138 | 0.923949 | 1.341420 | 0.001885 | 0.002206 | 0.001978 |
| test_name_generator.test | RUN | 0.282337 | 3.131397 | 1.388217 | 0.001774 | 0.001988 | 0.002165 |
| test_namespaces.test | RUN | 0.229402 | 0.675836 | 0.902741 | 0.001764 | 0.001945 | 0.001990 |
| test_name_generator_md5.test | RUN | 0.298697 | 1.450630 | 1.294363 | 0.002068 | 0.002168 | 0.002034 |
| test_name_generator_sha1.test | RUN | 0.294874 | 4.566578 | 1.300897 | 0.001909 | 0.001956 | 0.002105 |
| test_time_generator.test | RUN | 0.323575 | 0.926213 | 1.307191 | 0.001800 | 0.002146 | 0.002124 |
| test_time_generator_v1.test | RUN | 0.355805 | 1.029636 | 1.445867 | 0.002356 | 0.002602 | 0.002806 |
| test_time_generator_v1_2.test | RUN | 0.356492 | 0.973675 | 1.398641 | 0.002176 | 0.002528 | 0.002528 |
| test_time_generator_v1_3.test | RUN | 0.385545 | 1.021842 | 1.531921 | 0.005362 | 0.005235 | 0.006378 |
| test_time_generator_v6.test | RUN | 0.363247 | 1.027588 | 1.522831 | 0.002388 | 0.002786 | 0.002794 |
| test_time_generator_v6_2.test | RUN | 0.357224 | 0.974474 | 1.385727 | 0.002072 | 0.002429 | 0.002540 |
| test_time_generator_v6_3.test | RUN | 0.398665 | 1.044412 | 1.500979 | 0.004851 | 0.005701 | 0.005488 |
| test_time_generator_v7.test | RUN | 0.346272 | 1.011498 | 1.436775 | 0.002349 | 0.002292 | 0.002368 |
| test_time_generator_v7_2.test | RUN | 0.339256 | 0.882668 | 1.328633 | 0.001825 | 0.002258 | 0.002006 |
| test_time_generator_v7_3.test | RUN | 0.329838 | 1.143326 | 1.306256 | 0.002940 | 0.002998 | 0.002740 |
| test_serialization.test | RUN | 0.586259 | 1.708547 | 2.264964 | 0.002190 | 0.001959 | 0.002171 |
| test_tagging.test | RUN | 0.326712 | 1.105994 | 1.327130 | 0.001826 | 0.001870 | 0.002049 |
| test_uuid_class.test | RUN | 0.333391 | 0.970807 | 1.451575 | 0.001827 | 0.001644 | 0.001802 |
| test_uuid_in_map.test | RUN | 0.375436 | 1.125443 | 1.550191 | 0.001750 | 0.002184 | 0.002088 |
| test_hash.test | RUN | 0.380820 | 1.019355 | 1.345351 | 0.002073 | 0.001843 | 0.002010 |
| test_hash_value.test | RUN | 0.271520 | 0.684195 | 1.063265 | 0.006300 | 0.006021 | 0.006048 |
| test_std_unordered.test | RUN | 0.350269 | 1.115734 | 1.443309 | 0.002101 | 0.002067 | 0.002090 |
| test_boost_unordered.test | RUN | 0.493692 | 1.461951 | 1.823865 | 0.001950 | 0.001928 | 0.002037 |
| test_detail_md5.test | RUN | 0.235484 | 0.726690 | 1.052748 | 0.001758 | 0.001884 | 0.002070 |
| test_detail_sha1.test | RUN | 0.216093 | 0.910288 | 0.889731 | 0.013421 | 0.011165 | 0.012048 |
| test_detail_endian.test | RUN | 0.167968 | 0.540138 | 0.655764 | 0.001794 | 0.002091 | 0.002130 |
| test_detail_chacha20.test | RUN | 0.182471 | 0.631656 | 0.694278 | 0.002142 | 0.001915 | 0.002036 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.165730 | 0.357961 | 0.556591 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.163399 | 0.366207 | 0.575910 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.288774 | 0.724084 | 1.064945 | 0.001941 | 0.002058 | 0.001646 |
| test_bench_random.test | RUN | 0.328778 | 0.944917 | 1.383660 | 0.008638 | 0.008835 | 0.008359 |
| test_entropy_error.test | RUN | 0.160205 | 0.444750 | 0.631777 | 0.002015 | 0.002251 | 0.002094 |
| test_detail_random_provider.test | RUN | 0.304185 | 0.729244 | 1.204444 | 0.001937 | 0.001862 | 0.001882 |
| test_constants.test | RUN | 0.236402 | 0.665588 | 0.934051 | 0.001810 | 0.002086 | 0.002120 |
| test_uuid_cx.test | COMPILE | 0.142030 | 0.338469 | 0.472885 | — | — | — |
| test_uuid_cx2.test | RUN | 0.240567 | 0.763283 | 1.056747 | 0.001573 | 0.002070 | 0.002136 |
| test_uuid_cx3.test | RUN | 0.227729 | 0.582800 | 0.927027 | 0.001944 | 0.002018 | 0.002085 |
| test_uuid_cx3_no_simd.test | RUN | 0.213011 | 0.565801 | 0.809644 | 0.001842 | 0.001777 | 0.001904 |
| test_hash_value_cx.test | RUN | 0.220375 | 0.556926 | 0.826293 | 0.001854 | 0.001917 | 0.002058 |
| test_string_generator_cx.test | RUN | 0.225790 | 0.676648 | 0.929819 | 0.001894 | 0.001909 | 0.001924 |
| test_string_generator_cx2.test | RUN | 0.243736 | 0.831148 | 1.068783 | 0.001901 | 0.001943 | 0.001744 |
| test_constants_cx.test | RUN | 0.214204 | 0.469665 | 0.822679 | 0.001760 | 0.001766 | 0.001794 |
| test_from_chars_cx.test | RUN | 0.262348 | 0.918425 | 1.045813 | 0.002143 | 0.002162 | 0.002046 |
| test_from_chars_cx2.test | RUN | 0.259808 | 1.105699 | 1.121752 | 0.001648 | 0.001747 | 0.002144 |
| test_to_chars_cx.test | RUN | 0.277307 | 1.007845 | 1.229053 | 0.001460 | 0.002025 | 0.001454 |
| test_uuid_from_string_cx.test | RUN | 0.282036 | 0.983193 | 1.047422 | 0.001391 | 0.001499 | 0.002116 |
| quick.test | RUN | 0.257453 | 0.775016 | 1.110852 | 0.001343 | 0.001399 | 0.001407 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.985×, 0.985× | 1.000× |
| clang | 0.985× | 0.990×, 0.980× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001428s | 0.001446s | 0.001412s | byte equality observed |
| test_alignment.test | 10 | 0.001432s | 0.001434s | 0.001445s | byte equality observed |
| test_alignment_2.test | 10 | 0.001433s | 0.001399s | 0.001419s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001387s | 0.001365s | 0.001415s | byte equality observed |
| test_bench_random.test | 3 | 0.008147s | 0.008105s | 0.008150s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001478s | 0.001490s | 0.001429s | byte equality observed |
| test_comparison.test | 10 | 0.001459s | 0.001411s | 0.001451s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001474s | 0.001454s | 0.001472s | byte equality observed |
| test_constants.test | 10 | 0.001448s | 0.001463s | 0.001451s | byte equality observed |
| test_constants_cx.test | 10 | 0.001416s | 0.001428s | 0.001412s | byte equality observed |
| test_data.test | 10 | 0.001460s | 0.001421s | 0.001422s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001451s | 0.001449s | 0.001421s | byte equality observed |
| test_detail_endian.test | 10 | 0.001454s | 0.001445s | 0.001475s | byte equality observed |
| test_detail_md5.test | 9 | 0.001497s | 0.001466s | 0.001429s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001445s | 0.001455s | 0.001443s | byte equality observed |
| test_detail_sha1.test | 3 | 0.012427s | 0.010229s | 0.010408s | byte equality observed |
| test_entropy_error.test | 10 | 0.001428s | 0.001428s | 0.001436s | byte equality observed |
| test_from_chars.test | 10 | 0.001390s | 0.001358s | 0.001414s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001421s | 0.001392s | 0.001412s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001420s | 0.001447s | 0.001409s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001428s | 0.001459s | 0.001467s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001414s | 0.001480s | 0.001448s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001447s | 0.001451s | 0.001464s | byte equality observed |
| test_hash.test | 10 | 0.001479s | 0.001481s | 0.001460s | byte equality observed |
| test_hash_value.test | 4 | 0.005525s | 0.005312s | 0.005249s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001437s | 0.001432s | 0.001397s | byte equality observed |
| test_include1.test | 10 | 0.000636s | 0.000657s | 0.001406s | byte equality observed |
| test_io.test | 10 | 0.001540s | 0.001547s | 0.001523s | byte equality observed |
| test_io_2.test | 10 | 0.001649s | 0.001641s | 0.001626s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001628s | 0.001677s | 0.001607s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001506s | 0.001534s | 0.001518s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001446s | 0.001462s | 0.001438s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001495s | 0.001534s | 0.001495s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001499s | 0.001501s | 0.001464s | byte equality observed |
| test_name_generator_sha1.test | 9 | 0.001507s | 0.001528s | 0.001490s | byte equality observed |
| test_namespaces.test | 10 | 0.001474s | 0.001462s | 0.001447s | byte equality observed |
| test_nil_generator.test | 10 | 0.001432s | 0.001422s | 0.001416s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001445s | 0.001450s | 0.001436s | byte equality observed |
| test_random_generator.test | 7 | 0.002858s | 0.002822s | 0.002796s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001480s | 0.001493s | 0.001420s | byte equality observed |
| test_serialization.test | 10 | 0.001545s | 0.001549s | 0.001541s | byte equality observed |
| test_std_unordered.test | 10 | 0.001555s | 0.001544s | 0.001542s | byte equality observed |
| test_string_generator.test | 10 | 0.001583s | 0.001587s | 0.001599s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001489s | 0.001467s | 0.001445s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001475s | 0.001466s | 0.001457s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001463s | 0.001444s | 0.001462s | byte equality observed |
| test_tagging.test | 10 | 0.001484s | 0.001460s | 0.001463s | byte equality observed |
| test_time_generator.test | 10 | 0.001469s | 0.001449s | 0.001480s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.002029s | 0.002073s | 0.002185s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001780s | 0.001818s | 0.001834s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004783s | 0.004477s | 0.004489s | byte equality observed |
| test_time_generator_v6.test | 9 | 0.002050s | 0.002081s | 0.002112s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001800s | 0.001810s | 0.001823s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.004526s | 0.004717s | 0.004547s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001782s | 0.001747s | 0.001868s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001553s | 0.001523s | 0.001512s | byte equality observed |
| test_time_generator_v7_3.test | 9 | 0.002483s | 0.002499s | 0.002473s | byte equality observed |
| test_to_chars.test | 10 | 0.001514s | 0.001542s | 0.001547s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001474s | 0.001453s | 0.001440s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001478s | 0.001503s | 0.001492s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001472s | 0.001464s | 0.001463s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001461s | 0.001441s | 0.001478s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001538s | 0.001530s | 0.001555s | byte equality observed |
| test_uuid.test | 10 | 0.001429s | 0.001470s | 0.001439s | byte equality observed |
| test_uuid_2.test | 10 | 0.001468s | 0.001446s | 0.001436s | byte equality observed |
| test_uuid_3.test | 10 | 0.001459s | 0.001422s | 0.001470s | byte equality observed |
| test_uuid_class.test | 10 | 0.001459s | 0.001458s | 0.001450s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001425s | 0.001433s | 0.001438s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001467s | 0.001456s | 0.001466s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001445s | 0.001417s | 0.001429s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001442s | 0.001454s | 0.001438s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001484s | 0.001487s | 0.001419s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001868s | 0.001879s | 0.001918s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001560s | 0.001568s | 0.001556s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001447s | 0.001440s | 0.001482s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001467s | 0.001490s | 0.001436s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001468s | 0.001449s | 0.001454s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50585718305).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
