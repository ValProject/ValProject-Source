#pragma once

#include <array>
#include <atomic>
#include <cstddef>
#include <cstdint>
#include <span>
#include <string>

#if defined(_WIN32) && (defined(_M_X64) || defined(__x86_64__))
#  define VISE_NEAR_HOOK_WIN64 1
#else
#  define VISE_NEAR_HOOK_WIN64 0
#endif

namespace vise::core {

class NearHook {
public:
    static constexpr std::size_t patch_len = 5u;
    static constexpr std::size_t min_move_len = 5u;
    static constexpr std::size_t max_move_len = 16u;

    NearHook() noexcept = default;
    ~NearHook() noexcept;

    NearHook(const NearHook&) = delete;
    NearHook& operator=(const NearHook&) = delete;

    bool install(void* target,
                 void* detour,
                 void* context,
                 std::span<const uint8_t> expected_prologue,
                 std::size_t move_len,
                 std::string* out_error = nullptr,
                 std::atomic<void*>* out_trampoline = nullptr);

    bool uninstall() noexcept;

    void* trampoline() const noexcept;
    bool installed() const noexcept;

private:
    void* target_ = nullptr;
    void* trampoline_ = nullptr;
#if VISE_NEAR_HOOK_WIN64
    void* block_ = nullptr;
    uint64_t original_word_ = 0;
    uint64_t patched_word_ = 0;
#endif
    bool installed_ = false;
};

}  
