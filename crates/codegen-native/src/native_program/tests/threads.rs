//! The object of a program does not tell how many threads made it.

use super::*;

/// Functions of several shapes and sizes that call one another: enough that
/// threads finish them in another order than the program's.
fn program(groups: usize) -> String {
    use std::fmt::Write;
    let mut text = String::from("declare function @log(%x : f64) -> f64\n\n");
    for k in 0..groups {
        let global = format!("global @table.{k} : i64 [storage=readonly] = {}\n", k * k);
        text.push_str(&global);
    }
    for k in 0..groups {
        let size = 160 + 8 * (k % 40);
        // A long copy, which calls a function no source names.
        write!(
            text,
            "function @copy.{k}(%from : ptr, %to : ptr) -> void {{
  block ^entry:
    copyobj {size}x8 %from, %to
    return void
}}
function @pick.{k}(%n : i64, %x : f64) -> f64 [binding=internal] {{
  block ^entry:
    %first = cmp eq i64 %n, {k}
    branch %first, ^one, ^other
  block ^one:
    %a = binary mul f64 %x, {k}.5
    return f64 %a
  block ^other:
    %second = cmp eq i64 %n, {}
    branch %second, ^two, ^rest
  block ^two:
    %b = call f64 @log(%x)
    return f64 %b
  block ^rest:
    return f64 0.25
}}
",
            k + 7
        )
        .unwrap();
        // Loops of different lengths; one clears memory.
        write!(
            text,
            "function @sum.{k}(%from : ptr, %count : i64) -> i64 [binding=internal] {{
  slot $i : i64
  slot $sum : i64
  block ^entry:
    store i64 0, $i
    store i64 0, $sum
    jump ^test
  block ^test:
    %i = load i64 $i
    %more = cmp lt i64 %i, %count
    branch %more, ^step, ^done
  block ^step:
    %at = index i64 %from, %i
    %item = load i64 %at
    store i64 0, %at
"
        )
        .unwrap();
        for step in 0..k % 23 {
            let before = if step == 0 {
                "item".to_owned()
            } else {
                format!("v{}", step - 1)
            };
            writeln!(
                text,
                "    %v{step} = binary mul i64 %{before}, {}",
                step + k + 3
            )
            .unwrap();
        }
        let last = match k % 23 {
            0 => "item".to_owned(),
            steps => format!("v{}", steps - 1),
        };
        write!(
            text,
            "    %old = load i64 $sum
    %new = binary add i64 %old, %{last}
    store i64 %new, $sum
    %next = binary add i64 %i, 1
    store i64 %next, $i
    jump ^test
  block ^done:
    %result = load i64 $sum
    return i64 %result
}}
function @all.{k}(%from : ptr, %to : ptr, %x : f64) -> f64 {{
  block ^entry:
    call void @copy.{k}(%from, %to)
    %sum = call i64 @sum.{k}(%to, {})
    %known = load i64 @table.{}
    %n = binary add i64 %sum, %known
    %mine = call f64 @pick.{k}(%n, %x)
    %other = call f64 @{}(%from, %to, %mine)
    return f64 %other
}}
",
            k + 1,
            (k * 7) % groups,
            // Chains of calls, and now and then a circle.
            if k % 9 == 0 {
                format!("all.{}", (k + 8) % groups)
            } else {
                format!("all.{}", k - 1)
            },
        )
        .unwrap();
    }
    text
}

#[test]
fn an_object_is_the_same_whatever_the_number_of_threads() {
    let text = program(64);
    for level in 0..4 {
        let object = |count| {
            let program = parse(text.as_bytes());
            let threads = Threads::exactly(count);
            compile_object_on_threads(program, level, true, SectionOptions::default(), threads)
                .unwrap()
        };
        let one = object(1);
        for count in [2, 8] {
            assert!(object(count) == one, "level {level}, {count} threads");
        }
    }
}
