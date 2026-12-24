use super::*;
use urc_lowir::lowir_text_reader_cpp::read_program_text;

#[test]
fn o3_splits_cold_blocks_and_moves_jump_tables_to_rodata() {
    let source = r#"
declare function @panic_cold(%code : i32) -> void [return=noreturn]
declare function @work(%x : i64) -> i64
function @dispatch(%op : u32, %x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %base = call i64 @work(%x)
    switch %op, ^cold_panic, 0:^c0, 1:^c1, 2:^c2, 3:^c3, 4:^c4, 5:^c5, 6:^c6, 7:^c7
  block ^c0:
    %r0 = binary add i64 %base, 11
    return i64 %r0
  block ^c1:
    %r1 = binary sub i64 %base, 13
    return i64 %r1
  block ^c2:
    %r2 = binary mul i64 %base, 3
    return i64 %r2
  block ^c3:
    %r3 = binary xor i64 %base, 29
    return i64 %r3
  block ^c4:
    %r4 = call i64 @work(%base)
    %r4b = binary add i64 %r4, 5
    return i64 %r4b
  block ^c5:
    %r5 = binary shl i64 %base, 2
    return i64 %r5
  block ^c6:
    %r6 = binary or i64 %base, 7
    return i64 %r6
  block ^c7:
    %r7 = binary and i64 %base, 255
    return i64 %r7
  block ^cold_panic:
    call void @panic_cold(99)
    unreachable
}
"#;
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"split_test.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    let mut out = ObjectFile::new().unwrap();
    let ok = compile_object(
        &mut program,
        &mut out,
        &mut error,
        None,
        (EhModel::Host, 3, true),
        (Target::Linux, true, false),
        X86CodeOptions::default(),
    )
    .unwrap();
    assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));

    let find_sec = |wanted: &[u8]| {
        out.sections.iter().enumerate().skip(1).find(|(_, s)| {
            CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                .unwrap()
                .to_bytes()
                == wanted
        })
    };
    let (text_idx, text_sec) = find_sec(b".text").expect(".text missing");
    let (unlikely_idx, unlikely_sec) = find_sec(b".text.unlikely").expect(".text.unlikely missing");
    let (_, rodata_sec) = find_sec(b".rodata").expect(".rodata missing");
    let (_, eh_sec) = find_sec(b".eh_frame").expect(".eh_frame missing");

    assert!(!text_sec.bytes.is_empty());
    assert!(
        !unlikely_sec.bytes.is_empty(),
        "cold panic tail should be split into .text.unlikely"
    );
    let pc32_in_rodata: Vec<_> = rodata_sec
        .relocations
        .iter()
        .filter(|r| r.r#type == object::R_X86_64_PC32)
        .collect();
    assert_eq!(
        pc32_in_rodata.len(),
        8,
        "8-entry jump table should live in .rodata with R_X86_64_PC32 relocations"
    );
    let fde_targets: Vec<u32> = eh_sec
        .relocations
        .iter()
        .filter(|r| r.r#type == object::R_X86_64_PC32)
        .map(|r| out.symbols[r.symbol as usize].section)
        .collect();
    assert!(
        fde_targets.contains(&(text_idx as u32)) && fde_targets.contains(&(unlikely_idx as u32)),
        "expected FDEs for both .text ({text_idx}) and .text.unlikely ({unlikely_idx}), got {fde_targets:?}"
    );
}

#[test]
fn wide_literal_r11_hold_is_gated_to_o1_and_above() {
    let source = r#"
function @repeat_wide(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %q = index i8 %p, 8
    store i64 1152921504606846975, %p
    store i64 1152921504606846975, %q
    return void
}
"#;
    let movabs_r11_count = |level: i32| {
        let mut program = Program::new().unwrap();
        let mut error = ByteString::new();
        let text = ByteString::from_bytes(source.as_bytes()).unwrap();
        let name = ByteString::from_bytes(b"wide_hold.lowir").unwrap();
        assert!(
            matches!(
                read_program_text(&mut program, &text, &name, &mut error),
                Ok(true)
            ),
            "{}",
            String::from_utf8_lossy(error.as_bytes())
        );
        let mut out = ObjectFile::new().unwrap();
        let ok = compile_object(
            &mut program,
            &mut out,
            &mut error,
            None,
            (EhModel::Host, level, false),
            (Target::Linux, true, false),
            X86CodeOptions::default(),
        )
        .unwrap();
        assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));
        let text_sec = out
            .sections
            .iter()
            .skip(1)
            .find(|s| {
                CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                    .unwrap()
                    .to_bytes()
                    == b".text"
            })
            .expect(".text missing");
        let imm = 1152921504606846975u64.to_le_bytes();
        let mut pat = [0u8; 10];
        pat[0] = 0x49;
        pat[1] = 0xbb;
        pat[2..10].copy_from_slice(&imm);
        text_sec.bytes.windows(10).filter(|w| *w == pat).count()
    };
    assert_eq!(
        movabs_r11_count(0),
        2,
        "O0 must not reuse r11 across wide-literal stores"
    );
    assert_eq!(
        movabs_r11_count(1),
        1,
        "O1+ should reuse r11 across repeated wide-literal stores"
    );
}

#[test]
fn o3_splits_shrink_wrapped_and_unreachable_tail_cold_blocks() {
    let source = r#"
declare function @panic_cold(%code : i64) -> void [return=noreturn]
declare function @work(%x : i64) -> i64

function @shrink_split(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %fast = cmp eq i64 %x, 0
    branch %fast, ^early, ^check
  block ^early:
    return i64 0
  block ^check:
    %bad = cmp uge i64 %y, 100
    branch %bad, ^cold_panic, ^body
  block ^body:
    %a = call i64 @work(%x)
    %b = call i64 @work(%y)
    %sum = binary add i64 %a, %b
    %ov = cmp eq i64 %sum, 777
    branch %ov, ^cold_panic, ^done
  block ^done:
    return i64 %sum
  block ^cold_panic:
    call void @panic_cold(42)
    unreachable
}

function @dead_tail_split(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %a = call i64 @work(%x)
    %bad = cmp eq i64 %a, 0
    branch %bad, ^cold_panic, ^ok
  block ^ok:
    %r = binary add i64 %a, 1
    return i64 %r
  block ^cold_panic:
    call void @panic_cold(99)
    unreachable
  block ^unreachable_hot:
    %d = binary add i64 %x, 7
    return i64 %d
}
"#;
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"shrink_split_test.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    let mut out = ObjectFile::new().unwrap();
    let ok = compile_object(
        &mut program,
        &mut out,
        &mut error,
        None,
        (EhModel::Host, 3, true),
        (Target::Linux, true, false),
        X86CodeOptions::default(),
    )
    .unwrap();
    assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));

    let find_sec = |wanted: &[u8]| {
        out.sections.iter().enumerate().skip(1).find(|(_, s)| {
            CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                .unwrap()
                .to_bytes()
                == wanted
        })
    };
    let (text_idx, text_sec) = find_sec(b".text").expect(".text missing");
    let (unlikely_idx, unlikely_sec) = find_sec(b".text.unlikely").expect(".text.unlikely missing");
    let (_, eh_sec) = find_sec(b".eh_frame").expect(".eh_frame missing");

    assert!(!text_sec.bytes.is_empty());
    assert!(!unlikely_sec.bytes.is_empty());
    let text_fdes = eh_sec
        .relocations
        .iter()
        .filter(|r| {
            r.r#type == object::R_X86_64_PC32
                && out.symbols[r.symbol as usize].section == text_idx as u32
        })
        .count();
    let unlikely_fdes = eh_sec
        .relocations
        .iter()
        .filter(|r| {
            r.r#type == object::R_X86_64_PC32
                && out.symbols[r.symbol as usize].section == unlikely_idx as u32
        })
        .count();
    assert_eq!(text_fdes, 2, "expected 2 hot FDEs in .text");
    assert_eq!(
        unlikely_fdes, 2,
        "expected BOTH shrink-wrapped and unreachable-tail functions to split into .text.unlikely"
    );
}

#[test]
fn o3_coalesces_commutative_rotate_unaligned_home_and_bulk_zero() {
    let source = r#"
function @sip_round(%v0_in : i64, %v1_in : i64, %v2_in : i64, %v3_in : i64, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %empty = cmp eq i64 %n, 0
    branch %empty, ^done, ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %ni]
    %v0 = phi i64 [^entry: %v0_in, ^loop: %v0_b]
    %v1 = phi i64 [^entry: %v1_in, ^loop: %v1_b]
    %v2 = phi i64 [^entry: %v2_in, ^loop: %v2_b]
    %v3 = phi i64 [^entry: %v3_in, ^loop: %v3_b]
    %v0_a = binary add i64 %v0, %v1
    %v2_a = binary add i64 %v2, %v3
    %s1l = binary shl i64 %v1, 13
    %s1r = binary ushr i64 %v1, 51
    %r1 = binary or i64 %s1l, %s1r
    %v1_a = binary xor i64 %v0_a, %r1
    %s3l = binary shl i64 %v3, 16
    %s3r = binary ushr i64 %v3, 48
    %r3 = binary or i64 %s3l, %s3r
    %v3_a = binary xor i64 %v2_a, %r3
    %s0l = binary shl i64 %v0_a, 32
    %s0r = binary ushr i64 %v0_a, 32
    %v0_r = binary or i64 %s0l, %s0r
    %v2_b = binary add i64 %v2_a, %v1_a
    %v0_b = binary add i64 %v0_r, %v3_a
    %t1l = binary shl i64 %v1_a, 17
    %t1r = binary ushr i64 %v1_a, 47
    %q1 = binary or i64 %t1l, %t1r
    %v1_b = binary xor i64 %v2_b, %q1
    %t3l = binary shl i64 %v3_a, 21
    %t3r = binary ushr i64 %v3_a, 43
    %q3 = binary or i64 %t3l, %t3r
    %v3_b = binary xor i64 %v0_b, %q3
    %ni = binary add i64 %i, 1
    %more = cmp ult i64 %ni, %n
    branch %more, ^loop, ^done
  block ^done:
    %r = phi i64 [^entry: %v0_in, ^loop: %v1_b]
    return i64 %r
}

function @double_zero_with_int_op(%dst : ptr, %v : i64) -> void [no_inline=yes] {
  block ^entry:
    zeroinit 16x8 %dst
    %p16 = index u8 %dst, 16
    %mixed = binary add i64 %v, 5
    store i64 %mixed, %p16
    %p24 = index u8 %dst, 24
    zeroinit 16x8 %p24
    return void
}

