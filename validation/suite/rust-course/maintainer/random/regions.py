"""Lifetimes in signatures, annotations and function pointers, and the values that flow between them.

Two programs of three build a value of the result type from references with different lifetimes, through calls,
branches, loops, structs, constants and casts. The third relates two function pointer types of one shape, whose binders
stand at any level, by a conversion or beneath a mutable reference."""

import random
import re

# The two compilers name and place these errors differently; only whether there is one is compared.
PLACED = set()
SUBJECT = {f"E0{number}" for number in (308, 310, 477, 478, 491, 515, 521, 597, 621, 700, 716, 759)}
SUBJECT |= {"lifetime may not live long enough"}

HEAD = """struct Co<'a>(&'a u8);
struct Inv<'a>(&'a mut &'a u8);
struct Contra<'a>(fn(&'a u8));
struct Two<'a, 'b: 'a> { x: &'a u8, y: &'b u8 }
enum E<'a> { A(&'a u8), B }
type R<'a> = &'a u8;
static G: u8 = 7;
const K: u8 = 3;
fn id<'a>(x: &'a u8) -> &'a u8 { x }
fn first<'a, 'b>(x: &'a u8, _y: &'b u8) -> &'a u8 { x }
fn pick<'a>(x: &'a u8, _y: &'a u8) -> &'a u8 { x }
fn early<'a: 'a>(x: &'a u8) -> &'a u8 { x }
fn st(_x: &u8) -> &'static u8 { &G }
fn sink<'a>(_x: fn(&'a u8) -> &'a u8) {}
fn hsink(_x: for<'c> fn(&'c u8) -> &'c u8) {}
fn eat<'z>(_x: &'z u8) {}
"""

LIFETIMES = ["<'a, 'b>", "<'a, 'b>", "<'a, 'b: 'a>", "<'a: 'b, 'b>"]
WHERE = ["", "", "", " where 'a: 'b", " where 'b: 'a", " where &'a u8: 'b"]
PARAMETERS = {"p": "&'a &'b u8", "m": "&'a mut &'b u8", "s": "Co<'a>", "t": "Two<'a, 'b>", "fp": "fn(&'a u8) -> &'b u8",
              "hp": "for<'c> fn(&'c u8) -> &'c u8", "e": "E<'b>", "r": "R<'b>", "mm": "&'b mut u8", "ca": "Contra<'a>"}
# The references each parameter leads to, and the forms it adds to those of `Values.reference`.
LEAVES = {"p": ["*p", "&**p"], "m": ["*m", "&**m"], "s": ["s.0", "&*s.0"], "t": ["t.x", "t.y"], "r": ["r"], "mm": ["&*mm"]}
FORMS = {"fp": ["fp({})"], "hp": ["hp({})"], "e": ["match e {{ E::A(x) => x, E::B => {} }}"]}
# Expressions for a `&u8` over others, each `{}`; a `#` stands for a type `&'_ u8` with some lifetime.
REFERENCES = """id({})|first({}, {})|pick({}, {})|early({})|early::<'a>({})|st({})|if c {{ {} }} else {{ {} }}
match c {{ true => {}, false => {} }}|{{ let v = {}; v }}|{{ let v: # = {}; v }}|{{ let v: &u8 = {}; v }}
{{ let v: R<'_> = {}; v }}|loop {{ break ({}) }}|loop {{ if c {{ break ({}) }} break ({}) }}
'l: {{ if c {{ break 'l {} }} {} }}|({}, {}).0|({}, {}).1|[{}, {}][0]|Co({}).0|&*{}|{{ let mut v = {}; v = {}; v }}
{{ let v; v = {}; v }}|{{ let ref v = *{}; v }}|(id as fn(&u8) -> &u8)({})|(id as fn(#) -> #)({})|(|x: #| x)({})
Some({}).unwrap()|{{ let f = || {}; f() }}|{{ let v = vec![{}, {}]; v[0] }}""".replace("\n", "|").split("|")


