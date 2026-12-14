struct Label {
    char name[6] = "port";
    char tag[3] = {'o', 'k', 0};
    char suffix[2] = "!";
};

static_assert(Label{}.name[1] == 'o', "first member");
static_assert(Label{}.name[5] == 0, "implicit zero");
static_assert(Label{}.tag[1] == 'k', "list initializer");
static_assert(Label{}.suffix[0] == '!', "nonzero offset");