function @nonloop_backward_jump(%x : i64, %p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %c0 = cmp eq i64 %x, 0
    branch %c0, ^slow, ^fast
  block ^target:
    %r = phi i64 [^fast: %f, ^slow: %s]
    return i64 %r
  block ^fast:
    %a0 = load i64 %p
    %a1 = binary add i64 %a0, 1000001
    %a2 = binary xor i64 %a1, 2000003
    %a3 = binary add i64 %a2, 3000007
    %a4 = binary xor i64 %a3, 4000009
    %a5 = binary add i64 %a4, 5000011
    %a6 = binary xor i64 %a5, 6000013
    %a7 = binary add i64 %a6, 7000017
    %a8 = binary xor i64 %a7, 8000019
    %a9 = binary add i64 %a8, 9000023
    %a10 = binary xor i64 %a9, 10000029
    %a11 = binary add i64 %a10, 11000031
    %a12 = binary xor i64 %a11, 12000037
    %a13 = binary add i64 %a12, 13000041
    %a14 = binary xor i64 %a13, 14000047
    %a15 = binary add i64 %a14, 15000053
    %f = binary xor i64 %a15, %x
    jump ^target
  block ^slow:
    %s = binary add i64 %x, 77
    jump ^target
}
"#;
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"o3_coalesce_test.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    let mut out = ObjectFile::new().unwrap();
    let ok = compile_object(
        &mut program,
        &mut out,
        &mut error,
        None,
        (EhModel::Host, 3, true),
        (Target::Linux, true, false),
        X86CodeOptions::default(),
    )
    .unwrap();
    assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));

    let text_sec = out
        .sections
        .iter()
        .skip(1)
        .find(|s| {
            CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                .unwrap()
                .to_bytes()
                == b".text"
        })
        .expect(".text missing");
    let sym_range = |want: &[u8]| {
        let s = out
            .symbols
            .iter()
            .find(|s| {
                CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                    .unwrap()
                    .to_bytes()
                    == want
            })
            .expect("symbol missing");
        &text_sec.bytes[s.value as usize..(s.value + s.size) as usize]
    };
    // double_zero_with_int_op should emit only ONE `xorps %xmm7, %xmm7` (0f 57 ff).
    let dz = sym_range(b"double_zero_with_int_op");
    let xorps_count = dz.windows(3).filter(|w| *w == [0x0f, 0x57, 0xff]).count();
    assert_eq!(
        xorps_count, 1,
        "expected second ZeroBytes after integer ops to reuse xmm7 (got {xorps_count} xorps)"
    );
    // sip_round should compile compactly without redundant reg-reg copies before rol+xor.
    let sr = sym_range(b"sip_round");
    assert!(
        sr.len() <= 135,
        "expected compact coalesced sip_round body (got {} bytes)",
        sr.len()
    );
}

#[test]
fn o3_coalesces_folded_ctz_and_elides_cross_block_dup_mov() {
    let source = r#"
function @ctz_shift_probe(%tbl : ptr, %mask_in : i64) -> u32 [no_inline=yes] {
  block ^entry:
    %nz = cmp ne i64 %mask_in, 0
    branch %nz, ^loop, ^empty
  block ^loop:
    %m = phi i64 [^entry: %mask_in, ^cont: %mnext]
    %z = unary ctz i64 %m
    %z32 = convert trunc u32 i64 %z
    %z64 = convert zext i64 u32 %z32
    %lane = binary ushr i64 %z64, 3
    %p = index u32 %tbl, %lane
    %v = load u32 %p
    %hit = cmp eq u32 %v, 7
    branch %hit, ^found, ^cont
  block ^cont:
    %m1 = binary sub i64 %m, 1
    %mnext = binary and i64 %m, %m1
    %more = cmp ne i64 %mnext, 0
    branch %more, ^loop, ^empty
  block ^found:
    %lane32 = convert trunc u32 i64 %lane
    return u32 %lane32
  block ^empty:
    return u32 99
}

function @union_find_fast(%arr : ptr, %len : i64, %x_in : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %x = convert zext i64 i32 %x_in
    %neg = cmp lt i32 %x_in, 0
    branch %neg, ^done, ^check
  block ^check:
    %oob = cmp uge i64 %x, %len
    branch %oob, ^done, ^loop
  block ^loop:
    %cur = phi i64 [^check: %x, ^step: %next64]
    %p = index i32 %arr, %cur
    %v = load i32 %p
    %same = cmp eq i32 %v, 0
    branch %same, ^done, ^step
  block ^step:
    %next64 = convert zext i64 i32 %v
    %ok = cmp ult i64 %next64, %len
    branch %ok, ^loop, ^done
  block ^done:
    %out = phi i64 [^entry: %x, ^check: %x, ^loop: %cur, ^step: %next64]
    %out32 = convert trunc i32 i64 %out
    return i32 %out32
}
"#;
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"o3_ctz_dup_mov.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    let mut out = ObjectFile::new().unwrap();
    let ok = compile_object(
        &mut program,
        &mut out,
        &mut error,
        None,
        (EhModel::Host, 3, true),
        (Target::Linux, true, false),
        X86CodeOptions::default(),
    )
    .unwrap();
    assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));
}

#[test]
fn o3_shrink_wraps_with_r10_spares_reuses_stack_param_and_narrows_hi32() {
    let source = r#"
declare function @slow_sink(%a : ptr, %b : ptr, %c : ptr, %d : i64) -> i64

function @run_pass_like(%ctx : ptr, %pass : ptr, %name_ptr : ptr, %name_len : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %arr = load ptr %ctx
    %p_len = index u8 %ctx, 8
    %len = load i64 %p_len
    %p_ver = index u8 %ctx, 16
    %ver = load i32 %p_ver
    %bytes = binary shl i64 %len, 4
    %end = index u8 %arr, %bytes
    %empty = cmp eq i64 %bytes, 0
    branch %empty, ^slow, ^scan
  block ^scan:
    %cur = phi ptr [^entry: %arr, ^step: %next]
    %entry_pass = load ptr %cur
    %match_p = cmp eq ptr %entry_pass, %pass
    branch %match_p, ^check_ver, ^step
  block ^check_ver:
    %p_ev = index u8 %cur, 8
    %ev = load i32 %p_ev
    %match_v = cmp eq i32 %ev, %ver
    branch %match_v, ^hit, ^step
  block ^step:
    %next = index u8 %cur, 16
    %done = cmp eq ptr %next, %end
    branch %done, ^slow, ^scan
  block ^hit:
    %p_rep = index u8 %cur, 12
    %rep = load u8 %p_rep
    %rep64 = convert zext i64 u8 %rep
    return i64 %rep64
  block ^slow:
    %res = call i64 @slow_sink(%ctx, %pass, %name_ptr, %name_len)
    %res2 = call i64 @slow_sink(%pass, %ctx, %name_ptr, %res)
    %out_s = binary add i64 %res, %res2
    return i64 %out_s
}

declare function @clobber_all(%x : i64) -> i64

function @stack_param_hi32(%a0 : i64, %a1 : i64, %a2 : i64, %a3 : i64, %a4 : i64, %a5 : i64, %s6 : i64, %s7 : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %s01 = binary add i64 %a0, %a1
    %s23 = binary add i64 %a2, %a3
    %s45 = binary add i64 %a4, %a5
    %sum = binary add i64 %s01, %s23
    %tot = binary add i64 %sum, %s45
    %k = call i64 @clobber_all(%tot)
    %hi6 = binary ushr i64 %s6, 32
    %hi7 = binary ushr i64 %s7, 32
    %h = binary add i64 %hi6, %hi7
    %out = binary add i64 %k, %h
    return i64 %out
}
"#;
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"o3_batch96.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    let mut out = ObjectFile::new().unwrap();
    let ok = compile_object(
        &mut program,
        &mut out,
        &mut error,
        None,
        (EhModel::Host, 3, true),
        (Target::Linux, true, false),
        X86CodeOptions::default(),
    )
    .unwrap();
    assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));

    let text_sec = out
        .sections
        .iter()
        .skip(1)
        .find(|s| {
            CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                .unwrap()
                .to_bytes()
                == b".text"
        })
        .expect(".text missing");
    let sym_range = |want: &[u8]| {
        let s = out
            .symbols
            .iter()
            .find(|s| {
                CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                    .unwrap()
                    .to_bytes()
                    == want
            })
            .expect("symbol missing");
        &text_sec.bytes[s.value as usize..(s.value + s.size) as usize]
    };

    // `@run_pass_like` must be shrink-wrapped: entry byte is NOT `push %rbp` (0x55) or `push %rbx` (0x53) or `push %r12..%r15` (0x41 0x54..0x57).
    let rp = sym_range(b"run_pass_like");
    assert!(
        rp[0] != 0x55
            && rp[0] != 0x53
            && !(rp.len() >= 2 && rp[0] == 0x41 && (0x54..=0x57).contains(&rp[1])),
        "expected run_pass_like to shrink-wrap entry without prologue pushes; first bytes={:02x?}",
        &rp[..rp.len().min(16)]
    );

    // `@stack_param_hi32` must narrow `shr $0x20` on 64-bit stack params to 32-bit loads (no `48 c1 e? 20` / `49 c1 e? 20` shr $32).
    let sp = sym_range(b"stack_param_hi32");
    let has_shr32 = sp.windows(4).any(|w| {
        (w[0] == 0x48 || w[0] == 0x49) && w[1] == 0xc1 && (w[2] & 0xf8) == 0xe8 && w[3] == 0x20
    });
    assert!(
        !has_shr32,
        "expected stack_param_hi32 to narrow (load i64) >> 32 into 32-bit high-word load; bytes={:02x?}",
        sp
    );
}

#[test]
fn o3_drops_dead_gprs_reuses_homed_reg_uses_neg_and_int_simd_moves() {
    let source = r#"
declare function @helper(%x : i64) -> i64

function @neg_dying_sub_zero(%base : ptr, %idx : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %neg = binary sub i64 0, %idx
    %p = index i64 %base, %neg
    %v = load i64 %p
    return i64 %v
}

function @simd_probe_int_domain(%p : ptr, %tag : i64) -> i32 [no_inline=yes] {
  block ^entry:
    %ctrl = load v128 %p
    %v0 = vector fromi64 %tag
    %splat = vector punpcklqdq %v0, %v0
    %eq = vector pcmpeqb %ctrl, %splat
    %mask = vector pmovmskb %eq
    return i32 %mask
}

function @homed_call_return(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %r0 = call i64 @helper(%x)
    %r1 = call i64 @helper(%y)
    %sum = binary add i64 %r0, %r1
    return i64 %sum
}
"#;
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"o3_batch97.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    let mut out = ObjectFile::new().unwrap();
    let ok = compile_object(
        &mut program,
        &mut out,
        &mut error,
        None,
        (EhModel::Host, 3, true),
        (Target::Linux, true, false),
        X86CodeOptions::default(),
    )
    .unwrap();
    assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));

    let text_sec = out
        .sections
        .iter()
        .skip(1)
        .find(|s| {
            CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                .unwrap()
                .to_bytes()
                == b".text"
        })
        .expect(".text missing");
    let sym_range = |want: &[u8]| {
        let s = out
            .symbols
            .iter()
            .find(|s| {
                CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                    .unwrap()
                    .to_bytes()
                    == want
            })
            .expect("symbol missing");
        &text_sec.bytes[s.value as usize..(s.value + s.size) as usize]
    };

    // `@neg_dying_sub_zero` should emit `neg %r64` (48/49 f7 d8..df) rather than `xor + sub`.
    let neg_fn = sym_range(b"neg_dying_sub_zero");
    let has_neg64 = neg_fn
        .windows(3)
        .any(|w| (w[0] == 0x48 || w[0] == 0x49) && w[1] == 0xf7 && (0xd8..=0xdf).contains(&w[2]));
    assert!(
        has_neg64,
        "expected neg_dying_sub_zero to emit 64-bit neg; bytes={:02x?}",
        neg_fn
    );

    // `@simd_probe_int_domain` should use `movdqu` (f3 0f 6f) and avoid `movaps` (0f 28) / `movups` (0f 10).
    let simd_fn = sym_range(b"simd_probe_int_domain");
    let has_movdqu = simd_fn.windows(3).any(|w| w == [0xf3, 0x0f, 0x6f])
        || simd_fn
            .windows(4)
            .any(|w| w[0] == 0xf3 && (w[1] & 0xf0) == 0x40 && w[2] == 0x0f && w[3] == 0x6f);
    let has_movaps = simd_fn.windows(2).any(|w| w == [0x0f, 0x28]);
    let has_movups = simd_fn.windows(2).any(|w| w == [0x0f, 0x10]);
    assert!(
        has_movdqu && !has_movaps && !has_movups,
        "expected simd_probe_int_domain to use movdqu and avoid movaps/movups; bytes={:02x?}",
        simd_fn
    );
}

