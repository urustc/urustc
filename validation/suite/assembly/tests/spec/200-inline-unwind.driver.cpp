#include <cassert>

struct Thrown { int value; };
static int calls;
static int cleanups;

extern "C" void invoke_assembly(int, int*, int*);
extern "C" int assembly_thrower(int which)
{
    ++calls;
    if (which)
        throw Thrown{42};
    return 17;
}
extern "C" void assembly_cleanup() noexcept
{
    ++cleanups;
}

int main()
{
    int result = -1;
    int effect = -1;
    invoke_assembly(0, &result, &effect);
    assert(result == 17 && effect == 77 && calls == 1 && cleanups == 0);
    result = -1;
    effect = -1;
    try
    {
        invoke_assembly(1, &result, &effect);
        return 1;
    }
    catch (const Thrown& value)
    {
        assert(value.value == 42);
    }
    assert(result == -1 && effect == 77 && calls == 2 && cleanups == 1);
}
