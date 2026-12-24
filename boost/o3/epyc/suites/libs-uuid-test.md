# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.595564 | 1.321888 | 2.287515 | 0.000882 | 0.000842 | 0.001910 |
| test_uuid.test | RUN | 0.395986 | 1.036749 | 1.519738 | 0.002029 | 0.001964 | 0.002045 |
| test_uuid_no_simd.test | RUN | 0.369308 | 1.004853 | 1.377472 | 0.001938 | 0.001906 | 0.001825 |
| test_uuid_2.test | RUN | 0.246829 | 0.766172 | 1.039764 | 0.001910 | 0.001823 | 0.001823 |
| test_uuid_3.test | RUN | 0.222215 | 0.522142 | 0.843274 | 0.001987 | 0.002036 | 0.001796 |
| test_alignment.test | RUN | 0.195198 | 0.497081 | 0.751872 | 0.001856 | 0.001639 | 0.001872 |
| test_alignment_2.test | RUN | 0.207942 | 0.457893 | 0.764440 | 0.001665 | 0.001901 | 0.001811 |
| test_attribute_packed.test | RUN | 0.211279 | 0.483420 | 0.746610 | 0.002285 | 0.002026 | 0.001593 |
| test_pragma_pack.test | RUN | 0.201442 | 0.475144 | 0.786479 | 0.002028 | 0.002014 | 0.001840 |
| test_data.test | RUN | 0.239586 | 0.866367 | 1.052297 | 0.002016 | 0.001698 | 0.001937 |
| test_comparison.test | RUN | 0.332508 | 1.000889 | 1.442959 | 0.001984 | 0.002158 | 0.001532 |
| test_comparison_no_simd.test | RUN | 0.321981 | 1.158129 | 1.329170 | 0.002054 | 0.002072 | 0.001905 |
| test_io.test | RUN | 0.456527 | 1.866373 | 2.006683 | 0.002111 | 0.002042 | 0.002098 |
| test_io_no_simd.test | RUN | 0.431498 | 1.807473 | 1.947356 | 0.001801 | 0.002109 | 0.001954 |
| test_io_2.test | RUN | 0.341302 | 1.914953 | 1.392515 | 0.001880 | 0.002086 | 0.002014 |
| test_io_2_no_simd.test | RUN | 0.299689 | 1.808585 | 1.352860 | 0.001948 | 0.001878 | 0.002252 |
| test_to_chars.test | RUN | 0.297688 | 1.212996 | 1.314407 | 0.002048 | 0.002165 | 0.002047 |
| test_to_chars_no_simd.test | RUN | 0.299702 | 1.237052 | 1.292120 | 0.001819 | 0.001993 | 0.001994 |
| test_to_chars_2.test | RUN | 0.366779 | 2.187906 | 1.557058 | 0.001835 | 0.001964 | 0.002000 |
| test_to_chars_2_no_simd.test | RUN | 0.391093 | 2.349872 | 1.418221 | 0.001854 | 0.001754 | 0.001920 |
| test_to_chars_3.test | RUN | 0.251255 | 0.781196 | 1.045256 | 0.001660 | 0.001886 | 0.001883 |
| test_from_chars.test | RUN | 0.281101 | 1.150609 | 1.159639 | 0.001814 | 0.001799 | 0.001655 |
| test_from_chars_no_simd.test | RUN | 0.230269 | 0.908531 | 0.940148 | 0.001722 | 0.001807 | 0.002063 |
| test_from_chars_2.test | RUN | 0.266112 | 1.096966 | 1.122744 | 0.001750 | 0.001968 | 0.001602 |
| test_from_chars_2_no_simd.test | RUN | 0.219709 | 0.825997 | 0.926685 | 0.001691 | 0.001874 | 0.001786 |
| test_uuid_from_string.test | RUN | 0.313545 | 1.186535 | 1.344676 | 0.001776 | 0.001662 | 0.001668 |
| test_uuid_from_string_2.test | RUN | 0.284005 | 1.083433 | 1.165177 | 0.002016 | 0.002312 | 0.002122 |
| test_uuid_from_string_3.test | RUN | 0.286482 | 1.069462 | 1.164325 | 0.001768 | 0.002165 | 0.002096 |
| test_uuid_clock.test | RUN | 0.187633 | 0.474148 | 0.727839 | 0.001806 | 0.001934 | 0.001750 |
| test_nil_generator.test | RUN | 0.221875 | 0.535651 | 0.823511 | 0.001654 | 0.002036 | 0.001972 |
| test_string_generator.test | RUN | 0.268207 | 0.848856 | 1.158108 | 0.002182 | 0.002180 | 0.001785 |
| test_string_generator_2.test | RUN | 0.295212 | 1.221683 | 1.244747 | 0.001912 | 0.001818 | 0.002050 |
| test_random_generator.test | RUN | 0.462980 | 2.333654 | 1.883639 | 0.003142 | 0.003295 | 0.003432 |
| test_random_generator_2.test | RUN | 0.325165 | 0.902307 | 1.340122 | 0.001953 | 0.002048 | 0.001766 |
| test_name_generator.test | RUN | 0.307651 | 2.994938 | 1.378573 | 0.001724 | 0.002091 | 0.001830 |
| test_namespaces.test | RUN | 0.242978 | 0.652580 | 0.888468 | 0.001692 | 0.002074 | 0.001934 |
| test_name_generator_md5.test | RUN | 0.312152 | 1.462143 | 1.352345 | 0.001918 | 0.002028 | 0.002002 |
| test_name_generator_sha1.test | RUN | 0.298256 | 4.443416 | 1.304184 | 0.001780 | 0.002142 | 0.001998 |
| test_time_generator.test | RUN | 0.317249 | 0.903735 | 1.278718 | 0.001730 | 0.002165 | 0.002082 |
| test_time_generator_v1.test | RUN | 0.359997 | 1.021025 | 1.425415 | 0.002368 | 0.002803 | 0.002774 |
| test_time_generator_v1_2.test | RUN | 0.349925 | 0.945113 | 1.412239 | 0.002307 | 0.002288 | 0.002390 |
| test_time_generator_v1_3.test | RUN | 0.378435 | 0.993877 | 1.523357 | 0.005090 | 0.006037 | 0.005638 |
| test_time_generator_v6.test | RUN | 0.359901 | 0.993404 | 1.427376 | 0.002285 | 0.002574 | 0.002485 |
| test_time_generator_v6_2.test | RUN | 0.351909 | 0.952602 | 1.401402 | 0.002038 | 0.002300 | 0.002386 |
| test_time_generator_v6_3.test | RUN | 0.398889 | 0.990036 | 1.511046 | 0.005438 | 0.004466 | 0.005842 |
| test_time_generator_v7.test | RUN | 0.349087 | 1.009709 | 1.364399 | 0.002098 | 0.002376 | 0.002443 |
| test_time_generator_v7_2.test | RUN | 0.316574 | 0.859401 | 1.312086 | 0.001914 | 0.002152 | 0.001623 |
| test_time_generator_v7_3.test | RUN | 0.323823 | 1.142381 | 1.342020 | 0.002935 | 0.003121 | 0.002926 |
| test_serialization.test | RUN | 0.581952 | 1.701143 | 2.278550 | 0.002076 | 0.001886 | 0.002082 |
| test_tagging.test | RUN | 0.328168 | 1.082772 | 1.378460 | 0.001961 | 0.002048 | 0.001933 |
| test_uuid_class.test | RUN | 0.336666 | 0.947922 | 1.416266 | 0.001746 | 0.001767 | 0.001817 |
| test_uuid_in_map.test | RUN | 0.378183 | 1.102148 | 1.516517 | 0.001928 | 0.001965 | 0.001965 |
| test_hash.test | RUN | 0.385957 | 1.018428 | 1.434919 | 0.002131 | 0.002226 | 0.002032 |
| test_hash_value.test | RUN | 0.271528 | 0.696841 | 1.038057 | 0.006018 | 0.006034 | 0.005881 |
| test_std_unordered.test | RUN | 0.339608 | 1.102329 | 1.424700 | 0.002028 | 0.002056 | 0.002108 |
| test_boost_unordered.test | RUN | 0.506591 | 1.426696 | 1.782426 | 0.001692 | 0.002076 | 0.001892 |
| test_detail_md5.test | RUN | 0.246055 | 0.705559 | 1.040320 | 0.001894 | 0.002122 | 0.001811 |
| test_detail_sha1.test | RUN | 0.215133 | 0.879328 | 0.905342 | 0.013366 | 0.011364 | 0.012007 |
| test_detail_endian.test | RUN | 0.170060 | 0.504103 | 0.665482 | 0.001792 | 0.001707 | 0.001960 |
| test_detail_chacha20.test | RUN | 0.192115 | 0.629359 | 0.685790 | 0.001717 | 0.001906 | 0.001662 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.164215 | 0.378955 | 0.547450 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.171312 | 0.358479 | 0.568373 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.284190 | 0.712074 | 1.067678 | 0.001946 | 0.002086 | 0.001915 |
| test_bench_random.test | RUN | 0.315085 | 0.910894 | 1.352358 | 0.008837 | 0.008777 | 0.008239 |
| test_entropy_error.test | RUN | 0.160365 | 0.419486 | 0.613212 | 0.002040 | 0.002038 | 0.001788 |
| test_detail_random_provider.test | RUN | 0.305260 | 0.726551 | 1.237794 | 0.001709 | 0.001832 | 0.001754 |
| test_constants.test | RUN | 0.242299 | 0.656621 | 0.949851 | 0.001655 | 0.001962 | 0.001973 |
| test_uuid_cx.test | COMPILE | 0.137671 | 0.323336 | 0.514876 | — | — | — |
| test_uuid_cx2.test | RUN | 0.257740 | 0.755907 | 1.038711 | 0.001812 | 0.001942 | 0.001964 |
| test_uuid_cx3.test | RUN | 0.231094 | 0.596385 | 0.907427 | 0.001532 | 0.001970 | 0.001832 |
| test_uuid_cx3_no_simd.test | RUN | 0.209960 | 0.564063 | 0.811645 | 0.001613 | 0.001842 | 0.001656 |
| test_hash_value_cx.test | RUN | 0.214521 | 0.530292 | 0.832500 | 0.001952 | 0.002094 | 0.001792 |
| test_string_generator_cx.test | RUN | 0.235755 | 0.651192 | 0.928949 | 0.001894 | 0.001968 | 0.002010 |
| test_string_generator_cx2.test | RUN | 0.285610 | 0.793098 | 1.084687 | 0.001784 | 0.002102 | 0.001607 |
| test_constants_cx.test | RUN | 0.194925 | 0.478698 | 0.767650 | 0.001830 | 0.001741 | 0.002016 |
| test_from_chars_cx.test | RUN | 0.258405 | 0.889557 | 1.031073 | 0.001880 | 0.002104 | 0.001982 |
| test_from_chars_cx2.test | RUN | 0.274309 | 1.074628 | 1.096171 | 0.002064 | 0.001568 | 0.001933 |
| test_to_chars_cx.test | RUN | 0.274480 | 0.996935 | 1.098646 | 0.001854 | 0.002119 | 0.001424 |
| test_uuid_from_string_cx.test | RUN | 0.278166 | 1.022434 | 1.096460 | 0.001405 | 0.001436 | 0.001329 |
| quick.test | RUN | 0.309648 | 0.754637 | 1.096503 | 0.001190 | 0.001464 | 0.001291 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.983×, 0.991× | 0.993× |
| clang | 0.993× | 0.992×, 0.994× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001415s | 0.001436s | 0.001408s | byte equality observed |
| test_alignment.test | 10 | 0.001433s | 0.001426s | 0.001383s | byte equality observed |
| test_alignment_2.test | 10 | 0.001425s | 0.001423s | 0.001389s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001383s | 0.001428s | 0.001399s | byte equality observed |
| test_bench_random.test | 3 | 0.008199s | 0.008197s | 0.008148s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001447s | 0.001451s | 0.001458s | byte equality observed |
| test_comparison.test | 10 | 0.001443s | 0.001453s | 0.001440s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001476s | 0.001468s | 0.001432s | byte equality observed |
| test_constants.test | 10 | 0.001437s | 0.001456s | 0.001414s | byte equality observed |
| test_constants_cx.test | 10 | 0.001420s | 0.001415s | 0.001422s | byte equality observed |
| test_data.test | 8 | 0.001450s | 0.001459s | 0.001461s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001442s | 0.001415s | 0.001417s | byte equality observed |
| test_detail_endian.test | 10 | 0.001428s | 0.001438s | 0.001441s | byte equality observed |
| test_detail_md5.test | 10 | 0.001473s | 0.001451s | 0.001434s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001429s | 0.001455s | 0.001432s | byte equality observed |
| test_detail_sha1.test | 3 | 0.012298s | 0.010142s | 0.010629s | byte equality observed |
| test_entropy_error.test | 10 | 0.001410s | 0.001426s | 0.001375s | byte equality observed |
| test_from_chars.test | 10 | 0.001377s | 0.001396s | 0.001401s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001366s | 0.001393s | 0.001427s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001433s | 0.001460s | 0.001440s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001400s | 0.001427s | 0.001414s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001389s | 0.001433s | 0.001434s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001444s | 0.001490s | 0.001440s | byte equality observed |
| test_hash.test | 10 | 0.001434s | 0.001452s | 0.001473s | byte equality observed |
| test_hash_value.test | 5 | 0.005551s | 0.005311s | 0.005204s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001393s | 0.001396s | 0.001406s | byte equality observed |
| test_include1.test | 10 | 0.000647s | 0.000637s | 0.001371s | byte equality observed |
| test_io.test | 10 | 0.001486s | 0.001507s | 0.001508s | byte equality observed |
| test_io_2.test | 10 | 0.001621s | 0.001570s | 0.001605s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001591s | 0.001621s | 0.001631s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001543s | 0.001522s | 0.001550s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001462s | 0.001418s | 0.001445s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001494s | 0.001497s | 0.001472s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001456s | 0.001478s | 0.001435s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001491s | 0.001473s | 0.001512s | byte equality observed |
| test_namespaces.test | 10 | 0.001430s | 0.001441s | 0.001414s | byte equality observed |
| test_nil_generator.test | 10 | 0.001399s | 0.001426s | 0.001424s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001407s | 0.001399s | 0.001418s | byte equality observed |
| test_random_generator.test | 6 | 0.002859s | 0.002857s | 0.002813s | native test oracle; output varies |
| test_random_generator_2.test | 8 | 0.001437s | 0.001445s | 0.001443s | byte equality observed |
| test_serialization.test | 7 | 0.001586s | 0.001570s | 0.001574s | byte equality observed |
| test_std_unordered.test | 10 | 0.001529s | 0.001585s | 0.001554s | byte equality observed |
| test_string_generator.test | 10 | 0.001580s | 0.001592s | 0.001596s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001466s | 0.001458s | 0.001466s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001441s | 0.001425s | 0.001465s | byte equality observed |
| test_string_generator_cx2.test | 8 | 0.001445s | 0.001472s | 0.001475s | byte equality observed |
| test_tagging.test | 10 | 0.001449s | 0.001452s | 0.001457s | byte equality observed |
| test_time_generator.test | 10 | 0.001471s | 0.001462s | 0.001469s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.002037s | 0.002108s | 0.002124s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001774s | 0.001807s | 0.001825s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004612s | 0.004407s | 0.004498s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001992s | 0.002055s | 0.002129s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001751s | 0.001812s | 0.001766s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.004618s | 0.004558s | 0.004635s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001770s | 0.001804s | 0.001798s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001508s | 0.001535s | 0.001530s | byte equality observed |
| test_time_generator_v7_3.test | 8 | 0.002515s | 0.002404s | 0.002446s | byte equality observed |
| test_to_chars.test | 10 | 0.001513s | 0.001556s | 0.001506s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001476s | 0.001466s | 0.001446s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001457s | 0.001481s | 0.001468s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001455s | 0.001473s | 0.001476s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001453s | 0.001438s | 0.001431s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001517s | 0.001549s | 0.001486s | byte equality observed |
| test_uuid.test | 10 | 0.001421s | 0.001440s | 0.001456s | byte equality observed |
| test_uuid_2.test | 10 | 0.001449s | 0.001444s | 0.001446s | byte equality observed |
| test_uuid_3.test | 10 | 0.001459s | 0.001451s | 0.001420s | byte equality observed |
| test_uuid_class.test | 8 | 0.001481s | 0.001467s | 0.001443s | byte equality observed |
| test_uuid_clock.test | 9 | 0.001441s | 0.001444s | 0.001426s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001449s | 0.001438s | 0.001447s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001425s | 0.001447s | 0.001438s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001445s | 0.001452s | 0.001442s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001437s | 0.001451s | 0.001457s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001853s | 0.001846s | 0.001934s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001568s | 0.001530s | 0.001598s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001405s | 0.001416s | 0.001450s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001448s | 0.001459s | 0.001421s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001422s | 0.001415s | 0.001472s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
