int main() {
    auto f = [](this auto &x) mutable { return 0; };
    return f();
}
