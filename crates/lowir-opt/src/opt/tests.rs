use crate::compat::byte_string::ByteString;
use crate::lowir_program_h::Program;
use crate::lowir_text_reader_cpp::read_program_text;
use crate::lowir_text_writer_cpp::write_program;
use crate::optimizer_h::{OptimizerOptions, call_library_for_long_copies, optimize_program};

fn optimize(source: &str) -> String {
    optimize_for_target(source, false)
}

fn optimize_for_target(source: &str, split_integer_reductions: bool) -> String {
    let mut program = Program::new().unwrap();
    let mut error = ByteString::new();
    let text = ByteString::from_bytes(source.as_bytes()).unwrap();
    let name = ByteString::from_bytes(b"test.lowir").unwrap();
    assert!(
        matches!(
            read_program_text(&mut program, &text, &name, &mut error),
            Ok(true)
        ),
        "{}",
        String::from_utf8_lossy(error.as_bytes())
    );
    let opts = OptimizerOptions {
        level: 3,
        split_integer_reductions,
        verify_passes: true,
        ..Default::default()
    };
    optimize_program(&mut program, &opts, None).unwrap();
    let mut text = ByteString::new();
    write_program(&program, &mut text).unwrap();
    String::from_utf8(text.as_bytes().to_vec()).unwrap()
}

#[path = "integer_patterns/tests.rs"]
mod integer_patterns;
#[path = "jump_threading/tests.rs"]
mod jump_threading;
#[path = "loop_vectorizer/tests.rs"]
mod loop_vectorizer;

#[test]
fn join_adjacent_fields_in_bounded_result_storage() {
    let source = "
function @pair(%out : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=8], %lo : u32, %hi : i32) -> void {
  block ^entry:
    store u32 %lo, %out
    %p = index u8 %out, 4
    store i32 %hi, %p
    return void
}";
    let output = optimize(source);
    assert!(
        output.contains("store i64") && output.contains("shl"),
        "{output}"
    );
    let ordinary = source.replace(
        " [pass=indirect_result, alias=exclusive_result, object_bytes=8]",
        "",
    );
    let output = optimize(&ordinary);
    assert!(!output.contains("store i64"), "{output}");
}

#[test]
fn promote_word_spanning_two_copies() {
    let read = "
function @read(%a : i64, %b : i64) -> i64 {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    %q = index u8 %p, 8
    %r = index u8 %p, 4
    store i64 %a, %p
    store i64 %b, %q
    %x = load i64 %r
    return i64 %x
}";
    let output = optimize(read);
    assert!(
        !output.contains("slot $")
            && output.contains("ushr i64 %a, 32")
            && output.contains("shl i64 %b, 32"),
        "{output}"
    );
    let output = optimize(&read.replace("%p, 4", "%p, 3"));
    assert!(output.contains("load i64"), "{output}");
}

#[test]
fn preserve_outer_halves_of_split_store() {
    let output = optimize(
        "
function @write(%a : i64, %b : i64, %x : i64, %out : ptr) -> void {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    %q = index u8 %p, 8
    %r = index u8 %p, 4
    store i64 %a, %p
    store i64 %b, %q
    store i64 %x, %r
    copyobj 16x8 %p, %out
    return void
}",
    );
    assert!(
        !output.contains("slot $")
            && output.contains("and i64 %a, 4294967295")
            && output.contains("and i64 %b, -4294967296")
            && output.matches("store i64").count() == 2,
        "{output}"
    );
}

#[test]
fn branch_through_negated_comparison_preserves_the_hot_edge() {
    let source = "
declare function @missing() -> void
declare function @present() -> void
function @negated(%byte : u8) -> void {
  block ^entry:
    %is_tag = cmp eq u8 %byte, 3
    %bit = convert trunc i1 i64 %is_tag
    %other = unary not i1 %bit
    branch likely %other, ^miss, ^hit
  block ^miss:
    call void @missing()
    return void
  block ^hit:
    call void @present()
    return void
}";
    for (before, after) in [("likely ", "unlikely "), ("unlikely ", "likely "), ("", "")] {
        let output = optimize(&source.replace("likely ", before));
        assert!(
            output.contains(&format!("branch {after}%is_tag, ^hit, ^miss")),
            "{output}"
        );
        assert!(
            !output.contains("unary not") && !output.contains("convert trunc"),
            "{output}"
        );
    }
}

#[test]
fn share_slots_with_indirect_call_argument() {
    // Regression for share_nonescaping_slots: an indirect call whose callee TempId
    // exceeds program.symbols.len() passing a stack slot must not index symbols[].
    let source = "
function @read_only(%p : ptr) -> i32 [no_inline=yes] {
  block ^entry:
    %v = load i32 %p
    return i32 %v
}
function @use_indirect(%fn_slot : ptr, %flag : i32, %x : i64) -> i32 {
  slot $a : obj<32x8>
  slot $b : obj<32x8>
  slot $esc : obj<32x8>
  block ^entry:
    %pa = addr $a
    %pb = addr $b
    %pe = addr $esc
    %t1 = binary add i64 %x, 1
    %t2 = binary add i64 %t1, 2
    %t3 = binary add i64 %t2, 3
    %t4 = binary add i64 %t3, 4
    %t5 = binary add i64 %t4, 5
    %fp = load ptr %fn_slot
    store i64 %t5, %pe
    %r0 = call i32 %fp(%pe) as (%p : ptr) -> i32
    %c = cmp ne i32 %flag, 0
    branch %c, ^first, ^second
  block ^first:
    store i64 %t5, %pa
    %r1 = call i32 @read_only(%pa)
    %s1 = binary add i32 %r0, %r1
    return i32 %s1
  block ^second:
    store i64 %t5, %pb
    %r2 = call i32 @read_only(%pb)
    %s2 = binary add i32 %r0, %r2
    return i32 %s2
}";
    let output = optimize(source);
    assert!(output.contains("call i32 %"), "{output}");
    // $a and $b are disjoint non-escaping slots and share one 32-byte slot; $esc stays separate.
    assert_eq!(output.matches("slot $").count(), 2, "{output}");
}

#[test]
fn devirtualize_i128_wide_pointer_vtable() {
    let mut padding = String::new();
    for i in 0..85usize {
        let prev = if i == 0 {
            "%seed".to_string()
        } else {
            format!("%a{}", i - 1)
        };
        let op = if i % 2 == 0 { "xor" } else { "add" };
        padding.push_str(&format!(
            "    %a{i} = binary {op} i64 {prev}, {}\n",
            (i * 7 + 3)
        ));
    }
    let source = format!(
        "
function @pred_eq(%ctx : ptr, %idx : i64) -> i1 [binding=internal] {{
  block ^entry:
    %target = load i64 %ctx
    %eq = cmp eq i64 %idx, %target
    %bit = convert trunc i1 i64 %eq
    return i1 %bit
}}
global @pred_vtable : obj<16x8> [binding=internal, storage=readonly] = {{
    i64 16
    ptr addr @pred_eq
}}
function @find_i128(%n : i64, %seed : i64, %wide : i128) -> i64 [binding=internal, inline_hint=yes] {{
  block ^entry:
{padding}    %bias = binary and i64 %a84, 1
    %data_i = convert trunc i64 i128 %wide
    %ctx = copy ptr %data_i
    %vt_hi = binary ushr i128 %wide, 64
    %vt_i = convert trunc i64 i128 %vt_hi
    %vtable = copy ptr %vt_i
    jump ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^step: %next]
    %done = cmp uge i64 %i, %n
    branch %done, ^miss, ^body
  block ^body:
    %slot = index u8 %vtable, 8
    %fp = load ptr %slot
    %hit = call i1 %fp(%ctx, %i) as (%c : ptr, %k : i64) -> i1
    branch %hit, ^found, ^step
  block ^step:
    %next = binary add i64 %i, 1
    jump ^loop
  block ^found:
    %res = binary add i64 %i, %bias
    return i64 %res
  block ^miss:
    return i64 -1
}}
function @caller_a(%n : i64, %seed : i64, %target : i64) -> i64 [no_inline=yes] {{
  slot $ctx : i64
  block ^entry:
    %p = addr $ctx
    store i64 %target, %p
    %pi = copy i64 %p
    %pz = convert zext i128 i64 %pi
    %vt = addr @pred_vtable
    %vi = copy i64 %vt
    %vz = convert zext i128 i64 %vi
    %vs = binary shl i128 %vz, 64
    %wide = binary or i128 %pz, %vs
    %r = call i64 @find_i128(%n, %seed, %wide)
    return i64 %r
}}
function @caller_b(%n : i64, %seed : i64, %target : i64) -> i64 [no_inline=yes] {{
  slot $ctx : i64
  block ^entry:
    %p = addr $ctx
    store i64 %target, %p
    %pi = copy i64 %p
    %pz = convert zext i128 i64 %pi
    %vt = addr @pred_vtable
    %vi = copy i64 %vt
    %vz = convert zext i128 i64 %vi
    %vs = binary shl i128 %vz, 64
    %wide = binary or i128 %pz, %vs
    %r = call i64 @find_i128(%n, %seed, %wide)
    return i64 %r
}}"
    );
    let output = optimize(&source);
    assert!(!output.contains("call i64 @find_i128"), "{output}");
    assert!(!output.contains("call i1 %"), "{output}");
}

#[test]
fn tail_merge_pre_inline_collapses_drop_ladders() {
    let source = r#"
declare function @free_buf(%p : ptr) -> void
declare function @step(%p : ptr, %x : i64) -> i64
function @drop_buf(%p : ptr) -> void [binding=internal, inline_hint=yes] {
  block ^entry:
    %cap_p = index u8 %p, 8
    %cap = load i64 %cap_p
    %nz = cmp ne i64 %cap, 0
    branch %nz, ^do_free, ^done
  block ^do_free:
    %ptr = load ptr %p
    call void @free_buf(%ptr)
    jump ^done
  block ^done:
    return void
}
function @scalar_ladder(%x : i64) -> i64 [no_inline=yes] {
  slot $v1 : obj<16x8>
  slot $v2 : obj<16x8>
  slot $v3 : obj<16x8>
  slot $r1 : i64
  slot $r2 : i64
  slot $r3 : i64
  slot $r4 : i64
  block ^entry:
    %p1 = addr $v1
    %s1 = call i64 @step(%p1, %x)
    %c1 = cmp ne i64 %s1, 0
    branch %c1, ^e1, ^n1
  block ^n1:
    %p2 = addr $v2
    %s2 = call i64 @step(%p2, %x)
    %c2 = cmp ne i64 %s2, 0
    branch %c2, ^e2, ^n2
  block ^n2:
    %p3 = addr $v3
    %s3 = call i64 @step(%p3, %x)
    %c3 = cmp ne i64 %s3, 0
    branch %c3, ^e3, ^ok
  block ^ok:
    store i64 %s3, $r4
    %ok3 = addr $v3
    call void @drop_buf(%ok3)
    %ok2 = addr $v2
    call void @drop_buf(%ok2)
    %ok1 = addr $v1
    call void @drop_buf(%ok1)
    %rv4 = load i64 $r4
    return i64 %rv4
  block ^e3:
    store i64 3, $r3
    %e33 = addr $v3
    call void @drop_buf(%e33)
    %e32 = addr $v2
    call void @drop_buf(%e32)
    %e31 = addr $v1
    call void @drop_buf(%e31)
    %rv3 = load i64 $r3
    return i64 %rv3
  block ^e2:
    store i64 2, $r2
    %e22 = addr $v2
    call void @drop_buf(%e22)
    %e21 = addr $v1
    call void @drop_buf(%e21)
    %rv2 = load i64 $r2
    return i64 %rv2
  block ^e1:
    store i64 1, $r1
    %e11 = addr $v1
    call void @drop_buf(%e11)
    %rv1 = load i64 $r1
    return i64 %rv1
}
function @indirect_ladder(%out : ptr [pass=indirect_result], %x : i64) -> void [no_inline=yes] {
  slot $v1 : obj<16x8>
  slot $v2 : obj<16x8>
  slot $v3 : obj<16x8>
  slot $r1 : obj<24x8>
  slot $r2 : obj<24x8>
  slot $r3 : obj<24x8>
  block ^entry:
    %p1 = addr $v1
    %s1 = call i64 @step(%p1, %x)
    %c1 = cmp ne i64 %s1, 0
    branch %c1, ^e1, ^n1
  block ^n1:
    %p2 = addr $v2
    %s2 = call i64 @step(%p2, %x)
    %c2 = cmp ne i64 %s2, 0
    branch %c2, ^e2, ^n2
  block ^n2:
    %p3 = addr $v3
    %s3 = call i64 @step(%p3, %x)
    store i64 %s3, $r3
    %a3 = addr $v3
    call void @drop_buf(%a3)
    %a2 = addr $v2
    call void @drop_buf(%a2)
    %a1 = addr $v1
    call void @drop_buf(%a1)
    %src3 = addr $r3
    copyobj 24x8 %src3, %out
    return void
  block ^e2:
    store i64 2, $r2
    %b2 = addr $v2
    call void @drop_buf(%b2)
    %b1 = addr $v1
    call void @drop_buf(%b1)
    %src2 = addr $r2
    copyobj 24x8 %src2, %out
    return void
  block ^e1:
    store i64 1, $r1
    %c1a = addr $v1
    call void @drop_buf(%c1a)
    %src1 = addr $r1
    copyobj 24x8 %src1, %out
    return void
}
"#;
    let output = optimize(source);
    let scalar_fn = output
        .split("function @scalar_ladder")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    let indirect_fn = output
        .split("function @indirect_ladder")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        scalar_fn.matches("call void @free_buf").count() <= 3,
        "scalar drop ladder should collapse to <= 3 free_buf calls:\n{scalar_fn}"
    );
    assert!(
        indirect_fn.matches("call void @free_buf").count() <= 3,
        "indirect-result drop ladder should collapse to <= 3 free_buf calls:\n{indirect_fn}"
    );
}

