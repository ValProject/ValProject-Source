#pragma once

#include "menu_ui.hpp"

#include <atomic>
#include <cstdint>
#include <functional>
#include <thread>

namespace vise_menu {

class OverlayD3D11 {
public:
    OverlayD3D11();
    ~OverlayD3D11();

    OverlayD3D11(const OverlayD3D11&) = delete;
    OverlayD3D11& operator=(const OverlayD3D11&) = delete;
    OverlayD3D11(OverlayD3D11&&) = delete;
    OverlayD3D11& operator=(OverlayD3D11&&) = delete;

    bool start(MenuUi* ui,
               std::function<HudState()> hud_provider,
               std::function<void()> on_quick_waypoint = {});
    void stop();

    [[nodiscard]] bool is_running() const noexcept { return running_.load(std::memory_order_acquire); }

private:
    void thread_main();

    MenuUi* ui_ = nullptr;
    std::function<HudState()> hud_provider_;
    std::function<void()> on_quick_waypoint_;

    std::atomic<bool> running_{false};
    std::atomic<bool> stop_requested_{false};
    std::atomic<std::uintptr_t> overlay_hwnd_{0};
    std::thread worker_;
};

}  