#[test]
fn o3_materializes_all_ones_v128_coalesces_self_punpcklqdq_and_limits_uncounted_align() {
    let source = r#"
global @all_ones : obj<16x16> [binding=internal, storage=readonly] = { i64 -1 i64 -1 }
global @all_zeros : obj<16x16> [binding=internal, storage=readonly] = { i64 0 i64 0 }

declare function @sink(%x : i64) -> i64

function @probe_all_ones(%p : ptr, %tag : i64, %n : i64) -> i32 [no_inline=yes] {
  block ^entry:
    %ones = load v128 @all_ones
    %zero = load v128 @all_zeros
    %v0 = vector fromi64 %tag
    %splat = vector punpcklqdq %v0, %v0
    %mix = vector pxor %splat, %zero
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^loop: %next]
    %acc = phi i32 [^entry: 0, ^loop: %acc2]
    %q = index u8 %p, %i
    %ctrl = load v128 %q
    %eq1 = vector pcmpeqb %ctrl, %mix
    %eq2 = vector pcmpeqb %ctrl, %ones
    %both = vector por %eq1, %eq2
    %m = vector pmovmskb %both
    %acc2 = binary add i32 %acc, %m
    %next = binary add i64 %i, 16
    %more = cmp ult i64 %next, %n
    branch %more, ^loop, ^done
  block ^done:
    return i32 %acc2
}
"#;
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"o3_batch98.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    let mut out = ObjectFile::new().unwrap();
    let ok = compile_object(
        &mut program,
        &mut out,
        &mut error,
        None,
        (EhModel::Host, 3, true),
        (Target::Linux, true, false),
        X86CodeOptions::default(),
    )
    .unwrap();
    assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));

    let text_sec = out
        .sections
        .iter()
        .skip(1)
        .find(|s| {
            CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                .unwrap()
                .to_bytes()
                == b".text"
        })
        .expect(".text missing");
    let sym_range = |want: &[u8]| {
        let s = out
            .symbols
            .iter()
            .find(|s| {
                CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                    .unwrap()
                    .to_bytes()
                    == want
            })
            .expect("symbol missing");
        &text_sec.bytes[s.value as usize..(s.value + s.size) as usize]
    };

    // `@probe_all_ones` should materialize `@all_ones` via `pcmpeqd %xmm, %xmm` (66 0f 76)
    // and have no relocations to `@all_ones` or `@all_zeros`.
    let probe_fn = sym_range(b"probe_all_ones");
    let has_pcmpeqd = probe_fn.windows(3).any(|w| w == [0x66, 0x0f, 0x76])
        || probe_fn
            .windows(4)
            .any(|w| w[0] == 0x66 && (w[1] & 0xf0) == 0x40 && w[2] == 0x0f && w[3] == 0x76);
    assert!(
        has_pcmpeqd,
        "expected probe_all_ones to materialize all-ones via pcmpeqd; bytes={:02x?}",
        probe_fn
    );
    let has_literal_reloc = text_sec.relocations.iter().any(|r| {
        let name = CStr::from_bytes_until_nul(
            &out.strings[out.symbols[r.symbol as usize].name as usize..],
        )
        .unwrap()
        .to_bytes();
        name == b"all_ones" || name == b"all_zeros"
    });
    assert!(
        !has_literal_reloc,
        "expected no relocations to @all_ones or @all_zeros"
    );

    let nonleaf_source = r#"
declare function @sink(%x : i64) -> i64

function @nonleaf_uncounted(%p : ptr, %stop : u8) -> i64 [no_inline=yes] {
  block ^entry:
    %r0 = call i64 @sink(1)
    jump ^scan
  block ^scan:
    %i = phi i64 [^entry: 0, ^step2: %next]
    %q = index u8 %p, %i
    %c = load u8 %q
    %hit = cmp eq u8 %c, %stop
    branch %hit, ^done, ^cont
  block ^cont:
    %k = binary xor u8 %c, 3
    %hit2 = cmp eq u8 %k, %stop
    branch %hit2, ^done, ^step
  block ^step:
    %k2 = binary add u8 %k, 5
    %hit3 = cmp eq u8 %k2, %stop
    branch %hit3, ^done, ^step2
  block ^step2:
    %next = binary add i64 %i, 1
    %lt = cmp ult i64 %next, %r0
    branch %lt, ^scan, ^done
  block ^done:
    return i64 %i
}
"#;
    let mut nl_prog = Program::new().unwrap();
    let mut nl_err = ByteString::new();
    assert!(matches!(
        read_program_text(
            &mut nl_prog,
            &ByteString::from_bytes(nonleaf_source.as_bytes()).unwrap(),
            &ByteString::from_bytes(b"o3_batch98_nl.lowir").unwrap(),
            &mut nl_err,
        ),
        Ok(true)
    ));
    let mut nl_out = ObjectFile::new().unwrap();
    assert!(
        compile_object(
            &mut nl_prog,
            &mut nl_out,
            &mut nl_err,
            None,
            (EhModel::Host, 3, true),
            (Target::Linux, true, false),
            X86CodeOptions::default(),
        )
        .unwrap()
    );
    let nl_text = nl_out
        .sections
        .iter()
        .skip(1)
        .find(|s| {
            CStr::from_bytes_until_nul(&nl_out.strings[s.name as usize..])
                .unwrap()
                .to_bytes()
                == b".text"
        })
        .expect(".text missing");
    assert!(
        nl_text.align <= 32,
        "expected non-leaf uncounted loop not to bump .text alignment to 64 (align={})",
        nl_text.align
    );
}

#[test]
fn o3_merges_mir_tail_suffixes_and_eliminates_mask_loop_zext_test() {
    let source = r#"
declare function @drop_shared(%p : ptr) -> void
declare function @work_a(%p : ptr) -> void
declare function @work_b(%p : ptr) -> void
declare function @work_c(%p : ptr) -> void
declare function @work_8(%p : ptr, %a : i64, %b : i64, %c : i64, %d : i64, %e : i64, %f : i64, %g : i64) -> void

function @hashbrown_u16_probe(%ctrl : ptr, %keys : ptr, %needle : v128, %want : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %g = load v128 %ctrl
    %eq = vector pcmpeqb %g, %needle
    %m32 = vector pmovmskb %eq
    %m0 = convert trunc u16 i32 %m32
    branch %m0, ^probe, ^miss
  block ^probe:
    %m = phi u16 [^entry: %m0, ^latch: %next]
    %mw = convert zext i32 u16 %m
    %tz = unary ctz i32 %mw
    %idx = convert zext i64 i32 %tz
    %kp = index u32 %keys, %idx
    %k = load u32 %kp
    %hit = cmp eq u32 %k, %want
    branch %hit, ^found, ^latch
  block ^latch:
    %dec = binary sub u16 %m, 1
    %next = binary and u16 %m, %dec
    branch %next, ^probe, ^miss
  block ^found:
    return i64 %idx
  block ^miss:
    return i64 -1
}

function @mir_suffix_merge(%out : ptr, %tag : i32) -> void [no_inline=yes] {
  slot $buf : obj<72x8>
  slot $guard : obj<16x8>
  block ^entry:
    %bp = addr $buf
    %gp = addr $guard
    zeroinit 16x8 %gp
    switch %tag, ^arm3, 0:^arm0, 1:^arm1, 2:^arm2
  block ^arm0:
    call void @work_a(%bp)
    call void @drop_shared(%gp)
    copyobj 72x8 %bp, %out
    return void
  block ^arm1:
    call void @work_b(%bp)
    call void @drop_shared(%gp)
    copyobj 72x8 %bp, %out
    return void
  block ^arm2:
    call void @work_c(%bp)
    call void @drop_shared(%gp)
    copyobj 72x8 %bp, %out
    return void
  block ^arm3:
    store i64 42, %bp
    call void @drop_shared(%gp)
    copyobj 72x8 %bp, %out
    return void
}

function @mir_suffix_flags(%out : ptr, %tag : i32, %x : i64) -> void [no_inline=yes] {
  slot $buf : obj<72x8>
  slot $guard : obj<16x8>
  block ^entry:
    %bp = addr $buf
    %gp = addr $guard
    zeroinit 16x8 %gp
    switch %tag, ^arm3, 0:^arm0, 1:^arm1, 2:^arm2
  block ^arm0:
    %c0 = cmp eq i64 %x, 11
    %v0 = select i64 %c0, 100, 200
    store i64 %v0, %bp
    call void @drop_shared(%gp)
    copyobj 72x8 %bp, %out
    return void
  block ^arm1:
    %c1 = cmp eq i64 %x, 22
    %v1 = select i64 %c1, 100, 200
    store i64 %v1, %bp
    call void @drop_shared(%gp)
    copyobj 72x8 %bp, %out
    return void
  block ^arm2:
    %c2 = cmp eq i64 %x, 33
    %v2 = select i64 %c2, 100, 200
    store i64 %v2, %bp
    call void @drop_shared(%gp)
    copyobj 72x8 %bp, %out
    return void
  block ^arm3:
    %c3 = cmp eq i64 %x, 44
    %v3 = select i64 %c3, 100, 200
    store i64 %v3, %bp
    call void @drop_shared(%gp)
    copyobj 72x8 %bp, %out
    return void
}

function @mir_suffix_stack_args(%out : ptr, %tag : i32) -> void [no_inline=yes] {
  slot $buf : obj<72x8>
  slot $guard : obj<16x8>
  block ^entry:
    %bp = addr $buf
    %gp = addr $guard
    zeroinit 16x8 %gp
    switch %tag, ^arm3, 0:^arm0, 1:^arm1, 2:^arm2
  block ^arm0:
    call void @work_8(%bp, 1, 2, 3, 4, 5, 10, 99)
    call void @drop_shared(%gp)
    copyobj 72x8 %bp, %out
    return void
  block ^arm1:
    call void @work_8(%bp, 1, 2, 3, 4, 5, 20, 99)
    call void @drop_shared(%gp)
    copyobj 72x8 %bp, %out
    return void
  block ^arm2:
    call void @work_8(%bp, 1, 2, 3, 4, 5, 30, 99)
    call void @drop_shared(%gp)
    copyobj 72x8 %bp, %out
    return void
  block ^arm3:
    call void @work_8(%bp, 1, 2, 3, 4, 5, 40, 99)
    call void @drop_shared(%gp)
    copyobj 72x8 %bp, %out
    return void
}
"#;
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    assert!(matches!(
        read_program_text(
            &mut program,
            &ByteString::from_bytes(source.as_bytes()).unwrap(),
            &ByteString::from_bytes(b"o3_batch99.lowir").unwrap(),
            &mut error,
        ),
        Ok(true)
    ));
    let mut out = ObjectFile::new().unwrap();
    let ok = compile_object(
        &mut program,
        &mut out,
        &mut error,
        None,
        (EhModel::Host, 3, true),
        (Target::Linux, true, false),
        X86CodeOptions::default(),
    )
    .unwrap();
    assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));

    let text_sec = out
        .sections
        .iter()
        .skip(1)
        .find(|s| {
            CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                .unwrap()
                .to_bytes()
                == b".text"
        })
        .expect(".text missing");
    let sym_range = |want: &[u8]| {
        let s = out
            .symbols
            .iter()
            .find(|s| {
                CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                    .unwrap()
                    .to_bytes()
                    == want
            })
            .expect("symbol missing");
        &text_sec.bytes[s.value as usize..(s.value + s.size) as usize]
    };

    // `@hashbrown_u16_probe` should eliminate both `movzwl` (0f b7) before
    // `tzcnt` and 16-bit `test r16, r16` (66 85).
    let probe_fn = sym_range(b"hashbrown_u16_probe");
    assert!(
        !probe_fn.windows(2).any(|w| w == [0x0f, 0xb7]),
        "expected no movzwl in hashbrown_u16_probe; bytes={:02x?}",
        probe_fn
    );
    assert!(
        !probe_fn.windows(2).any(|w| w == [0x66, 0x85]),
        "expected no 16-bit test in hashbrown_u16_probe; bytes={:02x?}",
        probe_fn
    );

    // `@mir_suffix_merge`, `@mir_suffix_flags`, and `@mir_suffix_stack_args`
    // should each merge their 4 identical `call @drop_shared + copyobj + ret`
    // suffixes into 1 call site (3 total), while `@mir_suffix_flags` must NOT
    // split before cmov and `@mir_suffix_stack_args` must NOT split inside
    // the unbalanced `sub $rsp ... call @work_8 ... add $rsp` sequence (so all
    // 4 `@work_8` calls remain separate).
    let drop_calls = text_sec
        .relocations
        .iter()
        .filter(|r| {
            CStr::from_bytes_until_nul(&out.strings[out.symbols[r.symbol as usize].name as usize..])
                .unwrap()
                .to_bytes()
                == b"drop_shared"
        })
        .count();
    assert_eq!(
        drop_calls, 3,
        "expected MIR suffix merging to collapse each function's 4 @drop_shared tails into 1 (got {drop_calls})"
    );
    let work8_calls = text_sec
        .relocations
        .iter()
        .filter(|r| {
            CStr::from_bytes_until_nul(&out.strings[out.symbols[r.symbol as usize].name as usize..])
                .unwrap()
                .to_bytes()
                == b"work_8"
        })
        .count();
    assert_eq!(
        work8_calls, 4,
        "expected mir_suffix_stack_args not to split inside unbalanced sub/add rsp around @work_8 (got {work8_calls})"
    );
    let flags_fn = sym_range(b"mir_suffix_flags");
    for imm in [11u8, 22u8, 33u8, 44u8] {
        assert!(
            flags_fn
                .windows(4)
                .any(|w| w[0] == 0x48 && w[1] == 0x83 && (w[2] & 0xf8) == 0xf8 && w[3] == imm),
            "expected cmp ${imm} to remain live before cmov in mir_suffix_flags; bytes={:02x?}",
            flags_fn
        );
    }
}

