#pragma once


#include <vise.h>
#include <vise/fault_guard.hpp>
#include <vise/native_registry.hpp>
#include <vise/profile.hpp>

#include <atomic>
#include <cstddef>
#include <cstdint>
#include <string>

namespace vise::core {

inline constexpr uint64_t hud_hint_native_hash = 0x56495345484E5431ull;  
inline constexpr const char* hud_hint_native_name = "VISE::_SHOW_HINT";
inline constexpr uint32_t hud_hint_native_args = 7u;

inline constexpr uint32_t hud_hint_message_type = 7u;
inline constexpr uint64_t hud_hint_message_size = 0xF8u;
inline constexpr std::size_t hud_hint_max_text = 255u;  
inline constexpr float hud_hint_max_seconds = 60.0f;
inline constexpr float hud_hint_until_cleared_seconds = 5000.0f;

struct HudHintGame {
    void* native_lock = nullptr;
    void (*lock)(void* lock) = nullptr;
    void (*unlock)(void* lock) = nullptr;
    void* (*message_manager)() = nullptr;
    void* (*allocate)(uint64_t size) = nullptr;
    void* (*base_init)(void* message, uint32_t type, void* source_ref, void* source) = nullptr;
    void* (*part_init)(void* part) = nullptr;
    void (*set_string)(void* field, const char* text) = nullptr;
    uint32_t (*post)(void* manager, uint32_t type, void* message) = nullptr;
    const void* vtable = nullptr;
    const void* vtable2 = nullptr;
};

bool hud_hint_from_located(const LocatorResult& located, HudHintHook& out);

bool resolve_hud_hint(const HudHintHook& hook, uint64_t image_base, uint32_t image_size,
                      HudHintGame& out) noexcept;

struct HudHint {
    std::string title;  
    std::string body;
    float seconds = 0.0f;
    uint32_t field_34 = 0u;
    uint32_t field_38 = 0u;
    uint32_t field_3c = 0u;
    uint32_t field_40 = 0u;
};

uint32_t build_and_post_hud_hint(const HudHintGame& game, const HudHint& hint);

struct HudHintNative {
    HudHintGame game{};
    bool (*thread_ready)() noexcept = nullptr;
    void (*on_fault)(const char* step, const void* target, const FaultReport& report) noexcept =
        nullptr;
    std::atomic<bool> disabled{false};
};

vise_status_t hud_hint_native(void* user, NativeCallContext& ctx) noexcept;

}  
