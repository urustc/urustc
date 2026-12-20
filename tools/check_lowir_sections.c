/* Build an object with two independent functions and data of each storage kind.
 * The release check links it with --gc-sections and inspects the survivors. */
#include "lowir_interface.h"

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static uint32_t symbol(CppgmLowir *m, const char *name)
{
    uint32_t id = cppgm_lowir_symbol(m, name, (uint32_t)strlen(name));
    assert(id != CPPGM_NO_ID);
    return id;
}

static uint32_t global(CppgmLowir *m, const char *name, uint32_t storage, CppgmDataItem item)
{
    uint32_t id = symbol(m, name);
    assert(cppgm_lowir_global(m, id, CPPGM_TYPE_VOID, CPPGM_BINDING_STRONG,
                              storage, &item, 1, CPPGM_GLOBAL_DEFINITION));
    return id;
}

static void define(CppgmLowir *m, uint32_t signature, int live)
{
    CppgmDataItem item = {.type = CPPGM_TYPE_I32, .bits.low = live ? 42 : 13, .kind = CPPGM_DATA_SCALAR};
    uint32_t data = global(m, live ? "live_data" : "dead_data", CPPGM_STORAGE_DEFAULT, item);
    global(m, live ? "live_ro" : "dead_ro", CPPGM_STORAGE_READONLY, item);
    global(m, live ? "live_tls" : "dead_tls", CPPGM_STORAGE_THREAD_LOCAL, item);
    item.bits.low = 0;
    global(m, live ? "live_bss" : "dead_bss", CPPGM_STORAGE_DEFAULT, item);
    global(m, live ? "live_tbss" : "dead_tbss", CPPGM_STORAGE_THREAD_LOCAL, item);
    item = (CppgmDataItem){.type = CPPGM_TYPE_PTR, .kind = CPPGM_DATA_ADDRESS, .symbol = data};
    global(m, live ? "live_ref" : "dead_ref", CPPGM_STORAGE_READONLY, item);

    uint32_t fn = symbol(m, live ? "live_fn" : "dead_fn");
    assert(cppgm_lowir_function(m, fn, signature, CPPGM_BINDING_STRONG, CPPGM_FUNCTION_DEFINITION));
    LowirBodyCounts counts = {3, 0, 0, 0, 1};
    LowirBodyBuffers body;
    assert(cppgm_lowir_body_reserve(m, fn, &counts, &body));
    body.instructions[0] = (LowirInstruction){.op = CPPGM_OP_ADDR, .type = CPPGM_TYPE_PTR, .result = 0,
        .ops = {{.kind = CPPGM_VALUE_SYMBOL, .index = data}}};
    body.instructions[1] = (LowirInstruction){.op = CPPGM_OP_LOAD, .type = CPPGM_TYPE_I32, .result = 1,
        .ops = {{.kind = CPPGM_VALUE_TEMP, .index = 0}}};
    body.instructions[2] = (LowirInstruction){.op = CPPGM_OP_RETURN, .type = CPPGM_TYPE_I32, .result = CPPGM_NO_ID,
        .ops = {{.kind = CPPGM_VALUE_TEMP, .index = 1}}};
    body.layout[0] = 0;
    assert(cppgm_lowir_body_commit(m, fn, &counts, 2));
}

static void reject(uint32_t target, uint32_t flags)
{
    CppgmLowir *m = cppgm_lowir_create(CPPGM_LOWIR_ABI_VERSION, target);
    assert(m && !cppgm_lowir_compile_with_flags(m, 0, CPPGM_CODE_FIXED, flags));
    assert(strstr(cppgm_lowir_error(m), "flags") && !cppgm_lowir_object_size(m));
    cppgm_lowir_destroy(m);
}

int main(int argc, char **argv)
{
    assert(argc == 4);
    int flags = atoi(argv[1]);
    uint32_t level = (uint32_t)atoi(argv[2]);
    uint32_t pic = (uint32_t)atoi(argv[3]);
    assert(!cppgm_lowir_compile_with_flags(NULL, level, pic, 0));
    reject(SECTION_TARGET, 0x80000000u);
    reject(CPPGM_TARGET_MACOS, CPPGM_COMPILE_FUNCTION_SECTIONS);
    reject(CPPGM_TARGET_WASIP1, CPPGM_COMPILE_DATA_SECTIONS);

    CppgmLowir *m = cppgm_lowir_create(flags < 0 ? 5 : CPPGM_LOWIR_ABI_VERSION, SECTION_TARGET);
    assert(m);
    uint32_t sig = cppgm_lowir_signature(m, CPPGM_TYPE_I32, NULL, 0, CPPGM_ARITY_FIXED);
    assert(sig != CPPGM_NO_ID);
    define(m, sig, 1);
    define(m, sig, 0);
    if (!(flags < 0 ? cppgm_lowir_compile(m, level, pic)
                    : cppgm_lowir_compile_with_flags(m, level, pic, (uint32_t)flags))) {
        fprintf(stderr, "%s\n", cppgm_lowir_error(m));
        return 1;
    }
    size_t size = cppgm_lowir_object_size(m);
    assert(size && fwrite(cppgm_lowir_object_data(m), 1, size, stdout) == size);
    assert(!cppgm_lowir_compile_with_flags(m, level, pic, 0));
    cppgm_lowir_destroy(m);
    return 0;
}
