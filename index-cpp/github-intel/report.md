# index-cpp benchmarks

Compiler checkout: `2929052809dd249474aef091b7b8956edd5c3ac0` · CPU: Intel(R) Xeon(R) 6975P-C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.096× | 1.090× |
| Compile CPU | 6.491× | 5.271× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 584,288 | 301,138 | 234,956 |
| gcc | 540,112 | 280,921 | 486,080 |
| clang | 513,720 | 264,561 | 319,290 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.995 | 0.794 | 0.981 | 0.833× | 0.972× | gcc, clang |
| Base64::Encode | 1.000 | 1.036 | 0.831 | 1.029× | 0.821× | gcc |
| Binarytrees::Arena | 2.241 | 2.175 | 2.277 | 0.992× | 1.007× | — |
| Binarytrees::Obj | 1.038 | 1.004 | 1.306 | 0.967× | 1.262× | gcc |
| Brainfuck::Array | 1.565 | 1.651 | 1.712 | 1.057× | 1.095× | — |
| Brainfuck::Recursion | 1.162 | 1.195 | 1.419 | 1.030× | 1.220× | gcc |
| CLBG::Fannkuchredux | 0.863 | 0.962 | 0.832 | 1.128× | 0.963× | — |
| CLBG::Mandelbrot | 0.973 | 0.979 | 0.971 | 1.006× | 0.998× | — |
| CLBG::Nbody | 0.658 | 0.623 | 0.635 | 0.947× | 0.966× | — |
| CLBG::Spectralnorm | 0.902 | 0.938 | 1.317 | 1.039× | 1.460× | — |
| CSV::Parse | 0.833 | 0.780 | 0.925 | 0.936× | 1.109× | — |
| Calculator::Ast | 0.894 | 0.873 | 0.882 | 0.978× | 0.988× | clang |
| Calculator::Interpreter | 1.491 | 1.376 | 1.538 | 0.916× | 1.031× | clang |
| Compress::ArithDecode | 0.923 | 1.012 | 1.492 | 1.096× | 1.615× | — |
| Compress::ArithEncode | 1.014 | 0.997 | 1.074 | 0.983× | 1.059× | — |
| Compress::BWTDecode | 1.304 | 1.308 | 1.308 | 1.003× | 1.002× | — |
| Compress::BWTEncode | 0.790 | 0.782 | 0.921 | 0.989× | 1.165× | — |
| Compress::HuffDecode | 0.392 | 0.730 | 0.390 | 1.853× | 0.989× | — |
| Compress::HuffEncode | 0.868 | 0.929 | 0.832 | 1.071× | 0.950× | gcc |
| Compress::LZWDecode | 0.558 | 0.572 | 0.550 | 1.016× | 0.983× | — |
| Compress::LZWEncode | 0.958 | 0.944 | 0.952 | 0.987× | 0.992× | — |
| Distance::Jaro | 1.143 | 1.190 | 1.204 | 1.041× | 1.053× | — |
| Distance::NGram | 1.170 | 1.187 | 1.128 | 1.015× | 0.965× | — |
| Etc::CacheSimulation | 0.808 | 0.788 | 0.803 | 0.972× | 0.995× | — |
| Etc::GameOfLife | 1.102 | 1.113 | 1.141 | 1.002× | 0.996× | — |
| Etc::LogParser | 0.439 | 1.184 | 0.439 | 2.683× | 1.000× | — |
| Etc::NeuralNet | 0.806 | 0.726 | 0.710 | 0.903× | 0.880× | — |
| Etc::Sieve | 2.413 | 3.108 | 2.425 | 1.279× | 0.990× | — |
| Etc::TextRaytracer | 0.632 | 0.634 | 0.827 | 1.003× | 1.310× | — |
| Etc::Words | 0.917 | 0.891 | 0.905 | 0.971× | 0.989× | — |
| Graph::AStar | 1.026 | 1.269 | 1.105 | 1.233× | 1.069× | — |
| Graph::BFS | 1.002 | 1.013 | 0.998 | 1.021× | 0.992× | clang |
| Graph::DFS | 1.095 | 1.046 | 1.071 | 0.959× | 0.969× | — |
| Hash::CRC32 | 0.213 | 0.716 | 1.005 | 3.359× | 4.718× | — |
| Hash::SHA256 | 0.359 | 0.913 | 0.778 | 2.550× | 2.167× | — |
| Json::Generate | 0.852 | 0.859 | 0.855 | 1.007× | 0.998× | — |
| Json::ParseDom | 0.987 | 0.972 | 0.977 | 0.985× | 0.991× | — |
| Json::ParseMapping | 0.938 | 0.925 | 0.933 | 0.983× | 0.993× | — |
| Matmul::Single | 0.768 | 0.752 | 0.766 | 0.992× | 0.999× | — |
| Matmul::T16 | 1.647 | 1.655 | 1.638 | 1.006× | 0.995× | — |
| Matmul::T4 | 0.776 | 0.779 | 0.778 | 1.001× | 0.992× | — |
| Matmul::T8 | 0.852 | 0.854 | 0.849 | 0.997× | 0.994× | clang |
| Maze::AStar | 1.841 | 1.664 | 1.761 | 0.905× | 0.940× | gcc, clang |
| Maze::BFS | 1.236 | 1.268 | 1.482 | 1.027× | 1.206× | clang |
| Maze::Generator | 1.699 | 2.045 | 2.095 | 1.252× | 1.174× | gcc, clang |
| Sort::Merge | 0.736 | 1.059 | 0.850 | 1.439× | 1.156× | — |
| Sort::Quick | 1.105 | 1.148 | 1.125 | 1.039× | 1.019× | — |
| Sort::Self | 1.163 | 1.087 | 1.106 | 0.935× | 0.951× | — |
| Template::Parse | 1.489 | 1.458 | 1.485 | 1.019× | 0.943× | clang |
| Template::Regex | 0.993 | 1.087 | 1.293 | 1.073× | 1.222× | gcc, clang |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 0.991×.
Compile clang A/A CPU ratio: 0.998×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.19.1 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/53255742887)
