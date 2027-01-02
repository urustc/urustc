# Public benchmarks: Intel (GitHub)

Measured compiler: [`034885230`](https://github.com/urustc/urustc/commit/0348852301b82bcf248203ae0fa399e240973fb2) · [CI run](https://github.com/urustc/urustc/actions/runs/53267618561) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: INTEL(R) XEON(R) PLATINUM 8573C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.31× | 79 | 2.83× | 79 |
| Compile CPU, `-O0` | 3.16× | 79 | 3.03× | 79 |
| Compile CPU, `-O3` | 4.25× | 80 | 3.68× | 80 |
| Compile peak RSS, `-O0` | 1.38× | 81 | 2.11× | 81 |
| Compile peak RSS, `-O3` | 1.66× | 81 | 2.23× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 1.00× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.14× | 81 | 1.06× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.02× | 81 |
| Run instructions, `-O3` | 1.05× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.911 to 1.043; raw observations and block ratios are retained in the artifact.

## Slowest generated code, by run-time instructions

| Program | vs g++ |
| --- | ---: |
| tramp3d-v4 | 0.83× |
| bg/spectralnorm/1 | 0.83× |
| bg/nbody/1 | 0.84× |
| bg/mandelbrot/7 | 0.86× |
| bg/mandelbrot/9 | 0.87× |
| bg/mandelbrot/5 | 0.88× |
| bg/nbody/3 | 0.89× |
| bg/nbody/2 | 0.89× |
| CoyoteBench/fftbench | 0.90× |
| bg/mandelbrot/2 | 0.91× |

## Compile CPU times

Times are CPU seconds, excluding linking. Speed is reference time divided by cppgm time; higher is better. Every program is listed. Missing times show a dash. Ratios are omitted for failed programs or when either time is below 10 ms.

Compilation is measured once per compiler and level; the ABBA/BAAB repetitions apply to generated-program execution and self-built compiler speed.

### O0 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.090 | 0.333 | 3.70× | 0.254 | 2.82× | ok |
| Adobe-C++/loop_unroll | 0.067 | 0.721 | 10.76× | 0.224 | 3.34× | ok |
| Adobe-C++/simple_types_constant_folding | 0.069 | 0.844 | 12.23× | 0.265 | 3.84× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.060 | 0.610 | 10.17× | 0.290 | 4.83× | ok |
| Adobe-C++/stepanov_abstraction | 0.046 | 0.226 | 4.91× | 0.139 | 3.02× | ok |
| Adobe-C++/stepanov_vector | 0.098 | 0.364 | 3.71× | 0.301 | 3.07× | ok |
| Bullet | 5.723 | 22.425 | 3.92× | 20.785 | 3.63× | ok |
| CLAMR | 2.873 | 11.468 | 3.99× | 9.408 | 3.27× | ok |
| CoyoteBench/almabench | 0.036 | 0.098 | 2.72× | 0.101 | 2.81× | ok |
| CoyoteBench/fftbench | 0.124 | 0.339 | 2.73× | 0.366 | 2.95× | ok |
| CoyoteBench/huffbench | 0.036 | 0.095 | 2.64× | 0.098 | 2.72× | ok |
| CoyoteBench/lpbench | 0.033 | 0.081 | 2.45× | 0.114 | 3.45× | ok |
| DOE/HACCKernels | 0.152 | 0.374 | 2.46× | 0.403 | 2.65× | ok |
| DOE/HPCCG | 0.799 | 2.212 | 2.77× | 2.386 | 2.99× | ok |
| DOE/PENNANT | 1.839 | 5.282 | 2.87× | 4.760 | 2.59× | ok |
| DOE/miniFE | 0.756 | 2.393 | 3.17× | 2.356 | 3.12× | ok |
| Misc-C++-EH/spirit | 0.562 | 3.347 | 5.96× | 2.116 | 3.77× | ok |
| Misc-C++-Large/ray | 0.125 | 0.327 | 2.62× | 0.359 | 2.87× | ok |
| Misc-C++-Large/sphereflake | 0.113 | 0.266 | 2.35× | 0.347 | 3.07× | ok |
| Misc-C++/bigfib | 0.159 | 0.436 | 2.74× | 0.446 | 2.81× | ok |
| Misc-C++/oopack_v1p8 | 0.039 | 0.120 | 3.08× | 0.114 | 2.92× | ok |
| Misc-C++/stepanov_container | 0.205 | 0.725 | 3.54× | 0.665 | 3.24× | ok |
| Misc-C++/stepanov_v1p2 | 0.036 | 0.149 | 4.14× | 0.102 | 2.83× | ok |
| PAQ8p | 0.082 | 0.545 | 6.65× | 0.250 | 3.05× | ok |
| Prolangs-C++/life | 0.004 | 0.034 | — | 0.029 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.077 | 5.92× | 0.049 | 3.77× | ok |
| Prolangs-C++/primes | 0.006 | 0.026 | — | 0.029 | — | ok |
| Shootout-C++-EH/except | 0.085 | 0.187 | 2.20× | 0.277 | 3.26× | ok |
| Shootout-C++/ackermann | 0.086 | 0.208 | 2.42× | 0.286 | 3.33× | ok |
| Shootout-C++/ary3 | 0.095 | 0.252 | 2.65× | 0.261 | 2.75× | ok |
| Shootout-C++/fibo | 0.086 | 0.183 | 2.13× | 0.276 | 3.21× | ok |
| Shootout-C++/hash | 0.144 | 0.370 | 2.57× | 0.363 | 2.52× | ok |
| Shootout-C++/hash2 | 0.131 | 0.387 | 2.95× | 0.355 | 2.71× | ok |
| Shootout-C++/heapsort | 0.106 | 0.240 | 2.26× | 0.294 | 2.77× | ok |
| Shootout-C++/lists | 0.094 | 0.243 | 2.59× | 0.273 | 2.90× | ok |
| Shootout-C++/lists1 | 0.105 | 0.270 | 2.57× | 0.275 | 2.62× | ok |
| Shootout-C++/matrix | 0.093 | 0.194 | 2.09× | 0.270 | 2.90× | ok |
| Shootout-C++/methcall | 0.083 | 0.164 | 1.98× | 0.287 | 3.46× | ok |
| Shootout-C++/moments | 0.110 | 0.302 | 2.75× | 0.306 | 2.78× | ok |
| Shootout-C++/random | 0.100 | 0.211 | 2.11× | 0.285 | 2.85× | ok |
| Shootout-C++/sieve | 0.110 | 0.261 | 2.37× | 0.322 | 2.93× | ok |
| SmallPT | 0.035 | 0.107 | 3.06× | 0.098 | 2.80× | ok |
| Stanford/Bubblesort | 0.010 | 0.032 | 3.20× | 0.034 | 3.40× | ok |
| Stanford/FloatMM | 0.010 | 0.032 | 3.20× | 0.034 | 3.40× | ok |
| Stanford/Puzzle | 0.012 | 0.040 | 3.33× | 0.037 | 3.08× | ok |
| Stanford/Treesort | 0.010 | 0.033 | 3.30× | 0.036 | 3.60× | ok |
| bg/binarytrees/2 | 0.085 | 0.190 | 2.24× | 0.255 | 3.00× | ok |
| bg/fannkuchredux/3 | 0.038 | 0.088 | 2.32× | 0.096 | 2.53× | ok |
| bg/fasta/1 | 0.063 | 0.149 | 2.37× | 0.157 | 2.49× | ok |
| bg/fasta/2 | 0.061 | 0.143 | 2.34× | 0.155 | 2.54× | ok |
| bg/fasta/3 | 0.099 | 0.223 | 2.25× | 0.261 | 2.64× | ok |
| bg/fasta/4 | 0.091 | 0.191 | 2.10× | 0.231 | 2.54× | ok |
| bg/fasta/6 | 0.185 | 0.472 | 2.55× | 0.500 | 2.70× | ok |
| bg/mandelbrot/0 | 0.187 | 0.524 | 2.80× | 0.486 | 2.60× | ok |
| bg/mandelbrot/2 | 0.106 | 0.271 | 2.56× | 0.323 | 3.05× | ok |
| bg/mandelbrot/3 | 0.119 | 0.248 | 2.08× | 0.331 | 2.78× | ok |
| bg/mandelbrot/5 | 0.055 | 0.131 | 2.38× | 0.142 | 2.58× | ok |
| bg/mandelbrot/7 | 0.061 | 0.135 | 2.21× | 0.184 | 3.02× | ok |
| bg/mandelbrot/9 | 0.051 | 0.139 | 2.73× | 0.147 | 2.88× | ok |
| bg/nbody/1 | 0.033 | 0.123 | 3.73× | 0.122 | 3.70× | ok |
| bg/nbody/2 | 0.036 | 0.084 | 2.33× | 0.093 | 2.58× | ok |
| bg/nbody/3 | 0.033 | 0.086 | 2.61× | 0.092 | 2.79× | ok |
| bg/nbody/6 | 0.037 | 0.138 | 3.73× | 0.116 | 3.14× | ok |
| bg/pidigits/4 | 0.148 | 0.380 | 2.57× | 0.466 | 3.15× | ok |
| bg/pidigits/5 | 0.095 | 0.207 | 2.18× | 0.269 | 2.83× | ok |
| bg/revcomp/1 | 0.097 | 0.274 | 2.82× | 0.310 | 3.20× | ok |
| bg/revcomp/5 | 0.092 | 0.266 | 2.89× | 0.306 | 3.33× | ok |
| bg/spectralnorm/1 | 0.136 | 0.323 | 2.38× | 0.383 | 2.82× | ok |
| box2d | 1.690 | 5.508 | 3.26× | 3.845 | 2.28× | ok |
| fmt | 0.611 | 3.016 | 4.94× | 2.065 | 3.38× | ok |
| hexxagon | 0.310 | 0.823 | 2.65× | 0.962 | 3.10× | ok |
| lambda | 0.060 | 0.366 | 6.10× | 0.264 | 4.40× | ok |
| minisat | 0.077 | 0.356 | 4.62× | 0.257 | 3.34× | ok |
| nlohmann-json | 0.513 | 2.287 | 4.46× | 2.269 | 4.42× | ok |
| pugixml | 0.327 | 1.645 | 5.03× | 1.176 | 3.60× | ok |
| pugixml-tests | 4.329 | 17.905 | 4.14× | 14.659 | 3.39× | ok |
| rapidjson | 0.150 | 0.578 | 3.85× | 0.486 | 3.24× | ok |
| re2 | 3.516 | 13.373 | 3.80× | 7.878 | 2.24× | ok |
| re2-test-re2 | 5.623 | 18.942 | 3.37× | 17.605 | 3.13× | ok |
| re2-test-search | 5.586 | 16.956 | 3.04× | 17.078 | 3.06× | ok |
| tramp3d-v4 | 1.253 | 6.831 | 5.45× | 3.026 | 2.42× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.149 | 1.080 | 7.25× | 0.610 | 4.09× | ok |
| Adobe-C++/loop_unroll | 0.657 | 6.706 | 10.21× | 5.373 | 8.18× | ok |
| Adobe-C++/simple_types_constant_folding | 0.350 | 3.690 | 10.54× | 2.815 | 8.04× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.351 | 2.804 | 7.99× | 2.305 | 6.57× | ok |
| Adobe-C++/stepanov_abstraction | 0.144 | 1.210 | 8.40× | 0.550 | 3.82× | ok |
| Adobe-C++/stepanov_vector | 0.156 | 1.786 | 11.45× | 0.816 | 5.23× | ok |
| Bullet | 8.506 | 44.637 | 5.25× | 35.143 | 4.13× | ok |
| CLAMR | 5.438 | 29.272 | 5.38× | 22.150 | 4.07× | ok |
| CoyoteBench/almabench | 0.040 | 0.211 | 5.27× | 0.149 | 3.73× | ok |
| CoyoteBench/fftbench | 0.148 | 0.542 | 3.66× | 0.495 | 3.34× | ok |
| CoyoteBench/huffbench | 0.053 | 0.257 | 4.85× | 0.163 | 3.08× | ok |
| CoyoteBench/lpbench | 0.050 | 0.201 | 4.02× | 0.261 | 5.22× | ok |
| DOE/HACCKernels | 0.153 | 0.534 | 3.49× | 0.562 | 3.67× | ok |
| DOE/HPCCG | 0.891 | 3.220 | 3.61× | 2.755 | 3.09× | ok |
| DOE/PENNANT | 2.268 | 8.394 | 3.70× | 6.775 | 2.99× | ok |
| DOE/miniFE | 1.059 | 4.916 | 4.64× | 3.931 | 3.71× | ok |
| Misc-C++-EH/spirit | 0.872 | 4.654 | 5.34× | 3.980 | 4.56× | ok |
| Misc-C++-Large/ray | 0.135 | 0.559 | 4.14× | 0.420 | 3.11× | ok |
| Misc-C++-Large/sphereflake | 0.122 | 0.917 | 7.52× | 0.506 | 4.15× | ok |
| Misc-C++/bigfib | 0.197 | 0.705 | 3.58× | 0.613 | 3.11× | ok |
| Misc-C++/oopack_v1p8 | 0.051 | 0.233 | 4.57× | 0.216 | 4.24× | ok |
| Misc-C++/stepanov_container | 0.279 | 1.152 | 4.13× | 1.169 | 4.19× | ok |
| Misc-C++/stepanov_v1p2 | 0.053 | 0.257 | 4.85× | 0.218 | 4.11× | ok |
| PAQ8p | 0.409 | 4.613 | 11.28× | 1.881 | 4.60× | ok |
| Prolangs-C++/life | 0.011 | 0.113 | 10.27× | 0.080 | 7.27× | ok |
| Prolangs-C++/ocean | 0.028 | 0.235 | 8.39× | 0.131 | 4.68× | ok |
| Prolangs-C++/primes | 0.009 | 0.044 | — | 0.041 | — | ok |
| Shootout-C++-EH/except | 0.092 | 0.222 | 2.41× | 0.302 | 3.28× | ok |
| Shootout-C++/ackermann | 0.092 | 0.241 | 2.62× | 0.294 | 3.20× | ok |
| Shootout-C++/ary3 | 0.093 | 0.278 | 2.99× | 0.310 | 3.33× | ok |
| Shootout-C++/fibo | 0.094 | 0.233 | 2.48× | 0.289 | 3.07× | ok |
| Shootout-C++/hash | 0.148 | 0.497 | 3.36× | 0.474 | 3.20× | ok |
| Shootout-C++/hash2 | 0.149 | 0.552 | 3.70× | 0.508 | 3.41× | ok |
| Shootout-C++/heapsort | 0.126 | 0.287 | 2.28× | 0.321 | 2.55× | ok |
| Shootout-C++/lists | 0.118 | 0.280 | 2.37× | 0.313 | 2.65× | ok |
| Shootout-C++/lists1 | 0.121 | 0.324 | 2.68× | 0.334 | 2.76× | ok |
| Shootout-C++/matrix | 0.100 | 0.257 | 2.57× | 0.320 | 3.20× | ok |
| Shootout-C++/methcall | 0.091 | 0.219 | 2.41× | 0.266 | 2.92× | ok |
| Shootout-C++/moments | 0.126 | 0.380 | 3.02× | 0.376 | 2.98× | ok |
| Shootout-C++/random | 0.115 | 0.241 | 2.10× | 0.297 | 2.58× | ok |
| Shootout-C++/sieve | 0.118 | 0.343 | 2.91× | 0.350 | 2.97× | ok |
| SmallPT | 0.048 | 0.345 | 7.19× | 0.196 | 4.08× | ok |
| Stanford/Bubblesort | 0.013 | 0.064 | 4.92× | 0.055 | 4.23× | ok |
| Stanford/FloatMM | 0.018 | 0.073 | 4.06× | 0.086 | 4.78× | ok |
| Stanford/Puzzle | 0.026 | 0.147 | 5.65× | 0.143 | 5.50× | ok |
| Stanford/Treesort | 0.017 | 0.102 | 6.00× | 0.060 | 3.53× | ok |
| bg/binarytrees/2 | 0.089 | 0.502 | 5.64× | 0.274 | 3.08× | ok |
| bg/fannkuchredux/3 | 0.045 | 0.147 | 3.27× | 0.132 | 2.93× | ok |
| bg/fasta/1 | 0.071 | 0.195 | 2.75× | 0.206 | 2.90× | ok |
| bg/fasta/2 | 0.080 | 0.195 | 2.44× | 0.204 | 2.55× | ok |
| bg/fasta/3 | 0.105 | 0.289 | 2.75× | 0.309 | 2.94× | ok |
| bg/fasta/4 | 0.096 | 0.229 | 2.39× | 0.264 | 2.75× | ok |
| bg/fasta/6 | 0.214 | 0.547 | 2.56× | 0.611 | 2.86× | ok |
| bg/mandelbrot/0 | 0.214 | 0.787 | 3.68× | 0.709 | 3.31× | ok |
| bg/mandelbrot/2 | 0.129 | 0.365 | 2.83× | 0.375 | 2.91× | ok |
| bg/mandelbrot/3 | 0.124 | 0.287 | 2.31× | 0.356 | 2.87× | ok |
| bg/mandelbrot/5 | 0.067 | 0.191 | 2.85× | 0.179 | 2.67× | ok |
| bg/mandelbrot/7 | 0.066 | 0.237 | 3.59× | 0.218 | 3.30× | ok |
| bg/mandelbrot/9 | 0.060 | 0.213 | 3.55× | 0.214 | 3.57× | ok |
| bg/nbody/1 | 0.043 | 0.193 | 4.49× | 0.206 | 4.79× | ok |
| bg/nbody/2 | 0.045 | 0.163 | 3.62× | 0.155 | 3.44× | ok |
| bg/nbody/3 | 0.039 | 0.153 | 3.92× | 0.128 | 3.28× | ok |
| bg/nbody/6 | 0.047 | 0.206 | 4.38× | 0.228 | 4.85× | ok |
| bg/pidigits/4 | 0.151 | 0.417 | 2.76× | 0.503 | 3.33× | ok |
| bg/pidigits/5 | 0.097 | 0.248 | 2.56× | 0.282 | 2.91× | ok |
| bg/revcomp/1 | 0.126 | 0.329 | 2.61× | 0.379 | 3.01× | ok |
| bg/revcomp/5 | 0.105 | 0.276 | 2.63× | 0.350 | 3.33× | ok |
| bg/spectralnorm/1 | 0.153 | 0.445 | 2.91× | 0.493 | 3.22× | ok |
| box2d | 2.198 | 9.293 | 4.23× | 7.429 | 3.38× | ok |
| fmt | 1.138 | 6.425 | 5.65× | 4.480 | 3.94× | ok |
| hexxagon | 0.363 | 1.284 | 3.54× | 1.228 | 3.38× | ok |
| lambda | 0.155 | 1.371 | 8.85× | 0.689 | 4.45× | ok |
| minisat | 0.182 | 1.204 | 6.62× | 0.745 | 4.09× | ok |
| nlohmann-json | 0.940 | 4.136 | 4.40× | 3.641 | 3.87× | ok |
| pugixml | 0.877 | 6.619 | 7.55× | 4.535 | 5.17× | ok |
| pugixml-tests | 6.153 | 42.142 | 6.85× | 30.357 | 4.93× | ok |
| rapidjson | 0.258 | 1.487 | 5.76× | 0.843 | 3.27× | ok |
| re2 | 3.694 | 22.257 | 6.03× | 12.061 | 3.27× | ok |
| re2-test-re2 | 7.167 | 32.824 | 4.58× | 27.705 | 3.87× | ok |
| re2-test-search | 6.971 | 29.734 | 4.27× | 26.189 | 3.76× | ok |
| tramp3d-v4 | 2.849 | 28.048 | 9.84× | 16.534 | 5.80× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.082 | 0.176 | 2.15× | 0.236 | 2.88× | ok |
| Adobe-C++/loop_unroll | 0.046 | 0.134 | 2.91× | 0.127 | 2.76× | ok |
| Adobe-C++/simple_types_constant_folding | 0.047 | 0.132 | 2.81× | 0.135 | 2.87× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.046 | 0.120 | 2.61× | 0.150 | 3.26× | ok |
| Adobe-C++/stepanov_abstraction | 0.038 | 0.092 | 2.42× | 0.113 | 2.97× | ok |
| Adobe-C++/stepanov_vector | 0.089 | 0.167 | 1.88× | 0.250 | 2.81× | ok |
| Bullet | 5.537 | 14.215 | 2.57× | 16.749 | 3.02× | ok |
| CLAMR | 2.518 | 6.405 | 2.54× | 7.565 | 3.00× | ok |
| CoyoteBench/almabench | 0.036 | 0.082 | 2.28× | 0.096 | 2.67× | ok |
| CoyoteBench/fftbench | 0.120 | 0.296 | 2.47× | 0.337 | 2.81× | ok |
| CoyoteBench/huffbench | 0.034 | 0.082 | 2.41× | 0.096 | 2.82× | ok |
| CoyoteBench/lpbench | 0.032 | 0.066 | 2.06× | 0.102 | 3.19× | ok |
| DOE/HACCKernels | 0.149 | 0.340 | 2.28× | 0.365 | 2.45× | ok |
| DOE/HPCCG | 0.773 | 1.762 | 2.28× | 2.213 | 2.86× | ok |
| DOE/PENNANT | 1.844 | 4.019 | 2.18× | 4.725 | 2.56× | ok |
| DOE/miniFE | 0.695 | 1.559 | 2.24× | 2.002 | 2.88× | ok |
| Misc-C++-EH/spirit | 0.394 | 1.173 | 2.98× | 1.319 | 3.35× | ok |
| Misc-C++-Large/ray | 0.121 | 0.264 | 2.18× | 0.324 | 2.68× | ok |
| Misc-C++-Large/sphereflake | 0.110 | 0.233 | 2.12× | 0.361 | 3.28× | ok |
| Misc-C++/bigfib | 0.146 | 0.292 | 2.00× | 0.392 | 2.68× | ok |
| Misc-C++/oopack_v1p8 | 0.038 | 0.084 | 2.21× | 0.105 | 2.76× | ok |
| Misc-C++/stepanov_container | 0.183 | 0.424 | 2.32× | 0.548 | 2.99× | ok |
| Misc-C++/stepanov_v1p2 | 0.034 | 0.079 | 2.32× | 0.087 | 2.56× | ok |
| PAQ8p | 0.055 | 0.154 | 2.80× | 0.145 | 2.64× | ok |
| Prolangs-C++/life | 0.003 | 0.010 | — | 0.022 | — | ok |
| Prolangs-C++/ocean | 0.010 | 0.028 | 2.80× | 0.033 | 3.30× | ok |
| Prolangs-C++/primes | 0.007 | 0.019 | — | 0.027 | — | ok |
| Shootout-C++-EH/except | 0.085 | 0.183 | 2.15× | 0.265 | 3.12× | ok |
| Shootout-C++/ackermann | 0.085 | 0.203 | 2.39× | 0.270 | 3.18× | ok |
| Shootout-C++/ary3 | 0.091 | 0.232 | 2.55× | 0.244 | 2.68× | ok |
| Shootout-C++/fibo | 0.087 | 0.206 | 2.37× | 0.273 | 3.14× | ok |
| Shootout-C++/hash | 0.135 | 0.283 | 2.10× | 0.325 | 2.41× | ok |
| Shootout-C++/hash2 | 0.127 | 0.254 | 2.00× | 0.312 | 2.46× | ok |
| Shootout-C++/heapsort | 0.108 | 0.240 | 2.22× | 0.281 | 2.60× | ok |
| Shootout-C++/lists | 0.093 | 0.205 | 2.20× | 0.249 | 2.68× | ok |
| Shootout-C++/lists1 | 0.103 | 0.224 | 2.17× | 0.253 | 2.46× | ok |
| Shootout-C++/matrix | 0.091 | 0.192 | 2.11× | 0.252 | 2.77× | ok |
| Shootout-C++/methcall | 0.085 | 0.162 | 1.91× | 0.238 | 2.80× | ok |
| Shootout-C++/moments | 0.106 | 0.248 | 2.34× | 0.280 | 2.64× | ok |
| Shootout-C++/random | 0.104 | 0.212 | 2.04× | 0.281 | 2.70× | ok |
| Shootout-C++/sieve | 0.106 | 0.215 | 2.03× | 0.290 | 2.74× | ok |
| SmallPT | 0.033 | 0.071 | 2.15× | 0.089 | 2.70× | ok |
| Stanford/Bubblesort | 0.011 | 0.028 | 2.55× | 0.035 | 3.18× | ok |
| Stanford/FloatMM | 0.011 | 0.028 | 2.55× | 0.034 | 3.09× | ok |
| Stanford/Puzzle | 0.012 | 0.028 | 2.33× | 0.037 | 3.08× | ok |
| Stanford/Treesort | 0.011 | 0.027 | 2.45× | 0.035 | 3.18× | ok |
| bg/binarytrees/2 | 0.086 | 0.188 | 2.19× | 0.238 | 2.77× | ok |
| bg/fannkuchredux/3 | 0.038 | 0.074 | 1.95× | 0.092 | 2.42× | ok |
| bg/fasta/1 | 0.060 | 0.120 | 2.00× | 0.143 | 2.38× | ok |
| bg/fasta/2 | 0.059 | 0.113 | 1.92× | 0.139 | 2.36× | ok |
| bg/fasta/3 | 0.101 | 0.211 | 2.09× | 0.253 | 2.50× | ok |
| bg/fasta/4 | 0.090 | 0.183 | 2.03× | 0.224 | 2.49× | ok |
| bg/fasta/6 | 0.169 | 0.345 | 2.04× | 0.431 | 2.55× | ok |
| bg/mandelbrot/0 | 0.178 | 0.360 | 2.02× | 0.430 | 2.42× | ok |
| bg/mandelbrot/2 | 0.103 | 0.266 | 2.58× | 0.294 | 2.85× | ok |
| bg/mandelbrot/3 | 0.118 | 0.250 | 2.12× | 0.315 | 2.67× | ok |
| bg/mandelbrot/5 | 0.051 | 0.106 | 2.08× | 0.131 | 2.57× | ok |
| bg/mandelbrot/7 | 0.054 | 0.100 | 1.85× | 0.142 | 2.63× | ok |
| bg/mandelbrot/9 | 0.047 | 0.106 | 2.26× | 0.151 | 3.21× | ok |
| bg/nbody/1 | 0.031 | 0.075 | 2.42× | 0.095 | 3.06× | ok |
| bg/nbody/2 | 0.035 | 0.071 | 2.03× | 0.088 | 2.51× | ok |
| bg/nbody/3 | 0.031 | 0.073 | 2.35× | 0.087 | 2.81× | ok |
| bg/nbody/6 | 0.034 | 0.079 | 2.32× | 0.089 | 2.62× | ok |
| bg/pidigits/4 | 0.143 | 0.348 | 2.43× | 0.421 | 2.94× | ok |
| bg/pidigits/5 | 0.094 | 0.205 | 2.18× | 0.250 | 2.66× | ok |
| bg/revcomp/1 | 0.094 | 0.197 | 2.10× | 0.285 | 3.03× | ok |
| bg/revcomp/5 | 0.087 | 0.198 | 2.28× | 0.278 | 3.20× | ok |
| bg/spectralnorm/1 | 0.138 | 0.276 | 2.00× | 0.414 | 3.00× | ok |
| box2d | 1.722 | 3.671 | 2.13× | 3.265 | 1.90× | ok |
| fmt | 0.528 | 1.315 | 2.49× | 1.654 | 3.13× | ok |
| hexxagon | 0.310 | 0.733 | 2.36× | 0.921 | 2.97× | ok |
| lambda | 0.049 | 0.155 | 3.16× | 0.191 | 3.90× | ok |
| minisat | 0.066 | 0.157 | 2.38× | 0.187 | 2.83× | ok |
| nlohmann-json | 0.395 | 1.021 | 2.58× | 1.684 | 4.26× | ok |
| pugixml | 0.249 | 0.583 | 2.34× | 0.857 | 3.44× | ok |
| pugixml-tests | 3.631 | 9.092 | 2.50× | 11.171 | 3.08× | ok |
| rapidjson | 0.117 | 0.306 | 2.62× | 0.372 | 3.18× | ok |
| re2 | 3.240 | 8.296 | 2.56× | 6.749 | 2.08× | ok |
| re2-test-re2 | 5.075 | 12.299 | 2.42× | 14.964 | 2.95× | ok |
| re2-test-search | 5.016 | 12.045 | 2.40× | 15.170 | 3.02× | ok |
| tramp3d-v4 | 0.500 | 2.325 | 4.65× | 1.764 | 3.53× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
