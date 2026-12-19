template <class T> struct Box {
    T elem;
};
int main() {
    Box b{42};
    return b.elem != 42;
}
