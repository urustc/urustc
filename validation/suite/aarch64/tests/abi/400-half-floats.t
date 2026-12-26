// A _Float16, and a record of one to four of them, travels in vector
// registers. The conversions are instructions: no runtime library has them.
typedef _Float16 Half;
struct One { Half a; };
struct Three { Half lane[3]; };
struct Nested { One first; Half rest[3]; };
struct Five { Half lane[5]; };
struct Mixed { Half a; int b; };
union Either { Half a; Half b[2]; };

extern "C" Three peer_turn(Three);
extern "C" Nested peer_nested(Nested);
extern "C" Five peer_five(Five);
extern "C" Mixed peer_mixed(Mixed);
extern "C" Either peer_either(Either);
extern "C" int peer_tail(int, ...);

extern "C" float widen(Half x) { return x; }
extern "C" double widen_twice(Half x) { return x; }
extern "C" Half narrow(float x) { return x; }
extern "C" Half narrow_double(double x) { return x; }
extern "C" Half scale(Half x, Half y) { return x * y + (Half)0.5f; }

extern "C" Three turn(Three t) { return Three{{t.lane[2], t.lane[0], t.lane[1]}}; }
extern "C" Nested nested(Nested n) {
    return Nested{{n.rest[2]}, {n.rest[1], n.rest[0], n.first.a}};
}
extern "C" Five five(Five f) {
    return Five{{f.lane[4], f.lane[3], f.lane[2], f.lane[1], f.lane[0]}};
}
extern "C" Mixed mixed(Mixed m) { return Mixed{(Half)m.b, (int)m.a}; }
extern "C" Either either(Either e) {
    Either swapped;
    swapped.b[0] = e.b[1];
    swapped.b[1] = e.b[0];
    return swapped;
}

// Eight registers are taken, so the rest is on the stack.
extern "C" int after_eight(Half a, Half, Half, Half, Half, Half, Half, Half h,
                           Half ninth, Three record, Mixed general, int last) {
    return int(a) + int(h) * 2 + int(ninth) * 4 + int(record.lane[2]) * 8 + general.b * 16 + last * 32;
}

extern "C" int tail(int count, ...) {
    __builtin_va_list list;
    __builtin_va_start(list, count);
    int sum = 0;
    for (int i = 0; i < count; ++i) {
        Three t = __builtin_va_arg(list, Three);
        Five f = __builtin_va_arg(list, Five);
        sum += int(t.lane[0]) + int(t.lane[2]) * 2 + int(f.lane[4]) * 4;
    }
    __builtin_va_end(list);
    return sum;
}

// The same calls in the other direction.
extern "C" int call_peers() {
    Three t = peer_turn(Three{{1, 2, 3}});
    if (t.lane[0] != 3 || t.lane[1] != 1 || t.lane[2] != 2) return 1;
    Nested n = peer_nested(Nested{{1}, {2, 3, 4}});
    if (n.first.a != 4 || n.rest[0] != 3 || n.rest[1] != 2 || n.rest[2] != 1) return 2;
    Five f = peer_five(Five{{1, 2, 3, 4, 5}});
    if (f.lane[0] != 5 || f.lane[1] != 4 || f.lane[4] != 1) return 3;
    Mixed m = peer_mixed(Mixed{6, 7});
    if (m.a != 7 || m.b != 6) return 4;
    Either e;
    e.b[0] = 8;
    e.b[1] = 9;
    e = peer_either(e);
    if (e.b[0] != 9 || e.b[1] != 8) return 5;
    Three a = {{1, 0, 2}};
    Five b = {{0, 0, 0, 0, 3}};
    if (peer_tail(4, a, b, a, b, a, b, a, b) != 4 * 17) return 6;
    return 0;
}
