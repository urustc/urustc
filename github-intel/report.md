# Public benchmarks: Intel (GitHub)

Measured compiler: [`6a48f5910`](https://github.com/urustc/urustc/commit/6a48f5910f0da77a36c26d3ed7281330942deaf7) · [CI run](https://github.com/urustc/urustc/actions/runs/50585718305) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) 6973P-C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.27× | 78 | 2.93× | 78 |
| Compile CPU, `-O0` | 3.14× | 77 | 3.13× | 77 |
| Compile CPU, `-O3` | 4.21× | 80 | 3.75× | 80 |
| Compile peak RSS, `-O0` | 1.37× | 81 | 2.03× | 81 |
| Compile peak RSS, `-O3` | 1.63× | 81 | 2.13× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.13× | 81 | 1.09× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.930 to 1.041; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.82× |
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
| Adobe-C++/functionobjects | 0.071 | 0.278 | 3.92× | 0.237 | 3.34× | ok |
| Adobe-C++/loop_unroll | 0.055 | 0.614 | 11.16× | 0.190 | 3.45× | ok |
| Adobe-C++/simple_types_constant_folding | 0.061 | 0.723 | 11.85× | 0.228 | 3.74× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.053 | 0.518 | 9.77× | 0.254 | 4.79× | ok |
| Adobe-C++/stepanov_abstraction | 0.043 | 0.208 | 4.84× | 0.124 | 2.88× | ok |
| Adobe-C++/stepanov_vector | 0.071 | 0.304 | 4.28× | 0.264 | 3.72× | ok |
| Bullet | 4.957 | 19.872 | 4.01× | 17.447 | 3.52× | ok |
| CLAMR | 2.911 | 9.078 | 3.12× | 9.554 | 3.28× | ok |
| CoyoteBench/almabench | 0.033 | 0.081 | 2.45× | 0.083 | 2.52× | ok |
| CoyoteBench/fftbench | 0.116 | 0.273 | 2.35× | 0.370 | 3.19× | ok |
| CoyoteBench/huffbench | 0.035 | 0.070 | 2.00× | 0.089 | 2.54× | ok |
| CoyoteBench/lpbench | 0.032 | 0.083 | 2.59× | 0.094 | 2.94× | ok |
| DOE/HACCKernels | 0.117 | 0.321 | 2.74× | 0.354 | 3.03× | ok |
| DOE/HPCCG | 0.804 | 1.731 | 2.15× | 2.514 | 3.13× | ok |
| DOE/PENNANT | 1.758 | 4.603 | 2.62× | 4.490 | 2.55× | ok |
| DOE/miniFE | 0.686 | 2.354 | 3.43× | 2.478 | 3.61× | ok |
| Misc-C++-EH/spirit | 0.503 | 2.626 | 5.22× | 2.197 | 4.37× | ok |
| Misc-C++-Large/ray | 0.126 | 0.281 | 2.23× | 0.376 | 2.98× | ok |
| Misc-C++-Large/sphereflake | 0.098 | 0.222 | 2.27× | 0.324 | 3.31× | ok |
| Misc-C++/bigfib | 0.137 | 0.449 | 3.28× | 0.462 | 3.37× | ok |
| Misc-C++/oopack_v1p8 | 0.032 | 0.095 | 2.97× | 0.094 | 2.94× | ok |
| Misc-C++/stepanov_container | 0.162 | 0.635 | 3.92× | 0.606 | 3.74× | ok |
| Misc-C++/stepanov_v1p2 | 0.032 | 0.121 | 3.78× | 0.112 | 3.50× | ok |
| PAQ8p | 0.068 | 0.465 | 6.84× | 0.264 | 3.88× | ok |
| Prolangs-C++/life | 0.004 | 0.035 | — | 0.035 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.069 | 5.31× | 0.057 | 4.38× | ok |
| Prolangs-C++/primes | 0.006 | 0.026 | — | 0.030 | — | ok |
| Shootout-C++-EH/except | 0.085 | 0.181 | 2.13× | 0.231 | 2.72× | ok |
| Shootout-C++/ackermann | 0.077 | 0.173 | 2.25× | 0.224 | 2.91× | ok |
| Shootout-C++/ary3 | 0.092 | 0.211 | 2.29× | 0.250 | 2.72× | ok |
| Shootout-C++/fibo | 0.081 | 0.163 | 2.01× | 0.250 | 3.09× | ok |
| Shootout-C++/hash | 0.121 | 0.346 | 2.86× | 0.380 | 3.14× | ok |
| Shootout-C++/hash2 | 0.104 | 0.302 | 2.90× | 0.318 | 3.06× | ok |
| Shootout-C++/heapsort | 0.087 | 0.203 | 2.33× | 0.245 | 2.82× | ok |
| Shootout-C++/lists | 0.103 | 0.259 | 2.51× | 0.242 | 2.35× | ok |
| Shootout-C++/lists1 | 0.094 | 0.240 | 2.55× | 0.288 | 3.06× | ok |
| Shootout-C++/matrix | 0.075 | 0.170 | 2.27× | 0.216 | 2.88× | ok |
| Shootout-C++/methcall | 0.077 | 0.161 | 2.09× | 0.211 | 2.74× | ok |
| Shootout-C++/moments | 0.106 | 0.269 | 2.54× | 0.283 | 2.67× | ok |
| Shootout-C++/random | 0.092 | 0.192 | 2.09× | 0.256 | 2.78× | ok |
| Shootout-C++/sieve | 0.095 | 0.256 | 2.69× | 0.328 | 3.45× | ok |
| SmallPT | 0.030 | 0.092 | 3.07× | 0.089 | 2.97× | ok |
| Stanford/Bubblesort | 0.009 | 0.029 | — | 0.034 | — | ok |
| Stanford/FloatMM | 0.009 | 0.029 | — | 0.035 | — | ok |
| Stanford/Puzzle | 0.012 | 0.037 | 3.08× | 0.039 | 3.25× | ok |
| Stanford/Treesort | 0.010 | 0.032 | 3.20× | 0.036 | 3.60× | ok |
| bg/binarytrees/2 | 0.079 | 0.173 | 2.19× | 0.220 | 2.78× | ok |
| bg/fannkuchredux/3 | 0.037 | 0.081 | 2.19× | 0.107 | 2.89× | ok |
| bg/fasta/1 | 0.056 | 0.139 | 2.48× | 0.150 | 2.68× | ok |
| bg/fasta/2 | 0.059 | 0.135 | 2.29× | 0.154 | 2.61× | ok |
| bg/fasta/3 | 0.095 | 0.191 | 2.01× | 0.256 | 2.69× | ok |
| bg/fasta/4 | 0.085 | 0.167 | 1.96× | 0.202 | 2.38× | ok |
| bg/fasta/6 | 0.147 | 0.423 | 2.88× | 0.516 | 3.51× | ok |
| bg/mandelbrot/0 | 0.170 | 0.459 | 2.70× | 0.505 | 2.97× | ok |
| bg/mandelbrot/2 | 0.098 | 0.259 | 2.64× | 0.286 | 2.92× | ok |
| bg/mandelbrot/3 | 0.095 | 0.207 | 2.18× | 0.287 | 3.02× | ok |
| bg/mandelbrot/5 | 0.049 | 0.129 | 2.63× | 0.127 | 2.59× | ok |
| bg/mandelbrot/7 | 0.052 | 0.131 | 2.52× | 0.141 | 2.71× | ok |
| bg/mandelbrot/9 | 0.045 | 0.115 | 2.56× | 0.134 | 2.98× | ok |
| bg/nbody/1 | 0.030 | 0.118 | 3.93× | 0.098 | 3.27× | ok |
| bg/nbody/2 | 0.028 | 0.075 | 2.68× | 0.084 | 3.00× | ok |
| bg/nbody/3 | 0.027 | 0.077 | 2.85× | 0.090 | 3.33× | ok |
| bg/nbody/6 | 0.036 | 0.110 | 3.06× | 0.115 | 3.19× | ok |
| bg/pidigits/4 | 0.133 | 0.330 | 2.48× | 0.417 | 3.14× | ok |
| bg/pidigits/5 | 0.079 | 0.192 | 2.43× | 0.249 | 3.15× | ok |
| bg/revcomp/1 | 0.094 | 0.236 | 2.51× | 0.292 | 3.11× | ok |
| bg/revcomp/5 | 0.088 | 0.234 | 2.66× | 0.299 | 3.40× | ok |
| bg/spectralnorm/1 | 0.130 | 0.262 | 2.02× | 0.323 | 2.48× | ok |
| box2d | 1.545 | 4.751 | 3.08× | 3.640 | 2.36× | ok |
| fmt | 0.587 | 2.637 | 4.49× | 2.191 | 3.73× | ok |
| hexxagon | 0.256 | 0.733 | 2.86× | 0.809 | 3.16× | ok |
| lambda | 0.051 | 0.309 | 6.06× | 0.217 | 4.25× | ok |
| minisat | 0.059 | 0.293 | 4.97× | 0.241 | 4.08× | ok |
| nlohmann-json | 0.462 | 1.942 | 4.20× | 1.876 | 4.06× | ok |
| pugixml | 0.298 | 1.492 | 5.01× | 1.072 | 3.60× | ok |
| pugixml-tests | 3.985 | 16.371 | 4.11× | 13.037 | 3.27× | ok |
| rapidjson | 0.134 | 0.528 | 3.94× | 0.427 | 3.19× | ok |
| re2 | 2.630 | 11.980 | 4.56× | 7.371 | 2.80× | ok |
| re2-test-re2 | 5.291 | 16.291 | 3.08× | 17.413 | 3.29× | ok |
| re2-test-search | 5.041 | 15.119 | 3.00× | 15.840 | 3.14× | ok |
| tramp3d-v4 | 0.806 | 9.201 | 11.42× | 2.764 | 3.43× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.150 | 0.896 | 5.97× | 0.514 | 3.43× | ok |
| Adobe-C++/loop_unroll | 0.522 | 5.740 | 11.00× | 4.521 | 8.66× | ok |
| Adobe-C++/simple_types_constant_folding | 0.289 | 3.065 | 10.61× | 2.403 | 8.31× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.240 | 2.421 | 10.09× | 1.951 | 8.13× | ok |
| Adobe-C++/stepanov_abstraction | 0.137 | 1.118 | 8.16× | 0.511 | 3.73× | ok |
| Adobe-C++/stepanov_vector | 0.160 | 1.396 | 8.72× | 0.659 | 4.12× | ok |
| Bullet | 7.187 | 41.284 | 5.74× | 29.765 | 4.14× | ok |
| CLAMR | 4.612 | 26.074 | 5.65× | 18.439 | 4.00× | ok |
| CoyoteBench/almabench | 0.042 | 0.187 | 4.45× | 0.129 | 3.07× | ok |
| CoyoteBench/fftbench | 0.153 | 0.444 | 2.90× | 0.538 | 3.52× | ok |
| CoyoteBench/huffbench | 0.043 | 0.224 | 5.21× | 0.153 | 3.56× | ok |
| CoyoteBench/lpbench | 0.040 | 0.207 | 5.17× | 0.223 | 5.58× | ok |
| DOE/HACCKernels | 0.130 | 0.455 | 3.50× | 0.416 | 3.20× | ok |
| DOE/HPCCG | 0.879 | 2.479 | 2.82× | 2.453 | 2.79× | ok |
| DOE/PENNANT | 1.988 | 6.754 | 3.40× | 6.464 | 3.25× | ok |
| DOE/miniFE | 0.997 | 4.490 | 4.50× | 3.388 | 3.40× | ok |
| Misc-C++-EH/spirit | 0.679 | 3.809 | 5.61× | 3.849 | 5.67× | ok |
| Misc-C++-Large/ray | 0.131 | 0.534 | 4.08× | 0.431 | 3.29× | ok |
| Misc-C++-Large/sphereflake | 0.127 | 0.795 | 6.26× | 0.405 | 3.19× | ok |
| Misc-C++/bigfib | 0.175 | 0.646 | 3.69× | 0.522 | 2.98× | ok |
| Misc-C++/oopack_v1p8 | 0.041 | 0.187 | 4.56× | 0.173 | 4.22× | ok |
| Misc-C++/stepanov_container | 0.221 | 0.856 | 3.87× | 0.888 | 4.02× | ok |
| Misc-C++/stepanov_v1p2 | 0.044 | 0.238 | 5.41× | 0.210 | 4.77× | ok |
| PAQ8p | 0.366 | 3.961 | 10.82× | 1.859 | 5.08× | ok |
| Prolangs-C++/life | 0.011 | 0.113 | 10.27× | 0.074 | 6.73× | ok |
| Prolangs-C++/ocean | 0.025 | 0.232 | 9.28× | 0.138 | 5.52× | ok |
| Prolangs-C++/primes | 0.008 | 0.041 | — | 0.040 | — | ok |
| Shootout-C++-EH/except | 0.093 | 0.219 | 2.35× | 0.249 | 2.68× | ok |
| Shootout-C++/ackermann | 0.081 | 0.228 | 2.81× | 0.239 | 2.95× | ok |
| Shootout-C++/ary3 | 0.092 | 0.255 | 2.77× | 0.274 | 2.98× | ok |
| Shootout-C++/fibo | 0.084 | 0.229 | 2.73× | 0.278 | 3.31× | ok |
| Shootout-C++/hash | 0.143 | 0.448 | 3.13× | 0.470 | 3.29× | ok |
| Shootout-C++/hash2 | 0.128 | 0.451 | 3.52× | 0.498 | 3.89× | ok |
| Shootout-C++/heapsort | 0.090 | 0.240 | 2.67× | 0.283 | 3.14× | ok |
| Shootout-C++/lists | 0.097 | 0.298 | 3.07× | 0.284 | 2.93× | ok |
| Shootout-C++/lists1 | 0.103 | 0.284 | 2.76× | 0.335 | 3.25× | ok |
| Shootout-C++/matrix | 0.080 | 0.229 | 2.86× | 0.324 | 4.05× | ok |
| Shootout-C++/methcall | 0.076 | 0.214 | 2.82× | 0.230 | 3.03× | ok |
| Shootout-C++/moments | 0.123 | 0.335 | 2.72× | 0.348 | 2.83× | ok |
| Shootout-C++/random | 0.096 | 0.221 | 2.30× | 0.271 | 2.82× | ok |
| Shootout-C++/sieve | 0.104 | 0.279 | 2.68× | 0.342 | 3.29× | ok |
| SmallPT | 0.041 | 0.318 | 7.76× | 0.179 | 4.37× | ok |
| Stanford/Bubblesort | 0.012 | 0.058 | 4.83× | 0.053 | 4.42× | ok |
| Stanford/FloatMM | 0.013 | 0.065 | 5.00× | 0.073 | 5.62× | ok |
| Stanford/Puzzle | 0.025 | 0.129 | 5.16× | 0.128 | 5.12× | ok |
| Stanford/Treesort | 0.015 | 0.093 | 6.20× | 0.060 | 4.00× | ok |
| bg/binarytrees/2 | 0.092 | 0.456 | 4.96× | 0.273 | 2.97× | ok |
| bg/fannkuchredux/3 | 0.042 | 0.134 | 3.19× | 0.130 | 3.10× | ok |
| bg/fasta/1 | 0.062 | 0.184 | 2.97× | 0.184 | 2.97× | ok |
| bg/fasta/2 | 0.066 | 0.174 | 2.64× | 0.204 | 3.09× | ok |
| bg/fasta/3 | 0.096 | 0.243 | 2.53× | 0.317 | 3.30× | ok |
| bg/fasta/4 | 0.081 | 0.204 | 2.52× | 0.246 | 3.04× | ok |
| bg/fasta/6 | 0.163 | 0.495 | 3.04× | 0.572 | 3.51× | ok |
| bg/mandelbrot/0 | 0.197 | 0.707 | 3.59× | 0.688 | 3.49× | ok |
| bg/mandelbrot/2 | 0.104 | 0.308 | 2.96× | 0.343 | 3.30× | ok |
| bg/mandelbrot/3 | 0.119 | 0.261 | 2.19× | 0.316 | 2.66× | ok |
| bg/mandelbrot/5 | 0.057 | 0.163 | 2.86× | 0.175 | 3.07× | ok |
| bg/mandelbrot/7 | 0.061 | 0.202 | 3.31× | 0.185 | 3.03× | ok |
| bg/mandelbrot/9 | 0.053 | 0.199 | 3.75× | 0.176 | 3.32× | ok |
| bg/nbody/1 | 0.040 | 0.179 | 4.47× | 0.184 | 4.60× | ok |
| bg/nbody/2 | 0.037 | 0.141 | 3.81× | 0.132 | 3.57× | ok |
| bg/nbody/3 | 0.038 | 0.132 | 3.47× | 0.126 | 3.32× | ok |
| bg/nbody/6 | 0.041 | 0.172 | 4.20× | 0.208 | 5.07× | ok |
| bg/pidigits/4 | 0.145 | 0.373 | 2.57× | 0.476 | 3.28× | ok |
| bg/pidigits/5 | 0.098 | 0.220 | 2.24× | 0.313 | 3.19× | ok |
| bg/revcomp/1 | 0.101 | 0.283 | 2.80× | 0.357 | 3.53× | ok |
| bg/revcomp/5 | 0.100 | 0.236 | 2.36× | 0.330 | 3.30× | ok |
| bg/spectralnorm/1 | 0.140 | 0.353 | 2.52× | 0.378 | 2.70× | ok |
| box2d | 1.842 | 8.450 | 4.59× | 5.001 | 2.71× | ok |
| fmt | 1.144 | 6.088 | 5.32× | 4.426 | 3.87× | ok |
| hexxagon | 0.313 | 1.077 | 3.44× | 1.227 | 3.92× | ok |
| lambda | 0.125 | 1.131 | 9.05× | 0.545 | 4.36× | ok |
| minisat | 0.178 | 1.004 | 5.64× | 0.696 | 3.91× | ok |
| nlohmann-json | 0.836 | 3.611 | 4.32× | 3.404 | 4.07× | ok |
| pugixml | 0.812 | 6.069 | 7.47× | 3.718 | 4.58× | ok |
| pugixml-tests | 5.339 | 37.350 | 7.00× | 26.069 | 4.88× | ok |
| rapidjson | 0.259 | 1.333 | 5.15× | 0.795 | 3.07× | ok |
| re2 | 3.283 | 18.971 | 5.78× | 10.896 | 3.32× | ok |
| re2-test-re2 | 6.515 | 28.519 | 4.38× | 24.861 | 3.82× | ok |
| re2-test-search | 6.728 | 26.376 | 3.92× | 23.563 | 3.50× | ok |
| tramp3d-v4 | 2.739 | 24.623 | 8.99× | 15.021 | 5.48× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.066 | 0.147 | 2.23× | 0.202 | 3.06× | ok |
| Adobe-C++/loop_unroll | 0.038 | 0.108 | 2.84× | 0.111 | 2.92× | ok |
| Adobe-C++/simple_types_constant_folding | 0.042 | 0.111 | 2.64× | 0.118 | 2.81× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.039 | 0.102 | 2.62× | 0.129 | 3.31× | ok |
| Adobe-C++/stepanov_abstraction | 0.034 | 0.082 | 2.41× | 0.096 | 2.82× | ok |
| Adobe-C++/stepanov_vector | 0.062 | 0.134 | 2.16× | 0.213 | 3.44× | ok |
| Bullet | 4.504 | 10.935 | 2.43× | 15.949 | 3.54× | ok |
| CLAMR | 2.399 | 4.939 | 2.06× | 6.819 | 2.84× | ok |
| CoyoteBench/almabench | 0.033 | 0.069 | 2.09× | 0.078 | 2.36× | ok |
| CoyoteBench/fftbench | 0.108 | 0.240 | 2.22× | 0.359 | 3.32× | ok |
| CoyoteBench/huffbench | 0.035 | 0.059 | 1.69× | 0.085 | 2.43× | ok |
| CoyoteBench/lpbench | 0.033 | 0.068 | 2.06× | 0.083 | 2.52× | ok |
| DOE/HACCKernels | 0.116 | 0.283 | 2.44× | 0.339 | 2.92× | ok |
| DOE/HPCCG | 0.784 | 1.505 | 1.92× | 2.325 | 2.97× | ok |
| DOE/PENNANT | 1.475 | 3.051 | 2.07× | 4.208 | 2.85× | ok |
| DOE/miniFE | 0.621 | 1.517 | 2.44× | 2.091 | 3.37× | ok |
| Misc-C++-EH/spirit | 0.320 | 0.932 | 2.91× | 1.485 | 4.64× | ok |
| Misc-C++-Large/ray | 0.121 | 0.232 | 1.92× | 0.331 | 2.74× | ok |
| Misc-C++-Large/sphereflake | 0.094 | 0.195 | 2.07× | 0.308 | 3.28× | ok |
| Misc-C++/bigfib | 0.123 | 0.299 | 2.43× | 0.419 | 3.41× | ok |
| Misc-C++/oopack_v1p8 | 0.031 | 0.067 | 2.16× | 0.083 | 2.68× | ok |
| Misc-C++/stepanov_container | 0.146 | 0.363 | 2.49× | 0.510 | 3.49× | ok |
| Misc-C++/stepanov_v1p2 | 0.030 | 0.064 | 2.13× | 0.091 | 3.03× | ok |
| PAQ8p | 0.045 | 0.119 | 2.64× | 0.157 | 3.49× | ok |
| Prolangs-C++/life | 0.003 | 0.011 | — | 0.024 | — | ok |
| Prolangs-C++/ocean | 0.010 | 0.024 | 2.40× | 0.037 | 3.70× | ok |
| Prolangs-C++/primes | 0.006 | 0.017 | — | 0.027 | — | ok |
| Shootout-C++-EH/except | 0.084 | 0.177 | 2.11× | 0.215 | 2.56× | ok |
| Shootout-C++/ackermann | 0.077 | 0.177 | 2.30× | 0.213 | 2.77× | ok |
| Shootout-C++/ary3 | 0.087 | 0.191 | 2.20× | 0.233 | 2.68× | ok |
| Shootout-C++/fibo | 0.080 | 0.166 | 2.08× | 0.245 | 3.06× | ok |
| Shootout-C++/hash | 0.115 | 0.255 | 2.22× | 0.331 | 2.88× | ok |
| Shootout-C++/hash2 | 0.098 | 0.220 | 2.24× | 0.287 | 2.93× | ok |
| Shootout-C++/heapsort | 0.088 | 0.203 | 2.31× | 0.233 | 2.65× | ok |
| Shootout-C++/lists | 0.094 | 0.218 | 2.32× | 0.219 | 2.33× | ok |
| Shootout-C++/lists1 | 0.090 | 0.197 | 2.19× | 0.261 | 2.90× | ok |
| Shootout-C++/matrix | 0.075 | 0.168 | 2.24× | 0.204 | 2.72× | ok |
| Shootout-C++/methcall | 0.076 | 0.159 | 2.09× | 0.204 | 2.68× | ok |
| Shootout-C++/moments | 0.100 | 0.212 | 2.12× | 0.262 | 2.62× | ok |
| Shootout-C++/random | 0.092 | 0.193 | 2.10× | 0.250 | 2.72× | ok |
| Shootout-C++/sieve | 0.091 | 0.210 | 2.31× | 0.300 | 3.30× | ok |
| SmallPT | 0.029 | 0.059 | 2.03× | 0.082 | 2.83× | ok |
| Stanford/Bubblesort | 0.009 | 0.024 | — | 0.033 | — | ok |
| Stanford/FloatMM | 0.010 | 0.023 | 2.30× | 0.033 | 3.30× | ok |
| Stanford/Puzzle | 0.011 | 0.026 | 2.36× | 0.035 | 3.18× | ok |
| Stanford/Treesort | 0.010 | 0.026 | 2.60× | 0.034 | 3.40× | ok |
| bg/binarytrees/2 | 0.077 | 0.170 | 2.21× | 0.209 | 2.71× | ok |
| bg/fannkuchredux/3 | 0.038 | 0.069 | 1.82× | 0.094 | 2.47× | ok |
| bg/fasta/1 | 0.053 | 0.115 | 2.17× | 0.137 | 2.58× | ok |
| bg/fasta/2 | 0.056 | 0.106 | 1.89× | 0.134 | 2.39× | ok |
| bg/fasta/3 | 0.091 | 0.208 | 2.29× | 0.288 | 3.16× | ok |
| bg/fasta/4 | 0.081 | 0.162 | 2.00× | 0.192 | 2.37× | ok |
| bg/fasta/6 | 0.133 | 0.305 | 2.29× | 0.407 | 3.06× | ok |
| bg/mandelbrot/0 | 0.152 | 0.318 | 2.09× | 0.429 | 2.82× | ok |
| bg/mandelbrot/2 | 0.094 | 0.210 | 2.23× | 0.266 | 2.83× | ok |
| bg/mandelbrot/3 | 0.096 | 0.227 | 2.36× | 0.273 | 2.84× | ok |
| bg/mandelbrot/5 | 0.049 | 0.106 | 2.16× | 0.116 | 2.37× | ok |
| bg/mandelbrot/7 | 0.048 | 0.105 | 2.19× | 0.124 | 2.58× | ok |
| bg/mandelbrot/9 | 0.042 | 0.082 | 1.95× | 0.119 | 2.83× | ok |
| bg/nbody/1 | 0.029 | 0.068 | 2.34× | 0.083 | 2.86× | ok |
| bg/nbody/2 | 0.028 | 0.061 | 2.18× | 0.079 | 2.82× | ok |
| bg/nbody/3 | 0.027 | 0.061 | 2.26× | 0.077 | 2.85× | ok |
| bg/nbody/6 | 0.035 | 0.063 | 1.80× | 0.092 | 2.63× | ok |
| bg/pidigits/4 | 0.131 | 0.300 | 2.29× | 0.358 | 2.73× | ok |
| bg/pidigits/5 | 0.078 | 0.183 | 2.35× | 0.228 | 2.92× | ok |
| bg/revcomp/1 | 0.089 | 0.189 | 2.12× | 0.286 | 3.21× | ok |
| bg/revcomp/5 | 0.082 | 0.178 | 2.17× | 0.265 | 3.23× | ok |
| bg/spectralnorm/1 | 0.115 | 0.275 | 2.39× | 0.303 | 2.63× | ok |
| box2d | 1.550 | 3.408 | 2.20× | 3.526 | 2.27× | ok |
| fmt | 0.523 | 1.205 | 2.30× | 1.752 | 3.35× | ok |
| hexxagon | 0.247 | 0.655 | 2.65× | 0.760 | 3.08× | ok |
| lambda | 0.040 | 0.126 | 3.15× | 0.155 | 3.88× | ok |
| minisat | 0.049 | 0.127 | 2.59× | 0.175 | 3.57× | ok |
| nlohmann-json | 0.394 | 0.854 | 2.17× | 1.421 | 3.61× | ok |
| pugixml | 0.242 | 0.576 | 2.38× | 0.736 | 3.04× | ok |
| pugixml-tests | 3.332 | 8.117 | 2.44× | 10.229 | 3.07× | ok |
| rapidjson | 0.088 | 0.270 | 3.07× | 0.330 | 3.75× | ok |
| re2 | 3.079 | 7.145 | 2.32× | 6.175 | 2.01× | ok |
| re2-test-re2 | 4.762 | 10.906 | 2.29× | 14.406 | 3.03× | ok |
| re2-test-search | 4.049 | 10.355 | 2.56× | 14.718 | 3.63× | ok |
| tramp3d-v4 | 0.703 | 2.483 | 3.53× | 1.618 | 2.30× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
