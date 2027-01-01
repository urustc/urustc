# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.438621 | 1.073844 | 1.173091 | 0.002780 | 0.002909 | 0.002973 |
| constrained_ops.test | RUN | 0.605117 | 1.163174 | 1.351283 | 0.002971 | 0.002890 | 0.002694 |
| cpp-next_bug.test | RUN | 0.619701 | 1.214681 | 1.363161 | 0.002563 | 0.002652 | 0.002703 |
| deep_copy.test | RUN | 0.538258 | 1.067571 | 1.152024 | 0.002787 | 0.002700 | 0.002369 |
| display_expr.test | RUN | 0.508429 | 1.331179 | 1.419416 | 0.002875 | 0.002834 | 0.002225 |
| deduce_domain.test | RUN | 0.407359 | 0.929893 | 1.059037 | 0.002747 | 0.002653 | 0.002570 |
| env_var.test | RUN | 0.549206 | 2.283712 | 1.694281 | 0.003204 | 0.003231 | 0.003370 |
| examples.test | RUN | 0.524418 | 1.467829 | 1.569979 | 0.002776 | 0.002719 | 0.002785 |
| external_transforms.test | RUN | 0.500832 | 1.269678 | 1.396292 | 0.002835 | 0.002646 | 0.002516 |
| lambda.test | RUN | 0.484873 | 1.288703 | 1.412797 | 0.002610 | 0.002814 | 0.002576 |
| make_expr.test | RUN | 0.509706 | 2.134048 | 1.518099 | 0.003595 | 0.003823 | 0.004443 |
| matches.test | RUN | 0.443983 | 1.060495 | 1.214632 | 0.002993 | 0.002784 | 0.002714 |
| flatten.test | RUN | 0.827544 | 3.101301 | 3.053214 | 0.002994 | 0.002936 | 0.002679 |
| switch.test | RUN | 0.429596 | 1.127142 | 1.170409 | 0.003089 | 0.002803 | 0.002692 |
| toy_spirit.test | RUN | 0.507651 | 1.375385 | 1.483724 | 0.002929 | 0.002829 | 0.002789 |
| toy_spirit2.test | RUN | 0.525456 | 1.452534 | 1.583259 | 0.002752 | 0.002962 | 0.002461 |
| make.test | RUN | 0.422581 | 1.369730 | 1.143246 | 0.003325 | 0.003320 | 0.003273 |
| mem_ptr.test | RUN | 0.563499 | 2.224143 | 1.723991 | 0.003146 | 0.003544 | 0.003491 |
| mpl.test | RUN | 0.499447 | 1.122227 | 1.299028 | 0.002822 | 0.002934 | 0.002562 |
| noinvoke.test | RUN | 0.438635 | 0.952069 | 1.067611 | 0.002591 | 0.002885 | 0.002828 |
| pack_expansion.test | RUN | 0.494159 | 1.305608 | 1.397141 | 0.002470 | 0.002353 | 0.002730 |
| protect.test | RUN | 0.401522 | 1.018799 | 0.849395 | 0.002287 | 0.002318 | 0.002036 |
| bug2407.test | COMPILE | 0.368384 | 0.697537 | 0.631713 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.047× | 1.044×, 1.050× | 0.994× |
| clang | 0.984×† | 1.016×, 0.953× | 1.022× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 7 | 0.001669s | 0.001730s | 0.001524s | byte equality observed |
| constrained_ops.test | 8 | 0.001602s | 0.001664s | 0.001511s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001587s | 0.001639s | 0.001501s | byte equality observed |
| deduce_domain.test | 9 | 0.001573s | 0.001651s | 0.001479s | byte equality observed |
| deep_copy.test | 10 | 0.001580s | 0.001680s | 0.001468s | byte equality observed |
| display_expr.test | 10 | 0.001589s | 0.001660s | 0.001496s | byte equality observed |
| env_var.test | 10 | 0.001897s | 0.002052s | 0.001831s | byte equality observed |
| examples.test | 9 | 0.001594s | 0.001745s | 0.001524s | byte equality observed |
| external_transforms.test | 10 | 0.001605s | 0.001772s | 0.001524s | byte equality observed |
| flatten.test | 10 | 0.001694s | 0.001832s | 0.001627s | byte equality observed |
| lambda.test | 10 | 0.001617s | 0.001695s | 0.001490s | byte equality observed |
| make.test | 10 | 0.001769s | 0.001849s | 0.001693s | byte equality observed |
| make_expr.test | 7 | 0.002041s | 0.002161s | 0.001920s | byte equality observed |
| matches.test | 9 | 0.001566s | 0.001651s | 0.001486s | byte equality observed |
| mem_ptr.test | 5 | 0.001893s | 0.002040s | 0.001790s | byte equality observed |
| mpl.test | 5 | 0.001567s | 0.001747s | 0.001503s | byte equality observed |
| noinvoke.test | 6 | 0.001604s | 0.001660s | 0.001487s | byte equality observed |
| pack_expansion.test | 6 | 0.001634s | 0.001734s | 0.001525s | byte equality observed |
| protect.test | 5 | 0.001658s | 0.001745s | 0.001534s | byte equality observed |
| switch.test | 5 | 0.001566s | 0.001711s | 0.001508s | byte equality observed |
| toy_spirit.test | 5 | 0.001579s | 0.001703s | 0.001537s | byte equality observed |
| toy_spirit2.test | 6 | 0.001573s | 0.001704s | 0.001516s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/53194760150).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
