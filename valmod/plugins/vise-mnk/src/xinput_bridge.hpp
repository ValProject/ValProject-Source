#pragma once

#include "mnk_mapper.hpp"

#ifdef _WIN32
#  ifndef WIN32_LEAN_AND_MEAN
#    define WIN32_LEAN_AND_MEAN
#  endif
#  ifndef NOMINMAX
#    define NOMINMAX
#  endif
#  include <Windows.h>
#endif

#include <atomic>
#include <cstdint>
#include <mutex>

namespace vise_mnk {

class XInputVirtualBridge {
public:
#ifdef _WIN32
    using SetVirtualPadFn = void(__cdecl*)(const VirtualGamepad* pad, std::int32_t enabled);
    using HasPhysicalPadFn = std::int32_t(__cdecl*)(std::uint32_t user_index);
    using GetSuppressMaskFn = std::uint32_t(__cdecl*)(void);
#else
    using SetVirtualPadFn = void (*)(const VirtualGamepad* pad, std::int32_t enabled);
    using HasPhysicalPadFn = std::int32_t (*)(std::uint32_t user_index);
    using GetSuppressMaskFn = std::uint32_t (*)(void);
#endif

    ~XInputVirtualBridge() noexcept {
        detach();
    }

    bool attach() noexcept {
#ifdef _WIN32
        std::lock_guard lock(mutex_);
        HMODULE mod = GetModuleHandleW(L"xinput1_4.dll");
        if (mod == nullptr) {
            clear_locked();
            return false;
        }
        if (attached_.load(std::memory_order_acquire) && xinput_module_ == mod && set_virtual_pad_ != nullptr) {
            return true;
        }
        auto set_fn = reinterpret_cast<SetVirtualPadFn>(
            GetProcAddress(mod, "vise_xinput_set_virtual_pad"));
        if (set_fn == nullptr) {
            clear_locked();
            return false;
        }
        xinput_module_ = mod;
        set_virtual_pad_ = set_fn;
        has_physical_pad_ = reinterpret_cast<HasPhysicalPadFn>(
            GetProcAddress(mod, "vise_xinput_has_physical_pad"));
        get_suppress_mask_ = reinterpret_cast<GetSuppressMaskFn>(
            GetProcAddress(mod, "vise_xinput_get_suppress_mask"));
        attached_.store(true, std::memory_order_release);
        return true;
#else
        return false;
#endif
    }

    [[nodiscard]] bool available() const noexcept {
        return attached_.load(std::memory_order_acquire);
    }

    void set_virtual_pad(const VirtualGamepad* pad, bool enabled) const noexcept {
        std::lock_guard lock(mutex_);
        if (!is_module_alive_locked()) {
            attached_.store(false, std::memory_order_release);
            return;
        }
        if (set_virtual_pad_ != nullptr) {
            set_virtual_pad_(pad, enabled ? 1 : 0);
        }
    }

    [[nodiscard]] bool has_physical_pad(std::uint32_t user_index = 0u) const noexcept {
        std::lock_guard lock(mutex_);
        if (!is_module_alive_locked()) {
            attached_.store(false, std::memory_order_release);
            return false;
        }
        if (has_physical_pad_ == nullptr) {
            return false;
        }
        return has_physical_pad_(user_index) != 0;
    }

    [[nodiscard]] std::uint32_t suppress_mask() const noexcept {
        std::lock_guard lock(mutex_);
        if (!is_module_alive_locked()) {
            attached_.store(false, std::memory_order_release);
            return 0u;
        }
        if (get_suppress_mask_ == nullptr) {
            return 0u;
        }
        return get_suppress_mask_();
    }

    void detach() noexcept {
        std::lock_guard lock(mutex_);
        if (set_virtual_pad_ != nullptr && is_module_alive_locked()) {
            set_virtual_pad_(nullptr, 0);
        }
        clear_locked();
    }

private:
    [[nodiscard]] bool is_module_alive_locked() const noexcept {
#ifdef _WIN32
        return xinput_module_ != nullptr && GetModuleHandleW(L"xinput1_4.dll") == xinput_module_;
#else
        return false;
#endif
    }

    void clear_locked() noexcept {
#ifdef _WIN32
        xinput_module_ = nullptr;
#endif
        set_virtual_pad_ = nullptr;
        has_physical_pad_ = nullptr;
        get_suppress_mask_ = nullptr;
        attached_.store(false, std::memory_order_release);
    }

    mutable std::mutex mutex_{};
    mutable std::atomic<bool> attached_{false};
#ifdef _WIN32
    HMODULE xinput_module_ = nullptr;
#endif
    SetVirtualPadFn set_virtual_pad_ = nullptr;
    HasPhysicalPadFn has_physical_pad_ = nullptr;
    GetSuppressMaskFn get_suppress_mask_ = nullptr;
};

}  
