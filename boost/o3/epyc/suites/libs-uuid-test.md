# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.589914 | 1.305315 | 2.311311 | 0.000911 | 0.000853 | 0.002070 |
| test_uuid.test | RUN | 0.381471 | 1.081322 | 1.582878 | 0.001998 | 0.002084 | 0.002022 |
| test_uuid_no_simd.test | RUN | 0.373542 | 1.031946 | 1.425330 | 0.002026 | 0.001908 | 0.001889 |
| test_uuid_2.test | RUN | 0.250050 | 0.765567 | 0.996184 | 0.001826 | 0.001941 | 0.001692 |
| test_uuid_3.test | RUN | 0.211205 | 0.541668 | 0.871653 | 0.001906 | 0.002041 | 0.001687 |
| test_alignment.test | RUN | 0.202237 | 0.484680 | 0.742355 | 0.001731 | 0.001938 | 0.002042 |
| test_alignment_2.test | RUN | 0.212583 | 0.474055 | 0.778720 | 0.001812 | 0.001589 | 0.001970 |
| test_attribute_packed.test | RUN | 0.211193 | 0.496171 | 0.749297 | 0.002043 | 0.001910 | 0.001635 |
| test_pragma_pack.test | RUN | 0.207298 | 0.499968 | 0.780538 | 0.001900 | 0.001874 | 0.001754 |
| test_data.test | RUN | 0.240372 | 0.880452 | 1.045767 | 0.002068 | 0.002010 | 0.001923 |
| test_comparison.test | RUN | 0.351836 | 1.014137 | 1.437652 | 0.002062 | 0.002224 | 0.001808 |
| test_comparison_no_simd.test | RUN | 0.327476 | 1.182968 | 1.350235 | 0.001951 | 0.001832 | 0.002110 |
| test_io.test | RUN | 0.411704 | 1.914437 | 2.108537 | 0.002174 | 0.002089 | 0.002204 |
| test_io_no_simd.test | RUN | 0.408705 | 1.857906 | 1.940374 | 0.001912 | 0.002213 | 0.001919 |
| test_io_2.test | RUN | 0.317616 | 1.917355 | 1.442762 | 0.002342 | 0.002050 | 0.002106 |
| test_io_2_no_simd.test | RUN | 0.298339 | 1.803363 | 1.369232 | 0.001876 | 0.001955 | 0.002188 |
| test_to_chars.test | RUN | 0.298077 | 1.219707 | 1.361884 | 0.002154 | 0.002239 | 0.002197 |
| test_to_chars_no_simd.test | RUN | 0.297639 | 1.253385 | 1.343316 | 0.001884 | 0.001926 | 0.002200 |
| test_to_chars_2.test | RUN | 0.348808 | 2.194928 | 1.573969 | 0.001954 | 0.002124 | 0.001984 |
| test_to_chars_2_no_simd.test | RUN | 0.359847 | 2.353567 | 1.424524 | 0.001754 | 0.001929 | 0.002159 |
| test_to_chars_3.test | RUN | 0.258732 | 0.804018 | 1.003095 | 0.001818 | 0.001748 | 0.001947 |
| test_from_chars.test | RUN | 0.268304 | 1.161141 | 1.141203 | 0.002171 | 0.002214 | 0.002079 |
| test_from_chars_no_simd.test | RUN | 0.228655 | 0.929383 | 0.928665 | 0.002064 | 0.001873 | 0.001927 |
| test_from_chars_2.test | RUN | 0.264009 | 1.108180 | 1.121228 | 0.001904 | 0.001951 | 0.001971 |
| test_from_chars_2_no_simd.test | RUN | 0.230535 | 0.840107 | 0.909851 | 0.001770 | 0.001841 | 0.001933 |
| test_uuid_from_string.test | RUN | 0.316978 | 1.193326 | 1.322475 | 0.001792 | 0.001601 | 0.002027 |
| test_uuid_from_string_2.test | RUN | 0.281780 | 1.093408 | 1.137374 | 0.002084 | 0.002248 | 0.002168 |
| test_uuid_from_string_3.test | RUN | 0.277204 | 1.084367 | 1.185754 | 0.001960 | 0.002202 | 0.002289 |
| test_uuid_clock.test | RUN | 0.183429 | 0.482319 | 0.742599 | 0.001781 | 0.002060 | 0.001926 |
| test_nil_generator.test | RUN | 0.217583 | 0.498838 | 0.883082 | 0.001770 | 0.001926 | 0.002150 |
| test_string_generator.test | RUN | 0.272026 | 0.821623 | 1.131149 | 0.002296 | 0.002284 | 0.002139 |
| test_string_generator_2.test | RUN | 0.329624 | 1.238552 | 1.256991 | 0.001873 | 0.001942 | 0.002172 |
| test_random_generator.test | RUN | 0.446514 | 2.390330 | 1.941895 | 0.003297 | 0.003265 | 0.003397 |
| test_random_generator_2.test | RUN | 0.340845 | 0.947747 | 1.311078 | 0.001726 | 0.002014 | 0.002000 |
| test_name_generator.test | RUN | 0.281390 | 3.067944 | 1.431017 | 0.001780 | 0.001990 | 0.001720 |
| test_namespaces.test | RUN | 0.246258 | 0.670893 | 0.966182 | 0.001960 | 0.002046 | 0.001670 |
| test_name_generator_md5.test | RUN | 0.298410 | 1.448060 | 1.324515 | 0.001966 | 0.002214 | 0.001918 |
| test_name_generator_sha1.test | RUN | 0.290498 | 4.508109 | 1.278573 | 0.001858 | 0.002100 | 0.002156 |
| test_time_generator.test | RUN | 0.317287 | 0.926710 | 1.340381 | 0.001810 | 0.002233 | 0.001767 |
| test_time_generator_v1.test | RUN | 0.352257 | 1.027933 | 1.490776 | 0.002336 | 0.002628 | 0.002841 |
| test_time_generator_v1_2.test | RUN | 0.350685 | 0.959455 | 1.405974 | 0.002179 | 0.002570 | 0.002530 |
| test_time_generator_v1_3.test | RUN | 0.383156 | 1.005063 | 1.555096 | 0.005302 | 0.004836 | 0.005670 |
| test_time_generator_v6.test | RUN | 0.360284 | 1.012938 | 1.504402 | 0.002396 | 0.002546 | 0.002605 |
| test_time_generator_v6_2.test | RUN | 0.356527 | 0.973438 | 1.449126 | 0.002186 | 0.002476 | 0.002547 |
| test_time_generator_v6_3.test | RUN | 0.387915 | 1.013562 | 1.568591 | 0.005362 | 0.005217 | 0.006264 |
| test_time_generator_v7.test | RUN | 0.342845 | 1.009917 | 1.435151 | 0.002178 | 0.002394 | 0.002590 |
| test_time_generator_v7_2.test | RUN | 0.320379 | 0.901238 | 1.345317 | 0.001980 | 0.002255 | 0.002150 |
| test_time_generator_v7_3.test | RUN | 0.329393 | 1.134871 | 1.388443 | 0.002862 | 0.003256 | 0.002964 |
| test_serialization.test | RUN | 0.572080 | 1.734764 | 2.169664 | 0.002151 | 0.001980 | 0.002230 |
| test_tagging.test | RUN | 0.332114 | 1.101150 | 1.394614 | 0.001911 | 0.001857 | 0.001857 |
| test_uuid_class.test | RUN | 0.340419 | 0.956935 | 1.428974 | 0.001802 | 0.001994 | 0.001788 |
| test_uuid_in_map.test | RUN | 0.366888 | 1.122997 | 1.548581 | 0.001931 | 0.002057 | 0.002099 |
| test_hash.test | RUN | 0.379491 | 1.035021 | 1.453494 | 0.002032 | 0.001767 | 0.002116 |
| test_hash_value.test | RUN | 0.268889 | 0.699541 | 1.096682 | 0.006211 | 0.006168 | 0.005831 |
| test_std_unordered.test | RUN | 0.357661 | 1.103767 | 1.439322 | 0.001969 | 0.002325 | 0.001924 |
| test_boost_unordered.test | RUN | 0.465083 | 1.465176 | 1.805467 | 0.002051 | 0.001802 | 0.002216 |
| test_detail_md5.test | RUN | 0.224865 | 0.692535 | 1.024503 | 0.001625 | 0.002024 | 0.002148 |
| test_detail_sha1.test | RUN | 0.207738 | 0.902958 | 0.976472 | 0.013855 | 0.011376 | 0.011736 |
| test_detail_endian.test | RUN | 0.167271 | 0.507534 | 0.706093 | 0.002117 | 0.001873 | 0.001795 |
| test_detail_chacha20.test | RUN | 0.182530 | 0.627135 | 0.651152 | 0.001488 | 0.002036 | 0.002134 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.164661 | 0.365117 | 0.553234 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.163811 | 0.378394 | 0.605467 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.288354 | 0.718987 | 1.071979 | 0.002056 | 0.002146 | 0.002015 |
| test_bench_random.test | RUN | 0.308353 | 0.954049 | 1.332052 | 0.008642 | 0.008500 | 0.008345 |
| test_entropy_error.test | RUN | 0.163201 | 0.441512 | 0.637661 | 0.001848 | 0.002121 | 0.001696 |
| test_detail_random_provider.test | RUN | 0.302343 | 0.733194 | 1.201674 | 0.001688 | 0.001776 | 0.001496 |
| test_constants.test | RUN | 0.239826 | 0.677972 | 0.994964 | 0.001714 | 0.001931 | 0.001980 |
| test_uuid_cx.test | COMPILE | 0.139749 | 0.313377 | 0.520496 | — | — | — |
| test_uuid_cx2.test | RUN | 0.252612 | 0.776712 | 1.068591 | 0.001885 | 0.001898 | 0.002236 |
| test_uuid_cx3.test | RUN | 0.222292 | 0.604864 | 0.944136 | 0.001974 | 0.001866 | 0.001794 |
| test_uuid_cx3_no_simd.test | RUN | 0.209570 | 0.560432 | 0.814910 | 0.001838 | 0.001758 | 0.001662 |
| test_hash_value_cx.test | RUN | 0.213380 | 0.556041 | 0.840511 | 0.001643 | 0.001851 | 0.001845 |
| test_string_generator_cx.test | RUN | 0.235859 | 0.669069 | 0.949781 | 0.001953 | 0.001948 | 0.001943 |
| test_string_generator_cx2.test | RUN | 0.294749 | 0.815403 | 1.084534 | 0.001759 | 0.002204 | 0.001935 |
| test_constants_cx.test | RUN | 0.207219 | 0.489310 | 0.769643 | 0.001923 | 0.001460 | 0.002022 |
| test_from_chars_cx.test | RUN | 0.251786 | 0.918412 | 1.050532 | 0.001761 | 0.001978 | 0.002001 |
| test_from_chars_cx2.test | RUN | 0.261102 | 1.093415 | 1.090411 | 0.001902 | 0.002032 | 0.001964 |
| test_to_chars_cx.test | RUN | 0.267182 | 1.012279 | 1.124498 | 0.001790 | 0.002117 | 0.001438 |
| test_uuid_from_string_cx.test | RUN | 0.271797 | 0.986759 | 1.123542 | 0.001524 | 0.001602 | 0.001454 |
| quick.test | RUN | 0.313180 | 0.786436 | 1.118727 | 0.001502 | 0.001351 | 0.001409 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.985× | 0.983×, 0.988× | 0.996× |
| clang | 0.991× | 0.991×, 0.991× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001422s | 0.001421s | 0.001407s | byte equality observed |
| test_alignment.test | 10 | 0.001425s | 0.001412s | 0.001431s | byte equality observed |
| test_alignment_2.test | 10 | 0.001413s | 0.001377s | 0.001443s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001396s | 0.001370s | 0.001430s | byte equality observed |
| test_bench_random.test | 3 | 0.008247s | 0.008286s | 0.008242s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001469s | 0.001448s | 0.001462s | byte equality observed |
| test_comparison.test | 10 | 0.001489s | 0.001471s | 0.001503s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001494s | 0.001495s | 0.001504s | byte equality observed |
| test_constants.test | 10 | 0.001477s | 0.001457s | 0.001450s | byte equality observed |
| test_constants_cx.test | 10 | 0.001406s | 0.001420s | 0.001416s | byte equality observed |
| test_data.test | 10 | 0.001447s | 0.001463s | 0.001453s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001446s | 0.001479s | 0.001432s | byte equality observed |
| test_detail_endian.test | 10 | 0.001432s | 0.001439s | 0.001464s | byte equality observed |
| test_detail_md5.test | 10 | 0.001491s | 0.001471s | 0.001468s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001432s | 0.001435s | 0.001447s | byte equality observed |
| test_detail_sha1.test | 2 | 0.012482s | 0.010309s | 0.009869s | byte equality observed |
| test_entropy_error.test | 10 | 0.001429s | 0.001421s | 0.001409s | byte equality observed |
| test_from_chars.test | 10 | 0.001414s | 0.001434s | 0.001435s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001454s | 0.001438s | 0.001456s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001490s | 0.001483s | 0.001451s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001437s | 0.001466s | 0.001452s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001446s | 0.001478s | 0.001436s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001454s | 0.001473s | 0.001408s | byte equality observed |
| test_hash.test | 10 | 0.001453s | 0.001477s | 0.001464s | byte equality observed |
| test_hash_value.test | 5 | 0.005527s | 0.005346s | 0.005165s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001424s | 0.001440s | 0.001418s | byte equality observed |
| test_include1.test | 10 | 0.000640s | 0.000631s | 0.001411s | byte equality observed |
| test_io.test | 10 | 0.001502s | 0.001534s | 0.001505s | byte equality observed |
| test_io_2.test | 10 | 0.001633s | 0.001626s | 0.001632s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001668s | 0.001648s | 0.001680s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001542s | 0.001548s | 0.001533s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001462s | 0.001447s | 0.001458s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001504s | 0.001506s | 0.001509s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001516s | 0.001430s | 0.001502s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001513s | 0.001537s | 0.001479s | byte equality observed |
| test_namespaces.test | 10 | 0.001466s | 0.001430s | 0.001462s | byte equality observed |
| test_nil_generator.test | 10 | 0.001419s | 0.001417s | 0.001457s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001391s | 0.001406s | 0.001425s | byte equality observed |
| test_random_generator.test | 7 | 0.002847s | 0.002800s | 0.002856s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001472s | 0.001489s | 0.001431s | byte equality observed |
| test_serialization.test | 10 | 0.001591s | 0.001564s | 0.001558s | byte equality observed |
| test_std_unordered.test | 10 | 0.001542s | 0.001528s | 0.001538s | byte equality observed |
| test_string_generator.test | 10 | 0.001568s | 0.001630s | 0.001582s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001462s | 0.001450s | 0.001484s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001471s | 0.001459s | 0.001444s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001417s | 0.001473s | 0.001448s | byte equality observed |
| test_tagging.test | 10 | 0.001452s | 0.001464s | 0.001459s | byte equality observed |
| test_time_generator.test | 10 | 0.001485s | 0.001507s | 0.001462s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001972s | 0.002121s | 0.002156s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001778s | 0.001792s | 0.001819s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004706s | 0.004480s | 0.004515s | byte equality observed |
| test_time_generator_v6.test | 9 | 0.002030s | 0.002119s | 0.002106s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001784s | 0.001796s | 0.001824s | byte equality observed |
| test_time_generator_v6_3.test | 5 | 0.004693s | 0.004580s | 0.004880s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001774s | 0.001762s | 0.001813s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001546s | 0.001531s | 0.001490s | byte equality observed |
| test_time_generator_v7_3.test | 7 | 0.002500s | 0.002453s | 0.002488s | byte equality observed |
| test_to_chars.test | 10 | 0.001536s | 0.001559s | 0.001559s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001478s | 0.001461s | 0.001463s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001481s | 0.001511s | 0.001488s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001466s | 0.001477s | 0.001456s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001493s | 0.001475s | 0.001461s | byte equality observed |
| test_to_chars_no_simd.test | 9 | 0.001535s | 0.001555s | 0.001558s | byte equality observed |
| test_uuid.test | 9 | 0.001470s | 0.001457s | 0.001437s | byte equality observed |
| test_uuid_2.test | 10 | 0.001458s | 0.001471s | 0.001440s | byte equality observed |
| test_uuid_3.test | 10 | 0.001442s | 0.001420s | 0.001425s | byte equality observed |
| test_uuid_class.test | 10 | 0.001485s | 0.001472s | 0.001478s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001445s | 0.001469s | 0.001473s | byte equality observed |
| test_uuid_cx2.test | 9 | 0.001438s | 0.001466s | 0.001445s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001447s | 0.001422s | 0.001456s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001446s | 0.001472s | 0.001410s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001471s | 0.001456s | 0.001427s | byte equality observed |
| test_uuid_from_string_2.test | 8 | 0.001860s | 0.001856s | 0.001934s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001567s | 0.001575s | 0.001587s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001464s | 0.001441s | 0.001444s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001463s | 0.001445s | 0.001481s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001466s | 0.001467s | 0.001445s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49243284047).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
