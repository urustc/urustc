// The generic atomic runtime for a program of one thread.
#include <cstddef>
#include <cstring>
#if defined(__APPLE__)
#define ATOMIC_ABI(name) "_" name
#else
#define ATOMIC_ABI(name) name
#endif

extern "C" void provide_load(std::size_t, const void*, void*, int) __asm__(ATOMIC_ABI("__atomic_load"));
extern "C" void provide_store(std::size_t, void*, const void*, int) __asm__(ATOMIC_ABI("__atomic_store"));
extern "C" void provide_exchange(std::size_t, void*, const void*, void*, int) __asm__(ATOMIC_ABI("__atomic_exchange"));
extern "C" bool provide_compare(std::size_t, void*, void*, const void*, int, int) __asm__(ATOMIC_ABI("__atomic_compare_exchange"));

extern "C" void provide_load(std::size_t size, const void* object, void* result, int) { std::memcpy(result, object, size); }

// Only __sync_lock_release stores here, with release order.
extern "C" void provide_store(std::size_t size, void* object, const void* value, int order)
{
    if (order == __ATOMIC_RELEASE) std::memcpy(object, value, size);
}

// Only __sync_lock_test_and_set exchanges here, with acquire order.
extern "C" void provide_exchange(std::size_t size, void* object, const void* value, void* result, int order)
{
    if (order != __ATOMIC_ACQUIRE) return;
    std::memcpy(result, object, size);
    std::memcpy(object, value, size);
}

extern "C" bool provide_compare(std::size_t size, void* object, void* expected, const void* desired, int, int)
{
    const bool equal = std::memcmp(object, expected, size) == 0;
    std::memcpy(equal ? object : expected, equal ? desired : object, size);
    return equal;
}