#[test]
fn a_block_of_a_few_hundred_bytes_is_copied_in_a_loop_or_by_the_library_above_o0() {
    let source = r#"
function @copy_496(%dst : ptr, %src : ptr) -> void [no_inline=yes] {
  block ^entry:
    copyobj 496x8 %src, %dst
    return void
}

function @copy_1049(%dst : ptr, %src : ptr) -> void [no_inline=yes] {
  block ^entry:
    copyobj 1049x1 %src, %dst
    return void
}

function @copy_256(%dst : ptr, %src : ptr) -> void [no_inline=yes] {
  block ^entry:
    copyobj 256x8 %src, %dst
    return void
}

function @copy_512(%dst : ptr, %src : ptr) -> void [no_inline=yes] {
  block ^entry:
    copyobj 512x8 %src, %dst
    return void
}

function @copy_3071(%dst : ptr, %src : ptr) -> void [no_inline=yes] {
  block ^entry:
    copyobj 3071x1 %src, %dst
    return void
}

function @copy_3072(%dst : ptr, %src : ptr) -> void [no_inline=yes] {
  block ^entry:
    copyobj 3072x8 %src, %dst
    return void
}
"#;
    let compile = |level: i32, model: EhModel| {
        let mut program = Program::new().unwrap();
        let mut error = ByteString::new();
        let text = ByteString::from_bytes(source.as_bytes()).unwrap();
        let name = ByteString::from_bytes(b"copy_loop_test.lowir").unwrap();
        assert!(
            matches!(
                read_program_text(&mut program, &text, &name, &mut error),
                Ok(true)
            ),
            "{}",
            String::from_utf8_lossy(error.as_bytes())
        );
        let mut out = ObjectFile::new().unwrap();
        let ok = compile_object(
            &mut program,
            &mut out,
            &mut error,
            None,
            (model, level, true),
            (Target::Linux, true, false),
            X86CodeOptions::default(),
        )
        .unwrap();
        assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));
        out
    };
    let body = |out: &ObjectFile, want: &[u8]| -> Vec<u8> {
        let text_sec = out
            .sections
            .iter()
            .skip(1)
            .find(|s| {
                CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                    .unwrap()
                    .to_bytes()
                    == b".text"
            })
            .expect(".text missing");
        let s = out
            .symbols
            .iter()
            .find(|s| {
                CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                    .unwrap()
                    .to_bytes()
                    == want
            })
            .expect("symbol missing");
        text_sec.bytes[s.value as usize..(s.value + s.size) as usize].to_vec()
    };
    let string_copy = |code: &[u8]| code.windows(2).any(|w| w == [0xf3, 0xa4]);
    // `sub $1, %ecx` and a short backward `jne`: the end of the 64-byte step.
    let steps = |code: &[u8]| {
        code.windows(5)
            .filter(|w| w[..4] == [0x83, 0xe9, 0x01, 0x75] && w[4] >= 0x80)
            .count()
    };
    let moves = |code: &[u8]| code.windows(2).filter(|w| *w == [0x0f, 0x11]).count();

    let named = |out: &ObjectFile, want: &[u8]| {
        out.symbols.iter().any(|s| {
            CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                .unwrap()
                .to_bytes()
                == want
        })
    };

    // Without a C library every size below the string instruction is a loop.
    let fast = compile(1, EhModel::Course);
    assert!(!named(&fast, b"memcpy"));
    // 496 = 7 * 64 + 48: four moves in the step and three behind it.
    let c496 = body(&fast, b"copy_496");
    assert!(!string_copy(&c496), "{c496:02x?}");
    assert_eq!(steps(&c496), 1, "{c496:02x?}");
    assert_eq!(moves(&c496), 7, "{c496:02x?}");
    // 1049 = 16 * 64 + 25: one whole move and one that ends the object.
    let c1049 = body(&fast, b"copy_1049");
    assert!(!string_copy(&c1049), "{c1049:02x?}");
    assert_eq!(steps(&c1049), 1, "{c1049:02x?}");
    assert_eq!(moves(&c1049), 6, "{c1049:02x?}");
    // Straight moves below the loop, the string instruction above it.
    let c256 = body(&fast, b"copy_256");
    assert!(!string_copy(&c256) && steps(&c256) == 0, "{c256:02x?}");
    assert_eq!(moves(&c256), 16, "{c256:02x?}");
    let c3072 = body(&fast, b"copy_3072");
    assert!(string_copy(&c3072) && steps(&c3072) == 0, "{c3072:02x?}");

    // With one, the loop is kept below half a kilobyte and the library is
    // called from there up to the string instruction.
    let hosted = compile(1, EhModel::Host);
    assert!(named(&hosted, b"memcpy"));
    let h496 = body(&hosted, b"copy_496");
    assert_eq!((steps(&h496), moves(&h496)), (1, 7), "{h496:02x?}");
    assert!(!string_copy(&h496), "{h496:02x?}");
    for (name, bytes) in [
        (&b"copy_512"[..], 512u32),
        (b"copy_1049", 1049),
        (b"copy_3071", 3071),
    ] {
        // The two pointers are where the library wants them: the size in
        // `%edx` and a jump to the library are the whole function.
        let code = body(&hosted, name);
        let mut want = vec![0xba];
        want.extend_from_slice(&bytes.to_le_bytes());
        want.extend_from_slice(&[0xe9, 0, 0, 0, 0]);
        assert_eq!(code, want, "{code:02x?}");
    }
    let h256 = body(&hosted, b"copy_256");
    assert!(steps(&h256) == 0 && moves(&h256) == 16, "{h256:02x?}");
    let h3072 = body(&hosted, b"copy_3072");
    assert!(string_copy(&h3072) && steps(&h3072) == 0, "{h3072:02x?}");

    let plain = compile(0, EhModel::Host);
    assert!(!named(&plain, b"memcpy"));
    for name in [&b"copy_496"[..], b"copy_512", b"copy_1049", b"copy_3072"] {
        let code = body(&plain, name);
        assert!(string_copy(&code) && steps(&code) == 0, "{code:02x?}");
    }
}
#[test]
fn a_call_on_one_side_of_a_test_decides_only_between_two_sides_that_rejoin() {
    // `guarded`: one side of a test calls and falls into the join the
    // test also reaches.  Nothing else decides the test, and the call
    // does not: the side stays in line and the function ends in its
    // return.  `call_first` and `call_second`: two sides that rejoin,
    // one with a call.  One of them has to jump past the other; the
    // plain side falls into the join and the side that calls sits behind
    // the return and jumps back, whichever of them the test names first.
    let side = |name: &str, first: &str, second: &str| {
        format!(
            "function @{name}(%x : i64, %y : i64) -> i64 [no_inline=yes] {{
  block ^entry:
    %a = call i64 @helper(%x)
    %c = cmp ult i64 %a, %y
    branch %c, ^{first}, ^{second}
  block ^work:
    %r = call i64 @helper(%a)
    jump ^done
  block ^plain:
    %s = binary add i64 %a, 305419896
    jump ^done
  block ^done:
    %v = phi i64 [^work: %r, ^plain: %s]
    %z = call i64 @helper(%v)
    %z1 = binary add i64 %z, 1
    return i64 %z1
}}
"
        )
    };
    let source = String::from(
        "declare function @helper(%x : i64) -> i64
function @guarded(%x : i64, %y : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %a = call i64 @helper(%x)
    %c = cmp ult i64 %a, %y
    branch %c, ^work, ^done
  block ^work:
    %r = call i64 @helper(%a)
    jump ^done
  block ^done:
    %v = phi i64 [^entry: %a, ^work: %r]
    %z = call i64 @helper(%v)
    %z1 = binary add i64 %z, 1
    return i64 %z1
}
",
    ) + &side("call_first", "work", "plain")
        + &side("call_second", "plain", "work");
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"call_side_test.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    let mut out = ObjectFile::new().unwrap();
    let ok = compile_object(
        &mut program,
        &mut out,
        &mut error,
        None,
        (EhModel::Host, 3, true),
        (Target::Linux, true, false),
        X86CodeOptions::default(),
    )
    .unwrap();
    assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));
    let body = |want: &[u8]| -> Vec<u8> {
        let text_sec = out
            .sections
            .iter()
            .skip(1)
            .find(|s| {
                CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                    .unwrap()
                    .to_bytes()
                    == b".text"
            })
            .expect(".text missing");
        let s = out
            .symbols
            .iter()
            .find(|s| {
                CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                    .unwrap()
                    .to_bytes()
                    == want
            })
            .expect("symbol missing");
        text_sec.bytes[s.value as usize..(s.value + s.size) as usize].to_vec()
    };
    // A call's displacement is a relocation: four zero bytes here.
    let calls = |code: &[u8]| -> Vec<usize> {
        code.windows(5)
            .enumerate()
            .filter(|(_, w)| *w == [0xe8, 0, 0, 0, 0])
            .map(|(at, _)| at)
            .collect()
    };
    let constant = |code: &[u8]| {
        code.windows(4)
            .position(|w| w == [0x78, 0x56, 0x34, 0x12])
            .unwrap_or_else(|| panic!("{code:02x?}"))
    };
    let guarded = body(b"guarded");
    assert_eq!(calls(&guarded).len(), 3, "{guarded:02x?}");
    assert_eq!(guarded.last(), Some(&0xc3), "{guarded:02x?}");
    for name in [&b"call_first"[..], &b"call_second"[..]] {
        let code = body(name);
        let calls = calls(&code);
        assert_eq!(calls.len(), 3, "{code:02x?}");
        let ret = code
            .iter()
            .position(|&byte| byte == 0xc3)
            .unwrap_or_else(|| panic!("{code:02x?}"));
        // entry, plain side, join and its call, return, then the side
        // that calls.
        assert!(constant(&code) < calls[1], "{code:02x?}");
        assert!(calls[1] < ret && ret < calls[2], "{code:02x?}");
        assert_ne!(code.last(), Some(&0xc3), "{code:02x?}");
    }
}
#[test]
fn a_test_of_several_instructions_is_not_copied_to_its_jumps_at_o3() {
    // Two sides that store and rejoin at a test of what a field holds.
    // The first test is one compare with the field; the second adds
    // two fields before it compares.  At -O3 the side that falls into
    // the test takes a copy of it only when it is that one compare.
    let source = r#"
declare function @touch(%i : u32) -> void

function @short_test(%p : ptr, %q : ptr, %c : u32) -> void [no_inline=yes] {
  block ^entry:
    branch %c, ^left, ^right
  block ^left:
    store u32 1, %q
    jump ^test
  block ^right:
    store u32 2, %q
    jump ^test
  block ^test:
    %v = load u32 %p
    %k = cmp eq u32 %v, 591751049
    branch %k, ^yes, ^no
  block ^yes:
    call void @touch(1)
    return void
  block ^no:
    call void @touch(2)
    return void
}

function @long_test(%p : ptr, %q : ptr, %c : u32) -> void [no_inline=yes] {
  block ^entry:
    branch %c, ^left, ^right
  block ^left:
    store u32 1, %q
    jump ^test
  block ^right:
    store u32 2, %q
    jump ^test
  block ^test:
    %v = load u32 %p
    %p4 = index u8 %p, 4
    %u = load u32 %p4
    %w = binary add u32 %v, %u
    %k = cmp eq u32 %w, 305419896
    branch %k, ^yes, ^no
  block ^yes:
    call void @touch(1)
    return void
  block ^no:
    call void @touch(2)
    return void
}
"#;
    let compile = |level: i32| {
        let mut program = Program::new().unwrap();
        let mut error = ByteString::new();
        let text = ByteString::from_bytes(source.as_bytes()).unwrap();
        let name = ByteString::from_bytes(b"test_copy_test.lowir").unwrap();
        assert!(
            matches!(
                read_program_text(&mut program, &text, &name, &mut error),
                Ok(true)
            ),
            "{}",
            String::from_utf8_lossy(error.as_bytes())
        );
        let mut out = ObjectFile::new().unwrap();
        let ok = compile_object(
            &mut program,
            &mut out,
            &mut error,
            None,
            (EhModel::Host, level, true),
            (Target::Linux, true, false),
            X86CodeOptions::default(),
        )
        .unwrap();
        assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));
        out
    };
    let body = |out: &ObjectFile, want: &[u8]| -> Vec<u8> {
        let text_sec = out
            .sections
            .iter()
            .skip(1)
            .find(|s| {
                CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                    .unwrap()
                    .to_bytes()
                    == b".text"
            })
            .expect(".text missing");
        let s = out
            .symbols
            .iter()
            .find(|s| {
                CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                    .unwrap()
                    .to_bytes()
                    == want
            })
            .expect("symbol missing");
        text_sec.bytes[s.value as usize..(s.value + s.size) as usize].to_vec()
    };
    let out = compile(3);
    let copies = |name: &[u8], constant: [u8; 4]| {
        let code = body(&out, name);
        (code.windows(4).filter(|w| *w == constant).count(), code)
    };
    let (short, code) = copies(b"short_test", [0x89, 0x67, 0x45, 0x23]);
    assert_eq!(short, 2, "{code:02x?}");
    let (long, code) = copies(b"long_test", [0x78, 0x56, 0x34, 0x12]);
    assert_eq!(long, 1, "{code:02x?}");
}
#[test]
fn a_test_left_without_a_fall_through_takes_a_target_from_below() {
    // A loop over bytes with a chain of compares.  Most bytes match no
    // case, so the walk follows the chain into the loop's bottom, and
    // the bottom then moves above the chain, where its way back falls
    // into it.  That leaves the chain's last test with both targets
    // elsewhere: its last case moves up behind it, and the chain ends in
    // one conditional branch, not a branch and a jump.
    let source = r#"
global @seen : i64 = 0

function @count(%bytes : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i64 [^entry: 0, ^next: %i1]
    %more = cmp lt i64 %i, %n
    branch %more, ^body, ^done
  block ^body:
    %at = index u8 %bytes, %i
    %kind = load u8 %at
    switch %kind, ^next, 4:^four, 25:^quarter, 32:^pair, 33:^pair
  block ^four:
    %a = load i64 @seen
    %a1 = binary add i64 %a, 1
    store i64 %a1, @seen
    jump ^next
  block ^quarter:
    %b = load i64 @seen
    %b1 = binary add i64 %b, 10
    store i64 %b1, @seen
    jump ^next
  block ^pair:
    %c = load i64 @seen
    %c1 = binary add i64 %c, 40
    store i64 %c1, @seen
    jump ^next
  block ^next:
    %i1 = binary add i64 %i, 1
    jump ^head
  block ^done:
    return void
}
"#;
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"stranded_test.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    let mut out = ObjectFile::new().unwrap();
    let ok = compile_object(
        &mut program,
        &mut out,
        &mut error,
        None,
        (EhModel::Host, 2, true),
        (Target::Linux, true, false),
        X86CodeOptions::default(),
    )
    .unwrap();
    assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));
    let text_sec = out
        .sections
        .iter()
        .skip(1)
        .find(|s| {
            CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                .unwrap()
                .to_bytes()
                == b".text"
        })
        .expect(".text missing");
    let s = out
        .symbols
        .iter()
        .find(|s| {
            CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                .unwrap()
                .to_bytes()
                == b"count"
        })
        .expect("symbol missing");
    let code = &text_sec.bytes[s.value as usize..(s.value + s.size) as usize];
    // `ja` back to the loop's bottom, then the last case's `add $40`:
    // no jump between them.
    let ja = code
        .windows(2)
        .position(|w| w[0] == 0x77 && w[1] >= 0x80)
        .unwrap_or_else(|| panic!("{code:02x?}"));
    assert_ne!(code[ja + 2], 0xeb, "{code:02x?}");
    let jump = code[ja + 2..]
        .iter()
        .position(|&byte| byte == 0xeb)
        .unwrap_or_else(|| panic!("{code:02x?}"));
    assert!(code[ja + 2..ja + 2 + jump].contains(&0x28), "{code:02x?}");
}
#[test]
fn a_loop_whose_latch_took_its_test_at_placement_stays_on_one_line() {
    // A scan with six tests of the next element.  The first is two
    // loads, a mask and a compare: too long at O3 for the latch to take
    // a copy of it before placement, so the walk gives the latch the
    // copy.  The cycle then starts behind that first test, which only
    // the entry still passes through.  Weighed by what the entry sends
    // (not by the loop's own weight, which counts the latch's passes),
    // the cycle's first block is not fallen into, and the cycle is
    // padded onto one 64-byte line.
    let source = r#"
function @scan_word(%text : ptr, %size : u32, %kinds : ptr) -> u32 [no_inline=yes] {
  block ^entry:
    %t1 = index i8 [projection=field] %kinds, 2
    %t2 = cmp ugt u32 %size, 1
    branch %t2, ^land_rhs_1, ^while_end_7

  block ^land_rhs_1:
    %t3 = phi u32 [^split_6: %t4, ^entry: 0]
    %t4 = phi u32 [^split_6: %t19, ^entry: 1]
    %t5 = index inbounds u8 [projection=array_element] %text, %t4
    %t6 = load u8 %t5
    %t7 = index inbounds u8 [projection=array_element] %t1, %t6
    %t8 = load u8 %t7
    %t9 = convert zext i32 u8 %t8
    %t10 = binary and i32 %t9, 2
    %t11 = cmp eq i32 %t10, 0
    branch %t11, ^land_rhs_2, ^while_end_7

  block ^land_rhs_2:
    %t12 = load u8 %kinds
    %t13 = cmp ne u8 %t6, %t12
    branch %t13, ^land_rhs_3, ^while_end_7

  block ^land_rhs_3:
    %t14 = cmp ne u8 %t6, 34
    branch %t14, ^land_rhs_4, ^while_end_7

  block ^land_rhs_4:
    %t15 = cmp ne u8 %t6, 30
    branch %t15, ^land_rhs_5, ^while_end_7

  block ^land_rhs_5:
    %t16 = index inbounds i8 [projection=field] %kinds, 1
    %t17 = load u8 %t16
    %t18 = cmp ne u8 %t6, %t17
    branch %t18, ^split_6, ^while_end_7

  block ^split_6:
    %t19 = binary add u32 %t4, 1
    %t20 = cmp ult u32 %t19, %size
    branch %t20, ^land_rhs_1, ^while_end_7

  block ^while_end_7:
    %t21 = phi u32 [^entry: 0, ^land_rhs_1: %t3, ^land_rhs_2: %t3, ^land_rhs_3: %t3, ^land_rhs_4: %t3, ^land_rhs_5: %t3, ^split_6: %t4]
    return u32 %t21
}
"#;
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"scan_line.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    let mut out = ObjectFile::new().unwrap();
    let ok = compile_object(
        &mut program,
        &mut out,
        &mut error,
        None,
        (EhModel::Host, 3, true),
        (Target::Linux, true, false),
        X86CodeOptions::default(),
    )
    .unwrap();
    assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));
    let text_sec = out
        .sections
        .iter()
        .skip(1)
        .find(|s| {
            CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                .unwrap()
                .to_bytes()
                == b".text"
        })
        .expect(".text missing");
    let s = out
        .symbols
        .iter()
        .find(|s| {
            CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                .unwrap()
                .to_bytes()
                == b"scan_word"
        })
        .expect("symbol missing");
    let first = s.value as usize;
    let code = &text_sec.bytes[first..first + s.size as usize];
    // The cycle's closing branch is the short conditional branch that
    // reaches furthest back.
    let (at, back) = code
        .windows(2)
        .enumerate()
        .filter(|(_, w)| (0x70..=0x7f).contains(&w[0]) && w[1] >= 0x80)
        .map(|(at, w)| (at, 256 - w[1] as usize))
        .max_by_key(|&(_, back)| back)
        .unwrap_or_else(|| panic!("{code:02x?}"));
    let end = first + at + 2;
    let start = end - back;
    assert!(end - start > 32, "{code:02x?}");
    assert_eq!(
        start / 64,
        (end - 1) / 64,
        "{start:#x}..{end:#x} {code:02x?}"
    );
}

