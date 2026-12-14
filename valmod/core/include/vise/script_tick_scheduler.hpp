#pragma once

#include <algorithm>
#include <chrono>
#include <cstdint>
#include <limits>

namespace vise::core {

enum class ScriptTickDecision {
    not_due,
    defer,
    dispatch_rich,
    dispatch_ped_only,
    dispatch_fallback,
};

struct RichThreadPin {
    using Clock = std::chrono::steady_clock;
    using TimePoint = Clock::time_point;
    using Duration = Clock::duration;

    static constexpr int kFallbackIntervals = 3;
    static constexpr auto kMinFallback = std::chrono::milliseconds(50);

    enum class Gate : uint8_t {
        skip,      
        proceed,   
    };

    uintptr_t pinned = 0u;
    TimePoint last_seen{};
    TimePoint last_qualified{};
    bool seen_valid = false;
    bool qualified_valid = false;

    void reset() noexcept
    {
        pinned = 0u;
        last_seen = TimePoint{};
        last_qualified = TimePoint{};
        seen_valid = false;
        qualified_valid = false;
    }

    static Duration fallback_window(Duration tick_interval) noexcept
    {
        const Duration floor = std::chrono::duration_cast<Duration>(kMinFallback);
        if (tick_interval <= Duration::zero())
            return floor;
        if (tick_interval >= Duration::max() / kFallbackIntervals)
            return Duration::max();
        const Duration scaled = tick_interval * kFallbackIntervals;
        return (scaled > floor) ? scaled : floor;
    }

    Gate observe(TimePoint now, Duration tick_interval, uintptr_t thread, bool due) noexcept
    {
        if (pinned != 0u && thread == pinned) {
            if (!due) {
                if (!seen_valid || now > last_seen) {
                    last_seen = now;
                    seen_valid = true;
                }
                if (qualified_aged(now, tick_interval))
                    reset();
            }
            return Gate::proceed;
        }

        if (!due || pinned == 0u)
            return Gate::proceed;

        if (held(now, tick_interval))
            return Gate::skip;

        reset();
        return Gate::proceed;
    }

    void note_context_blocked(TimePoint now, Duration tick_interval, uintptr_t thread) noexcept
    {
        if (pinned != 0u && thread == pinned && qualified_aged(now, tick_interval))
            reset();
    }

    void note_probed(TimePoint now, uintptr_t thread, bool rich) noexcept
    {
        if (rich && thread != 0u) {
            pinned = thread;
            last_seen = now;
            last_qualified = now;
            seen_valid = true;
            qualified_valid = true;
            return;
        }
        if (pinned != 0u && thread == pinned)
            reset();
    }

    bool held(TimePoint now, Duration tick_interval) const noexcept
    {
        return pinned != 0u && seen_valid && qualified_valid &&
               !aged(now, last_seen, tick_interval) &&
               !aged(now, last_qualified, tick_interval);
    }

private:
    bool qualified_aged(TimePoint now, Duration tick_interval) const noexcept
    {
        if (!qualified_valid)
            return true;
        return aged(now, last_qualified, tick_interval);
    }

    static bool aged(TimePoint now, TimePoint stamp, Duration tick_interval) noexcept
    {
        if (now < stamp)
            return false;
        const Duration window = fallback_window(tick_interval);
        if (stamp > TimePoint::max() - window)
            return false;
        return now >= stamp + window;
    }
};

constexpr bool is_dispatch_decision(ScriptTickDecision decision) noexcept
{
    return decision == ScriptTickDecision::dispatch_rich ||
           decision == ScriptTickDecision::dispatch_ped_only ||
           decision == ScriptTickDecision::dispatch_fallback;
}

struct ScriptTickScheduler {
    using Clock = std::chrono::steady_clock;
    using TimePoint = Clock::time_point;
    using Duration = Clock::duration;

    static constexpr auto kDefaultPedOnlyDeferWait = std::chrono::milliseconds(15);
    static constexpr auto kDefaultFallbackDeferWait = std::chrono::milliseconds(80);
    static constexpr uint32_t kDefaultFallbackMaxDeferredCalls = 256u;

    Duration tick_interval = std::chrono::duration_cast<Duration>(
        std::chrono::duration<double>(1.0 / 60.0));
    Duration ped_only_defer_wait = kDefaultPedOnlyDeferWait;
    Duration fallback_defer_wait = kDefaultFallbackDeferWait;
    uint32_t fallback_max_deferred_calls = kDefaultFallbackMaxDeferredCalls;

    TimePoint last_tick{};
    TimePoint next_tick{};
    TimePoint first_deferred_at{};
    uint32_t deferred_calls = 0u;
    bool deferring = false;
    bool initialized_clock = false;
    RichThreadPin rich_pin{};

    void reset(Duration interval) noexcept
    {
        tick_interval = (interval > Duration::zero()) ? interval : Duration::zero();
        last_tick = TimePoint{};
        next_tick = TimePoint{};
        first_deferred_at = TimePoint{};
        deferred_calls = 0u;
        deferring = false;
        initialized_clock = false;
        rich_pin.reset();
    }

    ScriptTickDecision evaluate(TimePoint now,
                                bool vm_running,
                                bool has_ped_task,
                                bool has_obj_task) noexcept
    {
        return evaluate(now, vm_running, has_ped_task, has_obj_task, has_ped_task && has_obj_task);
    }

    ScriptTickDecision evaluate(TimePoint now,
                                bool vm_running,
                                bool has_ped_task,
                                bool has_obj_task,
                                bool has_veh_task) noexcept
    {
        if (!initialized_clock) {
            last_tick = now;
            next_tick = now;
            initialized_clock = true;
        }

        if (now < next_tick)
            return ScriptTickDecision::not_due;

        if (vm_running && has_ped_task && has_obj_task && has_veh_task) {
            clear_deferral();
            return ScriptTickDecision::dispatch_rich;
        }

        if (!deferring) {
            deferring = true;
            first_deferred_at = now;
            deferred_calls = 1u;
        } else if (deferred_calls < std::numeric_limits<uint32_t>::max()) {
            ++deferred_calls;
        }

        Duration deferred_for = Duration::zero();
        if (now > first_deferred_at) {
            if (first_deferred_at < TimePoint{} &&
                now > TimePoint::max() + first_deferred_at.time_since_epoch()) {
                deferred_for = Duration::max();
            } else {
                deferred_for = now - first_deferred_at;
            }
        }

        if (vm_running && (has_ped_task || has_veh_task) && deferred_for >= ped_only_defer_wait) {
            clear_deferral();
            return ScriptTickDecision::dispatch_ped_only;
        }

        if (deferred_for >= fallback_defer_wait ||
            deferred_calls >= fallback_max_deferred_calls) {
            clear_deferral();
            return ScriptTickDecision::dispatch_fallback;
        }

        return ScriptTickDecision::defer;
    }

    double commit_dispatch(TimePoint now) noexcept
    {
        const double raw_dt = initialized_clock
            ? std::chrono::duration<double>(now - last_tick).count()
            : 0.0;
        const Duration step =
            (tick_interval > Duration::zero()) ? tick_interval : Duration::zero();
        last_tick = now;
        next_tick = (now <= TimePoint::max() - step) ? (now + step) : TimePoint::max();
        initialized_clock = true;
        clear_deferral();
        return std::clamp(raw_dt, 0.001, 0.25);
    }

private:
    void clear_deferral() noexcept
    {
        deferring = false;
        first_deferred_at = TimePoint{};
        deferred_calls = 0u;
    }
};

}  
