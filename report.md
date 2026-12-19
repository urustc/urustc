# Public benchmarks: AMD EPYC

Measured compiler: [`234c0711f`](https://github.com/urustc/urustc/commit/234c0711fdcabba951af0b0316d2c33b7ec3202d) · [CI run](https://github.com/urustc/urustc/actions/runs/50502673873) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 7763 64-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.25× | 79 | 3.26× | 79 |
| Compile CPU, `-O0` | 2.96× | 79 | 3.46× | 79 |
| Compile CPU, `-O3` | 4.23× | 81 | 4.28× | 81 |
| Compile peak RSS, `-O0` | 1.44× | 81 | 2.30× | 81 |
| Compile peak RSS, `-O3` | 1.70× | 81 | 2.40× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.97× | 81 | 0.93× | 81 |
| Run CPU, `-O0` | 1.19× | 81 | 1.22× | 81 |
| Run CPU, `-O3` | 1.02× | 80 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.963 to 1.027; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.78× |
| bg/nbody/1 | 0.83× |
| bg/spectralnorm/1 | 0.83× |
| bg/nbody/2 | 0.86× |
| bg/nbody/3 | 0.87× |
| bg/mandelbrot/7 | 0.88× |
| bg/mandelbrot/9 | 0.89× |
| bg/mandelbrot/5 | 0.89× |
| CoyoteBench/fftbench | 0.89× |
| DOE/PENNANT | 0.90× |

## Compile CPU times

Times are CPU seconds, excluding linking. Speed is reference time divided by cppgm time; higher is better. Every program is listed. Missing times show a dash. Ratios are omitted for failed programs or when either time is below 10 ms.

Compilation is measured once per compiler and level; the ABBA/BAAB repetitions apply to generated-program execution and self-built compiler speed.

### O0 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.110 | 0.399 | 3.63× | 0.327 | 2.97× | ok |
| Adobe-C++/loop_unroll | 0.115 | 0.798 | 6.94× | 0.372 | 3.23× | ok |
| Adobe-C++/simple_types_constant_folding | 0.124 | 0.914 | 7.37× | 0.440 | 3.55× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.079 | 0.683 | 8.65× | 0.504 | 6.38× | ok |
| Adobe-C++/stepanov_abstraction | 0.080 | 0.274 | 3.43× | 0.230 | 2.88× | ok |
| Adobe-C++/stepanov_vector | 0.106 | 0.429 | 4.05× | 0.477 | 4.50× | ok |
| Bullet | 7.911 | 27.132 | 3.43× | 27.896 | 3.53× | ok |
| CLAMR | 4.290 | 13.855 | 3.23× | 12.945 | 3.02× | ok |
| CoyoteBench/almabench | 0.062 | 0.130 | 2.10× | 0.168 | 2.71× | ok |
| CoyoteBench/fftbench | 0.162 | 0.373 | 2.30× | 0.539 | 3.33× | ok |
| CoyoteBench/huffbench | 0.045 | 0.133 | 2.96× | 0.185 | 4.11× | ok |
| CoyoteBench/lpbench | 0.042 | 0.105 | 2.50× | 0.134 | 3.19× | ok |
| DOE/HACCKernels | 0.168 | 0.388 | 2.31× | 0.598 | 3.56× | ok |
| DOE/HPCCG | 0.989 | 2.409 | 2.44× | 3.412 | 3.45× | ok |
| DOE/PENNANT | 2.471 | 5.822 | 2.36× | 7.160 | 2.90× | ok |
| DOE/miniFE | 1.204 | 2.908 | 2.42× | 4.029 | 3.35× | ok |
| Misc-C++-EH/spirit | 0.852 | 4.232 | 4.97× | 3.537 | 4.15× | ok |
| Misc-C++-Large/ray | 0.187 | 0.510 | 2.73× | 0.631 | 3.37× | ok |
| Misc-C++-Large/sphereflake | 0.157 | 0.363 | 2.31× | 0.539 | 3.43× | ok |
| Misc-C++/bigfib | 0.214 | 0.629 | 2.94× | 0.825 | 3.86× | ok |
| Misc-C++/oopack_v1p8 | 0.049 | 0.151 | 3.08× | 0.154 | 3.14× | ok |
| Misc-C++/stepanov_container | 0.257 | 0.884 | 3.44× | 1.042 | 4.05× | ok |
| Misc-C++/stepanov_v1p2 | 0.048 | 0.178 | 3.71× | 0.162 | 3.38× | ok |
| PAQ8p | 0.133 | 0.688 | 5.17× | 0.371 | 2.79× | ok |
| Prolangs-C++/life | 0.005 | 0.043 | — | 0.038 | — | ok |
| Prolangs-C++/ocean | 0.016 | 0.091 | 5.69× | 0.068 | 4.25× | ok |
| Prolangs-C++/primes | 0.008 | 0.033 | — | 0.036 | — | ok |
| Shootout-C++-EH/except | 0.140 | 0.278 | 1.99× | 0.442 | 3.16× | ok |
| Shootout-C++/ackermann | 0.130 | 0.263 | 2.02× | 0.497 | 3.82× | ok |
| Shootout-C++/ary3 | 0.124 | 0.294 | 2.37× | 0.399 | 3.22× | ok |
| Shootout-C++/fibo | 0.110 | 0.263 | 2.39× | 0.363 | 3.30× | ok |
| Shootout-C++/hash | 0.161 | 0.429 | 2.66× | 0.541 | 3.36× | ok |
| Shootout-C++/hash2 | 0.189 | 0.482 | 2.55× | 0.540 | 2.86× | ok |
| Shootout-C++/heapsort | 0.129 | 0.275 | 2.13× | 0.452 | 3.50× | ok |
| Shootout-C++/lists | 0.123 | 0.315 | 2.56× | 0.442 | 3.59× | ok |
| Shootout-C++/lists1 | 0.140 | 0.346 | 2.47× | 0.464 | 3.31× | ok |
| Shootout-C++/matrix | 0.116 | 0.241 | 2.08× | 0.351 | 3.03× | ok |
| Shootout-C++/methcall | 0.109 | 0.240 | 2.20× | 0.360 | 3.30× | ok |
| Shootout-C++/moments | 0.156 | 0.370 | 2.37× | 0.464 | 2.97× | ok |
| Shootout-C++/random | 0.132 | 0.273 | 2.07× | 0.456 | 3.45× | ok |
| Shootout-C++/sieve | 0.138 | 0.349 | 2.53× | 0.551 | 3.99× | ok |
| SmallPT | 0.044 | 0.137 | 3.11× | 0.159 | 3.61× | ok |
| Stanford/Bubblesort | 0.014 | 0.041 | 2.93× | 0.048 | 3.43× | ok |
| Stanford/FloatMM | 0.014 | 0.042 | 3.00× | 0.049 | 3.50× | ok |
| Stanford/Puzzle | 0.016 | 0.053 | 3.31× | 0.063 | 3.94× | ok |
| Stanford/Treesort | 0.014 | 0.053 | 3.79× | 0.050 | 3.57× | ok |
| bg/binarytrees/2 | 0.109 | 0.245 | 2.25× | 0.364 | 3.34× | ok |
| bg/fannkuchredux/3 | 0.052 | 0.121 | 2.33× | 0.147 | 2.83× | ok |
| bg/fasta/1 | 0.080 | 0.187 | 2.34× | 0.246 | 3.08× | ok |
| bg/fasta/2 | 0.082 | 0.190 | 2.32× | 0.252 | 3.07× | ok |
| bg/fasta/3 | 0.132 | 0.287 | 2.17× | 0.428 | 3.24× | ok |
| bg/fasta/4 | 0.116 | 0.258 | 2.22× | 0.455 | 3.92× | ok |
| bg/fasta/6 | 0.213 | 0.626 | 2.94× | 0.950 | 4.46× | ok |
| bg/mandelbrot/0 | 0.309 | 0.656 | 2.12× | 0.817 | 2.64× | ok |
| bg/mandelbrot/2 | 0.129 | 0.377 | 2.92× | 0.448 | 3.47× | ok |
| bg/mandelbrot/3 | 0.149 | 0.303 | 2.03× | 0.491 | 3.30× | ok |
| bg/mandelbrot/5 | 0.066 | 0.164 | 2.48× | 0.214 | 3.24× | ok |
| bg/mandelbrot/7 | 0.072 | 0.190 | 2.64× | 0.228 | 3.17× | ok |
| bg/mandelbrot/9 | 0.070 | 0.166 | 2.37× | 0.209 | 2.99× | ok |
| bg/nbody/1 | 0.045 | 0.149 | 3.31× | 0.171 | 3.80× | ok |
| bg/nbody/2 | 0.042 | 0.102 | 2.43× | 0.149 | 3.55× | ok |
| bg/nbody/3 | 0.054 | 0.098 | 1.81× | 0.137 | 2.54× | ok |
| bg/nbody/6 | 0.051 | 0.157 | 3.08× | 0.166 | 3.25× | ok |
| bg/pidigits/4 | 0.178 | 0.484 | 2.72× | 0.737 | 4.14× | ok |
| bg/pidigits/5 | 0.130 | 0.284 | 2.18× | 0.523 | 4.02× | ok |
| bg/revcomp/1 | 0.171 | 0.338 | 1.98× | 0.449 | 2.63× | ok |
| bg/revcomp/5 | 0.137 | 0.357 | 2.61× | 0.398 | 2.91× | ok |
| bg/spectralnorm/1 | 0.175 | 0.470 | 2.69× | 0.792 | 4.53× | ok |
| box2d | 2.562 | 7.126 | 2.78× | 9.593 | 3.74× | ok |
| fmt | 0.753 | 3.615 | 4.80× | 3.718 | 4.94× | ok |
| hexxagon | 0.459 | 1.058 | 2.31× | 1.484 | 3.23× | ok |
| lambda | 0.089 | 0.468 | 5.26× | 0.352 | 3.96× | ok |
| minisat | 0.108 | 0.467 | 4.32× | 0.407 | 3.77× | ok |
| nlohmann-json | 0.664 | 3.218 | 4.85× | 3.149 | 4.74× | ok |
| pugixml | 0.459 | 2.077 | 4.53× | 1.614 | 3.52× | ok |
| pugixml-tests | 5.700 | 22.570 | 3.96× | 24.496 | 4.30× | ok |
| rapidjson | 0.207 | 0.684 | 3.30× | 0.707 | 3.42× | ok |
| re2 | 5.984 | 16.044 | 2.68× | 11.812 | 1.97× | ok |
| re2-test-re2 | 8.300 | 23.109 | 2.78× | 28.049 | 3.38× | ok |
| re2-test-search | 7.739 | 21.960 | 2.84× | 29.614 | 3.83× | ok |
| tramp3d-v4 | 1.021 | 12.524 | 12.27× | 4.522 | 4.43× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.165 | 1.275 | 7.73× | 1.041 | 6.31× | ok |
| Adobe-C++/loop_unroll | 0.672 | 7.575 | 11.27× | 7.347 | 10.93× | ok |
| Adobe-C++/simple_types_constant_folding | 0.386 | 4.160 | 10.78× | 3.353 | 8.69× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.300 | 3.110 | 10.37× | 2.773 | 9.24× | ok |
| Adobe-C++/stepanov_abstraction | 0.155 | 1.785 | 11.52× | 0.810 | 5.23× | ok |
| Adobe-C++/stepanov_vector | 0.176 | 1.794 | 10.19× | 1.072 | 6.09× | ok |
| Bullet | 9.991 | 53.110 | 5.32× | 42.875 | 4.29× | ok |
| CLAMR | 5.812 | 33.129 | 5.70× | 27.050 | 4.65× | ok |
| CoyoteBench/almabench | 0.053 | 0.235 | 4.43× | 0.231 | 4.36× | ok |
| CoyoteBench/fftbench | 0.182 | 0.598 | 3.29× | 0.696 | 3.82× | ok |
| CoyoteBench/huffbench | 0.054 | 0.369 | 6.83× | 0.249 | 4.61× | ok |
| CoyoteBench/lpbench | 0.053 | 0.246 | 4.64× | 0.285 | 5.38× | ok |
| DOE/HACCKernels | 0.192 | 0.545 | 2.84× | 0.686 | 3.57× | ok |
| DOE/HPCCG | 1.145 | 3.588 | 3.13× | 3.860 | 3.37× | ok |
| DOE/PENNANT | 2.675 | 8.723 | 3.26× | 9.360 | 3.50× | ok |
| DOE/miniFE | 1.291 | 5.692 | 4.41× | 6.364 | 4.93× | ok |
| Misc-C++-EH/spirit | 0.894 | 5.010 | 5.60× | 4.877 | 5.46× | ok |
| Misc-C++-Large/ray | 0.192 | 0.755 | 3.93× | 0.781 | 4.07× | ok |
| Misc-C++-Large/sphereflake | 0.188 | 1.078 | 5.73× | 0.749 | 3.98× | ok |
| Misc-C++/bigfib | 0.245 | 0.884 | 3.61× | 1.041 | 4.25× | ok |
| Misc-C++/oopack_v1p8 | 0.059 | 0.239 | 4.05× | 0.248 | 4.20× | ok |
| Misc-C++/stepanov_container | 0.359 | 1.350 | 3.76× | 1.637 | 4.56× | ok |
| Misc-C++/stepanov_v1p2 | 0.062 | 0.294 | 4.74× | 0.308 | 4.97× | ok |
| PAQ8p | 0.428 | 5.686 | 13.29× | 2.402 | 5.61× | ok |
| Prolangs-C++/life | 0.012 | 0.134 | 11.17× | 0.090 | 7.50× | ok |
| Prolangs-C++/ocean | 0.028 | 0.267 | 9.54× | 0.158 | 5.64× | ok |
| Prolangs-C++/primes | 0.010 | 0.048 | 4.80× | 0.047 | 4.70× | ok |
| Shootout-C++-EH/except | 0.146 | 0.338 | 2.32× | 0.462 | 3.16× | ok |
| Shootout-C++/ackermann | 0.124 | 0.365 | 2.94× | 0.460 | 3.71× | ok |
| Shootout-C++/ary3 | 0.120 | 0.351 | 2.92× | 0.569 | 4.74× | ok |
| Shootout-C++/fibo | 0.113 | 0.296 | 2.62× | 0.373 | 3.30× | ok |
| Shootout-C++/hash | 0.182 | 0.564 | 3.10× | 0.698 | 3.84× | ok |
| Shootout-C++/hash2 | 0.230 | 0.702 | 3.05× | 0.744 | 3.23× | ok |
| Shootout-C++/heapsort | 0.135 | 0.324 | 2.40× | 0.470 | 3.48× | ok |
| Shootout-C++/lists | 0.129 | 0.379 | 2.94× | 0.443 | 3.43× | ok |
| Shootout-C++/lists1 | 0.152 | 0.404 | 2.66× | 0.521 | 3.43× | ok |
| Shootout-C++/matrix | 0.116 | 0.340 | 2.93× | 0.484 | 4.17× | ok |
| Shootout-C++/methcall | 0.110 | 0.291 | 2.65× | 0.393 | 3.57× | ok |
| Shootout-C++/moments | 0.165 | 0.452 | 2.74× | 0.560 | 3.39× | ok |
| Shootout-C++/random | 0.144 | 0.312 | 2.17× | 0.466 | 3.24× | ok |
| Shootout-C++/sieve | 0.144 | 0.367 | 2.55× | 0.597 | 4.15× | ok |
| SmallPT | 0.058 | 0.412 | 7.10× | 0.249 | 4.29× | ok |
| Stanford/Bubblesort | 0.017 | 0.078 | 4.59× | 0.070 | 4.12× | ok |
| Stanford/FloatMM | 0.019 | 0.089 | 4.68× | 0.099 | 5.21× | ok |
| Stanford/Puzzle | 0.030 | 0.178 | 5.93× | 0.217 | 7.23× | ok |
| Stanford/Treesort | 0.020 | 0.123 | 6.15× | 0.076 | 3.80× | ok |
| bg/binarytrees/2 | 0.117 | 0.601 | 5.14× | 0.412 | 3.52× | ok |
| bg/fannkuchredux/3 | 0.057 | 0.174 | 3.05× | 0.184 | 3.23× | ok |
| bg/fasta/1 | 0.087 | 0.240 | 2.76× | 0.300 | 3.45× | ok |
| bg/fasta/2 | 0.091 | 0.243 | 2.67× | 0.294 | 3.23× | ok |
| bg/fasta/3 | 0.137 | 0.334 | 2.44× | 0.487 | 3.55× | ok |
| bg/fasta/4 | 0.123 | 0.323 | 2.63× | 0.381 | 3.10× | ok |
| bg/fasta/6 | 0.235 | 0.686 | 2.92× | 0.861 | 3.66× | ok |
| bg/mandelbrot/0 | 0.264 | 0.927 | 3.51× | 1.063 | 4.03× | ok |
| bg/mandelbrot/2 | 0.144 | 0.467 | 3.24× | 0.519 | 3.60× | ok |
| bg/mandelbrot/3 | 0.156 | 0.454 | 2.91× | 0.501 | 3.21× | ok |
| bg/mandelbrot/5 | 0.071 | 0.216 | 3.04× | 0.255 | 3.59× | ok |
| bg/mandelbrot/7 | 0.082 | 0.283 | 3.45× | 0.285 | 3.48× | ok |
| bg/mandelbrot/9 | 0.090 | 0.257 | 2.86× | 0.258 | 2.87× | ok |
| bg/nbody/1 | 0.056 | 0.228 | 4.07× | 0.284 | 5.07× | ok |
| bg/nbody/2 | 0.053 | 0.203 | 3.83× | 0.220 | 4.15× | ok |
| bg/nbody/3 | 0.061 | 0.165 | 2.70× | 0.198 | 3.25× | ok |
| bg/nbody/6 | 0.057 | 0.250 | 4.39× | 0.326 | 5.72× | ok |
| bg/pidigits/4 | 0.185 | 0.524 | 2.83× | 0.936 | 5.06× | ok |
| bg/pidigits/5 | 0.134 | 0.331 | 2.47× | 0.425 | 3.17× | ok |
| bg/revcomp/1 | 0.182 | 0.367 | 2.02× | 0.501 | 2.75× | ok |
| bg/revcomp/5 | 0.139 | 0.355 | 2.55× | 0.449 | 3.23× | ok |
| bg/spectralnorm/1 | 0.186 | 0.561 | 3.02× | 0.865 | 4.65× | ok |
| box2d | 3.090 | 10.828 | 3.50× | 11.240 | 3.64× | ok |
| fmt | 1.262 | 8.065 | 6.39× | 6.376 | 5.05× | ok |
| hexxagon | 0.539 | 1.719 | 3.19× | 2.116 | 3.93× | ok |
| lambda | 0.176 | 1.641 | 9.32× | 0.873 | 4.96× | ok |
| minisat | 0.201 | 1.525 | 7.59× | 1.059 | 5.27× | ok |
| nlohmann-json | 1.108 | 5.055 | 4.56× | 4.977 | 4.49× | ok |
| pugixml | 1.002 | 8.102 | 8.09× | 5.419 | 5.41× | ok |
| pugixml-tests | 8.335 | 51.734 | 6.21× | 41.273 | 4.95× | ok |
| rapidjson | 0.355 | 1.881 | 5.30× | 1.233 | 3.47× | ok |
| re2 | 4.793 | 26.833 | 5.60× | 16.273 | 3.40× | ok |
| re2-test-re2 | 9.355 | 39.798 | 4.25× | 40.723 | 4.35× | ok |
| re2-test-search | 9.070 | 38.190 | 4.21× | 35.600 | 3.93× | ok |
| tramp3d-v4 | 2.954 | 21.635 | 7.32× | 19.595 | 6.63× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.102 | 0.231 | 2.26× | 0.288 | 2.82× | ok |
| Adobe-C++/loop_unroll | 0.082 | 0.169 | 2.06× | 0.219 | 2.67× | ok |
| Adobe-C++/simple_types_constant_folding | 0.077 | 0.187 | 2.43× | 0.233 | 3.03× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.057 | 0.154 | 2.70× | 0.297 | 5.21× | ok |
| Adobe-C++/stepanov_abstraction | 0.063 | 0.115 | 1.83× | 0.176 | 2.79× | ok |
| Adobe-C++/stepanov_vector | 0.094 | 0.225 | 2.39× | 0.366 | 3.89× | ok |
| Bullet | 6.969 | 17.984 | 2.58× | 23.849 | 3.42× | ok |
| CLAMR | 3.433 | 8.417 | 2.45× | 11.048 | 3.22× | ok |
| CoyoteBench/almabench | 0.062 | 0.111 | 1.79× | 0.169 | 2.73× | ok |
| CoyoteBench/fftbench | 0.158 | 0.336 | 2.13× | 0.506 | 3.20× | ok |
| CoyoteBench/huffbench | 0.045 | 0.100 | 2.22× | 0.178 | 3.96× | ok |
| CoyoteBench/lpbench | 0.041 | 0.088 | 2.15× | 0.126 | 3.07× | ok |
| DOE/HACCKernels | 0.164 | 0.351 | 2.14× | 0.559 | 3.41× | ok |
| DOE/HPCCG | 1.195 | 2.152 | 1.80× | 3.216 | 2.69× | ok |
| DOE/PENNANT | 2.323 | 4.426 | 1.91× | 6.272 | 2.70× | ok |
| DOE/miniFE | 1.138 | 1.948 | 1.71× | 3.640 | 3.20× | ok |
| Misc-C++-EH/spirit | 0.457 | 1.613 | 3.53× | 2.514 | 5.50× | ok |
| Misc-C++-Large/ray | 0.183 | 0.443 | 2.42× | 0.583 | 3.19× | ok |
| Misc-C++-Large/sphereflake | 0.152 | 0.328 | 2.16× | 0.484 | 3.18× | ok |
| Misc-C++/bigfib | 0.188 | 0.423 | 2.25× | 0.702 | 3.73× | ok |
| Misc-C++/oopack_v1p8 | 0.045 | 0.118 | 2.62× | 0.141 | 3.13× | ok |
| Misc-C++/stepanov_container | 0.233 | 0.568 | 2.44× | 0.872 | 3.74× | ok |
| Misc-C++/stepanov_v1p2 | 0.045 | 0.105 | 2.33× | 0.136 | 3.02× | ok |
| PAQ8p | 0.073 | 0.208 | 2.85× | 0.221 | 3.03× | ok |
| Prolangs-C++/life | 0.004 | 0.014 | — | 0.027 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.034 | 2.62× | 0.044 | 3.38× | ok |
| Prolangs-C++/primes | 0.008 | 0.024 | — | 0.033 | — | ok |
| Shootout-C++-EH/except | 0.139 | 0.241 | 1.73× | 0.426 | 3.06× | ok |
| Shootout-C++/ackermann | 0.134 | 0.272 | 2.03× | 0.461 | 3.44× | ok |
| Shootout-C++/ary3 | 0.120 | 0.273 | 2.28× | 0.377 | 3.14× | ok |
| Shootout-C++/fibo | 0.111 | 0.273 | 2.46× | 0.348 | 3.14× | ok |
| Shootout-C++/hash | 0.153 | 0.336 | 2.20× | 0.483 | 3.16× | ok |
| Shootout-C++/hash2 | 0.187 | 0.388 | 2.07× | 0.492 | 2.63× | ok |
| Shootout-C++/heapsort | 0.132 | 0.279 | 2.11× | 0.416 | 3.15× | ok |
| Shootout-C++/lists | 0.119 | 0.267 | 2.24× | 0.405 | 3.40× | ok |
| Shootout-C++/lists1 | 0.137 | 0.291 | 2.12× | 0.425 | 3.10× | ok |
| Shootout-C++/matrix | 0.115 | 0.241 | 2.10× | 0.334 | 2.90× | ok |
| Shootout-C++/methcall | 0.108 | 0.247 | 2.29× | 0.339 | 3.14× | ok |
| Shootout-C++/moments | 0.146 | 0.299 | 2.05× | 0.436 | 2.99× | ok |
| Shootout-C++/random | 0.132 | 0.279 | 2.11× | 0.440 | 3.33× | ok |
| Shootout-C++/sieve | 0.132 | 0.299 | 2.27× | 0.453 | 3.43× | ok |
| SmallPT | 0.042 | 0.093 | 2.21× | 0.156 | 3.71× | ok |
| Stanford/Bubblesort | 0.014 | 0.038 | 2.71× | 0.046 | 3.29× | ok |
| Stanford/FloatMM | 0.014 | 0.037 | 2.64× | 0.047 | 3.36× | ok |
| Stanford/Puzzle | 0.015 | 0.039 | 2.60× | 0.054 | 3.60× | ok |
| Stanford/Treesort | 0.014 | 0.046 | 3.29× | 0.047 | 3.36× | ok |
| bg/binarytrees/2 | 0.107 | 0.242 | 2.26× | 0.353 | 3.30× | ok |
| bg/fannkuchredux/3 | 0.051 | 0.108 | 2.12× | 0.139 | 2.73× | ok |
| bg/fasta/1 | 0.078 | 0.153 | 1.96× | 0.228 | 2.92× | ok |
| bg/fasta/2 | 0.079 | 0.155 | 1.96× | 0.232 | 2.94× | ok |
| bg/fasta/3 | 0.128 | 0.274 | 2.14× | 0.397 | 3.10× | ok |
| bg/fasta/4 | 0.115 | 0.242 | 2.10× | 0.460 | 4.00× | ok |
| bg/fasta/6 | 0.200 | 0.436 | 2.18× | 0.737 | 3.68× | ok |
| bg/mandelbrot/0 | 0.225 | 0.464 | 2.06× | 0.784 | 3.48× | ok |
| bg/mandelbrot/2 | 0.174 | 0.343 | 1.97× | 0.422 | 2.43× | ok |
| bg/mandelbrot/3 | 0.147 | 0.305 | 2.07× | 0.477 | 3.24× | ok |
| bg/mandelbrot/5 | 0.063 | 0.136 | 2.16× | 0.194 | 3.08× | ok |
| bg/mandelbrot/7 | 0.068 | 0.143 | 2.10× | 0.204 | 3.00× | ok |
| bg/mandelbrot/9 | 0.066 | 0.124 | 1.88× | 0.190 | 2.88× | ok |
| bg/nbody/1 | 0.043 | 0.092 | 2.14× | 0.143 | 3.33× | ok |
| bg/nbody/2 | 0.042 | 0.086 | 2.05× | 0.143 | 3.40× | ok |
| bg/nbody/3 | 0.054 | 0.081 | 1.50× | 0.131 | 2.43× | ok |
| bg/nbody/6 | 0.048 | 0.098 | 2.04× | 0.139 | 2.90× | ok |
| bg/pidigits/4 | 0.182 | 0.427 | 2.35× | 0.718 | 3.95× | ok |
| bg/pidigits/5 | 0.127 | 0.276 | 2.17× | 0.420 | 3.31× | ok |
| bg/revcomp/1 | 0.172 | 0.295 | 1.72× | 0.430 | 2.50× | ok |
| bg/revcomp/5 | 0.152 | 0.324 | 2.13× | 0.361 | 2.38× | ok |
| bg/spectralnorm/1 | 0.203 | 0.476 | 2.34× | 0.751 | 3.70× | ok |
| box2d | 2.192 | 4.832 | 2.20× | 8.800 | 4.01× | ok |
| fmt | 0.705 | 1.646 | 2.33× | 3.371 | 4.78× | ok |
| hexxagon | 0.447 | 0.980 | 2.19× | 1.540 | 3.45× | ok |
| lambda | 0.074 | 0.215 | 2.91× | 0.283 | 3.82× | ok |
| minisat | 0.090 | 0.233 | 2.59× | 0.285 | 3.17× | ok |
| nlohmann-json | 0.593 | 1.502 | 2.53× | 2.577 | 4.35× | ok |
| pugixml | 0.343 | 0.923 | 2.69× | 1.406 | 4.10× | ok |
| pugixml-tests | 5.442 | 12.419 | 2.28× | 18.715 | 3.44× | ok |
| rapidjson | 0.170 | 0.383 | 2.25× | 0.539 | 3.17× | ok |
| re2 | 5.172 | 10.143 | 1.96× | 10.290 | 1.99× | ok |
| re2-test-re2 | 7.632 | 15.959 | 2.09× | 25.645 | 3.36× | ok |
| re2-test-search | 6.967 | 15.893 | 2.28× | 26.065 | 3.74× | ok |
| tramp3d-v4 | 0.627 | 3.715 | 5.93× | 2.642 | 4.21× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
