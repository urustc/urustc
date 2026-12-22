# Public benchmarks: AMD EPYC

Measured compiler: [`9477c2506`](https://github.com/urustc/urustc/commit/9477c250686d63e227c28dac29b68090e76582a0) · [CI run](https://github.com/urustc/urustc/actions/runs/50994538316) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V74 80-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.19× | 79 | 2.88× | 79 |
| Compile CPU, `-O0` | 2.94× | 79 | 3.10× | 79 |
| Compile CPU, `-O3` | 4.05× | 80 | 3.76× | 80 |
| Compile peak RSS, `-O0` | 1.40× | 81 | 2.15× | 81 |
| Compile peak RSS, `-O3` | 1.67× | 81 | 2.26× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.22× | 81 | 1.26× | 81 |
| Run CPU, `-O3` | 1.02× | 80 | 1.02× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.953 to 1.083; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.089 | 0.293 | 3.29× | 0.239 | 2.69× | ok |
| Adobe-C++/loop_unroll | 0.069 | 0.606 | 8.78× | 0.226 | 3.28× | ok |
| Adobe-C++/simple_types_constant_folding | 0.071 | 0.698 | 9.83× | 0.297 | 4.18× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.062 | 0.518 | 8.35× | 0.240 | 3.87× | ok |
| Adobe-C++/stepanov_abstraction | 0.051 | 0.206 | 4.04× | 0.185 | 3.63× | ok |
| Adobe-C++/stepanov_vector | 0.091 | 0.349 | 3.84× | 0.306 | 3.36× | ok |
| Bullet | 6.240 | 20.390 | 3.27× | 19.345 | 3.10× | ok |
| CLAMR | 2.991 | 10.422 | 3.48× | 10.976 | 3.67× | ok |
| CoyoteBench/almabench | 0.037 | 0.097 | 2.62× | 0.093 | 2.51× | ok |
| CoyoteBench/fftbench | 0.132 | 0.293 | 2.22× | 0.393 | 2.98× | ok |
| CoyoteBench/huffbench | 0.036 | 0.085 | 2.36× | 0.092 | 2.56× | ok |
| CoyoteBench/lpbench | 0.036 | 0.085 | 2.36× | 0.096 | 2.67× | ok |
| DOE/HACCKernels | 0.133 | 0.325 | 2.44× | 0.407 | 3.06× | ok |
| DOE/HPCCG | 0.782 | 1.906 | 2.44× | 3.091 | 3.95× | ok |
| DOE/PENNANT | 1.762 | 4.328 | 2.46× | 5.077 | 2.88× | ok |
| DOE/miniFE | 0.750 | 2.221 | 2.96× | 2.582 | 3.44× | ok |
| Misc-C++-EH/spirit | 0.534 | 3.261 | 6.11× | 2.733 | 5.12× | ok |
| Misc-C++-Large/ray | 0.150 | 0.305 | 2.03× | 0.413 | 2.75× | ok |
| Misc-C++-Large/sphereflake | 0.120 | 0.248 | 2.07× | 0.431 | 3.59× | ok |
| Misc-C++/bigfib | 0.146 | 0.465 | 3.18× | 0.596 | 4.08× | ok |
| Misc-C++/oopack_v1p8 | 0.040 | 0.109 | 2.72× | 0.114 | 2.85× | ok |
| Misc-C++/stepanov_container | 0.217 | 0.661 | 3.05× | 0.663 | 3.06× | ok |
| Misc-C++/stepanov_v1p2 | 0.039 | 0.134 | 3.44× | 0.111 | 2.85× | ok |
| PAQ8p | 0.081 | 0.515 | 6.36× | 0.280 | 3.46× | ok |
| Prolangs-C++/life | 0.004 | 0.038 | — | 0.036 | — | ok |
| Prolangs-C++/ocean | 0.014 | 0.074 | 5.29× | 0.059 | 4.21× | ok |
| Prolangs-C++/primes | 0.006 | 0.029 | — | 0.034 | — | ok |
| Shootout-C++-EH/except | 0.096 | 0.206 | 2.15× | 0.266 | 2.77× | ok |
| Shootout-C++/ackermann | 0.098 | 0.203 | 2.07× | 0.263 | 2.68× | ok |
| Shootout-C++/ary3 | 0.100 | 0.231 | 2.31× | 0.293 | 2.93× | ok |
| Shootout-C++/fibo | 0.106 | 0.213 | 2.01× | 0.261 | 2.46× | ok |
| Shootout-C++/hash | 0.130 | 0.381 | 2.93× | 0.454 | 3.49× | ok |
| Shootout-C++/hash2 | 0.137 | 0.355 | 2.59× | 0.392 | 2.86× | ok |
| Shootout-C++/heapsort | 0.114 | 0.216 | 1.89× | 0.308 | 2.70× | ok |
| Shootout-C++/lists | 0.098 | 0.228 | 2.33× | 0.303 | 3.09× | ok |
| Shootout-C++/lists1 | 0.112 | 0.253 | 2.26× | 0.325 | 2.90× | ok |
| Shootout-C++/matrix | 0.084 | 0.190 | 2.26× | 0.250 | 2.98× | ok |
| Shootout-C++/methcall | 0.083 | 0.186 | 2.24× | 0.258 | 3.11× | ok |
| Shootout-C++/moments | 0.119 | 0.292 | 2.45× | 0.325 | 2.73× | ok |
| Shootout-C++/random | 0.103 | 0.203 | 1.97× | 0.286 | 2.78× | ok |
| Shootout-C++/sieve | 0.116 | 0.289 | 2.49× | 0.329 | 2.84× | ok |
| SmallPT | 0.032 | 0.102 | 3.19× | 0.096 | 3.00× | ok |
| Stanford/Bubblesort | 0.011 | 0.033 | 3.00× | 0.039 | 3.55× | ok |
| Stanford/FloatMM | 0.013 | 0.035 | 2.69× | 0.038 | 2.92× | ok |
| Stanford/Puzzle | 0.011 | 0.043 | 3.91× | 0.041 | 3.73× | ok |
| Stanford/Treesort | 0.012 | 0.036 | 3.00× | 0.038 | 3.17× | ok |
| bg/binarytrees/2 | 0.090 | 0.191 | 2.12× | 0.253 | 2.81× | ok |
| bg/fannkuchredux/3 | 0.044 | 0.092 | 2.09× | 0.110 | 2.50× | ok |
| bg/fasta/1 | 0.066 | 0.141 | 2.14× | 0.170 | 2.58× | ok |
| bg/fasta/2 | 0.063 | 0.140 | 2.22× | 0.160 | 2.54× | ok |
| bg/fasta/3 | 0.096 | 0.204 | 2.12× | 0.272 | 2.83× | ok |
| bg/fasta/4 | 0.094 | 0.191 | 2.03× | 0.226 | 2.40× | ok |
| bg/fasta/6 | 0.165 | 0.437 | 2.65× | 0.482 | 2.92× | ok |
| bg/mandelbrot/0 | 0.191 | 0.507 | 2.65× | 0.520 | 2.72× | ok |
| bg/mandelbrot/2 | 0.105 | 0.250 | 2.38× | 0.320 | 3.05× | ok |
| bg/mandelbrot/3 | 0.113 | 0.242 | 2.14× | 0.319 | 2.82× | ok |
| bg/mandelbrot/5 | 0.050 | 0.130 | 2.60× | 0.135 | 2.70× | ok |
| bg/mandelbrot/7 | 0.056 | 0.143 | 2.55× | 0.151 | 2.70× | ok |
| bg/mandelbrot/9 | 0.050 | 0.129 | 2.58× | 0.150 | 3.00× | ok |
| bg/nbody/1 | 0.036 | 0.112 | 3.11× | 0.108 | 3.00× | ok |
| bg/nbody/2 | 0.031 | 0.076 | 2.45× | 0.089 | 2.87× | ok |
| bg/nbody/3 | 0.037 | 0.082 | 2.22× | 0.096 | 2.59× | ok |
| bg/nbody/6 | 0.033 | 0.117 | 3.55× | 0.118 | 3.58× | ok |
| bg/pidigits/4 | 0.149 | 0.357 | 2.40× | 0.506 | 3.40× | ok |
| bg/pidigits/5 | 0.092 | 0.194 | 2.11× | 0.264 | 2.87× | ok |
| bg/revcomp/1 | 0.118 | 0.248 | 2.10× | 0.295 | 2.50× | ok |
| bg/revcomp/5 | 0.089 | 0.220 | 2.47× | 0.353 | 3.97× | ok |
| bg/spectralnorm/1 | 0.142 | 0.285 | 2.01× | 0.410 | 2.89× | ok |
| box2d | 1.950 | 5.217 | 2.68× | 6.426 | 3.30× | ok |
| fmt | 0.664 | 2.744 | 4.13× | 2.577 | 3.88× | ok |
| hexxagon | 0.307 | 0.782 | 2.55× | 1.104 | 3.60× | ok |
| lambda | 0.067 | 0.358 | 5.34× | 0.242 | 3.61× | ok |
| minisat | 0.070 | 0.314 | 4.49× | 0.322 | 4.60× | ok |
| nlohmann-json | 0.436 | 1.816 | 4.17× | 1.806 | 4.14× | ok |
| pugixml | 0.368 | 1.571 | 4.27× | 1.257 | 3.42× | ok |
| pugixml-tests | 4.728 | 16.828 | 3.56× | 14.166 | 3.00× | ok |
| rapidjson | 0.156 | 0.524 | 3.36× | 0.486 | 3.12× | ok |
| re2 | 4.023 | 11.942 | 2.97× | 8.095 | 2.01× | ok |
| re2-test-re2 | 5.743 | 17.646 | 3.07× | 20.025 | 3.49× | ok |
| re2-test-search | 5.793 | 16.897 | 2.92× | 17.286 | 2.98× | ok |
| tramp3d-v4 | 0.835 | 9.665 | 11.57× | 3.070 | 3.68× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.146 | 0.994 | 6.81× | 0.701 | 4.80× | ok |
| Adobe-C++/loop_unroll | 0.512 | 6.231 | 12.17× | 4.637 | 9.06× | ok |
| Adobe-C++/simple_types_constant_folding | 0.289 | 2.944 | 10.19× | 2.501 | 8.65× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.242 | 2.518 | 10.40× | 2.162 | 8.93× | ok |
| Adobe-C++/stepanov_abstraction | 0.131 | 1.290 | 9.85× | 0.532 | 4.06× | ok |
| Adobe-C++/stepanov_vector | 0.152 | 1.572 | 10.34× | 0.726 | 4.78× | ok |
| Bullet | 7.698 | 42.517 | 5.52× | 31.622 | 4.11× | ok |
| CLAMR | 4.965 | 26.091 | 5.25× | 19.830 | 3.99× | ok |
| CoyoteBench/almabench | 0.043 | 0.178 | 4.14× | 0.142 | 3.30× | ok |
| CoyoteBench/fftbench | 0.153 | 0.487 | 3.18× | 0.502 | 3.28× | ok |
| CoyoteBench/huffbench | 0.046 | 0.259 | 5.63× | 0.152 | 3.30× | ok |
| CoyoteBench/lpbench | 0.045 | 0.200 | 4.44× | 0.230 | 5.11× | ok |
| DOE/HACCKernels | 0.146 | 0.424 | 2.90× | 0.481 | 3.29× | ok |
| DOE/HPCCG | 0.842 | 2.595 | 3.08× | 2.758 | 3.28× | ok |
| DOE/PENNANT | 2.199 | 6.705 | 3.05× | 7.051 | 3.21× | ok |
| DOE/miniFE | 1.007 | 4.430 | 4.40× | 3.738 | 3.71× | ok |
| Misc-C++-EH/spirit | 0.750 | 3.931 | 5.24× | 4.209 | 5.61× | ok |
| Misc-C++-Large/ray | 0.148 | 0.565 | 3.82× | 0.590 | 3.99× | ok |
| Misc-C++-Large/sphereflake | 0.142 | 0.930 | 6.55× | 0.489 | 3.44× | ok |
| Misc-C++/bigfib | 0.176 | 0.707 | 4.02× | 0.741 | 4.21× | ok |
| Misc-C++/oopack_v1p8 | 0.047 | 0.204 | 4.34× | 0.192 | 4.09× | ok |
| Misc-C++/stepanov_container | 0.273 | 1.032 | 3.78× | 1.122 | 4.11× | ok |
| Misc-C++/stepanov_v1p2 | 0.048 | 0.225 | 4.69× | 0.232 | 4.83× | ok |
| PAQ8p | 0.356 | 4.376 | 12.29× | 1.987 | 5.58× | ok |
| Prolangs-C++/life | 0.011 | 0.124 | 11.27× | 0.080 | 7.27× | ok |
| Prolangs-C++/ocean | 0.029 | 0.232 | 8.00× | 0.135 | 4.66× | ok |
| Prolangs-C++/primes | 0.008 | 0.042 | — | 0.043 | — | ok |
| Shootout-C++-EH/except | 0.091 | 0.237 | 2.60× | 0.327 | 3.59× | ok |
| Shootout-C++/ackermann | 0.106 | 0.232 | 2.19× | 0.342 | 3.23× | ok |
| Shootout-C++/ary3 | 0.107 | 0.269 | 2.51× | 0.382 | 3.57× | ok |
| Shootout-C++/fibo | 0.094 | 0.273 | 2.90× | 0.339 | 3.61× | ok |
| Shootout-C++/hash | 0.149 | 0.513 | 3.44× | 0.479 | 3.21× | ok |
| Shootout-C++/hash2 | 0.173 | 0.592 | 3.42× | 0.495 | 2.86× | ok |
| Shootout-C++/heapsort | 0.121 | 0.236 | 1.95× | 0.318 | 2.63× | ok |
| Shootout-C++/lists | 0.105 | 0.263 | 2.50× | 0.381 | 3.63× | ok |
| Shootout-C++/lists1 | 0.122 | 0.295 | 2.42× | 0.375 | 3.07× | ok |
| Shootout-C++/matrix | 0.098 | 0.232 | 2.37× | 0.351 | 3.58× | ok |
| Shootout-C++/methcall | 0.090 | 0.224 | 2.49× | 0.269 | 2.99× | ok |
| Shootout-C++/moments | 0.131 | 0.356 | 2.72× | 0.390 | 2.98× | ok |
| Shootout-C++/random | 0.130 | 0.292 | 2.25× | 0.298 | 2.29× | ok |
| Shootout-C++/sieve | 0.121 | 0.290 | 2.40× | 0.348 | 2.88× | ok |
| SmallPT | 0.045 | 0.324 | 7.20× | 0.175 | 3.89× | ok |
| Stanford/Bubblesort | 0.014 | 0.063 | 4.50× | 0.057 | 4.07× | ok |
| Stanford/FloatMM | 0.015 | 0.072 | 4.80× | 0.077 | 5.13× | ok |
| Stanford/Puzzle | 0.023 | 0.138 | 6.00× | 0.133 | 5.78× | ok |
| Stanford/Treesort | 0.019 | 0.095 | 5.00× | 0.060 | 3.16× | ok |
| bg/binarytrees/2 | 0.093 | 0.480 | 5.16× | 0.270 | 2.90× | ok |
| bg/fannkuchredux/3 | 0.050 | 0.138 | 2.76× | 0.142 | 2.84× | ok |
| bg/fasta/1 | 0.076 | 0.179 | 2.36× | 0.211 | 2.78× | ok |
| bg/fasta/2 | 0.069 | 0.179 | 2.59× | 0.200 | 2.90× | ok |
| bg/fasta/3 | 0.100 | 0.254 | 2.54× | 0.372 | 3.72× | ok |
| bg/fasta/4 | 0.103 | 0.227 | 2.20× | 0.259 | 2.51× | ok |
| bg/fasta/6 | 0.171 | 0.524 | 3.06× | 0.595 | 3.48× | ok |
| bg/mandelbrot/0 | 0.219 | 0.722 | 3.30× | 0.800 | 3.65× | ok |
| bg/mandelbrot/2 | 0.114 | 0.292 | 2.56× | 0.356 | 3.12× | ok |
| bg/mandelbrot/3 | 0.125 | 0.321 | 2.57× | 0.359 | 2.87× | ok |
| bg/mandelbrot/5 | 0.053 | 0.165 | 3.11× | 0.165 | 3.11× | ok |
| bg/mandelbrot/7 | 0.064 | 0.215 | 3.36× | 0.194 | 3.03× | ok |
| bg/mandelbrot/9 | 0.058 | 0.200 | 3.45× | 0.197 | 3.40× | ok |
| bg/nbody/1 | 0.044 | 0.170 | 3.86× | 0.194 | 4.41× | ok |
| bg/nbody/2 | 0.039 | 0.139 | 3.56× | 0.136 | 3.49× | ok |
| bg/nbody/3 | 0.038 | 0.138 | 3.63× | 0.118 | 3.11× | ok |
| bg/nbody/6 | 0.045 | 0.187 | 4.16× | 0.194 | 4.31× | ok |
| bg/pidigits/4 | 0.149 | 0.380 | 2.55× | 0.516 | 3.46× | ok |
| bg/pidigits/5 | 0.096 | 0.229 | 2.39× | 0.285 | 2.97× | ok |
| bg/revcomp/1 | 0.126 | 0.280 | 2.22× | 0.341 | 2.71× | ok |
| bg/revcomp/5 | 0.094 | 0.263 | 2.80× | 0.413 | 4.39× | ok |
| bg/spectralnorm/1 | 0.138 | 0.372 | 2.70× | 0.486 | 3.52× | ok |
| box2d | 2.277 | 7.965 | 3.50× | 7.772 | 3.41× | ok |
| fmt | 1.169 | 5.663 | 4.84× | 4.856 | 4.15× | ok |
| hexxagon | 0.367 | 1.161 | 3.16× | 1.374 | 3.74× | ok |
| lambda | 0.126 | 1.239 | 9.83× | 0.565 | 4.48× | ok |
| minisat | 0.175 | 1.103 | 6.30× | 0.727 | 4.15× | ok |
| nlohmann-json | 0.765 | 3.238 | 4.23× | 3.158 | 4.13× | ok |
| pugixml | 0.840 | 6.021 | 7.17× | 4.063 | 4.84× | ok |
| pugixml-tests | 6.586 | 38.014 | 5.77× | 28.054 | 4.26× | ok |
| rapidjson | 0.265 | 1.307 | 4.93× | 0.699 | 2.64× | ok |
| re2 | 3.858 | 19.528 | 5.06× | 11.498 | 2.98× | ok |
| re2-test-re2 | 7.083 | 30.298 | 4.28× | 27.178 | 3.84× | ok |
| re2-test-search | 7.528 | 26.863 | 3.57× | 18.067 | 2.40× | ok |
| tramp3d-v4 | 2.523 | 18.151 | 7.19× | 14.689 | 5.82× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.083 | 0.168 | 2.02× | 0.181 | 2.18× | ok |
| Adobe-C++/loop_unroll | 0.049 | 0.120 | 2.45× | 0.134 | 2.73× | ok |
| Adobe-C++/simple_types_constant_folding | 0.049 | 0.131 | 2.67× | 0.148 | 3.02× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.046 | 0.114 | 2.48× | 0.130 | 2.83× | ok |
| Adobe-C++/stepanov_abstraction | 0.046 | 0.085 | 1.85× | 0.143 | 3.11× | ok |
| Adobe-C++/stepanov_vector | 0.081 | 0.169 | 2.09× | 0.251 | 3.10× | ok |
| Bullet | 5.716 | 12.992 | 2.27× | 16.288 | 2.85× | ok |
| CLAMR | 2.523 | 6.013 | 2.38× | 7.864 | 3.12× | ok |
| CoyoteBench/almabench | 0.035 | 0.082 | 2.34× | 0.086 | 2.46× | ok |
| CoyoteBench/fftbench | 0.139 | 0.262 | 1.88× | 0.365 | 2.63× | ok |
| CoyoteBench/huffbench | 0.036 | 0.074 | 2.06× | 0.089 | 2.47× | ok |
| CoyoteBench/lpbench | 0.035 | 0.070 | 2.00× | 0.089 | 2.54× | ok |
| DOE/HACCKernels | 0.133 | 0.287 | 2.16× | 0.376 | 2.83× | ok |
| DOE/HPCCG | 0.753 | 1.669 | 2.22× | 2.869 | 3.81× | ok |
| DOE/PENNANT | 1.772 | 3.412 | 1.93× | 4.942 | 2.79× | ok |
| DOE/miniFE | 0.700 | 1.505 | 2.15× | 2.046 | 2.92× | ok |
| Misc-C++-EH/spirit | 0.370 | 1.148 | 3.10× | 1.382 | 3.74× | ok |
| Misc-C++-Large/ray | 0.143 | 0.262 | 1.83× | 0.366 | 2.56× | ok |
| Misc-C++-Large/sphereflake | 0.121 | 0.225 | 1.86× | 0.406 | 3.36× | ok |
| Misc-C++/bigfib | 0.145 | 0.336 | 2.32× | 0.516 | 3.56× | ok |
| Misc-C++/oopack_v1p8 | 0.038 | 0.080 | 2.11× | 0.105 | 2.76× | ok |
| Misc-C++/stepanov_container | 0.187 | 0.407 | 2.18× | 0.580 | 3.10× | ok |
| Misc-C++/stepanov_v1p2 | 0.037 | 0.076 | 2.05× | 0.093 | 2.51× | ok |
| PAQ8p | 0.057 | 0.148 | 2.60× | 0.167 | 2.93× | ok |
| Prolangs-C++/life | 0.003 | 0.012 | — | 0.024 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.029 | 2.64× | 0.042 | 3.82× | ok |
| Prolangs-C++/primes | 0.006 | 0.021 | — | 0.031 | — | ok |
| Shootout-C++-EH/except | 0.096 | 0.199 | 2.07× | 0.247 | 2.57× | ok |
| Shootout-C++/ackermann | 0.099 | 0.208 | 2.10× | 0.256 | 2.59× | ok |
| Shootout-C++/ary3 | 0.097 | 0.215 | 2.22× | 0.277 | 2.86× | ok |
| Shootout-C++/fibo | 0.106 | 0.223 | 2.10× | 0.250 | 2.36× | ok |
| Shootout-C++/hash | 0.125 | 0.299 | 2.39× | 0.338 | 2.70× | ok |
| Shootout-C++/hash2 | 0.132 | 0.275 | 2.08× | 0.420 | 3.18× | ok |
| Shootout-C++/heapsort | 0.115 | 0.217 | 1.89× | 0.294 | 2.56× | ok |
| Shootout-C++/lists | 0.095 | 0.188 | 1.98× | 0.275 | 2.89× | ok |
| Shootout-C++/lists1 | 0.109 | 0.213 | 1.95× | 0.299 | 2.74× | ok |
| Shootout-C++/matrix | 0.083 | 0.186 | 2.24× | 0.241 | 2.90× | ok |
| Shootout-C++/methcall | 0.083 | 0.185 | 2.23× | 0.248 | 2.99× | ok |
| Shootout-C++/moments | 0.114 | 0.234 | 2.05× | 0.295 | 2.59× | ok |
| Shootout-C++/random | 0.107 | 0.211 | 1.97× | 0.275 | 2.57× | ok |
| Shootout-C++/sieve | 0.113 | 0.219 | 1.94× | 0.292 | 2.58× | ok |
| SmallPT | 0.031 | 0.069 | 2.23× | 0.086 | 2.77× | ok |
| Stanford/Bubblesort | 0.011 | 0.030 | 2.73× | 0.038 | 3.45× | ok |
| Stanford/FloatMM | 0.013 | 0.030 | 2.31× | 0.037 | 2.85× | ok |
| Stanford/Puzzle | 0.011 | 0.031 | 2.82× | 0.039 | 3.55× | ok |
| Stanford/Treesort | 0.012 | 0.030 | 2.50× | 0.036 | 3.00× | ok |
| bg/binarytrees/2 | 0.089 | 0.189 | 2.12× | 0.242 | 2.72× | ok |
| bg/fannkuchredux/3 | 0.044 | 0.082 | 1.86× | 0.105 | 2.39× | ok |
| bg/fasta/1 | 0.063 | 0.114 | 1.81× | 0.157 | 2.49× | ok |
| bg/fasta/2 | 0.061 | 0.115 | 1.89× | 0.147 | 2.41× | ok |
| bg/fasta/3 | 0.096 | 0.193 | 2.01× | 0.259 | 2.70× | ok |
| bg/fasta/4 | 0.090 | 0.208 | 2.31× | 0.257 | 2.86× | ok |
| bg/fasta/6 | 0.148 | 0.317 | 2.14× | 0.425 | 2.87× | ok |
| bg/mandelbrot/0 | 0.199 | 0.357 | 1.79× | 0.464 | 2.33× | ok |
| bg/mandelbrot/2 | 0.101 | 0.221 | 2.19× | 0.297 | 2.94× | ok |
| bg/mandelbrot/3 | 0.112 | 0.236 | 2.11× | 0.307 | 2.74× | ok |
| bg/mandelbrot/5 | 0.048 | 0.104 | 2.17× | 0.125 | 2.60× | ok |
| bg/mandelbrot/7 | 0.053 | 0.104 | 1.96× | 0.135 | 2.55× | ok |
| bg/mandelbrot/9 | 0.048 | 0.095 | 1.98× | 0.121 | 2.52× | ok |
| bg/nbody/1 | 0.034 | 0.068 | 2.00× | 0.092 | 2.71× | ok |
| bg/nbody/2 | 0.032 | 0.064 | 2.00× | 0.084 | 2.62× | ok |
| bg/nbody/3 | 0.034 | 0.067 | 1.97× | 0.091 | 2.68× | ok |
| bg/nbody/6 | 0.032 | 0.078 | 2.44× | 0.093 | 2.91× | ok |
| bg/pidigits/4 | 0.146 | 0.304 | 2.08× | 0.428 | 2.93× | ok |
| bg/pidigits/5 | 0.091 | 0.187 | 2.05× | 0.250 | 2.75× | ok |
| bg/revcomp/1 | 0.116 | 0.204 | 1.76× | 0.274 | 2.36× | ok |
| bg/revcomp/5 | 0.086 | 0.182 | 2.12× | 0.238 | 2.77× | ok |
| bg/spectralnorm/1 | 0.140 | 0.263 | 1.88× | 0.388 | 2.77× | ok |
| box2d | 1.772 | 3.751 | 2.12× | 6.133 | 3.46× | ok |
| fmt | 0.536 | 1.298 | 2.42× | 1.961 | 3.66× | ok |
| hexxagon | 0.300 | 0.737 | 2.46× | 1.020 | 3.40× | ok |
| lambda | 0.057 | 0.159 | 2.79× | 0.178 | 3.12× | ok |
| minisat | 0.060 | 0.147 | 2.45× | 0.247 | 4.12× | ok |
| nlohmann-json | 0.346 | 0.816 | 2.36× | 1.391 | 4.02× | ok |
| pugixml | 0.265 | 0.633 | 2.39× | 0.956 | 3.61× | ok |
| pugixml-tests | 3.901 | 8.595 | 2.20× | 12.510 | 3.21× | ok |
| rapidjson | 0.119 | 0.283 | 2.38× | 0.401 | 3.37× | ok |
| re2 | 3.715 | 7.137 | 1.92× | 7.043 | 1.90× | ok |
| re2-test-re2 | 5.418 | 11.210 | 2.07× | 17.163 | 3.17× | ok |
| re2-test-search | 4.723 | 11.743 | 2.49× | 17.323 | 3.67× | ok |
| tramp3d-v4 | 0.515 | 2.756 | 5.35× | 1.811 | 3.52× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
