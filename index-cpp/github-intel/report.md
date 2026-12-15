# index-cpp benchmarks

Compiler checkout: `78fa4725f9475ce43cbd307f43c1eb7885dc605e` · CPU: Intel(R) Xeon(R) 6975P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.092× | 1.090× |
| Compile CPU | 6.671× | 5.348× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 620,648 | 322,354 | 234,454 |
| gcc | 540,112 | 280,921 | 486,104 |
| clang | 513,720 | 264,561 | 319,484 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.970 | 0.738 | 0.840 | 0.751× | 0.870× | — |
| Base64::Encode | 0.908 | 1.006 | 0.792 | 1.108× | 0.873× | — |
| Binarytrees::Arena | 1.950 | 2.007 | 2.123 | 1.050× | 1.076× | clang |
| Binarytrees::Obj | 1.032 | 0.923 | 1.206 | 0.921× | 1.117× | clang |
| Brainfuck::Array | 1.523 | 1.655 | 1.708 | 1.087× | 1.124× | — |
| Brainfuck::Recursion | 1.131 | 1.200 | 1.429 | 1.074× | 1.258× | — |
| CLBG::Fannkuchredux | 0.885 | 0.966 | 0.835 | 1.106× | 0.942× | — |
| CLBG::Mandelbrot | 0.948 | 0.982 | 0.973 | 1.037× | 1.029× | — |
| CLBG::Nbody | 0.661 | 0.625 | 0.637 | 0.946× | 0.963× | — |
| CLBG::Spectralnorm | 0.901 | 0.941 | 1.321 | 1.044× | 1.467× | — |
| CSV::Parse | 0.870 | 0.782 | 0.923 | 0.898× | 1.060× | — |
| Calculator::Ast | 0.839 | 0.840 | 0.819 | 0.978× | 0.980× | clang |
| Calculator::Interpreter | 1.382 | 1.322 | 1.309 | 0.918× | 1.032× | clang |
| Compress::ArithDecode | 0.898 | 1.015 | 1.498 | 1.131× | 1.669× | — |
| Compress::ArithEncode | 1.014 | 1.002 | 1.079 | 0.989× | 1.065× | — |
| Compress::BWTDecode | 1.308 | 1.309 | 1.310 | 0.999× | 1.002× | — |
| Compress::BWTEncode | 0.757 | 0.781 | 0.925 | 1.028× | 1.214× | — |
| Compress::HuffDecode | 0.435 | 0.734 | 0.391 | 1.683× | 0.903× | — |
| Compress::HuffEncode | 0.821 | 0.925 | 0.835 | 1.107× | 1.017× | — |
| Compress::LZWDecode | 0.571 | 0.573 | 0.552 | 0.995× | 0.964× | — |
| Compress::LZWEncode | 0.974 | 0.952 | 0.961 | 0.976× | 0.987× | — |
| Distance::Jaro | 1.161 | 1.191 | 1.208 | 1.026× | 1.042× | — |
| Distance::NGram | 1.176 | 1.190 | 1.131 | 1.010× | 0.962× | — |
| Etc::CacheSimulation | 0.831 | 0.802 | 0.817 | 0.964× | 0.981× | — |
| Etc::GameOfLife | 1.103 | 1.114 | 1.095 | 1.011× | 0.988× | — |
| Etc::LogParser | 0.398 | 1.200 | 0.441 | 2.991× | 1.109× | gcc |
| Etc::NeuralNet | 0.784 | 0.729 | 0.710 | 0.928× | 0.904× | — |
| Etc::Sieve | 2.420 | 3.124 | 2.390 | 1.290× | 0.987× | — |
| Etc::TextRaytracer | 0.651 | 0.635 | 0.829 | 0.978× | 1.274× | — |
| Etc::Words | 0.936 | 0.897 | 0.911 | 0.960× | 0.972× | — |
| Graph::AStar | 1.051 | 1.224 | 1.069 | 1.165× | 1.015× | clang |
| Graph::BFS | 0.902 | 0.933 | 0.910 | 0.989× | 0.930× | clang |
| Graph::DFS | 1.044 | 1.018 | 1.025 | 0.972× | 0.967× | clang |
| Hash::CRC32 | 0.245 | 0.718 | 1.007 | 2.933× | 4.110× | — |
| Hash::SHA256 | 0.337 | 0.917 | 0.782 | 2.726× | 2.327× | — |
| Json::Generate | 0.861 | 0.865 | 0.861 | 1.006× | 1.000× | — |
| Json::ParseDom | 1.023 | 0.978 | 0.972 | 0.958× | 0.948× | — |
| Json::ParseMapping | 0.966 | 0.931 | 0.926 | 0.961× | 0.956× | — |
| Matmul::Single | 0.760 | 0.764 | 0.764 | 1.003× | 1.007× | — |
| Matmul::T16 | 1.625 | 1.627 | 1.619 | 0.996× | 0.998× | — |
| Matmul::T4 | 0.782 | 0.782 | 0.779 | 1.004× | 0.993× | — |
| Matmul::T8 | 0.836 | 0.831 | 0.836 | 0.999× | 0.994× | — |
| Maze::AStar | 1.418 | 1.502 | 1.256 | 0.928× | 1.131× | clang |
| Maze::BFS | 0.732 | 0.741 | 0.760 | 1.005× | 1.063× | clang |
| Maze::Generator | 1.393 | 1.869 | 1.755 | 1.184× | 1.352× | gcc, clang |
| Sort::Merge | 0.726 | 1.059 | 0.849 | 1.457× | 1.171× | — |
| Sort::Quick | 1.117 | 1.151 | 1.127 | 1.029× | 1.010× | — |
| Sort::Self | 1.173 | 1.087 | 1.104 | 0.926× | 0.941× | — |
| Template::Parse | 1.063 | 1.054 | 1.103 | 0.995× | 1.032× | clang |
| Template::Regex | 0.927 | 0.960 | 1.100 | 1.040× | 1.190× | clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.014×.
Compile clang A/A CPU ratio: 0.998×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.14.5 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/49605817601)
