# index-cpp benchmarks

Compiler checkout: `001fa1df897a3652c297f031fffcb0b67cc8f60c` · CPU: INTEL(R) XEON(R) PLATINUM 8573C

Unchanged upstream: `79e0b423094d420da37fb714f20c53fc35eeb2a3`. All 50 checksums pass with cppgm, GCC and Clang. Full runtime inputs, paired ABBA/BAAB blocks with A/A calibration. Speeds are reference time / cppgm time: higher is better. The aggregate gives all 50 workloads equal weight and is separate from the public suite.

| Measurement | vs GCC | vs Clang |
|---|---:|---:|
| Generated code | 1.087× | 1.061× |
| Compile CPU | 6.315× | 5.102× |

| Compiler | Executable bytes | .text bytes | Compile peak RSS (KiB) |
|---|---:|---:|---:|
| cppgm | 598,272 | 301,714 | 234,636 |
| gcc | 540,112 | 280,921 | 486,018 |
| clang | 513,720 | 264,561 | 318,994 |

| Workload | cppgm seconds | GCC seconds | Clang seconds | vs GCC | vs Clang | A/A warning |
|---|---:|---:|---:|---:|---:|---|
| Base64::Decode | 0.965 | 0.807 | 0.898 | 0.839× | 0.929× | — |
| Base64::Encode | 1.059 | 1.058 | 0.873 | 1.004× | 0.821× | — |
| Binarytrees::Arena | 2.317 | 1.956 | 2.209 | 0.849× | 0.934× | gcc, clang |
| Binarytrees::Obj | 0.986 | 0.923 | 1.309 | 0.955× | 1.267× | gcc, clang |
| Brainfuck::Array | 2.179 | 1.999 | 1.862 | 0.917× | 0.852× | clang |
| Brainfuck::Recursion | 1.232 | 1.307 | 1.258 | 1.063× | 1.018× | clang |
| CLBG::Fannkuchredux | 0.961 | 1.107 | 0.937 | 1.144× | 0.971× | — |
| CLBG::Mandelbrot | 1.127 | 1.137 | 1.126 | 1.002× | 1.000× | — |
| CLBG::Nbody | 0.736 | 0.702 | 0.723 | 0.956× | 0.982× | — |
| CLBG::Spectralnorm | 0.982 | 1.019 | 1.427 | 1.040× | 1.450× | — |
| CSV::Parse | 0.917 | 0.888 | 0.984 | 0.972× | 1.073× | — |
| Calculator::Ast | 0.893 | 0.885 | 0.897 | 1.001× | 0.970× | — |
| Calculator::Interpreter | 1.179 | 1.121 | 1.186 | 0.953× | 1.006× | — |
| Compress::ArithDecode | 1.024 | 1.101 | 1.628 | 1.069× | 1.589× | — |
| Compress::ArithEncode | 1.131 | 1.099 | 1.182 | 0.971× | 1.044× | — |
| Compress::BWTDecode | 1.398 | 1.393 | 1.402 | 0.998× | 1.002× | — |
| Compress::BWTEncode | 0.864 | 0.855 | 1.005 | 0.984× | 1.167× | clang |
| Compress::HuffDecode | 0.526 | 0.790 | 0.421 | 1.500× | 0.801× | — |
| Compress::HuffEncode | 0.865 | 1.065 | 0.897 | 1.229× | 1.030× | — |
| Compress::LZWDecode | 0.647 | 0.659 | 0.631 | 1.013× | 0.982× | — |
| Compress::LZWEncode | 1.050 | 1.048 | 1.041 | 1.000× | 0.991× | — |
| Distance::Jaro | 1.357 | 1.341 | 1.461 | 0.991× | 1.066× | — |
| Distance::NGram | 1.296 | 1.323 | 1.252 | 1.020× | 0.965× | — |
| Etc::CacheSimulation | 0.907 | 0.881 | 0.903 | 0.970× | 0.996× | — |
| Etc::GameOfLife | 1.165 | 1.173 | 1.170 | 1.031× | 1.011× | — |
| Etc::LogParser | 0.516 | 1.341 | 0.477 | 2.602× | 0.915× | gcc |
| Etc::NeuralNet | 0.907 | 0.798 | 0.784 | 0.875× | 0.854× | — |
| Etc::Sieve | 2.499 | 3.181 | 2.422 | 1.286× | 0.972× | — |
| Etc::TextRaytracer | 0.710 | 0.712 | 0.921 | 0.999× | 1.298× | — |
| Etc::Words | 1.030 | 0.978 | 0.992 | 0.946× | 0.961× | — |
| Graph::AStar | 1.015 | 1.192 | 1.010 | 1.177× | 0.984× | — |
| Graph::BFS | 0.752 | 0.709 | 0.660 | 0.989× | 0.896× | gcc, clang |
| Graph::DFS | 1.032 | 0.986 | 0.995 | 0.958× | 0.976× | gcc |
| Hash::CRC32 | 0.232 | 0.773 | 1.087 | 3.332× | 4.700× | — |
| Hash::SHA256 | 0.373 | 1.120 | 0.934 | 3.004× | 2.497× | — |
| Json::Generate | 0.976 | 0.980 | 0.978 | 1.003× | 1.003× | — |
| Json::ParseDom | 1.144 | 1.115 | 1.105 | 0.977× | 0.966× | — |
| Json::ParseMapping | 1.087 | 1.060 | 1.055 | 0.976× | 0.969× | — |
| Matmul::Single | 0.794 | 0.800 | 0.796 | 1.008× | 1.000× | — |
| Matmul::T16 | 1.636 | 1.632 | 1.619 | 0.996× | 0.993× | — |
| Matmul::T4 | 0.815 | 0.815 | 0.812 | 0.999× | 0.995× | — |
| Matmul::T8 | 0.861 | 0.863 | 0.865 | 1.003× | 0.999× | clang |
| Maze::AStar | 0.935 | 0.898 | 0.899 | 0.981× | 0.926× | gcc, clang |
| Maze::BFS | 0.762 | 0.753 | 0.768 | 1.002× | 1.001× | — |
| Maze::Generator | 1.189 | 1.411 | 1.566 | 1.251× | 1.114× | gcc, clang |
| Sort::Merge | 0.794 | 1.173 | 0.917 | 1.478× | 1.151× | — |
| Sort::Quick | 1.262 | 1.273 | 1.239 | 1.009× | 0.980× | — |
| Sort::Self | 1.298 | 1.199 | 1.222 | 0.921× | 0.942× | — |
| Template::Parse | 1.237 | 1.207 | 1.241 | 1.003× | 0.996× | gcc |
| Template::Regex | 1.167 | 1.091 | 1.246 | 0.937× | 1.063× | gcc |

A/A warnings flag variation above 2%; no cases are dropped. Small timing differences need confirmation.
Compile gcc A/A CPU ratio: 1.002×.
Compile clang A/A CPU ratio: 0.999×.

Hardware counters: unavailable: perf is not installed on this host.

## Toolchains

- **cppgm**: urc 0.14.8 (host configuration: /usr/bin/g++)
- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)

[Results](results.json) · [Provenance and header hashes](metadata.json) · [Raw compile observations](compile-observations.jsonl) · [Raw runtime observations](runtime-observations.jsonl)

[CI run and complete artifacts](https://github.com/urustc/urustc/actions/runs/50562709296)
