//! The bound of an associated type can relate two members of its trait.
//! `Grid` says that its cursor moves by the grid's own step, so an adapter may
//! write either name for the type in the signatures it implements.

trait Cursor: Copy {
    type Step: Copy;

    fn moved(self, by: Self::Step) -> Self;
}

impl Cursor for usize {
    type Step = isize;

    fn moved(self, by: isize) -> usize {
        self.wrapping_add_signed(by)
    }
}

trait Grid {
    type Cursor: Cursor<Step = Self::Step>;
    type Step: Copy;

    fn start(&self) -> Self::Cursor;
    fn step(&self, axis: usize) -> <Self::Cursor as Cursor>::Step;
    fn steps(&self) -> Vec<<Self::Cursor as Cursor>::Step>;
    fn walk<F: Fn(<Self::Cursor as Cursor>::Step) -> u32>(&self, visit: F) -> u32;
}

struct Rows {
    width: isize,
}

impl Grid for Rows {
    type Cursor = usize;
    type Step = isize;

    fn start(&self) -> usize {
        10
    }

    fn step(&self, axis: usize) -> isize {
        [self.width, 1][axis]
    }

    fn steps(&self) -> Vec<isize> {
        vec![self.width, 1]
    }

    fn walk<F: Fn(isize) -> u32>(&self, visit: F) -> u32 {
        visit(self.width) + visit(1)
    }
}

/// Every signature here names `Step` where the trait's name the cursor's.
struct Shared<G>(G);

impl<G: Grid> Grid for Shared<G> {
    type Cursor = G::Cursor;
    type Step = G::Step;

    fn start(&self) -> G::Cursor {
        self.0.start()
    }

    fn step(&self, axis: usize) -> Self::Step {
        self.0.step(axis)
    }

    #[cfg(not(cursor_for_step))]
    fn steps(&self) -> Vec<G::Step> {
        self.0.steps()
    }

    // The bound relates the steps, not the cursor and its step.
    #[cfg(cursor_for_step)]
    fn steps(&self) -> Vec<G::Cursor> {
        vec![self.0.start()]
    }

    fn walk<F: Fn(G::Step) -> u32>(&self, visit: F) -> u32 {
        self.0.walk(visit)
    }
}

fn main() {
    let grid = Shared(Rows { width: 4 });
    let at = grid.start().moved(grid.step(0)).moved(grid.step(1));
    println!("{at} {:?}", grid.steps());
    println!("{}", grid.walk(|step| step as u32 * 2));
}