#[test]
fn small_constant_memmove_lowers_overlap_safely() {
    let source = r#"
declare function @memmove(%dst : ptr, %src : ptr, %n : i64) -> ptr [linkage=c]
function @move8(%dst : ptr, %src : ptr) -> ptr [no_inline=yes] {
  block ^entry:
    %r = call ptr @memmove(%dst, %src, 8)
    return ptr %r
}
function @move24(%dst : ptr, %src : ptr) -> void [no_inline=yes] {
  block ^entry:
    %r = call ptr @memmove(%dst, %src, 24)
    return void
}
function @move_slot40(%dst : ptr, %x : i64) -> void [no_inline=yes] {
  slot $buf : obj<40x8>
  block ^entry:
    %p = addr $buf
    store i64 %x, %p
    %r = call ptr @memmove(%dst, %p, 40)
    return void
}
"#;
    let output = optimize(source);
    assert!(
        !output.contains("call ptr @memmove"),
        "expected constant small and non-escaping-slot memmove calls to lower:\n{output}"
    );
    assert!(
        !output.contains("slot $buf"),
        "expected non-escaping 40-byte slot memmove to become copyobj and promote away $buf:\n{output}"
    );
}

#[test]
fn sink_header_steps_and_combine_compare_logic() {
    let source = r#"
declare function @sink_hit(%idx : i64, %p : ptr) -> void

function @scan_multi_latch(%base : ptr, %end : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %empty = cmp eq ptr %base, %end
    branch %empty, ^done, ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^fast_latch: %inext, ^slow_latch: %inext]
    %p = phi ptr [^entry: %base, ^fast_latch: %pnext, ^slow_latch: %pnext]
    %inext = binary add i64 %i, 1
    %pnext = index u8 %p, 8
    %tag = load u8 %p
    %is_hit = cmp eq u8 %tag, 3
    branch %is_hit, ^slow_latch, ^fast_latch
  block ^slow_latch:
    call void @sink_hit(%i, %p)
    %more_s = cmp ne ptr %pnext, %end
    branch %more_s, ^loop, ^done
  block ^fast_latch:
    %more_f = cmp ne ptr %pnext, %end
    branch %more_f, ^loop, ^done
  block ^done:
    %res = phi i64 [^entry: 0, ^slow_latch: %inext, ^fast_latch: %inext]
    return i64 %res
}

function @cmp_or_and_fold(%a : u32, %b : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %lt = cmp ult u32 %a, %b
    %lt1 = convert trunc i1 i64 %lt
    %eq = cmp eq u32 %b, %a
    %eq1 = convert trunc i1 i64 %eq
    %le1 = binary or i1 %lt1, %eq1
    %le = convert zext i64 i1 %le1
    %gt = cmp ugt u32 %a, %b
    %ne = binary or i64 %lt, %gt
    %sum = binary add i64 %le, %ne
    return i64 %sum
}

function @array_elem_packed_eq(%arr : ptr, %idx : i64, %key : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %elem = index obj<40x8> %arr, %idx
    %m0 = load u32 %elem
    %k0 = convert trunc u32 i64 %key
    %c0 = cmp eq u32 %m0, %k0
    branch %c0, ^hi, ^no
  block ^hi:
    %p4 = index u8 %elem, 4
    %m1 = load u32 %p4
    %ks = binary ushr i64 %key, 32
    %k1 = convert trunc u32 i64 %ks
    %c1 = cmp eq u32 %m1, %k1
    branch %c1, ^yes, ^no
  block ^yes:
    return i64 1
  block ^no:
    return i64 0
}
"#;
    let output = optimize(source);
    let scan_fn = output
        .split("function @scan_multi_latch")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    let header_block = scan_fn
        .split("block ^loop:")
        .nth(1)
        .unwrap()
        .split("block ^")
        .next()
        .unwrap();
    assert!(
        !header_block.contains("binary add i64") && !header_block.contains("index u8"),
        "expected induction steps to sink out of loop header into latches:\n{scan_fn}"
    );

    let cmp_fn = output
        .split("function @cmp_or_and_fold")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        cmp_fn.contains("cmp ule u32") && cmp_fn.contains("cmp ne u32"),
        "expected (a<b)|(b==a) -> ule and (a<b)|(a>b) -> ne:\n{cmp_fn}"
    );
    assert!(
        !cmp_fn.contains("binary or"),
        "expected comparison ORs to fold completely:\n{cmp_fn}"
    );

    let eq_fn = output
        .split("function @array_elem_packed_eq")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        eq_fn.contains("load i64") && eq_fn.contains("cmp eq i64"),
        "expected dynamic object-array adjacent 32-bit loads to merge into load i64 + cmp eq i64:\n{eq_fn}"
    );
}

#[test]
fn sink_flagged_steps_nonzero_eq_and_unaligned_split_word() {
    let source = r#"
declare function @sink_hit(%idx : i64, %p : ptr) -> void

function @scan_flagged_body_step(%base : ptr, %end : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %empty = cmp eq ptr %base, %end
    branch %empty, ^done, ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^fast_latch: %inext, ^slow_latch: %inext]
    %p = phi ptr [^entry: %base, ^fast_latch: %pnext, ^slow_latch: %pnext]
    %tag = load u8 %p
    %is_zero = cmp eq u8 %tag, 0
    branch %is_zero, ^done, ^body
  block ^body:
    %inext = binary add nowrap i64 %i, 1
    %pnext = index u8 %p, 8
    %is_hit = cmp eq u8 %tag, 3
    branch %is_hit, ^slow_latch, ^fast_latch
  block ^slow_latch:
    call void @sink_hit(%i, %p)
    %more_s = cmp ne ptr %pnext, %end
    branch %more_s, ^loop, ^done
  block ^fast_latch:
    %more_f = cmp ne ptr %pnext, %end
    branch %more_f, ^loop, ^done
  block ^done:
    %res = phi i64 [^entry: 0, ^loop: %i, ^slow_latch: %inext, ^fast_latch: %inext]
    return i64 %res
}

function @find_nonnull_entry(%entries : ptr, %n : i64, %target_raw : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %target = copy nonnull ptr %target_raw
    %empty = cmp eq i64 %n, 0
    branch %empty, ^miss, ^loop
  block ^loop:
    %i = phi i64 [^entry: 0, ^cont: %ni]
    %ep = index ptr %entries, %i
    %p = load ptr %ep
    %is_null = cmp eq ptr %p, 0
    branch %is_null, ^cont, ^check_eq
  block ^check_eq:
    %p_nn = copy nonnull ptr %p
    %eq = cmp eq ptr %p_nn, %target
    branch %eq, ^hit, ^cont
  block ^cont:
    %ni = binary add nowrap i64 %i, 1
    %more = cmp ult i64 %ni, %n
    branch %more, ^loop, ^miss
  block ^hit:
    return i64 %i
  block ^miss:
    return i64 -1
}

function @option_unaligned_word(%x : i64) -> i64 [no_inline=yes] {
  slot $opt : obj<9x1>
  block ^entry:
    %base = addr $opt
    store i64 0, %base
    %p1 = index u8 %base, 1
    store i64 %x, %p1
    %w0 = load i64 %base
    %tag = convert trunc u8 i64 %w0
    %bad = cmp ne u8 %tag, 0
    branch %bad, ^fail, ^ok
  block ^ok:
    %lo = binary ushr i64 %w0, 8
    %p8 = index u8 %base, 8
    %hi8 = load u8 %p8
    %hi64 = convert zext i64 u8 %hi8
    %hi = binary shl i64 %hi64, 56
    %val = binary or i64 %lo, %hi
    return i64 %val
  block ^fail:
    return i64 0
}
"#;
    let output = optimize(source);

    let scan_fn = output
        .split("function @scan_flagged_body_step")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    let body_block = scan_fn
        .split("block ^body:")
        .nth(1)
        .unwrap()
        .split("block ^")
        .next()
        .unwrap();
    assert!(
        !body_block.contains("binary add") && !body_block.contains("index u8"),
        "expected no_wrap/body induction steps to sink into latches:\n{scan_fn}"
    );

    let find_fn = output
        .split("function @find_nonnull_entry")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        !find_fn.contains("cmp eq ptr %p, 0") && !find_fn.contains("cmp ne ptr %p, 0"),
        "expected (p != 0) && (p == nonnull_target) to fold away null check:\n{find_fn}"
    );

    let opt_fn = output
        .split("function @option_unaligned_word")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        !opt_fn.contains("slot $opt") && !opt_fn.contains("branch"),
        "expected 9-byte Option<[u8; 8]> unaligned i64 slot to promote and fold away tag branch:\n{opt_fn}"
    );
}

#[test]
fn lower_wide_index_disjoint_fields_cancel_sub_and_edge_latch_sink() {
    let source = r#"
function @wide_elem_eq(%arr : ptr, %idx : i64, %want : i64) -> i64 {
  block ^entry:
    %elem = index obj<40x8> %arr, %idx
    %a = load u32 %elem
    %want_lo = convert trunc u32 i64 %want
    %c0 = cmp eq u32 %a, %want_lo
    branch %c0, ^second, ^no
  block ^second:
    %p4 = index u8 %elem, 4
    %b = load u32 %p4
    %hi64 = binary ushr i64 %want, 32
    %want_hi = convert trunc u32 i64 %hi64
    %c1 = cmp eq u32 %b, %want_hi
    branch %c1, ^yes, ^no
  block ^yes:
    return i64 1
  block ^no:
    return i64 0
}

function @disjoint_zero_short_circuit(%x : i64, %out : ptr) -> i64 {
  block ^entry:
    %lo = convert trunc i32 i64 %x
    %c0 = cmp ne i32 %lo, 0
    branch %c0, ^nonzero, ^hi_check
  block ^hi_check:
    %hi = binary ushr i64 %x, 32
    %c1 = cmp eq i64 %hi, 0
    branch %c1, ^zero, ^nonzero
  block ^zero:
    store i64 7, %out
    return i64 7
  block ^nonzero:
    store i64 9, %out
    return i64 9
}

function @disjoint_zero_branchless(%x : i64) -> i64 {
  block ^entry:
    %lo = convert trunc i32 i64 %x
    %hi = binary ushr i64 %x, 32
    %c0 = cmp eq i32 %lo, 0
    %c1 = cmp eq i64 %hi, 0
    %both = binary and i64 %c0, %c1
    return i64 %both
}

function @cancel_sub_pattern(%end : i64, %cur : i64, %next : i64) -> i64 {
  block ^entry:
    %rem_cur = binary sub i64 %end, %cur
    %rem_next = binary sub i64 %end, %next
    %delta = binary sub i64 %rem_cur, %rem_next
    %back = binary sub i64 %end, %rem_next
    %sum = binary add i64 %delta, %back
    return i64 %sum
}

function @sink_obj_step_and_split_latch(%arr : ptr, %n : i64, %out : ptr) -> i64 {
  block ^entry:
    %c0 = cmp ult i64 0, %n
    branch %c0, ^loop, ^done
  block ^loop:
    %p = phi ptr [^entry: %arr, ^back_fast: %p_next, ^back_slow: %p_next]
    %i = phi i64 [^entry: 0, ^back_fast: %i_next, ^back_slow: %i_next]
    %p_next = index obj<8x4> %p, 1
    %i_next = binary add nowrap i64 %i, 1
    %tag = load u8 %p
    %is_hit = cmp eq u8 %tag, 3
    branch %is_hit, ^slow, ^fast
  block ^fast:
    %more_f = cmp ult i64 %i_next, %n
    branch %more_f, ^back_fast, ^done
  block ^back_fast:
    jump ^loop
  block ^slow:
    %p4 = index u8 %p, 4
    %pv = load u32 %p4
    %pv64 = convert zext i64 u32 %pv
    %acc = binary add i64 %i, %pv64
    store i64 %acc, %out
    %more_s = cmp ult i64 %i_next, %n
    branch %more_s, ^back_slow, ^done
  block ^back_slow:
    jump ^loop
  block ^done:
    return i64 0
}
"#;
    let output = optimize(source);

    let wide_fn = output
        .split("function @wide_elem_eq")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        wide_fn.contains("load i64")
            && wide_fn.contains("binary mul i64")
            && wide_fn.contains("index u8")
            && !wide_fn.contains("index obj<40x8>"),
        "expected wide_elem_eq to widen field compare then lower index obj<40x8>:\n{wide_fn}"
    );

    let sc_fn = output
        .split("function @disjoint_zero_short_circuit")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        !sc_fn.contains("ushr") && !sc_fn.contains("trunc"),
        "expected disjoint short-circuit zero test to fold into single i64 compare:\n{sc_fn}"
    );

    let bl_fn = output
        .split("function @disjoint_zero_branchless")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        bl_fn.contains("cmp eq i64 %x, 0") && !bl_fn.contains("ushr") && !bl_fn.contains("trunc"),
        "expected branchless disjoint zero compare to fold into cmp eq i64 %x, 0:\n{bl_fn}"
    );

    let sub_fn = output
        .split("function @cancel_sub_pattern")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    let sub_body = sub_fn.split("block ^entry:").nth(1).unwrap();
    assert!(
        !sub_body.contains("%end"),
        "expected (end - cur) - (end - next) and end - (end - next) to cancel %end:\n{sub_fn}"
    );

    let sink_fn = output
        .split("function @sink_obj_step_and_split_latch")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    let loop_hdr = sink_fn
        .split("block ^loop:")
        .nth(1)
        .unwrap()
        .split("block ^")
        .next()
        .unwrap();
    assert!(
        !loop_hdr.contains("index obj<8x4>") && !loop_hdr.contains("binary add"),
        "expected index obj<8x4> and add steps to sink into unwrapped split latches:\n{sink_fn}"
    );
}

