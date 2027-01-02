# index-cpp benchmarks

Compiler checkout: `8b8e6589a3fe8eaead29fdce0417304328537a32` · CPU: AMD EPYC 9V45 96-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.063× | 1.059× |
| Compile CPU | 6.453× | 5.004× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,138 | 235,032 |
| gcc | 540,112 | 280,921 | 486,008 |
| clang | 513,720 | 264,561 | 319,292 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.895 | 0.726 | 0.728 | 0.807× | 0.821× | gcc, clang |
| Base64::Encode | 0.964 | 0.906 | 0.704 | 0.929× | 0.725× | clang |
| Binarytrees::Arena | 1.680 | 1.706 | 1.720 | 1.014× | 1.006× | gcc, clang |
| Binarytrees::Obj | 0.728 | 0.667 | 0.784 | 0.903× | 1.138× | clang |
| Brainfuck::Array | 1.057 | 1.488 | 1.300 | 1.391× | 1.234× | gcc |
| Brainfuck::Recursion | 0.909 | 0.788 | 0.891 | 0.874× | 0.994× | — |
| CLBG::Fannkuchredux | 0.800 | 0.814 | 0.841 | 1.008× | 1.069× | — |
| CLBG::Mandelbrot | 0.911 | 0.897 | 0.920 | 0.976× | 1.017× | — |
| CLBG::Nbody | 0.663 | 0.667 | 0.665 | 0.993× | 1.018× | — |
| CLBG::Spectralnorm | 0.698 | 0.759 | 1.075 | 1.088× | 1.566× | gcc |
| CSV::Parse | 0.704 | 0.629 | 0.664 | 0.896× | 0.976× | — |
| Calculator::Ast | 0.616 | 0.635 | 0.607 | 1.030× | 0.984× | — |
| Calculator::Interpreter | 0.804 | 0.766 | 0.919 | 0.972× | 1.100× | clang |
| Compress::ArithDecode | 0.716 | 0.708 | 1.273 | 0.986× | 1.798× | — |
| Compress::ArithEncode | 0.812 | 0.818 | 0.817 | 1.012× | 1.009× | gcc |
| Compress::BWTDecode | 0.443 | 0.439 | 0.437 | 0.991× | 0.983× | clang |
| Compress::BWTEncode | 0.645 | 0.653 | 0.762 | 1.005× | 1.181× | gcc |
| Compress::HuffDecode | 0.307 | 0.404 | 0.274 | 1.305× | 0.895× | — |
| Compress::HuffEncode | 0.558 | 0.538 | 0.722 | 0.973× | 1.292× | gcc |
| Compress::LZWDecode | 0.425 | 0.438 | 0.416 | 1.029× | 0.953× | clang |
| Compress::LZWEncode | 0.787 | 0.778 | 0.766 | 0.994× | 0.988× | — |
| Distance::Jaro | 0.964 | 0.960 | 0.928 | 0.995× | 0.978× | — |
| Distance::NGram | 0.938 | 0.921 | 0.913 | 0.985× | 0.956× | clang |
| Etc::CacheSimulation | 0.671 | 0.642 | 0.665 | 0.966× | 0.993× | gcc |
| Etc::GameOfLife | 0.941 | 0.640 | 0.744 | 0.711× | 0.739× | gcc, clang |
| Etc::LogParser | 0.309 | 0.922 | 0.298 | 2.893× | 0.979× | gcc, clang |
| Etc::NeuralNet | 0.723 | 0.639 | 0.646 | 0.891× | 0.890× | gcc |
| Etc::Sieve | 0.957 | 1.337 | 0.888 | 1.389× | 0.931× | — |
| Etc::TextRaytracer | 0.633 | 0.611 | 0.760 | 0.951× | 1.223× | gcc |
| Etc::Words | 0.774 | 0.741 | 0.787 | 0.946× | 1.043× | — |
| Graph::AStar | 0.974 | 1.127 | 0.944 | 1.170× | 0.960× | — |
| Graph::BFS | 1.062 | 1.280 | 1.210 | 1.243× | 1.043× | clang |
| Graph::DFS | 1.149 | 1.067 | 1.177 | 0.945× | 0.980× | clang |
| Hash::CRC32 | 0.222 | 0.615 | 0.677 | 2.729× | 3.099× | — |
| Hash::SHA256 | 0.490 | 0.968 | 0.961 | 1.974× | 1.966× | clang |
| Json::Generate | 0.692 | 0.718 | 0.702 | 1.008× | 1.023× | — |
| Json::ParseDom | 0.804 | 0.787 | 0.786 | 0.969× | 0.997× | — |
| Json::ParseMapping | 0.768 | 0.747 | 0.744 | 0.974× | 0.987× | gcc, clang |
| Matmul::Single | 0.662 | 0.662 | 0.659 | 0.997× | 0.991× | — |
| Matmul::T16 | 1.338 | 1.322 | 1.356 | 0.990× | 1.025× | — |
| Matmul::T4 | 0.663 | 0.661 | 0.664 | 0.985× | 0.993× | — |
| Matmul::T8 | 0.688 | 0.693 | 0.712 | 1.005× | 1.047× | gcc |
| Maze::AStar | 1.097 | 0.988 | 1.317 | 0.964× | 1.011× | gcc, clang |
| Maze::BFS | 0.833 | 0.803 | 1.079 | 1.024× | 0.962× | gcc, clang |
| Maze::Generator | 1.232 | 1.193 | 1.298 | 0.969× | 0.989× | clang |
| Sort::Merge | 0.671 | 0.987 | 0.711 | 1.461× | 1.074× | gcc |
| Sort::Quick | 1.123 | 1.095 | 1.118 | 0.986× | 0.999× | gcc |
| Sort::Self | 1.115 | 1.077 | 1.010 | 0.949× | 0.932× | gcc, clang |
| Template::Parse | 0.706 | 0.713 | 0.996 | 1.017× | 0.990× | clang |
| Template::Regex | 0.734 | 0.809 | 0.998 | 1.047× | 1.177× | clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.016×.
Compile clang A/A CPU ratio: 1.016×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.19.1 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53243962393)
