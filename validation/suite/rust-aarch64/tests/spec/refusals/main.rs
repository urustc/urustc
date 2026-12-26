//! Assembly and features that another target has. Each `cfg` adds one of them.

use std::arch::aarch64::*;
use std::arch::asm;

#[cfg(x86_module)]
use std::arch::x86_64::_mm_pause;

#[cfg(x86_feature)]
#[target_feature(enable = "avx2")]
fn wide() {}

#[cfg(unknown_extension)]
#[target_feature(enable = "neon,armv7")]
fn older() {}

#[cfg(x86_function)]
extern "sysv64" fn other() {}

#[cfg(x86_pointer)]
type Other = extern "win64" fn();

#[cfg(x86_block)]
unsafe extern "sysv64-unwind" {
    fn other();
}

#[cfg(arm32_function)]
extern "aapcs" fn other() {}

fn assembly(value: u64) -> u64 {
    let result;
    unsafe {
        asm!("mvn {}, {}", out(reg) result, in(reg) value);
        #[cfg(frame_register)]
        asm!("", out("x29") _);
        #[cfg(kept_register)]
        asm!("", out("x19") _);
        #[cfg(stack_register)]
        asm!("", out("sp") _);
        #[cfg(x86_register)]
        asm!("", out("rax") _);
        #[cfg(same_register)]
        asm!("", in("x3") 1u64, in("w3") 2u32);
        #[cfg(x86_class)]
        asm!("/* {} */", in(xmm_reg) 1.0f64);
        #[cfg(predicate_class)]
        asm!("/* {} */", in(preg) 1u64);
        #[cfg(wide_integer)]
        asm!("/* {} */", in(vreg) 1u128);
        #[cfg(x86_modifier)]
        asm!("/* {:e} */", in(reg) 1u64);
        #[cfg(vector_modifier)]
        asm!("/* {:q} */", in(reg) 1u64);
        #[cfg(x86_syntax)]
        asm!("nop", options(att_syntax));
        #[cfg(x86_convention)]
        asm!("nop", clobber_abi("sysv64"));
        #[cfg(unknown_instruction)]
        asm!("mov rax, rbx");
        #[cfg(missing_extension)]
        asm!("sha512su0 v0.2d, v1.2d", out("v0") _);
    }
    result
}

#[target_feature(enable = "aes")]
fn encrypted(block: uint8x16_t) -> uint8x16_t {
    vaeseq_u8(block, block)
}

fn main() {
    println!("{:x}", assembly(1));
    #[cfg(safe_call)]
    encrypted(unsafe { vdupq_n_u8(1) });
    if std::arch::is_aarch64_feature_detected!("aes") {
        println!("{}", unsafe {
            vgetq_lane_u8::<0>(encrypted(vdupq_n_u8(1)))
        });
    }
}
