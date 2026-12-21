# Public benchmarks: AMD EPYC

Measured compiler: [`26ca4594d`](https://github.com/urustc/urustc/commit/26ca4594d6efae92be6e21481565455eae8d265a) · [CI run](https://github.com/urustc/urustc/actions/runs/50725813871) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 7763 64-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.24× | 79 | 3.31× | 79 |
| Compile CPU, `-O0` | 2.96× | 79 | 3.56× | 79 |
| Compile CPU, `-O3` | 4.15× | 81 | 4.15× | 81 |
| Compile peak RSS, `-O0` | 1.41× | 81 | 2.14× | 81 |
| Compile peak RSS, `-O3` | 1.68× | 81 | 2.26× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.20× | 81 | 1.23× | 81 |
| Run CPU, `-O3` | 1.04× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.943 to 1.027; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.113 | 0.410 | 3.63× | 0.366 | 3.24× | ok |
| Adobe-C++/loop_unroll | 0.090 | 0.823 | 9.14× | 0.358 | 3.98× | ok |
| Adobe-C++/simple_types_constant_folding | 0.104 | 0.951 | 9.14× | 0.455 | 4.38× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.084 | 0.684 | 8.14× | 0.363 | 4.32× | ok |
| Adobe-C++/stepanov_abstraction | 0.076 | 0.255 | 3.36× | 0.293 | 3.86× | ok |
| Adobe-C++/stepanov_vector | 0.109 | 0.440 | 4.04× | 0.493 | 4.52× | ok |
| Bullet | 9.423 | 28.244 | 3.00× | 28.821 | 3.06× | ok |
| CLAMR | 4.018 | 13.233 | 3.29× | 17.697 | 4.40× | ok |
| CoyoteBench/almabench | 0.057 | 0.110 | 1.93× | 0.180 | 3.16× | ok |
| CoyoteBench/fftbench | 0.166 | 0.381 | 2.30× | 0.769 | 4.63× | ok |
| CoyoteBench/huffbench | 0.054 | 0.125 | 2.31× | 0.192 | 3.56× | ok |
| CoyoteBench/lpbench | 0.046 | 0.115 | 2.50× | 0.136 | 2.96× | ok |
| DOE/HACCKernels | 0.229 | 0.524 | 2.29× | 0.566 | 2.47× | ok |
| DOE/HPCCG | 1.007 | 2.413 | 2.40× | 3.516 | 3.49× | ok |
| DOE/PENNANT | 2.232 | 5.779 | 2.59× | 7.221 | 3.24× | ok |
| DOE/miniFE | 1.197 | 2.905 | 2.43× | 4.424 | 3.70× | ok |
| Misc-C++-EH/spirit | 0.761 | 3.650 | 4.80× | 3.824 | 5.02× | ok |
| Misc-C++-Large/ray | 0.187 | 0.440 | 2.35× | 0.763 | 4.08× | ok |
| Misc-C++-Large/sphereflake | 0.185 | 0.395 | 2.14× | 0.548 | 2.96× | ok |
| Misc-C++/bigfib | 0.240 | 0.671 | 2.80× | 0.836 | 3.48× | ok |
| Misc-C++/oopack_v1p8 | 0.050 | 0.166 | 3.32× | 0.219 | 4.38× | ok |
| Misc-C++/stepanov_container | 0.277 | 0.907 | 3.27× | 1.080 | 3.90× | ok |
| Misc-C++/stepanov_v1p2 | 0.056 | 0.184 | 3.29× | 0.168 | 3.00× | ok |
| PAQ8p | 0.104 | 0.713 | 6.86× | 0.438 | 4.21× | ok |
| Prolangs-C++/life | 0.006 | 0.045 | — | 0.043 | — | ok |
| Prolangs-C++/ocean | 0.017 | 0.097 | 5.71× | 0.078 | 4.59× | ok |
| Prolangs-C++/primes | 0.008 | 0.036 | — | 0.042 | — | ok |
| Shootout-C++-EH/except | 0.114 | 0.246 | 2.16× | 0.360 | 3.16× | ok |
| Shootout-C++/ackermann | 0.111 | 0.242 | 2.18× | 0.370 | 3.33× | ok |
| Shootout-C++/ary3 | 0.130 | 0.352 | 2.71× | 0.425 | 3.27× | ok |
| Shootout-C++/fibo | 0.111 | 0.235 | 2.12× | 0.391 | 3.52× | ok |
| Shootout-C++/hash | 0.165 | 0.436 | 2.64× | 0.528 | 3.20× | ok |
| Shootout-C++/hash2 | 0.184 | 0.487 | 2.65× | 0.747 | 4.06× | ok |
| Shootout-C++/heapsort | 0.146 | 0.278 | 1.90× | 0.445 | 3.05× | ok |
| Shootout-C++/lists | 0.126 | 0.312 | 2.48× | 0.439 | 3.48× | ok |
| Shootout-C++/lists1 | 0.137 | 0.344 | 2.51× | 0.485 | 3.54× | ok |
| Shootout-C++/matrix | 0.113 | 0.248 | 2.19× | 0.358 | 3.17× | ok |
| Shootout-C++/methcall | 0.112 | 0.244 | 2.18× | 0.373 | 3.33× | ok |
| Shootout-C++/moments | 0.152 | 0.387 | 2.55× | 0.486 | 3.20× | ok |
| Shootout-C++/random | 0.145 | 0.286 | 1.97× | 0.441 | 3.04× | ok |
| Shootout-C++/sieve | 0.147 | 0.334 | 2.27× | 0.489 | 3.33× | ok |
| SmallPT | 0.047 | 0.133 | 2.83× | 0.194 | 4.13× | ok |
| Stanford/Bubblesort | 0.013 | 0.040 | 3.08× | 0.049 | 3.77× | ok |
| Stanford/FloatMM | 0.013 | 0.042 | 3.23× | 0.051 | 3.92× | ok |
| Stanford/Puzzle | 0.016 | 0.056 | 3.50× | 0.057 | 3.56× | ok |
| Stanford/Treesort | 0.014 | 0.046 | 3.29× | 0.051 | 3.64× | ok |
| bg/binarytrees/2 | 0.133 | 0.237 | 1.78× | 0.380 | 2.86× | ok |
| bg/fannkuchredux/3 | 0.052 | 0.112 | 2.15× | 0.148 | 2.85× | ok |
| bg/fasta/1 | 0.083 | 0.188 | 2.27× | 0.238 | 2.87× | ok |
| bg/fasta/2 | 0.083 | 0.188 | 2.27× | 0.247 | 2.98× | ok |
| bg/fasta/3 | 0.131 | 0.281 | 2.15× | 0.425 | 3.24× | ok |
| bg/fasta/4 | 0.116 | 0.246 | 2.12× | 0.370 | 3.19× | ok |
| bg/fasta/6 | 0.208 | 0.586 | 2.82× | 0.913 | 4.39× | ok |
| bg/mandelbrot/0 | 0.237 | 0.697 | 2.94× | 0.794 | 3.35× | ok |
| bg/mandelbrot/2 | 0.135 | 0.326 | 2.41× | 0.478 | 3.54× | ok |
| bg/mandelbrot/3 | 0.148 | 0.307 | 2.07× | 0.475 | 3.21× | ok |
| bg/mandelbrot/5 | 0.071 | 0.155 | 2.18× | 0.212 | 2.99× | ok |
| bg/mandelbrot/7 | 0.073 | 0.195 | 2.67× | 0.257 | 3.52× | ok |
| bg/mandelbrot/9 | 0.067 | 0.177 | 2.64× | 0.205 | 3.06× | ok |
| bg/nbody/1 | 0.047 | 0.158 | 3.36× | 0.162 | 3.45× | ok |
| bg/nbody/2 | 0.043 | 0.100 | 2.33× | 0.139 | 3.23× | ok |
| bg/nbody/3 | 0.054 | 0.109 | 2.02× | 0.136 | 2.52× | ok |
| bg/nbody/6 | 0.044 | 0.187 | 4.25× | 0.158 | 3.59× | ok |
| bg/pidigits/4 | 0.183 | 0.470 | 2.57× | 0.690 | 3.77× | ok |
| bg/pidigits/5 | 0.124 | 0.283 | 2.28× | 0.511 | 4.12× | ok |
| bg/revcomp/1 | 0.138 | 0.355 | 2.57× | 0.497 | 3.60× | ok |
| bg/revcomp/5 | 0.152 | 0.332 | 2.18× | 0.513 | 3.38× | ok |
| bg/spectralnorm/1 | 0.206 | 0.517 | 2.51× | 0.756 | 3.67× | ok |
| box2d | 2.699 | 6.733 | 2.49× | 10.462 | 3.88× | ok |
| fmt | 0.956 | 3.388 | 3.54× | 3.163 | 3.31× | ok |
| hexxagon | 0.403 | 1.080 | 2.68× | 1.631 | 4.05× | ok |
| lambda | 0.078 | 0.511 | 6.55× | 0.381 | 4.88× | ok |
| minisat | 0.112 | 0.484 | 4.32× | 0.469 | 4.19× | ok |
| nlohmann-json | 0.723 | 3.047 | 4.21× | 3.196 | 4.42× | ok |
| pugixml | 0.406 | 1.979 | 4.87× | 1.854 | 4.57× | ok |
| pugixml-tests | 6.490 | 22.456 | 3.46× | 22.571 | 3.48× | ok |
| rapidjson | 0.205 | 0.721 | 3.52× | 0.810 | 3.95× | ok |
| re2 | 5.700 | 16.380 | 2.87× | 12.364 | 2.17× | ok |
| re2-test-re2 | 8.084 | 25.076 | 3.10× | 30.268 | 3.74× | ok |
| re2-test-search | 6.862 | 22.770 | 3.32× | 29.909 | 4.36× | ok |
| tramp3d-v4 | 1.105 | 12.597 | 11.40× | 4.849 | 4.39× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.189 | 1.301 | 6.88× | 0.847 | 4.48× | ok |
| Adobe-C++/loop_unroll | 0.663 | 7.710 | 11.63× | 7.664 | 11.56× | ok |
| Adobe-C++/simple_types_constant_folding | 0.389 | 3.988 | 10.25× | 3.339 | 8.58× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.307 | 3.173 | 10.34× | 2.669 | 8.69× | ok |
| Adobe-C++/stepanov_abstraction | 0.165 | 1.805 | 10.94× | 0.807 | 4.89× | ok |
| Adobe-C++/stepanov_vector | 0.199 | 2.233 | 11.22× | 0.870 | 4.37× | ok |
| Bullet | 10.309 | 59.435 | 5.77× | 43.323 | 4.20× | ok |
| CLAMR | 6.331 | 34.763 | 5.49× | 31.776 | 5.02× | ok |
| CoyoteBench/almabench | 0.063 | 0.229 | 3.63× | 0.191 | 3.03× | ok |
| CoyoteBench/fftbench | 0.203 | 0.633 | 3.12× | 0.989 | 4.87× | ok |
| CoyoteBench/huffbench | 0.060 | 0.335 | 5.58× | 0.215 | 3.58× | ok |
| CoyoteBench/lpbench | 0.055 | 0.252 | 4.58× | 0.279 | 5.07× | ok |
| DOE/HACCKernels | 0.191 | 0.707 | 3.70× | 0.640 | 3.35× | ok |
| DOE/HPCCG | 1.438 | 3.365 | 2.34× | 3.941 | 2.74× | ok |
| DOE/PENNANT | 2.836 | 8.686 | 3.06× | 10.506 | 3.70× | ok |
| DOE/miniFE | 1.488 | 6.458 | 4.34× | 6.846 | 4.60× | ok |
| Misc-C++-EH/spirit | 0.998 | 5.353 | 5.36× | 5.944 | 5.96× | ok |
| Misc-C++-Large/ray | 0.197 | 0.757 | 3.84× | 0.845 | 4.29× | ok |
| Misc-C++-Large/sphereflake | 0.181 | 1.218 | 6.73× | 0.664 | 3.67× | ok |
| Misc-C++/bigfib | 0.250 | 0.859 | 3.44× | 1.114 | 4.46× | ok |
| Misc-C++/oopack_v1p8 | 0.061 | 0.308 | 5.05× | 0.359 | 5.89× | ok |
| Misc-C++/stepanov_container | 0.405 | 1.540 | 3.80× | 1.753 | 4.33× | ok |
| Misc-C++/stepanov_v1p2 | 0.064 | 0.353 | 5.52× | 0.333 | 5.20× | ok |
| PAQ8p | 0.443 | 5.348 | 12.07× | 2.687 | 6.07× | ok |
| Prolangs-C++/life | 0.014 | 0.142 | 10.14× | 0.095 | 6.79× | ok |
| Prolangs-C++/ocean | 0.034 | 0.294 | 8.65× | 0.173 | 5.09× | ok |
| Prolangs-C++/primes | 0.011 | 0.048 | 4.36× | 0.050 | 4.55× | ok |
| Shootout-C++-EH/except | 0.113 | 0.284 | 2.51× | 0.385 | 3.41× | ok |
| Shootout-C++/ackermann | 0.118 | 0.292 | 2.47× | 0.368 | 3.12× | ok |
| Shootout-C++/ary3 | 0.129 | 0.410 | 3.18× | 0.545 | 4.22× | ok |
| Shootout-C++/fibo | 0.115 | 0.304 | 2.64× | 0.396 | 3.44× | ok |
| Shootout-C++/hash | 0.184 | 0.584 | 3.17× | 0.939 | 5.10× | ok |
| Shootout-C++/hash2 | 0.229 | 0.731 | 3.19× | 0.750 | 3.28× | ok |
| Shootout-C++/heapsort | 0.143 | 0.343 | 2.40× | 0.451 | 3.15× | ok |
| Shootout-C++/lists | 0.153 | 0.363 | 2.37× | 0.448 | 2.93× | ok |
| Shootout-C++/lists1 | 0.150 | 0.403 | 2.69× | 0.552 | 3.68× | ok |
| Shootout-C++/matrix | 0.141 | 0.311 | 2.21× | 0.508 | 3.60× | ok |
| Shootout-C++/methcall | 0.109 | 0.282 | 2.59× | 0.385 | 3.53× | ok |
| Shootout-C++/moments | 0.162 | 0.471 | 2.91× | 0.549 | 3.39× | ok |
| Shootout-C++/random | 0.145 | 0.316 | 2.18× | 0.555 | 3.83× | ok |
| Shootout-C++/sieve | 0.147 | 0.395 | 2.69× | 0.543 | 3.69× | ok |
| SmallPT | 0.059 | 0.431 | 7.31× | 0.267 | 4.53× | ok |
| Stanford/Bubblesort | 0.017 | 0.077 | 4.53× | 0.069 | 4.06× | ok |
| Stanford/FloatMM | 0.018 | 0.103 | 5.72× | 0.104 | 5.78× | ok |
| Stanford/Puzzle | 0.032 | 0.184 | 5.75× | 0.181 | 5.66× | ok |
| Stanford/Treesort | 0.021 | 0.126 | 6.00× | 0.077 | 3.67× | ok |
| bg/binarytrees/2 | 0.122 | 0.594 | 4.87× | 0.409 | 3.35× | ok |
| bg/fannkuchredux/3 | 0.058 | 0.183 | 3.16× | 0.184 | 3.17× | ok |
| bg/fasta/1 | 0.091 | 0.235 | 2.58× | 0.295 | 3.24× | ok |
| bg/fasta/2 | 0.089 | 0.239 | 2.69× | 0.298 | 3.35× | ok |
| bg/fasta/3 | 0.140 | 0.342 | 2.44× | 0.509 | 3.64× | ok |
| bg/fasta/4 | 0.122 | 0.295 | 2.42× | 0.390 | 3.20× | ok |
| bg/fasta/6 | 0.229 | 0.697 | 3.04× | 0.861 | 3.76× | ok |
| bg/mandelbrot/0 | 0.269 | 1.114 | 4.14× | 1.043 | 3.88× | ok |
| bg/mandelbrot/2 | 0.150 | 0.429 | 2.86× | 0.515 | 3.43× | ok |
| bg/mandelbrot/3 | 0.154 | 0.385 | 2.50× | 0.498 | 3.23× | ok |
| bg/mandelbrot/5 | 0.075 | 0.210 | 2.80× | 0.270 | 3.60× | ok |
| bg/mandelbrot/7 | 0.085 | 0.283 | 3.33× | 0.373 | 4.39× | ok |
| bg/mandelbrot/9 | 0.086 | 0.336 | 3.91× | 0.265 | 3.08× | ok |
| bg/nbody/1 | 0.060 | 0.234 | 3.90× | 0.273 | 4.55× | ok |
| bg/nbody/2 | 0.050 | 0.183 | 3.66× | 0.213 | 4.26× | ok |
| bg/nbody/3 | 0.063 | 0.190 | 3.02× | 0.229 | 3.63× | ok |
| bg/nbody/6 | 0.055 | 0.224 | 4.07× | 0.332 | 6.04× | ok |
| bg/pidigits/4 | 0.241 | 0.511 | 2.12× | 0.746 | 3.10× | ok |
| bg/pidigits/5 | 0.124 | 0.338 | 2.73× | 0.430 | 3.47× | ok |
| bg/revcomp/1 | 0.180 | 0.389 | 2.16× | 0.497 | 2.76× | ok |
| bg/revcomp/5 | 0.165 | 0.366 | 2.22× | 0.552 | 3.35× | ok |
| bg/spectralnorm/1 | 0.217 | 0.576 | 2.65× | 0.813 | 3.75× | ok |
| box2d | 3.207 | 11.028 | 3.44× | 10.638 | 3.32× | ok |
| fmt | 1.381 | 7.935 | 5.75× | 6.513 | 4.72× | ok |
| hexxagon | 0.540 | 1.756 | 3.25× | 1.997 | 3.70× | ok |
| lambda | 0.194 | 1.757 | 9.06× | 0.884 | 4.56× | ok |
| minisat | 0.225 | 1.635 | 7.27× | 1.147 | 5.10× | ok |
| nlohmann-json | 1.181 | 5.534 | 4.69× | 4.858 | 4.11× | ok |
| pugixml | 0.987 | 8.695 | 8.81× | 6.157 | 6.24× | ok |
| pugixml-tests | 9.304 | 53.806 | 5.78× | 42.907 | 4.61× | ok |
| rapidjson | 0.364 | 1.843 | 5.06× | 1.222 | 3.36× | ok |
| re2 | 5.364 | 27.194 | 5.07× | 17.007 | 3.17× | ok |
| re2-test-re2 | 10.323 | 41.795 | 4.05× | 41.540 | 4.02× | ok |
| re2-test-search | 9.847 | 39.201 | 3.98× | 33.974 | 3.45× | ok |
| tramp3d-v4 | 3.191 | 25.665 | 8.04× | 20.720 | 6.49× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.104 | 0.237 | 2.28× | 0.298 | 2.87× | ok |
| Adobe-C++/loop_unroll | 0.063 | 0.172 | 2.73× | 0.213 | 3.38× | ok |
| Adobe-C++/simple_types_constant_folding | 0.067 | 0.194 | 2.90× | 0.231 | 3.45× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.061 | 0.158 | 2.59× | 0.199 | 3.26× | ok |
| Adobe-C++/stepanov_abstraction | 0.065 | 0.109 | 1.68× | 0.241 | 3.71× | ok |
| Adobe-C++/stepanov_vector | 0.118 | 0.210 | 1.78× | 0.407 | 3.45× | ok |
| Bullet | 8.952 | 18.536 | 2.07× | 24.884 | 2.78× | ok |
| CLAMR | 3.250 | 7.924 | 2.44× | 12.523 | 3.85× | ok |
| CoyoteBench/almabench | 0.056 | 0.090 | 1.61× | 0.199 | 3.55× | ok |
| CoyoteBench/fftbench | 0.161 | 0.344 | 2.14× | 0.655 | 4.07× | ok |
| CoyoteBench/huffbench | 0.053 | 0.109 | 2.06× | 0.200 | 3.77× | ok |
| CoyoteBench/lpbench | 0.045 | 0.094 | 2.09× | 0.128 | 2.84× | ok |
| DOE/HACCKernels | 0.227 | 0.474 | 2.09× | 0.534 | 2.35× | ok |
| DOE/HPCCG | 0.999 | 2.158 | 2.16× | 3.323 | 3.33× | ok |
| DOE/PENNANT | 2.346 | 4.493 | 1.92× | 6.539 | 2.79× | ok |
| DOE/miniFE | 1.055 | 1.964 | 1.86× | 4.082 | 3.87× | ok |
| Misc-C++-EH/spirit | 0.487 | 1.362 | 2.80× | 2.323 | 4.77× | ok |
| Misc-C++-Large/ray | 0.179 | 0.375 | 2.09× | 0.676 | 3.78× | ok |
| Misc-C++-Large/sphereflake | 0.180 | 0.354 | 1.97× | 0.524 | 2.91× | ok |
| Misc-C++/bigfib | 0.217 | 0.472 | 2.18× | 0.771 | 3.55× | ok |
| Misc-C++/oopack_v1p8 | 0.047 | 0.127 | 2.70× | 0.200 | 4.26× | ok |
| Misc-C++/stepanov_container | 0.263 | 0.621 | 2.36× | 0.900 | 3.42× | ok |
| Misc-C++/stepanov_v1p2 | 0.051 | 0.108 | 2.12× | 0.142 | 2.78× | ok |
| PAQ8p | 0.071 | 0.214 | 3.01× | 0.226 | 3.18× | ok |
| Prolangs-C++/life | 0.004 | 0.015 | — | 0.029 | — | ok |
| Prolangs-C++/ocean | 0.015 | 0.038 | 2.53× | 0.053 | 3.53× | ok |
| Prolangs-C++/primes | 0.008 | 0.026 | — | 0.037 | — | ok |
| Shootout-C++-EH/except | 0.110 | 0.244 | 2.22× | 0.353 | 3.21× | ok |
| Shootout-C++/ackermann | 0.108 | 0.242 | 2.24× | 0.357 | 3.31× | ok |
| Shootout-C++/ary3 | 0.124 | 0.322 | 2.60× | 0.403 | 3.25× | ok |
| Shootout-C++/fibo | 0.112 | 0.242 | 2.16× | 0.378 | 3.38× | ok |
| Shootout-C++/hash | 0.155 | 0.334 | 2.15× | 0.499 | 3.22× | ok |
| Shootout-C++/hash2 | 0.186 | 0.400 | 2.15× | 0.696 | 3.74× | ok |
| Shootout-C++/heapsort | 0.150 | 0.284 | 1.89× | 0.437 | 2.91× | ok |
| Shootout-C++/lists | 0.120 | 0.265 | 2.21× | 0.400 | 3.33× | ok |
| Shootout-C++/lists1 | 0.134 | 0.287 | 2.14× | 0.447 | 3.34× | ok |
| Shootout-C++/matrix | 0.111 | 0.248 | 2.23× | 0.349 | 3.14× | ok |
| Shootout-C++/methcall | 0.111 | 0.245 | 2.21× | 0.350 | 3.15× | ok |
| Shootout-C++/moments | 0.145 | 0.313 | 2.16× | 0.446 | 3.08× | ok |
| Shootout-C++/random | 0.144 | 0.287 | 1.99× | 0.414 | 2.88× | ok |
| Shootout-C++/sieve | 0.139 | 0.390 | 2.81× | 0.458 | 3.29× | ok |
| SmallPT | 0.045 | 0.092 | 2.04× | 0.159 | 3.53× | ok |
| Stanford/Bubblesort | 0.014 | 0.036 | 2.57× | 0.046 | 3.29× | ok |
| Stanford/FloatMM | 0.014 | 0.036 | 2.57× | 0.046 | 3.29× | ok |
| Stanford/Puzzle | 0.015 | 0.041 | 2.73× | 0.050 | 3.33× | ok |
| Stanford/Treesort | 0.014 | 0.039 | 2.79× | 0.048 | 3.43× | ok |
| bg/binarytrees/2 | 0.148 | 0.241 | 1.63× | 0.368 | 2.49× | ok |
| bg/fannkuchredux/3 | 0.051 | 0.099 | 1.94× | 0.140 | 2.75× | ok |
| bg/fasta/1 | 0.080 | 0.159 | 1.99× | 0.217 | 2.71× | ok |
| bg/fasta/2 | 0.079 | 0.155 | 1.96× | 0.250 | 3.16× | ok |
| bg/fasta/3 | 0.131 | 0.266 | 2.03× | 0.414 | 3.16× | ok |
| bg/fasta/4 | 0.113 | 0.241 | 2.13× | 0.348 | 3.08× | ok |
| bg/fasta/6 | 0.190 | 0.437 | 2.30× | 0.695 | 3.66× | ok |
| bg/mandelbrot/0 | 0.215 | 0.466 | 2.17× | 0.704 | 3.27× | ok |
| bg/mandelbrot/2 | 0.132 | 0.302 | 2.29× | 0.441 | 3.34× | ok |
| bg/mandelbrot/3 | 0.147 | 0.298 | 2.03× | 0.466 | 3.17× | ok |
| bg/mandelbrot/5 | 0.068 | 0.130 | 1.91× | 0.196 | 2.88× | ok |
| bg/mandelbrot/7 | 0.068 | 0.143 | 2.10× | 0.238 | 3.50× | ok |
| bg/mandelbrot/9 | 0.064 | 0.162 | 2.53× | 0.186 | 2.91× | ok |
| bg/nbody/1 | 0.045 | 0.096 | 2.13× | 0.140 | 3.11× | ok |
| bg/nbody/2 | 0.042 | 0.085 | 2.02× | 0.133 | 3.17× | ok |
| bg/nbody/3 | 0.045 | 0.090 | 2.00× | 0.130 | 2.89× | ok |
| bg/nbody/6 | 0.042 | 0.100 | 2.38× | 0.165 | 3.93× | ok |
| bg/pidigits/4 | 0.246 | 0.435 | 1.77× | 0.657 | 2.67× | ok |
| bg/pidigits/5 | 0.119 | 0.279 | 2.34× | 0.496 | 4.17× | ok |
| bg/revcomp/1 | 0.158 | 0.304 | 1.92× | 0.423 | 2.68× | ok |
| bg/revcomp/5 | 0.140 | 0.248 | 1.77× | 0.462 | 3.30× | ok |
| bg/spectralnorm/1 | 0.201 | 0.467 | 2.32× | 0.736 | 3.66× | ok |
| box2d | 2.327 | 5.063 | 2.18× | 8.746 | 3.76× | ok |
| fmt | 0.739 | 1.638 | 2.22× | 2.496 | 3.38× | ok |
| hexxagon | 0.430 | 1.020 | 2.37× | 1.570 | 3.65× | ok |
| lambda | 0.062 | 0.232 | 3.74× | 0.277 | 4.47× | ok |
| minisat | 0.091 | 0.247 | 2.71× | 0.328 | 3.60× | ok |
| nlohmann-json | 0.595 | 1.391 | 2.34× | 2.480 | 4.17× | ok |
| pugixml | 0.361 | 0.800 | 2.22× | 1.447 | 4.01× | ok |
| pugixml-tests | 5.391 | 12.573 | 2.33× | 19.786 | 3.67× | ok |
| rapidjson | 0.171 | 0.356 | 2.08× | 0.568 | 3.32× | ok |
| re2 | 5.281 | 11.041 | 2.09× | 10.801 | 2.05× | ok |
| re2-test-re2 | 7.281 | 16.462 | 2.26× | 26.321 | 3.62× | ok |
| re2-test-search | 8.588 | 16.718 | 1.95× | 26.483 | 3.08× | ok |
| tramp3d-v4 | 0.661 | 4.104 | 6.21× | 2.753 | 4.16× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
