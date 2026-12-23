// In a static's initializer, a borrow of another static's value is promoted:
// the temporary lives as long as the program.

#[derive(Clone, Copy, Debug)]
struct Point {
    x: u8,
    pair: [u8; 2],
}

impl Point {
    const fn moved(self, by: u8) -> Point {
        Point { x: self.x + by, ..self }
    }
}

#[derive(Debug)]
struct Path {
    points: &'static [Point],
    name: &'static str,
}

impl Path {
    const fn new(name: &'static str) -> Path {
        Path { points: &[], name }
    }
    const fn with(self, points: &'static [Point]) -> Path {
        Path { points, ..self }
    }
}

static ORIGIN: Point = Point { x: 1, pair: [2, 3] };
static ROW: [Point; 2] = [ORIGIN, ORIGIN.moved(4)];

static ONE: Path = Path::new("one").with(&[ORIGIN]);
static TWO: Path = Path::new("two").with(&[ROW[1], ROW[0]]);
static BUILT: Path = Path::new("built").with(&[
    ORIGIN.moved(2),
    Point { x: ORIGIN.pair[1], ..ORIGIN },
]);
static BOUND: Path = {
    let points: &'static [Point] = &[ORIGIN];
    Path::new("bound").with(points)
};
static PICKED: Path = if ORIGIN.x > 1 {
    Path::new("none")
} else {
    Path::new("picked").with(&[ORIGIN])
};
static PATHS: [Path; 2] = [
    Path::new("first").with(&[ORIGIN]),
    Path::new("second").with(&[ORIGIN, ROW[1]]),
];

fn main() {
    for path in [&ONE, &TWO, &BUILT, &BOUND, &PICKED, &PATHS[0], &PATHS[1]] {
        print!("{}:", path.name);
        for point in path.points {
            print!(" {} {:?}", point.x, point.pair);
        }
        println!();
    }
}