#[test]
fn nonzero_ctz_through_trunc_zext_and_nested_loaded_bound() {
    let source = r#"
function @pmovmskb_ctz_nonzero(%v : v128) -> i32 {
  block ^entry:
    %m32 = vector pmovmskb %v
    %m16 = convert trunc u16 i32 %m32
    %nz = cmp ne u16 %m16, 0
    branch %nz, ^hit, ^miss
  block ^hit:
    %ext = convert zext i32 u16 %m16
    %seeded = binary or i32 %ext, 65536
    %tz = unary ctz i32 %seeded
    return i32 %tz
  block ^miss:
    return i32 16
}

function @phi_u16_ctz_nonzero(%m16 : u16) -> i32 {
  block ^entry:
    %nz = cmp ne u16 %m16, 0
    branch %nz, ^hit, ^miss
  block ^hit:
    %ext = convert zext i32 u16 %m16
    %seeded = binary or i32 %ext, 65536
    %tz = unary ctz i32 %seeded
    return i32 %tz
  block ^miss:
    return i32 16
}

function @pmovmskb_zext_i64(%v : v128) -> i64 {
  block ^entry:
    %m32 = vector pmovmskb %v
    %m16 = convert trunc u16 i32 %m32
    %ext64 = convert zext i64 u16 %m16
    return i64 %ext64
}

function @nested_csr_inner_loop(%offsets : ptr, %edges : ptr, %counts : ptr, %n : i64) -> i64 {
  block ^entry:
    %has_outer = cmp ult i64 0, %n
    branch %has_outer, ^outer, ^done
  block ^outer:
    %b = phi i64 [^entry: 0, ^outer_latch: %b_next]
    %p_start = index u32 %offsets, %b
    %start32 = load u32 %p_start
    %b_next = binary add nowrap i64 %b, 1
    %p_end = index u32 %offsets, %b_next
    %end32 = load u32 %p_end
    %start = convert zext i64 u32 %start32
    %end = convert zext i64 u32 %end32
    %has_inner = cmp ult i64 %start, %end
    branch %has_inner, ^inner, ^outer_latch
  block ^inner:
    %k = phi i64 [^outer: %start, ^inner: %k_next]
    %pe = index u32 %edges, %k
    %dst32 = load u32 %pe
    %dst = convert zext i64 u32 %dst32
    %pc = index u32 %counts, %dst
    %old = load u32 %pc
    %inc = binary add u32 %old, 1
    store u32 %inc, %pc
    %k_next = binary add nowrap i64 %k, 1
    %more = cmp ult i64 %k_next, %end
    branch %more, ^inner, ^outer_latch
  block ^outer_latch:
    %more_outer = cmp ult i64 %b_next, %n
    branch %more_outer, ^outer, ^done
  block ^done:
    return i64 0
}

function @nested_dense_inner_loop(%rows : ptr, %counts : ptr, %n : i64, %m : i64) -> i64 {
  block ^entry:
    %has_outer = cmp ult i64 0, %n
    branch %has_outer, ^outer, ^done
  block ^outer:
    %i = phi i64 [^entry: 0, ^outer_latch: %i_next]
    %pr = index ptr %rows, %i
    %row = load ptr %pr
    %has_inner = cmp ult i64 0, %m
    branch %has_inner, ^inner, ^outer_latch
  block ^inner:
    %j = phi i64 [^outer: 0, ^inner: %j_next]
    %pe = index u32 %row, %j
    %dst32 = load u32 %pe
    %dst = convert zext i64 u32 %dst32
    %pc = index u32 %counts, %dst
    %old = load u32 %pc
    %inc = binary add u32 %old, 1
    store u32 %inc, %pc
    %j_next = binary add nowrap i64 %j, 1
    %more = cmp ult i64 %j_next, %m
    branch %more, ^inner, ^outer_latch
  block ^outer_latch:
    %i_next = binary add nowrap i64 %i, 1
    %more_outer = cmp ult i64 %i_next, %n
    branch %more_outer, ^outer, ^done
  block ^done:
    return i64 0
}
"#;
    let output = optimize(source);

    let pmov_fn = output
        .split("function @pmovmskb_ctz_nonzero")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        !pmov_fn.contains("65536") && !pmov_fn.contains("binary or"),
        "expected pmovmskb -> trunc -> nz branch to drop or 65536 before ctz:\n{pmov_fn}"
    );

    let phi_fn = output
        .split("function @phi_u16_ctz_nonzero")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        !phi_fn.contains("65536") && !phi_fn.contains("binary or"),
        "expected nonzero u16 -> zext -> or 65536 -> ctz to drop or 65536:\n{phi_fn}"
    );

    let ext_fn = output
        .split("function @pmovmskb_zext_i64")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        ext_fn.contains("convert zext i64 i32") && !ext_fn.contains("u16"),
        "expected zext i64 (trunc u16 (pmovmskb)) to simplify to zext i64 i32:\n{ext_fn}"
    );

    let csr_fn = output
        .split("function @nested_csr_inner_loop")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    // An inner loop bounded by what the outer loop loads is unrolled like
    // any other: rows of a sparse product are as long as dense ones, and
    // nothing here says these are short.
    assert!(
        csr_fn.contains("unrolled_"),
        "expected nested load-bounded inner loop to be group-unrolled:\n{csr_fn}"
    );

    let dense_fn = output
        .split("function @nested_dense_inner_loop")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        dense_fn.contains("unrolled_"),
        "expected nested dense outer-invariant inner loop to remain group-unrolled:\n{dense_fn}"
    );
}

#[test]
fn preserve_live_rotate_and_widen_zero_trunc_compare() {
    let source = r#"
function @hashbrown_rot26(%x : i64, %mask : i64) -> i64 {
  block ^entry:
    %l = binary shl i64 %x, 26
    %r = binary ushr i64 %x, 38
    %rot = binary or i64 %l, %r
    %h1 = binary and i64 %rot, %mask
    %h2 = binary ushr i64 %rot, 57
    %sum = binary add i64 %h1, %h2
    return i64 %sum
}

function @pmovmskb_wide_zero_test(%v : v128, %a : i32, %b : i32) -> i32 {
  block ^entry:
    %m32 = vector pmovmskb %v
    %m16 = convert trunc u16 i32 %m32
    %nz = cmp ne u16 %m16, 0
    branch %nz, ^yes, ^no
  block ^yes:
    return i32 %a
  block ^no:
    return i32 %b
}
"#;
    let output = optimize(source);

    let rot_fn = output
        .split("function @hashbrown_rot26")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    // `%h2 = binary ushr i64 %rot, 57` must keep reading `%rot` (not `%l`), so
    // codegen-native recognizes `or(shl 26, ushr 38)` as a single `rol $26`.
    assert!(
        rot_fn.contains("binary ushr i64 %rot, 57"),
        "expected live rotate %rot to remain intact for ushr 57:\n{rot_fn}"
    );

    let cmp_fn = output
        .split("function @pmovmskb_wide_zero_test")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        !cmp_fn.contains("convert trunc u16"),
        "expected trunc u16 before zero compare of pmovmskb to disappear:\n{cmp_fn}"
    );
}

#[test]
fn share_slots_enables_tail_merge_and_widens_trunc_branch_select() {
    let source = r#"
function @fill_tmp(%dst : ptr [pass=indirect_result, alias=exclusive_result, object_bytes=72], %v : i64) -> void [no_inline=yes] {
  block ^entry:
    zeroinit 72x8 %dst
    store i64 %v, %dst
    return void
}

declare function @drop_guard(%g : ptr) -> void

function @share_then_tail_merge(%out : ptr, %tag : i32) -> void {
  slot $g : obj<16x8>
  slot $s0 : obj<72x8>
  slot $s1 : obj<72x8>
  slot $s2 : obj<72x8>
  block ^entry:
    %gp = addr $g
    zeroinit 16x8 %gp
    %p0 = addr $s0
    %p1 = addr $s1
    %p2 = addr $s2
    switch %tag, ^arm2, 0:^arm0, 1:^arm1
  block ^arm0:
    call void @fill_tmp(%p0, 10)
    call void @drop_guard(%gp)
    copyobj 72x8 %p0, %out
    return void
  block ^arm1:
    call void @fill_tmp(%p1, 20)
    call void @drop_guard(%gp)
    copyobj 72x8 %p1, %out
    return void
  block ^arm2:
    call void @fill_tmp(%p2, 30)
    call void @drop_guard(%gp)
    copyobj 72x8 %p2, %out
    return void
}

function @branch_and_select_on_trunc_pmovmskb(%v : v128, %a : i32, %b : i32) -> i32 {
  block ^entry:
    %m32 = vector pmovmskb %v
    %m16 = convert trunc u16 i32 %m32
    %sel = select i32 %m16, %a, %b
    branch %m16, ^yes, ^no
  block ^yes:
    %inc = binary add i32 %sel, 1
    return i32 %inc
  block ^no:
    return i32 %sel
}
"#;
    let output = optimize(source);

    let tail_fn = output
        .split("function @share_then_tail_merge")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert_eq!(
        tail_fn.matches("call void @drop_guard").count(),
        1,
        "expected SHARE_NONESCAPING_SLOTS before TAIL_MERGE to collapse 3 drop+copy tails into 1:\n{tail_fn}"
    );
    assert_eq!(
        tail_fn.matches("copyobj 72x8").count(),
        1,
        "expected shared sret copyobj tail:\n{tail_fn}"
    );

    let br_fn = output
        .split("function @branch_and_select_on_trunc_pmovmskb")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        !br_fn.contains("convert trunc u16"),
        "expected trunc u16 feeding branch and select to be widened away:\n{br_fn}"
    );
}

#[test]
fn rotate_conditional_latch_and_sink_exit_steps() {
    let source = r#"
declare function @on_hit(%idx : i64, %p : ptr) -> void

function @find_pair_cond_latch(%base : ptr, %len : i64, %target : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^header
  block ^header:
    %rem = phi i64 [^entry: %len, ^body: %rem_next]
    %p = phi ptr [^entry: %base, ^body: %p_next]
    %done = cmp eq i64 %rem, 0
    branch %done, ^not_found, ^body
  block ^body:
    %rem_next = binary sub i64 %rem, 1
    %p_nn = copy nonnull ptr %p
    %p_next = index u8 %p, 16
    %k = load i64 %p_nn
    %hit = cmp eq i64 %k, %target
    branch %hit, ^found, ^header
  block ^found:
    %vp = index u8 %p_nn, 8
    %v = load i64 %vp
    return i64 %v
  block ^not_found:
    return i64 -1
}

function @scan_exit_uses_next(%base : ptr, %end : ptr, %out_val : ptr) -> ptr [no_inline=yes] {
  block ^entry:
    jump ^header
  block ^header:
    %p = phi ptr [^entry: %base, ^body: %p_next]
    %done = cmp eq ptr %p, %end
    branch %done, ^miss, ^body
  block ^body:
    %p_next = index u8 %p, 24
    %tag = load u8 %p
    %hit = cmp eq u8 %tag, 255
    branch %hit, ^found, ^header
  block ^found:
    %vp = index u8 %p, 4
    %v = load u32 %vp
    store u32 %v, %out_val
    return ptr %p_next
  block ^miss:
    return ptr nullptr
}

function @multi_latch_cond_scan(%base : ptr, %end : ptr) -> void [no_inline=yes] {
  block ^entry:
    jump ^header
  block ^header:
    %i = phi i64 [^entry: 0, ^body: %i_next, ^hit: %i_next]
    %p = phi ptr [^entry: %base, ^body: %p_next, ^hit: %p_next]
    %done = cmp eq ptr %p, %end
    branch %done, ^exit, ^body
  block ^body:
    %i_next = binary add i64 %i, 1
    %p_next = index u8 %p, 8
    %tag = load u8 %p
    %is_hit = cmp eq u8 %tag, 3
    branch %is_hit, ^hit, ^header
  block ^hit:
    call void @on_hit(%i, %p)
    jump ^header
  block ^exit:
    return void
}
"#;
    let output = optimize(source);

    let find_fn = output
        .split("function @find_pair_cond_latch")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    let find_body = find_fn
        .split("block ^body:")
        .nth(1)
        .unwrap()
        .split("block ^")
        .next()
        .unwrap();
    assert!(
        !find_body.contains("index u8") && !find_body.contains("binary sub"),
        "expected conditional-latch rotation + sinking to move step & dec out of ^body:\n{find_fn}"
    );
    let find_latch = find_fn
        .split("block ^split_")
        .nth(1)
        .unwrap()
        .split("block ^")
        .next()
        .unwrap();
    assert!(
        find_latch.contains("index u8")
            && find_latch.contains("binary sub")
            && find_latch.contains("cmp eq"),
        "expected index, sub, and cmp in rotated latch:\n{find_latch}"
    );

    let exit_fn = output
        .split("function @scan_exit_uses_next")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    let exit_body = exit_fn
        .split("block ^body:")
        .nth(1)
        .unwrap()
        .split("block ^")
        .next()
        .unwrap();
    assert!(
        !exit_body.contains("index u8"),
        "expected exit-aware sinking to hoist index u8 24 out of ^body into latch and ^found:\n{exit_fn}"
    );

    let multi_fn = output
        .split("function @multi_latch_cond_scan")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    let multi_body = multi_fn
        .split("block ^body:")
        .nth(1)
        .unwrap()
        .split("block ^")
        .next()
        .unwrap();
    assert!(
        !multi_body.contains("index u8") && !multi_body.contains("binary add"),
        "expected multi-latch conditional rotation + step sinking out of ^body:\n{multi_fn}"
    );
}

