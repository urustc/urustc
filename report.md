# Public benchmarks: AMD EPYC

Measured compiler: [`789542cbb`](https://github.com/urustc/urustc/commit/789542cbbe959ac1a83c9a3ae189fbc13360f4cd) · [CI run](https://github.com/urustc/urustc/actions/runs/50959888631) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V74 80-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.23× | 79 | 2.91× | 79 |
| Compile CPU, `-O0` | 3.00× | 79 | 3.12× | 79 |
| Compile CPU, `-O3` | 4.11× | 80 | 3.78× | 80 |
| Compile peak RSS, `-O0` | 1.46× | 81 | 2.37× | 81 |
| Compile peak RSS, `-O3` | 1.72× | 81 | 2.47× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.21× | 81 | 1.24× | 81 |
| Run CPU, `-O3` | 1.02× | 80 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.936 to 1.024; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.089 | 0.289 | 3.25× | 0.242 | 2.72× | ok |
| Adobe-C++/loop_unroll | 0.068 | 0.603 | 8.87× | 0.224 | 3.29× | ok |
| Adobe-C++/simple_types_constant_folding | 0.066 | 0.699 | 10.59× | 0.292 | 4.42× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.058 | 0.507 | 8.74× | 0.255 | 4.40× | ok |
| Adobe-C++/stepanov_abstraction | 0.047 | 0.197 | 4.19× | 0.159 | 3.38× | ok |
| Adobe-C++/stepanov_vector | 0.087 | 0.349 | 4.01× | 0.306 | 3.52× | ok |
| Bullet | 5.694 | 20.352 | 3.57× | 19.433 | 3.41× | ok |
| CLAMR | 3.004 | 10.186 | 3.39× | 10.067 | 3.35× | ok |
| CoyoteBench/almabench | 0.042 | 0.095 | 2.26× | 0.117 | 2.79× | ok |
| CoyoteBench/fftbench | 0.128 | 0.287 | 2.24× | 0.368 | 2.88× | ok |
| CoyoteBench/huffbench | 0.035 | 0.088 | 2.51× | 0.121 | 3.46× | ok |
| CoyoteBench/lpbench | 0.041 | 0.097 | 2.37× | 0.096 | 2.34× | ok |
| DOE/HACCKernels | 0.133 | 0.308 | 2.32× | 0.408 | 3.07× | ok |
| DOE/HPCCG | 0.780 | 1.878 | 2.41× | 2.419 | 3.10× | ok |
| DOE/PENNANT | 1.835 | 4.383 | 2.39× | 5.185 | 2.83× | ok |
| DOE/miniFE | 0.837 | 2.274 | 2.72× | 2.344 | 2.80× | ok |
| Misc-C++-EH/spirit | 0.533 | 3.269 | 6.13× | 2.131 | 4.00× | ok |
| Misc-C++-Large/ray | 0.135 | 0.323 | 2.39× | 0.419 | 3.10× | ok |
| Misc-C++-Large/sphereflake | 0.117 | 0.269 | 2.30× | 0.439 | 3.75× | ok |
| Misc-C++/bigfib | 0.145 | 0.510 | 3.52× | 0.425 | 2.93× | ok |
| Misc-C++/oopack_v1p8 | 0.040 | 0.109 | 2.72× | 0.119 | 2.97× | ok |
| Misc-C++/stepanov_container | 0.229 | 0.653 | 2.85× | 0.803 | 3.51× | ok |
| Misc-C++/stepanov_v1p2 | 0.046 | 0.135 | 2.93× | 0.114 | 2.48× | ok |
| PAQ8p | 0.084 | 0.518 | 6.17× | 0.262 | 3.12× | ok |
| Prolangs-C++/life | 0.004 | 0.036 | — | 0.034 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.073 | 5.62× | 0.057 | 4.38× | ok |
| Prolangs-C++/primes | 0.007 | 0.029 | — | 0.034 | — | ok |
| Shootout-C++-EH/except | 0.090 | 0.224 | 2.49× | 0.263 | 2.92× | ok |
| Shootout-C++/ackermann | 0.099 | 0.198 | 2.00× | 0.268 | 2.71× | ok |
| Shootout-C++/ary3 | 0.100 | 0.238 | 2.38× | 0.290 | 2.90× | ok |
| Shootout-C++/fibo | 0.088 | 0.221 | 2.51× | 0.257 | 2.92× | ok |
| Shootout-C++/hash | 0.127 | 0.335 | 2.64× | 0.365 | 2.87× | ok |
| Shootout-C++/hash2 | 0.122 | 0.355 | 2.91× | 0.368 | 3.02× | ok |
| Shootout-C++/heapsort | 0.108 | 0.228 | 2.11× | 0.293 | 2.71× | ok |
| Shootout-C++/lists | 0.091 | 0.237 | 2.60× | 0.281 | 3.09× | ok |
| Shootout-C++/lists1 | 0.109 | 0.251 | 2.30× | 0.315 | 2.89× | ok |
| Shootout-C++/matrix | 0.081 | 0.177 | 2.19× | 0.244 | 3.01× | ok |
| Shootout-C++/methcall | 0.084 | 0.189 | 2.25× | 0.278 | 3.31× | ok |
| Shootout-C++/moments | 0.123 | 0.285 | 2.32× | 0.327 | 2.66× | ok |
| Shootout-C++/random | 0.106 | 0.215 | 2.03× | 0.298 | 2.81× | ok |
| Shootout-C++/sieve | 0.106 | 0.266 | 2.51× | 0.323 | 3.05× | ok |
| SmallPT | 0.033 | 0.109 | 3.30× | 0.097 | 2.94× | ok |
| Stanford/Bubblesort | 0.011 | 0.033 | 3.00× | 0.041 | 3.73× | ok |
| Stanford/FloatMM | 0.011 | 0.036 | 3.27× | 0.038 | 3.45× | ok |
| Stanford/Puzzle | 0.012 | 0.042 | 3.50× | 0.039 | 3.25× | ok |
| Stanford/Treesort | 0.010 | 0.040 | 4.00× | 0.047 | 4.70× | ok |
| bg/binarytrees/2 | 0.089 | 0.197 | 2.21× | 0.259 | 2.91× | ok |
| bg/fannkuchredux/3 | 0.046 | 0.085 | 1.85× | 0.112 | 2.43× | ok |
| bg/fasta/1 | 0.062 | 0.154 | 2.48× | 0.166 | 2.68× | ok |
| bg/fasta/2 | 0.064 | 0.144 | 2.25× | 0.162 | 2.53× | ok |
| bg/fasta/3 | 0.097 | 0.210 | 2.16× | 0.282 | 2.91× | ok |
| bg/fasta/4 | 0.091 | 0.179 | 1.97× | 0.234 | 2.57× | ok |
| bg/fasta/6 | 0.180 | 0.444 | 2.47× | 0.591 | 3.28× | ok |
| bg/mandelbrot/0 | 0.182 | 0.547 | 3.01× | 0.543 | 2.98× | ok |
| bg/mandelbrot/2 | 0.111 | 0.249 | 2.24× | 0.316 | 2.85× | ok |
| bg/mandelbrot/3 | 0.101 | 0.258 | 2.55× | 0.340 | 3.37× | ok |
| bg/mandelbrot/5 | 0.051 | 0.138 | 2.71× | 0.148 | 2.90× | ok |
| bg/mandelbrot/7 | 0.057 | 0.143 | 2.51× | 0.155 | 2.72× | ok |
| bg/mandelbrot/9 | 0.056 | 0.157 | 2.80× | 0.141 | 2.52× | ok |
| bg/nbody/1 | 0.036 | 0.119 | 3.31× | 0.104 | 2.89× | ok |
| bg/nbody/2 | 0.032 | 0.079 | 2.47× | 0.095 | 2.97× | ok |
| bg/nbody/3 | 0.035 | 0.078 | 2.23× | 0.094 | 2.69× | ok |
| bg/nbody/6 | 0.035 | 0.115 | 3.29× | 0.143 | 4.09× | ok |
| bg/pidigits/4 | 0.170 | 0.346 | 2.04× | 0.485 | 2.85× | ok |
| bg/pidigits/5 | 0.095 | 0.191 | 2.01× | 0.268 | 2.82× | ok |
| bg/revcomp/1 | 0.101 | 0.258 | 2.55× | 0.337 | 3.34× | ok |
| bg/revcomp/5 | 0.108 | 0.263 | 2.44× | 0.370 | 3.43× | ok |
| bg/spectralnorm/1 | 0.135 | 0.289 | 2.14× | 0.413 | 3.06× | ok |
| box2d | 1.797 | 4.890 | 2.72× | 6.391 | 3.56× | ok |
| fmt | 0.619 | 2.685 | 4.34× | 2.022 | 3.27× | ok |
| hexxagon | 0.337 | 0.771 | 2.29× | 1.106 | 3.28× | ok |
| lambda | 0.075 | 0.379 | 5.05× | 0.278 | 3.71× | ok |
| minisat | 0.081 | 0.366 | 4.52× | 0.273 | 3.37× | ok |
| nlohmann-json | 0.434 | 2.172 | 5.00× | 2.284 | 5.26× | ok |
| pugixml | 0.353 | 1.604 | 4.54× | 1.290 | 3.65× | ok |
| pugixml-tests | 4.808 | 17.108 | 3.56× | 16.303 | 3.39× | ok |
| rapidjson | 0.160 | 0.537 | 3.36× | 0.504 | 3.15× | ok |
| re2 | 3.911 | 11.508 | 2.94× | 8.517 | 2.18× | ok |
| re2-test-re2 | 5.961 | 17.275 | 2.90× | 19.550 | 3.28× | ok |
| re2-test-search | 5.948 | 16.548 | 2.78× | 14.198 | 2.39× | ok |
| tramp3d-v4 | 0.830 | 9.229 | 11.12× | 3.195 | 3.85× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.124 | 1.089 | 8.78× | 0.502 | 4.05× | ok |
| Adobe-C++/loop_unroll | 0.510 | 6.042 | 11.85× | 4.879 | 9.57× | ok |
| Adobe-C++/simple_types_constant_folding | 0.282 | 2.948 | 10.45× | 2.541 | 9.01× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.240 | 2.491 | 10.38× | 1.934 | 8.06× | ok |
| Adobe-C++/stepanov_abstraction | 0.126 | 1.096 | 8.70× | 0.530 | 4.21× | ok |
| Adobe-C++/stepanov_vector | 0.151 | 1.572 | 10.41× | 0.752 | 4.98× | ok |
| Bullet | 7.713 | 42.816 | 5.55× | 30.350 | 3.93× | ok |
| CLAMR | 4.973 | 25.847 | 5.20× | 20.144 | 4.05× | ok |
| CoyoteBench/almabench | 0.041 | 0.209 | 5.10× | 0.158 | 3.85× | ok |
| CoyoteBench/fftbench | 0.144 | 0.450 | 3.13× | 0.489 | 3.40× | ok |
| CoyoteBench/huffbench | 0.044 | 0.254 | 5.77× | 0.148 | 3.36× | ok |
| CoyoteBench/lpbench | 0.045 | 0.229 | 5.09× | 0.207 | 4.60× | ok |
| DOE/HACCKernels | 0.150 | 0.432 | 2.88× | 0.484 | 3.23× | ok |
| DOE/HPCCG | 0.865 | 2.658 | 3.07× | 2.764 | 3.20× | ok |
| DOE/PENNANT | 2.144 | 6.813 | 3.18× | 7.141 | 3.33× | ok |
| DOE/miniFE | 0.978 | 4.643 | 4.75× | 4.430 | 4.53× | ok |
| Misc-C++-EH/spirit | 0.789 | 4.037 | 5.12× | 4.216 | 5.34× | ok |
| Misc-C++-Large/ray | 0.150 | 0.537 | 3.58× | 0.521 | 3.47× | ok |
| Misc-C++-Large/sphereflake | 0.142 | 0.938 | 6.61× | 0.490 | 3.45× | ok |
| Misc-C++/bigfib | 0.167 | 0.708 | 4.24× | 0.618 | 3.70× | ok |
| Misc-C++/oopack_v1p8 | 0.048 | 0.199 | 4.15× | 0.190 | 3.96× | ok |
| Misc-C++/stepanov_container | 0.280 | 1.024 | 3.66× | 1.064 | 3.80× | ok |
| Misc-C++/stepanov_v1p2 | 0.044 | 0.241 | 5.48× | 0.245 | 5.57× | ok |
| PAQ8p | 0.363 | 4.433 | 12.21× | 1.865 | 5.14× | ok |
| Prolangs-C++/life | 0.011 | 0.109 | 9.91× | 0.074 | 6.73× | ok |
| Prolangs-C++/ocean | 0.026 | 0.222 | 8.54× | 0.130 | 5.00× | ok |
| Prolangs-C++/primes | 0.008 | 0.041 | — | 0.042 | — | ok |
| Shootout-C++-EH/except | 0.090 | 0.259 | 2.88× | 0.273 | 3.03× | ok |
| Shootout-C++/ackermann | 0.097 | 0.249 | 2.57× | 0.337 | 3.47× | ok |
| Shootout-C++/ary3 | 0.105 | 0.269 | 2.56× | 0.349 | 3.32× | ok |
| Shootout-C++/fibo | 0.096 | 0.233 | 2.43× | 0.270 | 2.81× | ok |
| Shootout-C++/hash | 0.142 | 0.455 | 3.20× | 0.450 | 3.17× | ok |
| Shootout-C++/hash2 | 0.149 | 0.442 | 2.97× | 0.510 | 3.42× | ok |
| Shootout-C++/heapsort | 0.111 | 0.279 | 2.51× | 0.309 | 2.78× | ok |
| Shootout-C++/lists | 0.100 | 0.251 | 2.51× | 0.307 | 3.07× | ok |
| Shootout-C++/lists1 | 0.121 | 0.290 | 2.40× | 0.347 | 2.87× | ok |
| Shootout-C++/matrix | 0.099 | 0.230 | 2.32× | 0.342 | 3.45× | ok |
| Shootout-C++/methcall | 0.085 | 0.222 | 2.61× | 0.268 | 3.15× | ok |
| Shootout-C++/moments | 0.133 | 0.349 | 2.62× | 0.395 | 2.97× | ok |
| Shootout-C++/random | 0.108 | 0.240 | 2.22× | 0.391 | 3.62× | ok |
| Shootout-C++/sieve | 0.111 | 0.330 | 2.97× | 0.386 | 3.48× | ok |
| SmallPT | 0.044 | 0.322 | 7.32× | 0.183 | 4.16× | ok |
| Stanford/Bubblesort | 0.014 | 0.062 | 4.43× | 0.058 | 4.14× | ok |
| Stanford/FloatMM | 0.015 | 0.071 | 4.73× | 0.075 | 5.00× | ok |
| Stanford/Puzzle | 0.024 | 0.136 | 5.67× | 0.138 | 5.75× | ok |
| Stanford/Treesort | 0.015 | 0.100 | 6.67× | 0.048 | 3.20× | ok |
| bg/binarytrees/2 | 0.092 | 0.483 | 5.25× | 0.265 | 2.88× | ok |
| bg/fannkuchredux/3 | 0.051 | 0.146 | 2.86× | 0.144 | 2.82× | ok |
| bg/fasta/1 | 0.077 | 0.194 | 2.52× | 0.203 | 2.64× | ok |
| bg/fasta/2 | 0.068 | 0.179 | 2.63× | 0.200 | 2.94× | ok |
| bg/fasta/3 | 0.104 | 0.251 | 2.41× | 0.376 | 3.62× | ok |
| bg/fasta/4 | 0.107 | 0.254 | 2.37× | 0.341 | 3.19× | ok |
| bg/fasta/6 | 0.187 | 0.502 | 2.68× | 0.666 | 3.56× | ok |
| bg/mandelbrot/0 | 0.209 | 0.710 | 3.40× | 0.748 | 3.58× | ok |
| bg/mandelbrot/2 | 0.118 | 0.349 | 2.96× | 0.356 | 3.02× | ok |
| bg/mandelbrot/3 | 0.121 | 0.266 | 2.20× | 0.337 | 2.79× | ok |
| bg/mandelbrot/5 | 0.054 | 0.153 | 2.83× | 0.178 | 3.30× | ok |
| bg/mandelbrot/7 | 0.065 | 0.216 | 3.32× | 0.200 | 3.08× | ok |
| bg/mandelbrot/9 | 0.062 | 0.195 | 3.15× | 0.184 | 2.97× | ok |
| bg/nbody/1 | 0.044 | 0.180 | 4.09× | 0.188 | 4.27× | ok |
| bg/nbody/2 | 0.044 | 0.140 | 3.18× | 0.137 | 3.11× | ok |
| bg/nbody/3 | 0.040 | 0.138 | 3.45× | 0.127 | 3.17× | ok |
| bg/nbody/6 | 0.044 | 0.178 | 4.05× | 0.218 | 4.95× | ok |
| bg/pidigits/4 | 0.171 | 0.385 | 2.25× | 0.520 | 3.04× | ok |
| bg/pidigits/5 | 0.095 | 0.226 | 2.38× | 0.286 | 3.01× | ok |
| bg/revcomp/1 | 0.130 | 0.285 | 2.19× | 0.373 | 2.87× | ok |
| bg/revcomp/5 | 0.104 | 0.294 | 2.83× | 0.370 | 3.56× | ok |
| bg/spectralnorm/1 | 0.142 | 0.376 | 2.65× | 0.469 | 3.30× | ok |
| box2d | 2.247 | 8.120 | 3.61× | 8.229 | 3.66× | ok |
| fmt | 1.083 | 5.453 | 5.04× | 5.020 | 4.64× | ok |
| hexxagon | 0.361 | 1.307 | 3.62× | 1.307 | 3.62× | ok |
| lambda | 0.141 | 1.172 | 8.31× | 0.653 | 4.63× | ok |
| minisat | 0.158 | 1.207 | 7.64× | 0.746 | 4.72× | ok |
| nlohmann-json | 0.767 | 3.364 | 4.39× | 3.400 | 4.43× | ok |
| pugixml | 0.847 | 6.110 | 7.21× | 4.131 | 4.88× | ok |
| pugixml-tests | 6.571 | 38.224 | 5.82× | 28.522 | 4.34× | ok |
| rapidjson | 0.263 | 1.344 | 5.11× | 0.829 | 3.15× | ok |
| re2 | 3.940 | 19.324 | 4.90× | 11.815 | 3.00× | ok |
| re2-test-re2 | 7.132 | 30.273 | 4.24× | 27.492 | 3.85× | ok |
| re2-test-search | 7.153 | 27.832 | 3.89× | 16.187 | 2.26× | ok |
| tramp3d-v4 | 2.512 | 17.879 | 7.12× | 15.384 | 6.12× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.079 | 0.164 | 2.08× | 0.192 | 2.43× | ok |
| Adobe-C++/loop_unroll | 0.048 | 0.127 | 2.65× | 0.131 | 2.73× | ok |
| Adobe-C++/simple_types_constant_folding | 0.046 | 0.120 | 2.61× | 0.146 | 3.17× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.044 | 0.109 | 2.48× | 0.136 | 3.09× | ok |
| Adobe-C++/stepanov_abstraction | 0.038 | 0.082 | 2.16× | 0.111 | 2.92× | ok |
| Adobe-C++/stepanov_vector | 0.080 | 0.160 | 2.00× | 0.248 | 3.10× | ok |
| Bullet | 5.251 | 12.811 | 2.44× | 17.208 | 3.28× | ok |
| CLAMR | 2.518 | 5.668 | 2.25× | 9.182 | 3.65× | ok |
| CoyoteBench/almabench | 0.040 | 0.080 | 2.00× | 0.107 | 2.67× | ok |
| CoyoteBench/fftbench | 0.125 | 0.261 | 2.09× | 0.342 | 2.74× | ok |
| CoyoteBench/huffbench | 0.034 | 0.075 | 2.21× | 0.117 | 3.44× | ok |
| CoyoteBench/lpbench | 0.041 | 0.082 | 2.00× | 0.089 | 2.17× | ok |
| DOE/HACCKernels | 0.130 | 0.279 | 2.15× | 0.374 | 2.88× | ok |
| DOE/HPCCG | 0.759 | 1.659 | 2.19× | 2.265 | 2.98× | ok |
| DOE/PENNANT | 1.775 | 3.343 | 1.88× | 5.038 | 2.84× | ok |
| DOE/miniFE | 0.730 | 1.490 | 2.04× | 2.032 | 2.78× | ok |
| Misc-C++-EH/spirit | 0.371 | 1.208 | 3.26× | 1.417 | 3.82× | ok |
| Misc-C++-Large/ray | 0.132 | 0.271 | 2.05× | 0.380 | 2.88× | ok |
| Misc-C++-Large/sphereflake | 0.118 | 0.239 | 2.03× | 0.417 | 3.53× | ok |
| Misc-C++/bigfib | 0.134 | 0.356 | 2.66× | 0.370 | 2.76× | ok |
| Misc-C++/oopack_v1p8 | 0.037 | 0.080 | 2.16× | 0.105 | 2.84× | ok |
| Misc-C++/stepanov_container | 0.210 | 0.394 | 1.88× | 0.619 | 2.95× | ok |
| Misc-C++/stepanov_v1p2 | 0.042 | 0.076 | 1.81× | 0.097 | 2.31× | ok |
| PAQ8p | 0.058 | 0.156 | 2.69× | 0.155 | 2.67× | ok |
| Prolangs-C++/life | 0.003 | 0.012 | — | 0.024 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.028 | 2.55× | 0.038 | 3.45× | ok |
| Prolangs-C++/primes | 0.007 | 0.021 | — | 0.030 | — | ok |
| Shootout-C++-EH/except | 0.088 | 0.222 | 2.52× | 0.252 | 2.86× | ok |
| Shootout-C++/ackermann | 0.098 | 0.204 | 2.08× | 0.256 | 2.61× | ok |
| Shootout-C++/ary3 | 0.097 | 0.214 | 2.21× | 0.273 | 2.81× | ok |
| Shootout-C++/fibo | 0.088 | 0.233 | 2.65× | 0.241 | 2.74× | ok |
| Shootout-C++/hash | 0.121 | 0.257 | 2.12× | 0.345 | 2.85× | ok |
| Shootout-C++/hash2 | 0.114 | 0.267 | 2.34× | 0.320 | 2.81× | ok |
| Shootout-C++/heapsort | 0.110 | 0.233 | 2.12× | 0.281 | 2.55× | ok |
| Shootout-C++/lists | 0.089 | 0.197 | 2.21× | 0.256 | 2.88× | ok |
| Shootout-C++/lists1 | 0.105 | 0.208 | 1.98× | 0.284 | 2.70× | ok |
| Shootout-C++/matrix | 0.080 | 0.175 | 2.19× | 0.232 | 2.90× | ok |
| Shootout-C++/methcall | 0.084 | 0.186 | 2.21× | 0.232 | 2.76× | ok |
| Shootout-C++/moments | 0.118 | 0.229 | 1.94× | 0.297 | 2.52× | ok |
| Shootout-C++/random | 0.106 | 0.216 | 2.04× | 0.285 | 2.69× | ok |
| Shootout-C++/sieve | 0.101 | 0.220 | 2.18× | 0.293 | 2.90× | ok |
| SmallPT | 0.031 | 0.072 | 2.32× | 0.089 | 2.87× | ok |
| Stanford/Bubblesort | 0.011 | 0.029 | 2.64× | 0.038 | 3.45× | ok |
| Stanford/FloatMM | 0.011 | 0.030 | 2.73× | 0.037 | 3.36× | ok |
| Stanford/Puzzle | 0.012 | 0.030 | 2.50× | 0.035 | 2.92× | ok |
| Stanford/Treesort | 0.010 | 0.035 | 3.50× | 0.039 | 3.90× | ok |
| bg/binarytrees/2 | 0.088 | 0.189 | 2.15× | 0.242 | 2.75× | ok |
| bg/fannkuchredux/3 | 0.046 | 0.074 | 1.61× | 0.107 | 2.33× | ok |
| bg/fasta/1 | 0.060 | 0.125 | 2.08× | 0.151 | 2.52× | ok |
| bg/fasta/2 | 0.062 | 0.116 | 1.87× | 0.150 | 2.42× | ok |
| bg/fasta/3 | 0.096 | 0.195 | 2.03× | 0.267 | 2.78× | ok |
| bg/fasta/4 | 0.093 | 0.169 | 1.82× | 0.225 | 2.42× | ok |
| bg/fasta/6 | 0.160 | 0.334 | 2.09× | 0.446 | 2.79× | ok |
| bg/mandelbrot/0 | 0.165 | 0.353 | 2.14× | 0.511 | 3.10× | ok |
| bg/mandelbrot/2 | 0.107 | 0.224 | 2.09× | 0.298 | 2.79× | ok |
| bg/mandelbrot/3 | 0.126 | 0.250 | 1.98× | 0.299 | 2.37× | ok |
| bg/mandelbrot/5 | 0.048 | 0.105 | 2.19× | 0.135 | 2.81× | ok |
| bg/mandelbrot/7 | 0.054 | 0.106 | 1.96× | 0.138 | 2.56× | ok |
| bg/mandelbrot/9 | 0.053 | 0.100 | 1.89× | 0.137 | 2.58× | ok |
| bg/nbody/1 | 0.033 | 0.073 | 2.21× | 0.089 | 2.70× | ok |
| bg/nbody/2 | 0.032 | 0.065 | 2.03× | 0.088 | 2.75× | ok |
| bg/nbody/3 | 0.034 | 0.064 | 1.88× | 0.090 | 2.65× | ok |
| bg/nbody/6 | 0.033 | 0.075 | 2.27× | 0.095 | 2.88× | ok |
| bg/pidigits/4 | 0.150 | 0.305 | 2.03× | 0.445 | 2.97× | ok |
| bg/pidigits/5 | 0.096 | 0.221 | 2.30× | 0.255 | 2.66× | ok |
| bg/revcomp/1 | 0.097 | 0.220 | 2.27× | 0.329 | 3.39× | ok |
| bg/revcomp/5 | 0.102 | 0.224 | 2.20× | 0.341 | 3.34× | ok |
| bg/spectralnorm/1 | 0.147 | 0.266 | 1.81× | 0.392 | 2.67× | ok |
| box2d | 1.774 | 3.514 | 1.98× | 6.084 | 3.43× | ok |
| fmt | 0.532 | 1.321 | 2.48× | 1.613 | 3.03× | ok |
| hexxagon | 0.335 | 0.672 | 2.01× | 0.952 | 2.84× | ok |
| lambda | 0.061 | 0.170 | 2.79× | 0.195 | 3.20× | ok |
| minisat | 0.067 | 0.176 | 2.63× | 0.219 | 3.27× | ok |
| nlohmann-json | 0.362 | 1.049 | 2.90× | 1.657 | 4.58× | ok |
| pugixml | 0.271 | 0.616 | 2.27× | 0.944 | 3.48× | ok |
| pugixml-tests | 3.860 | 8.590 | 2.23× | 12.920 | 3.35× | ok |
| rapidjson | 0.116 | 0.277 | 2.39× | 0.359 | 3.09× | ok |
| re2 | 3.731 | 7.728 | 2.07× | 7.301 | 1.96× | ok |
| re2-test-re2 | 5.394 | 11.511 | 2.13× | 17.518 | 3.25× | ok |
| re2-test-search | 5.297 | 11.182 | 2.11× | 17.266 | 3.26× | ok |
| tramp3d-v4 | 0.521 | 2.551 | 4.90× | 1.888 | 3.62× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
