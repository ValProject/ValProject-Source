#pragma once

#include <vise.h>

#include <array>
#include <cstddef>
#include <cstdint>

#if defined(__linux__)
#  include <ucontext.h>
#endif

namespace vise::core {

using FiberEntry = void (*)(void* user);

class FiberScheduler {
public:
    static constexpr std::size_t max_fibers = 16;
    static constexpr double max_wait_ms = 60000.0;
    using FiberEntry = vise::core::FiberEntry;

    FiberScheduler() noexcept = default;
    ~FiberScheduler();

    FiberScheduler(const FiberScheduler&) = delete;
    FiberScheduler& operator=(const FiberScheduler&) = delete;
    FiberScheduler(FiberScheduler&&) = delete;
    FiberScheduler& operator=(FiberScheduler&&) = delete;

    vise_status_t spawn(FiberEntry entry, void* user, vise_handle_t* out_handle) noexcept;

    vise_status_t cancel(vise_handle_t handle) noexcept;

    vise_status_t tick(double dt_seconds) noexcept;

    static vise_status_t yield_ms(double ms) noexcept;

    std::size_t active_count() const noexcept;

    void clear() noexcept;

private:
#if defined(_WIN32) || defined(__linux__)
    friend struct FiberSchedulerBridge;

    enum class SlotState : uint8_t {
        empty = 0,
        ready,
        running,
        waiting,
        cancel_requested,
        finished,
    };

    struct Slot {
        FiberScheduler* scheduler = nullptr;
#if defined(_WIN32)
        void* fiber = nullptr;
#elif defined(__linux__)
        ucontext_t context{};
        void* stack_base = nullptr;
        std::size_t stack_mapping_size = 0;
#endif
        FiberEntry entry = nullptr;
        void* user = nullptr;
        uint32_t generation = 0;
        double wait_ms = 0.0;
        SlotState state = SlotState::empty;
    };

    Slot* find(vise_handle_t handle) noexcept;
    void destroy_slot(Slot& slot) noexcept;

    std::array<Slot, max_fibers> slots_{};
    std::array<vise_handle_t, max_fibers> order_{};
    std::size_t count_ = 0;
#if defined(_WIN32)
    void* host_fiber_ = nullptr;
    uint32_t host_thread_id_ = 0;
    bool converted_host_thread_ = false;
#elif defined(__linux__)
    ucontext_t host_context_{};
#endif
    bool ticking_ = false;
#endif
};

}  
