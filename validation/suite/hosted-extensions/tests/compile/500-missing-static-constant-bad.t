struct Empty {};
template<class Tag> struct Entry { static constexpr int code = Tag::code; };
int main() { return Entry<Empty>::code; }
