struct Base {
    virtual constexpr int value() const = 0;
    constexpr int run() const { return value(); }
};
struct Derived : Base {
    constexpr int value() const override { return 25; }
};
static_assert(Derived{}.run() == 25);
int main() {
}