#[test]
fn closing_wave_absorbs_private_bodies_with_one_call_left() {
    use std::fmt::Write;

    // Each body is far past the once cap, and so is the caller, so no
    // small side lets the once wave combine them. Only the private body
    // with a single call can move: the shared one would be copied, and
    // the exported one stays for outside callers.
    let big = |name: &str, attributes: &str| {
        let mut text = format!(
            "function @{name}(%p : ptr) -> i64{attributes} {{\n  block ^entry:\n    %s0 = load volatile i64 %p\n"
        );
        for i in 1..=1300 {
            let _ = writeln!(text, "    %l{i} = load volatile i64 %p");
            let _ = writeln!(text, "    %s{i} = binary add i64 %s{}, %l{i}", i - 1);
        }
        text.push_str("    return i64 %s1300\n}\n\n");
        text
    };
    let mut source = big("lone", " [binding=internal]");
    source.push_str(&big("shared", " [binding=internal]"));
    source.push_str(&big("exported", ""));
    source.push_str(
        "function @first(%p : ptr) -> i64 [no_inline=yes] {\n  block ^entry:\n    %s0 = load volatile i64 %p\n",
    );
    for i in 1..=1300 {
        let _ = writeln!(source, "    %l{i} = load volatile i64 %p");
        let _ = writeln!(source, "    %s{i} = binary add i64 %s{}, %l{i}", i - 1);
    }
    source.push_str(
        r#"    %a = call i64 @lone(%p)
    %b = call i64 @shared(%p)
    %c = call i64 @exported(%p)
    %ab = binary add i64 %a, %b
    %abc = binary add i64 %ab, %c
    %all = binary add i64 %abc, %s1300
    return i64 %all
}

function @second(%p : ptr) -> i64 [no_inline=yes] {
  block ^entry:
    %b = call i64 @shared(%p)
    return i64 %b
}
"#,
    );

    let output = optimize(&source);
    assert!(
        !output.contains("@lone"),
        "the lone body should be absorbed"
    );
    assert_eq!(output.matches("call i64 @shared").count(), 2);
    assert_eq!(output.matches("call i64 @exported").count(), 1);
}

#[test]
fn closing_wave_leaves_a_caller_that_would_pass_its_cap() {
    use std::fmt::Write;

    // The same private body with one call, far past the once cap. A caller
    // of a few thousand instructions takes it; one that would pass twenty
    // thousand with it keeps the call.
    let chain = |text: &mut String, count: usize| {
        text.push_str("  block ^entry:\n    %s0 = load volatile i64 %p\n");
        for i in 1..=count {
            let _ = writeln!(text, "    %l{i} = load volatile i64 %p");
            let _ = writeln!(text, "    %s{i} = binary add i64 %s{}, %l{i}", i - 1);
        }
    };
    let program = |caller: usize| {
        let mut source = String::from("function @lone(%p : ptr) -> i64 [binding=internal] {\n");
        chain(&mut source, 1300);
        source.push_str("    return i64 %s1300\n}\n\n");
        source.push_str("function @first(%p : ptr) -> i64 [no_inline=yes] {\n");
        chain(&mut source, caller);
        let _ = writeln!(source, "    %a = call i64 @lone(%p)");
        let _ = writeln!(source, "    %all = binary add i64 %a, %s{caller}");
        source.push_str("    return i64 %all\n}\n");
        source
    };
    let small = optimize(&program(1300));
    assert!(!small.contains("@lone"), "the lone body should be absorbed");
    let large = optimize(&program(9000));
    assert_eq!(large.matches("call i64 @lone").count(), 1);
    assert!(large.contains("function @lone("));
}

#[test]
fn a_callee_given_constants_by_an_inlined_wrapper_is_folded_and_goes_inline() {
    use std::fmt::Write;

    // @fill is one block: a volatile load and sixty operations on its two
    // number parameters, too many to go inline as they stand and with no
    // path to cut for a partial copy. @wrap hands it one constant. Once
    // @wrap is inline in @user both numbers are constants and the sixty
    // operations are one literal; in @other and @third one number is still
    // unknown and the calls stay.
    let mut source = String::from(
        "global @seed : obj<8x8> [binding=internal] = {\n  i64 7\n}\n\n\
         function @fill(%out : ptr, %count : i64, %kind : i64) -> void [binding=internal] {\n  \
         block ^entry:\n    %v = load volatile i64 @seed\n    %x0 = binary mul i64 %count, %kind\n",
    );
    for i in 1..=60 {
        let op = ["add", "xor", "mul"][i % 3];
        let other = if i % 2 == 0 { "%count" } else { "%kind" };
        let _ = writeln!(source, "    %y{i} = binary {op} i64 %x{}, {other}", i - 1);
        let _ = writeln!(source, "    %x{i} = binary add i64 %y{i}, {}", i * 7 + 1);
    }
    source.push_str(
        r#"    %r = binary add i64 %v, %x60
    store i64 %r, %out
    return void
}

function @wrap(%out : ptr, %count : i64) -> void [binding=internal] {
  block ^entry:
    call void @fill(%out, %count, 8)
    return void
}

function @user(%out : ptr) -> void [no_inline=yes] {
  block ^entry:
    call void @wrap(%out, 4)
    return void
}

function @other(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    call void @wrap(%out, %n)
    return void
}

function @third(%out : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    %m = binary add i64 %n, 1
    call void @wrap(%out, %m)
    return void
}
"#,
    );
    let output = optimize(&source);
    let body = |name: &str| {
        output
            .split(&format!("function @{name}("))
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .unwrap()
            .to_owned()
    };
    let user = body("user");
    assert!(!user.contains("call"), "{output}");
    assert!(!user.contains("binary mul"), "{output}");
    assert_eq!(
        user.matches("load volatile i64 @seed").count(),
        1,
        "{output}"
    );
    // The sixty operations stay in one function that both other callers
    // call, whichever of the two names it keeps.
    assert_eq!(body("other").matches("call void @").count(), 1, "{output}");
    assert_eq!(body("third").matches("call void @").count(), 1, "{output}");
    assert_eq!(
        output.matches("load volatile i64 @seed").count(),
        2,
        "{output}"
    );
}

#[test]
fn a_folded_copy_that_failed_is_remembered_and_not_made_again() {
    use std::fmt::Write;

    // @fill multiplies by %kind sixty times. With kind 0 every product is
    // zero and the body is a store; with kind 8 nothing folds and the copy
    // is too large to use. Twenty callers pass 8: the first attempt is
    // remembered, so the others cost nothing and do not use up the attempts
    // the callee may fail in a wave. The callers that pass 0, one before
    // the twenty and one after, both get their folded copy.
    let mut source = String::from(
        "function @fill(%out : ptr, %count : i64, %kind : i64) -> void [binding=internal] {\n  \
         block ^entry:\n    %v = load volatile i64 %out\n    %x0 = binary mul i64 %count, %kind\n",
    );
    for i in 1..=60 {
        let _ = writeln!(source, "    %y{i} = binary mul i64 %x{}, %kind", i - 1);
        let _ = writeln!(source, "    %x{i} = binary add i64 %y{i}, %count");
    }
    source.push_str(
        "    %r = binary add i64 %v, %x60\n    store i64 %r, %out\n    return void\n}\n\n",
    );
    let caller = |text: &mut String, name: &str, step: usize, kind: u32| {
        let _ = writeln!(
            text,
            "function @{name}(%out : ptr, %n : i64) -> void [no_inline=yes] {{\n  \
             block ^entry:\n    %m = binary add i64 %n, {step}\n    \
             call void @fill(%out, %m, {kind})\n    return void\n}}\n"
        );
    };
    caller(&mut source, "first", 100, 0);
    for i in 1..=20 {
        caller(&mut source, &format!("mid{i}"), i, 8);
    }
    caller(&mut source, "last", 200, 0);
    let output = optimize(&source);
    let body = |name: &str| {
        output
            .split(&format!("function @{name}("))
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .unwrap()
            .to_owned()
    };
    assert!(!body("first").contains("call"), "{output}");
    assert!(!body("last").contains("call"), "{output}");
    assert_eq!(
        body("mid7").matches("call void @fill").count(),
        1,
        "{output}"
    );
    assert_eq!(output.matches("call void @fill").count(), 20, "{output}");
}

#[test]
fn inliner_keeps_callful_callees_in_giant_nonloop_callers_and_rotation_takes_outer_loops() {
    use std::fmt::Write;

    let mut source = String::from(
        r#"
declare function @ext_free(%p : ptr, %n : i64) -> void

function @drop_helper(%p : ptr, %n : i64) -> void {
  block ^entry:
    %v = load i64 %p
    %nz = cmp ne i64 %v, 0
    branch %nz, ^do_free, ^done
  block ^do_free:
    %n1 = binary add i64 %n, 1
    %n2 = binary mul i64 %n1, 3
    store i64 %n2, %p
    call void @ext_free(%p, %n2)
    jump ^done
  block ^done:
    return void
}

function @leaf_helper(%x : i64) -> i64 {
  block ^entry:
    %a = binary mul i64 %x, 3
    %b = binary add i64 %a, 7
    return i64 %b
}

function @small_caller(%p : ptr, %n : i64) -> void [no_inline=yes] {
  block ^entry:
    call void @drop_helper(%p, %n)
    return void
}

function @giant_caller(%p : ptr, %q : ptr, %n : i64) -> i64 [no_inline=yes] {
  block ^entry:
    %s0 = load volatile i64 %p
"#,
    );
    for i in 1..=1050 {
        let _ = writeln!(source, "    %l{i} = load volatile i64 %p");
        let _ = writeln!(source, "    %s{i} = binary add i64 %s{}, %l{i}", i - 1);
    }
    source.push_str(
        r#"    call void @drop_helper(%q, %n)
    call void @drop_helper(%p, %n)
    %leaf = call i64 @leaf_helper(%s1050)
    jump ^loop_h
  block ^loop_h:
    %i = phi i64 [^entry: 0, ^loop_b: %i1]
    %lt = cmp lt i64 %i, %n
    branch %lt, ^loop_b, ^done
  block ^loop_b:
    call void @drop_helper(%p, %i)
    %i1 = binary add i64 %i, 1
    jump ^loop_h
  block ^done:
    return i64 %leaf
}

function @outer_cond_latch(%p : ptr, %n : i64, %m : i64) -> i64 [no_inline=yes] {
  block ^entry:
    jump ^outer_h
  block ^outer_h:
    %i = phi i64 [^entry: 0, ^outer_l: %i1]
    %acc = phi i64 [^entry: 0, ^outer_l: %acc_in]
    %odone = cmp eq i64 %i, %n
    branch %odone, ^exit, ^inner_h
  block ^inner_h:
    %j = phi i64 [^outer_h: 0, ^inner_b: %j1]
    %acc_in = phi i64 [^outer_h: %acc, ^inner_b: %acc1]
    %idone = cmp eq i64 %j, %m
    branch %idone, ^outer_l, ^inner_b
  block ^inner_b:
    %v = load volatile i64 %p
    %acc1 = binary add i64 %acc_in, %v
    %j1 = binary add i64 %j, 1
    jump ^inner_h
  block ^outer_l:
    %i1 = binary add i64 %i, 1
    %stop = cmp eq i64 %acc_in, 42
    branch %stop, ^exit, ^outer_h
  block ^exit:
    return i64 %acc
}
"#,
    );

    let output = optimize(&source);

    let small_fn = output
        .split("function @small_caller")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(
        !small_fn.contains("@drop_helper") && small_fn.contains("@ext_free"),
        "small caller should still inline @drop_helper:\n{small_fn}"
    );

    let giant_fn = output
        .split("function @giant_caller")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    let giant_entry = giant_fn
        .split("block ^entry:")
        .nth(1)
        .unwrap()
        .split("block ^")
        .next()
        .unwrap();
    // Batch 101 refused a callee that itself calls at a giant caller's
    // straight-line sites; measured against the same sources that costs
    // cycles, so the site is judged by its (divided) allowance again.
    assert!(
        !giant_entry.contains("call void @drop_helper"),
        "giant caller non-loop site should inline callful @drop_helper:\n{giant_entry}"
    );
    assert!(
        !giant_fn.contains("@leaf_helper"),
        "giant caller should still inline leaf @leaf_helper"
    );
    assert!(
        giant_fn.contains("@ext_free"),
        "giant caller loop site should still inline @drop_helper"
    );

    let outer_fn = output
        .split("function @outer_cond_latch")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    // Batch 101 left a loop whose latch is the exit of an inner loop
    // unrotated; in paired runs of the same sources the rotation costs
    // no cycles and removes a jump from every pass of the outer loop.
    assert!(
        outer_fn.contains("^split_"),
        "outer conditional-latch loop should be rotated at -O3:\n{outer_fn}"
    );
}

