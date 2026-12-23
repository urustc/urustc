//# bin main
// A by-reference binding of a guarded arm is made once, before the guard,
// and the arm reads that one (`src/bodies/guard.rs`).
use std::cell::Cell;
use std::hint::black_box;

thread_local!(static CALLS: Cell<u32> = const { Cell::new(0) });

fn seen(b: bool) -> bool {
    CALLS.with(|c| c.set(c.get() + 1));
    b
}

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        print!("<{}>", self.0);
    }
}

fn first_or_second(p: &mut (u32, u32)) -> &mut u32 {
    match p {
        (a, _) if *a > 5 => a,
        (_, b) => b,
    }
}

fn kept(p: &mut (u32, u32), take: bool) -> u32 {
    let mut saved = &0;
    match p {
        (a, _)
            if {
                saved = a;
                seen(take)
            } =>
        {
            p.1 += 8;
            let sum = *saved + *a;
            *a = 70;
            sum
        }
        (3, b) => {
            *b = 9;
            1
        }
        _ => {
            p.0 += 5;
            0
        }
    }
}

/// Each alternative in turn binds the same two names.
fn either(p: &mut (u32, u32, u32), n: u32) -> u32 {
    match p {
        (a, b, _) | (b, a, _) | (_, b, a) if seen(*a == n) => {
            std::mem::swap(a, b);
            *a += 100;
            *b
        }
        (_, _, c) => {
            *c += 1;
            0
        }
    }
}

fn whole(p: &mut Option<(u32, String)>) -> usize {
    match p {
        Some(w) if w.1.len() > 2 && w.0 == 1 => {
            w.1.push('x');
            w.1.len()
        }
        Some((n, s)) if s.is_empty() => {
            *n += 1;
            s.push_str("abc");
            0
        }
        Some((2, s)) => s.len() * 10,
        rest => {
            *rest = None;
            99
        }
    }
}

fn mixed(mut p: (Loud, Loud, String), n: u32) -> u32 {
    match p {
        (ref mut a, b, _) if seen(a.0 == n) => {
            a.0 += b.0;
            a.0
        }
        (a, ref mut b, ref s) if seen(b.0 == n && s.len() == 1) => {
            b.0 += a.0;
            b.0
        }
        (_, _, s) => s.len() as u32,
    }
}

fn chained(p: &mut (Option<u32>, u32)) -> u32 {
    match p {
        (Some(a), b) if let Some(d) = a.checked_sub(*b) && seen(d > 1) => {
            *a = d;
            *b += d;
            *a * *b
        }
        (a @ None, b) if *b > 3 => {
            *a = Some(*b);
            *b = 0;
            7
        }
        (_, b) => *b,
    }
}

fn nested(p: &mut (u32, (u32, u32)), q: (u32, u32)) -> u32 {
    match p {
        (a, (b, c)) if match q {
            (ref d, e) if *d == *a => e == *b,
            (1, ref e) => *e == *c,
            _ => false,
        } =>
        {
            *a = *b + *c;
            *b = 0;
            *a
        }
        (0, w) if w.0 == w.1 => {
            w.1 = 4;
            w.0
        }
        _ => 1000,
    }
}

enum Shape {
    Line(u32, u32),
    Dot(u32),
    Named { size: u32, tag: Option<Box<u32>> },
    Empty,
}

/// Each arm starts with the tag that the guarded ones before it tested.
fn part(s: &mut Shape, least: u32) -> Option<&mut u32> {
    match s {
        Shape::Line(a, _) if *a >= least => Some(a),
        Shape::Dot(d) if *d >= least => Some(d),
        Shape::Line(_, b) if *b >= least => Some(b),
        Shape::Named { size, .. } if *size >= least => Some(size),
        Shape::Named { tag, .. } => tag.as_deref_mut(),
        Shape::Line(..) | Shape::Dot(_) | Shape::Empty => None,
    }
}

fn slices(v: &mut [u32]) -> u32 {
    match v {
        [a, rest @ .., z] if rest.len() > 1 && *a < *z => {
            rest[0] = *a;
            std::mem::swap(a, z);
            rest.iter().sum()
        }
        [a, 2] => {
            *a = 0;
            2
        }
        [a, ..] if *a == 1 => {
            *a = 11;
            1
        }
        _ => 0,
    }
}

fn main() {
    let mut p = (4, 2);
    *first_or_second(&mut p) = 9;
    *first_or_second(&mut p) += 1;
    p.0 = 8;
    *first_or_second(&mut p) += 1;
    println!("{p:?}");
    for take in [true, false, true] {
        println!("{} {p:?}", kept(black_box(&mut p), take));
    }
    p = (3, 1);
    println!("{} {p:?}", kept(&mut p, false));
    for n in 1..6 {
        let mut t = (1, 2, 3);
        println!("{} {t:?} {}", either(&mut t, n), CALLS.with(|c| c.take()));
    }
    let mut o = Some((1, String::from("ab")));
    for _ in 0..2 {
        println!("{} {o:?}", whole(&mut o));
        o.get_or_insert((1, String::from("abcd")));
    }
    for (n, s) in [(1, ""), (2, "pq"), (3, "r")] {
        let mut o = Some((n, s.to_string()));
        println!("{} {o:?}", whole(&mut o));
    }
    for (n, s) in [(1, "s"), (2, "s"), (2, "st"), (3, "stu")] {
        println!(" = {}", mixed((Loud(1), Loud(2), s.to_string()), n));
    }
    for mut c in [(Some(9), 3), (Some(4), 3), (Some(1), 3), (None, 4), (None, 2)] {
        println!("{} {c:?}", chained(&mut c));
    }
    for (mut n, q) in [((5, (6, 7)), (5, 6)), ((5, (6, 7)), (1, 7)), ((0, (2, 2)), (9, 9)), ((0, (2, 3)), (0, 0))] {
        println!("{} {n:?}", nested(&mut n, q));
    }
    let mut shapes = [
        Shape::Line(1, 5),
        Shape::Dot(3),
        Shape::Named { size: 2, tag: Some(Box::new(4)) },
        Shape::Named { size: 9, tag: None },
        Shape::Empty,
    ];
    for least in [4, 1, 3, 100, 50] {
        for s in &mut shapes {
            match part(black_box(s), least) {
                Some(x) => {
                    print!(" {x}");
                    *x += least;
                }
                None => print!(" -"),
            }
        }
        println!();
    }
    for v in [&mut [1, 5, 6, 9][..], &mut [7, 2], &mut [1, 3, 3], &mut [1], &mut []] {
        println!("{} {v:?}", slices(v));
    }
}
//# output
(9, 10)
18 (70, 18)
0 (75, 18)
150 (70, 26)
1 (3, 9)
1 (102, 1, 3) 5
2 (2, 101, 3) 2
3 (1, 3, 102) 3
0 (1, 2, 4) 3
0 (1, 2, 4) 3
99 None
5 Some((1, "abcdx"))
0 Some((2, "abc"))
20 Some((2, "pq"))
99 None
<2><3> = 3
<1><3> = 3
<1><2> = 2
<1><2> = 3
54 (Some(6), 9)
3 (Some(4), 3)
3 (Some(1), 3)
7 (Some(4), 0)
2 (None, 2)
13 (13, (0, 7))
13 (13, (0, 7))
2 (0, (2, 4))
1000 (0, (2, 3))
 5 - 4 9 -
 1 3 2 13 -
 9 4 3 14 -
 - - 8 - -
 - - 108 - -
7 [9, 1, 6, 1]
2 [0, 2]
1 [11, 3, 3]
1 [11]
0 []
