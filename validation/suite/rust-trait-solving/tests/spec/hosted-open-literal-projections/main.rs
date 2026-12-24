//! A literal whose type is still open can be the `Self` of a projection. If
//! only one impl can apply to an integer or a float, that impl gives the
//! projection's type, and the literal keeps its open type inside it.

trait Listed {
    type List;
    fn listed(self) -> Self::List;
}

impl<T> Listed for T {
    type List = Vec<T>;
    fn listed(self) -> Vec<T> {
        vec![self]
    }
}

fn list_of<T>(value: T) -> <T as Listed>::List {
    value.listed()
}

trait Doubled {
    type Double;
    fn double(self) -> Self::Double;
}

impl Doubled for u8 {
    type Double = [u8; 2];
    fn double(self) -> [u8; 2] {
        [self, self]
    }
}

impl Doubled for &str {
    type Double = String;
    fn double(self) -> String {
        self.repeat(2)
    }
}

#[cfg(two_integers)]
impl Doubled for u16 {
    type Double = [u16; 2];
    fn double(self) -> [u16; 2] {
        [self, self]
    }
}

fn main() {
    // A later element decides the type of the first one.
    let mut list = list_of(1);
    list.push(3_u16);
    println!("{list:?} {}", size_of_val(&list[0]));

    let mut list = 1.5.listed();
    list.push(2_f32);
    println!("{list:?} {}", size_of_val(&list[0]));

    let mut nested = 1.listed().listed();
    nested[0].push(-4_i8);
    println!("{nested:?} {}", nested[0].len());

    // Without another use, the literal has its default type.
    println!("{}", size_of_val(&list_of(7)[0]));

    // The sole impl for an integer decides the literal too.
    println!("{:?} {}", 200.double().map(|half| half / 2), "ab".double());
}
