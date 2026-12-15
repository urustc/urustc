# Public benchmarks: AMD EPYC

Measured compiler: [`069122bb3`](https://github.com/urustc/urustc/commit/069122bb3d491f470a833522feeac5bc5af0d313) · [CI run](https://github.com/urustc/urustc/actions/runs/49475905390) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V74 80-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.20× | 79 | 2.90× | 79 |
| Compile CPU, `-O0` | 2.99× | 79 | 3.11× | 79 |
| Compile CPU, `-O3` | 4.18× | 81 | 3.84× | 81 |
| Compile peak RSS, `-O0` | 1.44× | 81 | 2.31× | 81 |
| Compile peak RSS, `-O3` | 1.71× | 81 | 2.42× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.97× | 81 | 0.93× | 81 |
| Run CPU, `-O0` | 1.22× | 81 | 1.26× | 81 |
| Run CPU, `-O3` | 1.04× | 81 | 1.02× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.949 to 1.048; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.78× |
| bg/spectralnorm/1 | 0.83× |
| bg/nbody/2 | 0.86× |
| bg/nbody/3 | 0.87× |
| bg/mandelbrot/7 | 0.88× |
| bg/mandelbrot/9 | 0.89× |
| bg/mandelbrot/5 | 0.89× |
| CoyoteBench/fftbench | 0.89× |
| DOE/PENNANT | 0.90× |
| bg/mandelbrot/2 | 0.93× |

## Compile CPU times

Times are CPU seconds, excluding linking. Speed is reference time divided by cppgm time; higher is better. Every program is listed. Missing times show a dash. Ratios are omitted for failed programs or when either time is below 10 ms.

Compilation is measured once per compiler and level; the ABBA/BAAB repetitions apply to generated-program execution and self-built compiler speed.

### O0 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.108 | 0.374 | 3.46× | 0.284 | 2.63× | ok |
| Adobe-C++/loop_unroll | 0.080 | 0.769 | 9.61× | 0.295 | 3.69× | ok |
| Adobe-C++/simple_types_constant_folding | 0.082 | 0.903 | 11.01× | 0.373 | 4.55× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.076 | 0.645 | 8.49× | 0.402 | 5.29× | ok |
| Adobe-C++/stepanov_abstraction | 0.063 | 0.277 | 4.40× | 0.233 | 3.70× | ok |
| Adobe-C++/stepanov_vector | 0.105 | 0.417 | 3.97× | 0.339 | 3.23× | ok |
| Bullet | 8.229 | 26.336 | 3.20× | 24.045 | 2.92× | ok |
| CLAMR | 3.545 | 13.495 | 3.81× | 11.731 | 3.31× | ok |
| CoyoteBench/almabench | 0.046 | 0.105 | 2.28× | 0.117 | 2.54× | ok |
| CoyoteBench/fftbench | 0.164 | 0.366 | 2.23× | 0.522 | 3.18× | ok |
| CoyoteBench/huffbench | 0.046 | 0.122 | 2.65× | 0.112 | 2.43× | ok |
| CoyoteBench/lpbench | 0.044 | 0.108 | 2.45× | 0.118 | 2.68× | ok |
| DOE/HACCKernels | 0.160 | 0.382 | 2.39× | 0.489 | 3.06× | ok |
| DOE/HPCCG | 0.993 | 2.410 | 2.43× | 3.814 | 3.84× | ok |
| DOE/PENNANT | 2.386 | 5.578 | 2.34× | 6.333 | 2.65× | ok |
| DOE/miniFE | 1.115 | 2.771 | 2.49× | 3.838 | 3.44× | ok |
| Misc-C++-EH/spirit | 0.728 | 3.993 | 5.48× | 2.560 | 3.52× | ok |
| Misc-C++-Large/ray | 0.146 | 0.388 | 2.66× | 0.446 | 3.05× | ok |
| Misc-C++-Large/sphereflake | 0.136 | 0.310 | 2.28× | 0.385 | 2.83× | ok |
| Misc-C++/bigfib | 0.182 | 0.513 | 2.82× | 0.605 | 3.32× | ok |
| Misc-C++/oopack_v1p8 | 0.052 | 0.141 | 2.71× | 0.194 | 3.73× | ok |
| Misc-C++/stepanov_container | 0.241 | 0.780 | 3.24× | 0.731 | 3.03× | ok |
| Misc-C++/stepanov_v1p2 | 0.047 | 0.187 | 3.98× | 0.145 | 3.09× | ok |
| PAQ8p | 0.104 | 0.680 | 6.54× | 0.353 | 3.39× | ok |
| Prolangs-C++/life | 0.005 | 0.044 | — | 0.037 | — | ok |
| Prolangs-C++/ocean | 0.016 | 0.090 | 5.62× | 0.065 | 4.06× | ok |
| Prolangs-C++/primes | 0.008 | 0.035 | — | 0.036 | — | ok |
| Shootout-C++-EH/except | 0.109 | 0.233 | 2.14× | 0.324 | 2.97× | ok |
| Shootout-C++/ackermann | 0.111 | 0.228 | 2.05× | 0.316 | 2.85× | ok |
| Shootout-C++/ary3 | 0.126 | 0.313 | 2.48× | 0.391 | 3.10× | ok |
| Shootout-C++/fibo | 0.126 | 0.226 | 1.79× | 0.398 | 3.16× | ok |
| Shootout-C++/hash | 0.162 | 0.450 | 2.78× | 0.435 | 2.69× | ok |
| Shootout-C++/hash2 | 0.160 | 0.419 | 2.62× | 0.457 | 2.86× | ok |
| Shootout-C++/heapsort | 0.119 | 0.290 | 2.44× | 0.367 | 3.08× | ok |
| Shootout-C++/lists | 0.116 | 0.279 | 2.41× | 0.371 | 3.20× | ok |
| Shootout-C++/lists1 | 0.139 | 0.341 | 2.45× | 0.388 | 2.79× | ok |
| Shootout-C++/matrix | 0.108 | 0.223 | 2.06× | 0.318 | 2.94× | ok |
| Shootout-C++/methcall | 0.114 | 0.223 | 1.96× | 0.332 | 2.91× | ok |
| Shootout-C++/moments | 0.148 | 0.365 | 2.47× | 0.398 | 2.69× | ok |
| Shootout-C++/random | 0.137 | 0.287 | 2.09× | 0.387 | 2.82× | ok |
| Shootout-C++/sieve | 0.132 | 0.341 | 2.58× | 0.417 | 3.16× | ok |
| SmallPT | 0.046 | 0.132 | 2.87× | 0.124 | 2.70× | ok |
| Stanford/Bubblesort | 0.013 | 0.041 | 3.15× | 0.044 | 3.38× | ok |
| Stanford/FloatMM | 0.014 | 0.043 | 3.07× | 0.045 | 3.21× | ok |
| Stanford/Puzzle | 0.014 | 0.053 | 3.79× | 0.045 | 3.21× | ok |
| Stanford/Treesort | 0.013 | 0.042 | 3.23× | 0.043 | 3.31× | ok |
| bg/binarytrees/2 | 0.109 | 0.219 | 2.01× | 0.311 | 2.85× | ok |
| bg/fannkuchredux/3 | 0.052 | 0.101 | 1.94× | 0.127 | 2.44× | ok |
| bg/fasta/1 | 0.079 | 0.179 | 2.27× | 0.205 | 2.59× | ok |
| bg/fasta/2 | 0.080 | 0.180 | 2.25× | 0.217 | 2.71× | ok |
| bg/fasta/3 | 0.123 | 0.264 | 2.15× | 0.347 | 2.82× | ok |
| bg/fasta/4 | 0.114 | 0.220 | 1.93× | 0.292 | 2.56× | ok |
| bg/fasta/6 | 0.197 | 0.569 | 2.89× | 0.627 | 3.18× | ok |
| bg/mandelbrot/0 | 0.226 | 0.636 | 2.81× | 0.677 | 3.00× | ok |
| bg/mandelbrot/2 | 0.131 | 0.316 | 2.41× | 0.541 | 4.13× | ok |
| bg/mandelbrot/3 | 0.145 | 0.294 | 2.03× | 0.410 | 2.83× | ok |
| bg/mandelbrot/5 | 0.067 | 0.167 | 2.49× | 0.180 | 2.69× | ok |
| bg/mandelbrot/7 | 0.078 | 0.165 | 2.12× | 0.197 | 2.53× | ok |
| bg/mandelbrot/9 | 0.066 | 0.166 | 2.52× | 0.178 | 2.70× | ok |
| bg/nbody/1 | 0.045 | 0.148 | 3.29× | 0.143 | 3.18× | ok |
| bg/nbody/2 | 0.039 | 0.102 | 2.62× | 0.112 | 2.87× | ok |
| bg/nbody/3 | 0.042 | 0.100 | 2.38× | 0.120 | 2.86× | ok |
| bg/nbody/6 | 0.044 | 0.145 | 3.30× | 0.132 | 3.00× | ok |
| bg/pidigits/4 | 0.182 | 0.427 | 2.35× | 0.563 | 3.09× | ok |
| bg/pidigits/5 | 0.134 | 0.255 | 1.90× | 0.358 | 2.67× | ok |
| bg/revcomp/1 | 0.126 | 0.337 | 2.67× | 0.382 | 3.03× | ok |
| bg/revcomp/5 | 0.113 | 0.283 | 2.50× | 0.336 | 2.97× | ok |
| bg/spectralnorm/1 | 0.185 | 0.432 | 2.34× | 0.576 | 3.11× | ok |
| box2d | 2.232 | 6.672 | 2.99× | 8.765 | 3.93× | ok |
| fmt | 0.736 | 3.083 | 4.19× | 2.813 | 3.82× | ok |
| hexxagon | 0.430 | 0.974 | 2.27× | 1.150 | 2.67× | ok |
| lambda | 0.082 | 0.454 | 5.54× | 0.352 | 4.29× | ok |
| minisat | 0.100 | 0.457 | 4.57× | 0.348 | 3.48× | ok |
| nlohmann-json | 0.537 | 2.472 | 4.60× | 2.759 | 5.14× | ok |
| pugixml | 0.442 | 1.982 | 4.48× | 1.355 | 3.07× | ok |
| pugixml-tests | 5.713 | 21.253 | 3.72× | 19.670 | 3.44× | ok |
| rapidjson | 0.185 | 0.629 | 3.40× | 0.604 | 3.26× | ok |
| re2 | 5.032 | 15.129 | 3.01× | 10.488 | 2.08× | ok |
| re2-test-re2 | 7.529 | 22.295 | 2.96× | 24.952 | 3.31× | ok |
| re2-test-search | 7.063 | 21.172 | 3.00× | 20.331 | 2.88× | ok |
| tramp3d-v4 | 1.016 | 10.765 | 10.60× | 3.891 | 3.83× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.159 | 1.243 | 7.82× | 0.896 | 5.64× | ok |
| Adobe-C++/loop_unroll | 0.616 | 7.452 | 12.10× | 6.028 | 9.79× | ok |
| Adobe-C++/simple_types_constant_folding | 0.353 | 3.930 | 11.13× | 3.212 | 9.10× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.348 | 3.128 | 8.99× | 2.673 | 7.68× | ok |
| Adobe-C++/stepanov_abstraction | 0.150 | 1.653 | 11.02× | 0.823 | 5.49× | ok |
| Adobe-C++/stepanov_vector | 0.163 | 1.993 | 12.23× | 0.753 | 4.62× | ok |
| Bullet | 9.082 | 52.471 | 5.78× | 40.464 | 4.46× | ok |
| CLAMR | 5.918 | 33.306 | 5.63× | 27.530 | 4.65× | ok |
| CoyoteBench/almabench | 0.048 | 0.265 | 5.52× | 0.157 | 3.27× | ok |
| CoyoteBench/fftbench | 0.185 | 0.584 | 3.16× | 0.624 | 3.37× | ok |
| CoyoteBench/huffbench | 0.060 | 0.325 | 5.42× | 0.183 | 3.05× | ok |
| CoyoteBench/lpbench | 0.053 | 0.245 | 4.62× | 0.260 | 4.91× | ok |
| DOE/HACCKernels | 0.181 | 0.528 | 2.92× | 0.571 | 3.15× | ok |
| DOE/HPCCG | 1.021 | 3.353 | 3.28× | 4.361 | 4.27× | ok |
| DOE/PENNANT | 2.704 | 8.539 | 3.16× | 8.505 | 3.15× | ok |
| DOE/miniFE | 1.273 | 5.691 | 4.47× | 4.742 | 3.73× | ok |
| Misc-C++-EH/spirit | 0.884 | 5.364 | 6.07× | 5.233 | 5.92× | ok |
| Misc-C++-Large/ray | 0.161 | 0.656 | 4.07× | 0.525 | 3.26× | ok |
| Misc-C++-Large/sphereflake | 0.156 | 1.006 | 6.45× | 0.629 | 4.03× | ok |
| Misc-C++/bigfib | 0.216 | 0.761 | 3.52× | 0.779 | 3.61× | ok |
| Misc-C++/oopack_v1p8 | 0.067 | 0.260 | 3.88× | 0.309 | 4.61× | ok |
| Misc-C++/stepanov_container | 0.359 | 1.218 | 3.39× | 1.238 | 3.45× | ok |
| Misc-C++/stepanov_v1p2 | 0.060 | 0.316 | 5.27× | 0.292 | 4.87× | ok |
| PAQ8p | 0.419 | 5.679 | 13.55× | 2.247 | 5.36× | ok |
| Prolangs-C++/life | 0.012 | 0.136 | 11.33× | 0.088 | 7.33× | ok |
| Prolangs-C++/ocean | 0.028 | 0.269 | 9.61× | 0.154 | 5.50× | ok |
| Prolangs-C++/primes | 0.010 | 0.049 | 4.90× | 0.047 | 4.70× | ok |
| Shootout-C++-EH/except | 0.112 | 0.273 | 2.44× | 0.339 | 3.03× | ok |
| Shootout-C++/ackermann | 0.114 | 0.285 | 2.50× | 0.337 | 2.96× | ok |
| Shootout-C++/ary3 | 0.133 | 0.339 | 2.55× | 0.463 | 3.48× | ok |
| Shootout-C++/fibo | 0.135 | 0.328 | 2.43× | 0.328 | 2.43× | ok |
| Shootout-C++/hash | 0.182 | 0.555 | 3.05× | 0.551 | 3.03× | ok |
| Shootout-C++/hash2 | 0.178 | 0.603 | 3.39× | 0.665 | 3.74× | ok |
| Shootout-C++/heapsort | 0.136 | 0.318 | 2.34× | 0.383 | 2.82× | ok |
| Shootout-C++/lists | 0.131 | 0.324 | 2.47× | 0.393 | 3.00× | ok |
| Shootout-C++/lists1 | 0.149 | 0.396 | 2.66× | 0.441 | 2.96× | ok |
| Shootout-C++/matrix | 0.117 | 0.300 | 2.56× | 0.446 | 3.81× | ok |
| Shootout-C++/methcall | 0.119 | 0.271 | 2.28× | 0.317 | 2.66× | ok |
| Shootout-C++/moments | 0.164 | 0.457 | 2.79× | 0.574 | 3.50× | ok |
| Shootout-C++/random | 0.144 | 0.363 | 2.52× | 0.379 | 2.63× | ok |
| Shootout-C++/sieve | 0.139 | 0.360 | 2.59× | 0.422 | 3.04× | ok |
| SmallPT | 0.059 | 0.441 | 7.47× | 0.252 | 4.27× | ok |
| Stanford/Bubblesort | 0.016 | 0.076 | 4.75× | 0.066 | 4.12× | ok |
| Stanford/FloatMM | 0.018 | 0.088 | 4.89× | 0.094 | 5.22× | ok |
| Stanford/Puzzle | 0.027 | 0.171 | 6.33× | 0.150 | 5.56× | ok |
| Stanford/Treesort | 0.019 | 0.111 | 5.84× | 0.068 | 3.58× | ok |
| bg/binarytrees/2 | 0.114 | 0.528 | 4.63× | 0.333 | 2.92× | ok |
| bg/fannkuchredux/3 | 0.056 | 0.171 | 3.05× | 0.162 | 2.89× | ok |
| bg/fasta/1 | 0.089 | 0.226 | 2.54× | 0.266 | 2.99× | ok |
| bg/fasta/2 | 0.087 | 0.229 | 2.63× | 0.257 | 2.95× | ok |
| bg/fasta/3 | 0.132 | 0.315 | 2.39× | 0.480 | 3.64× | ok |
| bg/fasta/4 | 0.119 | 0.327 | 2.75× | 0.327 | 2.75× | ok |
| bg/fasta/6 | 0.225 | 0.631 | 2.80× | 0.756 | 3.36× | ok |
| bg/mandelbrot/0 | 0.262 | 0.900 | 3.44× | 1.218 | 4.65× | ok |
| bg/mandelbrot/2 | 0.152 | 0.375 | 2.47× | 0.524 | 3.45× | ok |
| bg/mandelbrot/3 | 0.158 | 0.338 | 2.14× | 0.424 | 2.68× | ok |
| bg/mandelbrot/5 | 0.073 | 0.248 | 3.40× | 0.217 | 2.97× | ok |
| bg/mandelbrot/7 | 0.087 | 0.247 | 2.84× | 0.251 | 2.89× | ok |
| bg/mandelbrot/9 | 0.075 | 0.248 | 3.31× | 0.235 | 3.13× | ok |
| bg/nbody/1 | 0.054 | 0.230 | 4.26× | 0.252 | 4.67× | ok |
| bg/nbody/2 | 0.052 | 0.175 | 3.37× | 0.170 | 3.27× | ok |
| bg/nbody/3 | 0.048 | 0.169 | 3.52× | 0.157 | 3.27× | ok |
| bg/nbody/6 | 0.059 | 0.229 | 3.88× | 0.237 | 4.02× | ok |
| bg/pidigits/4 | 0.187 | 0.470 | 2.51× | 0.624 | 3.34× | ok |
| bg/pidigits/5 | 0.122 | 0.299 | 2.45× | 0.382 | 3.13× | ok |
| bg/revcomp/1 | 0.149 | 0.362 | 2.43× | 0.525 | 3.52× | ok |
| bg/revcomp/5 | 0.121 | 0.325 | 2.69× | 0.379 | 3.13× | ok |
| bg/spectralnorm/1 | 0.193 | 0.562 | 2.91× | 0.652 | 3.38× | ok |
| box2d | 2.805 | 10.757 | 3.83× | 10.533 | 3.76× | ok |
| fmt | 1.281 | 6.921 | 5.40× | 6.209 | 4.85× | ok |
| hexxagon | 0.495 | 1.589 | 3.21× | 1.481 | 2.99× | ok |
| lambda | 0.173 | 1.576 | 9.11× | 0.713 | 4.12× | ok |
| minisat | 0.194 | 1.535 | 7.91× | 0.908 | 4.68× | ok |
| nlohmann-json | 0.942 | 4.140 | 4.39× | 4.216 | 4.48× | ok |
| pugixml | 0.927 | 7.682 | 8.29× | 5.381 | 5.80× | ok |
| pugixml-tests | 8.040 | 48.482 | 6.03× | 36.666 | 4.56× | ok |
| rapidjson | 0.338 | 1.660 | 4.91× | 1.142 | 3.38× | ok |
| re2 | 4.800 | 25.096 | 5.23× | 14.789 | 3.08× | ok |
| re2-test-re2 | 8.710 | 38.508 | 4.42× | 33.072 | 3.80× | ok |
| re2-test-search | 8.989 | 36.243 | 4.03× | 23.768 | 2.64× | ok |
| tramp3d-v4 | 3.143 | 22.114 | 7.04× | 18.831 | 5.99× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.100 | 0.211 | 2.11× | 0.234 | 2.34× | ok |
| Adobe-C++/loop_unroll | 0.056 | 0.164 | 2.93× | 0.172 | 3.07× | ok |
| Adobe-C++/simple_types_constant_folding | 0.055 | 0.155 | 2.82× | 0.187 | 3.40× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.059 | 0.139 | 2.36× | 0.215 | 3.64× | ok |
| Adobe-C++/stepanov_abstraction | 0.057 | 0.114 | 2.00× | 0.183 | 3.21× | ok |
| Adobe-C++/stepanov_vector | 0.094 | 0.195 | 2.07× | 0.275 | 2.93× | ok |
| Bullet | 7.949 | 15.772 | 1.98× | 19.740 | 2.48× | ok |
| CLAMR | 3.119 | 7.297 | 2.34× | 9.567 | 3.07× | ok |
| CoyoteBench/almabench | 0.044 | 0.087 | 1.98× | 0.110 | 2.50× | ok |
| CoyoteBench/fftbench | 0.161 | 0.328 | 2.04× | 0.450 | 2.80× | ok |
| CoyoteBench/huffbench | 0.045 | 0.108 | 2.40× | 0.109 | 2.42× | ok |
| CoyoteBench/lpbench | 0.044 | 0.089 | 2.02× | 0.111 | 2.52× | ok |
| DOE/HACCKernels | 0.157 | 0.375 | 2.39× | 0.459 | 2.92× | ok |
| DOE/HPCCG | 0.959 | 2.056 | 2.14× | 3.257 | 3.40× | ok |
| DOE/PENNANT | 2.127 | 4.473 | 2.10× | 5.668 | 2.66× | ok |
| DOE/miniFE | 1.020 | 2.029 | 1.99× | 2.836 | 2.78× | ok |
| Misc-C++-EH/spirit | 0.480 | 1.594 | 3.32× | 1.673 | 3.49× | ok |
| Misc-C++-Large/ray | 0.142 | 0.288 | 2.03× | 0.411 | 2.89× | ok |
| Misc-C++-Large/sphereflake | 0.133 | 0.283 | 2.13× | 0.363 | 2.73× | ok |
| Misc-C++/bigfib | 0.167 | 0.345 | 2.07× | 0.526 | 3.15× | ok |
| Misc-C++/oopack_v1p8 | 0.053 | 0.102 | 1.92× | 0.166 | 3.13× | ok |
| Misc-C++/stepanov_container | 0.221 | 0.471 | 2.13× | 0.620 | 2.81× | ok |
| Misc-C++/stepanov_v1p2 | 0.045 | 0.110 | 2.44× | 0.120 | 2.67× | ok |
| PAQ8p | 0.076 | 0.194 | 2.55× | 0.211 | 2.78× | ok |
| Prolangs-C++/life | 0.004 | 0.015 | — | 0.028 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.034 | 2.62× | 0.044 | 3.38× | ok |
| Prolangs-C++/primes | 0.008 | 0.025 | — | 0.033 | — | ok |
| Shootout-C++-EH/except | 0.109 | 0.232 | 2.13× | 0.308 | 2.83× | ok |
| Shootout-C++/ackermann | 0.134 | 0.232 | 1.73× | 0.302 | 2.25× | ok |
| Shootout-C++/ary3 | 0.120 | 0.287 | 2.39× | 0.368 | 3.07× | ok |
| Shootout-C++/fibo | 0.131 | 0.231 | 1.76× | 0.349 | 2.66× | ok |
| Shootout-C++/hash | 0.154 | 0.377 | 2.45× | 0.395 | 2.56× | ok |
| Shootout-C++/hash2 | 0.151 | 0.316 | 2.09× | 0.409 | 2.71× | ok |
| Shootout-C++/heapsort | 0.121 | 0.292 | 2.41× | 0.357 | 2.95× | ok |
| Shootout-C++/lists | 0.113 | 0.231 | 2.04× | 0.341 | 3.02× | ok |
| Shootout-C++/lists1 | 0.134 | 0.283 | 2.11× | 0.354 | 2.64× | ok |
| Shootout-C++/matrix | 0.106 | 0.221 | 2.08× | 0.306 | 2.89× | ok |
| Shootout-C++/methcall | 0.113 | 0.221 | 1.96× | 0.309 | 2.73× | ok |
| Shootout-C++/moments | 0.143 | 0.292 | 2.04× | 0.364 | 2.55× | ok |
| Shootout-C++/random | 0.142 | 0.292 | 2.06× | 0.373 | 2.63× | ok |
| Shootout-C++/sieve | 0.128 | 0.280 | 2.19× | 0.380 | 2.97× | ok |
| SmallPT | 0.044 | 0.089 | 2.02× | 0.111 | 2.52× | ok |
| Stanford/Bubblesort | 0.014 | 0.036 | 2.57× | 0.043 | 3.07× | ok |
| Stanford/FloatMM | 0.014 | 0.036 | 2.57× | 0.044 | 3.14× | ok |
| Stanford/Puzzle | 0.014 | 0.038 | 2.71× | 0.042 | 3.00× | ok |
| Stanford/Treesort | 0.013 | 0.035 | 2.69× | 0.042 | 3.23× | ok |
| bg/binarytrees/2 | 0.107 | 0.215 | 2.01× | 0.299 | 2.79× | ok |
| bg/fannkuchredux/3 | 0.051 | 0.087 | 1.71× | 0.121 | 2.37× | ok |
| bg/fasta/1 | 0.076 | 0.144 | 1.89× | 0.189 | 2.49× | ok |
| bg/fasta/2 | 0.077 | 0.144 | 1.87× | 0.215 | 2.79× | ok |
| bg/fasta/3 | 0.122 | 0.259 | 2.12× | 0.329 | 2.70× | ok |
| bg/fasta/4 | 0.113 | 0.214 | 1.89× | 0.273 | 2.42× | ok |
| bg/fasta/6 | 0.188 | 0.425 | 2.26× | 0.552 | 2.94× | ok |
| bg/mandelbrot/0 | 0.206 | 0.434 | 2.11× | 0.602 | 2.92× | ok |
| bg/mandelbrot/2 | 0.127 | 0.289 | 2.28× | 0.500 | 3.94× | ok |
| bg/mandelbrot/3 | 0.144 | 0.289 | 2.01× | 0.395 | 2.74× | ok |
| bg/mandelbrot/5 | 0.065 | 0.139 | 2.14× | 0.165 | 2.54× | ok |
| bg/mandelbrot/7 | 0.074 | 0.122 | 1.65× | 0.176 | 2.38× | ok |
| bg/mandelbrot/9 | 0.063 | 0.121 | 1.92× | 0.160 | 2.54× | ok |
| bg/nbody/1 | 0.043 | 0.086 | 2.00× | 0.122 | 2.84× | ok |
| bg/nbody/2 | 0.038 | 0.086 | 2.26× | 0.106 | 2.79× | ok |
| bg/nbody/3 | 0.042 | 0.082 | 1.95× | 0.114 | 2.71× | ok |
| bg/nbody/6 | 0.042 | 0.087 | 2.07× | 0.112 | 2.67× | ok |
| bg/pidigits/4 | 0.179 | 0.385 | 2.15× | 0.520 | 2.91× | ok |
| bg/pidigits/5 | 0.127 | 0.252 | 1.98× | 0.353 | 2.78× | ok |
| bg/revcomp/1 | 0.120 | 0.267 | 2.23× | 0.420 | 3.50× | ok |
| bg/revcomp/5 | 0.109 | 0.232 | 2.13× | 0.303 | 2.78× | ok |
| bg/spectralnorm/1 | 0.176 | 0.337 | 1.91× | 0.539 | 3.06× | ok |
| box2d | 2.256 | 4.692 | 2.08× | 7.713 | 3.42× | ok |
| fmt | 0.627 | 1.409 | 2.25× | 2.666 | 4.25× | ok |
| hexxagon | 0.419 | 0.860 | 2.05× | 1.173 | 2.80× | ok |
| lambda | 0.066 | 0.206 | 3.12× | 0.265 | 4.02× | ok |
| minisat | 0.086 | 0.228 | 2.65× | 0.259 | 3.01× | ok |
| nlohmann-json | 0.440 | 1.127 | 2.56× | 2.191 | 4.98× | ok |
| pugixml | 0.357 | 0.765 | 2.14× | 1.008 | 2.82× | ok |
| pugixml-tests | 4.845 | 10.965 | 2.26× | 16.469 | 3.40× | ok |
| rapidjson | 0.168 | 0.341 | 2.03× | 0.462 | 2.75× | ok |
| re2 | 4.595 | 9.937 | 2.16× | 8.911 | 1.94× | ok |
| re2-test-re2 | 6.714 | 14.500 | 2.16× | 20.934 | 3.12× | ok |
| re2-test-search | 6.358 | 14.655 | 2.30× | 21.557 | 3.39× | ok |
| tramp3d-v4 | 0.630 | 3.338 | 5.30× | 2.301 | 3.65× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
