# libs/proto/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| calculator.test | RUN | 0.583189 | 1.366146 | 1.694921 | 0.002839 | 0.003113 | 0.003066 |
| constrained_ops.test | RUN | 0.633832 | 1.436346 | 1.881505 | 0.003067 | 0.003055 | 0.003122 |
| cpp-next_bug.test | RUN | 0.665902 | 1.597032 | 1.935085 | 0.002876 | 0.003105 | 0.003063 |
| deep_copy.test | RUN | 0.547816 | 1.365168 | 1.695491 | 0.002847 | 0.002999 | 0.002806 |
| display_expr.test | RUN | 0.657735 | 1.695951 | 1.932481 | 0.003259 | 0.002932 | 0.003212 |
| deduce_domain.test | RUN | 0.532142 | 1.214147 | 1.541618 | 0.003006 | 0.002913 | 0.002968 |
| env_var.test | RUN | 0.713865 | 2.958633 | 2.441468 | 0.003828 | 0.003806 | 0.003993 |
| examples.test | RUN | 0.679129 | 1.855039 | 2.272213 | 0.002899 | 0.002970 | 0.002960 |
| external_transforms.test | RUN | 0.654465 | 1.627630 | 2.045017 | 0.003176 | 0.002796 | 0.002783 |
| lambda.test | RUN | 0.645589 | 1.644023 | 2.044411 | 0.002846 | 0.003193 | 0.003127 |
| make_expr.test | RUN | 0.650443 | 2.663437 | 2.194015 | 0.003986 | 0.004318 | 0.004113 |
| matches.test | RUN | 0.582948 | 1.383300 | 1.794870 | 0.003094 | 0.003035 | 0.003117 |
| flatten.test | RUN | 1.049856 | 3.905006 | 4.383594 | 0.003366 | 0.003290 | 0.003336 |
| switch.test | RUN | 0.565246 | 1.396961 | 1.670089 | 0.003276 | 0.003050 | 0.003201 |
| toy_spirit.test | RUN | 0.635082 | 1.692888 | 2.122306 | 0.003102 | 0.003229 | 0.003198 |
| toy_spirit2.test | RUN | 0.695052 | 1.848412 | 2.346305 | 0.003157 | 0.003139 | 0.003011 |
| make.test | RUN | 0.542922 | 1.724970 | 1.662932 | 0.003603 | 0.003445 | 0.003578 |
| mem_ptr.test | RUN | 0.710130 | 2.801007 | 2.407172 | 0.002993 | 0.003994 | 0.003718 |
| mpl.test | RUN | 0.633423 | 1.491097 | 1.834573 | 0.002718 | 0.003090 | 0.002931 |
| noinvoke.test | RUN | 0.534564 | 1.187119 | 1.523662 | 0.002973 | 0.003215 | 0.003166 |
| pack_expansion.test | RUN | 0.588317 | 1.798175 | 1.845313 | 0.002491 | 0.002453 | 0.002403 |
| protect.test | RUN | 0.480227 | 1.264717 | 1.216779 | 0.002499 | 0.002376 | 0.002606 |
| bug2407.test | COMPILE | 0.447794 | 0.812927 | 1.070715 | — | — | — |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.986× | 0.984×, 0.989× | 0.999× |
| clang | 0.987×† | 0.990×, 0.983× | 1.076× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1363 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| calculator.test | 10 | 0.001718s | 0.001699s | 0.001708s | byte equality observed |
| constrained_ops.test | 10 | 0.001753s | 0.001712s | 0.001683s | byte equality observed |
| cpp-next_bug.test | 10 | 0.001694s | 0.001691s | 0.001708s | byte equality observed |
| deduce_domain.test | 10 | 0.001701s | 0.001697s | 0.001653s | byte equality observed |
| deep_copy.test | 10 | 0.001743s | 0.001734s | 0.001669s | byte equality observed |
| display_expr.test | 9 | 0.001694s | 0.001678s | 0.001677s | byte equality observed |
| env_var.test | 9 | 0.002052s | 0.002037s | 0.002043s | byte equality observed |
| examples.test | 10 | 0.001713s | 0.001694s | 0.001685s | byte equality observed |
| external_transforms.test | 10 | 0.001722s | 0.001747s | 0.001701s | byte equality observed |
| flatten.test | 10 | 0.001800s | 0.001770s | 0.001768s | byte equality observed |
| lambda.test | 10 | 0.001715s | 0.001690s | 0.001686s | byte equality observed |
| make.test | 10 | 0.001901s | 0.001892s | 0.001919s | byte equality observed |
| make_expr.test | 9 | 0.002215s | 0.002135s | 0.002173s | byte equality observed |
| matches.test | 10 | 0.001698s | 0.001688s | 0.001704s | byte equality observed |
| mem_ptr.test | 8 | 0.002028s | 0.002041s | 0.002040s | byte equality observed |
| mpl.test | 10 | 0.001715s | 0.001733s | 0.001701s | byte equality observed |
| noinvoke.test | 10 | 0.001704s | 0.001690s | 0.001664s | byte equality observed |
| pack_expansion.test | 10 | 0.001785s | 0.001730s | 0.001754s | byte equality observed |
| protect.test | 9 | 0.001770s | 0.001789s | 0.001730s | byte equality observed |
| switch.test | 10 | 0.001709s | 0.001665s | 0.001693s | byte equality observed |
| toy_spirit.test | 9 | 0.001740s | 0.001676s | 0.001683s | byte equality observed |
| toy_spirit2.test | 10 | 0.001710s | 0.001675s | 0.001723s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/50920364835).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
