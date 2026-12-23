"""Structs, enums, tuples, arrays and options of every representation, as parameters, results, locals and constants.

A program declares a few `Copy` types and functions over them. Their bodies build values, read and assign places through
fields and indexes, call each other, select with `match` and convert between integers. `main` prints the result of some
calls, each of which may panic on an overflow or an index."""

import random

INTEGERS = {f"{sign}{bits}": bits for bits in (8, 16, 32, 64, 128) for sign in "iu"} | {"isize": 64, "usize": 64}
STRUCT_REPRESENTATIONS = [None] * 4 + ["C", "packed", "C, packed", "packed(2)", "packed(4)", "align(2)", "align(8)",
                                       "C, align(16)", "transparent"]
ENUM_REPRESENTATIONS = [None] * 4 + ["C", "u8", "i16", "i32", "u32", "u64", "isize", "C, u8", "C, i64"]
SCALARS = ["bool", "char", "f64", "f32", "()", "std::num::NonZeroU16", "std::cmp::Ordering"]


class Nominal:
    """A struct has one variant, whose name is the type's."""

    def __init__(self, name, representation):
        self.name = name
        self.representation = representation
        self.variants = []  # (path, "unit" | "tuple" | "record", [(field name, type)])
        self.discriminants = {}
        self.enum = False
        self.aligned = False