#[test]
fn unroll_every_bounded_compare_of_a_long_string_match() {
    use std::fmt::Write;

    // A string match lowers to one length test and one bounded byte
    // compare per candidate. Each unroll run takes a batch of loops, so
    // forty candidates need more runs than a loop nest has levels.
    let mut source = String::new();
    let words: Vec<Vec<u8>> = (0..40usize)
        .map(|i| {
            let mut word: Vec<u8> = (0..1 + i % 8)
                .map(|j| b'a' + ((i * 7 + j * 3) % 26) as u8)
                .collect();
            word.push(b'a' + (i % 26) as u8);
            word.push(b'a' + (i / 26) as u8);
            word
        })
        .collect();
    for (i, word) in words.iter().enumerate() {
        let _ = writeln!(
            source,
            "global @word{i} : obj<{}x1> [storage=readonly, binding=internal] = {{",
            word.len()
        );
        for byte in word {
            let _ = writeln!(source, "  u8 {byte}");
        }
        source.push_str("}\n\n");
    }
    source.push_str(
        "function @classify(%text : ptr, %length : i64) -> i32 {\n  slot $i : i64\n  slot $hit : i1\n  slot $r : i32\n\n  block ^entry:\n    jump ^try0\n",
    );
    for (i, word) in words.iter().enumerate() {
        let next = if i + 1 < words.len() {
            format!("^try{}", i + 1)
        } else {
            "^none".to_owned()
        };
        let n = word.len();
        let _ = write!(
            source,
            r#"
  block ^try{i}:
    %is{i} = cmp eq i64 %length, {n}
    %w{i} = addr @word{i}
    store i64 0, $i
    store i1 0, $hit
    branch %is{i}, ^loop{i}, ^done{i}

  block ^loop{i}:
    %i{i} = load i64 $i
    %a{i} = index u8 %text, %i{i}
    %b{i} = index u8 %w{i}, %i{i}
    %x{i} = load u8 %a{i}
    %y{i} = load u8 %b{i}
    %same{i} = cmp eq u8 %x{i}, %y{i}
    branch %same{i}, ^step{i}, ^done{i}

  block ^step{i}:
    %n{i} = binary add i64 %i{i}, 1
    store i64 %n{i}, $i
    %end{i} = cmp eq i64 %n{i}, {n}
    branch %end{i}, ^match{i}, ^loop{i}

  block ^match{i}:
    store i1 1, $hit
    jump ^done{i}

  block ^done{i}:
    %h{i} = load i1 $hit
    branch %h{i}, ^found{i}, {next}

  block ^found{i}:
    store i32 {found}, $r
    jump ^exit
"#,
            found = i + 1
        );
    }
    source.push_str(
        r#"
  block ^none:
    store i32 0, $r
    jump ^exit

  block ^exit:
    %result = load i32 $r
    return i32 %result
}
"#,
    );

    let output = optimize(&source);
    assert!(
        !output.contains("phi i64"),
        "a byte compare kept its counter:\n{output}"
    );
}

#[test]
fn two_branch_outcomes_decide_a_third_test_of_the_pair() {
    // Past "not below" and "not equal" the value is above: neither fact
    // alone decides the third test, the orders both leave possible do.
    let source = r#"function @order(%value : u32, %key : u32) -> i32 [no_inline=yes] {
  block ^entry:
    %less = cmp ult u32 %value, %key
    branch %less, ^below, ^not_less

  block ^not_less:
    %equal = cmp eq u32 %key, %value
    branch %equal, ^same, ^rest

  block ^rest:
    %above = cmp ugt u32 %value, %key
    branch %above, ^over, ^never

  block ^below:
    return i32 1

  block ^same:
    return i32 2

  block ^over:
    return i32 3

  block ^never:
    return i32 4
}

function @signed_order(%value : i32, %key : i32) -> i32 [no_inline=yes] {
  block ^entry:
    %more = cmp gt i32 %value, %key
    branch %more, ^over, ^not_more

  block ^not_more:
    %differ = cmp ne i32 %value, %key
    branch %differ, ^rest, ^same

  block ^rest:
    %less = cmp lt i32 %value, %key
    branch %less, ^below, ^never

  block ^below:
    return i32 1

  block ^same:
    return i32 2

  block ^over:
    return i32 3

  block ^never:
    return i32 4
}

function @mixed(%value : u32, %key : u32) -> i32 [no_inline=yes] {
  block ^entry:
    %less = cmp ult u32 %value, %key
    branch %less, ^below, ^not_less

  block ^not_less:
    %equal = cmp eq u32 %key, %value
    branch %equal, ^same, ^rest

  block ^rest:
    %above = cmp gt u32 %value, %key
    branch %above, ^over, ^other

  block ^below:
    return i32 1

  block ^same:
    return i32 2

  block ^over:
    return i32 3

  block ^other:
    return i32 5
}
"#;
    let output = optimize(source);
    assert!(!output.contains("return i32 4"), "{output}");
    assert!(!output.contains("cmp ugt"), "{output}");
    assert!(!output.contains("cmp lt"), "{output}");
    // An unsigned order says nothing about the signed one.
    assert!(output.contains("cmp gt u32"), "{output}");
}

#[test]
fn join_two_tests_of_one_pair_into_one_compare() {
    // A three-way compare whose first two arms agree: "below or equal"
    // is one test of the pair, not two compares and an or.
    let source = r#"function @search(%base : ptr, %count : i64, %key : u32) -> i64 [no_inline=yes] {
  block ^entry:
    %more = cmp ugt i64 %count, 1
    branch %more, ^loop, ^done

  block ^loop:
    %size = phi i64 [^entry: %count, ^next: %rest]
    %low = phi i64 [^entry: 0, ^next: %pick]
    %half = binary udiv i64 %size, 2
    %mid = binary add i64 %half, %low
    %at = index u32 %base, %mid
    %value = load u32 %at
    %less = cmp ult u32 %value, %key
    branch %less, ^take, ^not_less

  block ^not_less:
    %equal = cmp eq u32 %key, %value
    branch %equal, ^take, ^keep

  block ^keep:
    jump ^next

  block ^take:
    jump ^next

  block ^next:
    %pick = phi i64 [^keep: %low, ^take: %mid]
    %rest = binary sub i64 %size, %half
    %again = cmp ugt i64 %rest, 1
    branch %again, ^loop, ^done

  block ^done:
    %result = phi i64 [^entry: 0, ^next: %pick]
    return i64 %result
}

declare function @note(%value : i64) -> void

function @neither(%value : i64, %key : i64) -> void [no_inline=yes] {
  block ^entry:
    %least = cmp ge i64 %value, %key
    branch %least, ^not_less, ^shared

  block ^not_less:
    %differ = cmp ne i64 %value, %key
    branch %differ, ^above, ^shared

  block ^above:
    call void @note(1)
    return void

  block ^shared:
    call void @note(2)
    return void
}
"#;
    let output = optimize(source);
    assert!(
        output.contains("cmp ule u32 %value, %key") || output.contains("cmp ugt u32 %value, %key"),
        "{output}"
    );
    assert!(!output.contains("binary or"), "{output}");
    assert!(!output.contains("cmp eq u32"), "{output}");
    // "At least and not equal" is "above": the and form of the same join.
    assert!(
        output.contains("cmp gt i64 %value, %key") || output.contains("cmp le i64 %value, %key"),
        "{output}"
    );
    assert!(!output.contains("binary and"), "{output}");
    assert!(!output.contains("cmp ne i64"), "{output}");
}

#[test]
fn sign_extended_wide_value_keeps_two_halves() {
    let source = r#"
function @widen(%value : i64, %count : i64) -> i128 [no_inline=yes] {
  block ^entry:
    %moved = binary shr i64 %value, %count
    %wide = convert sext i128 i64 %moved
    return i128 %wide
}

function @scaled(%value : i64) -> i128 [no_inline=yes] {
  block ^entry:
    %wide = convert sext i128 i64 %value
    %twice = binary shl i128 %wide, 1
    return i128 %twice
}
"#;
    let output = optimize(source);
    // The low word and its sign travel as two i64 halves: no wide sign
    // extension is left for the selector to build in memory.
    assert!(!output.contains("convert sext i128"), "{output}");
    assert!(output.contains("binary shr i64 %moved, 63"), "{output}");
    assert!(output.contains("convert zext i128 i64 %moved"), "{output}");
}

#[test]
fn rotation_copies_the_test_into_a_handful_of_conditional_latches() {
    use std::fmt::Write;

    // A filter loop: every rejected element goes straight back to the
    // header from its own test, each with its own count.  `checks` such
    // latches and the one that keeps the element.
    let filter = |source: &mut String, name: &str, checks: usize| {
        let _ = writeln!(
            source,
            "function @{name}(%base : ptr, %end : ptr) -> i64 [no_inline=yes] {{\n  block ^entry:\n    jump ^header\n  block ^header:"
        );
        let mut p = String::from("    %p = phi ptr [^entry: %base");
        let mut n = String::from("    %n = phi i64 [^entry: 0");
        for k in 0..checks {
            let _ = write!(p, ", ^c{k}: %p_next");
            let _ = write!(n, ", ^c{k}: %n{k}");
        }
        let _ = writeln!(source, "{p}, ^keep: %p_next]\n{n}, ^keep: %kept]");
        let _ = writeln!(
            source,
            "    %done = cmp eq ptr %p, %end\n    branch %done, ^exit, ^c0"
        );
        for k in 0..checks {
            let next = if k + 1 == checks {
                String::from("keep")
            } else {
                format!("c{}", k + 1)
            };
            let _ = writeln!(source, "  block ^c{k}:");
            if k == 0 {
                let _ = writeln!(source, "    %p_next = index u8 %p, 16");
            }
            let _ = writeln!(
                source,
                "    %a{k} = index u8 %p, {k}\n    %t{k} = load volatile u8 %a{k}\n    %n{k} = binary add i64 %n, {}\n    %s{k} = cmp eq u8 %t{k}, {k}\n    branch %s{k}, ^header, ^{next}",
                k + 2
            );
        }
        let _ = writeln!(
            source,
            "  block ^keep:\n    %kept = binary add i64 %n, 1\n    call void @on_keep(%kept)\n    jump ^header\n  block ^exit:\n    return i64 %n\n}}\n"
        );
    };
    let mut source = String::from("declare function @on_keep(%n : i64) -> void\n\n");
    filter(&mut source, "filter_few", 4);
    filter(&mut source, "filter_many", 9);
    let output = optimize(&source);
    let body = |name: &str| {
        output
            .split(&format!("function @{name}("))
            .nth(1)
            .unwrap()
            .split("\n}\n")
            .next()
            .unwrap()
            .to_string()
    };
    let few = body("filter_few");
    assert!(
        few.contains("^split_"),
        "five latches each take a copy of the test:\n{few}"
    );
    let many = body("filter_many");
    assert!(
        !many.contains("^split_"),
        "ten latches keep the one test in the header:\n{many}"
    );
}

#[test]
fn rotated_loop_entry_threads_past_the_test_after_the_loop() {
    // A walk to the root of a chain, then a test whether the walk moved at
    // all.  Rotation copies the walk's first test in front of the loop;
    // on that copy's exit edge the walk has not moved, so the edge goes
    // straight to the return and never compares.
    let source = "
declare function @abort() -> void [return=noreturn, linkage=c]
function @sink(%p : ptr, %v : u32) -> void [no_inline=yes] {
  block ^entry:
    store u32 %v, %p
    return void
}
function @find(%s : ptr, %x : u32) -> u32 {
  block ^entry:
    %tab = load ptr %s
    %lp = index u8 %s, 16
    %len = load i64 %lp
    jump ^head
  block ^head:
    %cur = phi u32 [^entry: %x, ^step: %par]
    %hi = binary and u32 %cur, 2147483648
    branch %hi, ^done, ^check
  block ^check:
    %cw = convert zext i64 u32 %cur
    %oob = cmp uge i64 %cw, %len
    branch %oob, ^trap, ^probe
  block ^probe:
    %e = index obj<8x4> %tab, %cw
    %tag = load u8 %e
    %linked = cmp eq u8 %tag, 1
    branch %linked, ^step, ^done
  block ^step:
    %pp = index u8 %e, 4
    %par = load u32 %pp
    jump ^head
  block ^trap:
    call void @abort()
    unreachable
  block ^done:
    %same = cmp eq u32 %x, %cur
    branch %same, ^ret, ^compress
  block ^ret:
    return u32 %cur
  block ^compress:
    call void @sink(%s, %cur)
    return u32 %cur
}";
    let output = optimize(source);
    let find = &output[output.find("function @find").unwrap()..];
    assert!(find.contains("return u32 %x"), "{output}");
    assert_eq!(find.matches("cmp eq u32 %x, ").count(), 1, "{output}");
}

#[test]
fn a_loop_after_an_unrolled_vector_loop_is_sized_in_the_same_run() {
    // Unrolling the vector loop makes a block that merges the index its
    // unrolled copy ends at with the index its remainder ends at.  The byte
    // loop starts at that index and is sized in the same run, before the
    // new block has a place in the dominator tree.
    let source = "
function @copy_words(%dst : ptr, %src : ptr, %n : i64, %wn : i64, %seen : ptr) -> i64 {
  block ^entry:
    jump ^wide
  block ^wide:
    %i = phi i64 [^entry: 0, ^wide: %i2]
    %sp = index u8 %src, %i
    %v = load v128 %sp
    %dp = index u8 %dst, %i
    store v128 %v, %dp
    %i2 = binary add i64 %i, 16
    %c = cmp ult i64 %i2, %wn
    branch %c, ^wide, ^mid
  block ^mid:
    store i64 %wn, %seen
    jump ^tail
  block ^tail:
    %j = phi i64 [^mid: %i2, ^tail: %j1]
    %g = phi u8 [^mid: 3, ^tail: %g2]
    %tp = index u8 %src, %j
    %b = load u8 %tp
    %g1 = binary mul u8 %g, 33
    %g2 = binary add u8 %g1, %b
    %up = index u8 %dst, %j
    store u8 %g2, %up
    %j1 = binary add i64 %j, 1
    %c2 = cmp ult i64 %j1, %n
    branch %c2, ^tail, ^exit
  block ^exit:
    return i64 %j1
}";
    let output = optimize(source);
    assert_eq!(output.matches("load v128").count(), 5, "{output}");
    assert!(
        output.contains("phi i64 [^wide: %i2, ^loop_exit_2: "),
        "{output}"
    );
    assert_eq!(output.matches("binary mul u8").count(), 3, "{output}");
}

