
#include <vise/interaction_text.hpp>

#include <cstdint>
#include <cstdio>
#include <string>
#include <vector>

namespace {

using namespace vise::core;

#define CHECK(...)                                                                \
    do {                                                                          \
        if (!(__VA_ARGS__)) {                                                     \
            std::fprintf(stderr, "%s:%d: %s\n", __func__, __LINE__, #__VA_ARGS__); \
            return false;                                                         \
        }                                                                         \
    } while (false)

struct Fake {
    std::vector<std::string> calls;
    int lock_depth = 0;
    uint8_t lock_object = 0;
    bool thread_ok = true;
    bool fault_in_set_text = false;
    int32_t id = 0;
    std::string text;
    std::vector<std::string> faults;
};

Fake g_fake;

void fake_lock(void* lock)
{
    g_fake.calls.push_back(lock == &g_fake.lock_object ? "lock" : "lock?");
    ++g_fake.lock_depth;
}

void fake_unlock(void* lock)
{
    g_fake.calls.push_back(lock == &g_fake.lock_object ? "unlock" : "unlock?");
    --g_fake.lock_depth;
}

void fake_set_text(int32_t id, const char* text)
{
    g_fake.calls.push_back("set_text");
    g_fake.id = id;
    g_fake.text = text;
    if (g_fake.fault_in_set_text) {
#if defined(_WIN32) && defined(_MSC_VER)
        volatile int* null_ptr = nullptr;
        *null_ptr = 1;
#endif
    }
}

bool fake_thread_ready() noexcept
{
    return g_fake.thread_ok;
}

void fake_on_fault(const char* step, const void*, const FaultReport&) noexcept
{
    g_fake.faults.emplace_back(step);
}

void reset_fake()
{
    g_fake = Fake{};
}

void make_native(InteractionTextNative& native)
{
    native.game.native_lock = &g_fake.lock_object;
    native.game.lock = fake_lock;
    native.game.unlock = fake_unlock;
    native.game.set_text = fake_set_text;
    native.thread_ready = fake_thread_ready;
    native.on_fault = fake_on_fault;
}

void push_call(NativeCallContext& ctx, int32_t id, const char* text)
{
    ctx.push_i32(id);
    ctx.push_ptr(text);
}

bool test_sets_the_text()
{
    reset_fake();
    InteractionTextNative native;
    make_native(native);
    NativeCallContext ctx;
    push_call(ctx, 0x4201, "OPEN CRATE");
    CHECK(interaction_text_native(&native, ctx) == VISE_OK);
    const std::vector<std::string> expected = {"lock", "set_text", "unlock"};
    CHECK(g_fake.calls == expected);
    CHECK(g_fake.lock_depth == 0);
    CHECK(g_fake.id == 0x4201);
    CHECK(g_fake.text == "OPEN CRATE");
    CHECK(g_fake.faults.empty());
    CHECK(!native.disabled.load());
    return true;
}

bool test_empty_text_is_passed_on()
{
    reset_fake();
    InteractionTextNative native;
    make_native(native);
    NativeCallContext ctx;
    push_call(ctx, 7, "");
    CHECK(interaction_text_native(&native, ctx) == VISE_OK);
    CHECK(g_fake.calls.size() == 3u);
    CHECK(g_fake.text.empty());
    CHECK(g_fake.lock_depth == 0);
    return true;
}

bool test_bad_arguments_touch_nothing()
{
    reset_fake();
    InteractionTextNative native;
    make_native(native);

    const auto refused = [&](NativeCallContext& ctx) {
        return interaction_text_native(&native, ctx) == VISE_ERR_INVALID_ARG &&
               g_fake.calls.empty();
    };

    NativeCallContext few;
    few.push_i32(1);
    CHECK(refused(few));

    NativeCallContext many;
    push_call(many, 1, "x");
    many.push_i32(2);
    CHECK(refused(many));

    NativeCallContext null_text;
    push_call(null_text, 1, nullptr);
    CHECK(refused(null_text));

    NativeCallContext control_char;
    push_call(control_char, 1, "line\nbreak");
    CHECK(refused(control_char));

    NativeCallContext delete_char;
    push_call(delete_char, 1, "del\x7F");
    CHECK(refused(delete_char));

    const std::string longest(interaction_text_max, 'a');
    NativeCallContext longest_ok;
    push_call(longest_ok, 1, longest.c_str());
    CHECK(interaction_text_native(&native, longest_ok) == VISE_OK);
    CHECK(g_fake.text == longest);
    reset_fake();

    const std::string too_long(interaction_text_max + 1u, 'a');
    NativeCallContext long_text;
    push_call(long_text, 1, too_long.c_str());
    CHECK(refused(long_text));

    NativeCallContext utf8;
    push_call(utf8, 1, "CAF\xC3\x89");
    CHECK(interaction_text_native(&native, utf8) == VISE_OK);
    CHECK(g_fake.text == "CAF\xC3\x89");
    CHECK(!native.disabled.load());
    return true;
}

bool test_wrong_thread()
{
    reset_fake();
    InteractionTextNative native;
    make_native(native);
    g_fake.thread_ok = false;
    NativeCallContext ctx;
    push_call(ctx, 1, "x");
    CHECK(interaction_text_native(&native, ctx) == VISE_ERR_UNAVAILABLE);
    CHECK(g_fake.calls.empty());
    CHECK(!native.disabled.load());
    return true;
}

bool test_not_set_up()
{
    reset_fake();
    InteractionTextNative native;  
    native.thread_ready = fake_thread_ready;
    NativeCallContext ctx;
    push_call(ctx, 1, "x");
    CHECK(interaction_text_native(&native, ctx) == VISE_ERR_INTERNAL);
    CHECK(interaction_text_native(nullptr, ctx) == VISE_ERR_INTERNAL);
    CHECK(g_fake.calls.empty());
    return true;
}

bool test_fault_unlocks_and_disables()
{
#if defined(_WIN32) && defined(_MSC_VER)
    reset_fake();
    InteractionTextNative native;
    make_native(native);
    g_fake.fault_in_set_text = true;
    NativeCallContext ctx;
    push_call(ctx, 1, "x");
    CHECK(interaction_text_native(&native, ctx) == VISE_ERR_INTERNAL);
    CHECK(g_fake.calls.back() == "unlock");
    CHECK(g_fake.lock_depth == 0);
    CHECK(g_fake.faults == std::vector<std::string>{"set_text"});
    CHECK(native.disabled.load());

    reset_fake();
    NativeCallContext again;
    push_call(again, 1, "x");
    CHECK(interaction_text_native(&native, again) == VISE_ERR_UNAVAILABLE);
    CHECK(g_fake.calls.empty());
#endif
    return true;
}

bool test_resolve()
{
    InteractionTextHook hook{};
    hook.native_lock = 0x100;
    hook.lock = 0x200;
    hook.unlock = 0x300;
    hook.set_text = 0x400;

    InteractionTextGame game{};
    CHECK(resolve_interaction_text(hook, 0x140000000ull, 0x1000u, game));
    CHECK(game.native_lock == reinterpret_cast<void*>(uintptr_t{0x140000100ull}));
    CHECK(reinterpret_cast<uintptr_t>(game.lock) == uintptr_t{0x140000200ull});
    CHECK(reinterpret_cast<uintptr_t>(game.unlock) == uintptr_t{0x140000300ull});
    CHECK(reinterpret_cast<uintptr_t>(game.set_text) == uintptr_t{0x140000400ull});

    InteractionTextGame untouched{};
    CHECK(!resolve_interaction_text(hook, 0x140000000ull, 0x400u, untouched));  
    CHECK(untouched.set_text == nullptr);
    hook.lock = 0u;
    CHECK(!resolve_interaction_text(hook, 0x140000000ull, 0x1000u, untouched));
    CHECK(untouched.lock == nullptr);
    return true;
}

}  

int main()
{
    struct Test {
        const char* name;
        bool (*fn)();
    };
    const Test tests[] = {
        {"sets_the_text", test_sets_the_text},
        {"empty_text_is_passed_on", test_empty_text_is_passed_on},
        {"bad_arguments_touch_nothing", test_bad_arguments_touch_nothing},
        {"wrong_thread", test_wrong_thread},
        {"not_set_up", test_not_set_up},
        {"fault_unlocks_and_disables", test_fault_unlocks_and_disables},
        {"resolve", test_resolve},
    };
    int failed = 0;
    for (const auto& test : tests) {
        const bool ok = test.fn();
        std::printf("%s: %s\n", test.name, ok ? "ok" : "FAILED");
        if (!ok)
            ++failed;
    }
    return failed == 0 ? 0 : 1;
}
