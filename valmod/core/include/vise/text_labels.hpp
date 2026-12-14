#pragma once


#include <vise.h>
#include <vise/fault_guard.hpp>
#include <vise/native_registry.hpp>
#include <vise/profile.hpp>

#include <array>
#include <atomic>
#include <chrono>
#include <cstddef>
#include <cstdint>
#include <mutex>
#include <string_view>

namespace vise::core {

inline constexpr uint64_t text_label_set_native_hash = 0x5649534554584C31ull;    
inline constexpr uint64_t text_label_clear_native_hash = 0x5649534554584C30ull;  
inline constexpr const char* text_label_set_native_name = "VISE::_SET_TEXT_LABEL";
inline constexpr const char* text_label_clear_native_name = "VISE::_CLEAR_TEXT_LABEL";
inline constexpr uint32_t text_label_set_native_args = 2u;
inline constexpr uint32_t text_label_clear_native_args = 1u;
inline constexpr std::size_t text_label_max = 255u;               
inline constexpr std::size_t text_label_store_cap = 64u * 1024u;  
inline constexpr std::size_t text_label_max_overrides = 64u;      
inline constexpr std::chrono::milliseconds text_label_keep_every{1000};
inline constexpr uint64_t text_label_any_table = 0xFFFFFFFF00000000ull;

struct TextEntry {
    const void* const* vtable;
    const char* words;
};
static_assert(sizeof(TextEntry) == 16u);

struct TextLabelsGame {
    void* text_lock = nullptr;
    void (*lock)(void* lock) = nullptr;
    void (*unlock)(void* lock) = nullptr;
    TextEntry* (*find_entry)(uint64_t* selector, uint32_t label, bool is_hash,
                             void* unused) = nullptr;
    const void* get_words = nullptr;
};

bool text_labels_from_located(const LocatorResult& located, TextLabelsHook& out);

bool resolve_text_labels(const TextLabelsHook& hook, uint64_t image_base, uint32_t image_size,
                         TextLabelsGame& out) noexcept;

class TextLabelWords {
public:
    TextLabelWords() noexcept = default;
    ~TextLabelWords() noexcept;
    TextLabelWords(const TextLabelWords&) = delete;
    TextLabelWords& operator=(const TextLabelWords&) = delete;

    const char* keep(std::string_view words) noexcept;
    std::size_t used() const noexcept { return used_; }

private:
    char* store_ = nullptr;  
    std::size_t used_ = 0u;
};

struct TextLabelsNative {
    TextLabelsGame game{};
    bool (*thread_ready)() noexcept = nullptr;
    void (*on_fault)(const char* step, const void* target, const FaultReport& report) noexcept =
        nullptr;
    std::atomic<bool> disabled{false};

    struct Override {
        uint32_t label = 0u;
        const char* ours = nullptr;      
        const char* original = nullptr;  
        bool used = false;
    };
    std::mutex mutex;  
    std::array<Override, text_label_max_overrides> overrides{};
    TextLabelWords words;
    std::chrono::steady_clock::time_point last_keep{};
    bool kept_once = false;
};

vise_status_t text_label_set_native(void* user, NativeCallContext& ctx) noexcept;
vise_status_t text_label_clear_native(void* user, NativeCallContext& ctx) noexcept;

void keep_text_labels(TextLabelsNative& native, std::chrono::steady_clock::time_point now) noexcept;

}  
