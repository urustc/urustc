#include <compare>
#include <map>
#include <variant>

template<template<class, class, class...> class Container = std::map>
struct Index {
    Container<int, int> values;
};

template<class Tag> struct Key {
    int id;
    auto operator<=>(const Key&) const = default;
};

int main() {
    Index<> index;
    index.values[3] = 7;
    using Id = Key<struct Customer>;
    using Choice = std::variant<int, Id>;
    Choice current = Id{index.values.at(3)};
    return current != Choice{Id{7}} || current == Choice{Id{8}};
}
