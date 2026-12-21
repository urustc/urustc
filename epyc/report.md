# Public benchmarks: AMD EPYC

Measured compiler: [`67c4f755b`](https://github.com/urustc/urustc/commit/67c4f755bdfafb2123ecdc66548685c944a38ce4) · [CI run](https://github.com/urustc/urustc/actions/runs/50806026466) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V74 80-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.20× | 79 | 2.85× | 79 |
| Compile CPU, `-O0` | 2.93× | 79 | 3.05× | 79 |
| Compile CPU, `-O3` | 4.16× | 81 | 3.81× | 81 |
| Compile peak RSS, `-O0` | 1.43× | 81 | 2.31× | 81 |
| Compile peak RSS, `-O3` | 1.71× | 81 | 2.44× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.20× | 81 | 1.24× | 81 |
| Run CPU, `-O3` | 1.02× | 80 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.942 to 1.054; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.090 | 0.295 | 3.28× | 0.219 | 2.43× | ok |
| Adobe-C++/loop_unroll | 0.070 | 0.605 | 8.64× | 0.228 | 3.26× | ok |
| Adobe-C++/simple_types_constant_folding | 0.087 | 0.714 | 8.21× | 0.296 | 3.40× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.063 | 0.508 | 8.06× | 0.229 | 3.63× | ok |
| Adobe-C++/stepanov_abstraction | 0.056 | 0.200 | 3.57× | 0.154 | 2.75× | ok |
| Adobe-C++/stepanov_vector | 0.093 | 0.338 | 3.63× | 0.316 | 3.40× | ok |
| Bullet | 6.056 | 20.730 | 3.42× | 20.389 | 3.37× | ok |
| CLAMR | 3.157 | 10.479 | 3.32× | 9.572 | 3.03× | ok |
| CoyoteBench/almabench | 0.044 | 0.101 | 2.30× | 0.107 | 2.43× | ok |
| CoyoteBench/fftbench | 0.138 | 0.323 | 2.34× | 0.379 | 2.75× | ok |
| CoyoteBench/huffbench | 0.040 | 0.089 | 2.22× | 0.094 | 2.35× | ok |
| CoyoteBench/lpbench | 0.036 | 0.088 | 2.44× | 0.102 | 2.83× | ok |
| DOE/HACCKernels | 0.140 | 0.325 | 2.32× | 0.418 | 2.99× | ok |
| DOE/HPCCG | 0.959 | 2.133 | 2.22× | 3.055 | 3.19× | ok |
| DOE/PENNANT | 1.909 | 4.810 | 2.52× | 5.393 | 2.83× | ok |
| DOE/miniFE | 0.771 | 2.370 | 3.07× | 2.726 | 3.54× | ok |
| Misc-C++-EH/spirit | 0.513 | 2.980 | 5.81× | 2.130 | 4.15× | ok |
| Misc-C++-Large/ray | 0.152 | 0.360 | 2.37× | 0.447 | 2.94× | ok |
| Misc-C++-Large/sphereflake | 0.133 | 0.281 | 2.11× | 0.391 | 2.94× | ok |
| Misc-C++/bigfib | 0.136 | 0.512 | 3.76× | 0.506 | 3.72× | ok |
| Misc-C++/oopack_v1p8 | 0.041 | 0.109 | 2.66× | 0.119 | 2.90× | ok |
| Misc-C++/stepanov_container | 0.234 | 0.754 | 3.22× | 0.657 | 2.81× | ok |
| Misc-C++/stepanov_v1p2 | 0.043 | 0.137 | 3.19× | 0.117 | 2.72× | ok |
| PAQ8p | 0.083 | 0.518 | 6.24× | 0.262 | 3.16× | ok |
| Prolangs-C++/life | 0.005 | 0.039 | — | 0.035 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.073 | 5.62× | 0.061 | 4.69× | ok |
| Prolangs-C++/primes | 0.007 | 0.029 | — | 0.039 | — | ok |
| Shootout-C++-EH/except | 0.091 | 0.200 | 2.20× | 0.270 | 2.97× | ok |
| Shootout-C++/ackermann | 0.094 | 0.223 | 2.37× | 0.276 | 2.94× | ok |
| Shootout-C++/ary3 | 0.105 | 0.234 | 2.23× | 0.313 | 2.98× | ok |
| Shootout-C++/fibo | 0.111 | 0.231 | 2.08× | 0.276 | 2.49× | ok |
| Shootout-C++/hash | 0.136 | 0.354 | 2.60× | 0.372 | 2.74× | ok |
| Shootout-C++/hash2 | 0.144 | 0.342 | 2.38× | 0.368 | 2.56× | ok |
| Shootout-C++/heapsort | 0.113 | 0.203 | 1.80× | 0.316 | 2.80× | ok |
| Shootout-C++/lists | 0.094 | 0.254 | 2.70× | 0.300 | 3.19× | ok |
| Shootout-C++/lists1 | 0.109 | 0.257 | 2.36× | 0.347 | 3.18× | ok |
| Shootout-C++/matrix | 0.082 | 0.192 | 2.34× | 0.274 | 3.34× | ok |
| Shootout-C++/methcall | 0.086 | 0.206 | 2.40× | 0.272 | 3.16× | ok |
| Shootout-C++/moments | 0.121 | 0.333 | 2.75× | 0.341 | 2.82× | ok |
| Shootout-C++/random | 0.104 | 0.219 | 2.11× | 0.314 | 3.02× | ok |
| Shootout-C++/sieve | 0.107 | 0.292 | 2.73× | 0.353 | 3.30× | ok |
| SmallPT | 0.036 | 0.107 | 2.97× | 0.108 | 3.00× | ok |
| Stanford/Bubblesort | 0.012 | 0.034 | 2.83× | 0.040 | 3.33× | ok |
| Stanford/FloatMM | 0.012 | 0.035 | 2.92× | 0.039 | 3.25× | ok |
| Stanford/Puzzle | 0.013 | 0.043 | 3.31× | 0.043 | 3.31× | ok |
| Stanford/Treesort | 0.012 | 0.038 | 3.17× | 0.041 | 3.42× | ok |
| bg/binarytrees/2 | 0.089 | 0.193 | 2.17× | 0.273 | 3.07× | ok |
| bg/fannkuchredux/3 | 0.046 | 0.090 | 1.96× | 0.117 | 2.54× | ok |
| bg/fasta/1 | 0.066 | 0.143 | 2.17× | 0.179 | 2.71× | ok |
| bg/fasta/2 | 0.066 | 0.150 | 2.27× | 0.172 | 2.61× | ok |
| bg/fasta/3 | 0.102 | 0.220 | 2.16× | 0.292 | 2.86× | ok |
| bg/fasta/4 | 0.093 | 0.188 | 2.02× | 0.229 | 2.46× | ok |
| bg/fasta/6 | 0.194 | 0.513 | 2.64× | 0.627 | 3.23× | ok |
| bg/mandelbrot/0 | 0.188 | 0.542 | 2.88× | 0.576 | 3.06× | ok |
| bg/mandelbrot/2 | 0.121 | 0.331 | 2.74× | 0.383 | 3.17× | ok |
| bg/mandelbrot/3 | 0.119 | 0.241 | 2.03× | 0.341 | 2.87× | ok |
| bg/mandelbrot/5 | 0.070 | 0.135 | 1.93× | 0.160 | 2.29× | ok |
| bg/mandelbrot/7 | 0.060 | 0.150 | 2.50× | 0.163 | 2.72× | ok |
| bg/mandelbrot/9 | 0.054 | 0.134 | 2.48× | 0.146 | 2.70× | ok |
| bg/nbody/1 | 0.038 | 0.118 | 3.11× | 0.112 | 2.95× | ok |
| bg/nbody/2 | 0.035 | 0.090 | 2.57× | 0.099 | 2.83× | ok |
| bg/nbody/3 | 0.035 | 0.084 | 2.40× | 0.102 | 2.91× | ok |
| bg/nbody/6 | 0.038 | 0.122 | 3.21× | 0.111 | 2.92× | ok |
| bg/pidigits/4 | 0.158 | 0.364 | 2.30× | 0.610 | 3.86× | ok |
| bg/pidigits/5 | 0.094 | 0.203 | 2.16× | 0.352 | 3.74× | ok |
| bg/revcomp/1 | 0.107 | 0.252 | 2.36× | 0.312 | 2.92× | ok |
| bg/revcomp/5 | 0.103 | 0.259 | 2.51× | 0.363 | 3.52× | ok |
| bg/spectralnorm/1 | 0.138 | 0.302 | 2.19× | 0.452 | 3.28× | ok |
| box2d | 1.806 | 5.121 | 2.84× | 6.611 | 3.66× | ok |
| fmt | 0.632 | 2.494 | 3.95× | 2.128 | 3.37× | ok |
| hexxagon | 0.363 | 0.802 | 2.21× | 1.131 | 3.12× | ok |
| lambda | 0.075 | 0.377 | 5.03× | 0.302 | 4.03× | ok |
| minisat | 0.086 | 0.371 | 4.31× | 0.236 | 2.74× | ok |
| nlohmann-json | 0.542 | 2.426 | 4.48× | 2.354 | 4.34× | ok |
| pugixml | 0.355 | 1.439 | 4.05× | 1.076 | 3.03× | ok |
| pugixml-tests | 5.015 | 17.544 | 3.50× | 17.463 | 3.48× | ok |
| rapidjson | 0.152 | 0.537 | 3.53× | 0.528 | 3.47× | ok |
| re2 | 4.413 | 12.282 | 2.78× | 8.405 | 1.90× | ok |
| re2-test-re2 | 6.583 | 18.641 | 2.83× | 20.330 | 3.09× | ok |
| re2-test-search | 5.593 | 18.745 | 3.35× | 15.061 | 2.69× | ok |
| tramp3d-v4 | 0.873 | 9.398 | 10.77× | 3.103 | 3.55× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.143 | 0.990 | 6.92× | 0.503 | 3.52× | ok |
| Adobe-C++/loop_unroll | 0.527 | 6.055 | 11.49× | 4.616 | 8.76× | ok |
| Adobe-C++/simple_types_constant_folding | 0.287 | 2.984 | 10.40× | 2.544 | 8.86× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.228 | 2.501 | 10.97× | 1.980 | 8.68× | ok |
| Adobe-C++/stepanov_abstraction | 0.137 | 1.344 | 9.81× | 0.654 | 4.77× | ok |
| Adobe-C++/stepanov_vector | 0.156 | 1.614 | 10.35× | 0.753 | 4.83× | ok |
| Bullet | 7.699 | 42.315 | 5.50× | 34.423 | 4.47× | ok |
| CLAMR | 5.339 | 27.176 | 5.09× | 21.501 | 4.03× | ok |
| CoyoteBench/almabench | 0.049 | 0.211 | 4.31× | 0.135 | 2.76× | ok |
| CoyoteBench/fftbench | 0.158 | 0.480 | 3.04× | 0.518 | 3.28× | ok |
| CoyoteBench/huffbench | 0.045 | 0.284 | 6.31× | 0.171 | 3.80× | ok |
| CoyoteBench/lpbench | 0.042 | 0.204 | 4.86× | 0.222 | 5.29× | ok |
| DOE/HACCKernels | 0.150 | 0.434 | 2.89× | 0.477 | 3.18× | ok |
| DOE/HPCCG | 1.058 | 3.194 | 3.02× | 3.488 | 3.30× | ok |
| DOE/PENNANT | 2.164 | 7.055 | 3.26× | 6.963 | 3.22× | ok |
| DOE/miniFE | 1.043 | 4.554 | 4.37× | 4.393 | 4.21× | ok |
| Misc-C++-EH/spirit | 0.727 | 4.158 | 5.72× | 3.791 | 5.21× | ok |
| Misc-C++-Large/ray | 0.153 | 0.633 | 4.14× | 0.583 | 3.81× | ok |
| Misc-C++-Large/sphereflake | 0.138 | 0.998 | 7.23× | 0.478 | 3.46× | ok |
| Misc-C++/bigfib | 0.183 | 0.608 | 3.32× | 0.655 | 3.58× | ok |
| Misc-C++/oopack_v1p8 | 0.049 | 0.205 | 4.18× | 0.194 | 3.96× | ok |
| Misc-C++/stepanov_container | 0.276 | 1.131 | 4.10× | 1.124 | 4.07× | ok |
| Misc-C++/stepanov_v1p2 | 0.053 | 0.283 | 5.34× | 0.208 | 3.92× | ok |
| PAQ8p | 0.360 | 4.464 | 12.40× | 1.868 | 5.19× | ok |
| Prolangs-C++/life | 0.011 | 0.122 | 11.09× | 0.073 | 6.64× | ok |
| Prolangs-C++/ocean | 0.025 | 0.245 | 9.80× | 0.130 | 5.20× | ok |
| Prolangs-C++/primes | 0.010 | 0.043 | 4.30× | 0.046 | 4.60× | ok |
| Shootout-C++-EH/except | 0.094 | 0.234 | 2.49× | 0.284 | 3.02× | ok |
| Shootout-C++/ackermann | 0.098 | 0.270 | 2.76× | 0.305 | 3.11× | ok |
| Shootout-C++/ary3 | 0.110 | 0.275 | 2.50× | 0.330 | 3.00× | ok |
| Shootout-C++/fibo | 0.095 | 0.282 | 2.97× | 0.287 | 3.02× | ok |
| Shootout-C++/hash | 0.151 | 0.471 | 3.12× | 0.465 | 3.08× | ok |
| Shootout-C++/hash2 | 0.154 | 0.525 | 3.41× | 0.526 | 3.42× | ok |
| Shootout-C++/heapsort | 0.115 | 0.265 | 2.30× | 0.324 | 2.82× | ok |
| Shootout-C++/lists | 0.104 | 0.283 | 2.72× | 0.364 | 3.50× | ok |
| Shootout-C++/lists1 | 0.118 | 0.303 | 2.57× | 0.388 | 3.29× | ok |
| Shootout-C++/matrix | 0.096 | 0.226 | 2.35× | 0.381 | 3.97× | ok |
| Shootout-C++/methcall | 0.083 | 0.244 | 2.94× | 0.282 | 3.40× | ok |
| Shootout-C++/moments | 0.135 | 0.374 | 2.77× | 0.407 | 3.01× | ok |
| Shootout-C++/random | 0.115 | 0.243 | 2.11× | 0.319 | 2.77× | ok |
| Shootout-C++/sieve | 0.117 | 0.304 | 2.60× | 0.367 | 3.14× | ok |
| SmallPT | 0.048 | 0.337 | 7.02× | 0.196 | 4.08× | ok |
| Stanford/Bubblesort | 0.014 | 0.064 | 4.57× | 0.057 | 4.07× | ok |
| Stanford/FloatMM | 0.015 | 0.078 | 5.20× | 0.088 | 5.87× | ok |
| Stanford/Puzzle | 0.025 | 0.142 | 5.68× | 0.149 | 5.96× | ok |
| Stanford/Treesort | 0.017 | 0.096 | 5.65× | 0.061 | 3.59× | ok |
| bg/binarytrees/2 | 0.094 | 0.503 | 5.35× | 0.286 | 3.04× | ok |
| bg/fannkuchredux/3 | 0.052 | 0.151 | 2.90× | 0.149 | 2.87× | ok |
| bg/fasta/1 | 0.072 | 0.183 | 2.54× | 0.213 | 2.96× | ok |
| bg/fasta/2 | 0.071 | 0.191 | 2.69× | 0.211 | 2.97× | ok |
| bg/fasta/3 | 0.107 | 0.264 | 2.47× | 0.339 | 3.17× | ok |
| bg/fasta/4 | 0.103 | 0.218 | 2.12× | 0.278 | 2.70× | ok |
| bg/fasta/6 | 0.184 | 0.561 | 3.05× | 0.710 | 3.86× | ok |
| bg/mandelbrot/0 | 0.222 | 0.789 | 3.55× | 0.814 | 3.67× | ok |
| bg/mandelbrot/2 | 0.121 | 0.342 | 2.83× | 0.417 | 3.45× | ok |
| bg/mandelbrot/3 | 0.120 | 0.294 | 2.45× | 0.345 | 2.88× | ok |
| bg/mandelbrot/5 | 0.064 | 0.175 | 2.73× | 0.185 | 2.89× | ok |
| bg/mandelbrot/7 | 0.067 | 0.226 | 3.37× | 0.204 | 3.04× | ok |
| bg/mandelbrot/9 | 0.062 | 0.206 | 3.32× | 0.198 | 3.19× | ok |
| bg/nbody/1 | 0.047 | 0.194 | 4.13× | 0.196 | 4.17× | ok |
| bg/nbody/2 | 0.042 | 0.152 | 3.62× | 0.150 | 3.57× | ok |
| bg/nbody/3 | 0.040 | 0.141 | 3.52× | 0.125 | 3.12× | ok |
| bg/nbody/6 | 0.051 | 0.193 | 3.78× | 0.191 | 3.75× | ok |
| bg/pidigits/4 | 0.162 | 0.424 | 2.62× | 0.632 | 3.90× | ok |
| bg/pidigits/5 | 0.105 | 0.236 | 2.25× | 0.399 | 3.80× | ok |
| bg/revcomp/1 | 0.111 | 0.285 | 2.57× | 0.349 | 3.14× | ok |
| bg/revcomp/5 | 0.114 | 0.281 | 2.46× | 0.408 | 3.58× | ok |
| bg/spectralnorm/1 | 0.153 | 0.393 | 2.57× | 0.544 | 3.56× | ok |
| box2d | 2.356 | 9.004 | 3.82× | 8.251 | 3.50× | ok |
| fmt | 1.104 | 5.857 | 5.31× | 4.140 | 3.75× | ok |
| hexxagon | 0.389 | 1.355 | 3.48× | 1.485 | 3.82× | ok |
| lambda | 0.152 | 1.310 | 8.62× | 0.683 | 4.49× | ok |
| minisat | 0.184 | 1.167 | 6.34× | 0.791 | 4.30× | ok |
| nlohmann-json | 0.854 | 4.219 | 4.94× | 3.224 | 3.78× | ok |
| pugixml | 0.890 | 6.572 | 7.38× | 4.357 | 4.90× | ok |
| pugixml-tests | 6.926 | 40.396 | 5.83× | 32.310 | 4.67× | ok |
| rapidjson | 0.271 | 1.401 | 5.17× | 0.891 | 3.29× | ok |
| re2 | 3.987 | 20.913 | 5.25× | 11.967 | 3.00× | ok |
| re2-test-re2 | 7.896 | 32.521 | 4.12× | 28.732 | 3.64× | ok |
| re2-test-search | 7.485 | 29.659 | 3.96× | 24.190 | 3.23× | ok |
| tramp3d-v4 | 2.544 | 21.854 | 8.59× | 15.516 | 6.10× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.081 | 0.168 | 2.07× | 0.221 | 2.73× | ok |
| Adobe-C++/loop_unroll | 0.050 | 0.130 | 2.60× | 0.133 | 2.66× | ok |
| Adobe-C++/simple_types_constant_folding | 0.058 | 0.121 | 2.09× | 0.145 | 2.50× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.047 | 0.111 | 2.36× | 0.123 | 2.62× | ok |
| Adobe-C++/stepanov_abstraction | 0.045 | 0.083 | 1.84× | 0.118 | 2.62× | ok |
| Adobe-C++/stepanov_vector | 0.083 | 0.156 | 1.88× | 0.256 | 3.08× | ok |
| Bullet | 5.592 | 12.659 | 2.26× | 16.926 | 3.03× | ok |
| CLAMR | 2.676 | 5.670 | 2.12× | 8.037 | 3.00× | ok |
| CoyoteBench/almabench | 0.042 | 0.095 | 2.26× | 0.099 | 2.36× | ok |
| CoyoteBench/fftbench | 0.131 | 0.280 | 2.14× | 0.356 | 2.72× | ok |
| CoyoteBench/huffbench | 0.038 | 0.078 | 2.05× | 0.090 | 2.37× | ok |
| CoyoteBench/lpbench | 0.035 | 0.072 | 2.06× | 0.094 | 2.69× | ok |
| DOE/HACCKernels | 0.140 | 0.310 | 2.21× | 0.386 | 2.76× | ok |
| DOE/HPCCG | 0.945 | 1.705 | 1.80× | 2.971 | 3.14× | ok |
| DOE/PENNANT | 1.772 | 4.231 | 2.39× | 4.900 | 2.77× | ok |
| DOE/miniFE | 0.711 | 1.772 | 2.49× | 2.189 | 3.08× | ok |
| Misc-C++-EH/spirit | 0.400 | 1.093 | 2.73× | 1.451 | 3.63× | ok |
| Misc-C++-Large/ray | 0.144 | 0.305 | 2.12× | 0.485 | 3.37× | ok |
| Misc-C++-Large/sphereflake | 0.130 | 0.253 | 1.95× | 0.352 | 2.71× | ok |
| Misc-C++/bigfib | 0.126 | 0.359 | 2.85× | 0.442 | 3.51× | ok |
| Misc-C++/oopack_v1p8 | 0.038 | 0.080 | 2.11× | 0.106 | 2.79× | ok |
| Misc-C++/stepanov_container | 0.233 | 0.485 | 2.08× | 0.511 | 2.19× | ok |
| Misc-C++/stepanov_v1p2 | 0.042 | 0.078 | 1.86× | 0.098 | 2.33× | ok |
| PAQ8p | 0.057 | 0.151 | 2.65× | 0.155 | 2.72× | ok |
| Prolangs-C++/life | 0.004 | 0.013 | — | 0.024 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.028 | 2.55× | 0.042 | 3.82× | ok |
| Prolangs-C++/primes | 0.007 | 0.021 | — | 0.034 | — | ok |
| Shootout-C++-EH/except | 0.090 | 0.206 | 2.29× | 0.260 | 2.89× | ok |
| Shootout-C++/ackermann | 0.093 | 0.226 | 2.43× | 0.269 | 2.89× | ok |
| Shootout-C++/ary3 | 0.101 | 0.214 | 2.12× | 0.291 | 2.88× | ok |
| Shootout-C++/fibo | 0.109 | 0.235 | 2.16× | 0.300 | 2.75× | ok |
| Shootout-C++/hash | 0.128 | 0.283 | 2.21× | 0.328 | 2.56× | ok |
| Shootout-C++/hash2 | 0.135 | 0.241 | 1.79× | 0.324 | 2.40× | ok |
| Shootout-C++/heapsort | 0.118 | 0.210 | 1.78× | 0.305 | 2.58× | ok |
| Shootout-C++/lists | 0.091 | 0.213 | 2.34× | 0.275 | 3.02× | ok |
| Shootout-C++/lists1 | 0.104 | 0.214 | 2.06× | 0.308 | 2.96× | ok |
| Shootout-C++/matrix | 0.081 | 0.192 | 2.37× | 0.257 | 3.17× | ok |
| Shootout-C++/methcall | 0.085 | 0.203 | 2.39× | 0.258 | 3.04× | ok |
| Shootout-C++/moments | 0.118 | 0.266 | 2.25× | 0.305 | 2.58× | ok |
| Shootout-C++/random | 0.110 | 0.220 | 2.00× | 0.299 | 2.72× | ok |
| Shootout-C++/sieve | 0.104 | 0.237 | 2.28× | 0.319 | 3.07× | ok |
| SmallPT | 0.034 | 0.073 | 2.15× | 0.095 | 2.79× | ok |
| Stanford/Bubblesort | 0.012 | 0.030 | 2.50× | 0.036 | 3.00× | ok |
| Stanford/FloatMM | 0.011 | 0.030 | 2.73× | 0.037 | 3.36× | ok |
| Stanford/Puzzle | 0.013 | 0.040 | 3.08× | 0.038 | 2.92× | ok |
| Stanford/Treesort | 0.012 | 0.031 | 2.58× | 0.038 | 3.17× | ok |
| bg/binarytrees/2 | 0.088 | 0.197 | 2.24× | 0.253 | 2.88× | ok |
| bg/fannkuchredux/3 | 0.046 | 0.080 | 1.74× | 0.112 | 2.43× | ok |
| bg/fasta/1 | 0.063 | 0.117 | 1.86× | 0.157 | 2.49× | ok |
| bg/fasta/2 | 0.064 | 0.118 | 1.84× | 0.150 | 2.34× | ok |
| bg/fasta/3 | 0.103 | 0.209 | 2.03× | 0.277 | 2.69× | ok |
| bg/fasta/4 | 0.091 | 0.177 | 1.95× | 0.217 | 2.38× | ok |
| bg/fasta/6 | 0.165 | 0.334 | 2.02× | 0.553 | 3.35× | ok |
| bg/mandelbrot/0 | 0.173 | 0.422 | 2.44× | 0.503 | 2.91× | ok |
| bg/mandelbrot/2 | 0.116 | 0.260 | 2.24× | 0.322 | 2.78× | ok |
| bg/mandelbrot/3 | 0.116 | 0.271 | 2.34× | 0.328 | 2.83× | ok |
| bg/mandelbrot/5 | 0.068 | 0.104 | 1.53× | 0.144 | 2.12× | ok |
| bg/mandelbrot/7 | 0.056 | 0.113 | 2.02× | 0.143 | 2.55× | ok |
| bg/mandelbrot/9 | 0.051 | 0.099 | 1.94× | 0.136 | 2.67× | ok |
| bg/nbody/1 | 0.036 | 0.072 | 2.00× | 0.094 | 2.61× | ok |
| bg/nbody/2 | 0.035 | 0.077 | 2.20× | 0.094 | 2.69× | ok |
| bg/nbody/3 | 0.035 | 0.069 | 1.97× | 0.096 | 2.74× | ok |
| bg/nbody/6 | 0.035 | 0.074 | 2.11× | 0.094 | 2.69× | ok |
| bg/pidigits/4 | 0.154 | 0.352 | 2.29× | 0.457 | 2.97× | ok |
| bg/pidigits/5 | 0.092 | 0.197 | 2.14× | 0.346 | 3.76× | ok |
| bg/revcomp/1 | 0.101 | 0.204 | 2.02× | 0.278 | 2.75× | ok |
| bg/revcomp/5 | 0.097 | 0.202 | 2.08× | 0.315 | 3.25× | ok |
| bg/spectralnorm/1 | 0.132 | 0.310 | 2.35× | 0.457 | 3.46× | ok |
| box2d | 1.754 | 3.684 | 2.10× | 5.831 | 3.32× | ok |
| fmt | 0.541 | 1.148 | 2.12× | 1.682 | 3.11× | ok |
| hexxagon | 0.357 | 0.674 | 1.89× | 1.171 | 3.28× | ok |
| lambda | 0.056 | 0.170 | 3.04× | 0.229 | 4.09× | ok |
| minisat | 0.069 | 0.187 | 2.71× | 0.174 | 2.52× | ok |
| nlohmann-json | 0.478 | 1.138 | 2.38× | 1.855 | 3.88× | ok |
| pugixml | 0.292 | 0.534 | 1.83× | 0.792 | 2.71× | ok |
| pugixml-tests | 4.337 | 8.572 | 1.98× | 13.316 | 3.07× | ok |
| rapidjson | 0.124 | 0.291 | 2.35× | 0.377 | 3.04× | ok |
| re2 | 3.994 | 8.064 | 2.02× | 7.267 | 1.82× | ok |
| re2-test-re2 | 5.612 | 12.088 | 2.15× | 17.974 | 3.20× | ok |
| re2-test-search | 5.683 | 12.933 | 2.28× | 15.397 | 2.71× | ok |
| tramp3d-v4 | 0.546 | 2.786 | 5.10× | 1.903 | 3.49× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