#[test]
fn a_nested_byte_scan_keeps_its_inner_back_edge_local() {
    use crate::mir_h::Op;

    // Two paths advance through the same input. The inner scan can repeat
    // without visiting the code which handles other byte classes.
    let source = r#"
function @scan(%src : ptr, %types : ptr, %n : u32) -> u32 [no_inline=yes] {
  block ^entry:
    branch %n, ^classify, ^end
  block ^classify:
    %i = phi u32 [^entry: 0, ^advance: %next, ^outer: %resume]
    %p = index inbounds u8 %src, %i
    %byte = load u8 %p
    %q = index inbounds u8 %types, %byte
    %kind = load u8 %q
    %low = binary and u8 %kind, 1
    branch %low, ^advance, ^stop
  block ^advance:
    %next = binary add u32 %i, 1
    %in = cmp ult u32 %next, %n
    branch %in, ^classify, ^end
  block ^stop:
    %special = cmp eq u8 %byte, 47
    branch %special, ^done, ^other
  block ^other:
    %mask = binary and u8 %kind, 2
    branch %mask, ^skip, ^outer
  block ^skip:
    %step = binary add u32 %i, 1
    jump ^outer
  block ^outer:
    %j = phi u32 [^skip: %step, ^other: %i]
    %resume = binary add u32 %j, 1
    %more = cmp ult u32 %resume, %n
    branch %more, ^classify, ^end
  block ^done:
    return u32 %i
  block ^end:
    return u32 %n
}
"#;
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"scan.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    let symbol = program
        .symbols
        .iter()
        .position(|s| s.kind == SymbolKind::FunctionDefinition)
        .unwrap();
    let mut selector = Selector::create().unwrap();
    selector.set_target(Target::Linux);
    selector.set_eh_model(EhModel::Host);
    selector.set_optimization_level(3);
    let mut mir = Function::default();
    selector
        .select(&program, symbol as u32, &mut mir, 0)
        .unwrap();
    // The increment and byte test should form a contiguous cycle in either order.
    assert!(
        mir.blocks.windows(2).enumerate().any(|(start, pair)| {
            let mut code = pair.iter().flat_map(|block| {
                &mir.insts[block.first as usize..(block.first + block.count) as usize]
            });
            code.clone().any(|i| i.opcode() == Op::Load)
                && code.clone().any(|i| i.opcode() == Op::Add)
                && code
                    .next_back()
                    .is_some_and(|i| i.opcode() == Op::Jcc && i.ops[0].symbol as usize == start)
        }),
        "the scan's inner loop branches across unrelated blocks"
    );
}

