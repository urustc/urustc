# Public benchmarks: Intel (GitHub)

Measured compiler: [`f16d89ba7`](https://github.com/urustc/urustc/commit/f16d89ba783d193c86089b79e6b1f193ac8789ac) · [CI run](https://github.com/urustc/urustc/actions/runs/50687365954) · [Raw program results](results.json)

81 of 81 programs built with cppgm and g++ and agreed. Each number is the reference over cppgm, so above 1× means cppgm is smaller or faster.

CPU: Intel(R) Xeon(R) 6975P-C.

| Measure | vs g++ | Programs | vs clang++ | Programs |
| --- | ---: | ---: | ---: | ---: |
| Frontend CPU, `-fsyntax-only` | 2.27× | 74 | 2.92× | 74 |
| Compile CPU, `-O0` | 3.21× | 75 | 3.15× | 75 |
| Compile CPU, `-O3` | 4.35× | 80 | 3.86× | 80 |
| Compile peak RSS, `-O0` | 1.38× | 81 | 2.04× | 81 |
| Compile peak RSS, `-O3` | 1.64× | 81 | 2.14× | 81 |
| Executable size, `-O0` | 0.93× | 81 | 0.87× | 81 |
| Executable size, `-O3` | 0.99× | 81 | 0.95× | 81 |
| Run CPU, `-O0` | 1.11× | 81 | 1.07× | 81 |
| Run CPU, `-O3` | 1.03× | 81 | 1.03× | 80 |
| Run instructions, `-O3` | 1.04× | 43 | - | 0 |

O3 execution uses paired ABBA/BAAB blocks. GCC A/A CPU ratios ranged from 0.963 to 1.082; raw observations and block ratios are retained in the artifact.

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
| Adobe-C++/functionobjects | 0.065 | 0.250 | 3.85× | 0.217 | 3.34× | ok |
| Adobe-C++/loop_unroll | 0.052 | 0.560 | 10.77× | 0.169 | 3.25× | ok |
| Adobe-C++/simple_types_constant_folding | 0.051 | 0.656 | 12.86× | 0.203 | 3.98× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.046 | 0.471 | 10.24× | 0.218 | 4.74× | ok |
| Adobe-C++/stepanov_abstraction | 0.037 | 0.170 | 4.59× | 0.107 | 2.89× | ok |
| Adobe-C++/stepanov_vector | 0.061 | 0.271 | 4.44× | 0.230 | 3.77× | ok |
| Bullet | 4.225 | 17.040 | 4.03× | 13.904 | 3.29× | ok |
| CLAMR | 2.202 | 8.093 | 3.68× | 6.848 | 3.11× | ok |
| CoyoteBench/almabench | 0.030 | 0.073 | 2.43× | 0.072 | 2.40× | ok |
| CoyoteBench/fftbench | 0.093 | 0.243 | 2.61× | 0.348 | 3.74× | ok |
| CoyoteBench/huffbench | 0.026 | 0.060 | 2.31× | 0.094 | 3.62× | ok |
| CoyoteBench/lpbench | 0.024 | 0.069 | 2.88× | 0.066 | 2.75× | ok |
| DOE/HACCKernels | 0.094 | 0.249 | 2.65× | 0.298 | 3.17× | ok |
| DOE/HPCCG | 0.636 | 1.672 | 2.63× | 2.044 | 3.21× | ok |
| DOE/PENNANT | 1.278 | 3.575 | 2.80× | 3.775 | 2.95× | ok |
| DOE/miniFE | 0.540 | 2.162 | 4.00× | 1.751 | 3.24× | ok |
| Misc-C++-EH/spirit | 0.437 | 2.571 | 5.88× | 1.840 | 4.21× | ok |
| Misc-C++-Large/ray | 0.087 | 0.236 | 2.71× | 0.272 | 3.13× | ok |
| Misc-C++-Large/sphereflake | 0.086 | 0.194 | 2.26× | 0.284 | 3.30× | ok |
| Misc-C++/bigfib | 0.101 | 0.330 | 3.27× | 0.316 | 3.13× | ok |
| Misc-C++/oopack_v1p8 | 0.028 | 0.080 | 2.86× | 0.091 | 3.25× | ok |
| Misc-C++/stepanov_container | 0.156 | 0.567 | 3.63× | 0.486 | 3.12× | ok |
| Misc-C++/stepanov_v1p2 | 0.028 | 0.114 | 4.07× | 0.085 | 3.04× | ok |
| PAQ8p | 0.063 | 0.435 | 6.90× | 0.211 | 3.35× | ok |
| Prolangs-C++/life | 0.004 | 0.031 | — | 0.026 | — | ok |
| Prolangs-C++/ocean | 0.010 | 0.059 | 5.90× | 0.042 | 4.20× | ok |
| Prolangs-C++/primes | 0.005 | 0.021 | — | 0.024 | — | ok |
| Shootout-C++-EH/except | 0.064 | 0.150 | 2.34× | 0.196 | 3.06× | ok |
| Shootout-C++/ackermann | 0.071 | 0.148 | 2.08× | 0.193 | 2.72× | ok |
| Shootout-C++/ary3 | 0.076 | 0.181 | 2.38× | 0.221 | 2.91× | ok |
| Shootout-C++/fibo | 0.061 | 0.140 | 2.30× | 0.192 | 3.15× | ok |
| Shootout-C++/hash | 0.093 | 0.266 | 2.86× | 0.307 | 3.30× | ok |
| Shootout-C++/hash2 | 0.089 | 0.257 | 2.89× | 0.271 | 3.04× | ok |
| Shootout-C++/heapsort | 0.087 | 0.168 | 1.93× | 0.275 | 3.16× | ok |
| Shootout-C++/lists | 0.068 | 0.185 | 2.72× | 0.213 | 3.13× | ok |
| Shootout-C++/lists1 | 0.080 | 0.204 | 2.55× | 0.242 | 3.02× | ok |
| Shootout-C++/matrix | 0.060 | 0.161 | 2.68× | 0.184 | 3.07× | ok |
| Shootout-C++/methcall | 0.063 | 0.138 | 2.19× | 0.181 | 2.87× | ok |
| Shootout-C++/moments | 0.087 | 0.230 | 2.64× | 0.244 | 2.80× | ok |
| Shootout-C++/random | 0.073 | 0.164 | 2.25× | 0.233 | 3.19× | ok |
| Shootout-C++/sieve | 0.084 | 0.210 | 2.50× | 0.264 | 3.14× | ok |
| SmallPT | 0.025 | 0.074 | 2.96× | 0.074 | 2.96× | ok |
| Stanford/Bubblesort | 0.008 | 0.025 | — | 0.027 | — | ok |
| Stanford/FloatMM | 0.008 | 0.024 | — | 0.029 | — | ok |
| Stanford/Puzzle | 0.009 | 0.032 | — | 0.031 | — | ok |
| Stanford/Treesort | 0.009 | 0.027 | — | 0.027 | — | ok |
| bg/binarytrees/2 | 0.065 | 0.143 | 2.20× | 0.196 | 3.02× | ok |
| bg/fannkuchredux/3 | 0.031 | 0.070 | 2.26× | 0.080 | 2.58× | ok |
| bg/fasta/1 | 0.049 | 0.119 | 2.43× | 0.130 | 2.65× | ok |
| bg/fasta/2 | 0.048 | 0.113 | 2.35× | 0.147 | 3.06× | ok |
| bg/fasta/3 | 0.065 | 0.178 | 2.74× | 0.230 | 3.54× | ok |
| bg/fasta/4 | 0.068 | 0.163 | 2.40× | 0.163 | 2.40× | ok |
| bg/fasta/6 | 0.133 | 0.350 | 2.63× | 0.414 | 3.11× | ok |
| bg/mandelbrot/0 | 0.160 | 0.471 | 2.94× | 0.407 | 2.54× | ok |
| bg/mandelbrot/2 | 0.077 | 0.211 | 2.74× | 0.239 | 3.10× | ok |
| bg/mandelbrot/3 | 0.093 | 0.187 | 2.01× | 0.250 | 2.69× | ok |
| bg/mandelbrot/5 | 0.047 | 0.115 | 2.45× | 0.117 | 2.49× | ok |
| bg/mandelbrot/7 | 0.042 | 0.113 | 2.69× | 0.125 | 2.98× | ok |
| bg/mandelbrot/9 | 0.042 | 0.103 | 2.45× | 0.107 | 2.55× | ok |
| bg/nbody/1 | 0.025 | 0.097 | 3.88× | 0.083 | 3.32× | ok |
| bg/nbody/2 | 0.025 | 0.062 | 2.48× | 0.077 | 3.08× | ok |
| bg/nbody/3 | 0.024 | 0.065 | 2.71× | 0.071 | 2.96× | ok |
| bg/nbody/6 | 0.027 | 0.087 | 3.22× | 0.084 | 3.11× | ok |
| bg/pidigits/4 | 0.108 | 0.282 | 2.61× | 0.388 | 3.59× | ok |
| bg/pidigits/5 | 0.067 | 0.163 | 2.43× | 0.246 | 3.67× | ok |
| bg/revcomp/1 | 0.076 | 0.207 | 2.72× | 0.251 | 3.30× | ok |
| bg/revcomp/5 | 0.075 | 0.213 | 2.84× | 0.201 | 2.68× | ok |
| bg/spectralnorm/1 | 0.106 | 0.230 | 2.17× | 0.350 | 3.30× | ok |
| box2d | 1.256 | 3.797 | 3.02× | 3.115 | 2.48× | ok |
| fmt | 0.507 | 2.361 | 4.66× | 1.692 | 3.34× | ok |
| hexxagon | 0.228 | 0.520 | 2.28× | 0.677 | 2.97× | ok |
| lambda | 0.049 | 0.290 | 5.92× | 0.171 | 3.49× | ok |
| minisat | 0.057 | 0.255 | 4.47× | 0.199 | 3.49× | ok |
| nlohmann-json | 0.393 | 1.833 | 4.66× | 1.731 | 4.40× | ok |
| pugixml | 0.278 | 1.229 | 4.42× | 1.040 | 3.74× | ok |
| pugixml-tests | 3.280 | 14.251 | 4.34× | 11.873 | 3.62× | ok |
| rapidjson | 0.115 | 0.445 | 3.87× | 0.347 | 3.02× | ok |
| re2 | 2.171 | 10.740 | 4.95× | 6.267 | 2.89× | ok |
| re2-test-re2 | 4.169 | 14.896 | 3.57× | 14.418 | 3.46× | ok |
| re2-test-search | 4.275 | 13.377 | 3.13× | 14.469 | 3.38× | ok |
| tramp3d-v4 | 0.981 | 5.451 | 5.56× | 2.412 | 2.46× | ok |

### O3 compilation

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.119 | 0.813 | 6.83× | 0.484 | 4.07× | ok |
| Adobe-C++/loop_unroll | 0.477 | 5.283 | 11.08× | 4.081 | 8.56× | ok |
| Adobe-C++/simple_types_constant_folding | 0.252 | 2.986 | 11.85× | 2.210 | 8.77× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.261 | 2.168 | 8.31× | 1.777 | 6.81× | ok |
| Adobe-C++/stepanov_abstraction | 0.105 | 0.944 | 8.99× | 0.437 | 4.16× | ok |
| Adobe-C++/stepanov_vector | 0.122 | 1.387 | 11.37× | 0.616 | 5.05× | ok |
| Bullet | 5.996 | 34.794 | 5.80× | 26.335 | 4.39× | ok |
| CLAMR | 3.978 | 22.636 | 5.69× | 16.245 | 4.08× | ok |
| CoyoteBench/almabench | 0.033 | 0.155 | 4.70× | 0.120 | 3.64× | ok |
| CoyoteBench/fftbench | 0.115 | 0.396 | 3.44× | 0.456 | 3.97× | ok |
| CoyoteBench/huffbench | 0.038 | 0.195 | 5.13× | 0.118 | 3.11× | ok |
| CoyoteBench/lpbench | 0.033 | 0.156 | 4.73× | 0.174 | 5.27× | ok |
| DOE/HACCKernels | 0.108 | 0.353 | 3.27× | 0.351 | 3.25× | ok |
| DOE/HPCCG | 0.736 | 2.478 | 3.37× | 2.098 | 2.85× | ok |
| DOE/PENNANT | 1.579 | 5.689 | 3.60× | 6.218 | 3.94× | ok |
| DOE/miniFE | 0.783 | 3.918 | 5.00× | 2.949 | 3.77× | ok |
| Misc-C++-EH/spirit | 0.620 | 3.686 | 5.95× | 3.329 | 5.37× | ok |
| Misc-C++-Large/ray | 0.099 | 0.423 | 4.27× | 0.330 | 3.33× | ok |
| Misc-C++-Large/sphereflake | 0.095 | 0.689 | 7.25× | 0.368 | 3.87× | ok |
| Misc-C++/bigfib | 0.132 | 0.488 | 3.70× | 0.439 | 3.33× | ok |
| Misc-C++/oopack_v1p8 | 0.035 | 0.159 | 4.54× | 0.173 | 4.94× | ok |
| Misc-C++/stepanov_container | 0.201 | 0.898 | 4.47× | 0.849 | 4.22× | ok |
| Misc-C++/stepanov_v1p2 | 0.038 | 0.209 | 5.50× | 0.175 | 4.61× | ok |
| PAQ8p | 0.337 | 3.738 | 11.09× | 1.531 | 4.54× | ok |
| Prolangs-C++/life | 0.010 | 0.102 | 10.20× | 0.070 | 7.00× | ok |
| Prolangs-C++/ocean | 0.021 | 0.196 | 9.33× | 0.118 | 5.62× | ok |
| Prolangs-C++/primes | 0.007 | 0.032 | — | 0.030 | — | ok |
| Shootout-C++-EH/except | 0.066 | 0.176 | 2.67× | 0.232 | 3.52× | ok |
| Shootout-C++/ackermann | 0.068 | 0.191 | 2.81× | 0.205 | 3.01× | ok |
| Shootout-C++/ary3 | 0.079 | 0.222 | 2.81× | 0.275 | 3.48× | ok |
| Shootout-C++/fibo | 0.067 | 0.183 | 2.73× | 0.205 | 3.06× | ok |
| Shootout-C++/hash | 0.109 | 0.359 | 3.29× | 0.397 | 3.64× | ok |
| Shootout-C++/hash2 | 0.114 | 0.383 | 3.36× | 0.402 | 3.53× | ok |
| Shootout-C++/heapsort | 0.097 | 0.210 | 2.16× | 0.231 | 2.38× | ok |
| Shootout-C++/lists | 0.075 | 0.210 | 2.80× | 0.252 | 3.36× | ok |
| Shootout-C++/lists1 | 0.088 | 0.246 | 2.80× | 0.333 | 3.78× | ok |
| Shootout-C++/matrix | 0.070 | 0.194 | 2.77× | 0.279 | 3.99× | ok |
| Shootout-C++/methcall | 0.065 | 0.183 | 2.82× | 0.201 | 3.09× | ok |
| Shootout-C++/moments | 0.097 | 0.287 | 2.96× | 0.305 | 3.14× | ok |
| Shootout-C++/random | 0.085 | 0.188 | 2.21× | 0.248 | 2.92× | ok |
| Shootout-C++/sieve | 0.087 | 0.226 | 2.60× | 0.301 | 3.46× | ok |
| SmallPT | 0.036 | 0.273 | 7.58× | 0.149 | 4.14× | ok |
| Stanford/Bubblesort | 0.010 | 0.051 | 5.10× | 0.040 | 4.00× | ok |
| Stanford/FloatMM | 0.013 | 0.055 | 4.23× | 0.067 | 5.15× | ok |
| Stanford/Puzzle | 0.020 | 0.116 | 5.80× | 0.108 | 5.40× | ok |
| Stanford/Treesort | 0.012 | 0.080 | 6.67× | 0.046 | 3.83× | ok |
| bg/binarytrees/2 | 0.069 | 0.395 | 5.72× | 0.221 | 3.20× | ok |
| bg/fannkuchredux/3 | 0.035 | 0.119 | 3.40× | 0.110 | 3.14× | ok |
| bg/fasta/1 | 0.059 | 0.161 | 2.73× | 0.173 | 2.93× | ok |
| bg/fasta/2 | 0.054 | 0.151 | 2.80× | 0.167 | 3.09× | ok |
| bg/fasta/3 | 0.073 | 0.222 | 3.04× | 0.262 | 3.59× | ok |
| bg/fasta/4 | 0.072 | 0.172 | 2.39× | 0.211 | 2.93× | ok |
| bg/fasta/6 | 0.142 | 0.506 | 3.56× | 0.509 | 3.58× | ok |
| bg/mandelbrot/0 | 0.169 | 0.597 | 3.53× | 0.642 | 3.80× | ok |
| bg/mandelbrot/2 | 0.086 | 0.250 | 2.91× | 0.294 | 3.42× | ok |
| bg/mandelbrot/3 | 0.095 | 0.237 | 2.49× | 0.267 | 2.81× | ok |
| bg/mandelbrot/5 | 0.044 | 0.142 | 3.23× | 0.149 | 3.39× | ok |
| bg/mandelbrot/7 | 0.052 | 0.176 | 3.38× | 0.166 | 3.19× | ok |
| bg/mandelbrot/9 | 0.050 | 0.168 | 3.36× | 0.157 | 3.14× | ok |
| bg/nbody/1 | 0.033 | 0.151 | 4.58× | 0.161 | 4.88× | ok |
| bg/nbody/2 | 0.033 | 0.121 | 3.67× | 0.120 | 3.64× | ok |
| bg/nbody/3 | 0.029 | 0.105 | 3.62× | 0.099 | 3.41× | ok |
| bg/nbody/6 | 0.034 | 0.158 | 4.65× | 0.172 | 5.06× | ok |
| bg/pidigits/4 | 0.111 | 0.330 | 2.97× | 0.459 | 4.14× | ok |
| bg/pidigits/5 | 0.070 | 0.185 | 2.64× | 0.265 | 3.79× | ok |
| bg/revcomp/1 | 0.090 | 0.264 | 2.93× | 0.268 | 2.98× | ok |
| bg/revcomp/5 | 0.085 | 0.219 | 2.58× | 0.235 | 2.76× | ok |
| bg/spectralnorm/1 | 0.116 | 0.325 | 2.80× | 0.403 | 3.47× | ok |
| box2d | 1.672 | 6.950 | 4.16× | 4.372 | 2.61× | ok |
| fmt | 0.997 | 5.277 | 5.29× | 3.592 | 3.60× | ok |
| hexxagon | 0.286 | 1.022 | 3.57× | 1.022 | 3.57× | ok |
| lambda | 0.112 | 1.112 | 9.93× | 0.523 | 4.67× | ok |
| minisat | 0.147 | 0.990 | 6.73× | 0.660 | 4.49× | ok |
| nlohmann-json | 0.771 | 3.396 | 4.40× | 2.820 | 3.66× | ok |
| pugixml | 0.776 | 5.462 | 7.04× | 3.956 | 5.10× | ok |
| pugixml-tests | 5.033 | 34.352 | 6.83× | 23.723 | 4.71× | ok |
| rapidjson | 0.219 | 1.135 | 5.18× | 0.692 | 3.16× | ok |
| re2 | 2.847 | 18.194 | 6.39× | 9.523 | 3.34× | ok |
| re2-test-re2 | 5.611 | 25.511 | 4.55× | 20.776 | 3.70× | ok |
| re2-test-search | 5.472 | 23.194 | 4.24× | 19.884 | 3.63× | ok |
| tramp3d-v4 | 2.468 | 16.832 | 6.82× | 13.207 | 5.35× | ok |

### Frontend only: -fsyntax-only

| Program | cppgm (s) | GCC (s) | Speed vs GCC ↑ | Clang (s) | Speed vs Clang ↑ | Status |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Adobe-C++/functionobjects | 0.062 | 0.137 | 2.21× | 0.185 | 2.98× | ok |
| Adobe-C++/loop_unroll | 0.036 | 0.102 | 2.83× | 0.100 | 2.78× | ok |
| Adobe-C++/simple_types_constant_folding | 0.035 | 0.101 | 2.89× | 0.105 | 3.00× | ok |
| Adobe-C++/simple_types_loop_invariant | 0.034 | 0.092 | 2.71× | 0.110 | 3.24× | ok |
| Adobe-C++/stepanov_abstraction | 0.032 | 0.065 | 2.03× | 0.086 | 2.69× | ok |
| Adobe-C++/stepanov_vector | 0.064 | 0.119 | 1.86× | 0.188 | 2.94× | ok |
| Bullet | 3.905 | 9.213 | 2.36× | 12.131 | 3.11× | ok |
| CLAMR | 1.941 | 4.365 | 2.25× | 5.462 | 2.81× | ok |
| CoyoteBench/almabench | 0.031 | 0.062 | 2.00× | 0.075 | 2.42× | ok |
| CoyoteBench/fftbench | 0.094 | 0.229 | 2.44× | 0.321 | 3.41× | ok |
| CoyoteBench/huffbench | 0.025 | 0.052 | 2.08× | 0.091 | 3.64× | ok |
| CoyoteBench/lpbench | 0.024 | 0.055 | 2.29× | 0.061 | 2.54× | ok |
| DOE/HACCKernels | 0.094 | 0.223 | 2.37× | 0.287 | 3.05× | ok |
| DOE/HPCCG | 0.628 | 1.303 | 2.07× | 2.121 | 3.38× | ok |
| DOE/PENNANT | 1.269 | 2.681 | 2.11× | 3.408 | 2.69× | ok |
| DOE/miniFE | 0.490 | 1.375 | 2.81× | 1.496 | 3.05× | ok |
| Misc-C++-EH/spirit | 0.303 | 0.760 | 2.51× | 1.131 | 3.73× | ok |
| Misc-C++-Large/ray | 0.087 | 0.190 | 2.18× | 0.250 | 2.87× | ok |
| Misc-C++-Large/sphereflake | 0.087 | 0.168 | 1.93× | 0.261 | 3.00× | ok |
| Misc-C++/bigfib | 0.094 | 0.218 | 2.32× | 0.280 | 2.98× | ok |
| Misc-C++/oopack_v1p8 | 0.026 | 0.056 | 2.15× | 0.085 | 3.27× | ok |
| Misc-C++/stepanov_container | 0.142 | 0.325 | 2.29× | 0.482 | 3.39× | ok |
| Misc-C++/stepanov_v1p2 | 0.027 | 0.059 | 2.19× | 0.074 | 2.74× | ok |
| PAQ8p | 0.041 | 0.113 | 2.76× | 0.119 | 2.90× | ok |
| Prolangs-C++/life | 0.003 | 0.010 | — | 0.018 | — | ok |
| Prolangs-C++/ocean | 0.008 | 0.019 | — | 0.032 | — | ok |
| Prolangs-C++/primes | 0.005 | 0.015 | — | 0.023 | — | ok |
| Shootout-C++-EH/except | 0.066 | 0.153 | 2.32× | 0.191 | 2.89× | ok |
| Shootout-C++/ackermann | 0.075 | 0.152 | 2.03× | 0.188 | 2.51× | ok |
| Shootout-C++/ary3 | 0.074 | 0.163 | 2.20× | 0.209 | 2.82× | ok |
| Shootout-C++/fibo | 0.063 | 0.144 | 2.29× | 0.188 | 2.98× | ok |
| Shootout-C++/hash | 0.090 | 0.202 | 2.24× | 0.278 | 3.09× | ok |
| Shootout-C++/hash2 | 0.086 | 0.206 | 2.40× | 0.242 | 2.81× | ok |
| Shootout-C++/heapsort | 0.091 | 0.173 | 1.90× | 0.225 | 2.47× | ok |
| Shootout-C++/lists | 0.067 | 0.154 | 2.30× | 0.198 | 2.96× | ok |
| Shootout-C++/lists1 | 0.079 | 0.167 | 2.11× | 0.225 | 2.85× | ok |
| Shootout-C++/matrix | 0.062 | 0.159 | 2.56× | 0.179 | 2.89× | ok |
| Shootout-C++/methcall | 0.065 | 0.139 | 2.14× | 0.178 | 2.74× | ok |
| Shootout-C++/moments | 0.084 | 0.183 | 2.18× | 0.225 | 2.68× | ok |
| Shootout-C++/random | 0.076 | 0.169 | 2.22× | 0.228 | 3.00× | ok |
| Shootout-C++/sieve | 0.085 | 0.170 | 2.00× | 0.241 | 2.84× | ok |
| SmallPT | 0.025 | 0.049 | 1.96× | 0.068 | 2.72× | ok |
| Stanford/Bubblesort | 0.008 | 0.022 | — | 0.028 | — | ok |
| Stanford/FloatMM | 0.009 | 0.020 | — | 0.029 | — | ok |
| Stanford/Puzzle | 0.009 | 0.022 | — | 0.030 | — | ok |
| Stanford/Treesort | 0.009 | 0.021 | — | 0.027 | — | ok |
| bg/binarytrees/2 | 0.066 | 0.141 | 2.14× | 0.190 | 2.88× | ok |
| bg/fannkuchredux/3 | 0.032 | 0.062 | 1.94× | 0.079 | 2.47× | ok |
| bg/fasta/1 | 0.049 | 0.096 | 1.96× | 0.124 | 2.53× | ok |
| bg/fasta/2 | 0.046 | 0.090 | 1.96× | 0.144 | 3.13× | ok |
| bg/fasta/3 | 0.066 | 0.170 | 2.58× | 0.213 | 3.23× | ok |
| bg/fasta/4 | 0.072 | 0.152 | 2.11× | 0.164 | 2.28× | ok |
| bg/fasta/6 | 0.127 | 0.251 | 1.98× | 0.367 | 2.89× | ok |
| bg/mandelbrot/0 | 0.139 | 0.304 | 2.19× | 0.365 | 2.63× | ok |
| bg/mandelbrot/2 | 0.076 | 0.186 | 2.45× | 0.247 | 3.25× | ok |
| bg/mandelbrot/3 | 0.087 | 0.186 | 2.14× | 0.243 | 2.79× | ok |
| bg/mandelbrot/5 | 0.047 | 0.093 | 1.98× | 0.099 | 2.11× | ok |
| bg/mandelbrot/7 | 0.041 | 0.085 | 2.07× | 0.113 | 2.76× | ok |
| bg/mandelbrot/9 | 0.040 | 0.074 | 1.85× | 0.098 | 2.45× | ok |
| bg/nbody/1 | 0.024 | 0.057 | 2.38× | 0.072 | 3.00× | ok |
| bg/nbody/2 | 0.025 | 0.051 | 2.04× | 0.071 | 2.84× | ok |
| bg/nbody/3 | 0.025 | 0.049 | 1.96× | 0.070 | 2.80× | ok |
| bg/nbody/6 | 0.024 | 0.049 | 2.04× | 0.074 | 3.08× | ok |
| bg/pidigits/4 | 0.109 | 0.255 | 2.34× | 0.359 | 3.29× | ok |
| bg/pidigits/5 | 0.069 | 0.159 | 2.30× | 0.229 | 3.32× | ok |
| bg/revcomp/1 | 0.069 | 0.165 | 2.39× | 0.228 | 3.30× | ok |
| bg/revcomp/5 | 0.073 | 0.171 | 2.34× | 0.185 | 2.53× | ok |
| bg/spectralnorm/1 | 0.106 | 0.216 | 2.04× | 0.337 | 3.18× | ok |
| box2d | 1.296 | 2.564 | 1.98× | 2.611 | 2.01× | ok |
| fmt | 0.391 | 1.032 | 2.64× | 1.347 | 3.45× | ok |
| hexxagon | 0.227 | 0.472 | 2.08× | 0.661 | 2.91× | ok |
| lambda | 0.039 | 0.117 | 3.00× | 0.127 | 3.26× | ok |
| minisat | 0.049 | 0.111 | 2.27× | 0.151 | 3.08× | ok |
| nlohmann-json | 0.321 | 0.835 | 2.60× | 1.225 | 3.82× | ok |
| pugixml | 0.209 | 0.455 | 2.18× | 0.747 | 3.57× | ok |
| pugixml-tests | 2.748 | 6.747 | 2.46× | 8.341 | 3.04× | ok |
| rapidjson | 0.090 | 0.228 | 2.53× | 0.269 | 2.99× | ok |
| re2 | 2.826 | 6.326 | 2.24× | 5.321 | 1.88× | ok |
| re2-test-re2 | 3.723 | 9.127 | 2.45× | 12.532 | 3.37× | ok |
| re2-test-search | 3.801 | 9.355 | 2.46× | 12.059 | 3.17× | ok |
| tramp3d-v4 | 0.411 | 2.207 | 5.37× | 1.392 | 3.39× | ok |


## Toolchains

- **gcc**: g++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0
- **clang**: Ubuntu clang version 21.1.8 (6ubuntu1)
- **valgrind**: valgrind-3.26.0

[Compiler build and codegen results](self-build.md) have their own measured revision.
