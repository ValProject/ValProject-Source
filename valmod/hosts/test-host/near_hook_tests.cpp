#include <vise/near_hook.hpp>

#include <array>
#include <atomic>
#include <chrono>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <span>
#include <string>
#include <thread>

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

using vise::core::NearHook;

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
void* g_seen_context = nullptr;

int64_t detour_add_100(int64_t x, void* context)
{
    ++g_detour_calls;
    g_seen_context = context;
    const int64_t original_result = g_trampoline != nullptr ? g_trampoline(x) : 0;
    return original_result + 100;
}

bool test_argument_validation()
{
    NearHook hook;
    CHECK(!hook.installed());
    CHECK(hook.trampoline() == nullptr);
    CHECK(!hook.uninstall());

    alignas(16) std::array<uint8_t, 16> code{};
    std::string error;
    void* detour = reinterpret_cast<void*>(&detour_add_100);

    CHECK(!hook.install(nullptr, detour, nullptr, code, 5u, &error));
    CHECK(!error.empty());
    CHECK(!hook.install(code.data(), nullptr, nullptr, code, 5u, &error));
    CHECK(!error.empty());
    CHECK(!hook.install(code.data(), detour, nullptr, code, 4u, &error));
    CHECK(!error.empty());
    CHECK(!hook.install(code.data(), detour, nullptr, code, 17u, &error));
    CHECK(!error.empty());
    CHECK(!hook.install(code.data(), detour, nullptr, std::span<const uint8_t>(code.data(), 4u),
                        5u, &error));
    CHECK(!error.empty());
    std::array<uint8_t, 65> too_long{};
    CHECK(!hook.install(code.data(), detour, nullptr, too_long, 5u, &error));
    CHECK(!error.empty());
    CHECK(!hook.install(code.data(), code.data(), nullptr, code, 5u, &error));
    CHECK(error.find("same address") != std::string::npos);
    for (std::size_t unaligned_offset : {4u, 5u, 6u, 7u}) {
        error.clear();
        CHECK(!hook.install(code.data() + unaligned_offset, detour, nullptr,
                            std::span<const uint8_t>(code.data() + unaligned_offset, 5u),
                            5u, &error));
        CHECK(error.find("aligned 8-byte word") != std::string::npos);
    }
    CHECK(!hook.installed());
    return true;
}

#if VISE_TEST_WIN64

constexpr uint8_t synthetic_code[] = {
    0x56,                          
    0x48, 0x83, 0xEC, 0x30,        
    0x48, 0x8D, 0x05, 0x00, 0x00, 0x00, 0x00,  
    0x48, 0x8D, 0x41, 0x07,        
    0x48, 0x83, 0xC4, 0x30,        
    0x5E,                          
    0xC3,                          
};

struct CodePage {
    void* ptr = nullptr;
    ~CodePage()
    {
        if (ptr != nullptr)
            (void)VirtualFree(ptr, 0, MEM_RELEASE);
    }
};

bool load_code(CodePage& page, std::size_t offset)
{
    page.ptr = VirtualAlloc(nullptr, 4096u, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE);
    CHECK(page.ptr != nullptr);
    std::memcpy(static_cast<uint8_t*>(page.ptr) + offset, synthetic_code, sizeof(synthetic_code));
    DWORD old_prot = 0;
    CHECK(VirtualProtect(page.ptr, 4096u, PAGE_EXECUTE_READ, &old_prot) != 0);
    (void)FlushInstructionCache(GetCurrentProcess(), page.ptr, 4096u);
    return true;
}