#[test]
fn a_call_weighs_the_same_in_a_caller_of_any_size() {
    use std::fmt::Write;

    // A helper of `fields` loads; with `calls_out` it makes a call of its own.
    let helper = |source: &mut String, name: &str, fields: u32, calls_out: bool| {
        let _ = writeln!(
            source,
            "function @{name}(%p : ptr, %n : i64) -> i64 {{\n  block ^entry:\n    %a0 = load i64 %p"
        );
        for i in 1..=fields {
            let _ = writeln!(source, "    %f{i} = index u8 %p, {}", 8 * i);
            let _ = writeln!(source, "    %b{i} = load i64 %f{i}");
            let _ = writeln!(source, "    %m{i} = binary mul i64 %a{}, 31", i - 1);
            let _ = writeln!(source, "    %a{i} = binary add i64 %m{i}, %b{i}");
        }
        if calls_out {
            source.push_str("    call void @sink(%p)\n");
        }
        let _ = writeln!(
            source,
            "    %r = binary xor i64 %a{fields}, %n\n    return i64 %r\n}}\n"
        );
    };
    // A caller of `body` straight-line instructions and `calls` calls of the helper after them.
    let caller = |source: &mut String, name: &str, callee: &str, body: u32, calls: u32| {
        let _ = writeln!(
            source,
            "function @{name}(%p : ptr, %q : ptr, %n : i64) -> i64 [no_inline=yes] {{\n  block ^entry:\n    %s = load volatile i64 %p"
        );
        for i in 1..=body {
            let _ = writeln!(source, "    %l{i} = load volatile i64 %p");
        }
        let mut sum = String::from("%s");
        for i in 0..calls {
            let _ = writeln!(source, "    %x{i} = index u8 %q, {}", 256 * i);
            let _ = writeln!(source, "    %c{i} = call i64 @{callee}(%x{i}, %n)");
            let _ = writeln!(source, "    %t{i} = binary add i64 {sum}, %c{i}");
            sum = format!("%t{i}");
        }
        let _ = writeln!(source, "    return i64 {sum}\n}}\n");
    };
    let body_of = |output: &str, name: &str| -> String {
        output
            .split(&format!("function @{name}("))
            .nth(1)
            .unwrap()
            .split("\n}\n")
            .next()
            .unwrap()
            .to_string()
    };

    // One call at the end of 1600 and of 3200 straight-line instructions: the
    // helper goes inline as it would in a short caller, and one past the
    // allowance stays a call in both.
    let mut source = String::new();
    helper(&mut source, "mix", 14, false);
    helper(&mut source, "wide", 26, false);
    caller(&mut source, "other", "mix", 4, 2);
    caller(&mut source, "other_wide", "wide", 4, 2);
    caller(&mut source, "long", "mix", 1600, 1);
    caller(&mut source, "longer", "mix", 3200, 1);
    caller(&mut source, "long_wide", "wide", 1600, 1);
    let output = optimize(&source);
    for name in ["long", "longer"] {
        let body = body_of(&output, name);
        assert!(!body.contains("call "), "{name}: {body}");
        assert!(body.contains("binary xor i64"), "{name}: {body}");
    }
    let body = body_of(&output, "long_wide");
    assert_eq!(body.matches("call i64 @wide").count(), 1, "{body}");

    // Ten straight-line calls of a helper that calls out, in a settled
    // caller: the copies outside its loops have a budget, four times the
    // lower levels' at -O3. Eight go inline and two stay calls.
    let mut source = String::from(
        "function @sink(%p : ptr) -> void [no_inline=yes] {
  block ^entry:
    %v = load volatile i64 %p
    return void
}

",
    );
    helper(&mut source, "wrap", 8, true);
    caller(&mut source, "host", "wrap", 400, 10);
    let output = optimize(&source);
    let body = body_of(&output, "host");
    assert_eq!(body.matches("call i64 @wrap").count(), 2, "{body}");
    assert_eq!(body.matches("call void @sink").count(), 8, "{body}");
}

#[test]
fn a_cold_function_rotates_its_loops() {
    // A sum over a few bytes, in a function that runs rarely and in one
    // that does not.  Both test at the bottom of the loop: the cold one
    // takes the same copy of its two-instruction test, and none of the
    // larger copies (the read is volatile, so there is nothing to widen).
    let walk = |name: &str, attributes: &str| {
        format!(
            "function @{name}(%base : ptr, %n : i64) -> i64 [{attributes}] {{
  block ^entry:
    jump ^header
  block ^header:
    %i = phi i64 [^entry: 0, ^body: %next]
    %sum = phi i64 [^entry: 0, ^body: %acc]
    %more = cmp ult i64 %i, %n
    branch %more, ^body, ^exit
  block ^body:
    %p = index u8 %base, %i
    %v = load volatile u8 %p
    %w = convert zext i64 u8 %v
    %acc = binary add i64 %sum, %w
    %next = binary add i64 %i, 1
    jump ^header
  block ^exit:
    return i64 %sum
}}
"
        )
    };
    let source = walk("sum_hot", "no_inline=yes") + &walk("sum_cold", "no_inline=yes, cold=yes");
    let output = optimize(&source);
    for name in ["sum_hot", "sum_cold"] {
        let body = output
            .split(&format!("function @{name}("))
            .nth(1)
            .unwrap()
            .split("\n}\n")
            .next()
            .unwrap();
        let reads = body
            .split("\n  block ")
            .find(|block| block.contains("load volatile u8"))
            .unwrap();
        let last = reads.trim_end().lines().last().unwrap().trim();
        assert!(
            last.starts_with("branch "),
            "{name} tests at the bottom of its loop:\n{body}"
        );
    }
}

#[test]
fn a_step_of_an_outer_loop_stays_out_of_the_inner_loop() {
    // Each of five records is paired with every later one.  The inner
    // loop's way out is the outer loop's way back, and the outer loop
    // carries two byte offsets of its own record (96 a step) besides the
    // one the inner loop steps.  Sunk into the outer loop's latch, the two
    // outer steps would land in the inner loop and run for every pair
    // instead of once for every record.
    let side = |tag: &str, to: &str, from: &str, op: &str| {
        let mut text = String::new();
        for (n, (read, write)) in [(56, 32), (0, 40), (8, 48)].into_iter().enumerate() {
            text += &format!(
                "    %m{tag}{n} = index inbounds i8 [projection=field] %{from}, {read}
    %x{tag}{n} = load typed f64 %m{tag}{n}
    %d{tag}{n} = binary mul f64 %s, %x{tag}{n}
    %v{tag}{n} = index inbounds i8 [projection=field] %{to}, {write}
    %o{tag}{n} = load typed f64 %v{tag}{n}
    %n{tag}{n} = binary {op} f64 %o{tag}{n}, %d{tag}{n}
    store typed f64 %n{tag}{n}, %v{tag}{n}
"
            );
        }
        text
    };
    let source = format!(
        "function @advance(%bodies : ptr, %scale : ptr) -> void [no_inline=yes] {{
  block ^entry:
    jump ^outer_cond
  block ^outer_cond:
    %i = phi i64 [^entry: 0, ^outer_step: %i1]
    %more = cmp ult i64 %i, 5
    branch %more, ^outer_body, ^done
  block ^outer_body:
    %first = binary add i64 %i, 1
    jump ^inner_cond
  block ^inner_cond:
    %j = phi i64 [^outer_body: %first, ^inner_body: %j1]
    %again = cmp ult i64 %j, 5
    branch %again, ^inner_body, ^outer_step
  block ^inner_body:
    %k = binary mul i64 %i, 5
    %at = binary add i64 %k, %j
    %ps = index inbounds f64 [projection=array_element] %scale, %at
    %s = load typed f64 %ps
    %oj = binary mul i64 %j, 96
    %bj = index inbounds i8 [projection=array_element] %bodies, %oj
    %oi = binary mul i64 %i, 96
    %bi = index inbounds i8 [projection=array_element] %bodies, %oi
{}{}    %j1 = binary add i64 %j, 1
    jump ^inner_cond
  block ^outer_step:
    %i1 = binary add i64 %i, 1
    jump ^outer_cond
  block ^done:
    return void
}}
",
        side("a", "bi", "bj", "sub"),
        side("b", "bj", "bi", "add")
    );
    let output = optimize(&source);
    let body = output
        .split("function @advance(")
        .nth(1)
        .unwrap()
        .split("\n}\n")
        .next()
        .unwrap();
    let steps = |block: &str| {
        block
            .lines()
            .filter(|line| line.contains("binary add i64") && line.ends_with(", 96"))
            .count()
    };
    // The inner loop is the block that branches to itself.
    let inner = body
        .split("\n  block ^")
        .skip(1)
        .find(|block| {
            let name = block.split(':').next().unwrap();
            block
                .lines()
                .last()
                .is_some_and(|last| last.contains(&format!("^{name},")))
        })
        .unwrap_or_else(|| panic!("{body}"));
    assert_eq!(steps(inner), 1, "{body}");
    assert_eq!(steps(body), 3, "{body}");
}

#[test]
fn a_function_that_only_throws_is_not_taken_for_cold() {
    // Both functions never return.  The one that stops the program runs at
    // most once and is cold.  The one that throws leaves for a handler,
    // which its caller may hold in a loop: nothing says it is rare, and
    // marking it cold would keep it out of the try block that catches it.
    let source = r#"
declare global @info [binding=strong, object=info]
declare function @allocate(%arg0 : i64) -> ptr [role=eh_allocate_exception, linkage=c, binding=strong, object=__cxa_allocate_exception]
declare function @throw(%arg0 : ptr, %arg1 : ptr, %arg2 : ptr) -> void [return=noreturn, role=eh_throw, linkage=c, binding=strong, object=__cxa_throw]
declare function @stop() -> void [return=noreturn, unwind=no, linkage=c, binding=strong, object=abort]

function @thrower(%n : i64) -> void [binding=strong, object=thrower, no_inline=yes] {
  block ^entry:
    %e = call ptr @allocate(8)
    store typed i64 %n, %e
    %t = addr @info
    call void @throw(%e, %t, 0)
    unreachable
}

function @stopper(%n : i64) -> void [binding=strong, object=stopper, no_inline=yes] {
  block ^entry:
    call void @stop()
    unreachable
}
"#;
    let output = optimize(source);
    let header = |name: &str| {
        output
            .lines()
            .find(|line| line.starts_with(&format!("function @{name}(")))
            .unwrap_or_else(|| panic!("{output}"))
            .to_string()
    };
    assert!(!header("thrower").contains("cold=yes"), "{output}");
    assert!(header("stopper").contains("cold=yes"), "{output}");
}

#[test]
fn copy_coalescing_still_acts_where_it_has_something_to_act_on() {
    // Copy coalescing leaves at once a body with no slot, no store and no
    // block copy, and skips the scans nothing would read.  Its steps still
    // act: stores of zero over a small object become one fill, a slot a
    // block copy fills from a constant global is read from the global, and
    // a slot one memset fills (in a body with no store and no block copy)
    // is read as the byte it was filled with.
    let source = r#"
declare function @memset(%dst : ptr, %ch : i32, %n : i64) -> ptr [unwind=no, linkage=c, binding=strong, object=memset]

global @pair : obj<16x8> [storage=readonly, binding=internal] = {
  i64 111
  i64 222
}

function @plain(%a : i64, %b : i64) -> i64 [binding=strong, object=plain, no_inline=yes] {
  block ^entry:
    %s = binary add i64 %a, %b
    %t = binary mul i64 %s, 3
    return i64 %t
}

function @zero_by_stores(%out : ptr) -> void [binding=strong, object=zero_by_stores, no_inline=yes] {
  slot $z : obj<16x8>
  block ^entry:
    %p = addr $z
    store i64 0, %p
    %q = index i8 %p, 8
    store i64 0, %q
    copyobj 16x8 %p, %out
    return void
}

function @from_table(%i : i64) -> i64 [binding=strong, object=from_table, no_inline=yes] {
  slot $t : obj<16x8>
  block ^entry:
    %p = addr $t
    copyobj 16x8 @pair, %p
    %at = index i64 %p, %i
    %v = load i64 %at
    return i64 %v
}

function @uniform(%i : i64) -> i64 [binding=strong, object=uniform, no_inline=yes] {
  slot $u : obj<32x8>
  block ^entry:
    %p = addr $u
    %ign = call ptr @memset(%p, 1, 32)
    %at = index i64 %p, %i
    %v = load i64 %at
    return i64 %v
}
"#;
    let output = optimize(source);
    let body = |name: &str| {
        output
            .split(&format!("function @{name}("))
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .unwrap_or_else(|| panic!("{output}"))
            .to_string()
    };
    let plain = body("plain");
    assert!(
        plain.contains("binary add i64") && plain.contains("binary mul i64"),
        "{output}"
    );
    let zeroed = body("zero_by_stores");
    assert_eq!(zeroed.matches("zeroinit 16x8").count(), 1, "{output}");
    assert!(
        !zeroed.contains("store i64") && !zeroed.contains("copyobj"),
        "{output}"
    );
    let table = body("from_table");
    assert!(
        table.contains("addr @pair") && !table.contains("copyobj"),
        "{output}"
    );
    let uniform = body("uniform");
    assert!(uniform.contains("return i64 72340172838076673"), "{output}");
    assert!(!uniform.contains("@memset"), "{output}");
}

