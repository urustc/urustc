# Public benchmarks: Intel (GitHub)

Measured compiler: [`f854074f0`](https://github.com/urustc/urustc/commit/f854074f08eac9fdf9ad7473b6989694245accc1) · [CI run](https://github.com/urustc/urustc/actions/runs/50729114862) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) 6975P-C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.23× | 74 | 2.86× | 74 |
| Compile CPU, `-O0` | 3.14× | 75 | 3.11× | 75 |
| Compile CPU, `-O3` | 4.22× | 79 | 3.74× | 79 |
| Compile peak RSS, `-O0` | 1.39× | 81 | 2.10× | 81 |
| Compile peak RSS, `-O3` | 1.66× | 81 | 2.22× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.13× | 81 | 1.08× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.902 to 1.031; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.062 | 0.252 | 4.06× | 0.176 | 2.84× | ok |
| Adobe-C++/loop_unroll | 0.049 | 0.566 | 11.55× | 0.169 | 3.45× | ok |
| Adobe-C++/simple_types_constant_folding | 0.052 | 0.648 | 12.46× | 0.201 | 3.87× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.046 | 0.471 | 10.24× | 0.186 | 4.04× | ok |
| Adobe-C++/stepanov_abstraction | 0.040 | 0.186 | 4.65× | 0.108 | 2.70× | ok |
| Adobe-C++/stepanov_vector | 0.076 | 0.272 | 3.58× | 0.242 | 3.18× | ok |
| Bullet | 4.262 | 16.986 | 3.99× | 16.953 | 3.98× | ok |
| CLAMR | 2.518 | 8.301 | 3.30× | 7.235 | 2.87× | ok |
| CoyoteBench/almabench | 0.026 | 0.075 | 2.88× | 0.076 | 2.92× | ok |
| CoyoteBench/fftbench | 0.100 | 0.252 | 2.52× | 0.292 | 2.92× | ok |
| CoyoteBench/huffbench | 0.025 | 0.073 | 2.92× | 0.077 | 3.08× | ok |
| CoyoteBench/lpbench | 0.031 | 0.064 | 2.06× | 0.089 | 2.87× | ok |
| DOE/HACCKernels | 0.107 | 0.289 | 2.70× | 0.314 | 2.93× | ok |
| DOE/HPCCG | 0.594 | 1.510 | 2.54× | 1.909 | 3.21× | ok |
| DOE/PENNANT | 1.445 | 4.232 | 2.93× | 4.020 | 2.78× | ok |
| DOE/miniFE | 0.590 | 1.870 | 3.17× | 1.853 | 3.14× | ok |
| Misc-C++-EH/spirit | 0.448 | 2.813 | 6.28× | 1.910 | 4.26× | ok |
| Misc-C++-Large/ray | 0.096 | 0.305 | 3.18× | 0.275 | 2.86× | ok |
| Misc-C++-Large/sphereflake | 0.082 | 0.200 | 2.44× | 0.240 | 2.93× | ok |
| Misc-C++/bigfib | 0.111 | 0.343 | 3.09× | 0.430 | 3.87× | ok |
| Misc-C++/oopack_v1p8 | 0.030 | 0.082 | 2.73× | 0.082 | 2.73× | ok |
| Misc-C++/stepanov_container | 0.146 | 0.491 | 3.36× | 0.437 | 2.99× | ok |
| Misc-C++/stepanov_v1p2 | 0.028 | 0.103 | 3.68× | 0.086 | 3.07× | ok |
| PAQ8p | 0.059 | 0.411 | 6.97× | 0.202 | 3.42× | ok |
| Prolangs-C++/life | 0.003 | 0.028 | — | 0.024 | — | ok |
| Prolangs-C++/ocean | 0.010 | 0.062 | 6.20× | 0.046 | 4.60× | ok |
| Prolangs-C++/primes | 0.005 | 0.022 | — | 0.025 | — | ok |
| Shootout-C++-EH/except | 0.064 | 0.142 | 2.22× | 0.194 | 3.03× | ok |
| Shootout-C++/ackermann | 0.072 | 0.156 | 2.17× | 0.230 | 3.19× | ok |
| Shootout-C++/ary3 | 0.072 | 0.181 | 2.51× | 0.216 | 3.00× | ok |
| Shootout-C++/fibo | 0.071 | 0.155 | 2.18× | 0.223 | 3.14× | ok |
| Shootout-C++/hash | 0.106 | 0.303 | 2.86× | 0.336 | 3.17× | ok |
| Shootout-C++/hash2 | 0.095 | 0.265 | 2.79× | 0.278 | 2.93× | ok |
| Shootout-C++/heapsort | 0.088 | 0.183 | 2.08× | 0.220 | 2.50× | ok |
| Shootout-C++/lists | 0.086 | 0.186 | 2.16× | 0.230 | 2.67× | ok |
| Shootout-C++/lists1 | 0.086 | 0.211 | 2.45× | 0.245 | 2.85× | ok |
| Shootout-C++/matrix | 0.059 | 0.138 | 2.34× | 0.190 | 3.22× | ok |
| Shootout-C++/methcall | 0.066 | 0.147 | 2.23× | 0.239 | 3.62× | ok |
| Shootout-C++/moments | 0.087 | 0.234 | 2.69× | 0.249 | 2.86× | ok |
| Shootout-C++/random | 0.079 | 0.168 | 2.13× | 0.231 | 2.92× | ok |
| Shootout-C++/sieve | 0.082 | 0.213 | 2.60× | 0.251 | 3.06× | ok |
| SmallPT | 0.026 | 0.075 | 2.88× | 0.085 | 3.27× | ok |
| Stanford/Bubblesort | 0.008 | 0.024 | — | 0.028 | — | ok |
| Stanford/FloatMM | 0.008 | 0.025 | — | 0.030 | — | ok |
| Stanford/Puzzle | 0.009 | 0.033 | — | 0.031 | — | ok |
| Stanford/Treesort | 0.008 | 0.027 | — | 0.030 | — | ok |
| bg/binarytrees/2 | 0.066 | 0.151 | 2.29× | 0.194 | 2.94× | ok |
| bg/fannkuchredux/3 | 0.030 | 0.068 | 2.27× | 0.082 | 2.73× | ok |
| bg/fasta/1 | 0.049 | 0.120 | 2.45× | 0.130 | 2.65× | ok |
| bg/fasta/2 | 0.052 | 0.116 | 2.23× | 0.145 | 2.79× | ok |
| bg/fasta/3 | 0.075 | 0.187 | 2.49× | 0.213 | 2.84× | ok |
| bg/fasta/4 | 0.079 | 0.141 | 1.78× | 0.181 | 2.29× | ok |
| bg/fasta/6 | 0.116 | 0.361 | 3.11× | 0.389 | 3.35× | ok |
| bg/mandelbrot/0 | 0.139 | 0.404 | 2.91× | 0.431 | 3.10× | ok |
| bg/mandelbrot/2 | 0.100 | 0.205 | 2.05× | 0.252 | 2.52× | ok |
| bg/mandelbrot/3 | 0.094 | 0.181 | 1.93× | 0.284 | 3.02× | ok |
| bg/mandelbrot/5 | 0.041 | 0.104 | 2.54× | 0.114 | 2.78× | ok |
| bg/mandelbrot/7 | 0.046 | 0.116 | 2.52× | 0.137 | 2.98× | ok |
| bg/mandelbrot/9 | 0.048 | 0.118 | 2.46× | 0.118 | 2.46× | ok |
| bg/nbody/1 | 0.029 | 0.098 | 3.38× | 0.085 | 2.93× | ok |
| bg/nbody/2 | 0.026 | 0.065 | 2.50× | 0.072 | 2.77× | ok |
| bg/nbody/3 | 0.025 | 0.066 | 2.64× | 0.085 | 3.40× | ok |
| bg/nbody/6 | 0.028 | 0.102 | 3.64× | 0.097 | 3.46× | ok |
| bg/pidigits/4 | 0.132 | 0.286 | 2.17× | 0.403 | 3.05× | ok |
| bg/pidigits/5 | 0.073 | 0.167 | 2.29× | 0.215 | 2.95× | ok |
| bg/revcomp/1 | 0.095 | 0.214 | 2.25× | 0.243 | 2.56× | ok |
| bg/revcomp/5 | 0.082 | 0.188 | 2.29× | 0.225 | 2.74× | ok |
| bg/spectralnorm/1 | 0.100 | 0.247 | 2.47× | 0.364 | 3.64× | ok |
| box2d | 1.447 | 4.262 | 2.95× | 4.087 | 2.82× | ok |
| fmt | 0.536 | 2.262 | 4.22× | 2.075 | 3.87× | ok |
| hexxagon | 0.225 | 0.653 | 2.90× | 0.859 | 3.82× | ok |
| lambda | 0.044 | 0.299 | 6.80× | 0.187 | 4.25× | ok |
| minisat | 0.059 | 0.300 | 5.08× | 0.210 | 3.56× | ok |
| nlohmann-json | 0.397 | 1.905 | 4.80× | 1.714 | 4.32× | ok |
| pugixml | 0.260 | 1.322 | 5.08× | 0.935 | 3.60× | ok |
| pugixml-tests | 3.392 | 14.838 | 4.37× | 12.053 | 3.55× | ok |
| rapidjson | 0.114 | 0.455 | 3.99× | 0.387 | 3.39× | ok |
| re2 | 2.830 | 10.338 | 3.65× | 6.349 | 2.24× | ok |
| re2-test-re2 | 4.719 | 14.877 | 3.15× | 15.776 | 3.34× | ok |
| re2-test-search | 4.642 | 14.040 | 3.02× | 13.889 | 2.99× | ok |
| tramp3d-v4 | 0.870 | 6.223 | 7.15× | 2.534 | 2.91× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.126 | 0.814 | 6.46× | 0.473 | 3.75× | ok |
| Adobe-C++/loop_unroll | 0.479 | 5.478 | 11.44× | 3.984 | 8.32× | ok |
| Adobe-C++/simple_types_constant_folding | 0.248 | 3.190 | 12.86× | 2.259 | 9.11× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.227 | 2.157 | 9.50× | 1.804 | 7.95× | ok |
| Adobe-C++/stepanov_abstraction | 0.108 | 0.948 | 8.78× | 0.452 | 4.19× | ok |
| Adobe-C++/stepanov_vector | 0.125 | 1.424 | 11.39× | 0.642 | 5.14× | ok |
| Bullet | 6.505 | 35.139 | 5.40× | 28.295 | 4.35× | ok |
| CLAMR | 4.208 | 22.170 | 5.27× | 17.194 | 4.09× | ok |
| CoyoteBench/almabench | 0.030 | 0.175 | 5.83× | 0.108 | 3.60× | ok |
| CoyoteBench/fftbench | 0.138 | 0.413 | 2.99× | 0.395 | 2.86× | ok |
| CoyoteBench/huffbench | 0.042 | 0.192 | 4.57× | 0.127 | 3.02× | ok |
| CoyoteBench/lpbench | 0.040 | 0.163 | 4.08× | 0.207 | 5.17× | ok |
| DOE/HACCKernels | 0.116 | 0.409 | 3.53× | 0.369 | 3.18× | ok |
| DOE/HPCCG | 0.665 | 2.301 | 3.46× | 2.601 | 3.91× | ok |
| DOE/PENNANT | 1.787 | 6.585 | 3.68× | 5.458 | 3.05× | ok |
| DOE/miniFE | 0.831 | 3.930 | 4.73× | 3.022 | 3.64× | ok |
| Misc-C++-EH/spirit | 0.712 | 3.817 | 5.36× | 3.334 | 4.68× | ok |
| Misc-C++-Large/ray | 0.102 | 0.441 | 4.32× | 0.331 | 3.25× | ok |
| Misc-C++-Large/sphereflake | 0.100 | 0.691 | 6.91× | 0.398 | 3.98× | ok |
| Misc-C++/bigfib | 0.141 | 0.502 | 3.56× | 0.449 | 3.18× | ok |
| Misc-C++/oopack_v1p8 | 0.037 | 0.164 | 4.43× | 0.154 | 4.16× | ok |
| Misc-C++/stepanov_container | 0.200 | 0.902 | 4.51× | 0.786 | 3.93× | ok |
| Misc-C++/stepanov_v1p2 | 0.038 | 0.196 | 5.16× | 0.171 | 4.50× | ok |
| PAQ8p | 0.324 | 3.508 | 10.83× | 1.501 | 4.63× | ok |
| Prolangs-C++/life | 0.009 | 0.094 | — | 0.060 | — | ok |
| Prolangs-C++/ocean | 0.023 | 0.201 | 8.74× | 0.121 | 5.26× | ok |
| Prolangs-C++/primes | 0.007 | 0.035 | — | 0.035 | — | ok |
| Shootout-C++-EH/except | 0.067 | 0.172 | 2.57× | 0.206 | 3.07× | ok |
| Shootout-C++/ackermann | 0.077 | 0.201 | 2.61× | 0.233 | 3.03× | ok |
| Shootout-C++/ary3 | 0.074 | 0.216 | 2.92× | 0.248 | 3.35× | ok |
| Shootout-C++/fibo | 0.075 | 0.204 | 2.72× | 0.236 | 3.15× | ok |
| Shootout-C++/hash | 0.125 | 0.402 | 3.22× | 0.437 | 3.50× | ok |
| Shootout-C++/hash2 | 0.118 | 0.389 | 3.30× | 0.405 | 3.43× | ok |
| Shootout-C++/heapsort | 0.097 | 0.227 | 2.34× | 0.238 | 2.45× | ok |
| Shootout-C++/lists | 0.090 | 0.226 | 2.51× | 0.248 | 2.76× | ok |
| Shootout-C++/lists1 | 0.094 | 0.250 | 2.66× | 0.288 | 3.06× | ok |
| Shootout-C++/matrix | 0.072 | 0.191 | 2.65× | 0.345 | 4.79× | ok |
| Shootout-C++/methcall | 0.066 | 0.182 | 2.76× | 0.201 | 3.05× | ok |
| Shootout-C++/moments | 0.100 | 0.288 | 2.88× | 0.311 | 3.11× | ok |
| Shootout-C++/random | 0.083 | 0.192 | 2.31× | 0.242 | 2.92× | ok |
| Shootout-C++/sieve | 0.091 | 0.238 | 2.62× | 0.277 | 3.04× | ok |
| SmallPT | 0.040 | 0.287 | 7.17× | 0.156 | 3.90× | ok |
| Stanford/Bubblesort | 0.011 | 0.049 | 4.45× | 0.045 | 4.09× | ok |
| Stanford/FloatMM | 0.012 | 0.058 | 4.83× | 0.065 | 5.42× | ok |
| Stanford/Puzzle | 0.021 | 0.117 | 5.57× | 0.111 | 5.29× | ok |
| Stanford/Treesort | 0.013 | 0.080 | 6.15× | 0.053 | 4.08× | ok |
| bg/binarytrees/2 | 0.070 | 0.408 | 5.83× | 0.212 | 3.03× | ok |
| bg/fannkuchredux/3 | 0.035 | 0.114 | 3.26× | 0.112 | 3.20× | ok |
| bg/fasta/1 | 0.056 | 0.157 | 2.80× | 0.168 | 3.00× | ok |
| bg/fasta/2 | 0.063 | 0.171 | 2.71× | 0.170 | 2.70× | ok |
| bg/fasta/3 | 0.080 | 0.222 | 2.77× | 0.248 | 3.10× | ok |
| bg/fasta/4 | 0.081 | 0.182 | 2.25× | 0.218 | 2.69× | ok |
| bg/fasta/6 | 0.149 | 0.431 | 2.89× | 0.523 | 3.51× | ok |
| bg/mandelbrot/0 | 0.189 | 0.597 | 3.16× | 0.643 | 3.40× | ok |
| bg/mandelbrot/2 | 0.096 | 0.274 | 2.85× | 0.289 | 3.01× | ok |
| bg/mandelbrot/3 | 0.100 | 0.238 | 2.38× | 0.280 | 2.80× | ok |
| bg/mandelbrot/5 | 0.056 | 0.149 | 2.66× | 0.156 | 2.79× | ok |
| bg/mandelbrot/7 | 0.055 | 0.210 | 3.82× | 0.170 | 3.09× | ok |
| bg/mandelbrot/9 | 0.047 | 0.184 | 3.91× | 0.162 | 3.45× | ok |
| bg/nbody/1 | 0.038 | 0.157 | 4.13× | 0.161 | 4.24× | ok |
| bg/nbody/2 | 0.033 | 0.125 | 3.79× | 0.116 | 3.52× | ok |
| bg/nbody/3 | 0.030 | 0.115 | 3.83× | 0.108 | 3.60× | ok |
| bg/nbody/6 | 0.037 | 0.159 | 4.30× | 0.168 | 4.54× | ok |
| bg/pidigits/4 | 0.113 | 0.310 | 2.74× | 0.440 | 3.89× | ok |
| bg/pidigits/5 | 0.076 | 0.213 | 2.80× | 0.231 | 3.04× | ok |
| bg/revcomp/1 | 0.091 | 0.244 | 2.68× | 0.293 | 3.22× | ok |
| bg/revcomp/5 | 0.091 | 0.222 | 2.44× | 0.312 | 3.43× | ok |
| bg/spectralnorm/1 | 0.110 | 0.340 | 3.09× | 0.414 | 3.76× | ok |
| box2d | 1.722 | 7.538 | 4.38× | 5.592 | 3.25× | ok |
| fmt | 0.969 | 5.100 | 5.26× | 3.545 | 3.66× | ok |
| hexxagon | 0.313 | 1.059 | 3.38× | 1.107 | 3.54× | ok |
| lambda | 0.114 | 1.137 | 9.97× | 0.550 | 4.82× | ok |
| minisat | 0.149 | 1.002 | 6.72× | 0.635 | 4.26× | ok |
| nlohmann-json | 0.758 | 3.477 | 4.59× | 2.953 | 3.90× | ok |
| pugixml | 0.736 | 5.450 | 7.40× | 3.492 | 4.74× | ok |
| pugixml-tests | 5.282 | 34.410 | 6.51× | 23.745 | 4.50× | ok |
| rapidjson | 0.217 | 1.147 | 5.29× | 0.718 | 3.31× | ok |
| re2 | 2.918 | 18.211 | 6.24× | 9.683 | 3.32× | ok |
| re2-test-re2 | 6.082 | 26.729 | 4.39× | 22.621 | 3.72× | ok |
| re2-test-search | 6.088 | 24.012 | 3.94× | 21.675 | 3.56× | ok |
| tramp3d-v4 | 2.417 | 19.025 | 7.87× | 13.955 | 5.77× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.058 | 0.136 | 2.34× | 0.151 | 2.60× | ok |
| Adobe-C++/loop_unroll | 0.033 | 0.094 | 2.85× | 0.100 | 3.03× | ok |
| Adobe-C++/simple_types_constant_folding | 0.035 | 0.101 | 2.89× | 0.104 | 2.97× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.034 | 0.093 | 2.74× | 0.102 | 3.00× | ok |
| Adobe-C++/stepanov_abstraction | 0.032 | 0.074 | 2.31× | 0.084 | 2.62× | ok |
| Adobe-C++/stepanov_vector | 0.065 | 0.122 | 1.88× | 0.196 | 3.02× | ok |
| Bullet | 3.909 | 9.323 | 2.39× | 13.635 | 3.49× | ok |
| CLAMR | 2.183 | 4.453 | 2.04× | 5.845 | 2.68× | ok |
| CoyoteBench/almabench | 0.026 | 0.062 | 2.38× | 0.071 | 2.73× | ok |
| CoyoteBench/fftbench | 0.099 | 0.220 | 2.22× | 0.268 | 2.71× | ok |
| CoyoteBench/huffbench | 0.025 | 0.055 | 2.20× | 0.073 | 2.92× | ok |
| CoyoteBench/lpbench | 0.030 | 0.051 | 1.70× | 0.082 | 2.73× | ok |
| DOE/HACCKernels | 0.104 | 0.258 | 2.48× | 0.293 | 2.82× | ok |
| DOE/HPCCG | 0.577 | 1.325 | 2.30× | 1.777 | 3.08× | ok |
| DOE/PENNANT | 1.367 | 2.876 | 2.10× | 4.070 | 2.98× | ok |
| DOE/miniFE | 0.532 | 1.243 | 2.34× | 1.571 | 2.95× | ok |
| Misc-C++-EH/spirit | 0.309 | 0.988 | 3.20× | 1.299 | 4.20× | ok |
| Misc-C++-Large/ray | 0.093 | 0.251 | 2.70× | 0.251 | 2.70× | ok |
| Misc-C++-Large/sphereflake | 0.079 | 0.173 | 2.19× | 0.225 | 2.85× | ok |
| Misc-C++/bigfib | 0.100 | 0.226 | 2.26× | 0.290 | 2.90× | ok |
| Misc-C++/oopack_v1p8 | 0.028 | 0.056 | 2.00× | 0.074 | 2.64× | ok |
| Misc-C++/stepanov_container | 0.141 | 0.278 | 1.97× | 0.372 | 2.64× | ok |
| Misc-C++/stepanov_v1p2 | 0.027 | 0.055 | 2.04× | 0.073 | 2.70× | ok |
| PAQ8p | 0.039 | 0.105 | 2.69× | 0.114 | 2.92× | ok |
| Prolangs-C++/life | 0.002 | 0.009 | — | 0.018 | — | ok |
| Prolangs-C++/ocean | 0.008 | 0.021 | — | 0.033 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.015 | — | 0.023 | — | ok |
| Shootout-C++-EH/except | 0.064 | 0.143 | 2.23× | 0.185 | 2.89× | ok |
| Shootout-C++/ackermann | 0.072 | 0.160 | 2.22× | 0.218 | 3.03× | ok |
| Shootout-C++/ary3 | 0.070 | 0.164 | 2.34× | 0.202 | 2.89× | ok |
| Shootout-C++/fibo | 0.074 | 0.160 | 2.16× | 0.219 | 2.96× | ok |
| Shootout-C++/hash | 0.101 | 0.228 | 2.26× | 0.308 | 3.05× | ok |
| Shootout-C++/hash2 | 0.090 | 0.194 | 2.16× | 0.247 | 2.74× | ok |
| Shootout-C++/heapsort | 0.093 | 0.184 | 1.98× | 0.213 | 2.29× | ok |
| Shootout-C++/lists | 0.083 | 0.155 | 1.87× | 0.211 | 2.54× | ok |
| Shootout-C++/lists1 | 0.090 | 0.171 | 1.90× | 0.223 | 2.48× | ok |
| Shootout-C++/matrix | 0.060 | 0.139 | 2.32× | 0.182 | 3.03× | ok |
| Shootout-C++/methcall | 0.066 | 0.143 | 2.17× | 0.212 | 3.21× | ok |
| Shootout-C++/moments | 0.084 | 0.184 | 2.19× | 0.226 | 2.69× | ok |
| Shootout-C++/random | 0.080 | 0.166 | 2.08× | 0.220 | 2.75× | ok |
| Shootout-C++/sieve | 0.080 | 0.180 | 2.25× | 0.229 | 2.86× | ok |
| SmallPT | 0.026 | 0.049 | 1.88× | 0.074 | 2.85× | ok |
| Stanford/Bubblesort | 0.008 | 0.021 | — | 0.029 | — | ok |
| Stanford/FloatMM | 0.008 | 0.020 | — | 0.029 | — | ok |
| Stanford/Puzzle | 0.009 | 0.022 | — | 0.030 | — | ok |
| Stanford/Treesort | 0.008 | 0.021 | — | 0.030 | — | ok |
| bg/binarytrees/2 | 0.065 | 0.150 | 2.31× | 0.184 | 2.83× | ok |
| bg/fannkuchredux/3 | 0.030 | 0.058 | 1.93× | 0.078 | 2.60× | ok |
| bg/fasta/1 | 0.047 | 0.095 | 2.02× | 0.118 | 2.51× | ok |
| bg/fasta/2 | 0.050 | 0.091 | 1.82× | 0.121 | 2.42× | ok |
| bg/fasta/3 | 0.073 | 0.162 | 2.22× | 0.202 | 2.77× | ok |
| bg/fasta/4 | 0.080 | 0.137 | 1.71× | 0.175 | 2.19× | ok |
| bg/fasta/6 | 0.107 | 0.277 | 2.59× | 0.339 | 3.17× | ok |
| bg/mandelbrot/0 | 0.126 | 0.276 | 2.19× | 0.386 | 3.06× | ok |
| bg/mandelbrot/2 | 0.096 | 0.182 | 1.90× | 0.238 | 2.48× | ok |
| bg/mandelbrot/3 | 0.091 | 0.190 | 2.09× | 0.245 | 2.69× | ok |
| bg/mandelbrot/5 | 0.040 | 0.082 | 2.05× | 0.105 | 2.62× | ok |
| bg/mandelbrot/7 | 0.044 | 0.085 | 1.93× | 0.119 | 2.70× | ok |
| bg/mandelbrot/9 | 0.046 | 0.090 | 1.96× | 0.112 | 2.43× | ok |
| bg/nbody/1 | 0.028 | 0.057 | 2.04× | 0.074 | 2.64× | ok |
| bg/nbody/2 | 0.026 | 0.053 | 2.04× | 0.068 | 2.62× | ok |
| bg/nbody/3 | 0.026 | 0.053 | 2.04× | 0.079 | 3.04× | ok |
| bg/nbody/6 | 0.027 | 0.056 | 2.07× | 0.087 | 3.22× | ok |
| bg/pidigits/4 | 0.120 | 0.255 | 2.12× | 0.321 | 2.68× | ok |
| bg/pidigits/5 | 0.074 | 0.166 | 2.24× | 0.203 | 2.74× | ok |
| bg/revcomp/1 | 0.090 | 0.169 | 1.88× | 0.202 | 2.24× | ok |
| bg/revcomp/5 | 0.073 | 0.154 | 2.11× | 0.204 | 2.79× | ok |
| bg/spectralnorm/1 | 0.116 | 0.221 | 1.91× | 0.350 | 3.02× | ok |
| box2d | 1.353 | 2.806 | 2.07× | 3.465 | 2.56× | ok |
| fmt | 0.401 | 0.974 | 2.43× | 1.607 | 4.01× | ok |
| hexxagon | 0.222 | 0.589 | 2.65× | 0.797 | 3.59× | ok |
| lambda | 0.035 | 0.119 | 3.40× | 0.134 | 3.83× | ok |
| minisat | 0.049 | 0.114 | 2.33× | 0.153 | 3.12× | ok |
| nlohmann-json | 0.327 | 0.853 | 2.61× | 1.319 | 4.03× | ok |
| pugixml | 0.201 | 0.506 | 2.52× | 0.679 | 3.38× | ok |
| pugixml-tests | 2.877 | 7.222 | 2.51× | 9.140 | 3.18× | ok |
| rapidjson | 0.092 | 0.231 | 2.51× | 0.293 | 3.18× | ok |
| re2 | 2.658 | 6.052 | 2.28× | 5.429 | 2.04× | ok |
| re2-test-re2 | 4.249 | 9.487 | 2.23× | 12.894 | 3.03× | ok |
| re2-test-search | 3.760 | 9.178 | 2.44× | 13.356 | 3.55× | ok |
| tramp3d-v4 | 0.623 | 2.077 | 3.33× | 1.466 | 2.35× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