bool test_win64_near_hook_lifecycle()
{
    CodePage page;
    CHECK(load_code(page, 0u));
    auto* target = static_cast<uint8_t*>(page.ptr);
    const auto target_fn = reinterpret_cast<TargetFn>(page.ptr);
    CHECK(target_fn(10) == 17);

    const std::span<const uint8_t> prologue(synthetic_code, 12u);
    int context_marker = 0;

    {
        std::array<uint8_t, 12> wrong{};
        std::memcpy(wrong.data(), synthetic_code, wrong.size());
        wrong[11] ^= 0xFFu;
        NearHook hook;
        std::string error;
        CHECK(!hook.install(target, reinterpret_cast<void*>(&detour_add_100), &context_marker,
                            wrong, 5u, &error));
        CHECK(!error.empty());
        CHECK(std::memcmp(target, synthetic_code, sizeof(synthetic_code)) == 0);
        CHECK(target_fn(10) == 17);
    }

    {
        g_detour_calls = 0;
        g_seen_context = nullptr;
        NearHook hook;
        std::string error = "stale";
        CHECK(hook.install(target, reinterpret_cast<void*>(&detour_add_100), &context_marker,
                           prologue, 5u, &error));
        CHECK(error.empty());
        CHECK(hook.installed());
        CHECK(hook.trampoline() != nullptr);
        CHECK(target[0] == 0xE9u);
        CHECK(std::memcmp(target + 5u, synthetic_code + 5u, sizeof(synthetic_code) - 5u) == 0);

        g_trampoline = reinterpret_cast<TargetFn>(hook.trampoline());
        CHECK(target_fn(10) == 117);
        CHECK(g_detour_calls == 1);
        CHECK(g_seen_context == &context_marker);
        CHECK(target_fn(-7) == 100);
        CHECK(g_detour_calls == 2);

        CHECK(!hook.install(target, reinterpret_cast<void*>(&detour_add_100), &context_marker,
                            prologue, 5u, &error));
        CHECK(!error.empty());
        CHECK(target_fn(0) == 107);

        CHECK(hook.uninstall());
        CHECK(!hook.installed());
        CHECK(!hook.uninstall());
        g_trampoline = nullptr;
        CHECK(std::memcmp(target, synthetic_code, sizeof(synthetic_code)) == 0);
        CHECK(target_fn(10) == 17);
        CHECK(g_detour_calls == 3);
    }

    {
        g_detour_calls = 0;
        std::atomic<void*> published{nullptr};
        void* trampoline = nullptr;
        {
            NearHook hook;
            CHECK(hook.install(target, reinterpret_cast<void*>(&detour_add_100), nullptr,
                               prologue, 5u, nullptr, &published));
            trampoline = hook.trampoline();
            CHECK(trampoline != nullptr);
            CHECK(published.load() == trampoline);
            g_trampoline = reinterpret_cast<TargetFn>(published.load());
            CHECK(target_fn(20) == 127);

            NearHook second;
            std::array<uint8_t, 12> stale{};
            std::memcpy(stale.data(), synthetic_code, stale.size());
            CHECK(!second.install(target, reinterpret_cast<void*>(&detour_add_100), nullptr,
                                  stale, 5u, nullptr, &published));
            CHECK(published.load() == trampoline);
        }
        g_trampoline = nullptr;
        CHECK(published.load() == trampoline);
        CHECK(std::memcmp(target, synthetic_code, sizeof(synthetic_code)) == 0);
        CHECK(target_fn(20) == 27);
        CHECK(g_detour_calls == 1);
        CHECK(reinterpret_cast<TargetFn>(trampoline)(20) == 27);
        CHECK(g_detour_calls == 1);
    }
    return true;
}

bool write_code_byte(uint8_t* at, uint8_t value)
{
    DWORD old_prot = 0;
    CHECK(VirtualProtect(at, 1u, PAGE_EXECUTE_READWRITE, &old_prot) != 0);
    *at = value;
    DWORD restore_prot = 0;
    CHECK(VirtualProtect(at, 1u, old_prot, &restore_prot) != 0);
    (void)FlushInstructionCache(GetCurrentProcess(), at, 1u);
    return true;
}

bool test_win64_uninstall_keeps_adjacent_bytes()
{
    CodePage page;
    CHECK(load_code(page, 0u));
    auto* target = static_cast<uint8_t*>(page.ptr);
    NearHook hook;
    CHECK(hook.install(target, reinterpret_cast<void*>(&detour_add_100), nullptr,
                       std::span<const uint8_t>(synthetic_code, 12u), 5u));
    CHECK(write_code_byte(target + 7u, 0x90u));
    CHECK(hook.uninstall());
    CHECK(!hook.installed());
    CHECK(std::memcmp(target, synthetic_code, 5u) == 0);
    CHECK(target[7] == 0x90u);
    CHECK(write_code_byte(target + 7u, synthetic_code[7]));
    CHECK(reinterpret_cast<TargetFn>(page.ptr)(10) == 17);

    NearHook second;
    CHECK(second.install(target, reinterpret_cast<void*>(&detour_add_100), nullptr,
                         std::span<const uint8_t>(synthetic_code, 12u), 5u));
    const uint8_t jump_byte = target[1];
    CHECK(write_code_byte(target + 1u, static_cast<uint8_t>(jump_byte ^ 0x01u)));
    CHECK(!second.uninstall());
    CHECK(second.installed());
    CHECK(write_code_byte(target + 1u, jump_byte));
    CHECK(second.uninstall());
    CHECK(std::memcmp(target, synthetic_code, sizeof(synthetic_code)) == 0);
    return true;
}

DWORD WINAPI parked_thread(void*)
{
    return 0;
}

bool test_win64_thread_inside_patch_refused()
{
    CodePage page;
    CHECK(load_code(page, 0u));
    auto* target = static_cast<uint8_t*>(page.ptr);
    HANDLE thread = CreateThread(nullptr, 0, &parked_thread, nullptr, CREATE_SUSPENDED, nullptr);
    CHECK(thread != nullptr);
    CONTEXT context{};
    context.ContextFlags = CONTEXT_CONTROL;
    bool refused = false;
    std::string error;
    if (GetThreadContext(thread, &context)) {
        context.Rip = reinterpret_cast<DWORD64>(target + 1u);
        if (SetThreadContext(thread, &context)) {
            NearHook hook;
            refused = !hook.install(target, reinterpret_cast<void*>(&detour_add_100), nullptr,
                                    std::span<const uint8_t>(synthetic_code, 12u), 5u, &error);
        }
    }
    (void)TerminateThread(thread, 0);  
    (void)WaitForSingleObject(thread, INFINITE);
    (void)CloseHandle(thread);
    CHECK(refused);
    CHECK(error == "a thread stayed inside the near hook target's first 5 bytes");
    CHECK(std::memcmp(target, synthetic_code, sizeof(synthetic_code)) == 0);
    return true;
}

