#pragma once


#include <vise.h>
#include <vise/fault_guard.hpp>
#include <vise/native_registry.hpp>
#include <vise/profile.hpp>

#include <atomic>
#include <cstddef>
#include <cstdint>

namespace vise::core {

inline constexpr uint64_t interaction_text_native_hash = 0x5649534549505431ull;  
inline constexpr const char* interaction_text_native_name = "VISE::_SET_INTERACTION_PROMPT_TEXT";
inline constexpr uint32_t interaction_text_native_args = 2u;
inline constexpr std::size_t interaction_text_max = 255u;  

struct InteractionTextGame {
    void* native_lock = nullptr;
    void (*lock)(void* lock) = nullptr;
    void (*unlock)(void* lock) = nullptr;
    void (*set_text)(int32_t id, const char* text) = nullptr;
};

bool interaction_text_from_located(const LocatorResult& located, InteractionTextHook& out);

bool resolve_interaction_text(const InteractionTextHook& hook, uint64_t image_base,
                              uint32_t image_size, InteractionTextGame& out) noexcept;

struct InteractionTextNative {
    InteractionTextGame game{};
    bool (*thread_ready)() noexcept = nullptr;
    void (*on_fault)(const char* step, const void* target, const FaultReport& report) noexcept =
        nullptr;
    std::atomic<bool> disabled{false};
};

vise_status_t interaction_text_native(void* user, NativeCallContext& ctx) noexcept;

}  
