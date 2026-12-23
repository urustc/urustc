// Explicit wide vector registers as assembly operands (nothing is printed without the features).
//# bin main
use std::arch::{asm, x86_64::*};
#[target_feature(enable = "avx,avx2")] fn g(a: __m256i, b: __m256i) -> (__m256i, __m128i) { let r; let h; unsafe {
  asm!("vpaddd ymm15, ymm4, ymm9", "vextracti128 xmm2, ymm15, 1", in("ymm4") a, in("ymm9") b, out("ymm15") r, lateout("xmm2") h, options(nomem, nostack)); } (r, h) }
#[target_feature(enable = "avx")] fn k(a: __m256d) -> __m256d { let mut x = a; unsafe { asm!("vaddpd {0}, {0}, {0}", "vxorps ymm7, ymm7, ymm7", inout(ymm_reg) x, out("ymm7") _, options(nomem, nostack)); } x }
#[target_feature(enable = "avx512f")] fn z(a: __m512i) -> __m512i { let r; unsafe { asm!("vpaddd zmm20, zmm17, zmm17", in("zmm17") a, out("zmm20") r); } r }
#[target_feature(enable = "avx512vl,avx512f")] fn x(a: __m128i) -> __m128i { let r; unsafe { asm!("vpaddd xmm20, xmm17, xmm17", in("xmm17") a, out("xmm20") r); } r }
fn main() {
    if is_x86_feature_detected!("avx2") {
        unsafe {
            let (r, h) = g(_mm256_setr_epi32(1, 2, 3, 4, 5, 6, 7, 8), _mm256_set1_epi32(10));
            assert_eq!(std::mem::transmute::<_, [i32; 8]>(r), [11, 12, 13, 14, 15, 16, 17, 18]);
            assert_eq!(std::mem::transmute::<_, [i32; 4]>(h), [15, 16, 17, 18]);
            assert_eq!(std::mem::transmute::<_, [f64; 4]>(k(_mm256_set1_pd(1.5))), [3.0; 4]);
        }
    }
    if is_x86_feature_detected!("avx512vl") {
        unsafe {
            assert_eq!(std::mem::transmute::<_, [i32; 16]>(z(_mm512_set1_epi32(4))), [8; 16]);
            assert_eq!(std::mem::transmute::<_, [i32; 4]>(x(_mm_set1_epi32(6))), [12; 4]);
        }
    }
    println!("done");
}
//# output
done
