# Public benchmarks: AMD EPYC

Measured compiler: [`866b2b749`](https://github.com/urustc/urustc/commit/866b2b7490585209e7a90994c5bd490d932d2e72) · [CI run](https://github.com/urustc/urustc/actions/runs/51164782021) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 7763 64-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.24× | 79 | 3.28× | 79 |
| Compile CPU, `-O0` | 2.99× | 79 | 3.52× | 79 |
| Compile CPU, `-O3` | 4.14× | 81 | 4.16× | 81 |
| Compile peak RSS, `-O0` | 1.44× | 81 | 2.31× | 81 |
| Compile peak RSS, `-O3` | 1.73× | 81 | 2.44× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.20× | 81 | 1.22× | 81 |
| Run CPU, `-O3` | 1.04× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.962 to 1.057; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.109 | 0.410 | 3.76× | 0.375 | 3.44× | ok |
| Adobe-C++/loop_unroll | 0.101 | 0.814 | 8.06× | 0.360 | 3.56× | ok |
| Adobe-C++/simple_types_constant_folding | 0.100 | 0.934 | 9.34× | 0.455 | 4.55× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.086 | 0.702 | 8.16× | 0.377 | 4.38× | ok |
| Adobe-C++/stepanov_abstraction | 0.073 | 0.257 | 3.52× | 0.219 | 3.00× | ok |
| Adobe-C++/stepanov_vector | 0.110 | 0.408 | 3.71× | 0.488 | 4.44× | ok |
| Bullet | 7.871 | 28.228 | 3.59× | 30.202 | 3.84× | ok |
| CLAMR | 4.267 | 14.589 | 3.42× | 13.557 | 3.18× | ok |
| CoyoteBench/almabench | 0.057 | 0.148 | 2.60× | 0.140 | 2.46× | ok |
| CoyoteBench/fftbench | 0.190 | 0.479 | 2.52× | 0.762 | 4.01× | ok |
| CoyoteBench/huffbench | 0.044 | 0.107 | 2.43× | 0.186 | 4.23× | ok |
| CoyoteBench/lpbench | 0.049 | 0.101 | 2.06× | 0.190 | 3.88× | ok |
| DOE/HACCKernels | 0.182 | 0.511 | 2.81× | 0.595 | 3.27× | ok |
| DOE/HPCCG | 1.102 | 2.528 | 2.29× | 3.465 | 3.14× | ok |
| DOE/PENNANT | 2.219 | 6.436 | 2.90× | 8.073 | 3.64× | ok |
| DOE/miniFE | 0.909 | 3.372 | 3.71× | 3.531 | 3.88× | ok |
| Misc-C++-EH/spirit | 0.716 | 3.609 | 5.04× | 3.051 | 4.26× | ok |
| Misc-C++-Large/ray | 0.226 | 0.403 | 1.78× | 0.522 | 2.31× | ok |
| Misc-C++-Large/sphereflake | 0.156 | 0.364 | 2.33× | 0.536 | 3.44× | ok |
| Misc-C++/bigfib | 0.211 | 0.679 | 3.22× | 0.773 | 3.66× | ok |
| Misc-C++/oopack_v1p8 | 0.050 | 0.130 | 2.60× | 0.192 | 3.84× | ok |
| Misc-C++/stepanov_container | 0.269 | 0.853 | 3.17× | 0.989 | 3.68× | ok |
| Misc-C++/stepanov_v1p2 | 0.047 | 0.178 | 3.79× | 0.169 | 3.60× | ok |
| PAQ8p | 0.119 | 0.684 | 5.75× | 0.472 | 3.97× | ok |
| Prolangs-C++/life | 0.006 | 0.047 | — | 0.040 | — | ok |
| Prolangs-C++/ocean | 0.018 | 0.094 | 5.22× | 0.075 | 4.17× | ok |
| Prolangs-C++/primes | 0.009 | 0.035 | — | 0.041 | — | ok |
| Shootout-C++-EH/except | 0.126 | 0.273 | 2.17× | 0.445 | 3.53× | ok |
| Shootout-C++/ackermann | 0.114 | 0.262 | 2.30× | 0.515 | 4.52× | ok |
| Shootout-C++/ary3 | 0.129 | 0.301 | 2.33× | 0.518 | 4.02× | ok |
| Shootout-C++/fibo | 0.110 | 0.276 | 2.51× | 0.350 | 3.18× | ok |
| Shootout-C++/hash | 0.160 | 0.436 | 2.72× | 0.534 | 3.34× | ok |
| Shootout-C++/hash2 | 0.208 | 0.561 | 2.70× | 0.662 | 3.18× | ok |
| Shootout-C++/heapsort | 0.134 | 0.278 | 2.07× | 0.427 | 3.19× | ok |
| Shootout-C++/lists | 0.124 | 0.322 | 2.60× | 0.421 | 3.40× | ok |
| Shootout-C++/lists1 | 0.144 | 0.368 | 2.56× | 0.469 | 3.26× | ok |
| Shootout-C++/matrix | 0.110 | 0.245 | 2.23× | 0.385 | 3.50× | ok |
| Shootout-C++/methcall | 0.109 | 0.240 | 2.20× | 0.436 | 4.00× | ok |
| Shootout-C++/moments | 0.161 | 0.381 | 2.37× | 0.560 | 3.48× | ok |
| Shootout-C++/random | 0.133 | 0.300 | 2.26× | 0.454 | 3.41× | ok |
| Shootout-C++/sieve | 0.158 | 0.361 | 2.28× | 0.494 | 3.13× | ok |
| SmallPT | 0.046 | 0.131 | 2.85× | 0.160 | 3.48× | ok |
| Stanford/Bubblesort | 0.014 | 0.044 | 3.14× | 0.051 | 3.64× | ok |
| Stanford/FloatMM | 0.015 | 0.044 | 2.93× | 0.049 | 3.27× | ok |
| Stanford/Puzzle | 0.015 | 0.053 | 3.53× | 0.055 | 3.67× | ok |
| Stanford/Treesort | 0.016 | 0.046 | 2.88× | 0.051 | 3.19× | ok |
| bg/binarytrees/2 | 0.110 | 0.255 | 2.32× | 0.390 | 3.55× | ok |
| bg/fannkuchredux/3 | 0.053 | 0.118 | 2.23× | 0.146 | 2.75× | ok |
| bg/fasta/1 | 0.082 | 0.189 | 2.30× | 0.241 | 2.94× | ok |
| bg/fasta/2 | 0.083 | 0.192 | 2.31× | 0.252 | 3.04× | ok |
| bg/fasta/3 | 0.127 | 0.284 | 2.24× | 0.413 | 3.25× | ok |
| bg/fasta/4 | 0.119 | 0.237 | 1.99× | 0.427 | 3.59× | ok |
| bg/fasta/6 | 0.221 | 0.590 | 2.67× | 0.990 | 4.48× | ok |
| bg/mandelbrot/0 | 0.237 | 0.731 | 3.08× | 0.796 | 3.36× | ok |
| bg/mandelbrot/2 | 0.140 | 0.334 | 2.39× | 0.595 | 4.25× | ok |
| bg/mandelbrot/3 | 0.148 | 0.370 | 2.50× | 0.470 | 3.18× | ok |
| bg/mandelbrot/5 | 0.073 | 0.222 | 3.04× | 0.219 | 3.00× | ok |
| bg/mandelbrot/7 | 0.073 | 0.193 | 2.64× | 0.232 | 3.18× | ok |
| bg/mandelbrot/9 | 0.076 | 0.171 | 2.25× | 0.232 | 3.05× | ok |
| bg/nbody/1 | 0.048 | 0.166 | 3.46× | 0.162 | 3.38× | ok |
| bg/nbody/2 | 0.043 | 0.112 | 2.60× | 0.131 | 3.05× | ok |
| bg/nbody/3 | 0.048 | 0.099 | 2.06× | 0.140 | 2.92× | ok |
| bg/nbody/6 | 0.046 | 0.159 | 3.46× | 0.238 | 5.17× | ok |
| bg/pidigits/4 | 0.190 | 0.475 | 2.50× | 0.720 | 3.79× | ok |
| bg/pidigits/5 | 0.130 | 0.285 | 2.19× | 0.397 | 3.05× | ok |
| bg/revcomp/1 | 0.188 | 0.327 | 1.74× | 0.505 | 2.69× | ok |
| bg/revcomp/5 | 0.138 | 0.346 | 2.51× | 0.505 | 3.66× | ok |
| bg/spectralnorm/1 | 0.211 | 0.432 | 2.05× | 0.571 | 2.71× | ok |
| box2d | 2.404 | 7.503 | 3.12× | 10.100 | 4.20× | ok |
| fmt | 0.900 | 3.409 | 3.79× | 3.054 | 3.39× | ok |
| hexxagon | 0.401 | 1.050 | 2.62× | 1.323 | 3.30× | ok |
| lambda | 0.079 | 0.431 | 5.46× | 0.328 | 4.15× | ok |
| minisat | 0.113 | 0.465 | 4.12× | 0.366 | 3.24× | ok |
| nlohmann-json | 0.779 | 2.716 | 3.49× | 3.374 | 4.33× | ok |
| pugixml | 0.411 | 1.774 | 4.32× | 1.998 | 4.86× | ok |
| pugixml-tests | 6.013 | 21.894 | 3.64× | 23.840 | 3.96× | ok |
| rapidjson | 0.198 | 0.724 | 3.66× | 0.793 | 4.01× | ok |
| re2 | 5.722 | 15.822 | 2.77× | 12.614 | 2.20× | ok |
| re2-test-re2 | 8.507 | 26.292 | 3.09× | 29.311 | 3.45× | ok |
| re2-test-search | 8.085 | 21.867 | 2.70× | 29.205 | 3.61× | ok |
| tramp3d-v4 | 1.076 | 13.018 | 12.10× | 4.898 | 4.55× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.175 | 1.292 | 7.38× | 1.054 | 6.02× | ok |
| Adobe-C++/loop_unroll | 0.656 | 8.119 | 12.38× | 6.248 | 9.52× | ok |
| Adobe-C++/simple_types_constant_folding | 0.382 | 4.129 | 10.81× | 3.344 | 8.75× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.327 | 3.179 | 9.72× | 2.933 | 8.97× | ok |
| Adobe-C++/stepanov_abstraction | 0.165 | 1.746 | 10.58× | 0.840 | 5.09× | ok |
| Adobe-C++/stepanov_vector | 0.202 | 1.853 | 9.17× | 1.182 | 5.85× | ok |
| Bullet | 10.707 | 54.300 | 5.07× | 42.781 | 4.00× | ok |
| CLAMR | 6.262 | 33.919 | 5.42× | 30.617 | 4.89× | ok |
| CoyoteBench/almabench | 0.054 | 0.281 | 5.20× | 0.195 | 3.61× | ok |
| CoyoteBench/fftbench | 0.272 | 0.752 | 2.76× | 0.697 | 2.56× | ok |
| CoyoteBench/huffbench | 0.057 | 0.291 | 5.11× | 0.210 | 3.68× | ok |
| CoyoteBench/lpbench | 0.065 | 0.313 | 4.82× | 0.282 | 4.34× | ok |
| DOE/HACCKernels | 0.193 | 0.700 | 3.63× | 0.690 | 3.58× | ok |
| DOE/HPCCG | 1.081 | 3.680 | 3.40× | 3.897 | 3.60× | ok |
| DOE/PENNANT | 2.686 | 8.921 | 3.32× | 10.232 | 3.81× | ok |
| DOE/miniFE | 1.318 | 5.891 | 4.47× | 5.538 | 4.20× | ok |
| Misc-C++-EH/spirit | 0.971 | 5.020 | 5.17× | 5.280 | 5.44× | ok |
| Misc-C++-Large/ray | 0.169 | 0.853 | 5.05× | 0.727 | 4.30× | ok |
| Misc-C++-Large/sphereflake | 0.187 | 1.280 | 6.84× | 0.679 | 3.63× | ok |
| Misc-C++/bigfib | 0.266 | 0.925 | 3.48× | 1.033 | 3.88× | ok |
| Misc-C++/oopack_v1p8 | 0.060 | 0.245 | 4.08× | 0.298 | 4.97× | ok |
| Misc-C++/stepanov_container | 0.348 | 1.414 | 4.06× | 1.668 | 4.79× | ok |
| Misc-C++/stepanov_v1p2 | 0.062 | 0.289 | 4.66× | 0.286 | 4.61× | ok |
| PAQ8p | 0.464 | 6.219 | 13.40× | 2.792 | 6.02× | ok |
| Prolangs-C++/life | 0.014 | 0.150 | 10.71× | 0.094 | 6.71× | ok |
| Prolangs-C++/ocean | 0.034 | 0.283 | 8.32× | 0.172 | 5.06× | ok |
| Prolangs-C++/primes | 0.011 | 0.052 | 4.73× | 0.050 | 4.55× | ok |
| Shootout-C++-EH/except | 0.128 | 0.307 | 2.40× | 0.453 | 3.54× | ok |
| Shootout-C++/ackermann | 0.119 | 0.392 | 3.29× | 0.507 | 4.26× | ok |
| Shootout-C++/ary3 | 0.159 | 0.367 | 2.31× | 0.631 | 3.97× | ok |
| Shootout-C++/fibo | 0.109 | 0.351 | 3.22× | 0.383 | 3.51× | ok |
| Shootout-C++/hash | 0.181 | 0.567 | 3.13× | 0.667 | 3.69× | ok |
| Shootout-C++/hash2 | 0.262 | 0.650 | 2.48× | 0.772 | 2.95× | ok |
| Shootout-C++/heapsort | 0.145 | 0.330 | 2.28× | 0.452 | 3.12× | ok |
| Shootout-C++/lists | 0.138 | 0.367 | 2.66× | 0.478 | 3.46× | ok |
| Shootout-C++/lists1 | 0.154 | 0.430 | 2.79× | 0.534 | 3.47× | ok |
| Shootout-C++/matrix | 0.119 | 0.304 | 2.55× | 0.526 | 4.42× | ok |
| Shootout-C++/methcall | 0.151 | 0.294 | 1.95× | 0.397 | 2.63× | ok |
| Shootout-C++/moments | 0.174 | 0.518 | 2.98× | 0.656 | 3.77× | ok |
| Shootout-C++/random | 0.142 | 0.313 | 2.20× | 0.510 | 3.59× | ok |
| Shootout-C++/sieve | 0.149 | 0.443 | 2.97× | 0.550 | 3.69× | ok |
| SmallPT | 0.063 | 0.438 | 6.95× | 0.257 | 4.08× | ok |
| Stanford/Bubblesort | 0.018 | 0.081 | 4.50× | 0.075 | 4.17× | ok |
| Stanford/FloatMM | 0.019 | 0.091 | 4.79× | 0.099 | 5.21× | ok |
| Stanford/Puzzle | 0.029 | 0.177 | 6.10× | 0.180 | 6.21× | ok |
| Stanford/Treesort | 0.021 | 0.125 | 5.95× | 0.079 | 3.76× | ok |
| bg/binarytrees/2 | 0.122 | 0.609 | 4.99× | 0.406 | 3.33× | ok |
| bg/fannkuchredux/3 | 0.058 | 0.179 | 3.09× | 0.185 | 3.19× | ok |
| bg/fasta/1 | 0.089 | 0.235 | 2.64× | 0.289 | 3.25× | ok |
| bg/fasta/2 | 0.091 | 0.240 | 2.64× | 0.301 | 3.31× | ok |
| bg/fasta/3 | 0.134 | 0.345 | 2.57× | 0.467 | 3.49× | ok |
| bg/fasta/4 | 0.157 | 0.283 | 1.80× | 0.395 | 2.52× | ok |
| bg/fasta/6 | 0.237 | 0.669 | 2.82× | 1.087 | 4.59× | ok |
| bg/mandelbrot/0 | 0.269 | 1.182 | 4.39× | 1.196 | 4.45× | ok |
| bg/mandelbrot/2 | 0.146 | 0.415 | 2.84× | 0.583 | 3.99× | ok |
| bg/mandelbrot/3 | 0.156 | 0.369 | 2.37× | 0.533 | 3.42× | ok |
| bg/mandelbrot/5 | 0.076 | 0.223 | 2.93× | 0.253 | 3.33× | ok |
| bg/mandelbrot/7 | 0.085 | 0.293 | 3.45× | 0.291 | 3.42× | ok |
| bg/mandelbrot/9 | 0.075 | 0.263 | 3.51× | 0.298 | 3.97× | ok |
| bg/nbody/1 | 0.060 | 0.247 | 4.12× | 0.278 | 4.63× | ok |
| bg/nbody/2 | 0.048 | 0.184 | 3.83× | 0.221 | 4.60× | ok |
| bg/nbody/3 | 0.052 | 0.169 | 3.25× | 0.185 | 3.56× | ok |
| bg/nbody/6 | 0.057 | 0.247 | 4.33× | 0.369 | 6.47× | ok |
| bg/pidigits/4 | 0.194 | 0.533 | 2.75× | 0.887 | 4.57× | ok |
| bg/pidigits/5 | 0.132 | 0.332 | 2.52× | 0.513 | 3.89× | ok |
| bg/revcomp/1 | 0.168 | 0.376 | 2.24× | 0.513 | 3.05× | ok |
| bg/revcomp/5 | 0.147 | 0.353 | 2.40× | 0.569 | 3.87× | ok |
| bg/spectralnorm/1 | 0.184 | 0.523 | 2.84× | 0.641 | 3.48× | ok |
| box2d | 3.242 | 11.678 | 3.60× | 11.378 | 3.51× | ok |
| fmt | 1.567 | 7.940 | 5.07× | 5.709 | 3.64× | ok |
| hexxagon | 0.551 | 1.534 | 2.78× | 1.682 | 3.05× | ok |
| lambda | 0.162 | 1.518 | 9.37× | 0.786 | 4.85× | ok |
| minisat | 0.220 | 1.359 | 6.18× | 1.040 | 4.73× | ok |
| nlohmann-json | 1.279 | 5.291 | 4.14× | 5.256 | 4.11× | ok |
| pugixml | 1.002 | 7.021 | 7.01× | 6.274 | 6.26× | ok |
| pugixml-tests | 8.973 | 53.693 | 5.98× | 43.244 | 4.82× | ok |
| rapidjson | 0.374 | 1.829 | 4.89× | 1.182 | 3.16× | ok |
| re2 | 5.236 | 27.470 | 5.25× | 17.206 | 3.29× | ok |
| re2-test-re2 | 10.397 | 42.206 | 4.06× | 40.580 | 3.90× | ok |
| re2-test-search | 9.932 | 37.766 | 3.80× | 34.914 | 3.52× | ok |
| tramp3d-v4 | 3.156 | 24.116 | 7.64× | 20.588 | 6.52× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.103 | 0.236 | 2.29× | 0.313 | 3.04× | ok |
| Adobe-C++/loop_unroll | 0.064 | 0.174 | 2.72× | 0.217 | 3.39× | ok |
| Adobe-C++/simple_types_constant_folding | 0.065 | 0.192 | 2.95× | 0.231 | 3.55× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.061 | 0.162 | 2.66× | 0.209 | 3.43× | ok |
| Adobe-C++/stepanov_abstraction | 0.065 | 0.110 | 1.69× | 0.169 | 2.60× | ok |
| Adobe-C++/stepanov_vector | 0.113 | 0.193 | 1.71× | 0.391 | 3.46× | ok |
| Bullet | 7.238 | 16.597 | 2.29× | 25.249 | 3.49× | ok |
| CLAMR | 3.854 | 7.575 | 1.97× | 11.056 | 2.87× | ok |
| CoyoteBench/almabench | 0.056 | 0.124 | 2.21× | 0.132 | 2.36× | ok |
| CoyoteBench/fftbench | 0.184 | 0.447 | 2.43× | 0.728 | 3.96× | ok |
| CoyoteBench/huffbench | 0.044 | 0.094 | 2.14× | 0.180 | 4.09× | ok |
| CoyoteBench/lpbench | 0.050 | 0.084 | 1.68× | 0.186 | 3.72× | ok |
| DOE/HACCKernels | 0.177 | 0.450 | 2.54× | 0.556 | 3.14× | ok |
| DOE/HPCCG | 0.967 | 2.301 | 2.38× | 3.233 | 3.34× | ok |
| DOE/PENNANT | 2.406 | 4.719 | 1.96× | 6.861 | 2.85× | ok |
| DOE/miniFE | 1.017 | 2.321 | 2.28× | 3.162 | 3.11× | ok |
| Misc-C++-EH/spirit | 0.613 | 1.308 | 2.13× | 1.971 | 3.22× | ok |
| Misc-C++-Large/ray | 0.226 | 0.341 | 1.51× | 0.488 | 2.16× | ok |
| Misc-C++-Large/sphereflake | 0.138 | 0.334 | 2.42× | 0.506 | 3.67× | ok |
| Misc-C++/bigfib | 0.195 | 0.484 | 2.48× | 0.623 | 3.19× | ok |
| Misc-C++/oopack_v1p8 | 0.059 | 0.098 | 1.66× | 0.182 | 3.08× | ok |
| Misc-C++/stepanov_container | 0.247 | 0.569 | 2.30× | 0.858 | 3.47× | ok |
| Misc-C++/stepanov_v1p2 | 0.044 | 0.117 | 2.66× | 0.140 | 3.18× | ok |
| PAQ8p | 0.089 | 0.229 | 2.57× | 0.291 | 3.27× | ok |
| Prolangs-C++/life | 0.004 | 0.015 | — | 0.027 | — | ok |
| Prolangs-C++/ocean | 0.014 | 0.036 | 2.57× | 0.049 | 3.50× | ok |
| Prolangs-C++/primes | 0.009 | 0.025 | — | 0.037 | — | ok |
| Shootout-C++-EH/except | 0.125 | 0.265 | 2.12× | 0.422 | 3.38× | ok |
| Shootout-C++/ackermann | 0.112 | 0.269 | 2.40× | 0.487 | 4.35× | ok |
| Shootout-C++/ary3 | 0.126 | 0.278 | 2.21× | 0.525 | 4.17× | ok |
| Shootout-C++/fibo | 0.108 | 0.281 | 2.60× | 0.340 | 3.15× | ok |
| Shootout-C++/hash | 0.151 | 0.322 | 2.13× | 0.479 | 3.17× | ok |
| Shootout-C++/hash2 | 0.204 | 0.442 | 2.17× | 0.699 | 3.43× | ok |
| Shootout-C++/heapsort | 0.138 | 0.278 | 2.01× | 0.415 | 3.01× | ok |
| Shootout-C++/lists | 0.119 | 0.269 | 2.26× | 0.371 | 3.12× | ok |
| Shootout-C++/lists1 | 0.138 | 0.303 | 2.20× | 0.424 | 3.07× | ok |
| Shootout-C++/matrix | 0.110 | 0.246 | 2.24× | 0.371 | 3.37× | ok |
| Shootout-C++/methcall | 0.106 | 0.244 | 2.30× | 0.437 | 4.12× | ok |
| Shootout-C++/moments | 0.154 | 0.308 | 2.00× | 0.442 | 2.87× | ok |
| Shootout-C++/random | 0.135 | 0.303 | 2.24× | 0.444 | 3.29× | ok |
| Shootout-C++/sieve | 0.146 | 0.320 | 2.19× | 0.470 | 3.22× | ok |
| SmallPT | 0.043 | 0.089 | 2.07× | 0.147 | 3.42× | ok |
| Stanford/Bubblesort | 0.014 | 0.039 | 2.79× | 0.049 | 3.50× | ok |
| Stanford/FloatMM | 0.014 | 0.039 | 2.79× | 0.046 | 3.29× | ok |
| Stanford/Puzzle | 0.014 | 0.039 | 2.79× | 0.051 | 3.64× | ok |
| Stanford/Treesort | 0.015 | 0.039 | 2.60× | 0.049 | 3.27× | ok |
| bg/binarytrees/2 | 0.109 | 0.262 | 2.40× | 0.376 | 3.45× | ok |
| bg/fannkuchredux/3 | 0.052 | 0.102 | 1.96× | 0.140 | 2.69× | ok |
| bg/fasta/1 | 0.078 | 0.153 | 1.96× | 0.218 | 2.79× | ok |
| bg/fasta/2 | 0.080 | 0.160 | 2.00× | 0.230 | 2.88× | ok |
| bg/fasta/3 | 0.126 | 0.269 | 2.13× | 0.396 | 3.14× | ok |
| bg/fasta/4 | 0.117 | 0.231 | 1.97× | 0.331 | 2.83× | ok |
| bg/fasta/6 | 0.203 | 0.431 | 2.12× | 0.769 | 3.79× | ok |
| bg/mandelbrot/0 | 0.219 | 0.527 | 2.41× | 0.712 | 3.25× | ok |
| bg/mandelbrot/2 | 0.137 | 0.301 | 2.20× | 0.540 | 3.94× | ok |
| bg/mandelbrot/3 | 0.146 | 0.365 | 2.50× | 0.453 | 3.10× | ok |
| bg/mandelbrot/5 | 0.070 | 0.178 | 2.54× | 0.202 | 2.89× | ok |
| bg/mandelbrot/7 | 0.069 | 0.143 | 2.07× | 0.203 | 2.94× | ok |
| bg/mandelbrot/9 | 0.071 | 0.127 | 1.79× | 0.206 | 2.90× | ok |
| bg/nbody/1 | 0.045 | 0.090 | 2.00× | 0.136 | 3.02× | ok |
| bg/nbody/2 | 0.042 | 0.086 | 2.05× | 0.124 | 2.95× | ok |
| bg/nbody/3 | 0.047 | 0.082 | 1.74× | 0.148 | 3.15× | ok |
| bg/nbody/6 | 0.044 | 0.099 | 2.25× | 0.147 | 3.34× | ok |
| bg/pidigits/4 | 0.182 | 0.428 | 2.35× | 0.700 | 3.85× | ok |
| bg/pidigits/5 | 0.128 | 0.269 | 2.10× | 0.454 | 3.55× | ok |
| bg/revcomp/1 | 0.181 | 0.278 | 1.54× | 0.507 | 2.80× | ok |
| bg/revcomp/5 | 0.125 | 0.280 | 2.24× | 0.459 | 3.67× | ok |
| bg/spectralnorm/1 | 0.208 | 0.421 | 2.02× | 0.545 | 2.62× | ok |
| box2d | 2.570 | 5.027 | 1.96× | 8.293 | 3.23× | ok |
| fmt | 0.786 | 1.607 | 2.04× | 2.440 | 3.10× | ok |
| hexxagon | 0.399 | 0.986 | 2.47× | 1.259 | 3.16× | ok |
| lambda | 0.064 | 0.196 | 3.06× | 0.247 | 3.86× | ok |
| minisat | 0.095 | 0.244 | 2.57× | 0.302 | 3.18× | ok |
| nlohmann-json | 0.626 | 1.303 | 2.08× | 2.680 | 4.28× | ok |
| pugixml | 0.322 | 0.726 | 2.25× | 1.431 | 4.44× | ok |
| pugixml-tests | 5.010 | 12.824 | 2.56× | 20.419 | 4.08× | ok |
| rapidjson | 0.178 | 0.412 | 2.31× | 0.587 | 3.30× | ok |
| re2 | 5.152 | 11.099 | 2.15× | 10.990 | 2.13× | ok |
| re2-test-re2 | 8.006 | 17.742 | 2.22× | 26.334 | 3.29× | ok |
| re2-test-search | 7.462 | 16.634 | 2.23× | 25.387 | 3.40× | ok |
| tramp3d-v4 | 0.645 | 3.888 | 6.03× | 2.863 | 4.44× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
