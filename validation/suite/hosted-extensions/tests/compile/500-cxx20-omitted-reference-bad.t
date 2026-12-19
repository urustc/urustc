struct R {
    int &ref;
    int b;
};
int main() {
    R r{.b = 9};
}
