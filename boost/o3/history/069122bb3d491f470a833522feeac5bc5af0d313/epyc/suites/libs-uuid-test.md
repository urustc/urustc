# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.445164 | 0.937826 | 1.446377 | 0.000743 | 0.000723 | 0.001630 |
| test_uuid.test | RUN | 0.265610 | 0.773273 | 0.990564 | 0.001733 | 0.001748 | 0.001678 |
| test_uuid_no_simd.test | RUN | 0.247169 | 0.728893 | 0.908087 | 0.001694 | 0.001501 | 0.001391 |
| test_uuid_2.test | RUN | 0.195608 | 0.549533 | 0.628830 | 0.001734 | 0.001518 | 0.001605 |
| test_uuid_3.test | RUN | 0.153890 | 0.401674 | 0.554049 | 0.001643 | 0.001862 | 0.001483 |
| test_alignment.test | RUN | 0.142944 | 0.351050 | 0.472794 | 0.001686 | 0.001620 | 0.001655 |
| test_alignment_2.test | RUN | 0.152536 | 0.342707 | 0.494816 | 0.001724 | 0.001360 | 0.001376 |
| test_attribute_packed.test | RUN | 0.142052 | 0.353717 | 0.474443 | 0.001640 | 0.001652 | 0.001650 |
| test_pragma_pack.test | RUN | 0.141129 | 0.353458 | 0.499813 | 0.001756 | 0.001698 | 0.001594 |
| test_data.test | RUN | 0.180072 | 0.630338 | 0.670290 | 0.001681 | 0.001689 | 0.001731 |
| test_comparison.test | RUN | 0.231895 | 0.727474 | 0.947505 | 0.001788 | 0.001823 | 0.001432 |
| test_comparison_no_simd.test | RUN | 0.247763 | 0.828445 | 0.858750 | 0.001560 | 0.001558 | 0.001487 |
| test_io.test | RUN | 0.304547 | 1.386425 | 1.301497 | 0.001812 | 0.001860 | 0.001776 |
| test_io_no_simd.test | RUN | 0.296660 | 1.341234 | 1.253272 | 0.001558 | 0.001726 | 0.001780 |
| test_io_2.test | RUN | 0.237866 | 1.402869 | 0.936720 | 0.001429 | 0.001956 | 0.001725 |
| test_io_2_no_simd.test | RUN | 0.212375 | 1.301419 | 0.884104 | 0.001815 | 0.001830 | 0.001896 |
| test_to_chars.test | RUN | 0.217007 | 0.896724 | 0.895787 | 0.001764 | 0.001829 | 0.001782 |
| test_to_chars_no_simd.test | RUN | 0.209104 | 0.899488 | 0.853202 | 0.001796 | 0.001657 | 0.001869 |
| test_to_chars_2.test | RUN | 0.258776 | 1.608018 | 1.042020 | 0.001575 | 0.001706 | 0.001486 |
| test_to_chars_2_no_simd.test | RUN | 0.264450 | 1.715709 | 0.931437 | 0.001568 | 0.001658 | 0.001558 |
| test_to_chars_3.test | RUN | 0.180250 | 0.579064 | 0.666431 | 0.001599 | 0.001702 | 0.001568 |
| test_from_chars.test | RUN | 0.200053 | 0.836919 | 0.763844 | 0.001694 | 0.001663 | 0.001593 |
| test_from_chars_no_simd.test | RUN | 0.165639 | 0.673943 | 0.611838 | 0.001722 | 0.001660 | 0.001501 |
| test_from_chars_2.test | RUN | 0.192337 | 0.791653 | 0.734517 | 0.001515 | 0.001630 | 0.001552 |
| test_from_chars_2_no_simd.test | RUN | 0.161893 | 0.596055 | 0.606781 | 0.001500 | 0.001762 | 0.001673 |
| test_uuid_from_string.test | RUN | 0.226536 | 0.866269 | 0.885684 | 0.001521 | 0.001578 | 0.001602 |
| test_uuid_from_string_2.test | RUN | 0.199020 | 0.779782 | 0.769411 | 0.001680 | 0.002034 | 0.001947 |
| test_uuid_from_string_3.test | RUN | 0.202268 | 0.775274 | 0.759891 | 0.001549 | 0.001713 | 0.001568 |
| test_uuid_clock.test | RUN | 0.133406 | 0.328662 | 0.478476 | 0.001486 | 0.001724 | 0.001581 |
| test_nil_generator.test | RUN | 0.157679 | 0.389244 | 0.542855 | 0.001640 | 0.001745 | 0.001748 |
| test_string_generator.test | RUN | 0.199057 | 0.631704 | 0.761871 | 0.001750 | 0.001946 | 0.001748 |
| test_string_generator_2.test | RUN | 0.240840 | 0.890498 | 0.824471 | 0.001643 | 0.001638 | 0.001715 |
| test_random_generator.test | RUN | 0.330347 | 1.687025 | 1.239883 | 0.002454 | 0.002656 | 0.002563 |
| test_random_generator_2.test | RUN | 0.239409 | 0.672807 | 0.835011 | 0.001664 | 0.001727 | 0.001547 |
| test_name_generator.test | RUN | 0.210782 | 2.209998 | 0.907062 | 0.001344 | 0.001599 | 0.001724 |
| test_namespaces.test | RUN | 0.176078 | 0.485084 | 0.630762 | 0.001525 | 0.001749 | 0.001519 |
| test_name_generator_md5.test | RUN | 0.217217 | 1.051856 | 0.839892 | 0.001693 | 0.001790 | 0.001737 |
| test_name_generator_sha1.test | RUN | 0.209589 | 3.218871 | 0.885403 | 0.001707 | 0.001764 | 0.001672 |
| test_time_generator.test | RUN | 0.230047 | 0.674636 | 0.852480 | 0.001656 | 0.001888 | 0.001429 |
| test_time_generator_v1.test | RUN | 0.252550 | 0.711228 | 0.934945 | 0.002011 | 0.002185 | 0.002424 |
| test_time_generator_v1_2.test | RUN | 0.255354 | 0.693604 | 0.886599 | 0.001624 | 0.001994 | 0.002022 |
| test_time_generator_v1_3.test | RUN | 0.276940 | 0.723958 | 0.984094 | 0.003940 | 0.004710 | 0.003609 |
| test_time_generator_v6.test | RUN | 0.259363 | 0.735317 | 0.960319 | 0.001974 | 0.002353 | 0.001992 |
| test_time_generator_v6_2.test | RUN | 0.255436 | 0.684864 | 0.899699 | 0.001829 | 0.002128 | 0.002032 |
| test_time_generator_v6_3.test | RUN | 0.282218 | 0.730485 | 0.987838 | 0.004224 | 0.003931 | 0.004640 |
| test_time_generator_v7.test | RUN | 0.249971 | 0.720186 | 0.926646 | 0.001906 | 0.002134 | 0.001889 |
| test_time_generator_v7_2.test | RUN | 0.233581 | 0.632308 | 0.858272 | 0.001330 | 0.001834 | 0.001658 |
| test_time_generator_v7_3.test | RUN | 0.235944 | 0.820936 | 0.830010 | 0.002323 | 0.002517 | 0.002398 |
| test_serialization.test | RUN | 0.422217 | 1.224944 | 1.470670 | 0.001911 | 0.001782 | 0.001866 |
| test_tagging.test | RUN | 0.233292 | 0.781551 | 0.886404 | 0.001680 | 0.001554 | 0.001640 |
| test_uuid_class.test | RUN | 0.246060 | 0.702119 | 0.917304 | 0.001534 | 0.001668 | 0.001650 |
| test_uuid_in_map.test | RUN | 0.271965 | 0.792581 | 0.973325 | 0.001608 | 0.001821 | 0.001523 |
| test_hash.test | RUN | 0.266643 | 0.726463 | 0.918115 | 0.001577 | 0.001859 | 0.001686 |
| test_hash_value.test | RUN | 0.194377 | 0.490866 | 0.703568 | 0.004645 | 0.004825 | 0.004675 |
| test_std_unordered.test | RUN | 0.254218 | 0.815559 | 0.903456 | 0.001758 | 0.001893 | 0.001834 |
| test_boost_unordered.test | RUN | 0.352026 | 1.042308 | 1.160276 | 0.001693 | 0.001767 | 0.001712 |
| test_detail_md5.test | RUN | 0.173608 | 0.494017 | 0.681249 | 0.001498 | 0.001780 | 0.001456 |
| test_detail_sha1.test | RUN | 0.154813 | 0.649547 | 0.590975 | 0.010050 | 0.009027 | 0.008029 |
| test_detail_endian.test | RUN | 0.121424 | 0.367012 | 0.444870 | 0.001676 | 0.001516 | 0.001521 |
| test_detail_chacha20.test | RUN | 0.135672 | 0.460331 | 0.449748 | 0.001548 | 0.001622 | 0.001443 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.122998 | 0.268595 | 0.365039 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.123145 | 0.263798 | 0.379509 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.204903 | 0.518022 | 0.696517 | 0.001683 | 0.001788 | 0.001729 |
| test_bench_random.test | RUN | 0.231135 | 0.678019 | 0.855682 | 0.005635 | 0.005720 | 0.005569 |
| test_entropy_error.test | RUN | 0.116068 | 0.303870 | 0.400189 | 0.001611 | 0.001874 | 0.001656 |
| test_detail_random_provider.test | RUN | 0.222829 | 0.524027 | 0.773018 | 0.001720 | 0.001692 | 0.001307 |
| test_constants.test | RUN | 0.175303 | 0.482758 | 0.631399 | 0.001605 | 0.001648 | 0.001213 |
| test_uuid_cx.test | COMPILE | 0.103714 | 0.232562 | 0.326110 | — | — | — |
| test_uuid_cx2.test | RUN | 0.182600 | 0.543667 | 0.675570 | 0.001470 | 0.001679 | 0.001634 |
| test_uuid_cx3.test | RUN | 0.161268 | 0.426975 | 0.583758 | 0.001658 | 0.001392 | 0.001607 |
| test_uuid_cx3_no_simd.test | RUN | 0.156822 | 0.396027 | 0.541723 | 0.001783 | 0.001630 | 0.001527 |
| test_hash_value_cx.test | RUN | 0.159697 | 0.391600 | 0.562476 | 0.001614 | 0.001742 | 0.001593 |
| test_string_generator_cx.test | RUN | 0.176257 | 0.479725 | 0.599889 | 0.001699 | 0.001573 | 0.001794 |
| test_string_generator_cx2.test | RUN | 0.214290 | 0.577732 | 0.691306 | 0.001519 | 0.001705 | 0.001880 |
| test_constants_cx.test | RUN | 0.153139 | 0.332058 | 0.540394 | 0.001461 | 0.001745 | 0.001747 |
| test_from_chars_cx.test | RUN | 0.183894 | 0.640432 | 0.673959 | 0.001652 | 0.001838 | 0.001555 |
| test_from_chars_cx2.test | RUN | 0.187134 | 0.778604 | 0.722280 | 0.001596 | 0.001570 | 0.001781 |
| test_to_chars_cx.test | RUN | 0.195453 | 0.725382 | 0.797522 | 0.001653 | 0.001624 | 0.001247 |
| test_uuid_from_string_cx.test | RUN | 0.198406 | 0.721318 | 0.668494 | 0.001206 | 0.001324 | 0.001724 |
| quick.test | RUN | 0.228159 | 0.581159 | 0.766432 | 0.001217 | 0.001203 | 0.001282 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.993× | 0.998×, 0.988× | 0.998× |
| clang | 1.006× | 1.003×, 1.010× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001100s | 0.001122s | 0.001098s | byte equality observed |
| test_alignment.test | 10 | 0.001118s | 0.001121s | 0.001136s | byte equality observed |
| test_alignment_2.test | 10 | 0.001110s | 0.001123s | 0.001148s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001130s | 0.001132s | 0.001147s | byte equality observed |
| test_bench_random.test | 4 | 0.005123s | 0.005114s | 0.005136s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001201s | 0.001179s | 0.001184s | byte equality observed |
| test_comparison.test | 10 | 0.001166s | 0.001166s | 0.001165s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001157s | 0.001167s | 0.001172s | byte equality observed |
| test_constants.test | 10 | 0.001136s | 0.001124s | 0.001119s | byte equality observed |
| test_constants_cx.test | 10 | 0.001094s | 0.001124s | 0.001094s | byte equality observed |
| test_data.test | 10 | 0.001110s | 0.001150s | 0.001118s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001129s | 0.001141s | 0.001142s | byte equality observed |
| test_detail_endian.test | 10 | 0.001121s | 0.001109s | 0.001128s | byte equality observed |
| test_detail_md5.test | 10 | 0.001151s | 0.001134s | 0.001145s | byte equality observed |
| test_detail_random_provider.test | 9 | 0.001127s | 0.001108s | 0.001156s | byte equality observed |
| test_detail_sha1.test | 3 | 0.008670s | 0.008440s | 0.007521s | byte equality observed |
| test_entropy_error.test | 10 | 0.001110s | 0.001108s | 0.001121s | byte equality observed |
| test_from_chars.test | 10 | 0.001114s | 0.001075s | 0.001116s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001111s | 0.001102s | 0.001148s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001125s | 0.001122s | 0.001128s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001112s | 0.001108s | 0.001134s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001103s | 0.001138s | 0.001135s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001117s | 0.001111s | 0.001143s | byte equality observed |
| test_hash.test | 10 | 0.001143s | 0.001133s | 0.001149s | byte equality observed |
| test_hash_value.test | 5 | 0.004152s | 0.004118s | 0.004096s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001111s | 0.001109s | 0.001128s | byte equality observed |
| test_include1.test | 10 | 0.000513s | 0.000512s | 0.001095s | byte equality observed |
| test_io.test | 10 | 0.001185s | 0.001217s | 0.001191s | byte equality observed |
| test_io_2.test | 10 | 0.001257s | 0.001240s | 0.001278s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001257s | 0.001281s | 0.001296s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001195s | 0.001195s | 0.001229s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001126s | 0.001121s | 0.001144s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001158s | 0.001143s | 0.001132s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001149s | 0.001143s | 0.001158s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001157s | 0.001155s | 0.001156s | byte equality observed |
| test_namespaces.test | 10 | 0.001113s | 0.001110s | 0.001143s | byte equality observed |
| test_nil_generator.test | 10 | 0.001115s | 0.001126s | 0.001145s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001118s | 0.001132s | 0.001120s | byte equality observed |
| test_random_generator.test | 7 | 0.001976s | 0.001933s | 0.001958s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001149s | 0.001116s | 0.001124s | byte equality observed |
| test_serialization.test | 10 | 0.001234s | 0.001226s | 0.001265s | byte equality observed |
| test_std_unordered.test | 10 | 0.001200s | 0.001193s | 0.001209s | byte equality observed |
| test_string_generator.test | 10 | 0.001226s | 0.001238s | 0.001239s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001138s | 0.001134s | 0.001166s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001131s | 0.001121s | 0.001119s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001143s | 0.001136s | 0.001136s | byte equality observed |
| test_tagging.test | 10 | 0.001128s | 0.001132s | 0.001126s | byte equality observed |
| test_time_generator.test | 10 | 0.001151s | 0.001135s | 0.001128s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001550s | 0.001634s | 0.001672s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001389s | 0.001402s | 0.001420s | byte equality observed |
| test_time_generator_v1_3.test | 6 | 0.003509s | 0.003357s | 0.003571s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001556s | 0.001658s | 0.001711s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001407s | 0.001428s | 0.001447s | byte equality observed |
| test_time_generator_v6_3.test | 6 | 0.003548s | 0.003486s | 0.003667s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001380s | 0.001445s | 0.001449s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001204s | 0.001213s | 0.001209s | byte equality observed |
| test_time_generator_v7_3.test | 10 | 0.001815s | 0.001811s | 0.001806s | byte equality observed |
| test_to_chars.test | 10 | 0.001205s | 0.001176s | 0.001199s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001144s | 0.001145s | 0.001164s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001147s | 0.001163s | 0.001166s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001125s | 0.001136s | 0.001131s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001131s | 0.001150s | 0.001135s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001211s | 0.001185s | 0.001203s | byte equality observed |
| test_uuid.test | 10 | 0.001127s | 0.001140s | 0.001119s | byte equality observed |
| test_uuid_2.test | 10 | 0.001139s | 0.001110s | 0.001128s | byte equality observed |
| test_uuid_3.test | 10 | 0.001106s | 0.001128s | 0.001129s | byte equality observed |
| test_uuid_class.test | 10 | 0.001143s | 0.001138s | 0.001153s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001117s | 0.001120s | 0.001130s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001131s | 0.001142s | 0.001139s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001123s | 0.001126s | 0.001128s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001110s | 0.001115s | 0.001128s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001146s | 0.001134s | 0.001131s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001398s | 0.001388s | 0.001446s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001197s | 0.001201s | 0.001218s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001138s | 0.001143s | 0.001126s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001131s | 0.001137s | 0.001138s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001133s | 0.001123s | 0.001149s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/49475905390).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
