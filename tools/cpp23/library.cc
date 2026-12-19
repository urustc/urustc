#include <algorithm>
#include <array>
#include <bit>
#include <string_view>
#include <type_traits>
#include <utility>

enum class Key { value = 7 };
static_assert(std::is_scoped_enum_v<Key>);
template<class E> struct Item {
    E key;
    std::string_view label;
};
template<class E, std::size_t N, class Attribute> struct Description {
    std::string_view name;
    std::array<Item<E>, N> items;
    Attribute attribute;
};
constexpr auto description = Description{"Key", std::array{Item{Key::value, "value"}}, 42};
static_assert(description.items[0].key == Key::value && description.attribute == 42);

int main() {
    int data[] = {1, 2};
    if (false) std::unreachable();
    return std::to_underlying(Key::value) != 7 || std::byteswap(1u) != 16777216 ||
           !std::ranges::contains(data, 1) || !std::string_view("abc").contains('b');
}
