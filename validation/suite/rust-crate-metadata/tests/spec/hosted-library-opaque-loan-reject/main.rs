fn main() {
    let first = 1;
    let both = {
        let second = 2;
        counts::both(&first, &second)
    };
    let _copy = both;
}
