# index-cpp benchmarks

Compiler checkout: `e37f23a84bda9bf303ca9a628720869e79cecc42` · CPU: AMD EPYC 9V45 96-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.049× | 1.051× |
| Compile CPU | 6.610× | 5.228× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 597,512 | 305,426 | 235,118 |
| gcc | 540,112 | 280,921 | 485,998 |
| clang | 513,720 | 264,561 | 319,644 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.843 | 0.669 | 0.713 | 0.795× | 0.836× | — |
| Base64::Encode | 0.907 | 0.855 | 0.674 | 0.953× | 0.740× | — |
| Binarytrees::Arena | 1.601 | 1.619 | 1.676 | 0.993× | 1.033× | gcc |
| Binarytrees::Obj | 0.704 | 0.643 | 0.770 | 0.905× | 1.084× | — |
| Brainfuck::Array | 1.051 | 1.386 | 1.268 | 1.315× | 1.253× | clang |
| Brainfuck::Recursion | 0.865 | 0.737 | 0.867 | 0.827× | 0.984× | gcc |
| CLBG::Fannkuchredux | 0.778 | 0.768 | 0.802 | 1.031× | 1.028× | gcc, clang |
| CLBG::Mandelbrot | 0.859 | 0.855 | 0.866 | 0.979× | 1.008× | — |
| CLBG::Nbody | 0.644 | 0.646 | 0.635 | 1.009× | 0.978× | — |
| CLBG::Spectralnorm | 0.663 | 0.731 | 1.038 | 1.099× | 1.548× | gcc |
| CSV::Parse | 0.606 | 0.588 | 0.648 | 0.971× | 1.074× | gcc |
| Calculator::Ast | 0.587 | 0.599 | 0.584 | 1.011× | 0.989× | gcc, clang |
| Calculator::Interpreter | 0.762 | 0.714 | 0.788 | 0.939× | 1.022× | — |
| Compress::ArithDecode | 0.677 | 0.663 | 1.216 | 0.990× | 1.791× | gcc |
| Compress::ArithEncode | 0.783 | 0.764 | 0.786 | 0.974× | 0.976× | gcc |
| Compress::BWTDecode | 0.422 | 0.407 | 0.418 | 0.974× | 0.960× | — |
| Compress::BWTEncode | 0.607 | 0.619 | 0.719 | 1.022× | 1.175× | — |
| Compress::HuffDecode | 0.292 | 0.376 | 0.262 | 1.303× | 0.882× | gcc |
| Compress::HuffEncode | 0.565 | 0.507 | 0.688 | 0.895× | 1.199× | — |
| Compress::LZWDecode | 0.401 | 0.411 | 0.396 | 1.022× | 0.978× | gcc |
| Compress::LZWEncode | 0.740 | 0.724 | 0.728 | 0.984× | 0.975× | gcc |
| Distance::Jaro | 0.911 | 0.899 | 0.892 | 0.988× | 0.973× | gcc |
| Distance::NGram | 0.891 | 0.869 | 0.861 | 0.975× | 0.948× | gcc |
| Etc::CacheSimulation | 0.633 | 0.584 | 0.636 | 0.905× | 0.994× | — |
| Etc::GameOfLife | 0.851 | 0.583 | 0.649 | 0.689× | 0.770× | clang |
| Etc::LogParser | 0.303 | 0.854 | 0.280 | 2.814× | 0.938× | clang |
| Etc::NeuralNet | 0.704 | 0.605 | 0.631 | 0.891× | 0.906× | clang |
| Etc::Sieve | 0.914 | 1.265 | 0.857 | 1.395× | 0.929× | — |
| Etc::TextRaytracer | 0.597 | 0.579 | 0.737 | 0.956× | 1.217× | — |
| Etc::Words | 0.728 | 0.689 | 0.751 | 0.966× | 1.018× | gcc |
| Graph::AStar | 0.916 | 1.064 | 0.927 | 1.161× | 1.001× | — |
| Graph::BFS | 1.200 | 1.301 | 1.093 | 1.090× | 0.873× | — |
| Graph::DFS | 1.175 | 1.067 | 1.131 | 0.910× | 0.962× | — |
| Hash::CRC32 | 0.209 | 0.579 | 0.662 | 2.765× | 3.113× | — |
| Hash::SHA256 | 0.464 | 0.907 | 0.929 | 1.942× | 1.974× | — |
| Json::Generate | 0.665 | 0.653 | 0.675 | 0.980× | 1.017× | — |
| Json::ParseDom | 0.766 | 0.740 | 0.758 | 0.973× | 0.975× | — |
| Json::ParseMapping | 0.728 | 0.707 | 0.719 | 0.967× | 0.983× | — |
| Matmul::Single | 0.626 | 0.622 | 0.633 | 0.968× | 1.002× | gcc |
| Matmul::T16 | 1.281 | 1.298 | 1.309 | 1.000× | 1.026× | — |
| Matmul::T4 | 0.632 | 0.627 | 0.628 | 0.999× | 0.989× | — |
| Matmul::T8 | 0.655 | 0.651 | 0.681 | 0.973× | 1.036× | — |
| Maze::AStar | 1.078 | 1.030 | 1.071 | 0.963× | 1.027× | gcc, clang |
| Maze::BFS | 0.922 | 0.903 | 0.866 | 0.971× | 0.943× | clang |
| Maze::Generator | 1.163 | 1.144 | 1.161 | 0.988× | 1.007× | — |
| Sort::Merge | 0.630 | 0.927 | 0.685 | 1.467× | 1.073× | — |
| Sort::Quick | 1.072 | 1.019 | 1.076 | 0.957× | 0.977× | — |
| Sort::Self | 1.042 | 0.978 | 1.014 | 0.961× | 0.938× | clang |
| Template::Parse | 0.657 | 0.645 | 0.702 | 0.938× | 1.045× | gcc |
| Template::Regex | 0.728 | 0.747 | 0.829 | 1.028× | 1.148× | clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.001×.
Compile clang A/A CPU ratio: 1.006×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.17.0 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51965126388)
