//# bin main -Cpanic=unwind
// A binding only read to make another local shares its place, also when
// a later call fails (`Lower::join`).
use std::cell::RefCell;
use std::hint::black_box;

type Row = [u64; 5];

thread_local!(static LOG: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) });

fn log() -> Vec<u32> {
    LOG.with(|l| l.take())
}

struct Loud(u32, [u64; 4]);

impl Drop for Loud {
    fn drop(&mut self) {
        LOG.with(|l| l.borrow_mut().push(self.0 * 100 + self.1[3] as u32));
    }
}

#[inline(never)]
fn loud(n: u32) -> Loud {
    Loud(n, [u64::from(n); 4])
}

#[inline(never)]
fn row(n: u64) -> Row {
    [n, n + 1, n + 2, n + 3, n + 4]
}

#[inline(never)]
fn eat(r: Row) -> u64 {
    r.iter().fold(0, |s, &x| s * 3 + x)
}

#[inline(never)]
fn may_fail(at: u32, fail: u32) {
    if at == fail {
        std::panic::resume_unwind(Box::new(at));
    }
}

/// The first binding is read in each turn, and the copy changed.
#[inline(never)]
fn read_again(p: &Row, turns: usize) -> u64 {
    let first = *p;
    let mut sum = 0;
    for i in 0..turns {
        let mut second = first;
        second[i] += 100;
        black_box(&mut second);
        sum += eat(second);
    }
    sum
}

#[inline(never)]
fn stored_again(p: &mut Row, turns: u64) -> u64 {
    let mut first;
    let mut sum = 0;
    for i in 0..turns {
        first = *p;
        p[1] += i;
        let mut second = first;
        second[0] ^= 1;
        sum = sum * 7 + eat(second);
    }
    sum
}

#[inline(never)]
fn chained(n: u64) -> Row {
    let a = row(n);
    let mut b = a;
    b[0] = 50;
    let c = b;
    let mut d = c;
    d[4] = 60;
    d
}

#[inline(never)]
fn early(n: u64) -> Row {
    let a = row(n);
    if n == 3 {
        let mut b = row(9);
        b[2] = a[1];
        let c = b;
        return c;
    }
    let other = row(n * 2);
    if n == 4 { other } else { a }
}

#[inline(never)]
fn arms(n: Option<Result<Row, Row>>) -> u64 {
    let picked = match n {
        Some(Ok(r)) => {
            let copy = r;
            copy
        }
        Some(Err(r)) => r,
        None => {
            let mut made = row(7);
            made[1] = 0;
            let moved = made;
            moved
        }
    };
    let again = picked;
    eat(again)
}

#[inline(never)]
fn both(n: u64) -> (Row, Row) {
    let a = row(n);
    let b = row(n + 10);
    let c = b;
    let d = a;
    (c, d)
}

#[inline(never)]
fn moved(fail: u32) -> Loud {
    let mut a = loud(1);
    a.1[3] = 7;
    may_fail(1, fail);
    let mut b = a;
    b.1[3] = 8;
    may_fail(2, fail);
    let _side = loud(2);
    let c = b;
    may_fail(3, fail);
    c
}

#[inline(never)]
fn chosen(fail: u32, up: bool) -> Loud {
    let r = if up {
        let a = loud(4);
        may_fail(1, fail);
        let b = a;
        may_fail(2, fail);
        b
    } else {
        loud(5)
    };
    may_fail(3, fail);
    let s = r;
    s
}

#[inline(never)]
fn turns(fail: u32) {
    for i in 0..3 {
        let a = loud(6 + i);
        may_fail(i + 1, fail);
        let b = a;
        if i == 1 {
            continue;
        }
        let _c = b;
    }
}

fn plain() {
    let mut r = row(1);
    println!("{} {}", read_again(&r, 4), stored_again(&mut r, 3));
    println!("{:?} {:?} {:?} {:?}", chained(2), early(3), early(4), early(5));
    println!("{} {} {}", arms(Some(Ok(row(1)))), arms(Some(Err(row(2)))), arms(None));
    println!("{:?}", both(1));
    drop(moved(0));
    drop(chosen(0, true));
    drop(chosen(0, false));
    turns(0);
    println!("{:?}", log());
}

fn main() {
    plain();
    for fail in 0..5 {
        let run = |f: &dyn Fn()| {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|e| *e.downcast::<u32>().unwrap());
            print!("{r:?} {:?} ", log());
        };
        run(&|| drop(moved(fail)));
        run(&|| drop(chosen(fail, true)));
        run(&|| drop(chosen(fail, false)));
        run(&|| turns(fail));
        println!();
    }
}
//# output
12716 5613
[50, 3, 4, 5, 60] [9, 10, 4, 12, 13] [8, 9, 10, 11, 12] [5, 6, 7, 8, 9]
179 300 689
([11, 12, 13, 14, 15], [1, 2, 3, 4, 5])
[202, 108, 404, 505, 606, 707, 808]
Ok(()) [202, 108] Ok(()) [404] Ok(()) [505] Ok(()) [606, 707, 808] 
Err(1) [107] Err(1) [404] Ok(()) [505] Err(1) [606] 
Err(2) [108] Err(2) [404] Ok(()) [505] Err(2) [606, 707] 
Err(3) [108, 202] Err(3) [404] Err(3) [505] Err(3) [606, 707, 808] 
Ok(()) [202, 108] Ok(()) [404] Ok(()) [505] Ok(()) [606, 707, 808] 
