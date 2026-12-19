struct Token {
    int value;
    int update(this Token& self, int increment);
    int get(this const Token& self);
};

#ifdef PROVIDER
int Token::update(this Token& self, int increment) { return self.value += increment; }
int Token::get(this const Token& self) { return self.value; }
#else
int main() {
    Token t{7};
    int (*read)(const Token&) = &Token::get;
    return t.update(4) != 11 || read(t) != 11;
}
#endif
