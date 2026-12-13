//! Translation of dev/src/driver/binary128_predefines.h.

pub const kFloatingNumericPredefines: &[u8] = b"\
#define __DBL_DECIMAL_DIG__ 17\n\
#define __DBL_DENORM_MIN__ 4.9406564584124654e-324\n\
#define __DBL_DIG__ 15\n\
#define __DBL_EPSILON__ 2.2204460492503131e-16\n\
#define __DBL_HAS_DENORM__ 1\n\
#define __DBL_HAS_INFINITY__ 1\n\
#define __DBL_HAS_QUIET_NAN__ 1\n\
#define __DBL_IS_IEC_60559__ 1\n\
#define __DBL_MANT_DIG__ 53\n\
#define __DBL_MAX_10_EXP__ 308\n\
#define __DBL_MAX_EXP__ 1024\n\
#define __DBL_MAX__ 1.7976931348623157e+308\n\
#define __DBL_MIN_10_EXP__ (-307)\n\
#define __DBL_MIN_EXP__ (-1021)\n\
#define __DBL_MIN__ 2.2250738585072014e-308\n\
#define __DBL_NORM_MAX__ 1.7976931348623157e+308\n\
#define __DECIMAL_DIG__ __LDBL_DECIMAL_DIG__\n\
#define __FLT_DECIMAL_DIG__ 9\n\
#define __FLT_DENORM_MIN__ 1.40129846e-45F\n\
#define __FLT_DIG__ 6\n\
#define __FLT_EPSILON__ 1.19209290e-7F\n\
#define __FLT_HAS_DENORM__ 1\n\
#define __FLT_HAS_INFINITY__ 1\n\
#define __FLT_HAS_QUIET_NAN__ 1\n\
#define __FLT_IS_IEC_60559__ 1\n\
#define __FLT_MANT_DIG__ 24\n\
#define __FLT_MAX_10_EXP__ 38\n\
#define __FLT_MAX_EXP__ 128\n\
#define __FLT_MAX__ 3.40282347e+38F\n\
#define __FLT_MIN_10_EXP__ (-37)\n\
#define __FLT_MIN_EXP__ (-125)\n\
#define __FLT_MIN__ 1.17549435e-38F\n\
#define __FLT_NORM_MAX__ 3.40282347e+38F\n\
#define __FLT_RADIX__ 2\n\
#define __INT_MAX__ 2147483647\n\
#define __LONG_LONG_MAX__ 9223372036854775807LL\n\
#define __SCHAR_MAX__ 127\n\
#define __SHRT_MAX__ 32767\n\
";

pub const kBinary128NumericPredefines: &[u8] = b"\
#define __LDBL_DECIMAL_DIG__ 36\n\
#define __LDBL_DENORM_MIN__ 6.47517511943802511092443895822764655e-4966L\n\
#define __LDBL_DIG__ 33\n\
#define __LDBL_EPSILON__ 1.92592994438723585305597794258492732e-34L\n\
#define __LDBL_HAS_DENORM__ 1\n\
#define __LDBL_HAS_INFINITY__ 1\n\
#define __LDBL_HAS_QUIET_NAN__ 1\n\
#define __LDBL_IS_IEC_60559__ 1\n\
#define __LDBL_MANT_DIG__ 113\n\
#define __LDBL_MAX_10_EXP__ 4932\n\
#define __LDBL_MAX_EXP__ 16384\n\
#define __LDBL_MAX__ 1.18973149535723176508575932662800702e+4932L\n\
#define __LDBL_MIN_10_EXP__ (-4931)\n\
#define __LDBL_MIN_EXP__ (-16381)\n\
#define __LDBL_MIN__ 3.36210314311209350626267781732175260e-4932L\n\
#define __LDBL_NORM_MAX__ 1.18973149535723176508575932662800702e+4932L\n\
";

pub const kBinary64LongDoublePredefines: &[u8] = b"\
#define __LDBL_DECIMAL_DIG__ 17\n\
#define __LDBL_DENORM_MIN__ 4.9406564584124654e-324L\n\
#define __LDBL_DIG__ 15\n\
#define __LDBL_EPSILON__ 2.2204460492503131e-16L\n\
#define __LDBL_HAS_DENORM__ 1\n\
#define __LDBL_HAS_INFINITY__ 1\n\
#define __LDBL_HAS_QUIET_NAN__ 1\n\
#define __LDBL_IS_IEC_60559__ 1\n\
#define __LDBL_MANT_DIG__ 53\n\
#define __LDBL_MAX_10_EXP__ 308\n\
#define __LDBL_MAX_EXP__ 1024\n\
#define __LDBL_MAX__ 1.7976931348623157e+308L\n\
#define __LDBL_MIN_10_EXP__ (-307)\n\
#define __LDBL_MIN_EXP__ (-1021)\n\
#define __LDBL_MIN__ 2.2250738585072014e-308L\n\
#define __LDBL_NORM_MAX__ 1.7976931348623157e+308L\n\
";
