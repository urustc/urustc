# Public benchmarks: AMD EPYC

Measured compiler: [`18b59250a`](https://github.com/urustc/urustc/commit/18b59250a409f95841f5ea0e9d02cf73e816c902) · [CI run](https://github.com/urustc/urustc/actions/runs/51864155069) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 7763 64-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.23× | 79 | 3.23× | 79 |
| Compile CPU, `-O0` | 2.95× | 79 | 3.47× | 79 |
| Compile CPU, `-O3` | 4.11× | 81 | 4.16× | 81 |
| Compile peak RSS, `-O0` | 1.43× | 81 | 2.30× | 81 |
| Compile peak RSS, `-O3` | 1.70× | 81 | 2.40× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.21× | 81 | 1.23× | 81 |
| Run CPU, `-O3` | 1.04× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.981 to 1.077; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.114 | 0.403 | 3.54× | 0.450 | 3.95× | ok |
| Adobe-C++/loop_unroll | 0.122 | 0.801 | 6.57× | 0.353 | 2.89× | ok |
| Adobe-C++/simple_types_constant_folding | 0.105 | 0.949 | 9.04× | 0.446 | 4.25× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.081 | 0.691 | 8.53× | 0.349 | 4.31× | ok |
| Adobe-C++/stepanov_abstraction | 0.083 | 0.265 | 3.19× | 0.298 | 3.59× | ok |
| Adobe-C++/stepanov_vector | 0.108 | 0.457 | 4.23× | 0.503 | 4.66× | ok |
| Bullet | 7.435 | 28.445 | 3.83× | 29.482 | 3.97× | ok |
| CLAMR | 4.156 | 14.070 | 3.39× | 13.600 | 3.27× | ok |
| CoyoteBench/almabench | 0.046 | 0.137 | 2.98× | 0.189 | 4.11× | ok |
| CoyoteBench/fftbench | 0.165 | 0.379 | 2.30× | 0.549 | 3.33× | ok |
| CoyoteBench/huffbench | 0.045 | 0.128 | 2.84× | 0.197 | 4.38× | ok |
| CoyoteBench/lpbench | 0.045 | 0.105 | 2.33× | 0.195 | 4.33× | ok |
| DOE/HACCKernels | 0.169 | 0.516 | 3.05× | 0.556 | 3.29× | ok |
| DOE/HPCCG | 0.982 | 2.379 | 2.42× | 3.413 | 3.48× | ok |
| DOE/PENNANT | 2.227 | 5.767 | 2.59× | 7.358 | 3.30× | ok |
| DOE/miniFE | 0.926 | 2.931 | 3.17× | 3.984 | 4.30× | ok |
| Misc-C++-EH/spirit | 0.847 | 3.496 | 4.13× | 2.923 | 3.45× | ok |
| Misc-C++-Large/ray | 0.185 | 0.495 | 2.68× | 0.631 | 3.41× | ok |
| Misc-C++-Large/sphereflake | 0.163 | 0.366 | 2.25× | 0.535 | 3.28× | ok |
| Misc-C++/bigfib | 0.199 | 0.590 | 2.96× | 0.782 | 3.93× | ok |
| Misc-C++/oopack_v1p8 | 0.061 | 0.159 | 2.61× | 0.178 | 2.92× | ok |
| Misc-C++/stepanov_container | 0.262 | 0.842 | 3.21× | 0.841 | 3.21× | ok |
| Misc-C++/stepanov_v1p2 | 0.047 | 0.194 | 4.13× | 0.160 | 3.40× | ok |
| PAQ8p | 0.102 | 0.631 | 6.19× | 0.363 | 3.56× | ok |
| Prolangs-C++/life | 0.005 | 0.042 | — | 0.039 | — | ok |
| Prolangs-C++/ocean | 0.016 | 0.089 | 5.56× | 0.069 | 4.31× | ok |
| Prolangs-C++/primes | 0.008 | 0.033 | — | 0.037 | — | ok |
| Shootout-C++-EH/except | 0.109 | 0.235 | 2.16× | 0.363 | 3.33× | ok |
| Shootout-C++/ackermann | 0.123 | 0.231 | 1.88× | 0.443 | 3.60× | ok |
| Shootout-C++/ary3 | 0.126 | 0.296 | 2.35× | 0.410 | 3.25× | ok |
| Shootout-C++/fibo | 0.126 | 0.294 | 2.33× | 0.377 | 2.99× | ok |
| Shootout-C++/hash | 0.162 | 0.390 | 2.41× | 0.542 | 3.35× | ok |
| Shootout-C++/hash2 | 0.162 | 0.486 | 3.00× | 0.527 | 3.25× | ok |
| Shootout-C++/heapsort | 0.135 | 0.330 | 2.44× | 0.567 | 4.20× | ok |
| Shootout-C++/lists | 0.134 | 0.309 | 2.31× | 0.394 | 2.94× | ok |
| Shootout-C++/lists1 | 0.138 | 0.351 | 2.54× | 0.442 | 3.20× | ok |
| Shootout-C++/matrix | 0.114 | 0.248 | 2.18× | 0.361 | 3.17× | ok |
| Shootout-C++/methcall | 0.112 | 0.238 | 2.12× | 0.372 | 3.32× | ok |
| Shootout-C++/moments | 0.152 | 0.361 | 2.38× | 0.468 | 3.08× | ok |
| Shootout-C++/random | 0.129 | 0.272 | 2.11× | 0.425 | 3.29× | ok |
| Shootout-C++/sieve | 0.138 | 0.374 | 2.71× | 0.456 | 3.30× | ok |
| SmallPT | 0.049 | 0.113 | 2.31× | 0.140 | 2.86× | ok |
| Stanford/Bubblesort | 0.014 | 0.040 | 2.86× | 0.048 | 3.43× | ok |
| Stanford/FloatMM | 0.014 | 0.041 | 2.93× | 0.048 | 3.43× | ok |
| Stanford/Puzzle | 0.015 | 0.052 | 3.47× | 0.052 | 3.47× | ok |
| Stanford/Treesort | 0.014 | 0.043 | 3.07× | 0.048 | 3.43× | ok |
| bg/binarytrees/2 | 0.113 | 0.234 | 2.07× | 0.371 | 3.28× | ok |
| bg/fannkuchredux/3 | 0.052 | 0.108 | 2.08× | 0.144 | 2.77× | ok |
| bg/fasta/1 | 0.081 | 0.184 | 2.27× | 0.238 | 2.94× | ok |
| bg/fasta/2 | 0.082 | 0.189 | 2.30× | 0.242 | 2.95× | ok |
| bg/fasta/3 | 0.130 | 0.275 | 2.12× | 0.413 | 3.18× | ok |
| bg/fasta/4 | 0.123 | 0.245 | 1.99× | 0.372 | 3.02× | ok |
| bg/fasta/6 | 0.209 | 0.574 | 2.75× | 0.746 | 3.57× | ok |
| bg/mandelbrot/0 | 0.231 | 0.655 | 2.84× | 0.781 | 3.38× | ok |
| bg/mandelbrot/2 | 0.134 | 0.329 | 2.46× | 0.579 | 4.32× | ok |
| bg/mandelbrot/3 | 0.201 | 0.306 | 1.52× | 0.472 | 2.35× | ok |
| bg/mandelbrot/5 | 0.068 | 0.161 | 2.37× | 0.208 | 3.06× | ok |
| bg/mandelbrot/7 | 0.070 | 0.176 | 2.51× | 0.226 | 3.23× | ok |
| bg/mandelbrot/9 | 0.066 | 0.207 | 3.14× | 0.201 | 3.05× | ok |
| bg/nbody/1 | 0.046 | 0.149 | 3.24× | 0.175 | 3.80× | ok |
| bg/nbody/2 | 0.042 | 0.099 | 2.36× | 0.128 | 3.05× | ok |
| bg/nbody/3 | 0.045 | 0.103 | 2.29× | 0.137 | 3.04× | ok |
| bg/nbody/6 | 0.052 | 0.142 | 2.73× | 0.165 | 3.17× | ok |
| bg/pidigits/4 | 0.208 | 0.497 | 2.39× | 0.711 | 3.42× | ok |
| bg/pidigits/5 | 0.118 | 0.258 | 2.19× | 0.403 | 3.42× | ok |
| bg/revcomp/1 | 0.132 | 0.321 | 2.43× | 0.468 | 3.55× | ok |
| bg/revcomp/5 | 0.135 | 0.289 | 2.14× | 0.396 | 2.93× | ok |
| bg/spectralnorm/1 | 0.200 | 0.425 | 2.12× | 0.560 | 2.80× | ok |
| box2d | 2.587 | 6.849 | 2.65× | 8.275 | 3.20× | ok |
| fmt | 0.941 | 3.271 | 3.48× | 3.849 | 4.09× | ok |
| hexxagon | 0.393 | 1.044 | 2.66× | 1.647 | 4.19× | ok |
| lambda | 0.076 | 0.430 | 5.66× | 0.327 | 4.30× | ok |
| minisat | 0.107 | 0.400 | 3.74× | 0.383 | 3.58× | ok |
| nlohmann-json | 0.600 | 2.992 | 4.99× | 3.241 | 5.40× | ok |
| pugixml | 0.400 | 2.117 | 5.29× | 1.844 | 4.61× | ok |
| pugixml-tests | 5.645 | 22.265 | 3.94× | 24.932 | 4.42× | ok |
| rapidjson | 0.199 | 0.695 | 3.49× | 0.696 | 3.50× | ok |
| re2 | 5.441 | 16.316 | 3.00× | 12.153 | 2.23× | ok |
| re2-test-re2 | 8.360 | 22.898 | 2.74× | 29.682 | 3.55× | ok |
| re2-test-search | 7.839 | 21.051 | 2.69× | 28.639 | 3.65× | ok |
| tramp3d-v4 | 1.038 | 11.712 | 11.28× | 4.574 | 4.41× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.171 | 1.299 | 7.60× | 0.974 | 5.70× | ok |
| Adobe-C++/loop_unroll | 0.696 | 7.707 | 11.07× | 6.175 | 8.87× | ok |
| Adobe-C++/simple_types_constant_folding | 0.385 | 4.103 | 10.66× | 3.278 | 8.51× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.326 | 3.092 | 9.48× | 2.742 | 8.41× | ok |
| Adobe-C++/stepanov_abstraction | 0.161 | 1.870 | 11.61× | 0.869 | 5.40× | ok |
| Adobe-C++/stepanov_vector | 0.197 | 1.840 | 9.34× | 1.059 | 5.38× | ok |
| Bullet | 10.308 | 53.237 | 5.16× | 42.117 | 4.09× | ok |
| CLAMR | 6.473 | 33.900 | 5.24× | 27.923 | 4.31× | ok |
| CoyoteBench/almabench | 0.054 | 0.238 | 4.41× | 0.250 | 4.63× | ok |
| CoyoteBench/fftbench | 0.194 | 0.598 | 3.08× | 0.692 | 3.57× | ok |
| CoyoteBench/huffbench | 0.076 | 0.315 | 4.14× | 0.214 | 2.82× | ok |
| CoyoteBench/lpbench | 0.067 | 0.231 | 3.45× | 0.386 | 5.76× | ok |
| DOE/HACCKernels | 0.182 | 0.543 | 2.98× | 0.635 | 3.49× | ok |
| DOE/HPCCG | 1.094 | 3.326 | 3.04× | 3.858 | 3.53× | ok |
| DOE/PENNANT | 2.844 | 8.561 | 3.01× | 9.393 | 3.30× | ok |
| DOE/miniFE | 1.406 | 5.699 | 4.05× | 6.495 | 4.62× | ok |
| Misc-C++-EH/spirit | 1.071 | 5.395 | 5.04× | 4.897 | 4.57× | ok |
| Misc-C++-Large/ray | 0.196 | 0.737 | 3.76× | 0.700 | 3.57× | ok |
| Misc-C++-Large/sphereflake | 0.180 | 1.289 | 7.16× | 0.803 | 4.46× | ok |
| Misc-C++/bigfib | 0.218 | 0.891 | 4.09× | 1.064 | 4.88× | ok |
| Misc-C++/oopack_v1p8 | 0.074 | 0.296 | 4.00× | 0.281 | 3.80× | ok |
| Misc-C++/stepanov_container | 0.311 | 1.308 | 4.21× | 1.358 | 4.37× | ok |
| Misc-C++/stepanov_v1p2 | 0.063 | 0.292 | 4.63× | 0.282 | 4.48× | ok |
| PAQ8p | 0.433 | 5.400 | 12.47× | 2.388 | 5.52× | ok |
| Prolangs-C++/life | 0.012 | 0.131 | 10.92× | 0.088 | 7.33× | ok |
| Prolangs-C++/ocean | 0.030 | 0.270 | 9.00× | 0.158 | 5.27× | ok |
| Prolangs-C++/primes | 0.010 | 0.048 | 4.80× | 0.046 | 4.60× | ok |
| Shootout-C++-EH/except | 0.110 | 0.275 | 2.50× | 0.373 | 3.39× | ok |
| Shootout-C++/ackermann | 0.133 | 0.322 | 2.42× | 0.439 | 3.30× | ok |
| Shootout-C++/ary3 | 0.126 | 0.346 | 2.75× | 0.577 | 4.58× | ok |
| Shootout-C++/fibo | 0.120 | 0.329 | 2.74× | 0.381 | 3.17× | ok |
| Shootout-C++/hash | 0.176 | 0.515 | 2.93× | 0.777 | 4.41× | ok |
| Shootout-C++/hash2 | 0.183 | 0.633 | 3.46× | 0.718 | 3.92× | ok |
| Shootout-C++/heapsort | 0.143 | 0.339 | 2.37× | 0.451 | 3.15× | ok |
| Shootout-C++/lists | 0.128 | 0.342 | 2.67× | 0.435 | 3.40× | ok |
| Shootout-C++/lists1 | 0.150 | 0.397 | 2.65× | 0.663 | 4.42× | ok |
| Shootout-C++/matrix | 0.115 | 0.323 | 2.81× | 0.521 | 4.53× | ok |
| Shootout-C++/methcall | 0.115 | 0.297 | 2.58× | 0.397 | 3.45× | ok |
| Shootout-C++/moments | 0.165 | 0.444 | 2.69× | 0.553 | 3.35× | ok |
| Shootout-C++/random | 0.144 | 0.296 | 2.06× | 0.425 | 2.95× | ok |
| Shootout-C++/sieve | 0.146 | 0.374 | 2.56× | 0.494 | 3.38× | ok |
| SmallPT | 0.062 | 0.467 | 7.53× | 0.257 | 4.15× | ok |
| Stanford/Bubblesort | 0.017 | 0.078 | 4.59× | 0.071 | 4.18× | ok |
| Stanford/FloatMM | 0.019 | 0.089 | 4.68× | 0.100 | 5.26× | ok |
| Stanford/Puzzle | 0.030 | 0.181 | 6.03× | 0.173 | 5.77× | ok |
| Stanford/Treesort | 0.019 | 0.119 | 6.26× | 0.075 | 3.95× | ok |
| bg/binarytrees/2 | 0.118 | 0.602 | 5.10× | 0.397 | 3.36× | ok |
| bg/fannkuchredux/3 | 0.058 | 0.172 | 2.97× | 0.181 | 3.12× | ok |
| bg/fasta/1 | 0.091 | 0.231 | 2.54× | 0.291 | 3.20× | ok |
| bg/fasta/2 | 0.092 | 0.264 | 2.87× | 0.299 | 3.25× | ok |
| bg/fasta/3 | 0.143 | 0.354 | 2.48× | 0.484 | 3.38× | ok |
| bg/fasta/4 | 0.123 | 0.279 | 2.27× | 0.387 | 3.15× | ok |
| bg/fasta/6 | 0.235 | 0.647 | 2.75× | 0.841 | 3.58× | ok |
| bg/mandelbrot/0 | 0.261 | 1.023 | 3.92× | 1.056 | 4.05× | ok |
| bg/mandelbrot/2 | 0.147 | 0.477 | 3.24× | 0.487 | 3.31× | ok |
| bg/mandelbrot/3 | 0.155 | 0.385 | 2.48× | 0.549 | 3.54× | ok |
| bg/mandelbrot/5 | 0.074 | 0.215 | 2.91× | 0.245 | 3.31× | ok |
| bg/mandelbrot/7 | 0.085 | 0.262 | 3.08× | 0.362 | 4.26× | ok |
| bg/mandelbrot/9 | 0.074 | 0.255 | 3.45× | 0.257 | 3.47× | ok |
| bg/nbody/1 | 0.057 | 0.222 | 3.89× | 0.266 | 4.67× | ok |
| bg/nbody/2 | 0.049 | 0.170 | 3.47× | 0.195 | 3.98× | ok |
| bg/nbody/3 | 0.054 | 0.170 | 3.15× | 0.176 | 3.26× | ok |
| bg/nbody/6 | 0.058 | 0.224 | 3.86× | 0.276 | 4.76× | ok |
| bg/pidigits/4 | 0.214 | 0.553 | 2.58× | 0.890 | 4.16× | ok |
| bg/pidigits/5 | 0.156 | 0.302 | 1.94× | 0.554 | 3.55× | ok |
| bg/revcomp/1 | 0.138 | 0.401 | 2.91× | 0.492 | 3.57× | ok |
| bg/revcomp/5 | 0.142 | 0.415 | 2.92× | 0.442 | 3.11× | ok |
| bg/spectralnorm/1 | 0.208 | 0.559 | 2.69× | 0.627 | 3.01× | ok |
| box2d | 3.101 | 11.634 | 3.75× | 12.774 | 4.12× | ok |
| fmt | 1.554 | 8.257 | 5.31× | 6.987 | 4.50× | ok |
| hexxagon | 0.433 | 1.504 | 3.47× | 1.659 | 3.83× | ok |
| lambda | 0.166 | 1.447 | 8.72× | 0.761 | 4.58× | ok |
| minisat | 0.206 | 1.429 | 6.94× | 1.078 | 5.23× | ok |
| nlohmann-json | 1.210 | 4.296 | 3.55× | 5.012 | 4.14× | ok |
| pugixml | 0.980 | 6.890 | 7.03× | 6.068 | 6.19× | ok |
| pugixml-tests | 8.327 | 52.735 | 6.33× | 42.176 | 5.06× | ok |
| rapidjson | 0.332 | 1.837 | 5.53× | 1.217 | 3.67× | ok |
| re2 | 4.867 | 26.933 | 5.53× | 16.644 | 3.42× | ok |
| re2-test-re2 | 10.034 | 41.786 | 4.16× | 40.742 | 4.06× | ok |
| re2-test-search | 9.840 | 36.666 | 3.73× | 37.143 | 3.77× | ok |
| tramp3d-v4 | 3.059 | 26.834 | 8.77× | 19.859 | 6.49× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.105 | 0.231 | 2.20× | 0.399 | 3.80× | ok |
| Adobe-C++/loop_unroll | 0.081 | 0.181 | 2.23× | 0.211 | 2.60× | ok |
| Adobe-C++/simple_types_constant_folding | 0.068 | 0.166 | 2.44× | 0.224 | 3.29× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.058 | 0.148 | 2.55× | 0.199 | 3.43× | ok |
| Adobe-C++/stepanov_abstraction | 0.068 | 0.117 | 1.72× | 0.191 | 2.81× | ok |
| Adobe-C++/stepanov_vector | 0.119 | 0.192 | 1.61× | 0.359 | 3.02× | ok |
| Bullet | 6.804 | 16.399 | 2.41× | 23.752 | 3.49× | ok |
| CLAMR | 3.453 | 7.489 | 2.17× | 11.556 | 3.35× | ok |
| CoyoteBench/almabench | 0.047 | 0.118 | 2.51× | 0.169 | 3.60× | ok |
| CoyoteBench/fftbench | 0.161 | 0.344 | 2.14× | 0.511 | 3.17× | ok |
| CoyoteBench/huffbench | 0.045 | 0.121 | 2.69× | 0.200 | 4.44× | ok |
| CoyoteBench/lpbench | 0.044 | 0.090 | 2.05× | 0.200 | 4.55× | ok |
| DOE/HACCKernels | 0.163 | 0.464 | 2.85× | 0.512 | 3.14× | ok |
| DOE/HPCCG | 0.957 | 2.104 | 2.20× | 3.208 | 3.35× | ok |
| DOE/PENNANT | 2.254 | 4.370 | 1.94× | 6.585 | 2.92× | ok |
| DOE/miniFE | 0.865 | 1.923 | 2.22× | 3.469 | 4.01× | ok |
| Misc-C++-EH/spirit | 0.472 | 1.324 | 2.81× | 1.899 | 4.02× | ok |
| Misc-C++-Large/ray | 0.179 | 0.429 | 2.40× | 0.571 | 3.19× | ok |
| Misc-C++-Large/sphereflake | 0.156 | 0.346 | 2.22× | 0.486 | 3.12× | ok |
| Misc-C++/bigfib | 0.190 | 0.414 | 2.18× | 0.668 | 3.52× | ok |
| Misc-C++/oopack_v1p8 | 0.054 | 0.126 | 2.33× | 0.164 | 3.04× | ok |
| Misc-C++/stepanov_container | 0.244 | 0.524 | 2.15× | 0.712 | 2.92× | ok |
| Misc-C++/stepanov_v1p2 | 0.044 | 0.112 | 2.55× | 0.137 | 3.11× | ok |
| PAQ8p | 0.070 | 0.178 | 2.54× | 0.224 | 3.20× | ok |
| Prolangs-C++/life | 0.004 | 0.013 | — | 0.027 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.034 | 2.62× | 0.046 | 3.54× | ok |
| Prolangs-C++/primes | 0.008 | 0.024 | — | 0.033 | — | ok |
| Shootout-C++-EH/except | 0.107 | 0.238 | 2.22× | 0.341 | 3.19× | ok |
| Shootout-C++/ackermann | 0.123 | 0.235 | 1.91× | 0.426 | 3.46× | ok |
| Shootout-C++/ary3 | 0.122 | 0.269 | 2.20× | 0.385 | 3.16× | ok |
| Shootout-C++/fibo | 0.125 | 0.300 | 2.40× | 0.352 | 2.82× | ok |
| Shootout-C++/hash | 0.150 | 0.305 | 2.03× | 0.477 | 3.18× | ok |
| Shootout-C++/hash2 | 0.152 | 0.360 | 2.37× | 0.468 | 3.08× | ok |
| Shootout-C++/heapsort | 0.137 | 0.332 | 2.42× | 0.431 | 3.15× | ok |
| Shootout-C++/lists | 0.125 | 0.264 | 2.11× | 0.372 | 2.98× | ok |
| Shootout-C++/lists1 | 0.134 | 0.292 | 2.18× | 0.405 | 3.02× | ok |
| Shootout-C++/matrix | 0.113 | 0.249 | 2.20× | 0.342 | 3.03× | ok |
| Shootout-C++/methcall | 0.112 | 0.243 | 2.17× | 0.355 | 3.17× | ok |
| Shootout-C++/moments | 0.148 | 0.294 | 1.99× | 0.428 | 2.89× | ok |
| Shootout-C++/random | 0.131 | 0.301 | 2.30× | 0.455 | 3.47× | ok |
| Shootout-C++/sieve | 0.131 | 0.311 | 2.37× | 0.423 | 3.23× | ok |
| SmallPT | 0.049 | 0.078 | 1.59× | 0.127 | 2.59× | ok |
| Stanford/Bubblesort | 0.014 | 0.037 | 2.64× | 0.047 | 3.36× | ok |
| Stanford/FloatMM | 0.014 | 0.037 | 2.64× | 0.047 | 3.36× | ok |
| Stanford/Puzzle | 0.015 | 0.038 | 2.53× | 0.049 | 3.27× | ok |
| Stanford/Treesort | 0.015 | 0.037 | 2.47× | 0.044 | 2.93× | ok |
| bg/binarytrees/2 | 0.112 | 0.231 | 2.06× | 0.356 | 3.18× | ok |
| bg/fannkuchredux/3 | 0.052 | 0.095 | 1.83× | 0.138 | 2.65× | ok |
| bg/fasta/1 | 0.077 | 0.149 | 1.94× | 0.221 | 2.87× | ok |
| bg/fasta/2 | 0.075 | 0.154 | 2.05× | 0.239 | 3.19× | ok |
| bg/fasta/3 | 0.129 | 0.264 | 2.05× | 0.402 | 3.12× | ok |
| bg/fasta/4 | 0.114 | 0.233 | 2.04× | 0.327 | 2.87× | ok |
| bg/fasta/6 | 0.193 | 0.429 | 2.22× | 0.662 | 3.43× | ok |
| bg/mandelbrot/0 | 0.209 | 0.517 | 2.47× | 0.687 | 3.29× | ok |
| bg/mandelbrot/2 | 0.131 | 0.304 | 2.32× | 0.440 | 3.36× | ok |
| bg/mandelbrot/3 | 0.202 | 0.300 | 1.49× | 0.458 | 2.27× | ok |
| bg/mandelbrot/5 | 0.066 | 0.134 | 2.03× | 0.194 | 2.94× | ok |
| bg/mandelbrot/7 | 0.064 | 0.133 | 2.08× | 0.201 | 3.14× | ok |
| bg/mandelbrot/9 | 0.062 | 0.172 | 2.77× | 0.179 | 2.89× | ok |
| bg/nbody/1 | 0.044 | 0.090 | 2.05× | 0.150 | 3.41× | ok |
| bg/nbody/2 | 0.042 | 0.084 | 2.00× | 0.123 | 2.93× | ok |
| bg/nbody/3 | 0.045 | 0.085 | 1.89× | 0.136 | 3.02× | ok |
| bg/nbody/6 | 0.049 | 0.086 | 1.76× | 0.142 | 2.90× | ok |
| bg/pidigits/4 | 0.207 | 0.456 | 2.20× | 0.626 | 3.02× | ok |
| bg/pidigits/5 | 0.119 | 0.250 | 2.10× | 0.407 | 3.42× | ok |
| bg/revcomp/1 | 0.125 | 0.267 | 2.14× | 0.463 | 3.70× | ok |
| bg/revcomp/5 | 0.130 | 0.244 | 1.88× | 0.372 | 2.86× | ok |
| bg/spectralnorm/1 | 0.202 | 0.406 | 2.01× | 0.521 | 2.58× | ok |
| box2d | 2.483 | 4.735 | 1.91× | 7.082 | 2.85× | ok |
| fmt | 0.763 | 1.559 | 2.04× | 3.092 | 4.05× | ok |
| hexxagon | 0.389 | 0.913 | 2.35× | 1.394 | 3.58× | ok |
| lambda | 0.062 | 0.191 | 3.08× | 0.243 | 3.92× | ok |
| minisat | 0.091 | 0.193 | 2.12× | 0.276 | 3.03× | ok |
| nlohmann-json | 0.461 | 1.353 | 2.93× | 2.602 | 5.64× | ok |
| pugixml | 0.317 | 0.855 | 2.70× | 1.404 | 4.43× | ok |
| pugixml-tests | 4.833 | 12.353 | 2.56× | 19.760 | 4.09× | ok |
| rapidjson | 0.177 | 0.387 | 2.19× | 0.554 | 3.13× | ok |
| re2 | 5.314 | 10.342 | 1.95× | 10.411 | 1.96× | ok |
| re2-test-re2 | 7.725 | 16.435 | 2.13× | 24.872 | 3.22× | ok |
| re2-test-search | 8.244 | 16.110 | 1.95× | 27.007 | 3.28× | ok |
| tramp3d-v4 | 0.629 | 3.299 | 5.24× | 2.721 | 4.33× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
