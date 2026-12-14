# Public benchmarks: AMD EPYC

Measured compiler: [`8d12bb4bf`](https://github.com/urustc/urustc/commit/8d12bb4bffa0ecdd3acc0da5530e137e13074587) · [CI run](https://github.com/urustc/urustc/actions/runs/49327233373) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V74 80-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.15× | 79 | 2.84× | 79 |
| Compile CPU, `-O0` | 2.92× | 79 | 3.06× | 79 |
| Compile CPU, `-O3` | 4.16× | 80 | 3.82× | 80 |
| Compile peak RSS, `-O0` | 1.43× | 81 | 2.31× | 81 |
| Compile peak RSS, `-O3` | 1.71× | 81 | 2.43× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.97× | 81 | 0.93× | 81 |
| Run CPU, `-O0` | 1.21× | 81 | 1.24× | 81 |
| Run CPU, `-O3` | 1.02× | 80 | 1.02× | 80 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.933 to 1.040; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.088 | 0.292 | 3.32× | 0.224 | 2.55× | ok |
| Adobe-C++/loop_unroll | 0.078 | 0.604 | 7.74× | 0.229 | 2.94× | ok |
| Adobe-C++/simple_types_constant_folding | 0.082 | 0.712 | 8.68× | 0.299 | 3.65× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.059 | 0.508 | 8.61× | 0.237 | 4.02× | ok |
| Adobe-C++/stepanov_abstraction | 0.052 | 0.220 | 4.23× | 0.151 | 2.90× | ok |
| Adobe-C++/stepanov_vector | 0.099 | 0.325 | 3.28× | 0.273 | 2.76× | ok |
| Bullet | 6.937 | 20.092 | 2.90× | 19.782 | 2.85× | ok |
| CLAMR | 2.861 | 10.379 | 3.63× | 10.985 | 3.84× | ok |
| CoyoteBench/almabench | 0.034 | 0.097 | 2.85× | 0.094 | 2.76× | ok |
| CoyoteBench/fftbench | 0.129 | 0.303 | 2.35× | 0.366 | 2.84× | ok |
| CoyoteBench/huffbench | 0.043 | 0.092 | 2.14× | 0.091 | 2.12× | ok |
| CoyoteBench/lpbench | 0.036 | 0.083 | 2.31× | 0.096 | 2.67× | ok |
| DOE/HACCKernels | 0.138 | 0.359 | 2.60× | 0.413 | 2.99× | ok |
| DOE/HPCCG | 0.915 | 1.982 | 2.17× | 2.362 | 2.58× | ok |
| DOE/PENNANT | 1.834 | 4.329 | 2.36× | 5.391 | 2.94× | ok |
| DOE/miniFE | 0.806 | 2.188 | 2.71× | 2.592 | 3.22× | ok |
| Misc-C++-EH/spirit | 0.626 | 3.082 | 4.92× | 2.434 | 3.89× | ok |
| Misc-C++-Large/ray | 0.125 | 0.335 | 2.68× | 0.368 | 2.94× | ok |
| Misc-C++-Large/sphereflake | 0.111 | 0.235 | 2.12× | 0.324 | 2.92× | ok |
| Misc-C++/bigfib | 0.141 | 0.417 | 2.96× | 0.427 | 3.03× | ok |
| Misc-C++/oopack_v1p8 | 0.037 | 0.101 | 2.73× | 0.116 | 3.14× | ok |
| Misc-C++/stepanov_container | 0.205 | 0.647 | 3.16× | 0.833 | 4.06× | ok |
| Misc-C++/stepanov_v1p2 | 0.038 | 0.133 | 3.50× | 0.107 | 2.82× | ok |
| PAQ8p | 0.080 | 0.493 | 6.16× | 0.303 | 3.79× | ok |
| Prolangs-C++/life | 0.004 | 0.038 | — | 0.036 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.078 | 6.00× | 0.061 | 4.69× | ok |
| Prolangs-C++/primes | 0.007 | 0.028 | — | 0.031 | — | ok |
| Shootout-C++-EH/except | 0.098 | 0.198 | 2.02× | 0.252 | 2.57× | ok |
| Shootout-C++/ackermann | 0.097 | 0.193 | 1.99× | 0.323 | 3.33× | ok |
| Shootout-C++/ary3 | 0.099 | 0.230 | 2.32× | 0.294 | 2.97× | ok |
| Shootout-C++/fibo | 0.088 | 0.214 | 2.43× | 0.323 | 3.67× | ok |
| Shootout-C++/hash | 0.122 | 0.314 | 2.57× | 0.351 | 2.88× | ok |
| Shootout-C++/hash2 | 0.121 | 0.369 | 3.05× | 0.362 | 2.99× | ok |
| Shootout-C++/heapsort | 0.108 | 0.198 | 1.83× | 0.291 | 2.69× | ok |
| Shootout-C++/lists | 0.094 | 0.223 | 2.37× | 0.299 | 3.18× | ok |
| Shootout-C++/lists1 | 0.106 | 0.244 | 2.30× | 0.312 | 2.94× | ok |
| Shootout-C++/matrix | 0.081 | 0.184 | 2.27× | 0.244 | 3.01× | ok |
| Shootout-C++/methcall | 0.100 | 0.182 | 1.82× | 0.243 | 2.43× | ok |
| Shootout-C++/moments | 0.116 | 0.283 | 2.44× | 0.315 | 2.72× | ok |
| Shootout-C++/random | 0.117 | 0.212 | 1.81× | 0.296 | 2.53× | ok |
| Shootout-C++/sieve | 0.109 | 0.261 | 2.39× | 0.318 | 2.92× | ok |
| SmallPT | 0.034 | 0.103 | 3.03× | 0.113 | 3.32× | ok |
| Stanford/Bubblesort | 0.010 | 0.031 | 3.10× | 0.035 | 3.50× | ok |
| Stanford/FloatMM | 0.010 | 0.034 | 3.40× | 0.037 | 3.70× | ok |
| Stanford/Puzzle | 0.011 | 0.038 | 3.45× | 0.038 | 3.45× | ok |
| Stanford/Treesort | 0.010 | 0.032 | 3.20× | 0.036 | 3.60× | ok |
| bg/binarytrees/2 | 0.083 | 0.182 | 2.19× | 0.245 | 2.95× | ok |
| bg/fannkuchredux/3 | 0.039 | 0.084 | 2.15× | 0.098 | 2.51× | ok |
| bg/fasta/1 | 0.068 | 0.140 | 2.06× | 0.169 | 2.49× | ok |
| bg/fasta/2 | 0.062 | 0.140 | 2.26× | 0.160 | 2.58× | ok |
| bg/fasta/3 | 0.097 | 0.210 | 2.16× | 0.277 | 2.86× | ok |
| bg/fasta/4 | 0.094 | 0.174 | 1.85× | 0.223 | 2.37× | ok |
| bg/fasta/6 | 0.195 | 0.436 | 2.24× | 0.635 | 3.26× | ok |
| bg/mandelbrot/0 | 0.198 | 0.554 | 2.80× | 0.585 | 2.95× | ok |
| bg/mandelbrot/2 | 0.105 | 0.242 | 2.30× | 0.320 | 3.05× | ok |
| bg/mandelbrot/3 | 0.126 | 0.264 | 2.10× | 0.326 | 2.59× | ok |
| bg/mandelbrot/5 | 0.051 | 0.111 | 2.18× | 0.148 | 2.90× | ok |
| bg/mandelbrot/7 | 0.058 | 0.144 | 2.48× | 0.155 | 2.67× | ok |
| bg/mandelbrot/9 | 0.053 | 0.131 | 2.47× | 0.143 | 2.70× | ok |
| bg/nbody/1 | 0.036 | 0.116 | 3.22× | 0.105 | 2.92× | ok |
| bg/nbody/2 | 0.035 | 0.085 | 2.43× | 0.098 | 2.80× | ok |
| bg/nbody/3 | 0.032 | 0.080 | 2.50× | 0.090 | 2.81× | ok |
| bg/nbody/6 | 0.037 | 0.118 | 3.19× | 0.113 | 3.05× | ok |
| bg/pidigits/4 | 0.150 | 0.357 | 2.38× | 0.443 | 2.95× | ok |
| bg/pidigits/5 | 0.092 | 0.197 | 2.14× | 0.338 | 3.67× | ok |
| bg/revcomp/1 | 0.104 | 0.264 | 2.54× | 0.305 | 2.93× | ok |
| bg/revcomp/5 | 0.111 | 0.268 | 2.41× | 0.271 | 2.44× | ok |
| bg/spectralnorm/1 | 0.142 | 0.321 | 2.26× | 0.420 | 2.96× | ok |
| box2d | 1.837 | 5.115 | 2.78× | 6.884 | 3.75× | ok |
| fmt | 0.643 | 2.746 | 4.27× | 2.614 | 4.07× | ok |
| hexxagon | 0.310 | 0.771 | 2.49× | 1.087 | 3.51× | ok |
| lambda | 0.062 | 0.368 | 5.94× | 0.249 | 4.02× | ok |
| minisat | 0.086 | 0.349 | 4.06× | 0.279 | 3.24× | ok |
| nlohmann-json | 0.447 | 1.965 | 4.40× | 2.232 | 4.99× | ok |
| pugixml | 0.342 | 1.573 | 4.60× | 1.297 | 3.79× | ok |
| pugixml-tests | 4.565 | 17.262 | 3.78× | 16.913 | 3.70× | ok |
| rapidjson | 0.144 | 0.505 | 3.51× | 0.462 | 3.21× | ok |
| re2 | 4.039 | 11.734 | 2.91× | 8.421 | 2.08× | ok |
| re2-test-re2 | 5.864 | 17.216 | 2.94× | 19.666 | 3.35× | ok |
| re2-test-search | 6.287 | 16.736 | 2.66× | 13.180 | 2.10× | ok |
| tramp3d-v4 | 0.826 | 9.143 | 11.07× | 3.092 | 3.74× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.125 | 0.974 | 7.79× | 0.581 | 4.65× | ok |
| Adobe-C++/loop_unroll | 0.476 | 6.149 | 12.92× | 4.815 | 10.12× | ok |
| Adobe-C++/simple_types_constant_folding | 0.274 | 3.086 | 11.26× | 2.422 | 8.84× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.212 | 2.451 | 11.56× | 2.086 | 9.84× | ok |
| Adobe-C++/stepanov_abstraction | 0.116 | 1.229 | 10.59× | 0.577 | 4.97× | ok |
| Adobe-C++/stepanov_vector | 0.134 | 1.575 | 11.75× | 0.744 | 5.55× | ok |
| Bullet | 7.585 | 42.286 | 5.57× | 31.317 | 4.13× | ok |
| CLAMR | 4.649 | 25.930 | 5.58× | 21.166 | 4.55× | ok |
| CoyoteBench/almabench | 0.038 | 0.173 | 4.55× | 0.142 | 3.74× | ok |
| CoyoteBench/fftbench | 0.145 | 0.481 | 3.32× | 0.482 | 3.32× | ok |
| CoyoteBench/huffbench | 0.045 | 0.266 | 5.91× | 0.171 | 3.80× | ok |
| CoyoteBench/lpbench | 0.041 | 0.196 | 4.78× | 0.256 | 6.24× | ok |
| DOE/HACCKernels | 0.148 | 0.434 | 2.93× | 0.469 | 3.17× | ok |
| DOE/HPCCG | 0.982 | 3.022 | 3.08× | 2.717 | 2.77× | ok |
| DOE/PENNANT | 2.104 | 6.597 | 3.14× | 6.783 | 3.22× | ok |
| DOE/miniFE | 1.027 | 4.738 | 4.61× | 4.098 | 3.99× | ok |
| Misc-C++-EH/spirit | 0.711 | 4.394 | 6.18× | 4.245 | 5.97× | ok |
| Misc-C++-Large/ray | 0.130 | 0.600 | 4.62× | 0.408 | 3.14× | ok |
| Misc-C++-Large/sphereflake | 0.144 | 0.792 | 5.50× | 0.436 | 3.03× | ok |
| Misc-C++/bigfib | 0.166 | 0.550 | 3.31× | 0.548 | 3.30× | ok |
| Misc-C++/oopack_v1p8 | 0.044 | 0.187 | 4.25× | 0.190 | 4.32× | ok |
| Misc-C++/stepanov_container | 0.257 | 0.983 | 3.82× | 0.968 | 3.77× | ok |
| Misc-C++/stepanov_v1p2 | 0.046 | 0.265 | 5.76× | 0.238 | 5.17× | ok |
| PAQ8p | 0.300 | 4.101 | 13.67× | 2.028 | 6.76× | ok |
| Prolangs-C++/life | 0.011 | 0.110 | 10.00× | 0.078 | 7.09× | ok |
| Prolangs-C++/ocean | 0.024 | 0.222 | 9.25× | 0.124 | 5.17× | ok |
| Prolangs-C++/primes | 0.009 | 0.041 | — | 0.042 | — | ok |
| Shootout-C++-EH/except | 0.091 | 0.232 | 2.55× | 0.267 | 2.93× | ok |
| Shootout-C++/ackermann | 0.093 | 0.243 | 2.61× | 0.339 | 3.65× | ok |
| Shootout-C++/ary3 | 0.105 | 0.270 | 2.57× | 0.359 | 3.42× | ok |
| Shootout-C++/fibo | 0.105 | 0.227 | 2.16× | 0.329 | 3.13× | ok |
| Shootout-C++/hash | 0.138 | 0.465 | 3.37× | 0.469 | 3.40× | ok |
| Shootout-C++/hash2 | 0.160 | 0.481 | 3.01× | 0.486 | 3.04× | ok |
| Shootout-C++/heapsort | 0.112 | 0.231 | 2.06× | 0.307 | 2.74× | ok |
| Shootout-C++/lists | 0.107 | 0.269 | 2.51× | 0.335 | 3.13× | ok |
| Shootout-C++/lists1 | 0.116 | 0.280 | 2.41× | 0.354 | 3.05× | ok |
| Shootout-C++/matrix | 0.090 | 0.236 | 2.62× | 0.343 | 3.81× | ok |
| Shootout-C++/methcall | 0.084 | 0.222 | 2.64× | 0.258 | 3.07× | ok |
| Shootout-C++/moments | 0.131 | 0.351 | 2.68× | 0.390 | 2.98× | ok |
| Shootout-C++/random | 0.107 | 0.237 | 2.21× | 0.305 | 2.85× | ok |
| Shootout-C++/sieve | 0.115 | 0.292 | 2.54× | 0.356 | 3.10× | ok |
| SmallPT | 0.047 | 0.331 | 7.04× | 0.174 | 3.70× | ok |
| Stanford/Bubblesort | 0.012 | 0.057 | 4.75× | 0.051 | 4.25× | ok |
| Stanford/FloatMM | 0.015 | 0.065 | 4.33× | 0.071 | 4.73× | ok |
| Stanford/Puzzle | 0.022 | 0.126 | 5.73× | 0.121 | 5.50× | ok |
| Stanford/Treesort | 0.015 | 0.087 | 5.80× | 0.058 | 3.87× | ok |
| bg/binarytrees/2 | 0.086 | 0.457 | 5.31× | 0.261 | 3.03× | ok |
| bg/fannkuchredux/3 | 0.044 | 0.133 | 3.02× | 0.129 | 2.93× | ok |
| bg/fasta/1 | 0.073 | 0.176 | 2.41× | 0.212 | 2.90× | ok |
| bg/fasta/2 | 0.068 | 0.180 | 2.65× | 0.201 | 2.96× | ok |
| bg/fasta/3 | 0.100 | 0.247 | 2.47× | 0.314 | 3.14× | ok |
| bg/fasta/4 | 0.095 | 0.212 | 2.23× | 0.276 | 2.91× | ok |
| bg/fasta/6 | 0.182 | 0.506 | 2.78× | 0.679 | 3.73× | ok |
| bg/mandelbrot/0 | 0.204 | 0.831 | 4.07× | 0.786 | 3.85× | ok |
| bg/mandelbrot/2 | 0.111 | 0.293 | 2.64× | 0.358 | 3.23× | ok |
| bg/mandelbrot/3 | 0.117 | 0.324 | 2.77× | 0.331 | 2.83× | ok |
| bg/mandelbrot/5 | 0.054 | 0.150 | 2.78× | 0.178 | 3.30× | ok |
| bg/mandelbrot/7 | 0.065 | 0.219 | 3.37× | 0.196 | 3.02× | ok |
| bg/mandelbrot/9 | 0.060 | 0.197 | 3.28× | 0.185 | 3.08× | ok |
| bg/nbody/1 | 0.048 | 0.185 | 3.85× | 0.184 | 3.83× | ok |
| bg/nbody/2 | 0.041 | 0.149 | 3.63× | 0.137 | 3.34× | ok |
| bg/nbody/3 | 0.037 | 0.133 | 3.59× | 0.120 | 3.24× | ok |
| bg/nbody/6 | 0.049 | 0.187 | 3.82× | 0.198 | 4.04× | ok |
| bg/pidigits/4 | 0.154 | 0.395 | 2.56× | 0.496 | 3.22× | ok |
| bg/pidigits/5 | 0.103 | 0.232 | 2.25× | 0.295 | 2.86× | ok |
| bg/revcomp/1 | 0.114 | 0.275 | 2.41× | 0.338 | 2.96× | ok |
| bg/revcomp/5 | 0.098 | 0.290 | 2.96× | 0.303 | 3.09× | ok |
| bg/spectralnorm/1 | 0.141 | 0.389 | 2.76× | 0.479 | 3.40× | ok |
| box2d | 2.246 | 8.116 | 3.61× | 8.422 | 3.75× | ok |
| fmt | 1.059 | 5.576 | 5.27× | 4.953 | 4.68× | ok |
| hexxagon | 0.394 | 1.319 | 3.35× | 1.307 | 3.32× | ok |
| lambda | 0.119 | 1.270 | 10.67× | 0.574 | 4.82× | ok |
| minisat | 0.156 | 1.023 | 6.56× | 0.776 | 4.97× | ok |
| nlohmann-json | 0.864 | 3.364 | 3.89× | 3.398 | 3.93× | ok |
| pugixml | 0.728 | 6.073 | 8.34× | 3.814 | 5.24× | ok |
| pugixml-tests | 6.070 | 39.094 | 6.44× | 28.773 | 4.74× | ok |
| rapidjson | 0.267 | 1.330 | 4.98× | 0.842 | 3.15× | ok |
| re2 | 3.904 | 19.906 | 5.10× | 11.526 | 2.95× | ok |
| re2-test-re2 | 7.146 | 29.823 | 4.17× | 25.500 | 3.57× | ok |
| re2-test-search | 7.000 | 27.004 | 3.86× | 16.367 | 2.34× | ok |
| tramp3d-v4 | 2.566 | 19.058 | 7.43× | 15.012 | 5.85× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.082 | 0.166 | 2.02× | 0.196 | 2.39× | ok |
| Adobe-C++/loop_unroll | 0.051 | 0.128 | 2.51× | 0.135 | 2.65× | ok |
| Adobe-C++/simple_types_constant_folding | 0.056 | 0.121 | 2.16× | 0.146 | 2.61× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.046 | 0.111 | 2.41× | 0.124 | 2.70× | ok |
| Adobe-C++/stepanov_abstraction | 0.043 | 0.090 | 2.09× | 0.114 | 2.65× | ok |
| Adobe-C++/stepanov_vector | 0.082 | 0.142 | 1.73× | 0.218 | 2.66× | ok |
| Bullet | 5.363 | 12.619 | 2.35× | 16.281 | 3.04× | ok |
| CLAMR | 2.523 | 5.810 | 2.30× | 8.000 | 3.17× | ok |
| CoyoteBench/almabench | 0.034 | 0.082 | 2.41× | 0.089 | 2.62× | ok |
| CoyoteBench/fftbench | 0.128 | 0.271 | 2.12× | 0.339 | 2.65× | ok |
| CoyoteBench/huffbench | 0.042 | 0.080 | 1.90× | 0.087 | 2.07× | ok |
| CoyoteBench/lpbench | 0.035 | 0.069 | 1.97× | 0.093 | 2.66× | ok |
| DOE/HACCKernels | 0.134 | 0.330 | 2.46× | 0.374 | 2.79× | ok |
| DOE/HPCCG | 0.910 | 1.682 | 1.85× | 2.197 | 2.41× | ok |
| DOE/PENNANT | 1.755 | 3.382 | 1.93× | 4.733 | 2.70× | ok |
| DOE/miniFE | 0.740 | 1.467 | 1.98× | 2.248 | 3.04× | ok |
| Misc-C++-EH/spirit | 0.404 | 1.137 | 2.81× | 1.665 | 4.12× | ok |
| Misc-C++-Large/ray | 0.122 | 0.281 | 2.30× | 0.330 | 2.70× | ok |
| Misc-C++-Large/sphereflake | 0.106 | 0.210 | 1.98× | 0.316 | 2.98× | ok |
| Misc-C++/bigfib | 0.125 | 0.266 | 2.13× | 0.367 | 2.94× | ok |
| Misc-C++/oopack_v1p8 | 0.036 | 0.075 | 2.08× | 0.104 | 2.89× | ok |
| Misc-C++/stepanov_container | 0.187 | 0.398 | 2.13× | 0.702 | 3.75× | ok |
| Misc-C++/stepanov_v1p2 | 0.036 | 0.076 | 2.11× | 0.090 | 2.50× | ok |
| PAQ8p | 0.054 | 0.138 | 2.56× | 0.179 | 3.31× | ok |
| Prolangs-C++/life | 0.003 | 0.013 | — | 0.026 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.029 | 2.64× | 0.041 | 3.73× | ok |
| Prolangs-C++/primes | 0.008 | 0.020 | — | 0.030 | — | ok |
| Shootout-C++-EH/except | 0.095 | 0.197 | 2.07× | 0.242 | 2.55× | ok |
| Shootout-C++/ackermann | 0.094 | 0.197 | 2.10× | 0.315 | 3.35× | ok |
| Shootout-C++/ary3 | 0.095 | 0.210 | 2.21× | 0.277 | 2.92× | ok |
| Shootout-C++/fibo | 0.088 | 0.222 | 2.52× | 0.300 | 3.41× | ok |
| Shootout-C++/hash | 0.118 | 0.244 | 2.07× | 0.319 | 2.70× | ok |
| Shootout-C++/hash2 | 0.121 | 0.247 | 2.04× | 0.331 | 2.74× | ok |
| Shootout-C++/heapsort | 0.113 | 0.201 | 1.78× | 0.279 | 2.47× | ok |
| Shootout-C++/lists | 0.091 | 0.188 | 2.07× | 0.273 | 3.00× | ok |
| Shootout-C++/lists1 | 0.106 | 0.206 | 1.94× | 0.284 | 2.68× | ok |
| Shootout-C++/matrix | 0.081 | 0.183 | 2.26× | 0.233 | 2.88× | ok |
| Shootout-C++/methcall | 0.093 | 0.178 | 1.91× | 0.233 | 2.51× | ok |
| Shootout-C++/moments | 0.112 | 0.226 | 2.02× | 0.290 | 2.59× | ok |
| Shootout-C++/random | 0.126 | 0.215 | 1.71× | 0.310 | 2.46× | ok |
| Shootout-C++/sieve | 0.105 | 0.201 | 1.91× | 0.289 | 2.75× | ok |
| SmallPT | 0.034 | 0.070 | 2.06× | 0.104 | 3.06× | ok |
| Stanford/Bubblesort | 0.010 | 0.027 | 2.70× | 0.034 | 3.40× | ok |
| Stanford/FloatMM | 0.010 | 0.028 | 2.80× | 0.035 | 3.50× | ok |
| Stanford/Puzzle | 0.011 | 0.028 | 2.55× | 0.035 | 3.18× | ok |
| Stanford/Treesort | 0.011 | 0.027 | 2.45× | 0.034 | 3.09× | ok |
| bg/binarytrees/2 | 0.081 | 0.179 | 2.21× | 0.236 | 2.91× | ok |
| bg/fannkuchredux/3 | 0.039 | 0.073 | 1.87× | 0.093 | 2.38× | ok |
| bg/fasta/1 | 0.065 | 0.112 | 1.72× | 0.156 | 2.40× | ok |
| bg/fasta/2 | 0.060 | 0.112 | 1.87× | 0.149 | 2.48× | ok |
| bg/fasta/3 | 0.093 | 0.197 | 2.12× | 0.268 | 2.88× | ok |
| bg/fasta/4 | 0.091 | 0.168 | 1.85× | 0.213 | 2.34× | ok |
| bg/fasta/6 | 0.169 | 0.310 | 1.83× | 0.472 | 2.79× | ok |
| bg/mandelbrot/0 | 0.187 | 0.355 | 1.90× | 0.461 | 2.47× | ok |
| bg/mandelbrot/2 | 0.104 | 0.236 | 2.27× | 0.299 | 2.88× | ok |
| bg/mandelbrot/3 | 0.132 | 0.248 | 1.88× | 0.311 | 2.36× | ok |
| bg/mandelbrot/5 | 0.048 | 0.092 | 1.92× | 0.135 | 2.81× | ok |
| bg/mandelbrot/7 | 0.053 | 0.108 | 2.04× | 0.137 | 2.58× | ok |
| bg/mandelbrot/9 | 0.049 | 0.097 | 1.98× | 0.126 | 2.57× | ok |
| bg/nbody/1 | 0.034 | 0.069 | 2.03× | 0.090 | 2.65× | ok |
| bg/nbody/2 | 0.035 | 0.074 | 2.11× | 0.093 | 2.66× | ok |
| bg/nbody/3 | 0.032 | 0.065 | 2.03× | 0.086 | 2.69× | ok |
| bg/nbody/6 | 0.036 | 0.070 | 1.94× | 0.094 | 2.61× | ok |
| bg/pidigits/4 | 0.165 | 0.320 | 1.94× | 0.408 | 2.47× | ok |
| bg/pidigits/5 | 0.095 | 0.190 | 2.00× | 0.285 | 3.00× | ok |
| bg/revcomp/1 | 0.098 | 0.205 | 2.09× | 0.276 | 2.82× | ok |
| bg/revcomp/5 | 0.106 | 0.223 | 2.10× | 0.239 | 2.25× | ok |
| bg/spectralnorm/1 | 0.151 | 0.272 | 1.80× | 0.398 | 2.64× | ok |
| box2d | 1.821 | 3.532 | 1.94× | 5.898 | 3.24× | ok |
| fmt | 0.547 | 1.176 | 2.15× | 1.977 | 3.61× | ok |
| hexxagon | 0.304 | 0.686 | 2.26× | 1.082 | 3.56× | ok |
| lambda | 0.054 | 0.178 | 3.30× | 0.183 | 3.39× | ok |
| minisat | 0.073 | 0.164 | 2.25× | 0.203 | 2.78× | ok |
| nlohmann-json | 0.362 | 0.963 | 2.66× | 1.646 | 4.55× | ok |
| pugixml | 0.293 | 0.673 | 2.30× | 0.915 | 3.12× | ok |
| pugixml-tests | 3.906 | 8.728 | 2.23× | 12.793 | 3.28× | ok |
| rapidjson | 0.114 | 0.271 | 2.38× | 0.369 | 3.24× | ok |
| re2 | 3.731 | 7.852 | 2.10× | 7.118 | 1.91× | ok |
| re2-test-re2 | 5.557 | 11.846 | 2.13× | 16.497 | 2.97× | ok |
| re2-test-search | 5.299 | 10.881 | 2.05× | 16.322 | 3.08× | ok |
| tramp3d-v4 | 0.532 | 2.723 | 5.12× | 1.829 | 3.44× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
