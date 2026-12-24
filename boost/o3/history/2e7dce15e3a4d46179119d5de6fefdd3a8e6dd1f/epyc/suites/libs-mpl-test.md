# libs/mpl/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| increased_arity.test | COMPILE | 0.441360 | 1.280450 | 1.316605 | — | — | — |
| largest_int.test | COMPILE | 0.162375 | 0.367678 | 0.488736 | — | — | — |
| msvc_is_class.test | COMPILE | 0.019618 | 0.045890 | 0.050820 | — | — | — |
| template_arity.test | COMPILE | 0.161298 | 0.358358 | 0.482234 | — | — | — |
| is_seq.test | COMPILE | 0.006033 | 0.017491 | 0.031638 | — | — | — |
| token_equal.test | COMPILE | 0.006044 | 0.016969 | 0.033989 | — | — | — |
| advance.test | COMPILE | 0.180242 | 0.400648 | 0.528491 | — | — | — |
| always.test | COMPILE | 0.181977 | 0.395397 | 0.544395 | — | — | — |
| apply.test | COMPILE | 0.192449 | 0.438470 | 0.582978 | — | — | — |
| apply_wrap.test | COMPILE | 0.172283 | 0.369262 | 0.475462 | — | — | — |
| arithmetic.test | COMPILE | 0.183993 | 0.417474 | 0.550529 | — | — | — |
| as_sequence.test | COMPILE | 0.200749 | 0.451667 | 0.605084 | — | — | — |
| assert.test | COMPILE | 0.047160 | 0.088880 | 0.109940 | — | — | — |
| at.test | COMPILE | 0.191597 | 0.444059 | 0.601506 | — | — | — |
| back.test | COMPILE | 0.183927 | 0.429391 | 0.576932 | — | — | — |
| bind.test | COMPILE | 0.178190 | 0.411485 | 0.545158 | — | — | — |
| bitwise.test | COMPILE | 0.182301 | 0.415723 | 0.563676 | — | — | — |
| bool.test | RUN | 0.165524 | 0.360286 | 0.515002 | 0.001800 | 0.002010 | 0.002066 |
| comparison.test | COMPILE | 0.181444 | 0.409579 | 0.563291 | — | — | — |
| contains.test | COMPILE | 0.212005 | 0.498047 | 0.646713 | — | — | — |
| copy.test | COMPILE | 0.256178 | 0.602730 | 0.791675 | — | — | — |
| copy_if.test | COMPILE | 0.225108 | 0.527800 | 0.699273 | — | — | — |
| count.test | COMPILE | 0.216468 | 0.494782 | 0.679010 | — | — | — |
| count_if.test | COMPILE | 0.229494 | 0.524606 | 0.691886 | — | — | — |
| deque.test | COMPILE | 0.218491 | 0.518241 | 0.663448 | — | — | — |
| distance.test | COMPILE | 0.204293 | 0.466476 | 0.616832 | — | — | — |
| empty.test | COMPILE | 0.176049 | 0.415854 | 0.556938 | — | — | — |
| equal.test | COMPILE | 0.213312 | 0.458482 | 0.624094 | — | — | — |
| erase.test | COMPILE | 0.235098 | 0.551638 | 0.728699 | — | — | — |
| erase_range.test | COMPILE | 0.222757 | 0.525452 | 0.689822 | — | — | — |
| eval_if.test | COMPILE | 0.168443 | 0.377401 | 0.513258 | — | — | — |
| filter_view.test | COMPILE | 0.223763 | 0.522920 | 0.681826 | — | — | — |
| find.test | COMPILE | 0.216799 | 0.491957 | 0.661628 | — | — | — |
| find_if.test | COMPILE | 0.224964 | 0.524774 | 0.678545 | — | — | — |
| fold.test | COMPILE | 0.233549 | 0.536907 | 0.723651 | — | — | — |
| for_each.test | RUN | 0.339846 | 0.784290 | 1.096642 | 0.002062 | 0.001790 | 0.002193 |
| front.test | COMPILE | 0.186985 | 0.421014 | 0.577108 | — | — | — |
| get_tag_def.test | COMPILE | 0.171328 | 0.372485 | 0.489299 | — | — | — |
| has_xxx.test | COMPILE | 0.176460 | 0.403146 | 0.549821 | — | — | — |
| identity.test | COMPILE | 0.184511 | 0.416892 | 0.542003 | — | — | — |
| if.test | COMPILE | 0.168821 | 0.379425 | 0.465893 | — | — | — |
| index_of.test | COMPILE | 0.205974 | 0.486845 | 0.635686 | — | — | — |
| inherit.test | COMPILE | 0.171865 | 0.388495 | 0.505277 | — | — | — |
| insert.test | COMPILE | 0.239694 | 0.564817 | 0.746458 | — | — | — |
| insert_range.test | COMPILE | 0.322939 | 0.768865 | 1.067940 | — | — | — |
| int.test | RUN | 0.174201 | 0.410295 | 0.566103 | 0.001835 | 0.001819 | 0.001870 |
| char.test | RUN | 0.174514 | 0.420937 | 0.548771 | 0.001974 | 0.001998 | 0.002174 |
| char_unsigned.test | RUN | 0.177110 | 0.427687 | 0.525267 | 0.002103 | 0.002124 | 0.002066 |
| integral_c.test | RUN | 0.195541 | 0.530077 | 0.688271 | 0.001902 | 0.001988 | 0.001561 |
| integral_c_unsigned.test | RUN | 0.194945 | 0.527393 | 0.679921 | 0.001944 | 0.001968 | 0.001755 |
| is_placeholder.test | COMPILE | 0.169409 | 0.372275 | 0.462301 | — | — | — |
| is_sequence.test | COMPILE | 0.206593 | 0.455436 | 0.604531 | — | — | — |
| iterator_tags.test | COMPILE | 0.172736 | 0.379538 | 0.511905 | — | — | — |
| joint_view.test | COMPILE | 0.220210 | 0.515343 | 0.693793 | — | — | — |
| lambda.test | COMPILE | 0.207832 | 0.466744 | 0.646911 | — | — | — |
| lambda_args.test | COMPILE | 0.196643 | 0.453974 | 0.635208 | — | — | — |
| list.test | COMPILE | 0.203126 | 0.475696 | 0.635166 | — | — | — |
| list_c.test | COMPILE | 0.204479 | 0.456530 | 0.651697 | — | — | — |
| logical.test | COMPILE | 0.169134 | 0.369821 | 0.522448 | — | — | — |
| lower_bound.test | COMPILE | 0.213033 | 0.488099 | 0.624241 | — | — | — |
| map.test | COMPILE | 0.245202 | 0.601249 | 0.788152 | — | — | — |
| max_element.test | COMPILE | 0.202832 | 0.444271 | 0.612774 | — | — | — |
| min_max.test | COMPILE | 0.174176 | 0.405778 | 0.536880 | — | — | — |
| multiset.test | COMPILE | 0.219144 | 0.516846 | 0.665270 | — | — | — |
| next.test | COMPILE | 0.167247 | 0.367061 | 0.493958 | — | — | — |
| no_has_xxx.test | COMPILE | 0.177895 | 0.396563 | 0.555067 | — | — | — |
| numeric_ops.test | COMPILE | 0.194143 | 0.461450 | 0.606043 | — | — | — |
| pair_view.test | COMPILE | 0.226410 | 0.512934 | 0.667243 | — | — | — |
| partition.test | COMPILE | 0.243934 | 0.566482 | 0.743057 | — | — | — |
| pop_front.test | COMPILE | 0.200454 | 0.463097 | 0.614510 | — | — | — |
| push_back.test | COMPILE | 0.172909 | 0.395004 | 0.532733 | — | — | — |
| push_front.test | COMPILE | 0.205261 | 0.458223 | 0.601278 | — | — | — |
| quote.test | COMPILE | 0.171836 | 0.366646 | 0.498840 | — | — | — |
| range_c.test | COMPILE | 0.212408 | 0.489031 | 0.639349 | — | — | — |
| remove.test | COMPILE | 0.223422 | 0.515742 | 0.661031 | — | — | — |
| remove_if.test | COMPILE | 0.230538 | 0.528206 | 0.683056 | — | — | — |
| replace.test | COMPILE | 0.242165 | 0.570103 | 0.742460 | — | — | — |
| replace_if.test | COMPILE | 0.252587 | 0.592726 | 0.772868 | — | — | — |
| reverse.test | COMPILE | 0.235929 | 0.547151 | 0.696455 | — | — | — |
| same_as.test | COMPILE | 0.188446 | 0.405146 | 0.533744 | — | — | — |
| set.test | COMPILE | 0.317952 | 0.761200 | 1.050977 | — | — | — |
| set_c.test | COMPILE | 0.228904 | 0.519127 | 0.715237 | — | — | — |
| single_view.test | COMPILE | 0.212899 | 0.494389 | 0.612167 | — | — | — |
| size.test | COMPILE | 0.203273 | 0.460371 | 0.598017 | — | — | — |
| size_t.test | RUN | 0.179162 | 0.411034 | 0.547027 | 0.001824 | 0.002017 | 0.001962 |
| sizeof.test | COMPILE | 0.167014 | 0.362955 | 0.473301 | — | — | — |
| sort.test | COMPILE | 0.264029 | 0.611218 | 0.786329 | — | — | — |
| stable_partition.test | COMPILE | 0.247166 | 0.570848 | 0.714351 | — | — | — |
| transform.test | COMPILE | 0.257921 | 0.612306 | 0.803863 | — | — | — |
| transform_view.test | COMPILE | 0.209422 | 0.492007 | 0.633554 | — | — | — |
| unique.test | COMPILE | 0.220607 | 0.513585 | 0.657500 | — | — | — |
| unpack_args.test | COMPILE | 0.207363 | 0.481080 | 0.619056 | — | — | — |
| upper_bound.test | COMPILE | 0.211232 | 0.481300 | 0.627213 | — | — | — |
| vector.test | COMPILE | 0.239548 | 0.579782 | 0.740773 | — | — | — |
| vector_c.test | COMPILE | 0.214040 | 0.471610 | 0.660426 | — | — | — |
| zip_view.test | COMPILE | 0.293248 | 0.732420 | 0.889456 | — | — | — |
| string.test | RUN | 0.433457 | 1.424058 | 1.305303 | 0.001578 | 0.001549 | 0.001454 |
| issue_69.test | RUN | 0.022132 | 0.071412 | 0.062246 | 0.000731 | 0.000746 | 0.002010 |
| issue_84.test | RUN | 0.050247 | 0.119442 | 0.114502 | 0.000689 | 0.000705 | 0.001530 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 0.990× | 0.999×, 0.981× | 1.005× |
| clang | 1.093× | 1.099×, 1.088× | 1.010× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| bool.test | 10 | 0.001283s | 0.001274s | 0.001304s | byte equality observed |
| char.test | 10 | 0.001262s | 0.001247s | 0.001294s | byte equality observed |
| char_unsigned.test | 10 | 0.001291s | 0.001254s | 0.001298s | byte equality observed |
| for_each.test | 10 | 0.001307s | 0.001253s | 0.001288s | byte equality observed |
| int.test | 10 | 0.001267s | 0.001229s | 0.001276s | byte equality observed |
| integral_c.test | 10 | 0.001264s | 0.001263s | 0.001302s | byte equality observed |
| integral_c_unsigned.test | 10 | 0.001291s | 0.001274s | 0.001289s | byte equality observed |
| issue_69.test | 10 | 0.000624s | 0.000619s | 0.001246s | byte equality observed |
| issue_84.test | 10 | 0.000606s | 0.000588s | 0.001245s | byte equality observed |
| size_t.test | 10 | 0.001304s | 0.001265s | 0.001256s | byte equality observed |
| string.test | 10 | 0.001256s | 0.001271s | 0.001270s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/51576787642).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
