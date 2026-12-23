"""Borrows of the parts of locals, uses of the references, and reads, writes and moves in between.

A program is one function over a few locals of the types below. References are kept in locals of their own, some assigned
again later, and pass through calls, tuples, closures and matches. The statements stand in branches, loops and blocks, so
that a loan's life depends on the paths that lead to its last use."""

import random

# Conflicts are reported in source order, after the errors of ownership and mutability.
PLACED = {"E0499", "E0502", "E0503", "E0505", "E0506", "E0597", "E0713", "E0716"}
SUBJECT = PLACED | {"E0381", "E0382", "E0384", "E0594", "E0596"}

HEAD = """struct Inner { x: u32, y: String }
struct Outer { a: Inner, b: Inner, list: [u32; 4], more: Vec<u32>, held: Option<Inner>, boxed: Box<Inner> }
fn inner() -> Inner { Inner { x: 1, y: String::new() } }
fn outer() -> Outer { Outer { a: inner(), b: inner(), list: [0; 4], more: Vec::new(), held: None, boxed: Box::new(inner()) } }
fn see<T: ?Sized>(_: &T) {}
fn change<T: ?Sized>(_: &mut T) {}
fn eat<T>(_: T) {}
fn number(v: &mut Inner) -> &mut u32 { &mut v.x }
fn either<'a, T: ?Sized>(a: &'a T, b: &'a T) -> &'a T { if flag() { a } else { b } }
fn flag() -> bool { true }
struct Guard<'a>(&'a mut Inner);
impl Drop for Guard<'_> { fn drop(&mut self) {} }
"""

# The parts of a local of type `Outer`, with their types.
PARTS = [("", "Outer"), (".a", "Inner"), (".b", "Inner"), (".a.x", "u32"), (".a.y", "String"), (".b.x", "u32"),
         (".list", "[u32; 4]"), (".list[0]", "u32"), (".list[i]", "u32"), (".more", "Vec<u32>"), (".more[i]", "u32"),
         (".held", "Option<Inner>"), (".boxed", "Box<Inner>"), (".boxed.x", "u32"), (".boxed.y", "String")]
VALUES = {"Outer": "outer()", "Inner": "inner()", "u32": "7", "String": "String::new()", "[u32; 4]": "[1; 4]",
          "Vec<u32>": "Vec::new()", "Option<Inner>": "Some(inner())", "Box<Inner>": "Box::new(inner())"}


class Generator:
    def __init__(self, seed):
        self.random = random.Random(seed)
        self.owners = ["p", "q"]
        self.references = []  # (name, referent type, whether it is `&mut`), innermost block last
        self.names = 0
        self.loops = 0

    def name(self):
        self.names += 1
        return f"r{self.names}"

    def part(self, wanted=None):
        parts = [part for part in PARTS if wanted in (None, part[1])]
        path, kind = self.random.choice(parts)
        return self.random.choice(self.owners) + path, kind

    def borrow(self, kind, mutable):
        """An expression for a reference to a part of type `kind`."""
        choose = self.random.random()
        sign = "&mut " if mutable else "&"
        same = [name for name, referent, unique in self.references if referent == kind and (unique or not mutable)]
        if same and choose < 0.3:
            return f"{sign}*{self.random.choice(same)}"
        if kind == "u32" and mutable and choose < 0.5:
            return f"number({self.borrow('Inner', True)})"
        if not mutable and choose < 0.45:
            return f"either(&{self.part(kind)[0]}, &{self.part(kind)[0]})"
        return sign + self.part(kind)[0]

    def bind(self):
        mutable = self.random.random() < 0.5
        kind = self.random.choice(PARTS)[1]
        name = self.name()
        value = self.borrow(kind, mutable)
        again = "mut " if self.random.random() < 0.4 else ""
        self.references.append((name, kind, mutable))
        return f"let {again}{name} = {value};"

    def use(self):
        if not self.references:
            return "see(&p);"
        name, kind, mutable = self.random.choice(self.references)
        forms = [f"see({name});", f"let _ = {name};", f"see(&*{name});"]
        if mutable:
            forms += [f"change({name});", f"*{name} = {VALUES[kind]};"]
        if kind == "Inner":
            forms += [f"see(&{name}.x);", f"see(&{name}.y);"]
            if mutable:
                forms += [f"{name}.x += 1;", f"change(&mut {name}.y);", f"let _g = Guard({name});"]
        return self.random.choice(forms)

    def touch(self):
        """A read, write or move of an owner's part."""
        place, kind = self.part()
        forms = [f"see(&{place});", f"change(&mut {place});", f"{place} = {VALUES[kind]};", f"see(&{place});"]
        if kind == "u32":
            forms += [f"{place} += 1;", f"let _v = {place};", f"eat({place} + {self.part('u32')[0]});"]
        elif "[" not in place:
            forms.append(f"eat({place}); {place} = {VALUES[kind]};")
        if kind == "Vec<u32>":
            forms += [f"{place}.push({place}.len() as u32);", f"for v in &{place} {{ {self.inside()} see(v); }}"]
        if kind == "Option<Inner>":
            forms += [f"if let Some(v) = &mut {place} {{ {self.inside()} change(v); }}",
                      f"if let Some(Inner {{ x, y: ref z }}) = {place} {{ {self.inside()} eat(x); see(z); }}",
                      f"match &{place} {{ Some(v) if {{ {self.inside()} flag() }} => see(v), _ => {{}} }}"]
        if kind == "Inner":
            forms += [f"let Inner {{ x: ref mut m, .. }} = {place}; {self.inside()} change(m);",
                      f"let mut f = || {place}.x += 1; {self.inside()} f();",
                      f"let f = || see(&{place}.y); {self.inside()} f();"]
        return self.random.choice(forms)

    def inside(self):
        return self.random.choice([self.use, self.touch_simply])() if self.random.random() < 0.6 else ""

    def touch_simply(self):
        place, kind = self.part()
        return self.random.choice([f"see(&{place});", f"{place} = {VALUES[kind]};", f"change(&mut {place});"])

    def again(self):
        """Assign a reference that is declared `mut`, or any other to report that it cannot be."""
        if not self.references:
            return self.bind()
        name, kind, mutable = self.random.choice(self.references)
        return f"{name} = {self.borrow(kind, mutable)};"

    def statement(self, depth):
        choose = self.random.random()
        if depth and choose < 0.12:
            return f"if flag() {{ {self.block(depth - 1)} }} else {{ {self.block(depth - 1)} }}"
        if depth and choose < 0.22:
            self.loops += 1
            body = self.block(depth - 1)
            self.loops -= 1
            return f"{self.random.choice(['while flag()', 'loop', 'for _ in 0..3'])} {{ {body} if flag() {{ break; }} }}"
        if self.loops and choose < 0.26:
            return f"if flag() {{ {self.random.choice(['continue', 'break', 'return'])}; }}"
        if choose < 0.52:
            return self.bind()
        if choose < 0.60:
            return self.again()
        return self.use() if choose < 0.80 else self.touch()

    def block(self, depth):
        known = len(self.references)
        text = " ".join(self.statement(depth) for _ in range(self.random.randint(1, 4)))
        del self.references[known:]
        return text

    def function(self):
        count = self.random.randint(3, 8)
        return "\n    ".join(self.statement(2) for _ in range(count))


def program(seed):
    generator = Generator(seed)
    return f"{HEAD}pub fn f(i: usize, mut p: Outer) {{\n    let mut q = outer();\n    {generator.function()}\n}}\n"
