# index-cpp benchmarks

Compiler checkout: `e5c829ec2633a8d11e0d06f15dc9d976db18b9c1` · CPU: AMD EPYC 9V45 96-Core Processor

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.059× | 1.064× |
| Compile CPU | 6.805× | 5.153× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 632,056 | 328,626 | 234,378 |
| gcc | 540,112 | 280,921 | 486,088 |
| clang | 513,720 | 264,561 | 319,070 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.847 | 0.671 | 0.720 | 0.800× | 0.841× | gcc |
| Base64::Encode | 0.933 | 0.865 | 0.688 | 0.946× | 0.735× | — |
| Binarytrees::Arena | 1.590 | 1.667 | 1.677 | 1.039× | 1.064× | gcc |
| Binarytrees::Obj | 0.705 | 0.661 | 0.769 | 0.933× | 1.097× | gcc |
| Brainfuck::Array | 1.121 | 1.405 | 1.274 | 1.252× | 1.144× | — |
| Brainfuck::Recursion | 0.881 | 0.748 | 0.865 | 0.854× | 0.986× | clang |
| CLBG::Fannkuchredux | 0.786 | 0.772 | 0.823 | 1.008× | 1.039× | — |
| CLBG::Mandelbrot | 0.893 | 0.877 | 0.893 | 0.974× | 1.016× | gcc, clang |
| CLBG::Nbody | 0.646 | 0.626 | 0.645 | 0.970× | 1.000× | gcc, clang |
| CLBG::Spectralnorm | 0.679 | 0.716 | 1.026 | 1.073× | 1.506× | — |
| CSV::Parse | 0.649 | 0.606 | 0.681 | 0.933× | 1.016× | clang |
| Calculator::Ast | 0.609 | 0.613 | 0.607 | 1.020× | 1.003× | gcc, clang |
| Calculator::Interpreter | 0.771 | 0.724 | 0.839 | 0.942× | 1.028× | gcc, clang |
| Compress::ArithDecode | 0.694 | 0.691 | 1.230 | 0.999× | 1.768× | gcc |
| Compress::ArithEncode | 0.853 | 0.773 | 0.804 | 0.910× | 0.952× | clang |
| Compress::BWTDecode | 0.431 | 0.420 | 0.428 | 0.994× | 0.995× | gcc |
| Compress::BWTEncode | 0.590 | 0.614 | 0.736 | 1.041× | 1.243× | clang |
| Compress::HuffDecode | 0.286 | 0.389 | 0.266 | 1.377× | 0.940× | clang |
| Compress::HuffEncode | 0.518 | 0.509 | 0.710 | 1.007× | 1.328× | — |
| Compress::LZWDecode | 0.417 | 0.425 | 0.401 | 0.997× | 0.963× | gcc |
| Compress::LZWEncode | 0.766 | 0.750 | 0.745 | 0.985× | 0.971× | — |
| Distance::Jaro | 0.933 | 0.917 | 0.903 | 0.997× | 0.957× | clang |
| Distance::NGram | 0.916 | 0.900 | 0.890 | 0.976× | 0.969× | gcc |
| Etc::CacheSimulation | 0.656 | 0.631 | 0.651 | 0.965× | 0.992× | — |
| Etc::GameOfLife | 0.893 | 0.635 | 0.689 | 0.731× | 0.748× | — |
| Etc::LogParser | 0.259 | 0.873 | 0.288 | 3.304× | 1.145× | clang |
| Etc::NeuralNet | 0.702 | 0.620 | 0.623 | 0.885× | 0.883× | gcc, clang |
| Etc::Sieve | 0.928 | 1.291 | 0.872 | 1.397× | 0.926× | — |
| Etc::TextRaytracer | 0.609 | 0.595 | 0.741 | 0.975× | 1.197× | clang |
| Etc::Words | 0.747 | 0.718 | 0.782 | 0.968× | 1.042× | clang |
| Graph::AStar | 0.992 | 1.079 | 0.954 | 1.098× | 0.968× | gcc |
| Graph::BFS | 1.116 | 1.260 | 1.179 | 1.147× | 0.991× | gcc, clang |
| Graph::DFS | 1.196 | 1.098 | 1.159 | 0.926× | 0.953× | clang |
| Hash::CRC32 | 0.216 | 0.582 | 0.683 | 2.654× | 3.171× | — |
| Hash::SHA256 | 0.479 | 0.923 | 0.954 | 1.945× | 1.988× | gcc |
| Json::Generate | 0.681 | 0.667 | 0.680 | 0.982× | 1.007× | — |
| Json::ParseDom | 0.796 | 0.746 | 0.779 | 0.963× | 0.970× | gcc |
| Json::ParseMapping | 0.747 | 0.714 | 0.733 | 0.953× | 0.964× | clang |
| Matmul::Single | 0.639 | 0.627 | 0.641 | 0.995× | 1.002× | gcc, clang |
| Matmul::T16 | 1.288 | 1.290 | 1.357 | 1.010× | 1.045× | — |
| Matmul::T4 | 0.648 | 0.627 | 0.644 | 0.985× | 0.995× | — |
| Matmul::T8 | 0.671 | 0.667 | 0.709 | 0.992× | 1.037× | — |
| Maze::AStar | 1.060 | 1.015 | 1.073 | 0.952× | 1.020× | — |
| Maze::BFS | 0.881 | 0.897 | 0.927 | 1.025× | 1.051× | gcc, clang |
| Maze::Generator | 1.228 | 1.202 | 1.231 | 0.989× | 0.970× | gcc |
| Sort::Merge | 0.643 | 0.960 | 0.701 | 1.484× | 1.079× | — |
| Sort::Quick | 1.071 | 1.050 | 1.102 | 0.976× | 0.995× | gcc |
| Sort::Self | 1.083 | 1.028 | 1.039 | 0.983× | 0.940× | gcc |
| Template::Parse | 0.663 | 0.625 | 0.825 | 0.960× | 1.001× | clang |
| Template::Regex | 0.710 | 0.752 | 0.956 | 1.044× | 1.334× | gcc |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.976×.
Compile clang A/A CPU ratio: 1.005×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: cppgm 0.13.9 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/49200625083)
