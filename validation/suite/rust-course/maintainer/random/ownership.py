"""Moves out of locals and their parts, late initialization, and assignment, along branches, loops, labels and returns.

The locals are declared with and without a value and with and without `mut`. Their parts are read, moved by `let` and by
patterns, assigned again and taken by struct updates. Even seeds initialize most locals and give each part a new value
after its move, so that most of their programs are accepted."""

import random

# Of several uses of one moved value, rustc reports some and leaves out the others.
PLACED = {"E0384", "E0507", "E0508", "E0509", "E0594", "E0596"}
SUBJECT = PLACED | {"E0381", "E0382", "E0505"}

HEAD = """struct N;
type P = (N, N);
type Q = ((N, N), N);
type M = (N, u8);
struct S { a: N, b: N, c: u8 }
type A = [N; 2];
static G: M = (N, 7);
"""

# Each type's paths with the types at their ends, and an expression for a value.
TYPES = {
    "N": ({"": "N"}, "N"),
    "u8": ({"": "u8"}, "7"),
    "P": ({"": "P", ".0": "N", ".1": "N"}, "(N, N)"),
    "Q": ({"": "Q", ".0": "P", ".0.0": "N", ".0.1": "N", ".1": "N"}, "((N, N), N)"),
    "M": ({"": "M", ".0": "N", ".1": "u8"}, "(N, 7)"),
    "S": ({"": "S", ".a": "N", ".b": "N", ".c": "u8"}, "S { a: N, b: N, c: 7 }"),
    "A": ({"": "A", "[0]": "N", "[i]": "N"}, "[N, N]"),
    "Box<P>": ({"": "Box<P>", ".0": "N", ".1": "N"}, "Box::new((N, N))"),
}
# Places behind the parameters `r: &M` and `m: &mut P` and in the static.
BORROWED = ["r.0", "r.1", "*r", "m.0", "m.1", "G.0", "G.1", "G"]


class Generator:
    def __init__(self, seed):
        self.random = random.Random(seed)
        self.accepted = seed % 2 == 0
        self.names = 0
        self.labels = []

    def fresh(self):
        self.names += 1
        return f"v{self.names}"

    def access(self, scope):
        choice = self.random
        choose = choice.random()
        if choose < 0.09:
            if self.accepted:
                return choice.choice(["m.0 = N;", "m.1 = N;", f"let {self.fresh()} = r.1;"])
            return choice.choice([f"let {self.fresh()} = {choice.choice(BORROWED)};", "m.0 = N;", "r.1 = 7;", "let _m = m;"])
        name, kind = choice.choice(scope)
        path, part = choice.choice(list(TYPES[kind][0].items()))
        again = f"{name}{path} = {TYPES[part][1]};"
        if self.accepted and part != "u8" and "[" not in path:
            return f"let {self.fresh()} = {name}{path}; {again}"
        if choose < 0.46:
            return f"let {choice.choice([self.fresh()] * 4 + ['_'])} = {name}{path};"
        if choose < 0.74:
            return again
        patterns = {"S": f"S {{ a: {self.fresh()}, .. }}", "P": f"(_, {self.fresh()})", "Q": f"(({self.fresh()}, _), _)",
                    "A": choice.choice([f"[{self.fresh()}, _]", f"[_, {self.fresh()}]", f"[{self.fresh()}, ..]"])}
        if kind == "S" and choose < 0.84:
            return f"let {self.fresh()} = S {{ a: N, ..{name} }};"
        return f"let {patterns.get(kind, self.fresh())} = {name};"

    def statement(self, scope, depth):
        choice = self.random
        choose = choice.random()
        if not depth or choose < 0.5:
            return self.access(scope)
        depth -= 1
        if choose < 0.62:
            return f"if c {{ {self.block(scope, depth)} }} else {{ {self.block(scope, depth)} }}"
        if choose < 0.70:
            return f"if c {{ {self.block(scope, depth)} }}"
        if choose < 0.78:
            label = f"'l{len(self.labels)}"
            self.labels.append(label)
            body = self.block(scope, depth)
            self.labels.pop()
            return f"{label}: loop {{ {body} if c {{ break; }} }}"
        if choose < 0.84:
            return f"while c {{ {self.block(scope, depth)} }}"
        if choose < 0.88 and self.labels:
            return f"if c {{ {choice.choice(['break', 'continue'])} {choice.choice(self.labels)}; }}"
        if choose < 0.91:
            return "if c { return; }"
        local, declaration = self.declare(self.fresh())
        return f"{{ {declaration} {self.block([*scope, local], depth)} }}"

    def block(self, scope, depth):
        return " ".join(self.statement(scope, depth) for _ in range(self.random.randint(1, 3)))

    def declare(self, name):
        kind = self.random.choice(list(TYPES))
        odds = 0.95 if self.accepted else 0.6
        mutable = "mut " if self.random.random() < odds else ""
        value = f" = {TYPES[kind][1]}" if self.random.random() < odds else ""
        return (name, kind), f"let {mutable}{name}: {kind}{value};"


def program(seed):
    generator = Generator(seed)
    locals_ = [generator.declare(f"x{at}") for at in range(generator.random.randint(1, 3))]
    body = generator.block([local for local, _ in locals_], 3)
    declarations = " ".join(text for _, text in locals_)
    return f"{HEAD}pub fn f(c: bool, i: usize, r: &M, m: &mut P) {{\n    {declarations}\n    {body}\n}}\n"
