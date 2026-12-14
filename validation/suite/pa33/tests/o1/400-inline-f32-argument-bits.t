# Inlining a literal argument preserves the f32 bits read through an integer view.
function @main() -> i32 {
  block ^entry:
    %unsigned = call u32 @bits_unsigned(1.00000001490116119e-1)
    %signed = call i32 @bits_signed(-0.0)
    %spilled = call u32 @bits_spilled(1.0)
    %unsigned_ok = cmp eq u32 %unsigned, 0x3dcccccd
    %signed_ok = cmp eq i32 %signed, -2147483648
    %spilled_ok = cmp eq u32 %spilled, 0x3f800000
    %direct_ok = binary and i1 %unsigned_ok, %signed_ok
    %ok = binary and i1 %direct_ok, %spilled_ok
    %status = select i32 %ok, 61, 1
    return i32 %status
}

function @bits_unsigned(%arg : f32) -> u32 {
  slot $view : obj<4x4>

  block ^entry:
    store f32 %arg, $view
    %bits = load u32 $view
    return u32 %bits
}

function @bits_signed(%arg : f32) -> i32 {
  slot $view : obj<4x4>

  block ^entry:
    store f32 %arg, $view
    %bits = load i32 $view
    return i32 %bits
}

function @bits_spilled(%arg : f32) -> u32 {
  slot $value : f32
  slot $view : obj<4x4>

  block ^entry:
    store f32 %arg, $value
    %value = load f32 $value
    store f32 %value, $view
    %bits = load u32 $view
    return u32 %bits
}
