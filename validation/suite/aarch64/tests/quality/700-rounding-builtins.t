// Rounding down, up and toward zero neither sets errno nor reads the rounding
// mode, so each builtin is one instruction and not a call of the C library.
extern "C" {
double down(double x) { return __builtin_floor(x); }
double up(double x) { return __builtin_ceil(x); }
double inward(double x) { return __builtin_trunc(x); }
float down_single(float x) { return __builtin_floorf(x); }
float up_single(float x) { return __builtin_ceilf(x); }
float inward_single(float x) { return __builtin_truncf(x); }
}