#[test]
fn the_two_slots_of_a_move_are_one_slot() {
    // A block copy whose source is not read again is a move, and slot
    // sharing gives the two slots of a move one slot: the copy then copies
    // nothing and goes.  @chain makes a value, moves it to a slot that is
    // read and on one path to a third that is changed and copied out.
    // @either moves one of two values into the slot that is read.  A source
    // read after the copy, a source made again while the copy is still read
    // and a destination read between the source being made and the copy
    // each keep two slots and the copy.
    let source = r#"
function @make(%out : ptr, %seed : i64) -> void [binding=internal, no_inline=yes] {
  block ^entry:
    store i64 %seed, %out
    %q = index i64 %out, 39
    %t = binary add i64 %seed, 39
    store i64 %t, %q
    return void
}

function @sum(%p : ptr) -> i64 [binding=internal, no_inline=yes] {
  block ^entry:
    %a = load i64 %p
    %q = index i64 %p, 39
    %b = load i64 %q
    %s = binary add i64 %a, %b
    return i64 %s
}

function @chain(%seed : i64, %out : ptr) -> i64 [binding=strong, object=chain, no_inline=yes] {
  slot $made : obj<320x8>
  slot $param : obj<320x8>
  slot $local : obj<320x8>
  block ^entry:
    %a = addr $made
    call void @make(%a, %seed)
    %b = addr $param
    copyobj 320x8 %a, %b
    %early = call i64 @sum(%b)
    %z = cmp eq i64 %seed, 0
    branch %z, ^none, ^some
  block ^none:
    return i64 %early
  block ^some:
    %c = addr $local
    copyobj 320x8 %b, %c
    store i64 7, %c
    %late = call i64 @sum(%c)
    copyobj 320x8 %c, %out
    return i64 %late
}

function @either(%seed : i64) -> i64 [binding=strong, object=either, no_inline=yes] {
  slot $left : obj<320x8>
  slot $right : obj<320x8>
  slot $both : obj<320x8>
  block ^entry:
    %d = addr $both
    %z = cmp ult i64 %seed, 10
    branch %z, ^low, ^high
  block ^low:
    %a = addr $left
    call void @make(%a, %seed)
    copyobj 320x8 %a, %d
    jump ^join
  block ^high:
    %b = addr $right
    call void @make(%b, 77)
    copyobj 320x8 %b, %d
    jump ^join
  block ^join:
    %r = call i64 @sum(%d)
    return i64 %r
}

function @kept(%seed : i64) -> i64 [binding=strong, object=kept, no_inline=yes] {
  slot $first : obj<320x8>
  slot $second : obj<320x8>
  block ^entry:
    %a = addr $first
    call void @make(%a, %seed)
    %b = addr $second
    copyobj 320x8 %a, %b
    store i64 1000, %b
    %x = call i64 @sum(%a)
    %y = call i64 @sum(%b)
    %r = binary mul i64 %x, %y
    return i64 %r
}

function @remade(%seed : i64) -> i64 [binding=strong, object=remade, no_inline=yes] {
  slot $first : obj<320x8>
  slot $second : obj<320x8>
  block ^entry:
    %a = addr $first
    call void @make(%a, %seed)
    %b = addr $second
    copyobj 320x8 %a, %b
    call void @make(%a, 500)
    %y = call i64 @sum(%b)
    %x = call i64 @sum(%a)
    %r = binary mul i64 %x, %y
    return i64 %r
}

function @between(%seed : i64) -> i64 [binding=strong, object=between, no_inline=yes] {
  slot $first : obj<320x8>
  slot $second : obj<320x8>
  block ^entry:
    %b = addr $second
    call void @make(%b, 9)
    %a = addr $first
    call void @make(%a, %seed)
    %x = call i64 @sum(%b)
    copyobj 320x8 %a, %b
    %y = call i64 @sum(%b)
    %r = binary mul i64 %x, %y
    return i64 %r
}


"#;
    let output = optimize(source);
    let body_of = |name: &str| {
        output
            .split(&format!("function @{name}("))
            .nth(1)
            .unwrap()
            .split("\n}\n")
            .next()
            .unwrap()
            .to_string()
    };
    let chain = body_of("chain");
    assert_eq!(chain.matches("  slot ").count(), 1, "{chain}");
    assert_eq!(chain.matches("copyobj").count(), 1, "{chain}");
    assert!(chain.contains(", %out\n"), "{chain}");
    let either = body_of("either");
    assert_eq!(either.matches("  slot ").count(), 1, "{either}");
    assert_eq!(either.matches("copyobj").count(), 0, "{either}");
    assert_eq!(either.matches("call void @make").count(), 2, "{either}");
    for name in ["kept", "remade", "between"] {
        let body = body_of(name);
        assert_eq!(body.matches("  slot ").count(), 2, "{name}:\n{body}");
        assert_eq!(body.matches("copyobj").count(), 1, "{name}:\n{body}");
    }
}

#[test]
fn a_counted_run_of_one_repeated_byte_is_one_fill() {
    // A loop that stores one repeated byte at every step of a counted run is
    // one fill of the run, whatever test leaves it: the count is the one a
    // loop's exit values are computed from.  @ordered counts from zero and
    // @from from a first index, with the counter read after the loop;
    // @signed has a signed bound and stores a parameter; @stepped stores
    // through a pointer that steps beside a counter starting at one, and
    // the pointer is read after the loop.  A word whose bytes differ, a
    // volatile store and a store narrower than the step each keep the loop.
    let source = r#"
function @ordered(%p : ptr, %n : i64) -> void [binding=strong, object=ordered, no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i64 [^entry: 0, ^body: %j]
    %c = cmp ult i64 %i, %n
    branch %c, ^body, ^done
  block ^body:
    %a = index u8 %p, %i
    store u8 255, %a
    %j = binary add i64 %i, 1
    jump ^head
  block ^done:
    return void
}
function @from(%p : ptr, %first : i64, %n : i64) -> i64 [binding=strong, object=from, no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i64 [^entry: %first, ^body: %j]
    %c = cmp ult i64 %i, %n
    branch %c, ^body, ^done
  block ^body:
    %a = index u32 %p, %i
    store u32 4294967295, %a
    %j = binary add i64 %i, 1
    jump ^head
  block ^done:
    return i64 %i
}
function @signed(%p : ptr, %n : i64, %b : u8) -> void [binding=strong, object=signed, no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i64 [^entry: 0, ^body: %j]
    %c = cmp lt i64 %i, %n
    branch %c, ^body, ^done
  block ^body:
    %a = index u8 %p, %i
    store u8 %b, %a
    %j = binary add i64 %i, 1
    jump ^head
  block ^done:
    return void
}
function @stepped(%p : ptr, %n : i64) -> ptr [binding=strong, object=stepped, no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i64 [^entry: 1, ^body: %j]
    %q = phi ptr [^entry: %p, ^body: %r]
    %c = cmp ult i64 %i, %n
    branch %c, ^body, ^done
  block ^body:
    store u16 0, %q
    %r = index u16 %q, 1
    %j = binary add i64 %i, 1
    jump ^head
  block ^done:
    return ptr %q
}
function @mixed(%p : ptr, %n : i64) -> void [binding=strong, object=mixed, no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i64 [^entry: 0, ^body: %j]
    %c = cmp ult i64 %i, %n
    branch %c, ^body, ^done
  block ^body:
    %a = index u32 %p, %i
    store u32 1, %a
    %j = binary add i64 %i, 1
    jump ^head
  block ^done:
    return void
}
function @watched(%p : ptr, %n : i64) -> void [binding=strong, object=watched, no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i64 [^entry: 0, ^body: %j]
    %c = cmp ult i64 %i, %n
    branch %c, ^body, ^done
  block ^body:
    %a = index u8 %p, %i
    store volatile u8 255, %a
    %j = binary add i64 %i, 1
    jump ^head
  block ^done:
    return void
}
function @strided(%p : ptr, %n : i64) -> void [binding=strong, object=strided, no_inline=yes] {
  block ^entry:
    jump ^head
  block ^head:
    %i = phi i64 [^entry: 0, ^body: %j]
    %c = cmp ult i64 %i, %n
    branch %c, ^body, ^done
  block ^body:
    %a = index u16 %p, %i
    store u8 0, %a
    %j = binary add i64 %i, 1
    jump ^head
  block ^done:
    return void
}
"#;
    let output = optimize(source);
    let body = |name: &str| {
        output
            .split(&format!("function @{name}("))
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .unwrap_or_else(|| panic!("{output}"))
            .to_string()
    };
    let ordered = body("ordered");
    assert!(
        ordered.contains("@__cppgm_builtin_memset(%p, 255, %n)"),
        "{output}"
    );
    assert!(
        !ordered.contains("phi") && !ordered.contains("store") && !ordered.contains("branch"),
        "{output}"
    );
    let from = body("from");
    assert!(from.contains("index u32 %p, %first"), "{output}");
    assert_eq!(
        from.matches("@__cppgm_builtin_memset(").count(),
        1,
        "{output}"
    );
    assert!(from.contains("cmp ult i64 %first, %n"), "{output}");
    assert!(from.contains("select i64"), "{output}");
    assert!(
        !from.contains("phi") && !from.contains("store") && !from.contains("branch"),
        "{output}"
    );
    let signed = body("signed");
    assert!(signed.contains("convert zext i32 u8 %b"), "{output}");
    assert!(signed.contains("cmp gt i64 %n, 0"), "{output}");
    assert_eq!(
        signed.matches("@__cppgm_builtin_memset(%p, ").count(),
        1,
        "{output}"
    );
    assert!(
        !signed.contains("phi") && !signed.contains("store") && !signed.contains("branch"),
        "{output}"
    );
    let stepped = body("stepped");
    assert!(stepped.contains("cmp ugt i64 %n, 1"), "{output}");
    assert_eq!(
        stepped.matches("@__cppgm_builtin_memset(%p, 0, ").count(),
        1,
        "{output}"
    );
    assert!(
        !stepped.contains("phi") && !stepped.contains("store") && !stepped.contains("branch"),
        "{output}"
    );
    for kept in ["mixed", "watched", "strided"] {
        let kept = body(kept);
        assert!(kept.contains("phi") && kept.contains("store"), "{output}");
        assert!(!kept.contains("@__cppgm_builtin_memset"), "{output}");
    }
}

#[test]
fn a_slot_indexed_by_a_value_keeps_what_it_holds() {
    // An index of a slot by a value makes a pointer into the slot; it does
    // not let the slot's address out.  A store through a pointer that was
    // not made from the address cannot reach the slot, so what the slot
    // holds is still known after it.  A store through the indexed pointer,
    // a join of it with another pointer, and a call that may keep it each
    // leave the slot to be read again.  An array iterator that keeps its
    // position in the slot beside the bytes it copies out is a counted
    // loop once the position is known, and unrolls to one store.
    let source = r#"
declare function @keep(%p : ptr) -> void [unwind=no, linkage=c, binding=strong, object=keep]

function @kept(%out : i64, %i : i64, %v : i64) -> i64 [binding=strong, object=kept, no_inline=yes] {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    store i64 %v, %p
    %d = index i8 %p, 8
    store i64 7, %d
    %at = index u8 %d, %i
    %b = load u8 %at
    %o = copy ptr %out
    store u8 %b, %o
    %r = load i64 %p
    return i64 %r
}

function @written(%i : i64, %v : i64) -> i64 [binding=strong, object=written, no_inline=yes] {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    store i64 %v, %p
    %d = index i8 %p, 8
    store i64 7, %d
    %at = index u8 %p, %i
    store u8 1, %at
    %r = load i64 %p
    return i64 %r
}

function @joined(%out : ptr, %i : i64, %v : i64, %c : i64) -> i64 [binding=strong, object=joined, no_inline=yes] {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    store i64 %v, %p
    %d = index i8 %p, 8
    store i64 7, %d
    %at = index u8 %p, %i
    %k = cmp eq i64 %c, 0
    branch %k, ^a, ^b
  block ^a:
    jump ^b
  block ^b:
    %q = phi ptr [^entry: %at, ^a: %out]
    store u8 1, %q
    %r = load i64 %p
    return i64 %r
}

function @handed(%out : i64, %i : i64, %v : i64) -> i64 [binding=strong, object=handed, no_inline=yes] {
  slot $s : obj<16x8>
  block ^entry:
    %p = addr $s
    store i64 %v, %p
    %d = index i8 %p, 8
    store i64 7, %d
    %at = index u8 %p, %i
    call void @keep(%at)
    store i64 %v, %p
    %o = copy ptr %out
    store u8 1, %o
    %r = load i64 %p
    return i64 %r
}

function @word(%o128 : i128, %len : i64, %value : u32) -> i64 [binding=strong, object=word, no_inline=yes] {
  slot $it : obj<24x8>
  block ^entry:
    %oi = convert trunc i64 i128 %o128
    %out = copy ptr %oi
    %p = addr $it
    store i64 0, %p
    %e = index i8 [projection=field] %p, 8
    store i64 4, %e
    %d = index i8 [projection=field] %p, 16
    %z = convert zext i64 u32 %value
    store i64 %z, %d
    %data = index u8 %p, 16
    jump ^loop
  block ^loop:
    %n = phi i64 [^loop: %n1, ^entry: %len]
    %i = phi i64 [^loop: %next, ^entry: 0]
    %i1 = binary add i64 %i, 1
    store i64 %i1, %p
    %at = index u8 %data, %i
    %b = load u8 %at
    %o = index u8 %out, %n
    store u8 %b, %o
    %n1 = binary add i64 %n, 1
    %next = load i64 %p
    %c = cmp ne i64 %next, 4
    branch %c, ^loop, ^done
  block ^done:
    return i64 %n1
}
"#;
    let output = optimize(source);
    let body = |name: &str| {
        output
            .split(&format!("function @{name}("))
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .unwrap_or_else(|| panic!("{output}"))
            .to_string()
    };
    let kept = body("kept");
    assert!(
        !kept.contains("load i64") && kept.contains("return i64 %v"),
        "{output}"
    );
    for name in ["written", "joined", "handed"] {
        assert_eq!(body(name).matches("load i64").count(), 1, "{output}");
    }
    let word = body("word");
    assert!(
        !word.contains("branch") && !word.contains("store u8") && !word.contains("load"),
        "{output}"
    );
    assert_eq!(word.matches("store u32 %value").count(), 1, "{output}");
}

