#include <format>
#ifdef INVALID
constexpr std::format_string<int> bad{"{"};
#else
int main() {
    return std::format("{{{}}}", 42) != "{42}" || std::format("plain") != "plain";
}
#endif