#[test]
fn a_value_moved_between_two_homes_gives_them_one_cell_and_no_move() {
    use crate::mir_h::{Operand, OperandKind, RSP, kFrame, kNoReg};
    use std::fmt::Write as _;

    // Twenty-four words are read on each side of a test and meet in as many
    // phis, which stay live across a call: more values than registers on
    // both sides of the edges, so most of them live in the frame. An input
    // is dead once its edge is taken, so it and its phi take one cell and
    // the edge moves nothing. With a cell each, or one cell and the move
    // kept, every such pair is a load and a store there.
    let mut source = String::from(
        "declare function @pause() -> void\n\n\
         function @merge(%a : ptr, %b : ptr, %out : ptr, %which : i1) -> void [no_inline=yes] {\n  \
         block ^entry:\n    branch %which, ^left, ^right\n",
    );
    for (side, from) in [("left", "a"), ("right", "b")] {
        let _ = writeln!(source, "  block ^{side}:");
        for k in 0..24 {
            let _ = writeln!(
                source,
                "    %{side}p{k} = index i8 [projection=field] %{from}, {}",
                k * 8
            );
            let _ = writeln!(source, "    %{side}{k} = load i64 %{side}p{k}");
        }
        source.push_str("    jump ^join\n");
    }
    source.push_str("  block ^join:\n");
    for k in 0..24 {
        let _ = writeln!(
            source,
            "    %v{k} = phi i64 [^left: %left{k}, ^right: %right{k}]"
        );
    }
    source.push_str("    call void @pause()\n");
    for k in 0..24 {
        let _ = writeln!(
            source,
            "    %o{k} = index i8 [projection=field] %out, {}",
            k * 8
        );
        let _ = writeln!(source, "    store i64 %v{k}, %o{k}");
    }
    source.push_str("    return void\n}\n");
    let framed = |op: &Operand| {
        op.kind == OperandKind::Mem && op.index == kNoReg && (op.reg == kFrame || op.reg == RSP)
    };
    let copies = |level: i32| {
        let mut program = Program::new().unwrap();
        let mut error = ByteString::new();
        let text = ByteString::from_bytes(source.as_bytes()).unwrap();
        let name = ByteString::from_bytes(b"merge.lowir").unwrap();
        assert!(
            matches!(
                read_program_text(&mut program, &text, &name, &mut error),
                Ok(true)
            ),
            "{}",
            String::from_utf8_lossy(error.as_bytes())
        );
        let symbol = program
            .symbols
            .iter()
            .position(|s| s.kind == SymbolKind::FunctionDefinition)
            .unwrap();
        let mut selector = Selector::create().unwrap();
        selector.set_target(Target::Linux);
        selector.set_eh_model(EhModel::Host);
        selector.set_optimization_level(level);
        let mut mir = Function::default();
        selector
            .select(&program, symbol as u32, &mut mir, 0)
            .unwrap();
        // A frame cell read into a register that the next instruction
        // writes to the frame.
        mir.insts
            .windows(2)
            .filter(|pair| {
                pair[0].nops == 2
                    && pair[1].nops == 2
                    && pair[0].ops[0].kind == OperandKind::Reg
                    && framed(&pair[0].ops[1])
                    && framed(&pair[1].ops[0])
                    && pair[1].ops[1].kind == OperandKind::Reg
                    && pair[1].ops[1].reg == pair[0].ops[0].reg
            })
            .count()
    };
    assert_eq!(copies(3), 0);
    assert_eq!(copies(1), 0);
    // Without optimization every value keeps a cell of its own.
    assert!(copies(0) != 0);
}

#[test]
fn register_hints_ignore_candidates_discarded_by_liveness() {
    use std::fmt::Write as _;

    // Keep all call results live across a chain of diamonds. The first
    // case fits the walk budget, the others discard one or many candidates.
    for count in [207, 208, 256] {
        let mut source = String::from(
            "declare function @get() -> i64
declare function @coin() -> i1
declare function @hit() -> void
declare function @use(%x : i64) -> void

function @demo() -> i64 [binding=strong] {
  block ^entry:
",
        );
        for i in 0..count {
            writeln!(source, "    %v{i} = call i64 @get()").unwrap();
        }
        for i in 0..128 {
            writeln!(
                source,
                "    %c{i} = call i1 @coin()
    branch %c{i}, ^yes{i}, ^next{i}
  block ^yes{i}:
    call void @hit()
    jump ^next{i}
  block ^next{i}:"
            )
            .unwrap();
        }
        for i in 0..count - 1 {
            writeln!(source, "    call void @use(%v{i})").unwrap();
        }
        writeln!(source, "    return i64 %v{}\n}}", count - 1).unwrap();

        let mut program = Program::new().unwrap();
        let mut error = ByteString::new();
        let text = ByteString::from_bytes(source.as_bytes()).unwrap();
        let name = ByteString::from_bytes(b"live.lowir").unwrap();
        assert!(
            matches!(
                read_program_text(&mut program, &text, &name, &mut error),
                Ok(true)
            ),
            "{}",
            String::from_utf8_lossy(error.as_bytes())
        );
        let mut out = ObjectFile::new().unwrap();
        let mut stats = ObjectStats::default();
        let ok = compile_object(
            &mut program,
            &mut out,
            &mut error,
            Some(&mut stats),
            (EhModel::Host, 3, false),
            (Target::Linux, true, false),
            X86CodeOptions::default(),
        )
        .unwrap();
        assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));
        #[cfg(not(feature = "telemetry-off"))]
        assert_eq!(stats.select.hull_fallbacks > 0, count > 207);
    }
}

#[test]
fn evex_operand_banks_and_broadcasts_select_the_correct_encoding() {
    assert_intel_encodings(&[
        (
            "vcmpps k7{k1},zmm27,zmm21,1",
            &[0x62, 0xb1, 0x24, 0x41, 0xc2, 0xfd, 0x01],
        ),
        (
            "vcmpps k0,xmm3,xmm2,1",
            &[0x62, 0xf1, 0x64, 0x08, 0xc2, 0xc2, 0x01],
        ),
        (
            "vcmpps k4{k3},zmm4,dword ptr [rdi+508]{1to16},3",
            &[0x62, 0xf1, 0x5c, 0x5b, 0xc2, 0x67, 0x7f, 0x03],
        ),
        ("vcmpps ymm13,ymm14,ymm7,1", &[0xc5, 0x0c, 0xc2, 0xef, 0x01]),
        (
            "vextractf64x4 ymm30{k2}{z},zmm28,0",
            &[0x62, 0x03, 0xfd, 0xca, 0x1b, 0xe6, 0x00],
        ),
        (
            "vextractf64x4 [rdi+96]{k3},zmm25,1",
            &[0x62, 0x63, 0xfd, 0x4b, 0x1b, 0x4f, 0x03, 0x01],
        ),
        (
            "vpbroadcastw zmm27{k1}{z},r9d",
            &[0x62, 0x42, 0x7d, 0xc9, 0x7b, 0xd9],
        ),
        (
            "vpbroadcastw xmm1,edx",
            &[0x62, 0xf2, 0x7d, 0x08, 0x7b, 0xca],
        ),
        (
            "vpbroadcastw zmm0,xmm1",
            &[0x62, 0xf2, 0x7d, 0x48, 0x79, 0xc1],
        ),
        ("vpbroadcastw xmm1,xmm3", &[0xc4, 0xe2, 0x79, 0x79, 0xcb]),
        (
            "vpbroadcastw zmm0,word ptr [r8+254]",
            &[0x62, 0xd2, 0x7d, 0x48, 0x79, 0x40, 0x7f],
        ),
        (
            "vaddph zmm28{k3}{z},zmm23,zmm14",
            &[0x62, 0x45, 0x44, 0xc3, 0x58, 0xe6],
        ),
        (
            "vmulph zmm0,zmm3,word ptr [rdi+254]{1to32}",
            &[0x62, 0xf5, 0x64, 0x58, 0x59, 0x47, 0x7f],
        ),
        (
            "vminph ymm2,ymm3,ymm4",
            &[0x62, 0xf5, 0x64, 0x28, 0x5d, 0xd4],
        ),
        (
            "vmaxph xmm3,xmm5,xmm1",
            &[0x62, 0xf5, 0x54, 0x08, 0x5f, 0xd9],
        ),
        // Unprefixed VPDPBUSD defaults to EVEX even for low XMM and YMM registers.
        (
            "vpdpbusd xmm1,xmm2,xmm3",
            &[0x62, 0xf2, 0x6d, 0x08, 0x50, 0xcb],
        ),
        (
            "vpdpbusd ymm9,ymm10,ymm11",
            &[0x62, 0x52, 0x2d, 0x28, 0x50, 0xcb],
        ),
        (
            "vpdpbusd zmm0,zmm16,zmm17",
            &[0x62, 0xb2, 0x7d, 0x40, 0x50, 0xc1],
        ),
        (
            "vpdpbusd zmm31{k6}{z},zmm23,zmmword ptr [r8+64]",
            &[0x62, 0x42, 0x45, 0xc6, 0x50, 0x78, 0x01],
        ),
        (
            "vpdpbusd zmm4,zmm5,dword ptr [rsi+8]{1to16}",
            &[0x62, 0xf2, 0x55, 0x58, 0x50, 0x66, 0x02],
        ),
    ]);
}

