//! Calls a list of functions with values from a fixed sequence, and prints the bytes that
//! each returns.

/// The next word of the sequence.
fn next(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*state >> 24) ^ (*state << 40)
}

/// A value of `T`, a vector or a scalar. An element is an integer of any bits, and often the
/// smallest or the largest one, or a number with a fraction: what an operation makes of a NaN's
/// bits is not specified.
pub fn value<T: Copy>(state: &mut u64) -> T {
    let name = std::any::type_name::<T>();
    let mut value = std::mem::MaybeUninit::<T>::zeroed();
    let size = size_of::<T>();
    let bytes = unsafe { std::slice::from_raw_parts_mut(value.as_mut_ptr().cast::<u8>(), size) };
    let float = [
        ("f16", "float16", 2),
        ("f32", "float32", 4),
        ("f64", "float64", 8),
    ]
    .into_iter()
    .find(|(scalar, vector, _)| name == *scalar || name.contains(vector));
    for part in bytes.chunks_mut(float.map_or(1, |(_, _, width)| width)) {
        let word = next(state);
        let number = (word % 4001) as f64 / 16.0 - 125.0;
        match part.len() {
            1 => {
                part[0] = [0, 0x80, 0x7f, 0xff]
                    .get(word as usize & 7)
                    .copied()
                    .unwrap_or((word >> 8) as u8)
            }
            2 => part.copy_from_slice(&half(number as f32).to_le_bytes()),
            4 => part.copy_from_slice(&(number as f32).to_le_bytes()),
            _ => part.copy_from_slice(&number.to_le_bytes()),
        }
    }
    unsafe { value.assume_init() }
}

/// The bits of a half that is `number`, which is zero or from 1/16 to 128.
fn half(number: f32) -> u16 {
    let sign = (number.to_bits() >> 16) as u16 & 0x8000;
    match number.abs().to_bits() {
        0 => sign,
        // The exponent is one of 5 bits instead of 8.
        bits => sign | ((bits >> 13) - (112 << 10)) as u16,
    }
}

pub fn show<T: Copy>(name: &str, value: T) {
    let bytes =
        unsafe { std::slice::from_raw_parts((&raw const value).cast::<u8>(), size_of::<T>()) };
    let text: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    println!("{name} {text}");
}

/// Checks each `name::<constants>(types) -> type`.
macro_rules! check {
    ($state:ident; $($name:ident $(::<$($constant:literal),*>)? ($($of:ty),*) -> $to:ty;)*) => { $({
        let result: $to = $name $(::<$($constant),*>)? ($($crate::check::value::<$of>(&mut $state)),*);
        $crate::check::show(stringify!($name), result);
    })* };
}
pub(crate) use check;
