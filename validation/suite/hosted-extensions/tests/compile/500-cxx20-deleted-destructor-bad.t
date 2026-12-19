template <class T> struct D {
    ~D()
        requires(sizeof(T) > 1)
    = delete;
    ~D() {}
};
D<int> invalid;
