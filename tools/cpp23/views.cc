#include <ranges>
int main() {
    int data[] = {1, 2, 3, 4, 5};
    int sum = 0;
    for (auto chunk : data | std::views::chunk(2))
        for (int i : chunk)
            sum += i;
    int seq[][2] = {{1, 2}, {3, 4}};
    int n = 0;
    for (int i : seq | std::views::join_with(5))
        n = 10 * n + i;
    return sum != 15 || n != 12534;
}
