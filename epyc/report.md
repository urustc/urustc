# Public benchmarks: AMD EPYC

Measured compiler: [`5ce413147`](https://github.com/urustc/urustc/commit/5ce4131479d1740964e6999beb97132704a54445) · [CI run](https://github.com/urustc/urustc/actions/runs/49243284047) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 7763 64-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.28× | 80 | 3.37× | 80 |
| Compile CPU, `-O0` | 2.99× | 80 | 3.56× | 80 |
| Compile CPU, `-O3` | 4.21× | 81 | 4.19× | 81 |
| Compile peak RSS, `-O0` | 1.43× | 81 | 2.28× | 81 |
| Compile peak RSS, `-O3` | 1.69× | 81 | 2.39× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.97× | 81 | 0.93× | 81 |
| Run CPU, `-O0` | 1.19× | 81 | 1.22× | 81 |
| Run CPU, `-O3` | 1.02× | 80 | 1.03× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.979 to 1.061; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.108 | 0.399 | 3.69× | 0.455 | 4.21× | ok |
| Adobe-C++/loop_unroll | 0.091 | 0.811 | 8.91× | 0.358 | 3.93× | ok |
| Adobe-C++/simple_types_constant_folding | 0.094 | 0.916 | 9.74× | 0.446 | 4.74× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.083 | 0.701 | 8.45× | 0.346 | 4.17× | ok |
| Adobe-C++/stepanov_abstraction | 0.083 | 0.280 | 3.37× | 0.232 | 2.80× | ok |
| Adobe-C++/stepanov_vector | 0.143 | 0.426 | 2.98× | 0.381 | 2.66× | ok |
| Bullet | 8.985 | 26.661 | 2.97× | 29.192 | 3.25× | ok |
| CLAMR | 3.600 | 13.614 | 3.78× | 14.127 | 3.92× | ok |
| CoyoteBench/almabench | 0.045 | 0.108 | 2.40× | 0.137 | 3.04× | ok |
| CoyoteBench/fftbench | 0.199 | 0.400 | 2.01× | 0.770 | 3.87× | ok |
| CoyoteBench/huffbench | 0.046 | 0.103 | 2.24× | 0.147 | 3.20× | ok |
| CoyoteBench/lpbench | 0.044 | 0.129 | 2.93× | 0.198 | 4.50× | ok |
| DOE/HACCKernels | 0.173 | 0.406 | 2.35× | 0.558 | 3.23× | ok |
| DOE/HPCCG | 0.977 | 2.417 | 2.47× | 3.412 | 3.49× | ok |
| DOE/PENNANT | 2.310 | 6.393 | 2.77× | 7.235 | 3.13× | ok |
| DOE/miniFE | 1.057 | 3.041 | 2.88× | 4.233 | 4.00× | ok |
| Misc-C++-EH/spirit | 0.743 | 3.540 | 4.76× | 2.957 | 3.98× | ok |
| Misc-C++-Large/ray | 0.193 | 0.446 | 2.31× | 0.687 | 3.56× | ok |
| Misc-C++-Large/sphereflake | 0.177 | 0.405 | 2.29× | 0.644 | 3.64× | ok |
| Misc-C++/bigfib | 0.197 | 0.657 | 3.34× | 0.806 | 4.09× | ok |
| Misc-C++/oopack_v1p8 | 0.053 | 0.147 | 2.77× | 0.203 | 3.83× | ok |
| Misc-C++/stepanov_container | 0.281 | 0.976 | 3.47× | 1.133 | 4.03× | ok |
| Misc-C++/stepanov_v1p2 | 0.046 | 0.197 | 4.28× | 0.171 | 3.72× | ok |
| PAQ8p | 0.111 | 0.670 | 6.04× | 0.433 | 3.90× | ok |
| Prolangs-C++/life | 0.005 | 0.045 | — | 0.039 | — | ok |
| Prolangs-C++/ocean | 0.017 | 0.094 | 5.53× | 0.074 | 4.35× | ok |
| Prolangs-C++/primes | 0.010 | 0.035 | 3.50× | 0.036 | 3.60× | ok |
| Shootout-C++-EH/except | 0.110 | 0.293 | 2.66× | 0.370 | 3.36× | ok |
| Shootout-C++/ackermann | 0.125 | 0.267 | 2.14× | 0.439 | 3.51× | ok |
| Shootout-C++/ary3 | 0.125 | 0.293 | 2.34× | 0.513 | 4.10× | ok |
| Shootout-C++/fibo | 0.109 | 0.231 | 2.12× | 0.365 | 3.35× | ok |
| Shootout-C++/hash | 0.161 | 0.429 | 2.66× | 0.540 | 3.35× | ok |
| Shootout-C++/hash2 | 0.165 | 0.450 | 2.73× | 0.544 | 3.30× | ok |
| Shootout-C++/heapsort | 0.136 | 0.271 | 1.99× | 0.428 | 3.15× | ok |
| Shootout-C++/lists | 0.123 | 0.315 | 2.56× | 0.434 | 3.53× | ok |
| Shootout-C++/lists1 | 0.132 | 0.335 | 2.54× | 0.455 | 3.45× | ok |
| Shootout-C++/matrix | 0.106 | 0.233 | 2.20× | 0.352 | 3.32× | ok |
| Shootout-C++/methcall | 0.108 | 0.237 | 2.19× | 0.370 | 3.43× | ok |
| Shootout-C++/moments | 0.146 | 0.372 | 2.55× | 0.471 | 3.23× | ok |
| Shootout-C++/random | 0.126 | 0.272 | 2.16× | 0.415 | 3.29× | ok |
| Shootout-C++/sieve | 0.146 | 0.354 | 2.42× | 0.500 | 3.42× | ok |
| SmallPT | 0.045 | 0.135 | 3.00× | 0.140 | 3.11× | ok |
| Stanford/Bubblesort | 0.014 | 0.041 | 2.93× | 0.046 | 3.29× | ok |
| Stanford/FloatMM | 0.014 | 0.041 | 2.93× | 0.051 | 3.64× | ok |
| Stanford/Puzzle | 0.015 | 0.053 | 3.53× | 0.053 | 3.53× | ok |
| Stanford/Treesort | 0.014 | 0.044 | 3.14× | 0.047 | 3.36× | ok |
| bg/binarytrees/2 | 0.112 | 0.238 | 2.12× | 0.442 | 3.95× | ok |
| bg/fannkuchredux/3 | 0.053 | 0.114 | 2.15× | 0.152 | 2.87× | ok |
| bg/fasta/1 | 0.081 | 0.189 | 2.33× | 0.260 | 3.21× | ok |
| bg/fasta/2 | 0.083 | 0.248 | 2.99× | 0.243 | 2.93× | ok |
| bg/fasta/3 | 0.125 | 0.281 | 2.25× | 0.429 | 3.43× | ok |
| bg/fasta/4 | 0.116 | 0.245 | 2.11× | 0.334 | 2.88× | ok |
| bg/fasta/6 | 0.214 | 0.595 | 2.78× | 0.727 | 3.40× | ok |
| bg/mandelbrot/0 | 0.230 | 0.696 | 3.03× | 0.900 | 3.91× | ok |
| bg/mandelbrot/2 | 0.149 | 0.375 | 2.52× | 0.447 | 3.00× | ok |
| bg/mandelbrot/3 | 0.148 | 0.302 | 2.04× | 0.553 | 3.74× | ok |
| bg/mandelbrot/5 | 0.069 | 0.159 | 2.30× | 0.296 | 4.29× | ok |
| bg/mandelbrot/7 | 0.070 | 0.175 | 2.50× | 0.229 | 3.27× | ok |
| bg/mandelbrot/9 | 0.065 | 0.166 | 2.55× | 0.210 | 3.23× | ok |
| bg/nbody/1 | 0.050 | 0.147 | 2.94× | 0.159 | 3.18× | ok |
| bg/nbody/2 | 0.046 | 0.108 | 2.35× | 0.150 | 3.26× | ok |
| bg/nbody/3 | 0.041 | 0.110 | 2.68× | 0.145 | 3.54× | ok |
| bg/nbody/6 | 0.043 | 0.149 | 3.47× | 0.161 | 3.74× | ok |
| bg/pidigits/4 | 0.184 | 0.469 | 2.55× | 0.666 | 3.62× | ok |
| bg/pidigits/5 | 0.116 | 0.256 | 2.21× | 0.391 | 3.37× | ok |
| bg/revcomp/1 | 0.120 | 0.341 | 2.84× | 0.444 | 3.70× | ok |
| bg/revcomp/5 | 0.139 | 0.299 | 2.15× | 0.468 | 3.37× | ok |
| bg/spectralnorm/1 | 0.173 | 0.421 | 2.43× | 0.710 | 4.10× | ok |
| box2d | 2.332 | 6.764 | 2.90× | 10.278 | 4.41× | ok |
| fmt | 0.748 | 3.751 | 5.01× | 4.031 | 5.39× | ok |
| hexxagon | 0.450 | 1.051 | 2.34× | 1.492 | 3.32× | ok |
| lambda | 0.102 | 0.438 | 4.29× | 0.388 | 3.80× | ok |
| minisat | 0.129 | 0.472 | 3.66× | 0.401 | 3.11× | ok |
| nlohmann-json | 0.656 | 3.249 | 4.95× | 3.202 | 4.88× | ok |
| pugixml | 0.506 | 1.716 | 3.39× | 1.987 | 3.93× | ok |
| pugixml-tests | 6.603 | 23.338 | 3.53× | 24.984 | 3.78× | ok |
| rapidjson | 0.230 | 0.700 | 3.04× | 0.783 | 3.40× | ok |
| re2 | 5.544 | 16.137 | 2.91× | 12.329 | 2.22× | ok |
| re2-test-re2 | 8.520 | 25.153 | 2.95× | 28.831 | 3.38× | ok |
| re2-test-search | 8.199 | 21.887 | 2.67× | 29.830 | 3.64× | ok |
| tramp3d-v4 | 1.040 | 12.297 | 11.82× | 4.766 | 4.58× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.167 | 1.290 | 7.72× | 0.908 | 5.44× | ok |
| Adobe-C++/loop_unroll | 0.602 | 7.783 | 12.93× | 6.209 | 10.31× | ok |
| Adobe-C++/simple_types_constant_folding | 0.366 | 3.999 | 10.93× | 3.325 | 9.08× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.276 | 3.154 | 11.43× | 2.679 | 9.71× | ok |
| Adobe-C++/stepanov_abstraction | 0.153 | 1.842 | 12.04× | 0.813 | 5.31× | ok |
| Adobe-C++/stepanov_vector | 0.164 | 2.166 | 13.21× | 0.835 | 5.09× | ok |
| Bullet | 9.793 | 53.276 | 5.44× | 43.799 | 4.47× | ok |
| CLAMR | 5.881 | 34.818 | 5.92× | 29.785 | 5.06× | ok |
| CoyoteBench/almabench | 0.049 | 0.272 | 5.55× | 0.189 | 3.86× | ok |
| CoyoteBench/fftbench | 0.205 | 0.716 | 3.49× | 0.955 | 4.66× | ok |
| CoyoteBench/huffbench | 0.068 | 0.369 | 5.43× | 0.218 | 3.21× | ok |
| CoyoteBench/lpbench | 0.052 | 0.315 | 6.06× | 0.387 | 7.44× | ok |
| DOE/HACCKernels | 0.179 | 0.552 | 3.08× | 0.648 | 3.62× | ok |
| DOE/HPCCG | 1.056 | 3.377 | 3.20× | 3.866 | 3.66× | ok |
| DOE/PENNANT | 2.556 | 8.635 | 3.38× | 9.465 | 3.70× | ok |
| DOE/miniFE | 1.483 | 6.562 | 4.42× | 6.668 | 4.50× | ok |
| Misc-C++-EH/spirit | 0.960 | 5.283 | 5.50× | 5.573 | 5.81× | ok |
| Misc-C++-Large/ray | 0.192 | 0.654 | 3.41× | 0.748 | 3.90× | ok |
| Misc-C++-Large/sphereflake | 0.175 | 1.216 | 6.95× | 0.664 | 3.79× | ok |
| Misc-C++/bigfib | 0.234 | 0.942 | 4.03× | 1.089 | 4.65× | ok |
| Misc-C++/oopack_v1p8 | 0.064 | 0.277 | 4.33× | 0.334 | 5.22× | ok |
| Misc-C++/stepanov_container | 0.389 | 1.491 | 3.83× | 1.855 | 4.77× | ok |
| Misc-C++/stepanov_v1p2 | 0.071 | 0.392 | 5.52× | 0.297 | 4.18× | ok |
| PAQ8p | 0.399 | 5.618 | 14.08× | 2.634 | 6.60× | ok |
| Prolangs-C++/life | 0.013 | 0.142 | 10.92× | 0.095 | 7.31× | ok |
| Prolangs-C++/ocean | 0.031 | 0.281 | 9.06× | 0.172 | 5.55× | ok |
| Prolangs-C++/primes | 0.012 | 0.051 | 4.25× | 0.047 | 3.92× | ok |
| Shootout-C++-EH/except | 0.113 | 0.278 | 2.46× | 0.386 | 3.42× | ok |
| Shootout-C++/ackermann | 0.130 | 0.333 | 2.56× | 0.359 | 2.76× | ok |
| Shootout-C++/ary3 | 0.128 | 0.343 | 2.68× | 0.473 | 3.70× | ok |
| Shootout-C++/fibo | 0.114 | 0.380 | 3.33× | 0.350 | 3.07× | ok |
| Shootout-C++/hash | 0.221 | 0.563 | 2.55× | 0.690 | 3.12× | ok |
| Shootout-C++/hash2 | 0.191 | 0.655 | 3.43× | 0.723 | 3.79× | ok |
| Shootout-C++/heapsort | 0.140 | 0.325 | 2.32× | 0.454 | 3.24× | ok |
| Shootout-C++/lists | 0.137 | 0.343 | 2.50× | 0.451 | 3.29× | ok |
| Shootout-C++/lists1 | 0.144 | 0.387 | 2.69× | 0.506 | 3.51× | ok |
| Shootout-C++/matrix | 0.119 | 0.303 | 2.55× | 0.485 | 4.08× | ok |
| Shootout-C++/methcall | 0.113 | 0.287 | 2.54× | 0.394 | 3.49× | ok |
| Shootout-C++/moments | 0.159 | 0.451 | 2.84× | 0.551 | 3.47× | ok |
| Shootout-C++/random | 0.126 | 0.302 | 2.40× | 0.493 | 3.91× | ok |
| Shootout-C++/sieve | 0.150 | 0.364 | 2.43× | 0.515 | 3.43× | ok |
| SmallPT | 0.064 | 0.528 | 8.25× | 0.253 | 3.95× | ok |
| Stanford/Bubblesort | 0.019 | 0.078 | 4.11× | 0.073 | 3.84× | ok |
| Stanford/FloatMM | 0.018 | 0.087 | 4.83× | 0.101 | 5.61× | ok |
| Stanford/Puzzle | 0.030 | 0.180 | 6.00× | 0.177 | 5.90× | ok |
| Stanford/Treesort | 0.020 | 0.121 | 6.05× | 0.076 | 3.80× | ok |
| bg/binarytrees/2 | 0.119 | 0.588 | 4.94× | 0.396 | 3.33× | ok |
| bg/fannkuchredux/3 | 0.058 | 0.180 | 3.10× | 0.191 | 3.29× | ok |
| bg/fasta/1 | 0.096 | 0.236 | 2.46× | 0.316 | 3.29× | ok |
| bg/fasta/2 | 0.098 | 0.239 | 2.44× | 0.297 | 3.03× | ok |
| bg/fasta/3 | 0.151 | 0.327 | 2.17× | 0.479 | 3.17× | ok |
| bg/fasta/4 | 0.119 | 0.285 | 2.39× | 0.406 | 3.41× | ok |
| bg/fasta/6 | 0.250 | 0.764 | 3.06× | 0.936 | 3.74× | ok |
| bg/mandelbrot/0 | 0.257 | 0.938 | 3.65× | 1.054 | 4.10× | ok |
| bg/mandelbrot/2 | 0.204 | 0.422 | 2.07× | 0.498 | 2.44× | ok |
| bg/mandelbrot/3 | 0.151 | 0.367 | 2.43× | 0.491 | 3.25× | ok |
| bg/mandelbrot/5 | 0.074 | 0.216 | 2.92× | 0.248 | 3.35× | ok |
| bg/mandelbrot/7 | 0.081 | 0.266 | 3.28× | 0.281 | 3.47× | ok |
| bg/mandelbrot/9 | 0.077 | 0.260 | 3.38× | 0.267 | 3.47× | ok |
| bg/nbody/1 | 0.065 | 0.242 | 3.72× | 0.287 | 4.42× | ok |
| bg/nbody/2 | 0.065 | 0.199 | 3.06× | 0.219 | 3.37× | ok |
| bg/nbody/3 | 0.046 | 0.182 | 3.96× | 0.176 | 3.83× | ok |
| bg/nbody/6 | 0.076 | 0.239 | 3.14× | 0.308 | 4.05× | ok |
| bg/pidigits/4 | 0.212 | 0.499 | 2.35× | 0.743 | 3.50× | ok |
| bg/pidigits/5 | 0.121 | 0.292 | 2.41× | 0.481 | 3.98× | ok |
| bg/revcomp/1 | 0.126 | 0.368 | 2.92× | 0.505 | 4.01× | ok |
| bg/revcomp/5 | 0.152 | 0.363 | 2.39× | 0.557 | 3.66× | ok |
| bg/spectralnorm/1 | 0.184 | 0.581 | 3.16× | 0.788 | 4.28× | ok |
| box2d | 3.117 | 11.691 | 3.75× | 12.780 | 4.10× | ok |
| fmt | 1.270 | 7.502 | 5.91× | 5.630 | 4.43× | ok |
| hexxagon | 0.515 | 1.728 | 3.36× | 1.894 | 3.68× | ok |
| lambda | 0.173 | 1.686 | 9.75× | 0.887 | 5.13× | ok |
| minisat | 0.225 | 1.551 | 6.89× | 1.063 | 4.72× | ok |
| nlohmann-json | 1.199 | 5.240 | 4.37× | 4.931 | 4.11× | ok |
| pugixml | 1.028 | 6.781 | 6.60× | 6.344 | 6.17× | ok |
| pugixml-tests | 7.898 | 51.595 | 6.53× | 42.328 | 5.36× | ok |
| rapidjson | 0.355 | 1.873 | 5.28× | 1.380 | 3.89× | ok |
| re2 | 5.120 | 25.930 | 5.06× | 16.622 | 3.25× | ok |
| re2-test-re2 | 9.916 | 41.131 | 4.15× | 39.163 | 3.95× | ok |
| re2-test-search | 9.211 | 36.807 | 4.00× | 33.956 | 3.69× | ok |
| tramp3d-v4 | 3.092 | 23.173 | 7.49× | 20.263 | 6.55× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.102 | 0.229 | 2.25× | 0.407 | 3.99× | ok |
| Adobe-C++/loop_unroll | 0.061 | 0.169 | 2.77× | 0.213 | 3.49× | ok |
| Adobe-C++/simple_types_constant_folding | 0.062 | 0.178 | 2.87× | 0.225 | 3.63× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.060 | 0.165 | 2.75× | 0.198 | 3.30× | ok |
| Adobe-C++/stepanov_abstraction | 0.068 | 0.118 | 1.74× | 0.178 | 2.62× | ok |
| Adobe-C++/stepanov_vector | 0.116 | 0.201 | 1.73× | 0.312 | 2.69× | ok |
| Bullet | 8.448 | 16.559 | 1.96× | 25.334 | 3.00× | ok |
| CLAMR | 3.233 | 7.574 | 2.34× | 11.089 | 3.43× | ok |
| CoyoteBench/almabench | 0.047 | 0.091 | 1.94× | 0.130 | 2.77× | ok |
| CoyoteBench/fftbench | 0.195 | 0.356 | 1.83× | 0.735 | 3.77× | ok |
| CoyoteBench/huffbench | 0.045 | 0.090 | 2.00× | 0.140 | 3.11× | ok |
| CoyoteBench/lpbench | 0.044 | 0.116 | 2.64× | 0.197 | 4.48× | ok |
| DOE/HACCKernels | 0.169 | 0.361 | 2.14× | 0.526 | 3.11× | ok |
| DOE/HPCCG | 0.954 | 2.132 | 2.23× | 3.185 | 3.34× | ok |
| DOE/PENNANT | 2.305 | 5.615 | 2.44× | 6.647 | 2.88× | ok |
| DOE/miniFE | 1.080 | 2.225 | 2.06× | 4.008 | 3.71× | ok |
| Misc-C++-EH/spirit | 0.456 | 1.360 | 2.98× | 2.428 | 5.32× | ok |
| Misc-C++-Large/ray | 0.196 | 0.386 | 1.97× | 0.681 | 3.47× | ok |
| Misc-C++-Large/sphereflake | 0.172 | 0.365 | 2.12× | 0.567 | 3.30× | ok |
| Misc-C++/bigfib | 0.182 | 0.467 | 2.57× | 0.666 | 3.66× | ok |
| Misc-C++/oopack_v1p8 | 0.046 | 0.122 | 2.65× | 0.185 | 4.02× | ok |
| Misc-C++/stepanov_container | 0.252 | 0.614 | 2.44× | 0.885 | 3.51× | ok |
| Misc-C++/stepanov_v1p2 | 0.043 | 0.118 | 2.74× | 0.142 | 3.30× | ok |
| PAQ8p | 0.077 | 0.197 | 2.56× | 0.267 | 3.47× | ok |
| Prolangs-C++/life | 0.004 | 0.015 | — | 0.028 | — | ok |
| Prolangs-C++/ocean | 0.014 | 0.036 | 2.57× | 0.050 | 3.57× | ok |
| Prolangs-C++/primes | 0.010 | 0.026 | 2.60× | 0.033 | 3.30× | ok |
| Shootout-C++-EH/except | 0.110 | 0.251 | 2.28× | 0.354 | 3.22× | ok |
| Shootout-C++/ackermann | 0.118 | 0.312 | 2.64× | 0.458 | 3.88× | ok |
| Shootout-C++/ary3 | 0.121 | 0.268 | 2.21× | 0.391 | 3.23× | ok |
| Shootout-C++/fibo | 0.108 | 0.234 | 2.17× | 0.352 | 3.26× | ok |
| Shootout-C++/hash | 0.155 | 0.333 | 2.15× | 0.475 | 3.06× | ok |
| Shootout-C++/hash2 | 0.160 | 0.343 | 2.14× | 0.487 | 3.04× | ok |
| Shootout-C++/heapsort | 0.138 | 0.274 | 1.99× | 0.422 | 3.06× | ok |
| Shootout-C++/lists | 0.118 | 0.264 | 2.24× | 0.403 | 3.42× | ok |
| Shootout-C++/lists1 | 0.128 | 0.281 | 2.20× | 0.413 | 3.23× | ok |
| Shootout-C++/matrix | 0.105 | 0.230 | 2.19× | 0.345 | 3.29× | ok |
| Shootout-C++/methcall | 0.109 | 0.235 | 2.16× | 0.361 | 3.31× | ok |
| Shootout-C++/moments | 0.141 | 0.301 | 2.13× | 0.428 | 3.04× | ok |
| Shootout-C++/random | 0.151 | 0.274 | 1.81× | 0.396 | 2.62× | ok |
| Shootout-C++/sieve | 0.136 | 0.295 | 2.17× | 0.522 | 3.84× | ok |
| SmallPT | 0.043 | 0.091 | 2.12× | 0.130 | 3.02× | ok |
| Stanford/Bubblesort | 0.014 | 0.039 | 2.79× | 0.044 | 3.14× | ok |
| Stanford/FloatMM | 0.014 | 0.036 | 2.57× | 0.047 | 3.36× | ok |
| Stanford/Puzzle | 0.015 | 0.039 | 2.60× | 0.049 | 3.27× | ok |
| Stanford/Treesort | 0.014 | 0.038 | 2.71× | 0.045 | 3.21× | ok |
| bg/binarytrees/2 | 0.112 | 0.235 | 2.10× | 0.402 | 3.59× | ok |
| bg/fannkuchredux/3 | 0.052 | 0.098 | 1.88× | 0.146 | 2.81× | ok |
| bg/fasta/1 | 0.078 | 0.156 | 2.00× | 0.238 | 3.05× | ok |
| bg/fasta/2 | 0.080 | 0.193 | 2.41× | 0.225 | 2.81× | ok |
| bg/fasta/3 | 0.122 | 0.269 | 2.20× | 0.410 | 3.36× | ok |
| bg/fasta/4 | 0.114 | 0.235 | 2.06× | 0.344 | 3.02× | ok |
| bg/fasta/6 | 0.206 | 0.451 | 2.19× | 0.654 | 3.17× | ok |
| bg/mandelbrot/0 | 0.211 | 0.545 | 2.58× | 0.747 | 3.54× | ok |
| bg/mandelbrot/2 | 0.144 | 0.343 | 2.38× | 0.420 | 2.92× | ok |
| bg/mandelbrot/3 | 0.146 | 0.294 | 2.01× | 0.581 | 3.98× | ok |
| bg/mandelbrot/5 | 0.067 | 0.134 | 2.00× | 0.277 | 4.13× | ok |
| bg/mandelbrot/7 | 0.066 | 0.133 | 2.02× | 0.203 | 3.08× | ok |
| bg/mandelbrot/9 | 0.061 | 0.124 | 2.03× | 0.185 | 3.03× | ok |
| bg/nbody/1 | 0.048 | 0.089 | 1.85× | 0.132 | 2.75× | ok |
| bg/nbody/2 | 0.046 | 0.099 | 2.15× | 0.144 | 3.13× | ok |
| bg/nbody/3 | 0.041 | 0.088 | 2.15× | 0.139 | 3.39× | ok |
| bg/nbody/6 | 0.040 | 0.090 | 2.25× | 0.131 | 3.27× | ok |
| bg/pidigits/4 | 0.186 | 0.406 | 2.18× | 0.690 | 3.71× | ok |
| bg/pidigits/5 | 0.116 | 0.255 | 2.20× | 0.416 | 3.59× | ok |
| bg/revcomp/1 | 0.115 | 0.288 | 2.50× | 0.397 | 3.45× | ok |
| bg/revcomp/5 | 0.129 | 0.254 | 1.97× | 0.478 | 3.71× | ok |
| bg/spectralnorm/1 | 0.170 | 0.353 | 2.08× | 0.681 | 4.01× | ok |
| box2d | 2.313 | 4.943 | 2.14× | 10.039 | 4.34× | ok |
| fmt | 0.718 | 1.725 | 2.40× | 2.741 | 3.82× | ok |
| hexxagon | 0.441 | 1.004 | 2.28× | 1.466 | 3.32× | ok |
| lambda | 0.080 | 0.222 | 2.77× | 0.279 | 3.49× | ok |
| minisat | 0.107 | 0.238 | 2.22× | 0.303 | 2.83× | ok |
| nlohmann-json | 0.567 | 1.526 | 2.69× | 2.567 | 4.53× | ok |
| pugixml | 0.311 | 0.706 | 2.27× | 1.464 | 4.71× | ok |
| pugixml-tests | 5.281 | 12.247 | 2.32× | 19.108 | 3.62× | ok |
| rapidjson | 0.170 | 0.397 | 2.34× | 0.581 | 3.42× | ok |
| re2 | 5.074 | 10.827 | 2.13× | 10.556 | 2.08× | ok |
| re2-test-re2 | 7.754 | 17.527 | 2.26× | 25.977 | 3.35× | ok |
| re2-test-search | 7.598 | 16.126 | 2.12× | 25.690 | 3.38× | ok |
| tramp3d-v4 | 0.688 | 3.855 | 5.60× | 2.706 | 3.93× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
