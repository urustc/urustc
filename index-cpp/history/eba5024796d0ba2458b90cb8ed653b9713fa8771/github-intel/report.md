# index-cpp benchmarks

Compiler checkout: `eba5024796d0ba2458b90cb8ed653b9713fa8771` · CPU: Intel(R) Xeon(R) 6975P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.091× | 1.080× |
| Compile CPU | 6.421× | 5.135× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 597,512 | 305,426 | 235,130 |
| gcc | 540,112 | 280,921 | 486,126 |
| clang | 513,720 | 264,561 | 318,596 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.833 | 0.730 | 0.833 | 0.876× | 0.999× | — |
| Base64::Encode | 0.915 | 1.002 | 0.786 | 1.094× | 0.860× | — |
| Binarytrees::Arena | 1.759 | 1.660 | 1.809 | 0.922× | 1.011× | gcc, clang |
| Binarytrees::Obj | 0.841 | 0.784 | 1.012 | 0.929× | 1.194× | clang |
| Brainfuck::Array | 1.570 | 1.649 | 1.695 | 1.048× | 1.084× | — |
| Brainfuck::Recursion | 1.135 | 1.200 | 1.419 | 1.059× | 1.251× | clang |
| CLBG::Fannkuchredux | 0.858 | 0.960 | 0.831 | 1.110× | 0.967× | — |
| CLBG::Mandelbrot | 0.979 | 0.977 | 0.970 | 0.997× | 0.990× | — |
| CLBG::Nbody | 0.657 | 0.623 | 0.634 | 0.947× | 0.964× | — |
| CLBG::Spectralnorm | 0.897 | 0.936 | 1.315 | 1.043× | 1.466× | — |
| CSV::Parse | 0.793 | 0.778 | 0.921 | 0.982× | 1.162× | gcc |
| Calculator::Ast | 0.762 | 0.750 | 0.744 | 0.979× | 0.978× | clang |
| Calculator::Interpreter | 1.103 | 1.113 | 1.129 | 0.993× | 1.014× | clang |
| Compress::ArithDecode | 0.922 | 1.010 | 1.490 | 1.095× | 1.615× | — |
| Compress::ArithEncode | 1.015 | 0.995 | 1.072 | 0.980× | 1.056× | — |
| Compress::BWTDecode | 1.300 | 1.304 | 1.302 | 1.000× | 1.002× | — |
| Compress::BWTEncode | 0.780 | 0.777 | 0.919 | 0.994× | 1.175× | — |
| Compress::HuffDecode | 0.476 | 0.721 | 0.389 | 1.513× | 0.812× | — |
| Compress::HuffEncode | 0.835 | 0.927 | 0.829 | 1.106× | 0.995× | — |
| Compress::LZWDecode | 0.563 | 0.579 | 0.549 | 1.017× | 0.977× | — |
| Compress::LZWEncode | 0.958 | 0.944 | 0.950 | 0.986× | 0.992× | — |
| Distance::Jaro | 1.143 | 1.186 | 1.202 | 1.039× | 1.051× | — |
| Distance::NGram | 1.169 | 1.186 | 1.126 | 1.015× | 0.963× | — |
| Etc::CacheSimulation | 0.806 | 0.786 | 0.806 | 0.975× | 0.999× | — |
| Etc::GameOfLife | 1.091 | 1.219 | 1.140 | 1.067× | 0.983× | gcc |
| Etc::LogParser | 0.456 | 1.181 | 0.439 | 2.567× | 0.962× | gcc |
| Etc::NeuralNet | 0.784 | 0.727 | 0.708 | 0.928× | 0.902× | — |
| Etc::Sieve | 2.419 | 3.191 | 2.428 | 1.303× | 0.990× | — |
| Etc::TextRaytracer | 0.633 | 0.631 | 0.826 | 0.998× | 1.304× | — |
| Etc::Words | 0.923 | 0.891 | 0.905 | 0.970× | 0.979× | — |
| Graph::AStar | 0.780 | 0.922 | 0.758 | 1.186× | 0.966× | clang |
| Graph::BFS | 0.605 | 0.609 | 0.603 | 0.996× | 0.993× | clang |
| Graph::DFS | 0.817 | 0.779 | 0.783 | 0.956× | 0.962× | clang |
| Hash::CRC32 | 0.213 | 0.715 | 1.003 | 3.357× | 4.709× | — |
| Hash::SHA256 | 0.334 | 0.913 | 0.778 | 2.734× | 2.332× | — |
| Json::Generate | 0.851 | 0.864 | 0.856 | 1.017× | 1.004× | — |
| Json::ParseDom | 1.007 | 0.980 | 0.978 | 0.975× | 0.965× | — |
| Json::ParseMapping | 0.959 | 0.933 | 0.931 | 0.974× | 0.965× | — |
| Matmul::Single | 0.758 | 0.760 | 0.762 | 1.000× | 1.007× | — |
| Matmul::T16 | 1.663 | 1.665 | 1.667 | 0.996× | 1.005× | — |
| Matmul::T4 | 0.782 | 0.778 | 0.778 | 0.996× | 0.998× | — |
| Matmul::T8 | 0.855 | 0.845 | 0.851 | 0.994× | 0.991× | gcc |
| Maze::AStar | 0.848 | 0.839 | 0.820 | 0.974× | 0.966× | clang |
| Maze::BFS | 0.710 | 0.712 | 0.733 | 0.998× | 1.033× | clang |
| Maze::Generator | 0.868 | 0.952 | 0.952 | 1.111× | 1.089× | clang |
| Sort::Merge | 0.733 | 1.055 | 0.847 | 1.437× | 1.155× | — |
| Sort::Quick | 1.097 | 1.143 | 1.121 | 1.042× | 1.021× | — |
| Sort::Self | 1.184 | 1.082 | 1.098 | 0.913× | 0.927× | — |
| Template::Parse | 1.099 | 1.078 | 1.087 | 0.963× | 0.988× | gcc |
| Template::Regex | 0.972 | 0.962 | 1.098 | 0.986× | 1.122× | — |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.016×.
Compile clang A/A CPU ratio: 0.994×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.16.1 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51600828495)
