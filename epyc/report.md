# Public benchmarks: AMD EPYC

Measured compiler: [`2e7dce15e`](https://github.com/urustc/urustc/commit/2e7dce15e3a4d46179119d5de6fefdd3a8e6dd1f) · [CI run](https://github.com/urustc/urustc/actions/runs/51576787642) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V74 80-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.20× | 79 | 2.92× | 79 |
| Compile CPU, `-O0` | 2.95× | 79 | 3.07× | 79 |
| Compile CPU, `-O3` | 4.14× | 80 | 3.76× | 80 |
| Compile peak RSS, `-O0` | 1.44× | 81 | 2.32× | 81 |
| Compile peak RSS, `-O3` | 1.72× | 81 | 2.45× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.22× | 81 | 1.25× | 81 |
| Run CPU, `-O3` | 1.02× | 80 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.790 to 1.050; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.086 | 0.292 | 3.40× | 0.281 | 3.27× | ok |
| Adobe-C++/loop_unroll | 0.068 | 0.604 | 8.88× | 0.233 | 3.43× | ok |
| Adobe-C++/simple_types_constant_folding | 0.070 | 0.698 | 9.97× | 0.291 | 4.16× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.059 | 0.509 | 8.63× | 0.231 | 3.92× | ok |
| Adobe-C++/stepanov_abstraction | 0.054 | 0.209 | 3.87× | 0.160 | 2.96× | ok |
| Adobe-C++/stepanov_vector | 0.084 | 0.350 | 4.17× | 0.315 | 3.75× | ok |
| Bullet | 5.758 | 20.466 | 3.55× | 19.552 | 3.40× | ok |
| CLAMR | 2.881 | 10.531 | 3.66× | 9.172 | 3.18× | ok |
| CoyoteBench/almabench | 0.035 | 0.102 | 2.91× | 0.092 | 2.63× | ok |
| CoyoteBench/fftbench | 0.135 | 0.302 | 2.24× | 0.390 | 2.89× | ok |
| CoyoteBench/huffbench | 0.037 | 0.081 | 2.19× | 0.095 | 2.57× | ok |
| CoyoteBench/lpbench | 0.035 | 0.086 | 2.46× | 0.088 | 2.51× | ok |
| DOE/HACCKernels | 0.140 | 0.311 | 2.22× | 0.390 | 2.79× | ok |
| DOE/HPCCG | 0.961 | 1.917 | 1.99× | 3.062 | 3.19× | ok |
| DOE/PENNANT | 1.885 | 4.586 | 2.43× | 5.163 | 2.74× | ok |
| DOE/miniFE | 0.757 | 2.488 | 3.29× | 2.411 | 3.18× | ok |
| Misc-C++-EH/spirit | 0.511 | 3.408 | 6.67× | 2.466 | 4.83× | ok |
| Misc-C++-Large/ray | 0.138 | 0.381 | 2.76× | 0.477 | 3.46× | ok |
| Misc-C++-Large/sphereflake | 0.118 | 0.272 | 2.31× | 0.355 | 3.01× | ok |
| Misc-C++/bigfib | 0.157 | 0.418 | 2.66× | 0.483 | 3.08× | ok |
| Misc-C++/oopack_v1p8 | 0.043 | 0.120 | 2.79× | 0.126 | 2.93× | ok |
| Misc-C++/stepanov_container | 0.203 | 0.665 | 3.28× | 0.708 | 3.49× | ok |
| Misc-C++/stepanov_v1p2 | 0.040 | 0.137 | 3.43× | 0.112 | 2.80× | ok |
| PAQ8p | 0.082 | 0.500 | 6.10× | 0.278 | 3.39× | ok |
| Prolangs-C++/life | 0.004 | 0.037 | — | 0.034 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.075 | 5.77× | 0.058 | 4.46× | ok |
| Prolangs-C++/primes | 0.006 | 0.028 | — | 0.033 | — | ok |
| Shootout-C++-EH/except | 0.098 | 0.190 | 1.94× | 0.268 | 2.73× | ok |
| Shootout-C++/ackermann | 0.092 | 0.190 | 2.07× | 0.266 | 2.89× | ok |
| Shootout-C++/ary3 | 0.111 | 0.255 | 2.30× | 0.393 | 3.54× | ok |
| Shootout-C++/fibo | 0.090 | 0.219 | 2.43× | 0.264 | 2.93× | ok |
| Shootout-C++/hash | 0.133 | 0.367 | 2.76× | 0.385 | 2.89× | ok |
| Shootout-C++/hash2 | 0.120 | 0.362 | 3.02× | 0.367 | 3.06× | ok |
| Shootout-C++/heapsort | 0.100 | 0.207 | 2.07× | 0.297 | 2.97× | ok |
| Shootout-C++/lists | 0.101 | 0.235 | 2.33× | 0.321 | 3.18× | ok |
| Shootout-C++/lists1 | 0.115 | 0.255 | 2.22× | 0.339 | 2.95× | ok |
| Shootout-C++/matrix | 0.094 | 0.190 | 2.02× | 0.268 | 2.85× | ok |
| Shootout-C++/methcall | 0.085 | 0.188 | 2.21× | 0.235 | 2.76× | ok |
| Shootout-C++/moments | 0.125 | 0.291 | 2.33× | 0.333 | 2.66× | ok |
| Shootout-C++/random | 0.104 | 0.212 | 2.04× | 0.300 | 2.88× | ok |
| Shootout-C++/sieve | 0.112 | 0.272 | 2.43× | 0.333 | 2.97× | ok |
| SmallPT | 0.037 | 0.102 | 2.76× | 0.111 | 3.00× | ok |
| Stanford/Bubblesort | 0.011 | 0.034 | 3.09× | 0.040 | 3.64× | ok |
| Stanford/FloatMM | 0.011 | 0.035 | 3.18× | 0.038 | 3.45× | ok |
| Stanford/Puzzle | 0.013 | 0.042 | 3.23× | 0.041 | 3.15× | ok |
| Stanford/Treesort | 0.011 | 0.036 | 3.27× | 0.040 | 3.64× | ok |
| bg/binarytrees/2 | 0.085 | 0.188 | 2.21× | 0.254 | 2.99× | ok |
| bg/fannkuchredux/3 | 0.043 | 0.086 | 2.00× | 0.103 | 2.40× | ok |
| bg/fasta/1 | 0.067 | 0.144 | 2.15× | 0.169 | 2.52× | ok |
| bg/fasta/2 | 0.064 | 0.148 | 2.31× | 0.164 | 2.56× | ok |
| bg/fasta/3 | 0.100 | 0.218 | 2.18× | 0.286 | 2.86× | ok |
| bg/fasta/4 | 0.091 | 0.175 | 1.92× | 0.237 | 2.60× | ok |
| bg/fasta/6 | 0.163 | 0.429 | 2.63× | 0.602 | 3.69× | ok |
| bg/mandelbrot/0 | 0.189 | 0.513 | 2.71× | 0.560 | 2.96× | ok |
| bg/mandelbrot/2 | 0.111 | 0.256 | 2.31× | 0.302 | 2.72× | ok |
| bg/mandelbrot/3 | 0.116 | 0.235 | 2.03× | 0.322 | 2.78× | ok |
| bg/mandelbrot/5 | 0.059 | 0.126 | 2.14× | 0.159 | 2.69× | ok |
| bg/mandelbrot/7 | 0.062 | 0.151 | 2.44× | 0.162 | 2.61× | ok |
| bg/mandelbrot/9 | 0.056 | 0.136 | 2.43× | 0.158 | 2.82× | ok |
| bg/nbody/1 | 0.036 | 0.134 | 3.72× | 0.110 | 3.06× | ok |
| bg/nbody/2 | 0.034 | 0.082 | 2.41× | 0.091 | 2.68× | ok |
| bg/nbody/3 | 0.031 | 0.084 | 2.71× | 0.087 | 2.81× | ok |
| bg/nbody/6 | 0.036 | 0.120 | 3.33× | 0.111 | 3.08× | ok |
| bg/pidigits/4 | 0.145 | 0.350 | 2.41× | 0.460 | 3.17× | ok |
| bg/pidigits/5 | 0.091 | 0.208 | 2.29× | 0.289 | 3.18× | ok |
| bg/revcomp/1 | 0.113 | 0.259 | 2.29× | 0.300 | 2.65× | ok |
| bg/revcomp/5 | 0.101 | 0.236 | 2.34× | 0.341 | 3.38× | ok |
| bg/spectralnorm/1 | 0.136 | 0.295 | 2.17× | 0.371 | 2.73× | ok |
| box2d | 2.069 | 4.926 | 2.38× | 6.775 | 3.27× | ok |
| fmt | 0.617 | 2.554 | 4.14× | 1.970 | 3.19× | ok |
| hexxagon | 0.374 | 0.801 | 2.14× | 0.994 | 2.66× | ok |
| lambda | 0.072 | 0.338 | 4.69× | 0.278 | 3.86× | ok |
| minisat | 0.087 | 0.359 | 4.13× | 0.251 | 2.89× | ok |
| nlohmann-json | 0.433 | 2.096 | 4.84× | 1.860 | 4.30× | ok |
| pugixml | 0.385 | 1.296 | 3.37× | 1.288 | 3.35× | ok |
| pugixml-tests | 4.452 | 17.144 | 3.85× | 14.238 | 3.20× | ok |
| rapidjson | 0.157 | 0.520 | 3.31× | 0.467 | 2.97× | ok |
| re2 | 4.040 | 12.008 | 2.97× | 8.244 | 2.04× | ok |
| re2-test-re2 | 5.905 | 17.322 | 2.93× | 19.242 | 3.26× | ok |
| re2-test-search | 5.770 | 16.883 | 2.93× | 17.603 | 3.05× | ok |
| tramp3d-v4 | 0.863 | 9.860 | 11.43× | 3.240 | 3.75× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.134 | 1.084 | 8.09× | 0.586 | 4.37× | ok |
| Adobe-C++/loop_unroll | 0.511 | 6.354 | 12.43× | 4.764 | 9.32× | ok |
| Adobe-C++/simple_types_constant_folding | 0.280 | 3.137 | 11.20× | 2.561 | 9.15× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.275 | 2.519 | 9.16× | 2.356 | 8.57× | ok |
| Adobe-C++/stepanov_abstraction | 0.130 | 1.226 | 9.43× | 0.518 | 3.98× | ok |
| Adobe-C++/stepanov_vector | 0.153 | 1.402 | 9.16× | 0.770 | 5.03× | ok |
| Bullet | 7.440 | 40.004 | 5.38× | 33.106 | 4.45× | ok |
| CLAMR | 4.777 | 25.454 | 5.33× | 20.128 | 4.21× | ok |
| CoyoteBench/almabench | 0.038 | 0.175 | 4.61× | 0.136 | 3.58× | ok |
| CoyoteBench/fftbench | 0.148 | 0.478 | 3.23× | 0.497 | 3.36× | ok |
| CoyoteBench/huffbench | 0.044 | 0.263 | 5.98× | 0.154 | 3.50× | ok |
| CoyoteBench/lpbench | 0.041 | 0.192 | 4.68× | 0.194 | 4.73× | ok |
| DOE/HACCKernels | 0.144 | 0.435 | 3.02× | 0.452 | 3.14× | ok |
| DOE/HPCCG | 0.988 | 2.954 | 2.99× | 3.048 | 3.09× | ok |
| DOE/PENNANT | 2.249 | 6.817 | 3.03× | 6.857 | 3.05× | ok |
| DOE/miniFE | 0.979 | 4.438 | 4.53× | 4.155 | 4.24× | ok |
| Misc-C++-EH/spirit | 0.724 | 4.339 | 5.99× | 4.494 | 6.21× | ok |
| Misc-C++-Large/ray | 0.146 | 0.633 | 4.34× | 0.411 | 2.82× | ok |
| Misc-C++-Large/sphereflake | 0.127 | 0.853 | 6.72× | 0.436 | 3.43× | ok |
| Misc-C++/bigfib | 0.188 | 0.607 | 3.23× | 0.688 | 3.66× | ok |
| Misc-C++/oopack_v1p8 | 0.051 | 0.231 | 4.53× | 0.204 | 4.00× | ok |
| Misc-C++/stepanov_container | 0.269 | 1.064 | 3.96× | 1.131 | 4.20× | ok |
| Misc-C++/stepanov_v1p2 | 0.049 | 0.273 | 5.57× | 0.210 | 4.29× | ok |
| PAQ8p | 0.352 | 4.178 | 11.87× | 1.980 | 5.63× | ok |
| Prolangs-C++/life | 0.010 | 0.113 | 11.30× | 0.076 | 7.60× | ok |
| Prolangs-C++/ocean | 0.025 | 0.233 | 9.32× | 0.129 | 5.16× | ok |
| Prolangs-C++/primes | 0.008 | 0.040 | — | 0.041 | — | ok |
| Shootout-C++-EH/except | 0.095 | 0.230 | 2.42× | 0.279 | 2.94× | ok |
| Shootout-C++/ackermann | 0.089 | 0.235 | 2.64× | 0.275 | 3.09× | ok |
| Shootout-C++/ary3 | 0.127 | 0.302 | 2.38× | 0.320 | 2.52× | ok |
| Shootout-C++/fibo | 0.094 | 0.229 | 2.44× | 0.276 | 2.94× | ok |
| Shootout-C++/hash | 0.150 | 0.453 | 3.02× | 0.458 | 3.05× | ok |
| Shootout-C++/hash2 | 0.143 | 0.465 | 3.25× | 0.507 | 3.55× | ok |
| Shootout-C++/heapsort | 0.114 | 0.289 | 2.54× | 0.316 | 2.77× | ok |
| Shootout-C++/lists | 0.107 | 0.265 | 2.48× | 0.322 | 3.01× | ok |
| Shootout-C++/lists1 | 0.123 | 0.300 | 2.44× | 0.376 | 3.06× | ok |
| Shootout-C++/matrix | 0.095 | 0.238 | 2.51× | 0.354 | 3.73× | ok |
| Shootout-C++/methcall | 0.092 | 0.218 | 2.37× | 0.275 | 2.99× | ok |
| Shootout-C++/moments | 0.133 | 0.364 | 2.74× | 0.409 | 3.08× | ok |
| Shootout-C++/random | 0.109 | 0.243 | 2.23× | 0.321 | 2.94× | ok |
| Shootout-C++/sieve | 0.115 | 0.307 | 2.67× | 0.372 | 3.23× | ok |
| SmallPT | 0.047 | 0.330 | 7.02× | 0.188 | 4.00× | ok |
| Stanford/Bubblesort | 0.014 | 0.063 | 4.50× | 0.056 | 4.00× | ok |
| Stanford/FloatMM | 0.015 | 0.072 | 4.80× | 0.078 | 5.20× | ok |
| Stanford/Puzzle | 0.025 | 0.143 | 5.72× | 0.131 | 5.24× | ok |
| Stanford/Treesort | 0.016 | 0.095 | 5.94× | 0.059 | 3.69× | ok |
| bg/binarytrees/2 | 0.088 | 0.477 | 5.42× | 0.275 | 3.13× | ok |
| bg/fannkuchredux/3 | 0.047 | 0.138 | 2.94× | 0.128 | 2.72× | ok |
| bg/fasta/1 | 0.072 | 0.197 | 2.74× | 0.206 | 2.86× | ok |
| bg/fasta/2 | 0.071 | 0.187 | 2.63× | 0.203 | 2.86× | ok |
| bg/fasta/3 | 0.103 | 0.261 | 2.53× | 0.325 | 3.16× | ok |
| bg/fasta/4 | 0.096 | 0.215 | 2.24× | 0.258 | 2.69× | ok |
| bg/fasta/6 | 0.196 | 0.556 | 2.84× | 0.630 | 3.21× | ok |
| bg/mandelbrot/0 | 0.207 | 0.723 | 3.49× | 0.791 | 3.82× | ok |
| bg/mandelbrot/2 | 0.119 | 0.314 | 2.64× | 0.392 | 3.29× | ok |
| bg/mandelbrot/3 | 0.116 | 0.280 | 2.41× | 0.340 | 2.93× | ok |
| bg/mandelbrot/5 | 0.059 | 0.166 | 2.81× | 0.194 | 3.29× | ok |
| bg/mandelbrot/7 | 0.071 | 0.218 | 3.07× | 0.218 | 3.07× | ok |
| bg/mandelbrot/9 | 0.065 | 0.205 | 3.15× | 0.199 | 3.06× | ok |
| bg/nbody/1 | 0.046 | 0.178 | 3.87× | 0.197 | 4.28× | ok |
| bg/nbody/2 | 0.041 | 0.147 | 3.59× | 0.139 | 3.39× | ok |
| bg/nbody/3 | 0.040 | 0.138 | 3.45× | 0.129 | 3.23× | ok |
| bg/nbody/6 | 0.050 | 0.187 | 3.74× | 0.201 | 4.02× | ok |
| bg/pidigits/4 | 0.154 | 0.388 | 2.52× | 0.510 | 3.31× | ok |
| bg/pidigits/5 | 0.094 | 0.237 | 2.52× | 0.313 | 3.33× | ok |
| bg/revcomp/1 | 0.112 | 0.291 | 2.60× | 0.348 | 3.11× | ok |
| bg/revcomp/5 | 0.105 | 0.305 | 2.90× | 0.310 | 2.95× | ok |
| bg/spectralnorm/1 | 0.144 | 0.384 | 2.67× | 0.536 | 3.72× | ok |
| box2d | 2.266 | 8.868 | 3.91× | 8.935 | 3.94× | ok |
| fmt | 1.092 | 6.087 | 5.57× | 3.867 | 3.54× | ok |
| hexxagon | 0.367 | 1.269 | 3.46× | 1.214 | 3.31× | ok |
| lambda | 0.146 | 1.176 | 8.05× | 0.709 | 4.86× | ok |
| minisat | 0.152 | 1.023 | 6.73× | 0.683 | 4.49× | ok |
| nlohmann-json | 0.847 | 3.832 | 4.52× | 3.462 | 4.09× | ok |
| pugixml | 0.836 | 6.330 | 7.57× | 4.357 | 5.21× | ok |
| pugixml-tests | 6.383 | 39.632 | 6.21× | 28.405 | 4.45× | ok |
| rapidjson | 0.241 | 1.314 | 5.45× | 0.809 | 3.36× | ok |
| re2 | 3.741 | 20.042 | 5.36× | 11.606 | 3.10× | ok |
| re2-test-re2 | 6.924 | 30.658 | 4.43× | 27.360 | 3.95× | ok |
| re2-test-search | 7.479 | 27.420 | 3.67× | 21.668 | 2.90× | ok |
| tramp3d-v4 | 2.460 | 19.892 | 8.09× | 15.860 | 6.45× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.078 | 0.162 | 2.08× | 0.244 | 3.13× | ok |
| Adobe-C++/loop_unroll | 0.049 | 0.119 | 2.43× | 0.136 | 2.78× | ok |
| Adobe-C++/simple_types_constant_folding | 0.049 | 0.124 | 2.53× | 0.144 | 2.94× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.045 | 0.118 | 2.62× | 0.128 | 2.84× | ok |
| Adobe-C++/stepanov_abstraction | 0.040 | 0.086 | 2.15× | 0.121 | 3.02× | ok |
| Adobe-C++/stepanov_vector | 0.086 | 0.165 | 1.92× | 0.256 | 2.98× | ok |
| Bullet | 5.332 | 12.999 | 2.44× | 16.130 | 3.03× | ok |
| CLAMR | 2.490 | 5.640 | 2.27× | 7.495 | 3.01× | ok |
| CoyoteBench/almabench | 0.034 | 0.088 | 2.59× | 0.085 | 2.50× | ok |
| CoyoteBench/fftbench | 0.132 | 0.260 | 1.97× | 0.366 | 2.77× | ok |
| CoyoteBench/huffbench | 0.036 | 0.070 | 1.94× | 0.090 | 2.50× | ok |
| CoyoteBench/lpbench | 0.035 | 0.072 | 2.06× | 0.082 | 2.34× | ok |
| DOE/HACCKernels | 0.135 | 0.274 | 2.03× | 0.361 | 2.67× | ok |
| DOE/HPCCG | 0.934 | 1.614 | 1.73× | 2.874 | 3.08× | ok |
| DOE/PENNANT | 1.722 | 3.885 | 2.26× | 5.051 | 2.93× | ok |
| DOE/miniFE | 0.691 | 1.678 | 2.43× | 2.067 | 2.99× | ok |
| Misc-C++-EH/spirit | 0.392 | 1.155 | 2.95× | 1.614 | 4.12× | ok |
| Misc-C++-Large/ray | 0.131 | 0.318 | 2.43× | 0.458 | 3.50× | ok |
| Misc-C++-Large/sphereflake | 0.115 | 0.237 | 2.06× | 0.342 | 2.97× | ok |
| Misc-C++/bigfib | 0.141 | 0.274 | 1.94× | 0.430 | 3.05× | ok |
| Misc-C++/oopack_v1p8 | 0.040 | 0.091 | 2.27× | 0.111 | 2.77× | ok |
| Misc-C++/stepanov_container | 0.181 | 0.400 | 2.21× | 0.597 | 3.30× | ok |
| Misc-C++/stepanov_v1p2 | 0.037 | 0.079 | 2.14× | 0.094 | 2.54× | ok |
| PAQ8p | 0.055 | 0.137 | 2.49× | 0.166 | 3.02× | ok |
| Prolangs-C++/life | 0.003 | 0.012 | — | 0.024 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.029 | 2.64× | 0.039 | 3.55× | ok |
| Prolangs-C++/primes | 0.007 | 0.020 | — | 0.029 | — | ok |
| Shootout-C++-EH/except | 0.090 | 0.193 | 2.14× | 0.254 | 2.82× | ok |
| Shootout-C++/ackermann | 0.090 | 0.190 | 2.11× | 0.251 | 2.79× | ok |
| Shootout-C++/ary3 | 0.109 | 0.234 | 2.15× | 0.372 | 3.41× | ok |
| Shootout-C++/fibo | 0.088 | 0.226 | 2.57× | 0.254 | 2.89× | ok |
| Shootout-C++/hash | 0.125 | 0.330 | 2.64× | 0.347 | 2.78× | ok |
| Shootout-C++/hash2 | 0.117 | 0.285 | 2.44× | 0.324 | 2.77× | ok |
| Shootout-C++/heapsort | 0.102 | 0.210 | 2.06× | 0.286 | 2.80× | ok |
| Shootout-C++/lists | 0.102 | 0.203 | 1.99× | 0.289 | 2.83× | ok |
| Shootout-C++/lists1 | 0.110 | 0.211 | 1.92× | 0.307 | 2.79× | ok |
| Shootout-C++/matrix | 0.088 | 0.192 | 2.18× | 0.254 | 2.89× | ok |
| Shootout-C++/methcall | 0.084 | 0.189 | 2.25× | 0.225 | 2.68× | ok |
| Shootout-C++/moments | 0.116 | 0.232 | 2.00× | 0.304 | 2.62× | ok |
| Shootout-C++/random | 0.105 | 0.215 | 2.05× | 0.294 | 2.80× | ok |
| Shootout-C++/sieve | 0.106 | 0.224 | 2.11× | 0.303 | 2.86× | ok |
| SmallPT | 0.035 | 0.070 | 2.00× | 0.099 | 2.83× | ok |
| Stanford/Bubblesort | 0.011 | 0.030 | 2.73× | 0.037 | 3.36× | ok |
| Stanford/FloatMM | 0.011 | 0.030 | 2.73× | 0.035 | 3.18× | ok |
| Stanford/Puzzle | 0.012 | 0.031 | 2.58× | 0.038 | 3.17× | ok |
| Stanford/Treesort | 0.011 | 0.030 | 2.73× | 0.037 | 3.36× | ok |
| bg/binarytrees/2 | 0.085 | 0.182 | 2.14× | 0.254 | 2.99× | ok |
| bg/fannkuchredux/3 | 0.042 | 0.073 | 1.74× | 0.099 | 2.36× | ok |
| bg/fasta/1 | 0.065 | 0.116 | 1.78× | 0.155 | 2.38× | ok |
| bg/fasta/2 | 0.062 | 0.118 | 1.90× | 0.150 | 2.42× | ok |
| bg/fasta/3 | 0.099 | 0.206 | 2.08× | 0.265 | 2.68× | ok |
| bg/fasta/4 | 0.092 | 0.171 | 1.86× | 0.219 | 2.38× | ok |
| bg/fasta/6 | 0.151 | 0.314 | 2.08× | 0.523 | 3.46× | ok |
| bg/mandelbrot/0 | 0.172 | 0.359 | 2.09× | 0.495 | 2.88× | ok |
| bg/mandelbrot/2 | 0.109 | 0.228 | 2.09× | 0.278 | 2.55× | ok |
| bg/mandelbrot/3 | 0.114 | 0.234 | 2.05× | 0.307 | 2.69× | ok |
| bg/mandelbrot/5 | 0.056 | 0.105 | 1.88× | 0.152 | 2.71× | ok |
| bg/mandelbrot/7 | 0.054 | 0.105 | 1.94× | 0.145 | 2.69× | ok |
| bg/mandelbrot/9 | 0.054 | 0.102 | 1.89× | 0.141 | 2.61× | ok |
| bg/nbody/1 | 0.035 | 0.080 | 2.29× | 0.100 | 2.86× | ok |
| bg/nbody/2 | 0.033 | 0.068 | 2.06× | 0.085 | 2.58× | ok |
| bg/nbody/3 | 0.032 | 0.069 | 2.16× | 0.097 | 3.03× | ok |
| bg/nbody/6 | 0.034 | 0.073 | 2.15× | 0.094 | 2.76× | ok |
| bg/pidigits/4 | 0.142 | 0.318 | 2.24× | 0.413 | 2.91× | ok |
| bg/pidigits/5 | 0.088 | 0.200 | 2.27× | 0.280 | 3.18× | ok |
| bg/revcomp/1 | 0.102 | 0.222 | 2.18× | 0.327 | 3.21× | ok |
| bg/revcomp/5 | 0.098 | 0.195 | 1.99× | 0.300 | 3.06× | ok |
| bg/spectralnorm/1 | 0.131 | 0.270 | 2.06× | 0.349 | 2.66× | ok |
| box2d | 1.762 | 3.541 | 2.01× | 5.727 | 3.25× | ok |
| fmt | 0.543 | 1.118 | 2.06× | 1.567 | 2.89× | ok |
| hexxagon | 0.345 | 0.648 | 1.88× | 0.995 | 2.88× | ok |
| lambda | 0.056 | 0.150 | 2.68× | 0.207 | 3.70× | ok |
| minisat | 0.069 | 0.176 | 2.55× | 0.201 | 2.91× | ok |
| nlohmann-json | 0.441 | 0.993 | 2.25× | 1.422 | 3.22× | ok |
| pugixml | 0.273 | 0.520 | 1.90× | 0.950 | 3.48× | ok |
| pugixml-tests | 3.830 | 9.053 | 2.36× | 13.134 | 3.43× | ok |
| rapidjson | 0.122 | 0.265 | 2.17× | 0.364 | 2.98× | ok |
| re2 | 3.693 | 8.006 | 2.17× | 7.576 | 2.05× | ok |
| re2-test-re2 | 5.420 | 11.435 | 2.11× | 17.054 | 3.15× | ok |
| re2-test-search | 5.220 | 11.262 | 2.16× | 17.096 | 3.28× | ok |
| tramp3d-v4 | 0.517 | 2.812 | 5.44× | 1.905 | 3.68× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
