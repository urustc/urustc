# Public benchmarks: AMD EPYC

Measured compiler: [`f5550e724`](https://github.com/urustc/urustc/commit/f5550e724633a4955336fdbf60f1b9ceed27fc5e) · [CI run](https://github.com/urustc/urustc/actions/runs/50676103268) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 7763 64-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.23× | 80 | 3.29× | 80 |
| Compile CPU, `-O0` | 2.91× | 80 | 3.47× | 80 |
| Compile CPU, `-O3` | 4.07× | 81 | 4.16× | 81 |
| Compile peak RSS, `-O0` | 1.44× | 81 | 2.30× | 81 |
| Compile peak RSS, `-O3` | 1.71× | 81 | 2.42× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.18× | 81 | 1.21× | 81 |
| Run CPU, `-O3` | 1.04× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.971 to 1.041; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.109 | 0.398 | 3.65× | 0.471 | 4.32× | ok |
| Adobe-C++/loop_unroll | 0.088 | 0.818 | 9.30× | 0.359 | 4.08× | ok |
| Adobe-C++/simple_types_constant_folding | 0.096 | 0.938 | 9.77× | 0.446 | 4.65× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.083 | 0.686 | 8.27× | 0.364 | 4.39× | ok |
| Adobe-C++/stepanov_abstraction | 0.063 | 0.265 | 4.21× | 0.227 | 3.60× | ok |
| Adobe-C++/stepanov_vector | 0.125 | 0.405 | 3.24× | 0.372 | 2.98× | ok |
| Bullet | 9.827 | 27.022 | 2.75× | 30.126 | 3.07× | ok |
| CLAMR | 3.621 | 14.506 | 4.01× | 15.882 | 4.39× | ok |
| CoyoteBench/almabench | 0.045 | 0.108 | 2.40× | 0.137 | 3.04× | ok |
| CoyoteBench/fftbench | 0.185 | 0.465 | 2.51× | 0.547 | 2.96× | ok |
| CoyoteBench/huffbench | 0.048 | 0.104 | 2.17× | 0.207 | 4.31× | ok |
| CoyoteBench/lpbench | 0.046 | 0.105 | 2.28× | 0.189 | 4.11× | ok |
| DOE/HACCKernels | 0.182 | 0.535 | 2.94× | 0.602 | 3.31× | ok |
| DOE/HPCCG | 1.080 | 2.436 | 2.26× | 3.569 | 3.30× | ok |
| DOE/PENNANT | 2.250 | 6.573 | 2.92× | 8.089 | 3.60× | ok |
| DOE/miniFE | 1.256 | 3.384 | 2.69× | 4.013 | 3.20× | ok |
| Misc-C++-EH/spirit | 0.882 | 3.609 | 4.09× | 4.015 | 4.55× | ok |
| Misc-C++-Large/ray | 0.204 | 0.507 | 2.49× | 0.698 | 3.42× | ok |
| Misc-C++-Large/sphereflake | 0.171 | 0.371 | 2.17× | 0.541 | 3.16× | ok |
| Misc-C++/bigfib | 0.216 | 0.650 | 3.01× | 0.633 | 2.93× | ok |
| Misc-C++/oopack_v1p8 | 0.054 | 0.132 | 2.44× | 0.182 | 3.37× | ok |
| Misc-C++/stepanov_container | 0.291 | 0.846 | 2.91× | 1.093 | 3.76× | ok |
| Misc-C++/stepanov_v1p2 | 0.051 | 0.196 | 3.84× | 0.164 | 3.22× | ok |
| PAQ8p | 0.118 | 0.644 | 5.46× | 0.449 | 3.81× | ok |
| Prolangs-C++/life | 0.005 | 0.045 | — | 0.039 | — | ok |
| Prolangs-C++/ocean | 0.017 | 0.093 | 5.47× | 0.074 | 4.35× | ok |
| Prolangs-C++/primes | 0.010 | 0.032 | 3.20× | 0.036 | 3.60× | ok |
| Shootout-C++-EH/except | 0.111 | 0.252 | 2.27× | 0.428 | 3.86× | ok |
| Shootout-C++/ackermann | 0.112 | 0.236 | 2.11× | 0.373 | 3.33× | ok |
| Shootout-C++/ary3 | 0.167 | 0.356 | 2.13× | 0.506 | 3.03× | ok |
| Shootout-C++/fibo | 0.109 | 0.235 | 2.16× | 0.370 | 3.39× | ok |
| Shootout-C++/hash | 0.230 | 0.424 | 1.84× | 0.539 | 2.34× | ok |
| Shootout-C++/hash2 | 0.220 | 0.561 | 2.55× | 0.754 | 3.43× | ok |
| Shootout-C++/heapsort | 0.142 | 0.274 | 1.93× | 0.444 | 3.13× | ok |
| Shootout-C++/lists | 0.122 | 0.320 | 2.62× | 0.402 | 3.30× | ok |
| Shootout-C++/lists1 | 0.140 | 0.367 | 2.62× | 0.457 | 3.26× | ok |
| Shootout-C++/matrix | 0.150 | 0.234 | 1.56× | 0.369 | 2.46× | ok |
| Shootout-C++/methcall | 0.110 | 0.295 | 2.68× | 0.372 | 3.38× | ok |
| Shootout-C++/moments | 0.149 | 0.383 | 2.57× | 0.499 | 3.35× | ok |
| Shootout-C++/random | 0.143 | 0.269 | 1.88× | 0.449 | 3.14× | ok |
| Shootout-C++/sieve | 0.137 | 0.374 | 2.73× | 0.555 | 4.05× | ok |
| SmallPT | 0.044 | 0.133 | 3.02× | 0.137 | 3.11× | ok |
| Stanford/Bubblesort | 0.014 | 0.041 | 2.93× | 0.047 | 3.36× | ok |
| Stanford/FloatMM | 0.014 | 0.043 | 3.07× | 0.050 | 3.57× | ok |
| Stanford/Puzzle | 0.016 | 0.050 | 3.12× | 0.051 | 3.19× | ok |
| Stanford/Treesort | 0.014 | 0.044 | 3.14× | 0.052 | 3.71× | ok |
| bg/binarytrees/2 | 0.110 | 0.237 | 2.15× | 0.433 | 3.94× | ok |
| bg/fannkuchredux/3 | 0.058 | 0.119 | 2.05× | 0.150 | 2.59× | ok |
| bg/fasta/1 | 0.087 | 0.215 | 2.47× | 0.241 | 2.77× | ok |
| bg/fasta/2 | 0.085 | 0.188 | 2.21× | 0.245 | 2.88× | ok |
| bg/fasta/3 | 0.128 | 0.281 | 2.20× | 0.412 | 3.22× | ok |
| bg/fasta/4 | 0.116 | 0.235 | 2.03× | 0.359 | 3.09× | ok |
| bg/fasta/6 | 0.209 | 0.568 | 2.72× | 0.732 | 3.50× | ok |
| bg/mandelbrot/0 | 0.237 | 0.667 | 2.81× | 0.782 | 3.30× | ok |
| bg/mandelbrot/2 | 0.136 | 0.333 | 2.45× | 0.456 | 3.35× | ok |
| bg/mandelbrot/3 | 0.144 | 0.308 | 2.14× | 0.490 | 3.40× | ok |
| bg/mandelbrot/5 | 0.067 | 0.153 | 2.28× | 0.216 | 3.22× | ok |
| bg/mandelbrot/7 | 0.073 | 0.186 | 2.55× | 0.229 | 3.14× | ok |
| bg/mandelbrot/9 | 0.067 | 0.167 | 2.49× | 0.198 | 2.96× | ok |
| bg/nbody/1 | 0.048 | 0.150 | 3.12× | 0.178 | 3.71× | ok |
| bg/nbody/2 | 0.042 | 0.103 | 2.45× | 0.157 | 3.74× | ok |
| bg/nbody/3 | 0.045 | 0.101 | 2.24× | 0.151 | 3.36× | ok |
| bg/nbody/6 | 0.046 | 0.139 | 3.02× | 0.165 | 3.59× | ok |
| bg/pidigits/4 | 0.201 | 0.466 | 2.32× | 0.697 | 3.47× | ok |
| bg/pidigits/5 | 0.130 | 0.257 | 1.98× | 0.448 | 3.45× | ok |
| bg/revcomp/1 | 0.131 | 0.324 | 2.47× | 0.549 | 4.19× | ok |
| bg/revcomp/5 | 0.136 | 0.383 | 2.82× | 0.512 | 3.76× | ok |
| bg/spectralnorm/1 | 0.203 | 0.398 | 1.96× | 0.771 | 3.80× | ok |
| box2d | 2.590 | 7.030 | 2.71× | 9.880 | 3.81× | ok |
| fmt | 0.949 | 3.331 | 3.51× | 2.994 | 3.15× | ok |
| hexxagon | 0.393 | 1.100 | 2.80× | 1.588 | 4.04× | ok |
| lambda | 0.081 | 0.484 | 5.98× | 0.385 | 4.75× | ok |
| minisat | 0.117 | 0.469 | 4.01× | 0.358 | 3.06× | ok |
| nlohmann-json | 0.671 | 2.970 | 4.43× | 2.883 | 4.30× | ok |
| pugixml | 0.450 | 1.745 | 3.88× | 1.959 | 4.35× | ok |
| pugixml-tests | 5.624 | 22.170 | 3.94× | 24.456 | 4.35× | ok |
| rapidjson | 0.216 | 0.691 | 3.20× | 0.744 | 3.44× | ok |
| re2 | 5.441 | 15.786 | 2.90× | 12.169 | 2.24× | ok |
| re2-test-re2 | 8.389 | 23.772 | 2.83× | 30.031 | 3.58× | ok |
| re2-test-search | 9.315 | 22.204 | 2.38× | 30.239 | 3.25× | ok |
| tramp3d-v4 | 1.071 | 12.471 | 11.64× | 4.610 | 4.30× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.183 | 1.483 | 8.10× | 1.001 | 5.47× | ok |
| Adobe-C++/loop_unroll | 0.671 | 7.756 | 11.56× | 6.650 | 9.91× | ok |
| Adobe-C++/simple_types_constant_folding | 0.383 | 4.112 | 10.74× | 3.335 | 8.71× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.306 | 3.258 | 10.65× | 2.692 | 8.80× | ok |
| Adobe-C++/stepanov_abstraction | 0.179 | 1.460 | 8.16× | 0.897 | 5.01× | ok |
| Adobe-C++/stepanov_vector | 0.213 | 1.971 | 9.25× | 0.845 | 3.97× | ok |
| Bullet | 10.507 | 54.620 | 5.20× | 46.316 | 4.41× | ok |
| CLAMR | 6.155 | 35.234 | 5.72× | 30.419 | 4.94× | ok |
| CoyoteBench/almabench | 0.050 | 0.226 | 4.52× | 0.190 | 3.80× | ok |
| CoyoteBench/fftbench | 0.257 | 0.728 | 2.83× | 0.692 | 2.69× | ok |
| CoyoteBench/huffbench | 0.060 | 0.274 | 4.57× | 0.206 | 3.43× | ok |
| CoyoteBench/lpbench | 0.076 | 0.241 | 3.17× | 0.409 | 5.38× | ok |
| DOE/HACCKernels | 0.204 | 0.575 | 2.82× | 0.665 | 3.26× | ok |
| DOE/HPCCG | 1.151 | 3.647 | 3.17× | 5.465 | 4.75× | ok |
| DOE/PENNANT | 2.912 | 8.842 | 3.04× | 10.287 | 3.53× | ok |
| DOE/miniFE | 1.448 | 5.968 | 4.12× | 6.775 | 4.68× | ok |
| Misc-C++-EH/spirit | 0.979 | 5.498 | 5.62× | 5.365 | 5.48× | ok |
| Misc-C++-Large/ray | 0.229 | 0.778 | 3.40× | 0.767 | 3.35× | ok |
| Misc-C++-Large/sphereflake | 0.179 | 1.217 | 6.80× | 0.792 | 4.42× | ok |
| Misc-C++/bigfib | 0.212 | 0.873 | 4.12× | 0.809 | 3.82× | ok |
| Misc-C++/oopack_v1p8 | 0.064 | 0.244 | 3.81× | 0.285 | 4.45× | ok |
| Misc-C++/stepanov_container | 0.370 | 1.535 | 4.15× | 1.367 | 3.69× | ok |
| Misc-C++/stepanov_v1p2 | 0.062 | 0.317 | 5.11× | 0.285 | 4.60× | ok |
| PAQ8p | 0.444 | 5.934 | 13.36× | 2.729 | 6.15× | ok |
| Prolangs-C++/life | 0.014 | 0.158 | 11.29× | 0.101 | 7.21× | ok |
| Prolangs-C++/ocean | 0.033 | 0.284 | 8.61× | 0.171 | 5.18× | ok |
| Prolangs-C++/primes | 0.010 | 0.059 | 5.90× | 0.047 | 4.70× | ok |
| Shootout-C++-EH/except | 0.114 | 0.296 | 2.60× | 0.498 | 4.37× | ok |
| Shootout-C++/ackermann | 0.116 | 0.287 | 2.47× | 0.369 | 3.18× | ok |
| Shootout-C++/ary3 | 0.130 | 0.445 | 3.42× | 0.635 | 4.88× | ok |
| Shootout-C++/fibo | 0.165 | 0.298 | 1.81× | 0.382 | 2.32× | ok |
| Shootout-C++/hash | 0.180 | 0.544 | 3.02× | 0.656 | 3.64× | ok |
| Shootout-C++/hash2 | 0.246 | 0.649 | 2.64× | 0.745 | 3.03× | ok |
| Shootout-C++/heapsort | 0.149 | 0.324 | 2.17× | 0.458 | 3.07× | ok |
| Shootout-C++/lists | 0.127 | 0.338 | 2.66× | 0.451 | 3.55× | ok |
| Shootout-C++/lists1 | 0.148 | 0.431 | 2.91× | 0.511 | 3.45× | ok |
| Shootout-C++/matrix | 0.126 | 0.322 | 2.56× | 0.495 | 3.93× | ok |
| Shootout-C++/methcall | 0.110 | 0.288 | 2.62× | 0.394 | 3.58× | ok |
| Shootout-C++/moments | 0.163 | 0.465 | 2.85× | 0.582 | 3.57× | ok |
| Shootout-C++/random | 0.148 | 0.301 | 2.03× | 0.471 | 3.18× | ok |
| Shootout-C++/sieve | 0.148 | 0.340 | 2.30× | 0.567 | 3.83× | ok |
| SmallPT | 0.057 | 0.409 | 7.18× | 0.281 | 4.93× | ok |
| Stanford/Bubblesort | 0.017 | 0.075 | 4.41× | 0.070 | 4.12× | ok |
| Stanford/FloatMM | 0.018 | 0.090 | 5.00× | 0.094 | 5.22× | ok |
| Stanford/Puzzle | 0.031 | 0.169 | 5.45× | 0.170 | 5.48× | ok |
| Stanford/Treesort | 0.020 | 0.119 | 5.95× | 0.077 | 3.85× | ok |
| bg/binarytrees/2 | 0.118 | 0.609 | 5.16× | 0.412 | 3.49× | ok |
| bg/fannkuchredux/3 | 0.064 | 0.189 | 2.95× | 0.220 | 3.44× | ok |
| bg/fasta/1 | 0.096 | 0.260 | 2.71× | 0.302 | 3.15× | ok |
| bg/fasta/2 | 0.090 | 0.239 | 2.66× | 0.292 | 3.24× | ok |
| bg/fasta/3 | 0.131 | 0.356 | 2.72× | 0.460 | 3.51× | ok |
| bg/fasta/4 | 0.121 | 0.282 | 2.33× | 0.395 | 3.26× | ok |
| bg/fasta/6 | 0.258 | 0.657 | 2.55× | 1.014 | 3.93× | ok |
| bg/mandelbrot/0 | 0.265 | 0.936 | 3.53× | 1.014 | 3.83× | ok |
| bg/mandelbrot/2 | 0.152 | 0.406 | 2.67× | 0.512 | 3.37× | ok |
| bg/mandelbrot/3 | 0.176 | 0.386 | 2.19× | 0.521 | 2.96× | ok |
| bg/mandelbrot/5 | 0.091 | 0.203 | 2.23× | 0.250 | 2.75× | ok |
| bg/mandelbrot/7 | 0.084 | 0.280 | 3.33× | 0.285 | 3.39× | ok |
| bg/mandelbrot/9 | 0.076 | 0.261 | 3.43× | 0.257 | 3.38× | ok |
| bg/nbody/1 | 0.056 | 0.232 | 4.14× | 0.254 | 4.54× | ok |
| bg/nbody/2 | 0.048 | 0.193 | 4.02× | 0.192 | 4.00× | ok |
| bg/nbody/3 | 0.052 | 0.178 | 3.42× | 0.177 | 3.40× | ok |
| bg/nbody/6 | 0.057 | 0.250 | 4.39× | 0.343 | 6.02× | ok |
| bg/pidigits/4 | 0.212 | 0.504 | 2.38× | 0.927 | 4.37× | ok |
| bg/pidigits/5 | 0.134 | 0.300 | 2.24× | 0.573 | 4.28× | ok |
| bg/revcomp/1 | 0.142 | 0.364 | 2.56× | 0.602 | 4.24× | ok |
| bg/revcomp/5 | 0.144 | 0.354 | 2.46× | 0.551 | 3.83× | ok |
| bg/spectralnorm/1 | 0.219 | 0.525 | 2.40× | 0.760 | 3.47× | ok |
| box2d | 3.154 | 11.326 | 3.59× | 11.773 | 3.73× | ok |
| fmt | 1.400 | 7.857 | 5.61× | 5.564 | 3.97× | ok |
| hexxagon | 0.495 | 1.704 | 3.44× | 2.007 | 4.05× | ok |
| lambda | 0.163 | 1.675 | 10.28× | 0.951 | 5.83× | ok |
| minisat | 0.217 | 1.462 | 6.74× | 1.109 | 5.11× | ok |
| nlohmann-json | 1.097 | 5.149 | 4.69× | 4.695 | 4.28× | ok |
| pugixml | 1.097 | 6.948 | 6.33× | 6.114 | 5.57× | ok |
| pugixml-tests | 8.868 | 51.283 | 5.78× | 41.687 | 4.70× | ok |
| rapidjson | 0.367 | 1.908 | 5.20× | 1.296 | 3.53× | ok |
| re2 | 5.134 | 26.932 | 5.25× | 16.633 | 3.24× | ok |
| re2-test-re2 | 9.993 | 41.315 | 4.13× | 42.972 | 4.30× | ok |
| re2-test-search | 8.123 | 37.617 | 4.63× | 33.585 | 4.13× | ok |
| tramp3d-v4 | 3.358 | 23.069 | 6.87× | 20.541 | 6.12× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.104 | 0.229 | 2.20× | 0.412 | 3.96× | ok |
| Adobe-C++/loop_unroll | 0.058 | 0.171 | 2.95× | 0.212 | 3.66× | ok |
| Adobe-C++/simple_types_constant_folding | 0.065 | 0.188 | 2.89× | 0.226 | 3.48× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.063 | 0.159 | 2.52× | 0.197 | 3.13× | ok |
| Adobe-C++/stepanov_abstraction | 0.052 | 0.116 | 2.23× | 0.175 | 3.37× | ok |
| Adobe-C++/stepanov_vector | 0.099 | 0.198 | 2.00× | 0.322 | 3.25× | ok |
| Bullet | 7.544 | 16.877 | 2.24× | 24.025 | 3.18× | ok |
| CLAMR | 3.356 | 7.512 | 2.24× | 11.216 | 3.34× | ok |
| CoyoteBench/almabench | 0.044 | 0.092 | 2.09× | 0.132 | 3.00× | ok |
| CoyoteBench/fftbench | 0.181 | 0.421 | 2.33× | 0.503 | 2.78× | ok |
| CoyoteBench/huffbench | 0.047 | 0.091 | 1.94× | 0.200 | 4.26× | ok |
| CoyoteBench/lpbench | 0.045 | 0.087 | 1.93× | 0.188 | 4.18× | ok |
| DOE/HACCKernels | 0.178 | 0.490 | 2.75× | 0.558 | 3.13× | ok |
| DOE/HPCCG | 1.012 | 2.193 | 2.17× | 3.302 | 3.26× | ok |
| DOE/PENNANT | 2.165 | 5.106 | 2.36× | 8.163 | 3.77× | ok |
| DOE/miniFE | 1.148 | 2.299 | 2.00× | 3.503 | 3.05× | ok |
| Misc-C++-EH/spirit | 0.469 | 1.312 | 2.80× | 2.357 | 5.03× | ok |
| Misc-C++-Large/ray | 0.201 | 0.435 | 2.16× | 0.684 | 3.40× | ok |
| Misc-C++-Large/sphereflake | 0.161 | 0.331 | 2.06× | 0.511 | 3.17× | ok |
| Misc-C++/bigfib | 0.165 | 0.456 | 2.76× | 0.560 | 3.39× | ok |
| Misc-C++/oopack_v1p8 | 0.060 | 0.097 | 1.62× | 0.167 | 2.78× | ok |
| Misc-C++/stepanov_container | 0.260 | 0.529 | 2.03× | 1.096 | 4.22× | ok |
| Misc-C++/stepanov_v1p2 | 0.047 | 0.110 | 2.34× | 0.136 | 2.89× | ok |
| PAQ8p | 0.082 | 0.180 | 2.20× | 0.284 | 3.46× | ok |
| Prolangs-C++/life | 0.004 | 0.015 | — | 0.027 | — | ok |
| Prolangs-C++/ocean | 0.014 | 0.036 | 2.57× | 0.050 | 3.57× | ok |
| Prolangs-C++/primes | 0.010 | 0.023 | 2.30× | 0.033 | 3.30× | ok |
| Shootout-C++-EH/except | 0.108 | 0.241 | 2.23× | 0.384 | 3.56× | ok |
| Shootout-C++/ackermann | 0.112 | 0.244 | 2.18× | 0.373 | 3.33× | ok |
| Shootout-C++/ary3 | 0.160 | 0.332 | 2.08× | 0.491 | 3.07× | ok |
| Shootout-C++/fibo | 0.107 | 0.236 | 2.21× | 0.357 | 3.34× | ok |
| Shootout-C++/hash | 0.217 | 0.335 | 1.54× | 0.487 | 2.24× | ok |
| Shootout-C++/hash2 | 0.213 | 0.454 | 2.13× | 0.670 | 3.15× | ok |
| Shootout-C++/heapsort | 0.134 | 0.278 | 2.07× | 0.426 | 3.18× | ok |
| Shootout-C++/lists | 0.120 | 0.273 | 2.28× | 0.368 | 3.07× | ok |
| Shootout-C++/lists1 | 0.132 | 0.312 | 2.36× | 0.419 | 3.17× | ok |
| Shootout-C++/matrix | 0.133 | 0.235 | 1.77× | 0.363 | 2.73× | ok |
| Shootout-C++/methcall | 0.111 | 0.254 | 2.29× | 0.360 | 3.24× | ok |
| Shootout-C++/moments | 0.144 | 0.309 | 2.15× | 0.466 | 3.24× | ok |
| Shootout-C++/random | 0.144 | 0.277 | 1.92× | 0.420 | 2.92× | ok |
| Shootout-C++/sieve | 0.131 | 0.311 | 2.37× | 0.517 | 3.95× | ok |
| SmallPT | 0.042 | 0.090 | 2.14× | 0.128 | 3.05× | ok |
| Stanford/Bubblesort | 0.014 | 0.037 | 2.64× | 0.045 | 3.21× | ok |
| Stanford/FloatMM | 0.014 | 0.037 | 2.64× | 0.047 | 3.36× | ok |
| Stanford/Puzzle | 0.015 | 0.038 | 2.53× | 0.047 | 3.13× | ok |
| Stanford/Treesort | 0.014 | 0.037 | 2.64× | 0.047 | 3.36× | ok |
| bg/binarytrees/2 | 0.110 | 0.241 | 2.19× | 0.376 | 3.42× | ok |
| bg/fannkuchredux/3 | 0.057 | 0.105 | 1.84× | 0.140 | 2.46× | ok |
| bg/fasta/1 | 0.085 | 0.181 | 2.13× | 0.294 | 3.46× | ok |
| bg/fasta/2 | 0.083 | 0.155 | 1.87× | 0.229 | 2.76× | ok |
| bg/fasta/3 | 0.127 | 0.270 | 2.13× | 0.394 | 3.10× | ok |
| bg/fasta/4 | 0.118 | 0.230 | 1.95× | 0.411 | 3.48× | ok |
| bg/fasta/6 | 0.193 | 0.417 | 2.16× | 0.645 | 3.34× | ok |
| bg/mandelbrot/0 | 0.211 | 0.564 | 2.67× | 0.685 | 3.25× | ok |
| bg/mandelbrot/2 | 0.137 | 0.303 | 2.21× | 0.425 | 3.10× | ok |
| bg/mandelbrot/3 | 0.148 | 0.303 | 2.05× | 0.472 | 3.19× | ok |
| bg/mandelbrot/5 | 0.065 | 0.128 | 1.97× | 0.193 | 2.97× | ok |
| bg/mandelbrot/7 | 0.069 | 0.139 | 2.01× | 0.203 | 2.94× | ok |
| bg/mandelbrot/9 | 0.065 | 0.125 | 1.92× | 0.189 | 2.91× | ok |
| bg/nbody/1 | 0.045 | 0.091 | 2.02× | 0.152 | 3.38× | ok |
| bg/nbody/2 | 0.043 | 0.086 | 2.00× | 0.130 | 3.02× | ok |
| bg/nbody/3 | 0.045 | 0.082 | 1.82× | 0.137 | 3.04× | ok |
| bg/nbody/6 | 0.043 | 0.085 | 1.98× | 0.158 | 3.67× | ok |
| bg/pidigits/4 | 0.180 | 0.430 | 2.39× | 0.647 | 3.59× | ok |
| bg/pidigits/5 | 0.121 | 0.250 | 2.07× | 0.400 | 3.31× | ok |
| bg/revcomp/1 | 0.129 | 0.268 | 2.08× | 0.494 | 3.83× | ok |
| bg/revcomp/5 | 0.130 | 0.338 | 2.60× | 0.424 | 3.26× | ok |
| bg/spectralnorm/1 | 0.172 | 0.362 | 2.10× | 0.538 | 3.13× | ok |
| box2d | 2.422 | 5.257 | 2.17× | 9.890 | 4.08× | ok |
| fmt | 0.759 | 1.734 | 2.28× | 2.442 | 3.22× | ok |
| hexxagon | 0.392 | 1.001 | 2.55× | 1.448 | 3.69× | ok |
| lambda | 0.065 | 0.221 | 3.40× | 0.306 | 4.71× | ok |
| minisat | 0.093 | 0.227 | 2.44× | 0.269 | 2.89× | ok |
| nlohmann-json | 0.638 | 1.422 | 2.23× | 2.078 | 3.26× | ok |
| pugixml | 0.375 | 0.712 | 1.90× | 1.346 | 3.59× | ok |
| pugixml-tests | 5.142 | 12.209 | 2.37× | 18.969 | 3.69× | ok |
| rapidjson | 0.185 | 0.365 | 1.97× | 0.583 | 3.15× | ok |
| re2 | 5.046 | 10.915 | 2.16× | 10.636 | 2.11× | ok |
| re2-test-re2 | 7.592 | 16.857 | 2.22× | 25.047 | 3.30× | ok |
| re2-test-search | 8.523 | 15.852 | 1.86× | 27.459 | 3.22× | ok |
| tramp3d-v4 | 0.631 | 3.389 | 5.37× | 2.721 | 4.31× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
