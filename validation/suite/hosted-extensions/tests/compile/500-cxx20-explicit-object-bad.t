struct Row {
    int n;
    int read(this auto &s) { return s.n; }
};
int main() {
    Row r{9};
    return r.read() != 9;
}
