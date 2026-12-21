# Public benchmarks: AMD EPYC

Measured compiler: [`42e918bae`](https://github.com/urustc/urustc/commit/42e918baec98e52dd1c54dca7a403805d4b6403a) · [CI run](https://github.com/urustc/urustc/actions/runs/50920364835) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: AMD EPYC 9V74 80-Core Processor.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.18× | 79 | 2.86× | 79 |
| Compile CPU, `-O0` | 2.92× | 79 | 3.05× | 79 |
| Compile CPU, `-O3` | 4.06× | 80 | 3.67× | 80 |
| Compile peak RSS, `-O0` | 1.45× | 81 | 2.33× | 81 |
| Compile peak RSS, `-O3` | 1.71× | 81 | 2.44× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.21× | 81 | 1.24× | 81 |
| Run CPU, `-O3` | 1.02× | 80 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.954 to 1.042; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.093 | 0.301 | 3.24× | 0.239 | 2.57× | ok |
| Adobe-C++/loop_unroll | 0.085 | 0.612 | 7.20× | 0.250 | 2.94× | ok |
| Adobe-C++/simple_types_constant_folding | 0.071 | 0.721 | 10.15× | 0.299 | 4.21× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.065 | 0.515 | 7.92× | 0.242 | 3.72× | ok |
| Adobe-C++/stepanov_abstraction | 0.053 | 0.226 | 4.26× | 0.145 | 2.74× | ok |
| Adobe-C++/stepanov_vector | 0.089 | 0.347 | 3.90× | 0.295 | 3.31× | ok |
| Bullet | 7.056 | 21.164 | 3.00× | 20.131 | 2.85× | ok |
| CLAMR | 3.172 | 11.117 | 3.50× | 9.273 | 2.92× | ok |
| CoyoteBench/almabench | 0.036 | 0.088 | 2.44× | 0.106 | 2.94× | ok |
| CoyoteBench/fftbench | 0.134 | 0.299 | 2.23× | 0.412 | 3.07× | ok |
| CoyoteBench/huffbench | 0.044 | 0.096 | 2.18× | 0.114 | 2.59× | ok |
| CoyoteBench/lpbench | 0.045 | 0.099 | 2.20× | 0.093 | 2.07× | ok |
| DOE/HACCKernels | 0.136 | 0.314 | 2.31× | 0.398 | 2.93× | ok |
| DOE/HPCCG | 0.825 | 1.911 | 2.32× | 3.183 | 3.86× | ok |
| DOE/PENNANT | 1.813 | 4.660 | 2.57× | 5.079 | 2.80× | ok |
| DOE/miniFE | 0.832 | 2.353 | 2.83× | 2.722 | 3.27× | ok |
| Misc-C++-EH/spirit | 0.625 | 3.332 | 5.33× | 2.115 | 3.38× | ok |
| Misc-C++-Large/ray | 0.156 | 0.338 | 2.17× | 0.375 | 2.40× | ok |
| Misc-C++-Large/sphereflake | 0.132 | 0.260 | 1.97× | 0.361 | 2.73× | ok |
| Misc-C++/bigfib | 0.138 | 0.472 | 3.42× | 0.445 | 3.22× | ok |
| Misc-C++/oopack_v1p8 | 0.041 | 0.107 | 2.61× | 0.124 | 3.02× | ok |
| Misc-C++/stepanov_container | 0.195 | 0.650 | 3.33× | 0.722 | 3.70× | ok |
| Misc-C++/stepanov_v1p2 | 0.039 | 0.131 | 3.36× | 0.106 | 2.72× | ok |
| PAQ8p | 0.084 | 0.531 | 6.32× | 0.288 | 3.43× | ok |
| Prolangs-C++/life | 0.004 | 0.037 | — | 0.038 | — | ok |
| Prolangs-C++/ocean | 0.013 | 0.083 | 6.38× | 0.057 | 4.38× | ok |
| Prolangs-C++/primes | 0.007 | 0.030 | — | 0.034 | — | ok |
| Shootout-C++-EH/except | 0.091 | 0.229 | 2.52× | 0.260 | 2.86× | ok |
| Shootout-C++/ackermann | 0.092 | 0.215 | 2.34× | 0.271 | 2.95× | ok |
| Shootout-C++/ary3 | 0.121 | 0.237 | 1.96× | 0.313 | 2.59× | ok |
| Shootout-C++/fibo | 0.093 | 0.196 | 2.11× | 0.267 | 2.87× | ok |
| Shootout-C++/hash | 0.130 | 0.343 | 2.64× | 0.382 | 2.94× | ok |
| Shootout-C++/hash2 | 0.151 | 0.384 | 2.54× | 0.404 | 2.68× | ok |
| Shootout-C++/heapsort | 0.107 | 0.225 | 2.10× | 0.312 | 2.92× | ok |
| Shootout-C++/lists | 0.103 | 0.271 | 2.63× | 0.312 | 3.03× | ok |
| Shootout-C++/lists1 | 0.119 | 0.280 | 2.35× | 0.336 | 2.82× | ok |
| Shootout-C++/matrix | 0.088 | 0.197 | 2.24× | 0.252 | 2.86× | ok |
| Shootout-C++/methcall | 0.090 | 0.197 | 2.19× | 0.261 | 2.90× | ok |
| Shootout-C++/moments | 0.124 | 0.301 | 2.43× | 0.336 | 2.71× | ok |
| Shootout-C++/random | 0.106 | 0.227 | 2.14× | 0.288 | 2.72× | ok |
| Shootout-C++/sieve | 0.118 | 0.280 | 2.37× | 0.325 | 2.75× | ok |
| SmallPT | 0.036 | 0.107 | 2.97× | 0.119 | 3.31× | ok |
| Stanford/Bubblesort | 0.011 | 0.035 | 3.18× | 0.039 | 3.55× | ok |
| Stanford/FloatMM | 0.011 | 0.035 | 3.18× | 0.043 | 3.91× | ok |
| Stanford/Puzzle | 0.012 | 0.044 | 3.67× | 0.046 | 3.83× | ok |
| Stanford/Treesort | 0.012 | 0.038 | 3.17× | 0.041 | 3.42× | ok |
| bg/binarytrees/2 | 0.084 | 0.200 | 2.38× | 0.270 | 3.21× | ok |
| bg/fannkuchredux/3 | 0.043 | 0.087 | 2.02× | 0.105 | 2.44× | ok |
| bg/fasta/1 | 0.067 | 0.149 | 2.22× | 0.173 | 2.58× | ok |
| bg/fasta/2 | 0.068 | 0.147 | 2.16× | 0.175 | 2.57× | ok |
| bg/fasta/3 | 0.103 | 0.225 | 2.18× | 0.294 | 2.85× | ok |
| bg/fasta/4 | 0.097 | 0.180 | 1.86× | 0.244 | 2.52× | ok |
| bg/fasta/6 | 0.192 | 0.453 | 2.36× | 0.533 | 2.78× | ok |
| bg/mandelbrot/0 | 0.192 | 0.532 | 2.77× | 0.598 | 3.11× | ok |
| bg/mandelbrot/2 | 0.115 | 0.276 | 2.40× | 0.316 | 2.75× | ok |
| bg/mandelbrot/3 | 0.121 | 0.249 | 2.06× | 0.376 | 3.11× | ok |
| bg/mandelbrot/5 | 0.057 | 0.130 | 2.28× | 0.151 | 2.65× | ok |
| bg/mandelbrot/7 | 0.059 | 0.131 | 2.22× | 0.163 | 2.76× | ok |
| bg/mandelbrot/9 | 0.058 | 0.156 | 2.69× | 0.155 | 2.67× | ok |
| bg/nbody/1 | 0.036 | 0.120 | 3.33× | 0.117 | 3.25× | ok |
| bg/nbody/2 | 0.033 | 0.082 | 2.48× | 0.090 | 2.73× | ok |
| bg/nbody/3 | 0.035 | 0.083 | 2.37× | 0.097 | 2.77× | ok |
| bg/nbody/6 | 0.038 | 0.114 | 3.00× | 0.125 | 3.29× | ok |
| bg/pidigits/4 | 0.147 | 0.345 | 2.35× | 0.441 | 3.00× | ok |
| bg/pidigits/5 | 0.092 | 0.189 | 2.05× | 0.345 | 3.75× | ok |
| bg/revcomp/1 | 0.102 | 0.249 | 2.44× | 0.367 | 3.60× | ok |
| bg/revcomp/5 | 0.091 | 0.220 | 2.42× | 0.277 | 3.04× | ok |
| bg/spectralnorm/1 | 0.138 | 0.302 | 2.19× | 0.395 | 2.86× | ok |
| box2d | 1.830 | 5.132 | 2.80× | 7.108 | 3.88× | ok |
| fmt | 0.664 | 2.602 | 3.92× | 2.634 | 3.97× | ok |
| hexxagon | 0.322 | 0.821 | 2.55× | 0.917 | 2.85× | ok |
| lambda | 0.071 | 0.342 | 4.82× | 0.262 | 3.69× | ok |
| minisat | 0.083 | 0.347 | 4.18× | 0.284 | 3.42× | ok |
| nlohmann-json | 0.487 | 2.111 | 4.33× | 1.868 | 3.84× | ok |
| pugixml | 0.331 | 1.328 | 4.01× | 1.183 | 3.57× | ok |
| pugixml-tests | 4.652 | 17.092 | 3.67× | 15.776 | 3.39× | ok |
| rapidjson | 0.155 | 0.525 | 3.39× | 0.497 | 3.21× | ok |
| re2 | 4.459 | 12.561 | 2.82× | 8.655 | 1.94× | ok |
| re2-test-re2 | 6.061 | 18.615 | 3.07× | 20.029 | 3.30× | ok |
| re2-test-search | 5.890 | 16.150 | 2.74× | 19.220 | 3.26× | ok |
| tramp3d-v4 | 0.929 | 10.147 | 10.92× | 3.287 | 3.54× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.147 | 1.025 | 6.97× | 0.530 | 3.61× | ok |
| Adobe-C++/loop_unroll | 0.594 | 6.222 | 10.47× | 5.022 | 8.45× | ok |
| Adobe-C++/simple_types_constant_folding | 0.296 | 3.201 | 10.81× | 2.569 | 8.68× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.239 | 2.587 | 10.82× | 2.142 | 8.96× | ok |
| Adobe-C++/stepanov_abstraction | 0.130 | 1.244 | 9.57× | 0.683 | 5.25× | ok |
| Adobe-C++/stepanov_vector | 0.155 | 1.597 | 10.30× | 0.629 | 4.06× | ok |
| Bullet | 8.070 | 42.534 | 5.27× | 33.424 | 4.14× | ok |
| CLAMR | 5.096 | 27.089 | 5.32× | 22.772 | 4.47× | ok |
| CoyoteBench/almabench | 0.042 | 0.180 | 4.29× | 0.162 | 3.86× | ok |
| CoyoteBench/fftbench | 0.153 | 0.481 | 3.14× | 0.656 | 4.29× | ok |
| CoyoteBench/huffbench | 0.046 | 0.255 | 5.54× | 0.152 | 3.30× | ok |
| CoyoteBench/lpbench | 0.055 | 0.232 | 4.22× | 0.213 | 3.87× | ok |
| DOE/HACCKernels | 0.154 | 0.444 | 2.88× | 0.459 | 2.98× | ok |
| DOE/HPCCG | 1.027 | 2.941 | 2.86× | 2.991 | 2.91× | ok |
| DOE/PENNANT | 2.229 | 7.150 | 3.21× | 6.634 | 2.98× | ok |
| DOE/miniFE | 1.093 | 4.938 | 4.52× | 4.025 | 3.68× | ok |
| Misc-C++-EH/spirit | 0.872 | 4.012 | 4.60× | 3.969 | 4.55× | ok |
| Misc-C++-Large/ray | 0.140 | 0.572 | 4.09× | 0.572 | 4.09× | ok |
| Misc-C++-Large/sphereflake | 0.139 | 0.936 | 6.73× | 0.446 | 3.21× | ok |
| Misc-C++/bigfib | 0.169 | 0.632 | 3.74× | 0.581 | 3.44× | ok |
| Misc-C++/oopack_v1p8 | 0.054 | 0.219 | 4.06× | 0.179 | 3.31× | ok |
| Misc-C++/stepanov_container | 0.321 | 0.997 | 3.11× | 1.083 | 3.37× | ok |
| Misc-C++/stepanov_v1p2 | 0.046 | 0.275 | 5.98× | 0.214 | 4.65× | ok |
| PAQ8p | 0.367 | 4.379 | 11.93× | 1.952 | 5.32× | ok |
| Prolangs-C++/life | 0.011 | 0.116 | 10.55× | 0.084 | 7.64× | ok |
| Prolangs-C++/ocean | 0.025 | 0.235 | 9.40× | 0.128 | 5.12× | ok |
| Prolangs-C++/primes | 0.009 | 0.040 | — | 0.040 | — | ok |
| Shootout-C++-EH/except | 0.092 | 0.267 | 2.90× | 0.276 | 3.00× | ok |
| Shootout-C++/ackermann | 0.098 | 0.267 | 2.72× | 0.302 | 3.08× | ok |
| Shootout-C++/ary3 | 0.113 | 0.334 | 2.96× | 0.336 | 2.97× | ok |
| Shootout-C++/fibo | 0.112 | 0.240 | 2.14× | 0.290 | 2.59× | ok |
| Shootout-C++/hash | 0.150 | 0.455 | 3.03× | 0.494 | 3.29× | ok |
| Shootout-C++/hash2 | 0.158 | 0.496 | 3.14× | 0.558 | 3.53× | ok |
| Shootout-C++/heapsort | 0.110 | 0.267 | 2.43× | 0.325 | 2.95× | ok |
| Shootout-C++/lists | 0.105 | 0.289 | 2.75× | 0.327 | 3.11× | ok |
| Shootout-C++/lists1 | 0.126 | 0.333 | 2.64× | 0.374 | 2.97× | ok |
| Shootout-C++/matrix | 0.096 | 0.248 | 2.58× | 0.360 | 3.75× | ok |
| Shootout-C++/methcall | 0.092 | 0.229 | 2.49× | 0.316 | 3.43× | ok |
| Shootout-C++/moments | 0.136 | 0.361 | 2.65× | 0.402 | 2.96× | ok |
| Shootout-C++/random | 0.106 | 0.240 | 2.26× | 0.288 | 2.72× | ok |
| Shootout-C++/sieve | 0.144 | 0.301 | 2.09× | 0.362 | 2.51× | ok |
| SmallPT | 0.047 | 0.338 | 7.19× | 0.181 | 3.85× | ok |
| Stanford/Bubblesort | 0.014 | 0.064 | 4.57× | 0.058 | 4.14× | ok |
| Stanford/FloatMM | 0.016 | 0.071 | 4.44× | 0.078 | 4.88× | ok |
| Stanford/Puzzle | 0.023 | 0.143 | 6.22× | 0.140 | 6.09× | ok |
| Stanford/Treesort | 0.018 | 0.099 | 5.50× | 0.064 | 3.56× | ok |
| bg/binarytrees/2 | 0.093 | 0.480 | 5.16× | 0.289 | 3.11× | ok |
| bg/fannkuchredux/3 | 0.047 | 0.138 | 2.94× | 0.137 | 2.91× | ok |
| bg/fasta/1 | 0.073 | 0.200 | 2.74× | 0.206 | 2.82× | ok |
| bg/fasta/2 | 0.074 | 0.189 | 2.55× | 0.205 | 2.77× | ok |
| bg/fasta/3 | 0.109 | 0.276 | 2.53× | 0.331 | 3.04× | ok |
| bg/fasta/4 | 0.098 | 0.218 | 2.22× | 0.299 | 3.05× | ok |
| bg/fasta/6 | 0.194 | 0.514 | 2.65× | 0.616 | 3.18× | ok |
| bg/mandelbrot/0 | 0.219 | 0.772 | 3.53× | 0.783 | 3.58× | ok |
| bg/mandelbrot/2 | 0.141 | 0.312 | 2.21× | 0.333 | 2.36× | ok |
| bg/mandelbrot/3 | 0.121 | 0.281 | 2.32× | 0.350 | 2.89× | ok |
| bg/mandelbrot/5 | 0.059 | 0.166 | 2.81× | 0.180 | 3.05× | ok |
| bg/mandelbrot/7 | 0.064 | 0.203 | 3.17× | 0.205 | 3.20× | ok |
| bg/mandelbrot/9 | 0.062 | 0.197 | 3.18× | 0.190 | 3.06× | ok |
| bg/nbody/1 | 0.045 | 0.186 | 4.13× | 0.187 | 4.16× | ok |
| bg/nbody/2 | 0.042 | 0.147 | 3.50× | 0.137 | 3.26× | ok |
| bg/nbody/3 | 0.041 | 0.147 | 3.59× | 0.121 | 2.95× | ok |
| bg/nbody/6 | 0.045 | 0.198 | 4.40× | 0.203 | 4.51× | ok |
| bg/pidigits/4 | 0.147 | 0.379 | 2.58× | 0.496 | 3.37× | ok |
| bg/pidigits/5 | 0.093 | 0.249 | 2.68× | 0.292 | 3.14× | ok |
| bg/revcomp/1 | 0.107 | 0.282 | 2.64× | 0.385 | 3.60× | ok |
| bg/revcomp/5 | 0.110 | 0.259 | 2.35× | 0.315 | 2.86× | ok |
| bg/spectralnorm/1 | 0.151 | 0.409 | 2.71× | 0.452 | 2.99× | ok |
| box2d | 2.352 | 8.968 | 3.81× | 9.203 | 3.91× | ok |
| fmt | 1.154 | 6.073 | 5.26× | 4.676 | 4.05× | ok |
| hexxagon | 0.392 | 1.260 | 3.21× | 1.199 | 3.06× | ok |
| lambda | 0.131 | 1.315 | 10.04× | 0.597 | 4.56× | ok |
| minisat | 0.180 | 1.180 | 6.56× | 0.808 | 4.49× | ok |
| nlohmann-json | 0.963 | 3.400 | 3.53× | 3.907 | 4.06× | ok |
| pugixml | 0.846 | 5.497 | 6.50× | 4.544 | 5.37× | ok |
| pugixml-tests | 6.944 | 41.000 | 5.90× | 29.019 | 4.18× | ok |
| rapidjson | 0.268 | 1.401 | 5.23× | 0.572 | 2.13× | ok |
| re2 | 4.003 | 20.402 | 5.10× | 12.035 | 3.01× | ok |
| re2-test-re2 | 7.633 | 31.536 | 4.13× | 28.116 | 3.68× | ok |
| re2-test-search | 7.231 | 27.982 | 3.87× | 21.796 | 3.01× | ok |
| tramp3d-v4 | 2.723 | 19.707 | 7.24× | 15.820 | 5.81× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.085 | 0.170 | 2.00× | 0.241 | 2.84× | ok |
| Adobe-C++/loop_unroll | 0.051 | 0.126 | 2.47× | 0.145 | 2.84× | ok |
| Adobe-C++/simple_types_constant_folding | 0.049 | 0.126 | 2.57× | 0.150 | 3.06× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.049 | 0.115 | 2.35× | 0.129 | 2.63× | ok |
| Adobe-C++/stepanov_abstraction | 0.046 | 0.095 | 2.07× | 0.111 | 2.41× | ok |
| Adobe-C++/stepanov_vector | 0.091 | 0.172 | 1.89× | 0.254 | 2.79× | ok |
| Bullet | 6.475 | 12.930 | 2.00× | 17.736 | 2.74× | ok |
| CLAMR | 2.638 | 6.330 | 2.40× | 7.811 | 2.96× | ok |
| CoyoteBench/almabench | 0.036 | 0.073 | 2.03× | 0.096 | 2.67× | ok |
| CoyoteBench/fftbench | 0.132 | 0.272 | 2.06× | 0.380 | 2.88× | ok |
| CoyoteBench/huffbench | 0.042 | 0.097 | 2.31× | 0.106 | 2.52× | ok |
| CoyoteBench/lpbench | 0.040 | 0.087 | 2.17× | 0.087 | 2.17× | ok |
| DOE/HACCKernels | 0.134 | 0.280 | 2.09× | 0.384 | 2.87× | ok |
| DOE/HPCCG | 0.849 | 1.691 | 1.99× | 2.976 | 3.51× | ok |
| DOE/PENNANT | 1.751 | 3.609 | 2.06× | 4.650 | 2.66× | ok |
| DOE/miniFE | 0.768 | 1.576 | 2.05× | 2.377 | 3.10× | ok |
| Misc-C++-EH/spirit | 0.378 | 1.180 | 3.12× | 1.397 | 3.70× | ok |
| Misc-C++-Large/ray | 0.150 | 0.275 | 1.83× | 0.349 | 2.33× | ok |
| Misc-C++-Large/sphereflake | 0.127 | 0.234 | 1.84× | 0.348 | 2.74× | ok |
| Misc-C++/bigfib | 0.129 | 0.311 | 2.41× | 0.395 | 3.06× | ok |
| Misc-C++/oopack_v1p8 | 0.040 | 0.078 | 1.95× | 0.113 | 2.83× | ok |
| Misc-C++/stepanov_container | 0.180 | 0.396 | 2.20× | 0.590 | 3.28× | ok |
| Misc-C++/stepanov_v1p2 | 0.037 | 0.073 | 1.97× | 0.089 | 2.41× | ok |
| PAQ8p | 0.059 | 0.153 | 2.59× | 0.171 | 2.90× | ok |
| Prolangs-C++/life | 0.004 | 0.012 | — | 0.027 | — | ok |
| Prolangs-C++/ocean | 0.011 | 0.032 | 2.91× | 0.040 | 3.64× | ok |
| Prolangs-C++/primes | 0.007 | 0.020 | — | 0.031 | — | ok |
| Shootout-C++-EH/except | 0.091 | 0.230 | 2.53× | 0.243 | 2.67× | ok |
| Shootout-C++/ackermann | 0.093 | 0.190 | 2.04× | 0.258 | 2.77× | ok |
| Shootout-C++/ary3 | 0.116 | 0.212 | 1.83× | 0.293 | 2.53× | ok |
| Shootout-C++/fibo | 0.092 | 0.197 | 2.14× | 0.260 | 2.83× | ok |
| Shootout-C++/hash | 0.127 | 0.268 | 2.11× | 0.344 | 2.71× | ok |
| Shootout-C++/hash2 | 0.124 | 0.284 | 2.29× | 0.353 | 2.85× | ok |
| Shootout-C++/heapsort | 0.109 | 0.228 | 2.09× | 0.303 | 2.78× | ok |
| Shootout-C++/lists | 0.102 | 0.206 | 2.02× | 0.287 | 2.81× | ok |
| Shootout-C++/lists1 | 0.114 | 0.239 | 2.10× | 0.305 | 2.68× | ok |
| Shootout-C++/matrix | 0.086 | 0.190 | 2.21× | 0.239 | 2.78× | ok |
| Shootout-C++/methcall | 0.090 | 0.193 | 2.14× | 0.251 | 2.79× | ok |
| Shootout-C++/moments | 0.118 | 0.233 | 1.97× | 0.304 | 2.58× | ok |
| Shootout-C++/random | 0.108 | 0.225 | 2.08× | 0.271 | 2.51× | ok |
| Shootout-C++/sieve | 0.117 | 0.229 | 1.96× | 0.299 | 2.56× | ok |
| SmallPT | 0.035 | 0.070 | 2.00× | 0.107 | 3.06× | ok |
| Stanford/Bubblesort | 0.012 | 0.031 | 2.58× | 0.038 | 3.17× | ok |
| Stanford/FloatMM | 0.011 | 0.030 | 2.73× | 0.039 | 3.55× | ok |
| Stanford/Puzzle | 0.011 | 0.031 | 2.82× | 0.041 | 3.73× | ok |
| Stanford/Treesort | 0.012 | 0.031 | 2.58× | 0.038 | 3.17× | ok |
| bg/binarytrees/2 | 0.085 | 0.197 | 2.32× | 0.254 | 2.99× | ok |
| bg/fannkuchredux/3 | 0.042 | 0.076 | 1.81× | 0.101 | 2.40× | ok |
| bg/fasta/1 | 0.066 | 0.121 | 1.83× | 0.159 | 2.41× | ok |
| bg/fasta/2 | 0.069 | 0.119 | 1.72× | 0.160 | 2.32× | ok |
| bg/fasta/3 | 0.101 | 0.209 | 2.07× | 0.277 | 2.74× | ok |
| bg/fasta/4 | 0.109 | 0.172 | 1.58× | 0.225 | 2.06× | ok |
| bg/fasta/6 | 0.157 | 0.332 | 2.11× | 0.461 | 2.94× | ok |
| bg/mandelbrot/0 | 0.170 | 0.390 | 2.29× | 0.534 | 3.14× | ok |
| bg/mandelbrot/2 | 0.113 | 0.244 | 2.16× | 0.294 | 2.60× | ok |
| bg/mandelbrot/3 | 0.121 | 0.242 | 2.00× | 0.339 | 2.80× | ok |
| bg/mandelbrot/5 | 0.055 | 0.118 | 2.15× | 0.139 | 2.53× | ok |
| bg/mandelbrot/7 | 0.055 | 0.097 | 1.76× | 0.141 | 2.56× | ok |
| bg/mandelbrot/9 | 0.053 | 0.121 | 2.28× | 0.137 | 2.58× | ok |
| bg/nbody/1 | 0.035 | 0.072 | 2.06× | 0.098 | 2.80× | ok |
| bg/nbody/2 | 0.033 | 0.068 | 2.06× | 0.085 | 2.58× | ok |
| bg/nbody/3 | 0.035 | 0.064 | 1.83× | 0.091 | 2.60× | ok |
| bg/nbody/6 | 0.036 | 0.077 | 2.14× | 0.098 | 2.72× | ok |
| bg/pidigits/4 | 0.145 | 0.312 | 2.15× | 0.405 | 2.79× | ok |
| bg/pidigits/5 | 0.097 | 0.185 | 1.91× | 0.324 | 3.34× | ok |
| bg/revcomp/1 | 0.101 | 0.205 | 2.03× | 0.346 | 3.43× | ok |
| bg/revcomp/5 | 0.087 | 0.180 | 2.07× | 0.245 | 2.82× | ok |
| bg/spectralnorm/1 | 0.143 | 0.315 | 2.20× | 0.372 | 2.60× | ok |
| box2d | 1.896 | 3.638 | 1.92× | 6.212 | 3.28× | ok |
| fmt | 0.548 | 1.424 | 2.60× | 2.147 | 3.92× | ok |
| hexxagon | 0.315 | 0.759 | 2.41× | 0.869 | 2.76× | ok |
| lambda | 0.057 | 0.152 | 2.67× | 0.195 | 3.42× | ok |
| minisat | 0.071 | 0.167 | 2.35× | 0.211 | 2.97× | ok |
| nlohmann-json | 0.370 | 1.038 | 2.81× | 1.424 | 3.85× | ok |
| pugixml | 0.270 | 0.527 | 1.95× | 0.917 | 3.40× | ok |
| pugixml-tests | 3.998 | 8.871 | 2.22× | 14.000 | 3.50× | ok |
| rapidjson | 0.118 | 0.274 | 2.32× | 0.408 | 3.46× | ok |
| re2 | 3.778 | 8.231 | 2.18× | 7.319 | 1.94× | ok |
| re2-test-re2 | 5.438 | 12.189 | 2.24× | 18.189 | 3.34× | ok |
| re2-test-search | 5.381 | 12.066 | 2.24× | 17.181 | 3.19× | ok |
| tramp3d-v4 | 0.606 | 2.852 | 4.71× | 1.940 | 3.20× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
