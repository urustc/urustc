# index-cpp benchmarks

Compiler checkout: `18b59250a409f95841f5ea0e9d02cf73e816c902` · CPU: AMD EPYC 9V45 96-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.049× | 1.046× |
| Compile CPU | 6.627× | 5.146× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 597,512 | 305,426 | 235,152 |
| gcc | 540,112 | 280,921 | 486,064 |
| clang | 513,720 | 264,561 | 319,240 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.851 | 0.684 | 0.703 | 0.790× | 0.823× | — |
| Base64::Encode | 0.916 | 0.869 | 0.668 | 0.954× | 0.734× | — |
| Binarytrees::Arena | 1.593 | 1.619 | 1.619 | 0.996× | 1.016× | clang |
| Binarytrees::Obj | 0.698 | 0.647 | 0.737 | 0.913× | 1.064× | clang |
| Brainfuck::Array | 1.009 | 1.392 | 1.227 | 1.329× | 1.222× | clang |
| Brainfuck::Recursion | 0.861 | 0.714 | 0.847 | 0.828× | 0.987× | — |
| CLBG::Fannkuchredux | 0.773 | 0.807 | 0.803 | 1.015× | 1.040× | — |
| CLBG::Mandelbrot | 0.863 | 0.862 | 0.867 | 1.000× | 1.013× | — |
| CLBG::Nbody | 0.626 | 0.646 | 0.629 | 1.008× | 1.006× | — |
| CLBG::Spectralnorm | 0.659 | 0.734 | 1.013 | 1.060× | 1.538× | gcc |
| CSV::Parse | 0.604 | 0.603 | 0.637 | 0.997× | 1.028× | clang |
| Calculator::Ast | 0.581 | 0.611 | 0.581 | 1.036× | 0.997× | — |
| Calculator::Interpreter | 0.772 | 0.724 | 0.786 | 0.952× | 1.027× | gcc, clang |
| Compress::ArithDecode | 0.678 | 0.678 | 1.212 | 0.986× | 1.792× | — |
| Compress::ArithEncode | 0.789 | 0.776 | 0.788 | 0.955× | 0.998× | — |
| Compress::BWTDecode | 0.419 | 0.415 | 0.416 | 0.960× | 0.995× | gcc |
| Compress::BWTEncode | 0.607 | 0.612 | 0.722 | 1.023× | 1.201× | gcc, clang |
| Compress::HuffDecode | 0.293 | 0.386 | 0.259 | 1.306× | 0.896× | — |
| Compress::HuffEncode | 0.564 | 0.509 | 0.687 | 0.892× | 1.221× | gcc |
| Compress::LZWDecode | 0.404 | 0.414 | 0.392 | 1.020× | 0.977× | — |
| Compress::LZWEncode | 0.742 | 0.732 | 0.728 | 0.979× | 0.982× | — |
| Distance::Jaro | 0.914 | 0.905 | 0.889 | 0.985× | 0.980× | — |
| Distance::NGram | 0.887 | 0.871 | 0.862 | 0.990× | 0.972× | — |
| Etc::CacheSimulation | 0.635 | 0.595 | 0.635 | 0.939× | 0.999× | gcc |
| Etc::GameOfLife | 0.858 | 0.613 | 0.637 | 0.723× | 0.737× | gcc |
| Etc::LogParser | 0.306 | 0.882 | 0.285 | 2.847× | 0.918× | clang |
| Etc::NeuralNet | 0.712 | 0.605 | 0.611 | 0.841× | 0.853× | gcc |
| Etc::Sieve | 0.910 | 1.266 | 0.855 | 1.376× | 0.948× | clang |
| Etc::TextRaytracer | 0.597 | 0.583 | 0.722 | 0.981× | 1.211× | — |
| Etc::Words | 0.722 | 0.699 | 0.738 | 0.940× | 1.026× | gcc |
| Graph::AStar | 0.915 | 1.056 | 0.903 | 1.153× | 1.002× | — |
| Graph::BFS | 1.195 | 1.240 | 1.051 | 1.064× | 0.886× | — |
| Graph::DFS | 1.172 | 1.054 | 1.070 | 0.891× | 0.938× | gcc, clang |
| Hash::CRC32 | 0.210 | 0.603 | 0.656 | 2.821× | 3.129× | — |
| Hash::SHA256 | 0.464 | 0.905 | 0.924 | 1.954× | 1.992× | — |
| Json::Generate | 0.666 | 0.667 | 0.663 | 0.977× | 0.998× | — |
| Json::ParseDom | 0.767 | 0.744 | 0.750 | 0.968× | 0.980× | — |
| Json::ParseMapping | 0.728 | 0.707 | 0.712 | 0.968× | 0.979× | — |
| Matmul::Single | 0.627 | 0.626 | 0.625 | 1.002× | 0.998× | — |
| Matmul::T16 | 1.286 | 1.296 | 1.311 | 1.007× | 1.026× | — |
| Matmul::T4 | 0.629 | 0.633 | 0.627 | 1.005× | 0.996× | — |
| Matmul::T8 | 0.657 | 0.657 | 0.673 | 1.001× | 1.024× | — |
| Maze::AStar | 1.039 | 0.993 | 0.917 | 0.953× | 0.881× | gcc, clang |
| Maze::BFS | 0.909 | 0.859 | 0.964 | 1.018× | 0.961× | gcc |
| Maze::Generator | 1.170 | 1.156 | 1.171 | 1.001× | 0.995× | clang |
| Sort::Merge | 0.633 | 0.931 | 0.679 | 1.428× | 1.075× | — |
| Sort::Quick | 1.074 | 1.042 | 1.059 | 0.954× | 0.998× | gcc |
| Sort::Self | 1.065 | 1.016 | 0.963 | 0.924× | 0.953× | — |
| Template::Parse | 0.683 | 0.630 | 0.707 | 0.959× | 0.963× | gcc |
| Template::Regex | 0.749 | 0.726 | 0.821 | 0.980× | 1.111× | clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.995×.
Compile clang A/A CPU ratio: 1.010×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.16.2 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/51864155069)