#[test]
fn stores_of_the_parts_of_one_value_become_one_store() {
    // Neighbouring stores that hold the next bits of one value, low part
    // at the low address, are one store of those bits: at literal offsets,
    // at an index that moves by a literal, from the middle of a wider
    // value, and for literal parts.  Parts stored high byte first are not
    // the value as it lies in memory, and parts with a read between them
    // cannot be stored at once: both keep their stores.
    let source = r#"
function @bytes(%out : ptr, %v : u32) -> void [binding=strong, object=bytes, no_inline=yes] {
  block ^entry:
    %b0 = convert trunc u8 u32 %v
    store u8 %b0, %out
    %s1 = binary ushr u32 %v, 8
    %b1 = convert trunc u8 u32 %s1
    %p1 = index u8 %out, 1
    store u8 %b1, %p1
    %s2 = binary ushr u32 %v, 16
    %b2 = convert trunc u8 u32 %s2
    %p2 = index u8 %out, 2
    store u8 %b2, %p2
    %s3 = binary ushr u32 %v, 24
    %b3 = convert trunc u8 u32 %s3
    %p3 = index u8 %out, 3
    store u8 %b3, %p3
    return void
}

function @at_index(%out : ptr, %n : i64, %v : u32) -> void [binding=strong, object=at_index, no_inline=yes] {
  block ^entry:
    %b0 = convert trunc u8 u32 %v
    %p0 = index u8 %out, %n
    store u8 %b0, %p0
    %s1 = binary ushr u32 %v, 8
    %b1 = convert trunc u8 u32 %s1
    %n1 = binary add i64 %n, 1
    %p1 = index u8 %out, %n1
    store u8 %b1, %p1
    %s2 = binary ushr u32 %v, 16
    %b2 = convert trunc u8 u32 %s2
    %n2 = binary add i64 %n, 2
    %p2 = index u8 %out, %n2
    store u8 %b2, %p2
    %s3 = binary ushr u32 %v, 24
    %b3 = convert trunc u8 u32 %s3
    %n3 = binary add i64 %n, 3
    %p3 = index u8 %out, %n3
    store u8 %b3, %p3
    return void
}

function @middle(%out : ptr, %v : i64) -> void [binding=strong, object=middle, no_inline=yes] {
  block ^entry:
    %s0 = binary ushr i64 %v, 16
    %b0 = convert trunc u8 i64 %s0
    store u8 %b0, %out
    %s1 = binary ushr i64 %v, 24
    %b1 = convert trunc u8 i64 %s1
    %p1 = index u8 %out, 1
    store u8 %b1, %p1
    %s2 = binary ushr i64 %v, 32
    %b2 = convert trunc u8 i64 %s2
    %p2 = index u8 %out, 2
    store u8 %b2, %p2
    %s3 = binary ushr i64 %v, 40
    %b3 = convert trunc u8 i64 %s3
    %p3 = index u8 %out, 3
    store u8 %b3, %p3
    return void
}

function @literals(%out : ptr) -> void [binding=strong, object=literals, no_inline=yes] {
  block ^entry:
    store u8 1, %out
    %p1 = index u8 %out, 1
    store u8 2, %p1
    %p2 = index u8 %out, 2
    store u8 3, %p2
    %p3 = index u8 %out, 3
    store u8 4, %p3
    return void
}

function @reversed(%out : ptr, %v : u32) -> void [binding=strong, object=reversed, no_inline=yes] {
  block ^entry:
    %s0 = binary ushr u32 %v, 24
    %b0 = convert trunc u8 u32 %s0
    store u8 %b0, %out
    %s1 = binary ushr u32 %v, 16
    %b1 = convert trunc u8 u32 %s1
    %p1 = index u8 %out, 1
    store u8 %b1, %p1
    %s2 = binary ushr u32 %v, 8
    %b2 = convert trunc u8 u32 %s2
    %p2 = index u8 %out, 2
    store u8 %b2, %p2
    %b3 = convert trunc u8 u32 %v
    %p3 = index u8 %out, 3
    store u8 %b3, %p3
    return void
}

function @read_between(%out : ptr, %other : ptr, %v : u32) -> u8 [binding=strong, object=read_between, no_inline=yes] {
  block ^entry:
    %b0 = convert trunc u8 u32 %v
    store u8 %b0, %out
    %x = load u8 %other
    %s1 = binary ushr u32 %v, 8
    %b1 = convert trunc u8 u32 %s1
    %p1 = index u8 %out, 1
    store u8 %b1, %p1
    return u8 %x
}
"#;
    let output = optimize(source);
    let body = |name: &str| {
        output
            .split(&format!("function @{name}("))
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .unwrap_or_else(|| panic!("{output}"))
            .to_string()
    };
    for name in ["bytes", "at_index", "middle", "literals"] {
        let joined = body(name);
        assert_eq!(joined.matches("store u32").count(), 1, "{output}");
        assert!(!joined.contains("store u8"), "{output}");
    }
    assert!(body("bytes").contains("store u32 %v, %out"), "{output}");
    assert!(
        body("middle").contains("binary ushr i64 %v, 16"),
        "{output}"
    );
    assert!(body("literals").contains("store u32 67305985"), "{output}");
    assert_eq!(body("reversed").matches("store u8").count(), 4, "{output}");
    assert_eq!(
        body("read_between").matches("store u8").count(),
        2,
        "{output}"
    );
}

#[test]
fn a_later_difference_reuses_the_arithmetic_value() {
    let output = optimize(
        r#"
function @distance(%a : i64, %b : i64) -> i64 [binding=strong, object=distance, no_inline=yes] {
  block ^entry:
    %d = binary sub i64 %a, %b
    branch %d, ^yes, ^no
  block ^yes:
    %other = binary sub i64 %a, %b
    return i64 %other
  block ^no:
    return i64 0
}
"#,
    );
    assert!(output.contains("binary sub i64 %a, %b"), "{output}");
}

#[test]
fn a_branch_on_a_difference_tests_that_its_operands_differ() {
    // A difference only a branch reads is nonzero where its operands
    // differ, and is written as that comparison: a loop that leaves when
    // its count reaches a bound this way is a counted loop, here four
    // bytes copied out of a slot whose position is known.  A difference
    // with another reader stays.
    let source = r#"
function @differ(%out : ptr, %a : i64, %b : i64) -> void [binding=strong, object=differ, no_inline=yes] {
  block ^entry:
    %d = binary sub i64 %a, %b
    branch %d, ^yes, ^no
  block ^yes:
    store i64 %a, %out
    return void
  block ^no:
    return void
}

function @both(%out : ptr, %a : i64, %b : i64) -> i64 [binding=strong, object=both, no_inline=yes] {
  block ^entry:
    %d = binary sub i64 %a, %b
    branch %d, ^yes, ^no
  block ^yes:
    store i64 %a, %out
    return i64 %d
  block ^no:
    return i64 %d
}

function @append(%dst : ptr, %at : i64, %word : u32) -> i64 [binding=strong, object=append, no_inline=yes] {
  slot $state : obj<24x8>
  block ^entry:
    %cursor = addr $state
    %bytes = index u8 %cursor, 8
    store u32 %word, %bytes
    jump ^copy
  block ^copy:
    %i = phi i64 [^entry: 0, ^copy: %again]
    %pos = phi i64 [^entry: %at, ^copy: %end]
    %next = binary add i64 %i, 1
    store i64 %next, %cursor
    %from = index u8 %bytes, %i
    %byte = load u8 %from
    %to = index u8 %dst, %pos
    store u8 %byte, %to
    %end = binary add i64 %pos, 1
    %again = load i64 %cursor
    %more = binary sub i64 4, %again
    branch %more, ^copy, ^done
  block ^done:
    return i64 %end
}
"#;
    let output = optimize(source);
    let body = |name: &str| {
        output
            .split(&format!("function @{name}("))
            .nth(1)
            .and_then(|rest| rest.split("\n}").next())
            .unwrap_or_else(|| panic!("{output}"))
            .to_string()
    };
    assert!(body("differ").contains("cmp ne i64 %a, %b"), "{output}");
    assert!(!body("differ").contains("binary sub"), "{output}");
    assert!(body("both").contains("binary sub i64 %a, %b"), "{output}");
    let append = body("append");
    assert!(!append.contains("branch"), "{output}");
    assert!(!append.contains("load u8"), "{output}");
    assert_eq!(append.matches("store u32").count(), 1, "{output}");
}

#[test]
fn recursive_inlining_keeps_a_new_cleanup_target() {
    // Inlining guarded adds a cleanup before the recursive call is visited.
    // The caller's original shape had no exception edges.
    let output = optimize(
        r#"
declare function @advance(%p : ptr) -> ptr
declare function @work(%p : ptr) -> void
declare function @recover(%exception : ptr) -> void

function @guarded(%p : ptr, %skip : i64) -> void {
  block ^entry:
    store u8 1, %p
    branch %skip, ^done, ^try
  block ^try:
    eh_cleanup ^cleanup
    call void @work(%p)
    eh_end
    jump ^done
  block ^cleanup:
    %ex = exception ptr
    call void @recover(%ex)
    jump ^done
  block ^done:
    return void
}

function @walk(%p : ptr, %n : i64) -> void {
  block ^entry:
    %test = load u8 %p
    branch %test, ^call, ^recurse
  block ^call:
    call void @guarded(%p, %n)
    jump ^done
  block ^recurse:
    %next = call ptr @advance(%p)
    call void @walk(%next, %n)
    call void @work(%p)
    jump ^done
  block ^done:
    return void
}
"#,
    );
    let walk = output.split("function @walk(").nth(1).unwrap();
    assert!(
        walk.contains("eh_cleanup") && walk.contains("call void @recover"),
        "{output}"
    );
}

#[test]
fn a_long_fixed_copy_is_a_call_of_the_library_where_a_backend_asks() {
    // A backend whose own code for a fixed copy of some hundred bytes is a
    // loop hands such copies to the C library, one body at a time.  Only the
    // sizes it names change, the callee is declared with the first copy that
    // needs it, and a program that has given the name to something else
    // keeps its copies.
    let read = |source: &str| {
        let mut program = Program::new().unwrap();
        let mut error = ByteString::new();
        let text = ByteString::from_bytes(source.as_bytes()).unwrap();
        let name = ByteString::from_bytes(b"test.lowir").unwrap();
        assert!(
            matches!(
                read_program_text(&mut program, &text, &name, &mut error),
                Ok(true)
            ),
            "{}",
            String::from_utf8_lossy(error.as_bytes())
        );
        program
    };
    let written = |program: &Program| {
        let mut text = ByteString::new();
        write_program(program, &mut text).unwrap();
        String::from_utf8(text.as_bytes().to_vec()).unwrap()
    };
    let symbol = |program: &Program, name: &[u8]| {
        let found = program.find_symbol(program.names().find_bytes(name));
        assert_ne!(found, crate::lowir_instruction_h::kNoId);
        found
    };
    let functions = r#"
function @short(%dst : ptr, %src : ptr) -> void [no_inline=yes] {
  block ^entry:
    copyobj 496x8 %src, %dst
    return void
}

function @copies(%dst : ptr, %src : ptr) -> void [no_inline=yes] {
  block ^entry:
    copyobj 511x1 %src, %dst
    copyobj 512x8 %src, %dst
    copyobj 3071x1 %src, %dst
    copyobj 3072x8 %src, %dst
    return void
}
"#;
    let mut program = read(functions);
    let short = symbol(&program, b"short");
    assert!(!call_library_for_long_copies(&mut program, short, 512, 3072).unwrap());
    let untouched = written(&program);
    assert!(!untouched.contains("memcpy"), "{untouched}");
    let copies = symbol(&program, b"copies");
    assert!(call_library_for_long_copies(&mut program, copies, 512, 3072).unwrap());
    let output = written(&program);
    assert_eq!(output.matches("copyobj").count(), 3, "{output}");
    for kept in ["copyobj 496x8", "copyobj 511x1", "copyobj 3072x8"] {
        assert!(output.contains(kept), "{output}");
    }
    assert_eq!(
        output.matches("call ptr @__cppgm_builtin_memcpy(").count(),
        2
    );
    for size in ["512", "3071"] {
        let call = format!("call ptr @__cppgm_builtin_memcpy(%dst, %src, {size})");
        assert!(output.contains(&call), "{output}");
    }
    // What was written reads back as a program.
    read(&output);

    let taken = format!(
        "global @__cppgm_builtin_memcpy : obj<8x8> [binding=internal] = {{\n  i64 0\n}}\n{functions}"
    );
    let mut program = read(&taken);
    let copies = symbol(&program, b"copies");
    assert!(!call_library_for_long_copies(&mut program, copies, 512, 3072).unwrap());
    assert_eq!(written(&program).matches("copyobj").count(), 5);
}