class Generator:
    """Types are strings for scalars, and tuples ("tuple", types...), ("array", type, length), ("option", type) and
    ("nominal", index)."""

    def __init__(self, seed):
        self.random = random.Random(seed)
        self.nominals = []
        self.functions = []  # (name, parameter types, result type)
        self.constants = []  # (name, type)
        self.constant = False

    # Types.

    def type(self, depth, packed=False):
        choose = self.random.random()
        if depth and choose < 0.2:
            known = [index for index, nominal in enumerate(self.nominals) if not (packed and nominal.aligned)]
            if known:
                return ("nominal", self.random.choice(known))
        if depth and choose < 0.35:
            return ("array", self.type(depth - 1, packed), self.random.choice([0, 1, 2, 3, 3, 4]))
        if depth and choose < 0.5:
            return ("tuple", *(self.type(depth - 1, packed) for _ in range(self.random.randint(1, 3))))
        if depth and choose < 0.65:
            return ("option", self.type(depth - 1, packed))
        return self.random.choice(list(INTEGERS)) if choose < 0.88 else self.random.choice(SCALARS)

    def spell(self, kind):
        if isinstance(kind, str):
            return kind
        if kind[0] == "array":
            return f"[{self.spell(kind[1])}; {kind[2]}]"
        if kind[0] == "tuple":
            return f"({', '.join(self.spell(part) for part in kind[1:])},)"
        if kind[0] == "option":
            return f"Option<{self.spell(kind[1])}>"
        return self.nominals[kind[1]].name

    def aligned(self, kind):
        """Whether the type holds one with an `align` attribute, which a packed struct may not."""
        if isinstance(kind, str):
            return False
        if kind[0] == "nominal":
            return self.nominals[kind[1]].aligned
        return any(self.aligned(part) for part in kind[1:] if not isinstance(part, int))

    def fields(self, shape, count, packed=False):
        if shape == "unit":
            return []
        return [(f"f{at}" if shape == "record" else str(at), self.type(2, packed)) for at in range(count)]

    def declare(self, index):
        choice = self.random
        enum = choice.random() < 0.5
        nominal = Nominal(f"T{index}", choice.choice(ENUM_REPRESENTATIONS if enum else STRUCT_REPRESENTATIONS))
        nominal.enum = enum
        representation = nominal.representation or ""
        if enum:
            plain = choice.random() < 0.3
            for at in range(choice.randint(1, 5)):
                shape = "unit" if plain else choice.choice(["unit", "tuple", "record"])
                nominal.variants.append((f"T{index}::V{at}", shape, self.fields(shape, choice.randint(1, 3))))
            if all(not fields for _, _, fields in nominal.variants):
                nominal.representation = representation.removeprefix("C, ") or None
                self.number(nominal)
        else:
            shape = "tuple" if representation == "transparent" else choice.choice(["record", "tuple", "unit"])
            count = 1 if representation == "transparent" else choice.randint(1, 4)
            nominal.variants = [(nominal.name, shape, self.fields(shape, count, "packed" in representation))]
        parts = [kind for _, _, fields in nominal.variants for _, kind in fields]
        nominal.aligned = "align" in representation or any(self.aligned(kind) for kind in parts)
        self.nominals.append(nominal)
        return self.declaration(nominal)

    def number(self, nominal):
        """Give some variants of an enum without fields discriminants, all different."""
        kind = nominal.representation if nominal.representation in INTEGERS else "i32"
        low, high = self.limits(kind)
        values = self.random.sample(range(max(low, -100), min(high, 100)), len(nominal.variants))
        if self.random.random() < 0.6:
            values[-1] = self.random.choice([low, high])
            nominal.discriminants = {path: value for (path, _, _), value in zip(nominal.variants, values)}

    def declaration(self, nominal):
        text = "#[derive(Clone, Copy, Debug, PartialEq)]\n"
        if nominal.representation:
            text += f"#[repr({nominal.representation})]\n"
        parts = []
        for path, shape, fields in nominal.variants:
            part = path.rpartition("::")[2]
            if shape == "tuple":
                part += f"({', '.join(self.spell(kind) for _, kind in fields)})"
            elif shape == "record":
                part += f" {{ {', '.join(f'{name}: {self.spell(kind)}' for name, kind in fields)} }}"
            if path in nominal.discriminants:
                part += f" = {nominal.discriminants[path]}"
            parts.append(part)
        if nominal.enum:
            return f"{text}enum {nominal.name} {{ {', '.join(parts)} }}"
        return f"{text}struct {parts[0]}{'' if nominal.variants[0][1] == 'record' else ';'}"

    # Values. `scope` holds the names and types of the locals in reach.

    def limits(self, kind):
        bits = INTEGERS[kind]
        return (0, (1 << bits) - 1) if kind[0] == "u" else (-(1 << bits - 1), (1 << bits - 1) - 1)

    def integer(self, kind):
        low, high = self.limits(kind)
        value = self.random.choice([self.random.randint(0, 20), self.random.randint(0, high), low, high])
        return f"({value})" if value < 0 else str(value)

    def scalar(self, kind, scope, depth):
        choice = self.random
        choose = choice.random()
        if kind in INTEGERS:
            if depth and not self.constant and choose < 0.2:
                left, right = (self.value(kind, scope, depth - 1) for _ in range(2))
                return f"({left} {choice.choice(['+', '-', '^', '|', '&', '*'])} {right})"
            if depth and choose < 0.4:
                plain = [("nominal", at) for at, nominal in enumerate(self.nominals)
                         if nominal.enum and all(shape == "unit" for _, shape, _ in nominal.variants)]
                source = choice.choice([*plain, choice.choice(list(INTEGERS)), "char", "bool", "f64"])
                through = " as u32" if source == "char" and kind != "u32" else ""
                return f"({self.value(source, scope, depth - 1)}{through} as {kind})"
            return f"({self.integer(kind)} as {kind})"
        if kind == "bool":
            if depth and not self.constant and choose < 0.5:
                same = self.type(1)
                return f"({self.value(same, scope, depth - 1)} == {self.value(same, scope, depth - 1)})"
            return choice.choice(["true", "false"])
        return choice.choice({
            "char": ["'a'", "'\\u{10ffff}'", "'\\0'", "'é'"],
            "f64": ["1.5", "0.0", "1e300", "-2.25"],
            "f32": ["1.5f32", "-0.0f32", "1e30f32"],
            "()": ["()"],
            "std::num::NonZeroU16": ["std::num::NonZeroU16::MIN", "std::num::NonZeroU16::MAX"],
            "std::cmp::Ordering": [f"std::cmp::Ordering::{name}" for name in ("Less", "Equal", "Greater")],
        }[kind])

    def built(self, kind, scope, depth):
        """An expression that makes a value of an aggregate type from its parts."""
        choice, depth = self.random, max(depth - 1, 0)
        if kind[0] == "array":
            if choice.random() < 0.4:
                return f"[{self.value(kind[1], scope, depth)}; {kind[2]}]"
            return f"[{', '.join(self.value(kind[1], scope, depth) for _ in range(kind[2]))}]"
        if kind[0] == "tuple":
            return f"({', '.join(self.value(part, scope, depth) for part in kind[1:])},)"
        if kind[0] == "option":
            if choice.random() < 0.3:
                return f"None::<{self.spell(kind[1])}>"
            return f"Some({self.value(kind[1], scope, depth)})"
        path, shape, fields = choice.choice(self.nominals[kind[1]].variants)
        if shape == "unit":
            return path
        if shape == "tuple":
            return f"{path}({', '.join(self.value(part, scope, depth) for _, part in fields)})"
        chosen, rest = fields, ""
        if "::" not in path and not self.constant and depth and choice.random() < 0.3:
            chosen, rest = fields[1:], f"..{self.value(kind, scope, depth)}"
        inside = [f"{name}: {self.value(part, scope, depth)}" for name, part in choice.sample(chosen, len(chosen))]
        return f"({path} {{ {', '.join([*inside, rest] if rest else inside)} }})"

    def places(self, scope, wanted, depth=3):
        """The places in the locals of `scope` whose type is `wanted`, or all."""
        found, open_places = [], [(name, kind, depth) for name, kind in scope.items()]
        while open_places:
            place, kind, left = open_places.pop()
            if wanted in (None, kind):
                found.append((place, kind))
            if not left or isinstance(kind, str):
                continue
            if kind[0] == "tuple":
                open_places += [(f"{place}.{at}", part, left - 1) for at, part in enumerate(kind[1:])]
            elif kind[0] == "array" and kind[2]:
                index = self.random.choice(["at" if scope.keys() & {"p0", "l0"} else "0", str(self.random.randrange(kind[2]))])
                open_places.append((f"{place}[{index}]", kind[1], left - 1))
            elif kind[0] == "nominal" and not self.nominals[kind[1]].enum:
                open_places += [(f"{place}.{name}", part, left - 1) for name, part in self.nominals[kind[1]].variants[0][2]]
        return sorted(found, key=lambda place: place[0])

    def value(self, kind, scope, depth):
        choice = self.random
        choose = choice.random()
        if choose < 0.35 and (places := self.places(scope, kind)):
            return choice.choice(places)[0]
        if choose < 0.45 and (names := [name for name, known in self.constants if known == kind]):
            return choice.choice(names)
        if depth and not self.constant:
            if choose < 0.55 and (known := [function for function in self.functions if function[2] == kind]):
                return self.call(choice.choice(known), scope, depth - 1)
            if choose < 0.62:
                values = [self.value(part, scope, depth - 1) for part in ("bool", kind, kind)]
                return "(if {} {{ {} }} else {{ {} }})".format(*values)
            if choose < 0.70 and (enums := [at for at, nominal in enumerate(self.nominals) if nominal.enum]):
                return self.select(choice.choice(enums), kind, scope, depth - 1)
            if choose < 0.75:
                part = self.type(1)
                some = self.value(kind, scope | {f"s{depth}": part}, depth - 1)
                return (f"(match {self.value(('option', part), scope, depth - 1)} {{ Some(s{depth}) => {some}, "
                        f"None => {self.value(kind, scope, depth - 1)} }})")
        return self.scalar(kind, scope, depth) if isinstance(kind, str) else self.built(kind, scope, depth)

    def select(self, index, kind, scope, depth):
        arms = []
        for path, shape, fields in self.nominals[index].variants:
            names = [f"m{depth}{at}" if self.random.random() < 0.7 else "_" for at in range(len(fields))]
            pattern = path
            if shape == "tuple":
                pattern += f"({', '.join(names)})"
            elif shape == "record":
                pattern += f" {{ {', '.join(f'{field}: {name}' for (field, _), name in zip(fields, names))} }}"
            inside = scope | {name: part for name, (_, part) in zip(names, fields) if name != "_"}
            arms.append(f"{pattern} => {self.value(kind, inside, depth)}")
        return f"(match {self.value(('nominal', index), scope, depth)} {{ {', '.join(arms)} }})"

    def call(self, function, scope, depth):
        name, parameters, result = function
        arguments = ", ".join(self.value(kind, scope, depth) for kind in parameters)
        if self.random.random() < 0.25:
            pointer = f"fn({', '.join(self.spell(kind) for kind in parameters)}) -> {self.spell(result)}"
            return f"(std::hint::black_box({name} as {pointer}))({arguments})"
        return f"{name}({arguments})"

    def function(self, index):
        choice = self.random
        parameters = [self.type(2) for _ in range(choice.randint(0, 3))]
        result = self.type(2)
        scope = {f"p{at}": kind for at, kind in enumerate(parameters)}
        lines = []
        for at in range(choice.randint(1, 4)):
            kind = self.type(2)
            lines.append(f"let mut l{at}: {self.spell(kind)} = {self.value(kind, scope, 2)};")
            scope[f"l{at}"] = kind
            place, kind = choice.choice(self.places(scope, None))
            lines.append(f"{place} = {self.value(kind, scope, 1)};")
        lines.append(self.value(result, scope, 2))
        spelled = "".join(f"mut p{at}: {self.spell(kind)}, " for at, kind in enumerate(parameters))
        inline = choice.choice(["", "#[inline(never)] "])
        self.functions.append((f"f{index}", [*parameters, "usize"], result))
        return f"{inline}fn f{index}({spelled}at: usize) -> {self.spell(result)} {{\n    " + "\n    ".join(lines) + "\n}"


def program(seed):
    generator = Generator(seed)
    choice = generator.random
    items = [generator.declare(index) for index in range(choice.randint(2, 6))]
    generator.constant = True
    for index in range(choice.randint(0, 2)):
        kind = generator.type(2)
        items.append(f"const C{index}: {generator.spell(kind)} = {generator.value(kind, {}, 1)};")
        generator.constants.append((f"C{index}", kind))
    generator.constant = False
    items += [generator.function(index) for index in range(choice.randint(2, 5))]
    calls = []
    for _ in range(choice.randint(4, 10)):
        name, parameters, _ = choice.choice(generator.functions)
        arguments = [generator.value(kind, {}, 1) for kind in parameters[:-1]] + [str(choice.randint(0, 3))]
        calls.append(f"    println!(\"{{:?}}\", std::panic::catch_unwind(|| {name}({', '.join(arguments)})).ok());")
    head = "#![allow(unused, overflowing_literals)]\n"
    return head + "\n".join(items) + "\nfn main() {\n    std::panic::set_hook(Box::new(|_| {}));\n" + "\n".join(calls) + "\n}\n"
