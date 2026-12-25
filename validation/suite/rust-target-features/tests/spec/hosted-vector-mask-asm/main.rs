use core::arch::asm;

#[inline(never)]
fn extract_masks(bytes: [u8; 16], floats: [f32; 4], doubles: [f64; 2]) -> (u32, u64, u32, u64, u32, u64) {
    let mut b32: u32;
    let mut b64: u64;
    let mut f32_m: u32;
    let mut f64_m: u64;
    let mut d32: u32;
    let mut d64: u64;
    unsafe {
        asm!(
            "movdqu xmm0, [{bp}]",
            "pmovmskb {b32:e}, xmm0",
            "pmovmskb {b64:r}, xmm0",
            "movups xmm1, [{fp}]",
            "movmskps {f32_m:e}, xmm1",
            "movmskps {f64_m:r}, xmm1",
            "movupd xmm2, [{dp}]",
            "movmskpd {d32:e}, xmm2",
            "movmskpd {d64:r}, xmm2",
            bp = in(reg) bytes.as_ptr(),
            fp = in(reg) floats.as_ptr(),
            dp = in(reg) doubles.as_ptr(),
            b32 = out(reg) b32,
            b64 = out(reg) b64,
            f32_m = out(reg) f32_m,
            f64_m = out(reg) f64_m,
            d32 = out(reg) d32,
            d64 = out(reg) d64,
            out("xmm0") _,
            out("xmm1") _,
            out("xmm2") _,
            options(readonly, nostack, preserves_flags),
        );
    }
    (b32, b64, f32_m, f64_m, d32, d64)
}

fn main() {
    let bytes = [
        0x80, 0x00, 0xff, 0x7f,
        0x81, 0x01, 0x00, 0xfe,
        0x00, 0x80, 0x7f, 0x80,
        0x01, 0x02, 0x90, 0x80,
    ];
    let floats = [-1.0f32, 2.0, -0.0, 3.0];
    let doubles = [1.0f64, -2.5];
    let (b32, b64, f32_m, f64_m, d32, d64) = extract_masks(bytes, floats, doubles);
    println!("{:#x} {:#x} {:#x} {:#x} {:#x} {:#x}", b32, b64, f32_m, f64_m, d32, d64);
}
