//! `let _ = STATIC;` names the place of a static and does not read it. So the
//! value of a type without `Copy` stays where it is.
struct Label(&'static str);

impl Drop for Label {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

static LABEL: Label = Label("label");
static PAIR: (Label, u32) = (Label("pair"), 7);
static ROW: [Label; 2] = [Label("left"), Label("right")];

fn main() {
    let _ = LABEL;
    let _: Label = LABEL;
    _ = LABEL;
    let _ = PAIR.0;
    let _ = ROW[1];
    let (_, number) = PAIR;
    let [_, right] = &ROW;
    match LABEL {
        _ => println!("{} {number} {}", LABEL.0, right.0),
    }
}
