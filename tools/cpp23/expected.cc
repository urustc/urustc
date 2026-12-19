#include <expected>
#include <type_traits>
#include <utility>

using Result = std::expected<int, int>;
static_assert(std::is_trivially_destructible_v<Result>);
static_assert(std::is_trivially_copy_constructible_v<Result>);

#ifdef PROVIDER
Result make_result(int n) {
    if (n > 0) return n;
    return std::unexpected(-n);
}
int read_result(Result r) { return r ? *r : -r.error(); }
#else
Result make_result(int);
int read_result(Result);

int live;
struct Token {
    int value;
    Token(int n) : value(n) { ++live; }
    Token(const Token& t) : Token(t.value) {}
    Token(Token&& t) : Token(t.value) { t.value = 0; }
    ~Token() { --live; }
};
int main() {
    auto success = make_result(4);
    auto failure = make_result(-7);
    if (!success || *success != 4 || failure || failure.error() != 7 ||
        read_result(success) != 4 || read_result(failure) != -7) return 1;
    {
        using Pair = std::expected<Token, Token>;
        Pair a(std::in_place, 41), b(a), c(std::move(b));
        Pair x(std::unexpect, 7), y(x), z(std::move(y));
        if (live != 6 || a->value != 41 || c->value != 41 || b->value ||
            x.error().value != 7 || z.error().value != 7 || y.error().value) return 2;
    }
    std::expected<void, int> a, b(std::unexpected(7));
    return live || !a || b || b.error() != 7;
}
#endif
