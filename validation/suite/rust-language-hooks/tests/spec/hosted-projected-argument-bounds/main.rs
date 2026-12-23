// Associated types as the arguments of a struct whose parameter is bounded by
// `Copy` or `Clone`: the bound holds for the type each one stands for.

#[derive(Clone, Copy)]
struct Unit<T: Copy>(T);

#[derive(Clone)]
struct Kept<T: Clone>(T);

trait Measure {
    type Out;
}
impl Measure for u8 {
    type Out = f32;
}
impl Measure for f32 {
    type Out = u64;
}
impl<T> Measure for Vec<T> {
    type Out = Option<T>;
}

struct Line {
    unit: Unit<<<u8 as Measure>::Out as Measure>::Out>,
}

type Scale<T> = Unit<<T as Measure>::Out>;

fn length(line: &Line, scale: Scale<u8>) -> f32 {
    line.unit.0 as f32 * scale.0
}

trait Table {
    type Row: Copy;
    fn row(&self) -> Self::Row;
}
impl Table for Line {
    type Row = Unit<<f32 as Measure>::Out>;
    fn row(&self) -> Self::Row {
        self.unit
    }
}

// Under the function's own bounds.
fn first<T: Copy>(unit: Unit<<Vec<T> as Measure>::Out>) -> Option<T> {
    unit.0
}
fn read<M: Measure<Out = u8>>(unit: Unit<M::Out>) -> u8 {
    unit.0
}
fn twice<M: Measure<Out = T>, T: Clone>(kept: &Kept<M::Out>) -> [T; 2] {
    [kept.0.clone(), kept.0.clone()]
}

struct Raw;
impl Measure for Raw {
    type Out = u8;
}
struct Text;
impl Measure for Text {
    type Out = String;
}

fn main() {
    let line = Line { unit: Unit(3) };
    println!("{} {}", length(&line, Unit(1.5)), line.row().0);
    println!("{:?} {}", first(Unit(Some('c'))), read::<Raw>(Unit(4)));
    println!("{:?}", twice::<Text, _>(&Kept("ab".to_string())));
}
