# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.474996 | 1.400491 | 1.541612 | — | — | — |
| largest_int.test | COMPILE | 0.177152 | 0.378763 | 0.535196 | — | — | — |
| msvc_is_class.test | COMPILE | 0.020290 | 0.048806 | 0.056143 | — | — | — |
| template_arity.test | COMPILE | 0.175078 | 0.375549 | 0.524136 | — | — | — |
| is_seq.test | COMPILE | 0.005582 | 0.017722 | 0.031840 | — | — | — |
| token_equal.test | COMPILE | 0.005594 | 0.017558 | 0.032226 | — | — | — |
| advance.test | COMPILE | 0.186514 | 0.432349 | 0.635848 | — | — | — |
| always.test | COMPILE | 0.192181 | 0.448819 | 0.635029 | — | — | — |
| apply.test | COMPILE | 0.211055 | 0.439589 | 0.661313 | — | — | — |
| apply_wrap.test | COMPILE | 0.176719 | 0.386051 | 0.585636 | — | — | — |
| arithmetic.test | COMPILE | 0.193818 | 0.455832 | 0.617188 | — | — | — |
| as_sequence.test | COMPILE | 0.206903 | 0.494311 | 0.689709 | — | — | — |
| assert.test | COMPILE | 0.046956 | 0.094785 | 0.119348 | — | — | — |
| at.test | COMPILE | 0.205850 | 0.473916 | 0.687334 | — | — | — |
| back.test | COMPILE | 0.195583 | 0.457493 | 0.653169 | — | — | — |
| bind.test | COMPILE | 0.192550 | 0.434391 | 0.643552 | — | — | — |
| bitwise.test | COMPILE | 0.194870 | 0.445621 | 0.632273 | — | — | — |
| bool.test | RUN | 0.175675 | 0.386466 | 0.573688 | 0.001651 | 0.001993 | 0.001954 |
| comparison.test | COMPILE | 0.190649 | 0.435643 | 0.607143 | — | — | — |
| contains.test | COMPILE | 0.230156 | 0.534278 | 0.738446 | — | — | — |
| copy.test | COMPILE | 0.270693 | 0.649966 | 0.915172 | — | — | — |
| copy_if.test | COMPILE | 0.243893 | 0.565354 | 0.837808 | — | — | — |
| count.test | COMPILE | 0.232710 | 0.533862 | 0.748695 | — | — | — |
| count_if.test | COMPILE | 0.245985 | 0.556628 | 0.805799 | — | — | — |
| deque.test | COMPILE | 0.236848 | 0.552406 | 0.774397 | — | — | — |
| distance.test | COMPILE | 0.215236 | 0.486473 | 0.702007 | — | — | — |
| empty.test | COMPILE | 0.189846 | 0.438356 | 0.624912 | — | — | — |
| equal.test | COMPILE | 0.223364 | 0.513472 | 0.742263 | — | — | — |
| erase.test | COMPILE | 0.254391 | 0.604126 | 0.860092 | — | — | — |
| erase_range.test | COMPILE | 0.241299 | 0.558552 | 0.785481 | — | — | — |
| eval_if.test | COMPILE | 0.178085 | 0.411600 | 0.616867 | — | — | — |
| filter_view.test | COMPILE | 0.239534 | 0.570650 | 0.802349 | — | — | — |
| find.test | COMPILE | 0.235980 | 0.539995 | 0.785271 | — | — | — |
| find_if.test | COMPILE | 0.237086 | 0.546764 | 0.798120 | — | — | — |
| fold.test | COMPILE | 0.249655 | 0.589173 | 0.846498 | — | — | — |
| for_each.test | RUN | 0.367420 | 0.824021 | 1.306415 | 0.001751 | 0.001881 | 0.002006 |
| front.test | COMPILE | 0.200479 | 0.456424 | 0.663469 | — | — | — |
| get_tag_def.test | COMPILE | 0.175424 | 0.400692 | 0.588797 | — | — | — |
| has_xxx.test | COMPILE | 0.197372 | 0.435567 | 0.660583 | — | — | — |
| identity.test | COMPILE | 0.195173 | 0.442843 | 0.670078 | — | — | — |
| if.test | COMPILE | 0.176567 | 0.398831 | 0.613393 | — | — | — |
| index_of.test | COMPILE | 0.223697 | 0.518434 | 0.736133 | — | — | — |
| inherit.test | COMPILE | 0.182881 | 0.428468 | 0.619566 | — | — | — |
| insert.test | COMPILE | 0.256417 | 0.604829 | 0.853029 | — | — | — |
| insert_range.test | COMPILE | 0.355318 | 0.815243 | 1.257486 | — | — | — |
| int.test | RUN | 0.197256 | 0.456418 | 0.636352 | 0.001876 | 0.001834 | 0.001580 |
| char.test | RUN | 0.187020 | 0.449331 | 0.646069 | 0.001700 | 0.001904 | 0.001866 |
| char_unsigned.test | RUN | 0.190860 | 0.453916 | 0.625342 | 0.001975 | 0.002101 | 0.001816 |
| integral_c.test | RUN | 0.211180 | 0.568447 | 0.775488 | 0.001692 | 0.001702 | 0.001706 |
| integral_c_unsigned.test | RUN | 0.209656 | 0.573427 | 0.801066 | 0.001742 | 0.001677 | 0.001642 |
| is_placeholder.test | COMPILE | 0.178286 | 0.390264 | 0.542040 | — | — | — |
| is_sequence.test | COMPILE | 0.218779 | 0.491920 | 0.711991 | — | — | — |
| iterator_tags.test | COMPILE | 0.180017 | 0.430137 | 0.615211 | — | — | — |
| joint_view.test | COMPILE | 0.245997 | 0.546543 | 0.798313 | — | — | — |
| lambda.test | COMPILE | 0.223531 | 0.503618 | 0.751572 | — | — | — |
| lambda_args.test | COMPILE | 0.215334 | 0.479211 | 0.742050 | — | — | — |
| list.test | COMPILE | 0.222813 | 0.526301 | 0.744194 | — | — | — |
| list_c.test | COMPILE | 0.219371 | 0.503898 | 0.763529 | — | — | — |
| logical.test | COMPILE | 0.182308 | 0.397819 | 0.612520 | — | — | — |
| lower_bound.test | COMPILE | 0.225681 | 0.502088 | 0.730997 | — | — | — |
| map.test | COMPILE | 0.269432 | 0.645788 | 0.922552 | — | — | — |
| max_element.test | COMPILE | 0.213651 | 0.488350 | 0.713961 | — | — | — |
| min_max.test | COMPILE | 0.183510 | 0.431032 | 0.641526 | — | — | — |
| multiset.test | COMPILE | 0.231564 | 0.562987 | 0.782467 | — | — | — |
| next.test | COMPILE | 0.179005 | 0.396861 | 0.593065 | — | — | — |
| no_has_xxx.test | COMPILE | 0.192400 | 0.432003 | 0.645720 | — | — | — |
| numeric_ops.test | COMPILE | 0.207864 | 0.497937 | 0.712575 | — | — | — |
| pair_view.test | COMPILE | 0.241806 | 0.555142 | 0.766494 | — | — | — |
| partition.test | COMPILE | 0.259024 | 0.607191 | 0.876867 | — | — | — |
| pop_front.test | COMPILE | 0.212270 | 0.513021 | 0.704044 | — | — | — |
| push_back.test | COMPILE | 0.180630 | 0.427268 | 0.619503 | — | — | — |
| push_front.test | COMPILE | 0.214731 | 0.490641 | 0.701046 | — | — | — |
| quote.test | COMPILE | 0.180131 | 0.400237 | 0.591522 | — | — | — |
| range_c.test | COMPILE | 0.222349 | 0.537828 | 0.752128 | — | — | — |
| remove.test | COMPILE | 0.234849 | 0.558589 | 0.776385 | — | — | — |
| remove_if.test | COMPILE | 0.240638 | 0.577529 | 0.815948 | — | — | — |
| replace.test | COMPILE | 0.259909 | 0.608944 | 0.856416 | — | — | — |
| replace_if.test | COMPILE | 0.262634 | 0.638048 | 0.872880 | — | — | — |
| reverse.test | COMPILE | 0.252800 | 0.590936 | 0.825371 | — | — | — |
| same_as.test | COMPILE | 0.195205 | 0.448193 | 0.628809 | — | — | — |
| set.test | COMPILE | 0.330379 | 0.818891 | 1.227283 | — | — | — |
| set_c.test | COMPILE | 0.246812 | 0.573259 | 0.839899 | — | — | — |
| single_view.test | COMPILE | 0.222487 | 0.513299 | 0.732247 | — | — | — |
| size.test | COMPILE | 0.215049 | 0.499441 | 0.702334 | — | — | — |
| size_t.test | RUN | 0.187963 | 0.443520 | 0.644057 | 0.001743 | 0.002086 | 0.001930 |
| sizeof.test | COMPILE | 0.174587 | 0.386205 | 0.562326 | — | — | — |
| sort.test | COMPILE | 0.275951 | 0.658560 | 0.900682 | — | — | — |
| stable_partition.test | COMPILE | 0.266777 | 0.608647 | 0.836305 | — | — | — |
| transform.test | COMPILE | 0.273190 | 0.660433 | 0.949795 | — | — | — |
| transform_view.test | COMPILE | 0.225694 | 0.516588 | 0.743136 | — | — | — |
| unique.test | COMPILE | 0.238768 | 0.562429 | 0.783488 | — | — | — |
| unpack_args.test | COMPILE | 0.226244 | 0.517413 | 0.725601 | — | — | — |
| upper_bound.test | COMPILE | 0.232924 | 0.506644 | 0.745990 | — | — | — |
| vector.test | COMPILE | 0.254525 | 0.608066 | 0.861263 | — | — | — |
| vector_c.test | COMPILE | 0.229013 | 0.525162 | 0.770293 | — | — | — |
| zip_view.test | COMPILE | 0.320966 | 0.767918 | 1.045635 | — | — | — |
| string.test | RUN | 0.453423 | 1.374601 | 1.406676 | 0.001601 | 0.001346 | 0.001259 |
| issue_69.test | RUN | 0.022580 | 0.060887 | 0.066572 | 0.000835 | 0.000834 | 0.001868 |
| issue_84.test | RUN | 0.055539 | 0.112006 | 0.125254 | 0.000627 | 0.000719 | 0.001314 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.003× | 1.000×, 1.006× | 1.015× |
| clang | 1.106× | 1.120×, 1.091× | 1.015× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1359 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001236s | 0.001223s | 0.001216s | byte equality observed |
| char.test | 10 | 0.001244s | 0.001184s | 0.001187s | byte equality observed |
| char_unsigned.test | 10 | 0.001168s | 0.001201s | 0.001211s | byte equality observed |
| for_each.test | 10 | 0.001206s | 0.001213s | 0.001237s | byte equality observed |
| int.test | 10 | 0.001169s | 0.001206s | 0.001231s | byte equality observed |
| integral_c.test | 10 | 0.001213s | 0.001244s | 0.001232s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001208s | 0.001209s | 0.001160s | byte equality observed |
| issue_69.test | 10 | 0.000572s | 0.000587s | 0.001194s | byte equality observed |
| issue_84.test | 10 | 0.000587s | 0.000572s | 0.001257s | byte equality observed |
| size_t.test | 10 | 0.001231s | 0.001272s | 0.001188s | byte equality observed |
| string.test | 10 | 0.001196s | 0.001239s | 0.001202s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51600828495).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
