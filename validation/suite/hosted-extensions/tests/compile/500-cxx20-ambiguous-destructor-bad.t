template <class T> struct D {
    ~D()
        requires(sizeof(T) > 1)
    {}
    ~D()
        requires(sizeof(T) < 8)
    {}
};
int main() {
    D<int> d;
}
