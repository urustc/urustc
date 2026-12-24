// The library's `Report<T>` requires `T: Debug`, which `Secret` is not.
use reports::Report;

struct Console;
struct Secret;

impl Report<Secret> for Console {}

fn main() {
    let _console = Console;
}
