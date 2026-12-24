//! Where one branch of `cfg_select!` ends and the next begins. A branch
//! without braces is an expression, as in a match arm: it needs no comma
//! when it ends in a block, or when it is the last one.

fn twice(value: u32) -> u32 {
    value * 2
}

fn pair<A, B>(first: A, second: B) -> (A, B) {
    (first, second)
}

fn choose(code: u32) -> u32 {
    cfg_select! {
        any() => if code == 0 { 1 } else { 2 }
        all() => match code {
            0 => 10,
            other => twice(other),
        }
        _ => unsafe { missing(code) }
    }
}

fn last(code: u32) -> u32 {
    cfg_select! {
        any() => { code }
        _ => twice(code) + 1
    }
}

// The commas inside a branch belong to its expression.
fn commas() -> (u8, u16) {
    cfg_select! {
        all() => pair::<u8, u16>(1, 2),
        _ => pair::<u8, u16>(3, 4),
    }
}

fn closure() -> u32 {
    let add = cfg_select! {
        all() => |left: u32, right: u32| left + right,
        _ => |left: u32, _right: u32| left,
    };
    add(20, 3)
}

// Items need braces. A comma may follow them.
cfg_select! {
    any() => { const WIDTH: u32 = 32; }
    all() => { const WIDTH: u32 = 64; },
    _ => {}
}

fn main() {
    println!("{} {}", choose(0), choose(7));
    println!("{}", last(4));
    println!("{:?}", commas());
    println!("{} {}", closure(), WIDTH);
}
