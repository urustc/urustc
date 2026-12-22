# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.595854 | 1.300604 | 2.235342 | 0.000841 | 0.000840 | 0.001912 |
| test_uuid.test | RUN | 0.403419 | 1.075909 | 1.524986 | 0.002042 | 0.002074 | 0.001952 |
| test_uuid_no_simd.test | RUN | 0.370588 | 1.010452 | 1.378438 | 0.002007 | 0.001725 | 0.001848 |
| test_uuid_2.test | RUN | 0.263557 | 0.760040 | 0.956867 | 0.001842 | 0.001983 | 0.001560 |
| test_uuid_3.test | RUN | 0.221936 | 0.568310 | 0.823065 | 0.002255 | 0.002022 | 0.001793 |
| test_alignment.test | RUN | 0.206665 | 0.484992 | 0.720575 | 0.001848 | 0.002008 | 0.001938 |
| test_alignment_2.test | RUN | 0.207539 | 0.474131 | 0.705217 | 0.001782 | 0.001546 | 0.002029 |
| test_attribute_packed.test | RUN | 0.209145 | 0.476412 | 0.734624 | 0.002000 | 0.001807 | 0.001764 |
| test_pragma_pack.test | RUN | 0.203470 | 0.484588 | 0.755532 | 0.001929 | 0.001922 | 0.001963 |
| test_data.test | RUN | 0.240338 | 0.894823 | 1.013711 | 0.002100 | 0.002000 | 0.001810 |
| test_comparison.test | RUN | 0.349838 | 1.014151 | 1.374737 | 0.002135 | 0.002167 | 0.001746 |
| test_comparison_no_simd.test | RUN | 0.331960 | 1.162611 | 1.298417 | 0.002020 | 0.001759 | 0.001542 |
| test_io.test | RUN | 0.443320 | 1.890328 | 2.013897 | 0.002100 | 0.002288 | 0.002070 |
| test_io_no_simd.test | RUN | 0.451522 | 1.810111 | 1.925793 | 0.002086 | 0.002098 | 0.002075 |
| test_io_2.test | RUN | 0.339425 | 1.883113 | 1.440438 | 0.002032 | 0.001959 | 0.002074 |
| test_io_2_no_simd.test | RUN | 0.299282 | 1.817402 | 1.251219 | 0.002090 | 0.002146 | 0.001905 |
| test_to_chars.test | RUN | 0.301701 | 1.214360 | 1.313509 | 0.002189 | 0.002248 | 0.002076 |
| test_to_chars_no_simd.test | RUN | 0.303934 | 1.237635 | 1.260904 | 0.001924 | 0.001959 | 0.002102 |
| test_to_chars_2.test | RUN | 0.373622 | 2.191780 | 1.563705 | 0.001851 | 0.001721 | 0.001905 |
| test_to_chars_2_no_simd.test | RUN | 0.401667 | 2.358854 | 1.398572 | 0.001991 | 0.001993 | 0.002016 |
| test_to_chars_3.test | RUN | 0.247702 | 0.788896 | 0.958300 | 0.001986 | 0.002014 | 0.001946 |
| test_from_chars.test | RUN | 0.283081 | 1.151296 | 1.145485 | 0.001599 | 0.002085 | 0.001891 |
| test_from_chars_no_simd.test | RUN | 0.236516 | 0.921168 | 0.905742 | 0.001904 | 0.001850 | 0.001982 |
| test_from_chars_2.test | RUN | 0.270686 | 1.089417 | 1.072747 | 0.001858 | 0.001956 | 0.001910 |
| test_from_chars_2_no_simd.test | RUN | 0.219764 | 0.829629 | 0.871405 | 0.001917 | 0.001866 | 0.001858 |
| test_uuid_from_string.test | RUN | 0.318247 | 1.176891 | 1.305390 | 0.001905 | 0.001992 | 0.001867 |
| test_uuid_from_string_2.test | RUN | 0.294605 | 1.084675 | 1.112531 | 0.002311 | 0.002417 | 0.002434 |
| test_uuid_from_string_3.test | RUN | 0.287103 | 1.073750 | 1.157982 | 0.002224 | 0.001990 | 0.002122 |
| test_uuid_clock.test | RUN | 0.188850 | 0.448481 | 0.714752 | 0.001764 | 0.002104 | 0.001511 |
| test_nil_generator.test | RUN | 0.224217 | 0.550675 | 0.859543 | 0.001860 | 0.001614 | 0.001978 |
| test_string_generator.test | RUN | 0.274723 | 0.873745 | 1.136879 | 0.002058 | 0.002326 | 0.002134 |
| test_string_generator_2.test | RUN | 0.298542 | 1.233904 | 1.208319 | 0.002035 | 0.001996 | 0.002111 |
| test_random_generator.test | RUN | 0.475440 | 2.351698 | 1.844065 | 0.003362 | 0.003277 | 0.003468 |
| test_random_generator_2.test | RUN | 0.341228 | 0.916416 | 1.334242 | 0.002052 | 0.002208 | 0.001825 |
| test_name_generator.test | RUN | 0.314019 | 3.046134 | 1.313708 | 0.001834 | 0.002016 | 0.001904 |
| test_namespaces.test | RUN | 0.231844 | 0.648582 | 0.917401 | 0.001841 | 0.002119 | 0.001874 |
| test_name_generator_md5.test | RUN | 0.321429 | 1.462484 | 1.280590 | 0.002030 | 0.001943 | 0.002056 |
| test_name_generator_sha1.test | RUN | 0.299551 | 4.547987 | 1.290512 | 0.001934 | 0.001868 | 0.002022 |
| test_time_generator.test | RUN | 0.320948 | 0.911334 | 1.239711 | 0.001857 | 0.002069 | 0.001926 |
| test_time_generator_v1.test | RUN | 0.361949 | 1.012658 | 1.410743 | 0.002613 | 0.002714 | 0.002847 |
| test_time_generator_v1_2.test | RUN | 0.348733 | 0.930691 | 1.385727 | 0.002488 | 0.002564 | 0.002466 |
| test_time_generator_v1_3.test | RUN | 0.384936 | 0.989661 | 1.529369 | 0.006618 | 0.005505 | 0.005645 |
| test_time_generator_v6.test | RUN | 0.362164 | 1.008598 | 1.448828 | 0.002460 | 0.002584 | 0.002712 |
| test_time_generator_v6_2.test | RUN | 0.349182 | 0.943358 | 1.402217 | 0.002235 | 0.002344 | 0.002501 |
| test_time_generator_v6_3.test | RUN | 0.396810 | 1.006139 | 1.505387 | 0.004920 | 0.006170 | 0.005631 |
| test_time_generator_v7.test | RUN | 0.355532 | 1.016841 | 1.388082 | 0.002094 | 0.002168 | 0.001765 |
| test_time_generator_v7_2.test | RUN | 0.330371 | 0.876527 | 1.267376 | 0.002218 | 0.002241 | 0.001976 |
| test_time_generator_v7_3.test | RUN | 0.336627 | 1.135431 | 1.320806 | 0.003217 | 0.003037 | 0.003166 |
| test_serialization.test | RUN | 0.592652 | 1.709107 | 2.168994 | 0.002162 | 0.001932 | 0.002278 |
| test_tagging.test | RUN | 0.325517 | 1.073859 | 1.370062 | 0.001935 | 0.001731 | 0.001806 |
| test_uuid_class.test | RUN | 0.340554 | 0.954845 | 1.435554 | 0.001750 | 0.001708 | 0.002132 |
| test_uuid_in_map.test | RUN | 0.383460 | 1.107868 | 1.523696 | 0.001823 | 0.002120 | 0.002102 |
| test_hash.test | RUN | 0.378893 | 1.013774 | 1.438828 | 0.001895 | 0.001796 | 0.002091 |
| test_hash_value.test | RUN | 0.265380 | 0.670874 | 1.042693 | 0.006098 | 0.006052 | 0.006032 |
| test_std_unordered.test | RUN | 0.357143 | 1.105355 | 1.439480 | 0.001940 | 0.002230 | 0.002141 |
| test_boost_unordered.test | RUN | 0.492088 | 1.440336 | 1.796296 | 0.001996 | 0.001802 | 0.001859 |
| test_detail_md5.test | RUN | 0.224826 | 0.714363 | 1.035036 | 0.002079 | 0.001978 | 0.002210 |
| test_detail_sha1.test | RUN | 0.217137 | 0.873155 | 0.892728 | 0.013663 | 0.011104 | 0.012046 |
| test_detail_endian.test | RUN | 0.173180 | 0.502095 | 0.667668 | 0.002124 | 0.002018 | 0.002076 |
| test_detail_chacha20.test | RUN | 0.189542 | 0.631028 | 0.697641 | 0.001911 | 0.001834 | 0.001616 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.172370 | 0.357958 | 0.555487 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.162937 | 0.356623 | 0.594006 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.285758 | 0.706140 | 1.050741 | 0.002031 | 0.001801 | 0.001734 |
| test_bench_random.test | RUN | 0.322563 | 0.915111 | 1.318299 | 0.008838 | 0.008690 | 0.008348 |
| test_entropy_error.test | RUN | 0.162837 | 0.421602 | 0.615596 | 0.001763 | 0.001794 | 0.001699 |
| test_detail_random_provider.test | RUN | 0.311207 | 0.724444 | 1.195226 | 0.001911 | 0.002224 | 0.001815 |
| test_constants.test | RUN | 0.233625 | 0.669331 | 0.937907 | 0.002032 | 0.002125 | 0.001643 |
| test_uuid_cx.test | COMPILE | 0.143287 | 0.333051 | 0.500480 | — | — | — |
| test_uuid_cx2.test | RUN | 0.261549 | 0.759729 | 1.034339 | 0.001676 | 0.001774 | 0.002054 |
| test_uuid_cx3.test | RUN | 0.228589 | 0.593511 | 0.935684 | 0.001524 | 0.001757 | 0.001811 |
| test_uuid_cx3_no_simd.test | RUN | 0.210250 | 0.581147 | 0.771719 | 0.001661 | 0.001861 | 0.001749 |
| test_hash_value_cx.test | RUN | 0.212314 | 0.538462 | 0.858807 | 0.002010 | 0.001880 | 0.001668 |
| test_string_generator_cx.test | RUN | 0.236851 | 0.655222 | 0.897914 | 0.001852 | 0.002076 | 0.002010 |
| test_string_generator_cx2.test | RUN | 0.297681 | 0.799891 | 1.063287 | 0.001812 | 0.001743 | 0.001846 |
| test_constants_cx.test | RUN | 0.207412 | 0.452906 | 0.810612 | 0.001929 | 0.001727 | 0.001686 |
| test_from_chars_cx.test | RUN | 0.259884 | 0.896618 | 0.976957 | 0.001795 | 0.002046 | 0.001826 |
| test_from_chars_cx2.test | RUN | 0.270642 | 1.080218 | 1.122338 | 0.001890 | 0.002030 | 0.001994 |
| test_to_chars_cx.test | RUN | 0.278394 | 0.950582 | 1.096662 | 0.001435 | 0.001935 | 0.001419 |
| test_uuid_from_string_cx.test | RUN | 0.279539 | 1.021999 | 1.155403 | 0.001550 | 0.001436 | 0.001466 |
| quick.test | RUN | 0.310859 | 0.735180 | 1.152959 | 0.001666 | 0.001501 | 0.001296 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.987× | 0.993×, 0.982× | 1.001× |
| clang | 0.993× | 0.992×, 0.994× | 1.014× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001437s | 0.001436s | 0.001435s | byte equality observed |
| test_alignment.test | 10 | 0.001421s | 0.001431s | 0.001420s | byte equality observed |
| test_alignment_2.test | 10 | 0.001412s | 0.001432s | 0.001426s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001361s | 0.001417s | 0.001414s | byte equality observed |
| test_bench_random.test | 3 | 0.008164s | 0.008079s | 0.008157s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001467s | 0.001447s | 0.001464s | byte equality observed |
| test_comparison.test | 10 | 0.001473s | 0.001458s | 0.001488s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001493s | 0.001501s | 0.001495s | byte equality observed |
| test_constants.test | 10 | 0.001461s | 0.001464s | 0.001469s | byte equality observed |
| test_constants_cx.test | 10 | 0.001411s | 0.001402s | 0.001414s | byte equality observed |
| test_data.test | 10 | 0.001432s | 0.001438s | 0.001474s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001451s | 0.001447s | 0.001436s | byte equality observed |
| test_detail_endian.test | 10 | 0.001424s | 0.001459s | 0.001445s | byte equality observed |
| test_detail_md5.test | 10 | 0.001489s | 0.001469s | 0.001470s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001470s | 0.001489s | 0.001464s | byte equality observed |
| test_detail_sha1.test | 3 | 0.012457s | 0.010323s | 0.010371s | byte equality observed |
| test_entropy_error.test | 10 | 0.001405s | 0.001415s | 0.001431s | byte equality observed |
| test_from_chars.test | 10 | 0.001409s | 0.001387s | 0.001428s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001421s | 0.001444s | 0.001418s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001433s | 0.001446s | 0.001493s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001426s | 0.001456s | 0.001452s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001426s | 0.001437s | 0.001439s | byte equality observed |
| test_from_chars_no_simd.test | 9 | 0.001476s | 0.001475s | 0.001474s | byte equality observed |
| test_hash.test | 10 | 0.001444s | 0.001453s | 0.001421s | byte equality observed |
| test_hash_value.test | 4 | 0.005430s | 0.005289s | 0.005279s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001455s | 0.001452s | 0.001410s | byte equality observed |
| test_include1.test | 10 | 0.000641s | 0.000646s | 0.001419s | byte equality observed |
| test_io.test | 10 | 0.001567s | 0.001561s | 0.001518s | byte equality observed |
| test_io_2.test | 10 | 0.001600s | 0.001621s | 0.001611s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001630s | 0.001649s | 0.001631s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001547s | 0.001582s | 0.001541s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001460s | 0.001432s | 0.001454s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001485s | 0.001511s | 0.001502s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001491s | 0.001498s | 0.001530s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001514s | 0.001528s | 0.001479s | byte equality observed |
| test_namespaces.test | 10 | 0.001430s | 0.001452s | 0.001438s | byte equality observed |
| test_nil_generator.test | 10 | 0.001399s | 0.001425s | 0.001415s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001421s | 0.001428s | 0.001398s | byte equality observed |
| test_random_generator.test | 7 | 0.002866s | 0.002815s | 0.002851s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001476s | 0.001444s | 0.001427s | byte equality observed |
| test_serialization.test | 10 | 0.001599s | 0.001593s | 0.001552s | byte equality observed |
| test_std_unordered.test | 10 | 0.001550s | 0.001504s | 0.001541s | byte equality observed |
| test_string_generator.test | 10 | 0.001596s | 0.001580s | 0.001638s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001459s | 0.001469s | 0.001496s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001434s | 0.001452s | 0.001473s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001445s | 0.001501s | 0.001447s | byte equality observed |
| test_tagging.test | 10 | 0.001467s | 0.001484s | 0.001463s | byte equality observed |
| test_time_generator.test | 10 | 0.001481s | 0.001484s | 0.001450s | byte equality observed |
| test_time_generator_v1.test | 9 | 0.002025s | 0.002120s | 0.002141s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001807s | 0.001806s | 0.001778s | byte equality observed |
| test_time_generator_v1_3.test | 5 | 0.004556s | 0.004458s | 0.004735s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.002024s | 0.002126s | 0.002116s | byte equality observed |
| test_time_generator_v6_2.test | 8 | 0.001782s | 0.001816s | 0.001834s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.004616s | 0.004558s | 0.004717s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001804s | 0.001801s | 0.001859s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001540s | 0.001528s | 0.001530s | byte equality observed |
| test_time_generator_v7_3.test | 7 | 0.002490s | 0.002498s | 0.002509s | byte equality observed |
| test_to_chars.test | 10 | 0.001525s | 0.001550s | 0.001560s | byte equality observed |
| test_to_chars_2.test | 9 | 0.001468s | 0.001514s | 0.001431s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001506s | 0.001472s | 0.001508s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001460s | 0.001454s | 0.001457s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001478s | 0.001474s | 0.001427s | byte equality observed |
| test_to_chars_no_simd.test | 9 | 0.001567s | 0.001527s | 0.001554s | byte equality observed |
| test_uuid.test | 10 | 0.001448s | 0.001460s | 0.001462s | byte equality observed |
| test_uuid_2.test | 10 | 0.001462s | 0.001476s | 0.001472s | byte equality observed |
| test_uuid_3.test | 10 | 0.001479s | 0.001466s | 0.001436s | byte equality observed |
| test_uuid_class.test | 10 | 0.001465s | 0.001465s | 0.001476s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001442s | 0.001453s | 0.001433s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001463s | 0.001471s | 0.001461s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001471s | 0.001506s | 0.001446s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001453s | 0.001489s | 0.001452s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001429s | 0.001470s | 0.001465s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001849s | 0.001871s | 0.001915s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001574s | 0.001547s | 0.001558s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001469s | 0.001489s | 0.001417s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001473s | 0.001506s | 0.001452s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001438s | 0.001462s | 0.001463s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51164782021).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
