struct Base {
    virtual constexpr int n() const { return 4; }
    constexpr int call() const { return n(); }
};
struct Derived : Base {
    int n() const override { return 5; }
};
static_assert(Derived{}.call() == 5);
