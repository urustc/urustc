template<class... T>
int count(void (*cb)(T... inner), T... outer) {
    return sizeof...(outer);
}
void consume(int, int) {}
int main() { return count(consume, 1, 2) != 2; }
