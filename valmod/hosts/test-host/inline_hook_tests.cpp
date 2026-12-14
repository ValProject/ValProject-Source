#include <vise/inline_hook.hpp>

#include <array>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <span>
#include <string>
#include <utility>

#if defined(_WIN32) && (defined(_M_X64) || defined(__x86_64__))
#  define VISE_TEST_WIN64 1
#  ifndef WIN32_LEAN_AND_MEAN
#    define WIN32_LEAN_AND_MEAN
#  endif
#  ifndef NOMINMAX
#    define NOMINMAX
#  endif
#  include <windows.h>
#else
#  define VISE_TEST_WIN64 0
#endif

namespace {

using vise::core::InlineHook;

#define CHECK(...)                                                                \
    do {                                                                          \
        if (!(__VA_ARGS__)) {                                                     \
            std::fprintf(stderr, "%s:%d: %s\n", __func__, __LINE__, #__VA_ARGS__); \
            return false;                                                         \
        }                                                                         \
    } while (false)

using TargetFn = int64_t (*)(int64_t);

TargetFn g_trampoline = nullptr;
int g_detour_calls = 0;

int64_t detour_add_100(int64_t x)
{
    ++g_detour_calls;
    const int64_t original_result = g_trampoline != nullptr ? g_trampoline(x) : 0;
    return original_result + 100;
}

void* fn_to_void_ptr(TargetFn fn) noexcept
{
    void* ptr = nullptr;
    static_assert(sizeof(TargetFn) == sizeof(void*));
    std::memcpy(&ptr, &fn, sizeof(ptr));
    return ptr;
}

bool test_argument_validation()
{
    InlineHook hook;
    CHECK(!hook.installed());
    CHECK(hook.trampoline() == nullptr);
    CHECK(!hook.uninstall());

    std::array<uint8_t, 16> prologue{};
    std::string error;

    CHECK(!hook.install(nullptr,
                        fn_to_void_ptr(&detour_add_100),
                        prologue,
                        prologue.size(),
                        &error));
    CHECK(!error.empty());
    CHECK(!hook.installed());

    CHECK(!hook.install(prologue.data(), nullptr, prologue, prologue.size(), &error));
    CHECK(!error.empty());

    CHECK(!hook.install(prologue.data(),
                        fn_to_void_ptr(&detour_add_100),
                        std::span<const uint8_t>(prologue.data(), 13u),
                        13u,
                        &error));
    CHECK(!error.empty());

    std::array<uint8_t, 65> huge_prologue{};
    CHECK(!hook.install(huge_prologue.data(),
                        fn_to_void_ptr(&detour_add_100),
                        huge_prologue,
                        65u,
                        &error));
    CHECK(!error.empty());

    CHECK(!hook.install(prologue.data(),
                        fn_to_void_ptr(&detour_add_100),
                        std::span<const uint8_t>{},
                        16u,
                        &error));
    CHECK(!error.empty());

    CHECK(!hook.install(prologue.data(),
                        fn_to_void_ptr(&detour_add_100),
                        std::span<const uint8_t>(prologue.data(), 15u),
                        16u,
                        &error));
    CHECK(!error.empty());

    return true;
}

#if VISE_TEST_WIN64

bool test_win64_inline_hook_lifecycle()
{
    static constexpr uint8_t synthetic_code[] = {
        0x41, 0x57,              
        0x41, 0x56,              
        0x41, 0x55,              
        0x41, 0x54,              
        0x56,                    
        0x57,                    
        0x55,                    
        0x53,                    
        0x48, 0x83, 0xEC, 0x28,  
        0x48, 0x8D, 0x41, 0x07,  
        0x48, 0x83, 0xC4, 0x28,  
        0x5B,                    
        0x5D,                    
        0x5F,                    
        0x5E,                    
        0x41, 0x5C,              
        0x41, 0x5D,              
        0x41, 0x5E,              
        0x41, 0x5F,              
        0xC3,                    
    };
    constexpr std::size_t patch_len = 16u;
    static_assert(sizeof(synthetic_code) == 37u);

    void* code_page = VirtualAlloc(nullptr,
                                   4096u,
                                   MEM_COMMIT | MEM_RESERVE,
                                   PAGE_EXECUTE_READWRITE);
    CHECK(code_page != nullptr);

    struct PageGuard {
        void* ptr = nullptr;
        ~PageGuard()
        {
            if (ptr != nullptr)
                (void)VirtualFree(ptr, 0, MEM_RELEASE);
        }
    } guard{code_page};

    std::memcpy(code_page, synthetic_code, sizeof(synthetic_code));
    DWORD old_prot = 0;
    CHECK(VirtualProtect(code_page, sizeof(synthetic_code), PAGE_EXECUTE_READ, &old_prot) != 0);
    (void)FlushInstructionCache(GetCurrentProcess(), code_page, sizeof(synthetic_code));

    const auto target_fn = reinterpret_cast<TargetFn>(code_page);
    CHECK(target_fn(10) == 17);
    CHECK(target_fn(-7) == 0);

    const std::span<const uint8_t> expected_prologue(synthetic_code, patch_len);

    {
        std::array<uint8_t, patch_len> wrong_prologue{};
        std::memcpy(wrong_prologue.data(), synthetic_code, patch_len);
        wrong_prologue[patch_len - 1u] ^= 0xFFu;

        InlineHook hook;
        std::string error;
        CHECK(!hook.install(code_page,
                            reinterpret_cast<void*>(&detour_add_100),
                            wrong_prologue,
                            patch_len,
                            &error));
        CHECK(!error.empty());
        CHECK(!hook.installed());
        CHECK(hook.trampoline() == nullptr);
        CHECK(std::memcmp(code_page, synthetic_code, sizeof(synthetic_code)) == 0);
        CHECK(target_fn(10) == 17);
    }

    {
        g_detour_calls = 0;
        g_trampoline = nullptr;

        InlineHook hook;
        std::string error = "stale";
        CHECK(hook.install(code_page,
                           reinterpret_cast<void*>(&detour_add_100),
                           expected_prologue,
                           patch_len,
                           &error));
        CHECK(error.empty());
        CHECK(hook.installed());
        CHECK(hook.trampoline() != nullptr);

        const auto* live = static_cast<const uint8_t*>(code_page);
        CHECK(live[0] == 0xFFu && live[1] == 0x25u && live[2] == 0x00u &&
              live[3] == 0x00u && live[4] == 0x00u && live[5] == 0x00u);
        uint64_t patched_detour = 0;
        std::memcpy(&patched_detour, live + 6u, sizeof(patched_detour));
        CHECK(patched_detour ==
              static_cast<uint64_t>(reinterpret_cast<std::uintptr_t>(&detour_add_100)));
        CHECK(live[14] == 0x90u);
        CHECK(live[15] == 0x90u);

        g_trampoline = reinterpret_cast<TargetFn>(hook.trampoline());
        CHECK(target_fn(10) == 117);
        CHECK(g_detour_calls == 1);
        CHECK(target_fn(35) == 142);
        CHECK(g_detour_calls == 2);

        CHECK(!hook.install(code_page,
                            reinterpret_cast<void*>(&detour_add_100),
                            expected_prologue,
                            patch_len,
                            &error));
        CHECK(!error.empty());
        CHECK(hook.installed());
        CHECK(target_fn(0) == 107);
        CHECK(g_detour_calls == 3);

        InlineHook moved(std::move(hook));
        CHECK(!hook.installed());
        CHECK(hook.trampoline() == nullptr);
        CHECK(moved.installed());
        CHECK(moved.trampoline() == reinterpret_cast<void*>(g_trampoline));
        CHECK(target_fn(5) == 112);
        CHECK(g_detour_calls == 4);

        InlineHook assigned;
        assigned = std::move(moved);
        CHECK(!moved.installed());
        CHECK(moved.trampoline() == nullptr);
        CHECK(assigned.installed());
        CHECK(target_fn(6) == 113);
        CHECK(g_detour_calls == 5);

        CHECK(assigned.uninstall());
        CHECK(!assigned.installed());
        CHECK(assigned.trampoline() == nullptr);
        CHECK(!assigned.uninstall());
        g_trampoline = nullptr;

        CHECK(std::memcmp(code_page, synthetic_code, sizeof(synthetic_code)) == 0);
        CHECK(target_fn(10) == 17);
        CHECK(g_detour_calls == 5);
    }

    {
        g_detour_calls = 0;
        g_trampoline = nullptr;

        {
            InlineHook scoped_hook;
            CHECK(scoped_hook.install(code_page,
                                      reinterpret_cast<void*>(&detour_add_100),
                                      expected_prologue,
                                      patch_len));
            g_trampoline = reinterpret_cast<TargetFn>(scoped_hook.trampoline());
            CHECK(target_fn(20) == 127);
            CHECK(g_detour_calls == 1);
        }

        g_trampoline = nullptr;
        CHECK(std::memcmp(code_page, synthetic_code, sizeof(synthetic_code)) == 0);
        CHECK(target_fn(20) == 27);
        CHECK(g_detour_calls == 1);
    }

    return true;
}

#endif  

}  

int main()
{
    if (!test_argument_validation())
        return 1;
#if VISE_TEST_WIN64
    if (!test_win64_inline_hook_lifecycle())
        return 1;
#endif

    std::puts("VISE inline hook tests passed");
    return 0;
}
