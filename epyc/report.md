# Public benchmarks: AMD EPYC

Measured compiler: [`0afb8a876`](https://github.com/urustc/urustc/commit/0afb8a87699a9d1057489fc9a41bb4eb6d9b83c4) · [CI run](https://github.com/urustc/urustc/actions/runs/51878710923) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 7763 64-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.25× | 79 | 3.30× | 79 |
| Compile CPU, `-O0` | 2.98× | 79 | 3.49× | 79 |
| Compile CPU, `-O3` | 4.20× | 81 | 4.17× | 81 |
| Compile peak RSS, `-O0` | 1.46× | 81 | 2.36× | 81 |
| Compile peak RSS, `-O3` | 1.73× | 81 | 2.48× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.19× | 81 | 1.23× | 81 |
| Run CPU, `-O3` | 1.04× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.959 to 1.014; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.72× |
| bg/spectralnorm/1 | 0.83× |
| bg/nbody/1 | 0.84× |
| bg/mandelbrot/7 | 0.86× |
| bg/mandelbrot/9 | 0.87× |
| bg/nbody/2 | 0.88× |
| bg/mandelbrot/5 | 0.88× |
| bg/nbody/3 | 0.89× |
| CoyoteBench/fftbench | 0.89× |
| bg/mandelbrot/2 | 0.91× |

## Compile CPU times

Times are CPU seconds, excluding linking. Speed is reference time divided by cppgm time; higher is better. Every program is listed. Missing times show a dash. Ratios are omitted for failed programs or when either time is below 10 ms.

Compilation is measured once per compiler and level; the ABBA/BAAB repetitions apply to generated-program execution and self-built compiler speed.

### O0 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.111 | 0.394 | 3.55× | 0.440 | 3.96× | ok |
| Adobe-C++/loop_unroll | 0.092 | 0.789 | 8.58× | 0.354 | 3.85× | ok |
| Adobe-C++/simple_types_constant_folding | 0.096 | 0.941 | 9.80× | 0.432 | 4.50× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.082 | 0.686 | 8.37× | 0.347 | 4.23× | ok |
| Adobe-C++/stepanov_abstraction | 0.060 | 0.246 | 4.10× | 0.282 | 4.70× | ok |
| Adobe-C++/stepanov_vector | 0.127 | 0.417 | 3.28× | 0.376 | 2.96× | ok |
| Bullet | 7.221 | 27.633 | 3.83× | 27.865 | 3.86× | ok |
| CLAMR | 3.540 | 12.771 | 3.61× | 16.047 | 4.53× | ok |
| CoyoteBench/almabench | 0.046 | 0.136 | 2.96× | 0.151 | 3.28× | ok |
| CoyoteBench/fftbench | 0.194 | 0.368 | 1.90× | 0.756 | 3.90× | ok |
| CoyoteBench/huffbench | 0.044 | 0.103 | 2.34× | 0.135 | 3.07× | ok |
| CoyoteBench/lpbench | 0.061 | 0.134 | 2.20× | 0.127 | 2.08× | ok |
| DOE/HACCKernels | 0.165 | 0.386 | 2.34× | 0.547 | 3.32× | ok |
| DOE/HPCCG | 0.953 | 2.351 | 2.47× | 3.319 | 3.48× | ok |
| DOE/PENNANT | 2.543 | 6.264 | 2.46× | 6.991 | 2.75× | ok |
| DOE/miniFE | 1.166 | 3.246 | 2.78× | 4.459 | 3.82× | ok |
| Misc-C++-EH/spirit | 0.830 | 3.668 | 4.42× | 3.385 | 4.08× | ok |
| Misc-C++-Large/ray | 0.167 | 0.430 | 2.57× | 0.582 | 3.49× | ok |
| Misc-C++-Large/sphereflake | 0.177 | 0.355 | 2.01× | 0.521 | 2.94× | ok |
| Misc-C++/bigfib | 0.171 | 0.572 | 3.35× | 0.613 | 3.58× | ok |
| Misc-C++/oopack_v1p8 | 0.053 | 0.125 | 2.36× | 0.216 | 4.08× | ok |
| Misc-C++/stepanov_container | 0.260 | 0.860 | 3.31× | 1.143 | 4.40× | ok |
| Misc-C++/stepanov_v1p2 | 0.045 | 0.167 | 3.71× | 0.155 | 3.44× | ok |
| PAQ8p | 0.100 | 0.624 | 6.24× | 0.421 | 4.21× | ok |
| Prolangs-C++/life | 0.005 | 0.041 | — | 0.036 | — | ok |
| Prolangs-C++/ocean | 0.016 | 0.088 | 5.50× | 0.066 | 4.12× | ok |
| Prolangs-C++/primes | 0.008 | 0.032 | — | 0.035 | — | ok |
| Shootout-C++-EH/except | 0.107 | 0.235 | 2.20× | 0.366 | 3.42× | ok |
| Shootout-C++/ackermann | 0.109 | 0.235 | 2.16× | 0.357 | 3.28× | ok |
| Shootout-C++/ary3 | 0.145 | 0.344 | 2.37× | 0.419 | 2.89× | ok |
| Shootout-C++/fibo | 0.104 | 0.230 | 2.21× | 0.345 | 3.32× | ok |
| Shootout-C++/hash | 0.160 | 0.425 | 2.66× | 0.496 | 3.10× | ok |
| Shootout-C++/hash2 | 0.173 | 0.472 | 2.73× | 0.515 | 2.98× | ok |
| Shootout-C++/heapsort | 0.127 | 0.270 | 2.13× | 0.426 | 3.35× | ok |
| Shootout-C++/lists | 0.134 | 0.317 | 2.37× | 0.425 | 3.17× | ok |
| Shootout-C++/lists1 | 0.134 | 0.338 | 2.52× | 0.447 | 3.34× | ok |
| Shootout-C++/matrix | 0.104 | 0.232 | 2.23× | 0.357 | 3.43× | ok |
| Shootout-C++/methcall | 0.105 | 0.234 | 2.23× | 0.497 | 4.73× | ok |
| Shootout-C++/moments | 0.151 | 0.378 | 2.50× | 0.567 | 3.75× | ok |
| Shootout-C++/random | 0.130 | 0.275 | 2.12× | 0.430 | 3.31× | ok |
| Shootout-C++/sieve | 0.141 | 0.345 | 2.45× | 0.453 | 3.21× | ok |
| SmallPT | 0.042 | 0.133 | 3.17× | 0.153 | 3.64× | ok |
| Stanford/Bubblesort | 0.014 | 0.039 | 2.79× | 0.046 | 3.29× | ok |
| Stanford/FloatMM | 0.013 | 0.042 | 3.23× | 0.046 | 3.54× | ok |
| Stanford/Puzzle | 0.015 | 0.048 | 3.20× | 0.050 | 3.33× | ok |
| Stanford/Treesort | 0.014 | 0.044 | 3.14× | 0.047 | 3.36× | ok |
| bg/binarytrees/2 | 0.108 | 0.241 | 2.23× | 0.361 | 3.34× | ok |
| bg/fannkuchredux/3 | 0.052 | 0.115 | 2.21× | 0.145 | 2.79× | ok |
| bg/fasta/1 | 0.084 | 0.188 | 2.24× | 0.249 | 2.96× | ok |
| bg/fasta/2 | 0.079 | 0.206 | 2.61× | 0.308 | 3.90× | ok |
| bg/fasta/3 | 0.123 | 0.275 | 2.24× | 0.392 | 3.19× | ok |
| bg/fasta/4 | 0.151 | 0.237 | 1.57× | 0.321 | 2.13× | ok |
| bg/fasta/6 | 0.201 | 0.576 | 2.87× | 0.723 | 3.60× | ok |
| bg/mandelbrot/0 | 0.223 | 0.668 | 3.00× | 0.756 | 3.39× | ok |
| bg/mandelbrot/2 | 0.133 | 0.349 | 2.62× | 0.450 | 3.38× | ok |
| bg/mandelbrot/3 | 0.141 | 0.304 | 2.16× | 0.466 | 3.30× | ok |
| bg/mandelbrot/5 | 0.069 | 0.188 | 2.72× | 0.205 | 2.97× | ok |
| bg/mandelbrot/7 | 0.074 | 0.208 | 2.81× | 0.222 | 3.00× | ok |
| bg/mandelbrot/9 | 0.071 | 0.165 | 2.32× | 0.211 | 2.97× | ok |
| bg/nbody/1 | 0.046 | 0.145 | 3.15× | 0.152 | 3.30× | ok |
| bg/nbody/2 | 0.040 | 0.107 | 2.67× | 0.127 | 3.17× | ok |
| bg/nbody/3 | 0.042 | 0.103 | 2.45× | 0.129 | 3.07× | ok |
| bg/nbody/6 | 0.045 | 0.141 | 3.13× | 0.235 | 5.22× | ok |
| bg/pidigits/4 | 0.183 | 0.483 | 2.64× | 0.708 | 3.87× | ok |
| bg/pidigits/5 | 0.140 | 0.265 | 1.89× | 0.424 | 3.03× | ok |
| bg/revcomp/1 | 0.173 | 0.336 | 1.94× | 0.418 | 2.42× | ok |
| bg/revcomp/5 | 0.132 | 0.281 | 2.13× | 0.480 | 3.64× | ok |
| bg/spectralnorm/1 | 0.169 | 0.417 | 2.47× | 0.699 | 4.14× | ok |
| box2d | 2.282 | 7.207 | 3.16× | 7.858 | 3.44× | ok |
| fmt | 0.902 | 3.231 | 3.58× | 2.962 | 3.28× | ok |
| hexxagon | 0.380 | 1.013 | 2.67× | 1.596 | 4.20× | ok |
| lambda | 0.075 | 0.473 | 6.31× | 0.317 | 4.23× | ok |
| minisat | 0.106 | 0.397 | 3.75× | 0.460 | 4.34× | ok |
| nlohmann-json | 0.567 | 2.824 | 4.98× | 3.087 | 5.44× | ok |
| pugixml | 0.482 | 1.970 | 4.09× | 1.874 | 3.89× | ok |
| pugixml-tests | 5.764 | 21.807 | 3.78× | 22.560 | 3.91× | ok |
| rapidjson | 0.208 | 0.678 | 3.26× | 0.674 | 3.24× | ok |
| re2 | 5.256 | 16.082 | 3.06× | 11.861 | 2.26× | ok |
| re2-test-re2 | 7.898 | 23.710 | 3.00× | 28.482 | 3.61× | ok |
| re2-test-search | 7.902 | 21.879 | 2.77× | 29.029 | 3.67× | ok |
| tramp3d-v4 | 1.041 | 12.565 | 12.07× | 4.632 | 4.45× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.178 | 1.268 | 7.12× | 0.790 | 4.44× | ok |
| Adobe-C++/loop_unroll | 0.692 | 7.744 | 11.19× | 7.037 | 10.17× | ok |
| Adobe-C++/simple_types_constant_folding | 0.380 | 3.935 | 10.36× | 3.202 | 8.43× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.307 | 3.048 | 9.93× | 2.885 | 9.40× | ok |
| Adobe-C++/stepanov_abstraction | 0.160 | 1.416 | 8.85× | 0.794 | 4.96× | ok |
| Adobe-C++/stepanov_vector | 0.186 | 2.103 | 11.31× | 1.168 | 6.28× | ok |
| Bullet | 10.032 | 56.881 | 5.67× | 41.309 | 4.12× | ok |
| CLAMR | 6.023 | 34.339 | 5.70× | 27.714 | 4.60× | ok |
| CoyoteBench/almabench | 0.052 | 0.269 | 5.17× | 0.188 | 3.62× | ok |
| CoyoteBench/fftbench | 0.205 | 0.701 | 3.42× | 0.953 | 4.65× | ok |
| CoyoteBench/huffbench | 0.055 | 0.349 | 6.35× | 0.209 | 3.80× | ok |
| CoyoteBench/lpbench | 0.055 | 0.304 | 5.53× | 0.275 | 5.00× | ok |
| DOE/HACCKernels | 0.178 | 0.538 | 3.02× | 0.624 | 3.51× | ok |
| DOE/HPCCG | 1.020 | 3.300 | 3.24× | 3.757 | 3.68× | ok |
| DOE/PENNANT | 2.759 | 8.541 | 3.10× | 9.720 | 3.52× | ok |
| DOE/miniFE | 1.538 | 5.476 | 3.56× | 5.895 | 3.83× | ok |
| Misc-C++-EH/spirit | 0.892 | 4.800 | 5.38× | 5.566 | 6.24× | ok |
| Misc-C++-Large/ray | 0.191 | 0.697 | 3.65× | 0.803 | 4.20× | ok |
| Misc-C++-Large/sphereflake | 0.213 | 1.044 | 4.90× | 0.644 | 3.02× | ok |
| Misc-C++/bigfib | 0.206 | 0.727 | 3.53× | 0.781 | 3.79× | ok |
| Misc-C++/oopack_v1p8 | 0.068 | 0.312 | 4.59× | 0.328 | 4.82× | ok |
| Misc-C++/stepanov_container | 0.393 | 1.277 | 3.25× | 1.318 | 3.35× | ok |
| Misc-C++/stepanov_v1p2 | 0.060 | 0.288 | 4.80× | 0.277 | 4.62× | ok |
| PAQ8p | 0.429 | 5.480 | 12.77× | 2.595 | 6.05× | ok |
| Prolangs-C++/life | 0.012 | 0.131 | 10.92× | 0.088 | 7.33× | ok |
| Prolangs-C++/ocean | 0.030 | 0.264 | 8.80× | 0.156 | 5.20× | ok |
| Prolangs-C++/primes | 0.010 | 0.047 | 4.70× | 0.045 | 4.50× | ok |
| Shootout-C++-EH/except | 0.111 | 0.272 | 2.45× | 0.368 | 3.32× | ok |
| Shootout-C++/ackermann | 0.111 | 0.284 | 2.56× | 0.366 | 3.30× | ok |
| Shootout-C++/ary3 | 0.132 | 0.406 | 3.08× | 0.527 | 3.99× | ok |
| Shootout-C++/fibo | 0.105 | 0.268 | 2.55× | 0.363 | 3.46× | ok |
| Shootout-C++/hash | 0.179 | 0.552 | 3.08× | 0.639 | 3.57× | ok |
| Shootout-C++/hash2 | 0.180 | 0.779 | 4.33× | 0.718 | 3.99× | ok |
| Shootout-C++/heapsort | 0.149 | 0.328 | 2.20× | 0.439 | 2.95× | ok |
| Shootout-C++/lists | 0.133 | 0.344 | 2.59× | 0.516 | 3.88× | ok |
| Shootout-C++/lists1 | 0.147 | 0.400 | 2.72× | 0.505 | 3.44× | ok |
| Shootout-C++/matrix | 0.117 | 0.297 | 2.54× | 0.490 | 4.19× | ok |
| Shootout-C++/methcall | 0.106 | 0.271 | 2.56× | 0.373 | 3.52× | ok |
| Shootout-C++/moments | 0.191 | 0.460 | 2.41× | 0.582 | 3.05× | ok |
| Shootout-C++/random | 0.135 | 0.309 | 2.29× | 0.457 | 3.39× | ok |
| Shootout-C++/sieve | 0.146 | 0.416 | 2.85× | 0.489 | 3.35× | ok |
| SmallPT | 0.057 | 0.459 | 8.05× | 0.246 | 4.32× | ok |
| Stanford/Bubblesort | 0.016 | 0.075 | 4.69× | 0.069 | 4.31× | ok |
| Stanford/FloatMM | 0.018 | 0.086 | 4.78× | 0.091 | 5.06× | ok |
| Stanford/Puzzle | 0.030 | 0.162 | 5.40× | 0.172 | 5.73× | ok |
| Stanford/Treesort | 0.020 | 0.118 | 5.90× | 0.075 | 3.75× | ok |
| bg/binarytrees/2 | 0.111 | 0.593 | 5.34× | 0.381 | 3.43× | ok |
| bg/fannkuchredux/3 | 0.058 | 0.183 | 3.16× | 0.186 | 3.21× | ok |
| bg/fasta/1 | 0.094 | 0.237 | 2.52× | 0.283 | 3.01× | ok |
| bg/fasta/2 | 0.089 | 0.234 | 2.63× | 0.359 | 4.03× | ok |
| bg/fasta/3 | 0.136 | 0.336 | 2.47× | 0.467 | 3.43× | ok |
| bg/fasta/4 | 0.146 | 0.354 | 2.42× | 0.372 | 2.55× | ok |
| bg/fasta/6 | 0.222 | 0.639 | 2.88× | 0.818 | 3.68× | ok |
| bg/mandelbrot/0 | 0.258 | 0.921 | 3.57× | 1.245 | 4.83× | ok |
| bg/mandelbrot/2 | 0.141 | 0.396 | 2.81× | 0.678 | 4.81× | ok |
| bg/mandelbrot/3 | 0.147 | 0.377 | 2.56× | 0.515 | 3.50× | ok |
| bg/mandelbrot/5 | 0.079 | 0.227 | 2.87× | 0.246 | 3.11× | ok |
| bg/mandelbrot/7 | 0.079 | 0.281 | 3.56× | 0.272 | 3.44× | ok |
| bg/mandelbrot/9 | 0.081 | 0.257 | 3.17× | 0.273 | 3.37× | ok |
| bg/nbody/1 | 0.056 | 0.225 | 4.02× | 0.264 | 4.71× | ok |
| bg/nbody/2 | 0.048 | 0.180 | 3.75× | 0.187 | 3.90× | ok |
| bg/nbody/3 | 0.044 | 0.172 | 3.91× | 0.165 | 3.75× | ok |
| bg/nbody/6 | 0.053 | 0.276 | 5.21× | 0.277 | 5.23× | ok |
| bg/pidigits/4 | 0.230 | 0.547 | 2.38× | 0.774 | 3.37× | ok |
| bg/pidigits/5 | 0.131 | 0.295 | 2.25× | 0.495 | 3.78× | ok |
| bg/revcomp/1 | 0.183 | 0.377 | 2.06× | 0.579 | 3.16× | ok |
| bg/revcomp/5 | 0.140 | 0.376 | 2.69× | 0.532 | 3.80× | ok |
| bg/spectralnorm/1 | 0.182 | 0.560 | 3.08× | 0.686 | 3.77× | ok |
| box2d | 3.131 | 11.191 | 3.57× | 12.380 | 3.95× | ok |
| fmt | 1.425 | 7.661 | 5.38× | 6.651 | 4.67× | ok |
| hexxagon | 0.428 | 1.530 | 3.57× | 1.935 | 4.52× | ok |
| lambda | 0.155 | 1.517 | 9.79× | 0.749 | 4.83× | ok |
| minisat | 0.205 | 1.562 | 7.62× | 0.870 | 4.24× | ok |
| nlohmann-json | 0.976 | 4.268 | 4.37× | 5.004 | 5.13× | ok |
| pugixml | 1.067 | 7.912 | 7.42× | 6.003 | 5.63× | ok |
| pugixml-tests | 8.433 | 51.628 | 6.12× | 38.508 | 4.57× | ok |
| rapidjson | 0.329 | 1.915 | 5.82× | 1.108 | 3.37× | ok |
| re2 | 4.750 | 26.097 | 5.49× | 16.376 | 3.45× | ok |
| re2-test-re2 | 9.244 | 40.311 | 4.36× | 40.920 | 4.43× | ok |
| re2-test-search | 9.155 | 37.648 | 4.11× | 34.116 | 3.73× | ok |
| tramp3d-v4 | 3.030 | 23.246 | 7.67× | 19.608 | 6.47× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.101 | 0.227 | 2.25× | 0.386 | 3.82× | ok |
| Adobe-C++/loop_unroll | 0.059 | 0.178 | 3.02× | 0.206 | 3.49× | ok |
| Adobe-C++/simple_types_constant_folding | 0.063 | 0.172 | 2.73× | 0.215 | 3.41× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.059 | 0.151 | 2.56× | 0.188 | 3.19× | ok |
| Adobe-C++/stepanov_abstraction | 0.049 | 0.110 | 2.24× | 0.232 | 4.73× | ok |
| Adobe-C++/stepanov_vector | 0.112 | 0.202 | 1.80× | 0.379 | 3.38× | ok |
| Bullet | 6.641 | 17.606 | 2.65× | 25.126 | 3.78× | ok |
| CLAMR | 3.109 | 8.270 | 2.66× | 13.189 | 4.24× | ok |
| CoyoteBench/almabench | 0.045 | 0.119 | 2.64× | 0.140 | 3.11× | ok |
| CoyoteBench/fftbench | 0.189 | 0.330 | 1.75× | 0.691 | 3.66× | ok |
| CoyoteBench/huffbench | 0.044 | 0.090 | 2.05× | 0.129 | 2.93× | ok |
| CoyoteBench/lpbench | 0.060 | 0.114 | 1.90× | 0.120 | 2.00× | ok |
| DOE/HACCKernels | 0.160 | 0.346 | 2.16× | 0.511 | 3.19× | ok |
| DOE/HPCCG | 0.929 | 2.084 | 2.24× | 3.085 | 3.32× | ok |
| DOE/PENNANT | 2.285 | 4.718 | 2.06× | 6.175 | 2.70× | ok |
| DOE/miniFE | 1.100 | 2.252 | 2.05× | 3.574 | 3.25× | ok |
| Misc-C++-EH/spirit | 0.436 | 1.565 | 3.59× | 2.287 | 5.25× | ok |
| Misc-C++-Large/ray | 0.159 | 0.366 | 2.30× | 0.621 | 3.91× | ok |
| Misc-C++-Large/sphereflake | 0.167 | 0.326 | 1.95× | 0.421 | 2.52× | ok |
| Misc-C++/bigfib | 0.158 | 0.407 | 2.58× | 0.603 | 3.82× | ok |
| Misc-C++/oopack_v1p8 | 0.051 | 0.093 | 1.82× | 0.193 | 3.78× | ok |
| Misc-C++/stepanov_container | 0.236 | 0.471 | 2.00× | 0.924 | 3.92× | ok |
| Misc-C++/stepanov_v1p2 | 0.042 | 0.104 | 2.48× | 0.127 | 3.02× | ok |
| PAQ8p | 0.070 | 0.174 | 2.49× | 0.265 | 3.79× | ok |
| Prolangs-C++/life | 0.004 | 0.013 | — | 0.026 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.034 | 2.62× | 0.044 | 3.38× | ok |
| Prolangs-C++/primes | 0.008 | 0.023 | — | 0.033 | — | ok |
| Shootout-C++-EH/except | 0.107 | 0.235 | 2.20× | 0.345 | 3.22× | ok |
| Shootout-C++/ackermann | 0.108 | 0.237 | 2.19× | 0.342 | 3.17× | ok |
| Shootout-C++/ary3 | 0.141 | 0.304 | 2.16× | 0.408 | 2.89× | ok |
| Shootout-C++/fibo | 0.100 | 0.236 | 2.36× | 0.329 | 3.29× | ok |
| Shootout-C++/hash | 0.151 | 0.328 | 2.17× | 0.463 | 3.07× | ok |
| Shootout-C++/hash2 | 0.162 | 0.372 | 2.30× | 0.464 | 2.86× | ok |
| Shootout-C++/heapsort | 0.130 | 0.275 | 2.12× | 0.406 | 3.12× | ok |
| Shootout-C++/lists | 0.129 | 0.270 | 2.09× | 0.388 | 3.01× | ok |
| Shootout-C++/lists1 | 0.129 | 0.284 | 2.20× | 0.395 | 3.06× | ok |
| Shootout-C++/matrix | 0.103 | 0.230 | 2.23× | 0.336 | 3.26× | ok |
| Shootout-C++/methcall | 0.103 | 0.231 | 2.24× | 0.462 | 4.49× | ok |
| Shootout-C++/moments | 0.144 | 0.305 | 2.12× | 0.614 | 4.26× | ok |
| Shootout-C++/random | 0.131 | 0.277 | 2.11× | 0.498 | 3.80× | ok |
| Shootout-C++/sieve | 0.136 | 0.287 | 2.11× | 0.412 | 3.03× | ok |
| SmallPT | 0.041 | 0.090 | 2.20× | 0.139 | 3.39× | ok |
| Stanford/Bubblesort | 0.014 | 0.036 | 2.57× | 0.045 | 3.21× | ok |
| Stanford/FloatMM | 0.014 | 0.037 | 2.64× | 0.044 | 3.14× | ok |
| Stanford/Puzzle | 0.014 | 0.036 | 2.57× | 0.047 | 3.36× | ok |
| Stanford/Treesort | 0.014 | 0.037 | 2.64× | 0.045 | 3.21× | ok |
| bg/binarytrees/2 | 0.106 | 0.240 | 2.26× | 0.347 | 3.27× | ok |
| bg/fannkuchredux/3 | 0.052 | 0.102 | 1.96× | 0.143 | 2.75× | ok |
| bg/fasta/1 | 0.082 | 0.154 | 1.88× | 0.233 | 2.84× | ok |
| bg/fasta/2 | 0.076 | 0.149 | 1.96× | 0.224 | 2.95× | ok |
| bg/fasta/3 | 0.121 | 0.294 | 2.43× | 0.378 | 3.12× | ok |
| bg/fasta/4 | 0.157 | 0.231 | 1.47× | 0.322 | 2.05× | ok |
| bg/fasta/6 | 0.185 | 0.437 | 2.36× | 0.628 | 3.39× | ok |
| bg/mandelbrot/0 | 0.205 | 0.458 | 2.23× | 0.674 | 3.29× | ok |
| bg/mandelbrot/2 | 0.131 | 0.301 | 2.30× | 0.430 | 3.28× | ok |
| bg/mandelbrot/3 | 0.139 | 0.299 | 2.15× | 0.437 | 3.14× | ok |
| bg/mandelbrot/5 | 0.067 | 0.139 | 2.07× | 0.189 | 2.82× | ok |
| bg/mandelbrot/7 | 0.071 | 0.161 | 2.27× | 0.197 | 2.77× | ok |
| bg/mandelbrot/9 | 0.067 | 0.123 | 1.84× | 0.191 | 2.85× | ok |
| bg/nbody/1 | 0.042 | 0.089 | 2.12× | 0.132 | 3.14× | ok |
| bg/nbody/2 | 0.040 | 0.091 | 2.27× | 0.114 | 2.85× | ok |
| bg/nbody/3 | 0.042 | 0.084 | 2.00× | 0.123 | 2.93× | ok |
| bg/nbody/6 | 0.043 | 0.087 | 2.02× | 0.145 | 3.37× | ok |
| bg/pidigits/4 | 0.180 | 0.403 | 2.24× | 0.713 | 3.96× | ok |
| bg/pidigits/5 | 0.132 | 0.238 | 1.80× | 0.400 | 3.03× | ok |
| bg/revcomp/1 | 0.171 | 0.280 | 1.64× | 0.424 | 2.48× | ok |
| bg/revcomp/5 | 0.126 | 0.234 | 1.86× | 0.446 | 3.54× | ok |
| bg/spectralnorm/1 | 0.191 | 0.353 | 1.85× | 0.641 | 3.36× | ok |
| box2d | 2.360 | 4.613 | 1.95× | 7.762 | 3.29× | ok |
| fmt | 0.719 | 1.533 | 2.13× | 2.401 | 3.34× | ok |
| hexxagon | 0.375 | 0.956 | 2.55× | 1.533 | 4.09× | ok |
| lambda | 0.061 | 0.215 | 3.52× | 0.234 | 3.84× | ok |
| minisat | 0.090 | 0.191 | 2.12× | 0.364 | 4.04× | ok |
| nlohmann-json | 0.451 | 1.365 | 3.03× | 2.484 | 5.51× | ok |
| pugixml | 0.346 | 0.847 | 2.45× | 1.208 | 3.49× | ok |
| pugixml-tests | 4.969 | 12.260 | 2.47× | 17.604 | 3.54× | ok |
| rapidjson | 0.194 | 0.383 | 1.97× | 0.532 | 2.74× | ok |
| re2 | 5.060 | 10.640 | 2.10× | 10.181 | 2.01× | ok |
| re2-test-re2 | 6.862 | 15.872 | 2.31× | 24.129 | 3.52× | ok |
| re2-test-search | 7.175 | 15.927 | 2.22× | 25.521 | 3.56× | ok |
| tramp3d-v4 | 0.615 | 3.701 | 6.02× | 2.612 | 4.25× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
