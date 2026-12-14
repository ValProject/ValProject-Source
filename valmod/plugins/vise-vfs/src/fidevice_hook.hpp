#pragma once

#include "vfs_device_wrapper.hpp"
#include "vfs_index.hpp"

#include <cstdint>
#include <string>

namespace vise_vfs {

enum class HookInstallResult : uint8_t {
    Installed = 0,
    AlreadyInstalled = 1,
    GameImageNotFound = 2,
    LocalDeviceNotReady = 3,
    PrologueMismatch = 4,
    ProtectFailed = 5,
    UnsupportedPlatform = 6,
};

[[nodiscard]] const char* hook_result_name(HookInstallResult r) noexcept;

class FiDeviceHook {
public:
    FiDeviceHook() = default;
    ~FiDeviceHook() noexcept;

    FiDeviceHook(const FiDeviceHook&) = delete;
    FiDeviceHook& operator=(const FiDeviceHook&) = delete;

    [[nodiscard]] HookInstallResult install(VfsIndex* index,
                                            RedirectLogFn log_fn,
                                            void* log_user,
                                            std::string* out_detail = nullptr) noexcept;

    void uninstall() noexcept;

    [[nodiscard]] bool installed() const noexcept;
    [[nodiscard]] uintptr_t game_image_base() const noexcept;
};

}  
