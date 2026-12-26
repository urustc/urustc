# libs/uuid/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| test_include1.test | RUN | 0.499091 | 1.129087 | 1.523895 | 0.000749 | 0.000768 | 0.001572 |
| test_uuid.test | RUN | 0.324478 | 0.939770 | 1.109413 | 0.001725 | 0.001763 | 0.001755 |
| test_uuid_no_simd.test | RUN | 0.304789 | 0.902743 | 0.992972 | 0.001730 | 0.001507 | 0.001633 |
| test_uuid_2.test | RUN | 0.219613 | 0.678347 | 0.715164 | 0.001612 | 0.001533 | 0.001635 |
| test_uuid_3.test | RUN | 0.176962 | 0.473723 | 0.578847 | 0.001678 | 0.001664 | 0.001640 |
| test_alignment.test | RUN | 0.169844 | 0.423818 | 0.511203 | 0.001664 | 0.001694 | 0.001698 |
| test_alignment_2.test | RUN | 0.167178 | 0.407657 | 0.511605 | 0.001580 | 0.001608 | 0.001496 |
| test_attribute_packed.test | RUN | 0.165484 | 0.426064 | 0.524479 | 0.001766 | 0.001743 | 0.001525 |
| test_pragma_pack.test | RUN | 0.165097 | 0.418653 | 0.525526 | 0.001702 | 0.001739 | 0.001634 |
| test_data.test | RUN | 0.200985 | 0.775368 | 0.750863 | 0.001729 | 0.001688 | 0.001714 |
| test_comparison.test | RUN | 0.280592 | 0.904683 | 1.001639 | 0.001820 | 0.001815 | 0.001469 |
| test_comparison_no_simd.test | RUN | 0.278597 | 1.023667 | 0.925311 | 0.001656 | 0.001597 | 0.001746 |
| test_io.test | RUN | 0.386944 | 1.515369 | 1.574785 | 0.001925 | 0.001908 | 0.001828 |
| test_io_no_simd.test | RUN | 0.372846 | 1.709597 | 1.481574 | 0.001672 | 0.001741 | 0.001801 |
| test_io_2.test | RUN | 0.192787 | 1.781300 | 1.100947 | 0.001778 | 0.001955 | 0.001838 |
| test_io_2_no_simd.test | RUN | 0.266841 | 1.685171 | 0.982861 | 0.001798 | 0.001791 | 0.001860 |
| test_to_chars.test | RUN | 0.260070 | 1.116783 | 1.018660 | 0.001775 | 0.001722 | 0.001770 |
| test_to_chars_no_simd.test | RUN | 0.258592 | 1.126174 | 0.973931 | 0.001606 | 0.001823 | 0.001834 |
| test_to_chars_2.test | RUN | 0.335074 | 2.041999 | 1.220134 | 0.001580 | 0.001590 | 0.001695 |
| test_to_chars_2_no_simd.test | RUN | 0.354522 | 2.211357 | 1.111203 | 0.001515 | 0.001680 | 0.001693 |
| test_to_chars_3.test | RUN | 0.211028 | 0.727087 | 0.707796 | 0.001814 | 0.001603 | 0.001615 |
| test_from_chars.test | RUN | 0.239709 | 1.049713 | 0.835672 | 0.001552 | 0.001478 | 0.001699 |
| test_from_chars_no_simd.test | RUN | 0.196633 | 0.831514 | 0.681773 | 0.001922 | 0.001780 | 0.001711 |
| test_from_chars_2.test | RUN | 0.231994 | 0.974594 | 0.797279 | 0.001634 | 0.001570 | 0.001674 |
| test_from_chars_2_no_simd.test | RUN | 0.188375 | 0.751155 | 0.663617 | 0.001487 | 0.001733 | 0.001522 |
| test_uuid_from_string.test | RUN | 0.269751 | 1.075632 | 0.977451 | 0.001698 | 0.001782 | 0.001660 |
| test_uuid_from_string_2.test | RUN | 0.248168 | 0.988834 | 0.838916 | 0.002086 | 0.001933 | 0.002122 |
| test_uuid_from_string_3.test | RUN | 0.250014 | 0.978866 | 0.865121 | 0.001606 | 0.001926 | 0.001808 |
| test_uuid_clock.test | RUN | 0.150305 | 0.395715 | 0.510171 | 0.001660 | 0.001774 | 0.001584 |
| test_nil_generator.test | RUN | 0.178471 | 0.474781 | 0.597438 | 0.001698 | 0.001713 | 0.001694 |
| test_string_generator.test | RUN | 0.228329 | 0.781194 | 0.814830 | 0.001514 | 0.001850 | 0.001839 |
| test_string_generator_2.test | RUN | 0.250187 | 1.105558 | 0.929202 | 0.001431 | 0.001519 | 0.001692 |
| test_random_generator.test | RUN | 0.394110 | 2.145821 | 1.406542 | 0.004090 | 0.004013 | 0.003989 |
| test_random_generator_2.test | RUN | 0.271563 | 0.808497 | 0.942544 | 0.001535 | 0.001816 | 0.001626 |
| test_name_generator.test | RUN | 0.261761 | 2.823084 | 1.034062 | 0.001544 | 0.001590 | 0.001681 |
| test_namespaces.test | RUN | 0.199669 | 0.583268 | 0.648908 | 0.001576 | 0.001786 | 0.001635 |
| test_name_generator_md5.test | RUN | 0.272573 | 1.317369 | 0.986984 | 0.001678 | 0.001835 | 0.001732 |
| test_name_generator_sha1.test | RUN | 0.263320 | 4.142410 | 0.976303 | 0.001925 | 0.001839 | 0.001663 |
| test_time_generator.test | RUN | 0.263321 | 0.816921 | 0.904830 | 0.001504 | 0.001712 | 0.001565 |
| test_time_generator_v1.test | RUN | 0.295572 | 0.822959 | 1.031774 | 0.001988 | 0.002286 | 0.002386 |
| test_time_generator_v1_2.test | RUN | 0.285717 | 0.836458 | 0.961280 | 0.002090 | 0.002139 | 0.002190 |
| test_time_generator_v1_3.test | RUN | 0.316254 | 0.887116 | 1.069117 | 0.004065 | 0.004758 | 0.005340 |
| test_time_generator_v6.test | RUN | 0.298240 | 0.894175 | 1.017470 | 0.002280 | 0.002271 | 0.002410 |
| test_time_generator_v6_2.test | RUN | 0.291407 | 0.846704 | 0.981076 | 0.001764 | 0.002118 | 0.002000 |
| test_time_generator_v6_3.test | RUN | 0.316363 | 0.886651 | 1.082955 | 0.005922 | 0.005596 | 0.006620 |
| test_time_generator_v7.test | RUN | 0.281269 | 0.896952 | 0.988612 | 0.001686 | 0.001936 | 0.001830 |
| test_time_generator_v7_2.test | RUN | 0.262334 | 0.780840 | 0.899968 | 0.001728 | 0.001745 | 0.001732 |
| test_time_generator_v7_3.test | RUN | 0.265932 | 1.001013 | 0.935624 | 0.002683 | 0.002931 | 0.002712 |
| test_serialization.test | RUN | 0.477506 | 1.526717 | 1.677081 | 0.001885 | 0.001734 | 0.001854 |
| test_tagging.test | RUN | 0.271805 | 0.966084 | 0.926027 | 0.001684 | 0.001554 | 0.001573 |
| test_uuid_class.test | RUN | 0.277940 | 0.848682 | 0.984265 | 0.001589 | 0.001544 | 0.001649 |
| test_uuid_in_map.test | RUN | 0.314741 | 0.989015 | 1.078551 | 0.001494 | 0.001708 | 0.001688 |
| test_hash.test | RUN | 0.301571 | 0.880357 | 0.979719 | 0.001668 | 0.001823 | 0.001682 |
| test_hash_value.test | RUN | 0.223168 | 0.606902 | 0.743451 | 0.005593 | 0.005431 | 0.005635 |
| test_std_unordered.test | RUN | 0.298823 | 1.009092 | 0.996199 | 0.001755 | 0.001710 | 0.001754 |
| test_boost_unordered.test | RUN | 0.421797 | 1.292912 | 1.295101 | 0.001580 | 0.001480 | 0.001758 |
| test_detail_md5.test | RUN | 0.194686 | 0.615610 | 0.730033 | 0.001750 | 0.001547 | 0.001707 |
| test_detail_sha1.test | RUN | 0.184231 | 0.659411 | 0.655482 | 0.011670 | 0.010417 | 0.009820 |
| test_detail_endian.test | RUN | 0.146429 | 0.321275 | 0.494073 | 0.001651 | 0.001308 | 0.001726 |
| test_detail_chacha20.test | RUN | 0.154861 | 0.554925 | 0.486861 | 0.001461 | 0.001463 | 0.001588 |
| random_provider_no_copy_ctor.test | COMPILE_FAIL | 0.136338 | 0.311490 | 0.381667 | — | — | — |
| random_provider_no_copy_assign.test | COMPILE_FAIL | 0.136144 | 0.310084 | 0.397566 | — | — | — |
| test_msvc_simd_bug981648.test | RUN | 0.221386 | 0.615788 | 0.713566 | 0.001674 | 0.001709 | 0.001716 |
| test_bench_random.test | RUN | 0.261403 | 0.822469 | 0.950065 | 0.013109 | 0.013183 | 0.012679 |
| test_entropy_error.test | RUN | 0.130188 | 0.367311 | 0.440315 | 0.001571 | 0.001658 | 0.001502 |
| test_detail_random_provider.test | RUN | 0.259824 | 0.633134 | 0.830410 | 0.001457 | 0.001738 | 0.001693 |
| test_constants.test | RUN | 0.204100 | 0.588072 | 0.679455 | 0.001459 | 0.001853 | 0.001403 |
| test_uuid_cx.test | COMPILE | 0.114538 | 0.274132 | 0.343115 | — | — | — |
| test_uuid_cx2.test | RUN | 0.214005 | 0.681625 | 0.741857 | 0.001533 | 0.001525 | 0.001694 |
| test_uuid_cx3.test | RUN | 0.190775 | 0.511675 | 0.652545 | 0.001503 | 0.001601 | 0.001551 |
| test_uuid_cx3_no_simd.test | RUN | 0.174909 | 0.492335 | 0.587370 | 0.001371 | 0.001500 | 0.001666 |
| test_hash_value_cx.test | RUN | 0.177269 | 0.468688 | 0.586336 | 0.001502 | 0.001741 | 0.001414 |
| test_string_generator_cx.test | RUN | 0.198323 | 0.589573 | 0.660173 | 0.001762 | 0.001613 | 0.001684 |
| test_string_generator_cx2.test | RUN | 0.265894 | 0.726598 | 0.773354 | 0.001642 | 0.001718 | 0.001693 |
| test_constants_cx.test | RUN | 0.168510 | 0.384382 | 0.549294 | 0.001699 | 0.001588 | 0.001580 |
| test_from_chars_cx.test | RUN | 0.224675 | 0.772388 | 0.730765 | 0.001575 | 0.001702 | 0.001671 |
| test_from_chars_cx2.test | RUN | 0.230395 | 0.984327 | 0.792634 | 0.001737 | 0.001811 | 0.001701 |
| test_to_chars_cx.test | RUN | 0.230840 | 0.900619 | 0.871832 | 0.001900 | 0.001751 | 0.001240 |
| test_uuid_from_string_cx.test | RUN | 0.244167 | 0.910043 | 0.725074 | 0.001219 | 0.001206 | 0.001702 |
| quick.test | RUN | 0.252239 | 0.646990 | 0.791893 | 0.001021 | 0.001251 | 0.001188 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.007× | 1.007×, 1.007× | 1.003× |
| clang | 0.999× | 0.998×, 0.999× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1361 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| quick.test | 10 | 0.001195s | 0.001192s | 0.001176s | byte equality observed |
| test_alignment.test | 10 | 0.001177s | 0.001186s | 0.001174s | byte equality observed |
| test_alignment_2.test | 10 | 0.001173s | 0.001204s | 0.001190s | byte equality observed |
| test_attribute_packed.test | 10 | 0.001170s | 0.001173s | 0.001141s | byte equality observed |
| test_bench_random.test | 2 | 0.012606s | 0.012661s | 0.012665s | native test oracle; output varies |
| test_boost_unordered.test | 10 | 0.001246s | 0.001238s | 0.001252s | byte equality observed |
| test_comparison.test | 10 | 0.001230s | 0.001190s | 0.001231s | byte equality observed |
| test_comparison_no_simd.test | 10 | 0.001232s | 0.001228s | 0.001226s | byte equality observed |
| test_constants.test | 10 | 0.001213s | 0.001202s | 0.001218s | byte equality observed |
| test_constants_cx.test | 10 | 0.001165s | 0.001162s | 0.001182s | byte equality observed |
| test_data.test | 10 | 0.001204s | 0.001178s | 0.001201s | byte equality observed |
| test_detail_chacha20.test | 10 | 0.001199s | 0.001210s | 0.001196s | byte equality observed |
| test_detail_endian.test | 10 | 0.001197s | 0.001211s | 0.001196s | byte equality observed |
| test_detail_md5.test | 10 | 0.001252s | 0.001232s | 0.001244s | byte equality observed |
| test_detail_random_provider.test | 10 | 0.001231s | 0.001237s | 0.001236s | byte equality observed |
| test_detail_sha1.test | 3 | 0.009489s | 0.009748s | 0.008714s | byte equality observed |
| test_entropy_error.test | 10 | 0.001209s | 0.001190s | 0.001208s | byte equality observed |
| test_from_chars.test | 10 | 0.001218s | 0.001203s | 0.001229s | byte equality observed |
| test_from_chars_2.test | 10 | 0.001200s | 0.001189s | 0.001212s | byte equality observed |
| test_from_chars_2_no_simd.test | 10 | 0.001201s | 0.001217s | 0.001235s | byte equality observed |
| test_from_chars_cx.test | 10 | 0.001221s | 0.001195s | 0.001197s | byte equality observed |
| test_from_chars_cx2.test | 10 | 0.001201s | 0.001202s | 0.001187s | byte equality observed |
| test_from_chars_no_simd.test | 10 | 0.001216s | 0.001203s | 0.001216s | byte equality observed |
| test_hash.test | 10 | 0.001223s | 0.001239s | 0.001186s | byte equality observed |
| test_hash_value.test | 5 | 0.005021s | 0.004913s | 0.004864s | byte equality observed |
| test_hash_value_cx.test | 10 | 0.001202s | 0.001213s | 0.001225s | byte equality observed |
| test_include1.test | 10 | 0.000548s | 0.000519s | 0.001181s | byte equality observed |
| test_io.test | 10 | 0.001308s | 0.001311s | 0.001250s | byte equality observed |
| test_io_2.test | 10 | 0.001365s | 0.001339s | 0.001332s | byte equality observed |
| test_io_2_no_simd.test | 10 | 0.001357s | 0.001392s | 0.001367s | byte equality observed |
| test_io_no_simd.test | 10 | 0.001289s | 0.001295s | 0.001295s | byte equality observed |
| test_msvc_simd_bug981648.test | 10 | 0.001212s | 0.001212s | 0.001197s | native test oracle; output varies |
| test_name_generator.test | 10 | 0.001241s | 0.001237s | 0.001238s | byte equality observed |
| test_name_generator_md5.test | 10 | 0.001249s | 0.001218s | 0.001249s | byte equality observed |
| test_name_generator_sha1.test | 10 | 0.001264s | 0.001251s | 0.001249s | byte equality observed |
| test_namespaces.test | 10 | 0.001198s | 0.001189s | 0.001187s | byte equality observed |
| test_nil_generator.test | 10 | 0.001177s | 0.001175s | 0.001181s | byte equality observed |
| test_pragma_pack.test | 10 | 0.001191s | 0.001156s | 0.001183s | byte equality observed |
| test_random_generator.test | 6 | 0.003462s | 0.003508s | 0.003461s | native test oracle; output varies |
| test_random_generator_2.test | 10 | 0.001220s | 0.001209s | 0.001194s | byte equality observed |
| test_serialization.test | 10 | 0.001322s | 0.001326s | 0.001313s | byte equality observed |
| test_std_unordered.test | 10 | 0.001316s | 0.001277s | 0.001288s | byte equality observed |
| test_string_generator.test | 10 | 0.001328s | 0.001335s | 0.001327s | byte equality observed |
| test_string_generator_2.test | 10 | 0.001242s | 0.001248s | 0.001208s | byte equality observed |
| test_string_generator_cx.test | 10 | 0.001224s | 0.001227s | 0.001211s | byte equality observed |
| test_string_generator_cx2.test | 10 | 0.001211s | 0.001207s | 0.001192s | byte equality observed |
| test_tagging.test | 10 | 0.001229s | 0.001219s | 0.001205s | byte equality observed |
| test_time_generator.test | 10 | 0.001240s | 0.001224s | 0.001253s | byte equality observed |
| test_time_generator_v1.test | 10 | 0.001767s | 0.001807s | 0.001862s | byte equality observed |
| test_time_generator_v1_2.test | 10 | 0.001547s | 0.001558s | 0.001556s | byte equality observed |
| test_time_generator_v1_3.test | 4 | 0.004416s | 0.004857s | 0.004679s | byte equality observed |
| test_time_generator_v6.test | 10 | 0.001736s | 0.001802s | 0.001858s | byte equality observed |
| test_time_generator_v6_2.test | 10 | 0.001544s | 0.001554s | 0.001526s | byte equality observed |
| test_time_generator_v6_3.test | 4 | 0.004459s | 0.004717s | 0.004485s | byte equality observed |
| test_time_generator_v7.test | 10 | 0.001530s | 0.001530s | 0.001536s | byte equality observed |
| test_time_generator_v7_2.test | 10 | 0.001288s | 0.001268s | 0.001279s | byte equality observed |
| test_time_generator_v7_3.test | 7 | 0.002353s | 0.002385s | 0.002363s | byte equality observed |
| test_to_chars.test | 10 | 0.001277s | 0.001280s | 0.001285s | byte equality observed |
| test_to_chars_2.test | 10 | 0.001246s | 0.001212s | 0.001236s | byte equality observed |
| test_to_chars_2_no_simd.test | 10 | 0.001235s | 0.001214s | 0.001240s | byte equality observed |
| test_to_chars_3.test | 10 | 0.001218s | 0.001213s | 0.001200s | byte equality observed |
| test_to_chars_cx.test | 10 | 0.001213s | 0.001224s | 0.001188s | byte equality observed |
| test_to_chars_no_simd.test | 10 | 0.001266s | 0.001298s | 0.001293s | byte equality observed |
| test_uuid.test | 10 | 0.001190s | 0.001186s | 0.001196s | byte equality observed |
| test_uuid_2.test | 10 | 0.001218s | 0.001241s | 0.001199s | byte equality observed |
| test_uuid_3.test | 10 | 0.001200s | 0.001201s | 0.001189s | byte equality observed |
| test_uuid_class.test | 10 | 0.001223s | 0.001240s | 0.001233s | byte equality observed |
| test_uuid_clock.test | 10 | 0.001207s | 0.001196s | 0.001193s | byte equality observed |
| test_uuid_cx2.test | 10 | 0.001224s | 0.001245s | 0.001183s | byte equality observed |
| test_uuid_cx3.test | 10 | 0.001197s | 0.001214s | 0.001176s | byte equality observed |
| test_uuid_cx3_no_simd.test | 10 | 0.001200s | 0.001201s | 0.001196s | byte equality observed |
| test_uuid_from_string.test | 10 | 0.001219s | 0.001211s | 0.001232s | byte equality observed |
| test_uuid_from_string_2.test | 10 | 0.001520s | 0.001515s | 0.001551s | byte equality observed |
| test_uuid_from_string_3.test | 10 | 0.001323s | 0.001295s | 0.001312s | byte equality observed |
| test_uuid_from_string_cx.test | 10 | 0.001223s | 0.001213s | 0.001181s | byte equality observed |
| test_uuid_in_map.test | 10 | 0.001218s | 0.001218s | 0.001223s | byte equality observed |
| test_uuid_no_simd.test | 10 | 0.001206s | 0.001207s | 0.001208s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51965126388).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