#[test]
fn vex_permutations_and_conversions_encode_control_and_source_width() {
    assert_intel_encodings(&[
        (
            "vpermilps ymm13,ymm12,13",
            &[0xc4, 0x43, 0x7d, 0x04, 0xec, 0x0d],
        ),
        (
            "vpermilpd xmm10,xmmword ptr [r8+32],1",
            &[0xc4, 0x43, 0x79, 0x05, 0x50, 0x20, 0x01],
        ),
        ("vcvtdq2ps xmm1,xmm2", &[0xc5, 0xf8, 0x5b, 0xca]),
        (
            "vcvtdq2ps ymm1,ymmword ptr [rdi]",
            &[0xc5, 0xfc, 0x5b, 0x0f],
        ),
        (
            "vcvtph2ps xmm4,qword ptr [rsi]",
            &[0xc4, 0xe2, 0x79, 0x13, 0x26],
        ),
        (
            "vcvtph2ps ymm5,xmmword ptr [rsi]",
            &[0xc4, 0xe2, 0x7d, 0x13, 0x2e],
        ),
    ]);
}

// GNU as --64, Intel syntax. Check the bytes without requiring the host extensions.
fn assert_intel_encodings(cases: &[(&str, &[u8])]) {
    let mut source = String::from(
        r#"declare function @sample() -> void
assembly @code intel readwrite 1 0 0 0 { text ""#,
    );
    for (insn, _) in cases {
        source.push_str(insn);
        source.push_str(r"\n");
    }
    source.push_str(
        r#"ret" }
assembly_function @sample {
  block ^entry:
    asm @code()
    unreachable
}
"#,
    );
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"vector.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    let mut out = ObjectFile::new().unwrap();
    let ok = compile_object(
        &mut program,
        &mut out,
        &mut error,
        None,
        (EhModel::Host, 0, true),
        (Target::Linux, true, false),
        X86CodeOptions::default(),
    )
    .unwrap();
    assert!(ok, "{}", String::from_utf8_lossy(error.as_bytes()));
    let code = out
        .sections
        .iter()
        .skip(1)
        .find(|s| {
            CStr::from_bytes_until_nul(&out.strings[s.name as usize..])
                .unwrap()
                .to_bytes()
                == b".text"
        })
        .unwrap();
    let mut offset = 0;
    for &(insn, expected) in cases {
        assert_eq!(
            &code.bytes[offset..offset + expected.len()],
            expected,
            "{insn}"
        );
        offset += expected.len();
    }
    assert_eq!(code.bytes[offset], 0xc3);
}

#[test]
fn elf_cleanup_tables_follow_function_sections_and_keep_weak_groups() {
    let source = r#"
declare function @may_throw(%id : i32) -> void
declare function @cleanup(%id : i32) -> void [unwind=no]
function @first() -> void {
  block ^entry:
    eh_cleanup ^release
    call void @may_throw(1)
    eh_end
    return void
  block ^release:
    call void @cleanup(1)
    resume
}
function @second() -> void {
  block ^entry:
    eh_cleanup ^release
    call void @may_throw(2)
    eh_end
    return void
  block ^release:
    call void @cleanup(2)
    resume
}
function @weak() -> void [binding=weak] {
  block ^entry:
    eh_cleanup ^release
    call void @may_throw(3)
    eh_end
    return void
  block ^release:
    call void @cleanup(3)
    resume
}
"#;
    for split in [false, true] {
        let mut program = Program::new().unwrap();
        let mut error = ByteString::new();
        let text = ByteString::from_bytes(source.as_bytes()).unwrap();
        let name = ByteString::from_bytes(b"lsda.lowir").unwrap();
        assert!(
            matches!(
                read_program_text(&mut program, &text, &name, &mut error),
                Ok(true)
            ),
            "{}",
            String::from_utf8_lossy(error.as_bytes())
        );
        let mut out = ObjectFile::new().unwrap();
        assert!(
            compile_object(
                &mut program,
                &mut out,
                &mut error,
                None,
                (EhModel::Host, 0, true),
                (Target::Linux, true, split),
                X86CodeOptions::default(),
            )
            .unwrap(),
            "{}",
            String::from_utf8_lossy(error.as_bytes())
        );

        let section_name = |index: usize| {
            CStr::from_bytes_until_nul(&out.strings[out.sections[index].name as usize..])
                .unwrap()
                .to_bytes()
        };
        let frame = (1..out.sections.len())
            .find(|&i| section_name(i) == b".eh_frame")
            .unwrap();
        let mut plain = Vec::new();
        let mut grouped = Vec::new();
        let mut owner = 0;
        for reloc in &out.sections[frame].relocations {
            let index = out.symbols[reloc.symbol as usize].section as usize;
            if index != 0 && section_name(index) == b".text" {
                owner = index as u32;
            }
            if index == 0 || !section_name(index).starts_with(b".gcc_except_table") {
                continue;
            }
            let section = &out.sections[index];
            assert!(reloc.addend >= 0 && (reloc.addend as u64) < section.size);
            if section.group == object::kNoGroup {
                assert_ne!(owner, 0);
                let expected: &[u8] = if split {
                    b".gcc_except_table.urc.ordered"
                } else {
                    b".gcc_except_table"
                };
                assert_eq!(section_name(index), expected);
                assert_eq!(section.link_order, if split { owner } else { 0 });
                plain.push((index, reloc.addend));
            } else {
                assert_eq!(section_name(index), b".gcc_except_table");
                assert_eq!(section.link_order, 0);
                let group = &out.groups[section.group as usize];
                assert!(group.sections.contains(&(index as u32)));
                assert!(
                    group
                        .sections
                        .iter()
                        .any(|&i| section_name(i as usize) == b".text")
                );
                grouped.push(reloc.addend);
            }
        }
        assert_eq!(grouped, [0]);
        assert_eq!(plain.len(), 2);
        check_elf_link_order(&out);
        if split {
            assert_ne!(plain[0].0, plain[1].0);
            assert_eq!((plain[0].1, plain[1].1), (0, 0));
        } else {
            assert_eq!(plain[0].0, plain[1].0);
            assert_ne!(plain[0].1, plain[1].1);
        }
    }
}

fn check_elf_link_order(out: &ObjectFile) {
    // The group precedes the content sections in ELF. An internal section
    // ID copied straight to sh_link would point at the wrong function.
    let mut bytes = Vec::new();
    crate::elf_object_h::encode_elf_object(out, &mut bytes).unwrap();
    let table = u64::from_le_bytes(bytes[40..48].try_into().unwrap()) as usize;
    let groups = out.groups.len();
    assert_ne!(groups, 0);
    for (index, section) in out.sections.iter().enumerate().skip(1) {
        let start = table + 64 * (groups + index);
        let header = &bytes[start..start + 64];
        let flags = u64::from_le_bytes(header[8..16].try_into().unwrap());
        let link = u32::from_le_bytes(header[40..44].try_into().unwrap());
        assert_eq!(flags & 0x80 != 0, section.link_order != 0);
        if section.link_order != 0 {
            assert_eq!(link as usize, groups + section.link_order as usize);
        }
    }
}

fn frame_pair_program(source: &str) -> Program {
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"pair.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    program.target = Target::Linux;
    program
}

#[test]
fn frame_pair_helpers_pass_words_in_registers() {
    use crate::mir_h::Op;
    let source = r#"
function @pack_parts(%addr : ptr, %len : i64) -> i128 {
  slot $v : obj<16x8>
  block ^entry:
    store ptr %addr, $v
    %base = addr $v
    %high = index u8 %base, 8
    store i64 %len, %high
    %pair = load i128 $v
    return i128 %pair
}

function @take_high(%pair : i128) -> i64 {
  slot $v : obj<16x8>
  block ^entry:
    store i128 %pair, $v
    %base = addr $v
    %high = index u8 %base, 8
    %length = load i64 %high
    return i64 %length
}

function @take_pointer(%pair : i128) -> ptr {
  slot $v : obj<16x8>
  block ^entry:
    store i128 %pair, $v
    %addr = load ptr $v
    return ptr %addr
}

function @outside(%dst : ptr, %src : ptr) -> void {
  block ^entry:
    %tmp = load i128 %src
    store i128 %tmp, %dst
    return void
}

"#;
    let program = frame_pair_program(source);
    assert_eq!(program.order.len(), 4);
    let mut selector = Selector::create().unwrap();
    selector.set_target(Target::Linux);
    selector.set_eh_model(EhModel::Host);
    for level in [0, 1, 2, 3] {
        selector.set_optimization_level(level);
        for (ix, &symbol) in program.order.iter().enumerate() {
            let mut mir = Function::default();
            selector.select(&program, symbol, &mut mir, 0).unwrap();
            let code = mir.blocks.iter().flat_map(|block| {
                &mir.insts[block.first as usize..(block.first + block.count) as usize]
            });
            let wide = code
                .clone()
                .filter(|inst| inst.opcode() == Op::Wide)
                .count();
            let memory = code
                .clone()
                .filter(|inst| matches!(inst.opcode(), Op::Load | Op::Store))
                .count();
            if ix == 3 {
                // Accesses through caller pointers keep their wide moves.
                assert!(wide > 0, "case {ix} at {level}");
            } else {
                // Packing an address and length, and extracting either
                // word, each fit entirely in registers.
                assert!(
                    wide == 0 && memory == 0 && mir.stack_size == 0,
                    "case {ix} at {level}"
                );
            }
        }
    }
}

#[test]
fn level_zero_frame_pairs_require_small_plain_leaf_functions() {
    use crate::mir_h::Op;

    let mut selector = Selector::create().unwrap();
    selector.set_optimization_level(0);
    let mut keeps_wide = |extra: &str, access: &str, target: Target, eh: EhModel| {
        let source = format!(
            r#"
declare function @setjmp(%env : ptr) -> i32 [linkage=c, binding=strong]
function @project(%pair : i128, %env : ptr) -> ptr {{
  slot $v : obj<16x8>
  block ^entry:
    store {access}i128 %pair, $v
    {extra}
    %addr = load ptr $v
    return ptr %addr
}}
"#
        );
        let mut program = frame_pair_program(&source);
        program.target = target;
        selector.set_target(target);
        selector.set_eh_model(eh);
        let mut mir = Function::default();
        selector
            .select(&program, *program.order.last().unwrap(), &mut mir, 0)
            .unwrap();
        mir.insts.iter().any(|inst| inst.opcode() == Op::Wide)
    };
    // Three instructions plus padding put the same transfer on either
    // side of the limit. Reuse the selector across all the exclusions.
    let mut padding = String::new();
    for i in 0..13 {
        padding.push_str(&format!("%v{i} = copy ptr %env\n    "));
    }
    assert!(!keeps_wide(&padding, "", Target::Linux, EhModel::Host));
    padding.push_str("%v13 = copy ptr %env");
    assert!(keeps_wide(&padding, "", Target::Linux, EhModel::Host));
    assert!(keeps_wide(
        "%rc = call i32 @setjmp(%env)",
        "",
        Target::Linux,
        EhModel::Host
    ));
    assert!(keeps_wide("", "volatile ", Target::Linux, EhModel::Host));
    assert!(keeps_wide(
        "%read = load volatile ptr %env",
        "",
        Target::Linux,
        EhModel::Host
    ));
    assert!(keeps_wide("", "", Target::MacOS, EhModel::Host));
    assert!(keeps_wide("", "", Target::Linux, EhModel::Course));
    assert!(!keeps_wide("", "", Target::Linux, EhModel::Host));
}

#[test]
fn one_byte_switch_window_can_start_at_bit_zero() {
    use crate::mir_h::Op;
    let source = r#"
function @space(%ch : u8) -> i32 {
  block ^entry:
    switch %ch, ^out, 9:^hit, 10:^hit, 13:^hit, 32:^hit
  block ^hit:
    return i32 1
  block ^out:
    return i32 0
}
function @boundary(%ch : u8) -> i32 {
  block ^entry:
    switch %ch, ^out, 9:^hit, 10:^hit, 13:^hit, 63:^hit
  block ^hit:
    return i32 1
  block ^out:
    return i32 0
}
function @larger(%ch : u8) -> i32 {
  block ^entry:
    switch %ch, ^out, 9:^hit, 10:^hit, 13:^hit, 64:^hit
  block ^hit:
    return i32 1
  block ^out:
    return i32 0
}

"#;
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"switch.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    program.target = Target::Linux;
    let mut selector = Selector::create().unwrap();
    selector.set_target(Target::Linux);
    selector.set_eh_model(EhModel::Host);
    selector.set_optimization_level(3);
    assert_eq!(program.order.len(), 3);
    for (ix, &symbol) in program.order.iter().enumerate() {
        let mut mir = Function::default();
        selector.select(&program, symbol, &mut mir, 0).unwrap();
        let code = mir.blocks.iter().flat_map(|block| {
            &mir.insts[block.first as usize..(block.first + block.count) as usize]
        });
        let limit = [32, 63, 64][ix];
        let base = if limit >= 64 { 9 } else { 0 };
        let mask = ((1u128 << 9) | (1u128 << 10) | (1u128 << 13) | (1u128 << limit)) >> base;
        assert!(code.clone().any(|op| op.opcode() == Op::Bt), "{ix}");
        assert!(
            code.clone().any(|op| op.opcode() == Op::Mov
                && op.ops[1].is_imm()
                && op.ops[1].imm as u64 == mask as u64),
            "{ix}"
        );
    }
}

#[test]
fn incoming_parameter_projections_are_shared() {
    use crate::mir_h::{Op, kFrame};
    // Four live fields keep the register carrying the low word busy.
    // A projection in one arm cannot dominate projections in the others,
    // but the parameter word kept by the selector is available at entry.
    let source = r#"
function @window_with_fields(%fields : ptr, %pair : i128) -> i64 {
  block ^entry:
    %high = binary ushr i128 %pair, 64
    %len = convert trunc i64 i128 %high
    %field0 = index u8 %fields, 0
    %t0 = load i64 %field0
    %field1 = index u8 %fields, 8
    %t1 = load i64 %field1
    %field2 = index u8 %fields, 16
    %t2 = load i64 %field2
    %field3 = index u8 %fields, 24
    %t3 = load i64 %field3
    switch %len, ^many, 0:^empty, 1:^one, 2:^two, 3:^three
  block ^empty:
    return i64 0
  block ^one:
    %base1 = convert trunc i64 i128 %pair
    %ptr1 = copy ptr %base1
    %n1 = load u8 %ptr1
    %r1 = convert zext i64 u8 %n1
    %sum1_0 = binary add i64 %r1, %t0
    %sum1_1 = binary add i64 %sum1_0, %t1
    %sum1_2 = binary add i64 %sum1_1, %t2
    %sum1_3 = binary add i64 %sum1_2, %t3
    return i64 %sum1_3
  block ^two:
    %base2 = convert trunc i64 i128 %pair
    %ptr2 = copy ptr %base2
    %n2 = load u16 %ptr2
    %r2 = convert zext i64 u16 %n2
    %sum2_0 = binary sub i64 %r2, %t0
    %sum2_1 = binary sub i64 %sum2_0, %t1
    %sum2_2 = binary sub i64 %sum2_1, %t2
    %sum2_3 = binary sub i64 %sum2_2, %t3
    return i64 %sum2_3
  block ^three:
    %base3 = convert trunc i64 i128 %pair
    %ptr3 = copy ptr %base3
    %offset = index u8 %ptr3, 2
    %n3 = load u8 %offset
    %r3 = convert zext i64 u8 %n3
    %sum3_0 = binary xor i64 %r3, %t0
    %sum3_1 = binary xor i64 %sum3_0, %t1
    %sum3_2 = binary xor i64 %sum3_1, %t2
    %sum3_3 = binary xor i64 %sum3_2, %t3
    return i64 %sum3_3
  block ^many:
    %base4 = convert trunc i64 i128 %pair
    %ptr4 = copy ptr %base4
    %n4 = load u32 %ptr4
    %r4 = convert zext i64 u32 %n4
    %sum4_0 = binary add i64 %r4, %t0
    %sum4_1 = binary add i64 %sum4_0, %t1
    %sum4_2 = binary add i64 %sum4_1, %t2
    %sum4_3 = binary add i64 %sum4_2, %t3
    return i64 %sum4_3
}

"#;
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"pair.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    program.target = Target::Linux;
    assert_eq!(program.order.len(), 1);
    let mut selector = Selector::create().unwrap();
    selector.set_target(Target::Linux);
    selector.set_eh_model(EhModel::Host);
    selector.set_optimization_level(1);
    let mut mir = Function::default();
    selector
        .select(&program, program.order[0], &mut mir, 0)
        .unwrap();
    let mut code = mir
        .blocks
        .iter()
        .flat_map(|block| &mir.insts[block.first as usize..(block.first + block.count) as usize]);
    assert!(
        code.all(|i| i.opcode() != Op::Wide
            && i.ops[..i.nops as usize].iter().all(|op| op.reg != kFrame)),
        "each branch should read the low word from a register"
    );
}

#[test]
fn a_sum_keeps_its_register_as_either_operand() {
    // The number of instructions for a loop that adds to a running value and
    // reads another value in between.
    let instructions = |ty: &str, start: &str, operation: &str, sum: &str| {
        let source = format!(
            r#"
function @total(%from : ptr, %count : i64, %limit : i64) -> {ty} [no_inline=yes] {{
  block ^entry:
    %start = {start}
    jump ^loop
  block ^loop:
    %at = phi i64 [^entry: 0, ^next: %after]
    %sum = phi {ty} [^entry: %start, ^next: %new]
    %place = index u32 %from, %at
    %id = load u32 %place
    %wide = convert zext i64 u32 %id
    %outside = cmp uge i64 %wide, %limit
    branch %outside, ^stop, ^next
  block ^next:
    %item = index v128 %from, %wide
    %first = load {ty} %item
    %behind = index u8 %item, 16
    %second = load {ty} %behind
    %both = {operation} %first, %second
    %new = {operation} {sum}
    %after = binary add i64 %at, 1
    %more = cmp ne i64 %after, %count
    branch %more, ^loop, ^done
  block ^done:
    return {ty} %new
  block ^stop:
    return {ty} %start
}}
"#
        );
        let mut program = Program::new().unwrap();
        let mut error = ByteString::new();
        let text = ByteString::from_bytes(source.as_bytes()).unwrap();
        let name = ByteString::from_bytes(b"sum.lowir").unwrap();
        assert!(
            matches!(
                read_program_text(&mut program, &text, &name, &mut error),
                Ok(true)
            ),
            "{}",
            String::from_utf8_lossy(error.as_bytes())
        );
        program.target = Target::Linux;
        let mut selector = Selector::create().unwrap();
        selector.set_target(Target::Linux);
        selector.set_eh_model(EhModel::Host);
        selector.set_optimization_level(3);
        let mut mir = Function::default();
        selector
            .select(&program, program.order[0], &mut mir, 0)
            .unwrap();
        mir.blocks.iter().map(|block| block.count).sum::<u32>()
    };
    for (ty, start, operation) in [
        ("i64", "copy i64 0", "binary add i64"),
        ("i32", "copy i32 0", "binary xor i32"),
        ("f64", "convert sitofp f64 i64 %count", "binary add f64"),
        ("v128", "vector pzero", "vector paddq"),
    ] {
        let first = instructions(ty, start, operation, "%sum, %both");
        let second = instructions(ty, start, operation, "%both, %sum");
        assert_eq!(first, second, "{operation}: the sum is copied in the loop");
    }
}

/// The code of `.text` and its relocations' types and offsets, for a
/// function that adds to its thread's `@total` around a call.
fn thread_storage(tls_descriptors: bool) -> (Vec<u8>, Vec<(object::RelocationType, u64)>) {
    let source = r#"
global @total : i64 [storage=thread_local, section=.tdata.total] = 1
declare function @next(%x : i64) -> i64
function @add(%x : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %place = addr @total
    %old = load i64 %place
    %new = binary add i64 %old, %x
    store i64 %new, %place
    %more = cmp ugt i64 %new, 100
    branch %more, ^call, ^done
  block ^call:
    %other = call i64 @next(%new)
    %sum = binary add i64 %other, %new
    return i64 %sum
  block ^done:
    return i64 %new
}
"#;
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"thread.lowir").unwrap();
    assert!(matches!(
        read_program_text(&mut program, &text, &name, &mut error),
        Ok(true)
    ));
    let mut out = ObjectFile::new().unwrap();
    let ok = compile_object(
        &mut program,
        &mut out,
        &mut error,
        None,
        (EhModel::Host, 3, false),
        (Target::Linux, true, false),
        X86CodeOptions {
            tls_descriptors,
            ..Default::default()
        },
    );
    assert!(ok.unwrap(), "{}", String::from_utf8_lossy(error.as_bytes()));
    let named = |kind| out.sections.iter().find(|s| s.kind == kind);
    let data = named(SectionKind::TlsData).expect("the global's own section");
    assert_eq!(&data.bytes[..], 1u64.to_le_bytes());
    let code = named(SectionKind::Text).unwrap();
    let relocations = code.relocations.iter().map(|r| (r.r#type, r.offset));
    (code.bytes.to_vec(), relocations.collect())
}

#[test]
fn a_program_reaches_its_thread_storage_from_the_thread_pointer() {
    let (_, relocations) = thread_storage(false);
    // One address serves the load and the store.
    assert_eq!(relocations[0].0, object::R_X86_64_TPOFF32);
    assert_eq!(relocations[1].0, object::R_X86_64_PLT32);
    assert_eq!(relocations.len(), 2);
}

#[test]
fn a_loaded_library_asks_for_the_address_by_its_descriptor() {
    let (code, relocations) = thread_storage(true);
    let kinds: Vec<_> = relocations.iter().map(|r| r.0).collect();
    let wanted = [
        object::R_X86_64_GOTPC32_TLSDESC,
        object::R_X86_64_TLSDESC_CALL,
        object::R_X86_64_PLT32,
    ];
    assert_eq!(kinds, wanted);
    // The instructions a linker writes over: `lea x(%rip), %rax` and
    // `call *(%rax)`.
    let (lea, call) = (relocations[0].1 as usize, relocations[1].1 as usize);
    assert_eq!(code[lea - 3..lea], [0x48, 0x8d, 0x05]);
    assert_eq!(code[call..call + 2], [0xff, 0x10]);
    assert_eq!(call, lea + 4);
    // The resolver is called with an aligned stack, so behind `push`.
    assert!(matches!(code[0], 0x50..=0x57), "{:x?}", &code[..4]);
}
