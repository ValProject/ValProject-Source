#pragma once

#include "stream_index.hpp"

#include <cstdint>
#include <string>

namespace vise_vfs {

enum class StreamHookInstallResult : uint8_t {
    Installed = 0,
    AlreadyInstalled = 1,
    GameImageNotFound = 2,
    RawStreamerNotReady = 3,
    PrologueMismatch = 4,
    TrampolineAllocFailed = 5,
    ProtectFailed = 6,
    UnsupportedPlatform = 7,
};

[[nodiscard]] const char* stream_hook_result_name(StreamHookInstallResult r) noexcept;

class StreamHook {
public:
    StreamHook() = default;
    ~StreamHook() noexcept;

    StreamHook(const StreamHook&) = delete;
    StreamHook& operator=(const StreamHook&) = delete;

    [[nodiscard]] StreamHookInstallResult install(StreamIndex* index,
                                                  StreamLogFn log_fn = nullptr,
                                                  void* log_user = nullptr,
                                                  std::string* out_detail = nullptr) noexcept;

    StreamSyncSummary sync_pending_on_main_thread(StreamIndex* index,
                                                  StreamLogFn log_fn = nullptr,
                                                  void* log_user = nullptr) noexcept;

    void uninstall() noexcept;

    [[nodiscard]] bool installed() const noexcept;
    [[nodiscard]] uintptr_t game_image_base() const noexcept;
};

}  