struct BusyCycle {
    std::atomic<void*> trampoline{nullptr};
    std::atomic<uint64_t> detoured{0u};
};
constexpr int busy_cycles = 50;
BusyCycle g_busy_cycles[busy_cycles];
std::atomic<bool> g_busy_stop{false};
std::atomic<uint64_t> g_busy_calls{0u};
std::atomic<uint64_t> g_busy_wrong{0u};
std::atomic<uint64_t> g_busy_no_trampoline{0u};

int64_t detour_busy(int64_t x, void* context)
{
    auto& cycle = *static_cast<BusyCycle*>(context);
    const auto original = reinterpret_cast<TargetFn>(cycle.trampoline.load(std::memory_order_acquire));
    if (original == nullptr) {
        g_busy_no_trampoline.fetch_add(1u, std::memory_order_relaxed);
        return 0;
    }
    cycle.detoured.fetch_add(1u, std::memory_order_relaxed);
    return original(x) + 100;
}

DWORD WINAPI busy_caller(void* target)
{
    const auto fn = reinterpret_cast<TargetFn>(target);
    while (!g_busy_stop.load(std::memory_order_relaxed)) {
        const int64_t r = fn(10);
        if (r != 17 && r != 117)
            g_busy_wrong.fetch_add(1u, std::memory_order_relaxed);
        g_busy_calls.fetch_add(1u, std::memory_order_relaxed);
    }
    return 0;
}

bool test_win64_install_while_called()
{
    CodePage page;
    CHECK(load_code(page, 0u));
    auto* target = static_cast<uint8_t*>(page.ptr);
    g_busy_stop = false;
    g_busy_calls = 0u;
    g_busy_wrong = 0u;
    g_busy_no_trampoline = 0u;
    HANDLE thread = CreateThread(nullptr, 0, &busy_caller, target, 0, nullptr);
    CHECK(thread != nullptr);
    bool all_ok = true;
    for (int i = 0; i < busy_cycles && all_ok; ++i) {
        BusyCycle& cycle = g_busy_cycles[i];
        NearHook hook;
        all_ok = hook.install(target, reinterpret_cast<void*>(&detour_busy), &cycle,
                              std::span<const uint8_t>(synthetic_code, 12u), 5u, nullptr,
                              &cycle.trampoline);
        const auto deadline = std::chrono::steady_clock::now() + std::chrono::milliseconds(200);
        while (all_ok && cycle.detoured.load(std::memory_order_relaxed) == 0u &&
               std::chrono::steady_clock::now() < deadline) {
            std::this_thread::yield();
        }
        all_ok = all_ok && hook.uninstall();
    }
    uint64_t detoured = 0u;
    for (const BusyCycle& cycle : g_busy_cycles)
        detoured += cycle.detoured.load(std::memory_order_relaxed);
    g_busy_stop = true;
    (void)WaitForSingleObject(thread, INFINITE);
    (void)CloseHandle(thread);
    CHECK(all_ok);
    CHECK(g_busy_calls.load() > 0u);
    CHECK(g_busy_wrong.load() == 0u);
    CHECK(detoured > 0u);
    CHECK(g_busy_no_trampoline.load() == 0u);
    CHECK(std::memcmp(target, synthetic_code, sizeof(synthetic_code)) == 0);
    return true;
}

bool test_win64_unaligned_target_rejected()
{
    CodePage page;
    CHECK(load_code(page, 5u));
    auto* target = static_cast<uint8_t*>(page.ptr) + 5u;
    NearHook hook;
    std::string error;
    CHECK(!hook.install(target, reinterpret_cast<void*>(&detour_add_100), nullptr,
                        std::span<const uint8_t>(synthetic_code, 12u), 5u, &error));
    CHECK(!error.empty());
    CHECK(std::memcmp(target, synthetic_code, sizeof(synthetic_code)) == 0);
    return true;
}

#endif  

}  

int main()
{
    if (!test_argument_validation())
        return 1;
#if VISE_TEST_WIN64
    if (!test_win64_near_hook_lifecycle())
        return 1;
    if (!test_win64_unaligned_target_rejected())
        return 1;
    if (!test_win64_uninstall_keeps_adjacent_bytes())
        return 1;
    if (!test_win64_thread_inside_patch_refused())
        return 1;
    if (!test_win64_install_while_called())
        return 1;
#endif
    std::puts("VISE near hook tests passed");
    return 0;
}