class Values:
    def __init__(self, choice):
        self.random = choice
        names = choice.sample(sorted(PARAMETERS), choice.randrange(4))
        self.parameters = {"a": "&'a u8", "b": "&'b u8", "c": "bool"} | {name: PARAMETERS[name] for name in names}
        self.leaves = ["a", "b", "&*a", "&G", "&K", "&1", "&(1 + 2)", "&[1, 2][0]", "&(4 / 2)", "&{5}"]
        self.leaves += [leaf for name in names for leaf in LEAVES.get(name, [])]
        self.forms = REFERENCES + [form for name in names for form in FORMS.get(name, [])] * 3

    def lifetime(self):
        return self.random.choice(["'a", "'b", "'static"])

    def reference(self, depth):
        if not depth or self.random.random() < 0.35:
            return self.random.choice(self.leaves)
        form = re.sub("#", lambda _: f"&{self.lifetime()} u8", self.random.choice(self.forms))
        return form.format(*(self.reference(depth - 1) for _ in range(form.count("{}"))))

    def function(self):
        forms = ["id", "early", "st", "early::<'b>", "(id as fn(&'a u8) -> &'a u8)", "(id as for<'c> fn(&'c u8) -> &'c u8)"]
        return self.random.choice(forms + [name for name in ("fp", "hp") if name in self.parameters])

    def value(self, depth):
        """A type and an expression for it."""
        one, two = self.lifetime(), self.lifetime()
        some, other = self.reference(depth), self.reference(depth)
        known = {kind.split("<")[0]: name for name, kind in self.parameters.items()}
        forms = [(f"&{one} u8", some)] * 4 + [
            (f"Co<{one}>", self.random.choice([f"Co({some})", f"if c {{ Co({some}) }} else {{ Co({other}) }}"])),
            (f"Two<{one}, {two}>", f"Two {{ x: {some}, y: {other} }}"),
            (f"(&{one} u8, &{two} u8)", f"({some}, {other})"),
            (f"[&{one} u8; 2]", f"[{some}, {other}]"),
            (f"Option<&{one} u8>", f"Some({some})"),
            (f"Box<dyn Fn() -> &{one} u8 + {two}>", f"Box::new(move || {some})"),
            (f"fn(&{one} u8) -> &{two} u8", self.function()),
            ("for<'c> fn(&'c u8) -> &'c u8", self.function()),
            (f"E<{one}>", known.get("E", f"E::A({some})")),
            (f"Contra<{one}>", known.get("Contra", "Contra(eat)")),
        ]
        return self.random.choice(forms)

    def program(self):
        statements = ["let l = 5u8;"]
        self.leaves += ["&l"]
        for _ in range(self.random.randrange(3)):
            kind, value = self.value(1)
            statements.append(self.random.choice([f"let _w: {kind} = {value};", f"sink({self.function()});",
                                                  f"hsink({self.function()});"]))
        kind, value = self.value(3)
        parameters = ", ".join(f"{name}: {spelled}" for name, spelled in self.parameters.items())
        lifetimes, where = self.random.choice(LIFETIMES), self.random.choice(WHERE)
        return f"pub fn f{lifetimes}({parameters}) -> {kind}{where} {{\n    {' '.join(statements)}\n    {value}\n}}\n"


class Pointers:
    def __init__(self, choice):
        self.random = choice

    def shape(self, depth):
        """`None` for a reference, or the shapes of a function's parameters and, last, of its result."""
        if not depth or self.random.random() < 0.55:
            return None
        return [self.shape(depth - 1) for _ in range(self.random.randrange(2, 4))]

    def spell(self, shape, scope, level):
        if shape is None:
            return f"&{self.random.choice(["'a", "'b", "'static", *scope, *scope])} u8"
        binder = [f"'h{level}{at}" for at in range(self.random.randrange(3))]
        *parameters, result = [self.spell(part, scope + binder, level + 1) for part in shape]
        quantifier = f"for<{', '.join(binder)}> " if binder else ""
        return f"{quantifier}fn({', '.join(parameters)}) -> {result}"

    def program(self):
        shape = [self.shape(2) for _ in range(self.random.randrange(2, 4))]
        source, target = self.spell(shape, [], 0), self.spell(shape, [], 0)
        if self.random.random() < 0.3:
            names = sorted(set(re.findall(r"'h\d+", source)))
            renamed = dict(zip(names, self.random.sample(names, len(names))))
            target = re.sub(r"'h\d+", lambda name: renamed[name[0]], source)
        lifetimes = self.random.choice(LIFETIMES[1:])
        return self.random.choice([
            "pub fn f{0}(x: {1}) -> {2} {{ x }}\n",
            "pub fn f{0}(x: {1}) {{ let _y: {2} = x; }}\n",
            "pub fn f{0}(x: {1}) {{ let _y = x as {2}; }}\n",
            "fn g{0}(_x: {2}) {{}}\npub fn f{0}(x: {1}) {{ g::<'a, 'b>(x); }}\n",
            "pub fn f{0}(x: &mut ({1})) {{ let _y: &mut ({2}) = x; }}\n",
            "pub fn f{0}(x: &'a mut ({1})) -> &'a mut ({2}) {{ x }}\n",
            "pub fn f{0}(x: *mut ({1})) -> *mut ({2}) {{ x }}\n",
            "pub fn f{0}(x: fn(&mut ({1}))) -> fn(&mut ({2})) {{ x }}\n",
        ]).format(lifetimes, source, target)


def program(seed):
    choice = random.Random(seed)
    return HEAD + (Pointers(choice) if seed % 3 == 2 else Values(choice)).program()
