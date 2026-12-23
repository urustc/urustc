use brand::{Token, View, with};

fn main() {
    let sum = with(|given| {
        // The constant takes the brand of the value that replaces it.
        let mut token = Token::NONE;
        let first = token.raw();
        let before = token.same(given);
        token = given;
        (first + token.raw(), before, token.same(given))
    });
    let local = sum.0 * 2;
    let mut view = View::FIVE;
    let five = *view.value;
    view = View { value: &local };
    println!("{sum:?} {five} {}", view.value);
}
