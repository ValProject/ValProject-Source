#pragma once

#include <cstddef>

#ifdef _WIN32

#ifndef WIN32_LEAN_AND_MEAN
#  define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#  define NOMINMAX
#endif

#include <windows.h>

namespace vise::core {

struct Dx12VtableDiscovery {
    static constexpr std::size_t swapchain_present_slot = 8u;
    static constexpr std::size_t swapchain_resize_buffers_slot = 13u;
    static constexpr std::size_t command_queue_execute_lists_slot = 10u;

    HRESULT hr = E_FAIL;
    void* swapchain_present = nullptr;
    void* swapchain_resize_buffers = nullptr;
    void* command_queue_execute_lists = nullptr;
    bool used_warp = false;
};

Dx12VtableDiscovery probe_dx12_vtables(bool prefer_warp = false) noexcept;

}  

#endif  
