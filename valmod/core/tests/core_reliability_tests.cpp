#include <vise/profile.hpp>
#include <vise/script_tick_scheduler.hpp>

#include "core_test_paths.hpp"

#include <chrono>
#include <cstdint>
#include <cstdio>
#include <filesystem>
#include <fstream>
#include <limits>
#include <string>
#include <string_view>
#include <system_error>

extern "C" int vise_core_runtime_c11_header_check(void);

namespace {

using vise::core::ProfileDirectoryLoadResult;
using vise::core::RichThreadPin;
using vise::core::ScriptTickDecision;
using vise::core::ScriptTickScheduler;
using vise::core::is_dispatch_decision;
using vise::core::is_json_schema_document;
using vise::core::is_native_map_filename;
using vise::core::is_profile_schema_filename;
using vise::core::load_profiles_from_directory;

using Clock = ScriptTickScheduler::Clock;
using Duration = ScriptTickScheduler::Duration;
using TimePoint = ScriptTickScheduler::TimePoint;
using ms = std::chrono::milliseconds;
using us = std::chrono::microseconds;

#define CHECK(...)                                                                \
    do {                                                                          \
        if (!(__VA_ARGS__)) {                                                     \
            std::fprintf(stderr, "%s:%d: %s\n", __func__, __LINE__, #__VA_ARGS__); \
            return false;                                                         \
        }                                                                         \
    } while (false)

constexpr std::string_view kValidProfileJson = R"json({
  "schema": "vise.profile.v1",
  "build": "1.0.2.1",
  "executable": "game_scarlett_master.exe",
  "sha256": "e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993",
  "pe_image_size": 184995840,
  "coff_timestamp": "0x6AF783D4",
  "validation": {
    "identity": "local_file_verified",
    "integration": "not_verified"
  },
  "host": {
    "adapter": null,
    "approved_runner_builds": []
  },
  "capabilities": []
}
)json";

constexpr std::string_view kJsonSchemaDoc = R"json({
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "VISE build profile",
  "type": "object"
}
)json";

constexpr std::string_view kNativeMapDoc = R"json({
  "schema": "vise.natives.v1",
  "build": "1.0.2.1",
  "natives": []
}
)json";

class ScopedTempDir {
public:
    ScopedTempDir() = default;

    ~ScopedTempDir()
    {
        if (!path_.empty()) {
            std::error_code ec;
            std::filesystem::remove_all(path_, ec);
        }
    }

    ScopedTempDir(const ScopedTempDir&) = delete;
    ScopedTempDir& operator=(const ScopedTempDir&) = delete;

    bool create(std::string_view prefix)
    {
        std::error_code ec;
        const auto base = std::filesystem::temp_directory_path(ec);
        if (ec)
            return false;

        const auto stamp = static_cast<unsigned long long>(
            Clock::now().time_since_epoch().count());
        for (unsigned attempt = 0; attempt < 128u; ++attempt) {
            const auto candidate = base / (std::string(prefix) + "-" +
                                           std::to_string(stamp) + "-" +
                                           std::to_string(attempt));
            if (std::filesystem::create_directory(candidate, ec) && !ec) {
                path_ = candidate;
                return true;
            }
            ec.clear();
        }
        return false;
    }

    const std::filesystem::path& path() const noexcept
    {
        return path_;
    }

private:
    std::filesystem::path path_;
};

bool write_text_file(const std::filesystem::path& path, std::string_view content)
{
    std::ofstream out(path, std::ios::binary | std::ios::trunc);
    if (!out)
        return false;
    out.write(content.data(), static_cast<std::streamsize>(content.size()));
    return out.good();
}

ScriptTickScheduler make_60hz_scheduler()
{
    ScriptTickScheduler sched{};
    const auto interval = std::chrono::duration_cast<ScriptTickScheduler::Duration>(
        std::chrono::duration<double>(1.0 / 60.0));
    sched.reset(interval);
    return sched;
}

bool test_scheduler_60fps()
{
    auto sched = make_60hz_scheduler();
    const TimePoint t0 = TimePoint{} + ms(1000);

    CHECK(sched.evaluate(t0, true, false, false) == ScriptTickDecision::defer);
    CHECK(sched.deferring);
    CHECK(sched.deferred_calls == 1u);

    CHECK(sched.evaluate(t0 + ms(1), true, true, true) == ScriptTickDecision::dispatch_rich);
    CHECK(!sched.deferring);
    CHECK(sched.deferred_calls == 0u);
    const double dt0 = sched.commit_dispatch(t0 + ms(1));
    CHECK(dt0 >= 0.001 && dt0 <= 0.25);

    CHECK(sched.evaluate(t0 + ms(10), true, true, true) == ScriptTickDecision::not_due);
    CHECK(!sched.deferring);

    const TimePoint f1 = t0 + ms(18);
    CHECK(sched.evaluate(f1, true, true, true) == ScriptTickDecision::dispatch_rich);
    const double dt1 = sched.commit_dispatch(f1);
    CHECK(dt1 > 0.015 && dt1 < 0.020);

    return true;
}

bool test_scheduler_20fps()
{
    auto sched = make_60hz_scheduler();
    TimePoint now = TimePoint{} + ms(1000);

    CHECK(sched.evaluate(now, true, true, true) == ScriptTickDecision::dispatch_rich);
    (void)sched.commit_dispatch(now);

    for (int frame = 0; frame < 10; ++frame) {
        now += ms(50);

        CHECK(sched.evaluate(now, true, false, false) == ScriptTickDecision::defer);
        CHECK(sched.deferring);
        CHECK(sched.deferred_calls == 1u);

        CHECK(sched.evaluate(now + us(500), true, false, false) == ScriptTickDecision::defer);
        CHECK(sched.evaluate(now + ms(1), true, false, false) == ScriptTickDecision::defer);

        const TimePoint rich_at = now + ms(2);
        CHECK(sched.evaluate(rich_at, true, true, true) == ScriptTickDecision::dispatch_rich);
        CHECK(!sched.deferring);
        CHECK(sched.deferred_calls == 0u);

        const double dt = sched.commit_dispatch(rich_at);
        CHECK(dt >= 0.049 && dt <= 0.055);
    }

    return true;
}

bool test_scheduler_5fps()
{
    auto sched = make_60hz_scheduler();
    TimePoint now = TimePoint{} + ms(1000);

    CHECK(sched.evaluate(now, true, true, true) == ScriptTickDecision::dispatch_rich);
    (void)sched.commit_dispatch(now);

    for (int frame = 0; frame < 5; ++frame) {
        now += ms(200);

        CHECK(sched.evaluate(now, true, false, false) == ScriptTickDecision::defer);
        CHECK(sched.evaluate(now + ms(1), true, false, false) == ScriptTickDecision::defer);
        CHECK(sched.deferring);
        CHECK(sched.deferred_calls == 2u);

        const TimePoint rich_at = now + ms(2);
        CHECK(sched.evaluate(rich_at, true, true, true) == ScriptTickDecision::dispatch_rich);
        CHECK(!sched.deferring);
        CHECK(sched.deferred_calls == 0u);

        const double dt = sched.commit_dispatch(rich_at);
        CHECK(dt >= 0.199 && dt <= 0.205);
    }

    return true;
}

bool test_scheduler_ped_only_deferral()
{
    auto sched = make_60hz_scheduler();
    const TimePoint t0 = TimePoint{} + ms(5000);

    CHECK(sched.evaluate(t0, true, true, false) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t0 + ms(14), true, true, false) == ScriptTickDecision::defer);

    CHECK(sched.evaluate(t0 + ms(15), true, true, false) == ScriptTickDecision::dispatch_ped_only);
    CHECK(!sched.deferring);
    CHECK(sched.deferred_calls == 0u);
    (void)sched.commit_dispatch(t0 + ms(15));

    return true;
}

bool test_scheduler_veh_task_preference()
{
    auto sched = make_60hz_scheduler();
    const TimePoint t0 = TimePoint{} + ms(6000);

    CHECK(sched.evaluate(t0, true, true, true, false) == ScriptTickDecision::defer);
    CHECK(sched.deferring);
    CHECK(sched.evaluate(t0 + ms(2), true, true, true, true) == ScriptTickDecision::dispatch_rich);
    CHECK(!sched.deferring);
    (void)sched.commit_dispatch(t0 + ms(2));

    const TimePoint t1 = t0 + ms(30);
    CHECK(sched.evaluate(t1, true, true, true, false) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t1 + ms(14), true, true, true, false) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t1 + ms(15), true, true, true, false) == ScriptTickDecision::dispatch_ped_only);
    (void)sched.commit_dispatch(t1 + ms(15));

    return true;
}

bool test_scheduler_main_menu_time_fallback()
{
    auto sched = make_60hz_scheduler();
    const TimePoint t0 = TimePoint{} + ms(2000);

    CHECK(sched.evaluate(t0, true, false, false) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t0 + ms(35), true, false, false) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t0 + ms(79), true, false, false) == ScriptTickDecision::defer);

    const auto decision = sched.evaluate(t0 + ms(80), true, false, false);
    CHECK(decision == ScriptTickDecision::dispatch_fallback);
    CHECK(is_dispatch_decision(decision));
    CHECK(!sched.deferring);
    CHECK(sched.deferred_calls == 0u);
    (void)sched.commit_dispatch(t0 + ms(80));

    return true;
}

bool test_scheduler_main_menu_call_count_fallback()
{
    auto sched = make_60hz_scheduler();
    const TimePoint t0 = TimePoint{} + ms(3000);

    for (uint32_t i = 1u; i <= 255u; ++i) {
        const auto decision = sched.evaluate(t0 + us(i * 10u), true, false, false);
        CHECK(decision == ScriptTickDecision::defer);
        CHECK(sched.deferring);
        CHECK(sched.deferred_calls == i);
    }

    const auto decision = sched.evaluate(t0 + us(2560u), true, false, false);
    CHECK(decision == ScriptTickDecision::dispatch_fallback);
    CHECK(!sched.deferring);
    CHECK(sched.deferred_calls == 0u);
    (void)sched.commit_dispatch(t0 + us(2560u));

    return true;
}

bool test_scheduler_non_running_vm_never_rich()
{
    auto sched = make_60hz_scheduler();
    const TimePoint t0 = TimePoint{} + ms(4000);

    CHECK(sched.evaluate(t0, false, true, true) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t0 + ms(16), false, true, false) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t0 + ms(80), false, false, false) == ScriptTickDecision::dispatch_fallback);
    return true;
}

constexpr uintptr_t kRichThreadA = 0xA100u;
constexpr uintptr_t kRichThreadB = 0xB200u;
constexpr uintptr_t kAmbientThread = 0xC300u;

bool test_rich_pin_skips_non_pinned_and_dispatches_pinned()
{
    auto sched = make_60hz_scheduler();
    auto& pin = sched.rich_pin;
    const auto interval = sched.tick_interval;
    const TimePoint t0 = TimePoint{} + ms(1000);

    int probes = 0;
    CHECK(pin.observe(t0, interval, kAmbientThread, true) == RichThreadPin::Gate::proceed);
    ++probes;
    pin.note_probed(t0, kAmbientThread, false);
    CHECK(pin.pinned == 0u);

    CHECK(pin.observe(t0 + ms(1), interval, kRichThreadA, true) == RichThreadPin::Gate::proceed);
    ++probes;
    CHECK(sched.evaluate(t0 + ms(1), true, true, true, true) == ScriptTickDecision::dispatch_rich);
    pin.note_probed(t0 + ms(1), kRichThreadA, true);
    (void)sched.commit_dispatch(t0 + ms(1));
    CHECK(pin.pinned == kRichThreadA);
    CHECK(pin.seen_valid);
    CHECK(pin.qualified_valid);

    const TimePoint t1 = t0 + ms(18);
    const int probes_before_skip = probes;
    CHECK(pin.observe(t1, interval, kAmbientThread, true) == RichThreadPin::Gate::skip);
    CHECK(pin.observe(t1 + us(100), interval, kRichThreadB, true) == RichThreadPin::Gate::skip);
    CHECK(probes == probes_before_skip);
    CHECK(pin.pinned == kRichThreadA);

    CHECK(pin.observe(t1 + us(200), interval, kRichThreadA, true) == RichThreadPin::Gate::proceed);
    ++probes;
    CHECK(sched.evaluate(t1 + us(200), true, true, true, true) == ScriptTickDecision::dispatch_rich);
    pin.note_probed(t1 + us(200), kRichThreadA, true);
    (void)sched.commit_dispatch(t1 + us(200));
    CHECK(pin.pinned == kRichThreadA);
    CHECK(probes == probes_before_skip + 1);

    CHECK(pin.observe(t1 + ms(1), interval, kAmbientThread, false) == RichThreadPin::Gate::proceed);
    CHECK(pin.pinned == kRichThreadA);
    return true;
}

bool test_rich_pin_fallback_reacquires()
{
    auto sched = make_60hz_scheduler();
    auto& pin = sched.rich_pin;
    const auto interval = sched.tick_interval;
    const auto window = RichThreadPin::fallback_window(interval);
    CHECK(window >= ms(50));
    CHECK(window >= interval * RichThreadPin::kFallbackIntervals);

    const TimePoint t0 = TimePoint{} + ms(2000);
    pin.note_probed(t0, kRichThreadA, true);

    const TimePoint inside = t0 + window - ms(1);
    CHECK(pin.observe(inside, interval, kAmbientThread, true) == RichThreadPin::Gate::skip);
    CHECK(pin.pinned == kRichThreadA);

    const TimePoint expired = t0 + window;
    CHECK(pin.observe(expired, interval, kRichThreadB, true) == RichThreadPin::Gate::proceed);
    CHECK(pin.pinned == 0u);
    CHECK(!pin.qualified_valid);

    CHECK(sched.evaluate(expired, true, true, true, true) == ScriptTickDecision::dispatch_rich);
    pin.note_probed(expired, kRichThreadB, true);
    (void)sched.commit_dispatch(expired);
    CHECK(pin.pinned == kRichThreadB);
    CHECK(pin.observe(expired + ms(1), interval, kRichThreadA, true) == RichThreadPin::Gate::skip);
    CHECK(pin.observe(expired + ms(1), interval, kRichThreadB, true) == RichThreadPin::Gate::proceed);
    return true;
}

bool test_rich_pin_clears_when_no_longer_rich_or_context_fails()
{
    auto sched = make_60hz_scheduler();
    auto& pin = sched.rich_pin;
    const auto interval = sched.tick_interval;
    const auto window = RichThreadPin::fallback_window(interval);
    const TimePoint t0 = TimePoint{} + ms(3000);

    pin.note_probed(t0, kRichThreadA, true);
    CHECK(pin.observe(t0 + ms(16), interval, kRichThreadA, true) == RichThreadPin::Gate::proceed);
    pin.note_probed(t0 + ms(16), kRichThreadA, false);
    CHECK(pin.pinned == 0u);
    CHECK(pin.observe(t0 + ms(16), interval, kRichThreadB, true) == RichThreadPin::Gate::proceed);
    pin.note_probed(t0 + ms(16), kRichThreadB, true);
    CHECK(pin.pinned == kRichThreadB);

    const TimePoint q = t0 + ms(100);
    pin.note_probed(q, kRichThreadA, true);
    CHECK(pin.pinned == kRichThreadA);
    const TimePoint almost = q + window - ms(1);
    CHECK(pin.observe(almost, interval, kRichThreadA, false) == RichThreadPin::Gate::proceed);
    CHECK(pin.pinned == kRichThreadA);
    CHECK(pin.observe(almost, interval, kAmbientThread, true) == RichThreadPin::Gate::skip);

    CHECK(pin.observe(almost, interval, kRichThreadA, true) == RichThreadPin::Gate::proceed);
    pin.note_context_blocked(almost, interval, kRichThreadA);
    CHECK(pin.pinned == kRichThreadA);

    const TimePoint expired = q + window;
    CHECK(pin.observe(expired, interval, kRichThreadA, true) == RichThreadPin::Gate::proceed);
    pin.note_context_blocked(expired, interval, kRichThreadA);
    CHECK(pin.pinned == 0u);
    CHECK(pin.observe(expired, interval, kAmbientThread, true) == RichThreadPin::Gate::proceed);

    pin.note_probed(expired + ms(5), kRichThreadA, true);
    CHECK(pin.observe(expired + ms(5) + window, interval, kRichThreadA, false) ==
          RichThreadPin::Gate::proceed);
    CHECK(pin.pinned == 0u);
    return true;
}

bool test_rich_pin_reset_clears()
{
    auto sched = make_60hz_scheduler();
    const auto interval = sched.tick_interval;
    const TimePoint t0 = TimePoint{} + ms(4000);
    sched.rich_pin.note_probed(t0, kRichThreadA, true);
    CHECK(sched.rich_pin.pinned == kRichThreadA);

    sched.reset(interval);
    CHECK(sched.rich_pin.pinned == 0u);
    CHECK(!sched.rich_pin.seen_valid);
    CHECK(!sched.rich_pin.qualified_valid);
    CHECK(sched.rich_pin.observe(t0 + ms(1), interval, kAmbientThread, true) ==
          RichThreadPin::Gate::proceed);

    sched.rich_pin.note_probed(t0 + ms(2), kRichThreadB, true);
    sched.rich_pin.reset();
    CHECK(sched.rich_pin.pinned == 0u);
    CHECK(!sched.rich_pin.qualified_valid);
    return true;
}

bool test_rich_pin_fallback_window_bounds()
{
    const Duration floor = std::chrono::duration_cast<Duration>(RichThreadPin::kMinFallback);

    CHECK(RichThreadPin::fallback_window(Duration::zero()) == floor);
    CHECK(RichThreadPin::fallback_window(ms(-1)) == floor);
    CHECK(RichThreadPin::fallback_window(ms(-1000)) == floor);
    CHECK(RichThreadPin::fallback_window(Duration::min()) == floor);

    CHECK(RichThreadPin::fallback_window(ms(10)) == floor);
    CHECK(RichThreadPin::fallback_window(ms(25)) == ms(75));

    CHECK(RichThreadPin::fallback_window(Duration::max()) == Duration::max());
    CHECK(RichThreadPin::fallback_window(Duration::max() / RichThreadPin::kFallbackIntervals) ==
          Duration::max());

    RichThreadPin pin{};
    const TimePoint t0 = TimePoint{} + ms(5000);
    pin.note_probed(t0, kRichThreadA, true);
    CHECK(pin.held(t0 + ms(49), ms(-20)));
    CHECK(pin.observe(t0 + ms(49), ms(-20), kAmbientThread, true) == RichThreadPin::Gate::skip);
    CHECK(!pin.held(t0 + ms(50), ms(-20)));
    CHECK(pin.observe(t0 + ms(50), ms(-20), kAmbientThread, true) == RichThreadPin::Gate::proceed);
    CHECK(pin.pinned == 0u);
    return true;
}

bool test_rich_pin_edge_cases()
{
    RichThreadPin pin{};
    const Duration interval = ms(16);
    const TimePoint t0 = TimePoint{} + ms(6000);

    pin.note_probed(t0, 0u, true);
    CHECK(pin.pinned == 0u);
    CHECK(!pin.seen_valid);
    CHECK(!pin.qualified_valid);

    pin.note_probed(t0, kRichThreadA, true);
    pin.note_probed(t0 + ms(1), 0u, true);
    CHECK(pin.pinned == kRichThreadA);
    CHECK(pin.last_qualified == t0);

    pin.note_probed(t0 + ms(5), kAmbientThread, false);
    CHECK(pin.pinned == kRichThreadA);
    pin.note_context_blocked(t0 + ms(100), interval, kAmbientThread);
    CHECK(pin.pinned == kRichThreadA);

    pin.note_probed(t0 + ms(20), kRichThreadA, true);
    const TimePoint expected_seen = t0 + ms(20);
    CHECK(pin.observe(t0 + ms(10), interval, kRichThreadA, false) == RichThreadPin::Gate::proceed);
    CHECK(pin.last_seen == expected_seen);
    CHECK(pin.held(t0 + ms(10), interval));
    CHECK(pin.observe(t0 + ms(10), interval, kAmbientThread, true) == RichThreadPin::Gate::skip);

    pin.note_probed(t0 + ms(30), kRichThreadB, true);
    CHECK(pin.pinned == kRichThreadB);
    CHECK(pin.last_seen == t0 + ms(30));
    CHECK(pin.last_qualified == t0 + ms(30));

    const TimePoint near_max = TimePoint::max() - ms(10);
    pin.note_probed(near_max, kRichThreadA, true);
    CHECK(pin.held(TimePoint::max(), interval));
    CHECK(pin.observe(TimePoint::max(), interval, kAmbientThread, true) ==
          RichThreadPin::Gate::skip);

    pin.reset();
    pin.pinned = kRichThreadA;
    pin.last_seen = t0;
    pin.seen_valid = true;
    pin.qualified_valid = false;
    CHECK(!pin.held(t0 + ms(1), interval));
    CHECK(pin.observe(t0 + ms(1), interval, kAmbientThread, true) == RichThreadPin::Gate::proceed);
    CHECK(pin.pinned == 0u);
    return true;
}

bool test_scheduler_veh_only_and_partial_task_matrix()
{
    auto sched = make_60hz_scheduler();
    const TimePoint t0 = TimePoint{} + ms(7000);

    CHECK(sched.evaluate(t0, true, false, false, true) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t0 + ms(14), true, false, false, true) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t0 + ms(14) + us(500), true, true, true, true) ==
          ScriptTickDecision::dispatch_rich);
    CHECK(!sched.deferring);
    CHECK(sched.first_deferred_at == TimePoint{});
    (void)sched.commit_dispatch(t0 + ms(14) + us(500));

    const TimePoint t1 = t0 + ms(40);
    CHECK(sched.evaluate(t1, true, false, false, true) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t1 + ms(14), true, false, false, true) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t1 + ms(15), true, false, false, true) ==
          ScriptTickDecision::dispatch_ped_only);
    CHECK(!sched.deferring);
    CHECK(sched.first_deferred_at == TimePoint{});
    (void)sched.commit_dispatch(t1 + ms(15));

    const TimePoint t2 = t1 + ms(40);
    CHECK(sched.evaluate(t2, true, true, true, false) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t2 + ms(14), true, false, false, true) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t2 + ms(15), true, false, false, true) ==
          ScriptTickDecision::dispatch_ped_only);
    (void)sched.commit_dispatch(t2 + ms(15));

    const TimePoint t3 = t2 + ms(40);
    CHECK(sched.evaluate(t3, true, false, true, false) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t3 + ms(15), true, false, true, false) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t3 + ms(79), true, false, true, false) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t3 + ms(80), true, false, true, false) ==
          ScriptTickDecision::dispatch_fallback);
    (void)sched.commit_dispatch(t3 + ms(80));

    const TimePoint t4 = t3 + ms(120);
    CHECK(sched.evaluate(t4, true, false, true, true) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t4 + ms(15), true, false, true, true) ==
          ScriptTickDecision::dispatch_ped_only);
    (void)sched.commit_dispatch(t4 + ms(15));

    const TimePoint t5 = t4 + ms(40);
    CHECK(sched.evaluate(t5, true, true, true, true) == ScriptTickDecision::dispatch_rich);
    sched.rich_pin.note_probed(t5, kRichThreadA, true);
    (void)sched.commit_dispatch(t5);
    CHECK(sched.rich_pin.pinned == kRichThreadA);

    const TimePoint t6 = t5 + ms(20);
    CHECK(sched.rich_pin.observe(t6, sched.tick_interval, kRichThreadA, true) ==
          RichThreadPin::Gate::proceed);
    const auto degraded = sched.evaluate(t6, true, true, true, false);
    CHECK(degraded == ScriptTickDecision::defer);
    sched.rich_pin.note_probed(t6, kRichThreadA, degraded == ScriptTickDecision::dispatch_rich);
    CHECK(sched.rich_pin.pinned == 0u);

    sched.reset(ms(16));
    const TimePoint t7 = t6 + ms(40);
    CHECK(sched.evaluate(t7, true, true, true) == ScriptTickDecision::dispatch_rich);
    (void)sched.commit_dispatch(t7);
    CHECK(sched.evaluate(t7 + ms(20), true, false, true) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t7 + ms(35), true, false, true) == ScriptTickDecision::defer);
    CHECK(sched.evaluate(t7 + ms(100), true, false, true) == ScriptTickDecision::dispatch_fallback);
    return true;
}

bool test_scheduler_threshold_and_counter_edge_cases()
{
    CHECK(!is_dispatch_decision(ScriptTickDecision::not_due));
    CHECK(!is_dispatch_decision(ScriptTickDecision::defer));
    CHECK(is_dispatch_decision(ScriptTickDecision::dispatch_rich));
    CHECK(is_dispatch_decision(ScriptTickDecision::dispatch_ped_only));
    CHECK(is_dispatch_decision(ScriptTickDecision::dispatch_fallback));

    for (uint32_t limit : {0u, 1u}) {
        auto sched = make_60hz_scheduler();
        sched.fallback_max_deferred_calls = limit;
        const TimePoint t0 = TimePoint{} + ms(8000);
        CHECK(sched.evaluate(t0, true, false, false, false) ==
              ScriptTickDecision::dispatch_fallback);
        CHECK(!sched.deferring);
        CHECK(sched.deferred_calls == 0u);
        CHECK(sched.first_deferred_at == TimePoint{});
    }

    {
        auto sched = make_60hz_scheduler();
        sched.ped_only_defer_wait = Duration::zero();
        const TimePoint t0 = TimePoint{} + ms(8100);
        CHECK(sched.evaluate(t0, true, true, false, false) ==
              ScriptTickDecision::dispatch_ped_only);
        CHECK(!sched.deferring);
        CHECK(sched.deferred_calls == 0u);
    }

    {
        auto sched = make_60hz_scheduler();
        sched.fallback_defer_wait = ms(-5);
        const TimePoint t0 = TimePoint{} + ms(8200);
        CHECK(sched.evaluate(t0, true, false, false, false) ==
              ScriptTickDecision::dispatch_fallback);
        CHECK(!sched.deferring);
        CHECK(sched.deferred_calls == 0u);
    }

    {
        auto sched = make_60hz_scheduler();
        const TimePoint t0 = TimePoint{} + ms(8300);
        sched.fallback_max_deferred_calls = std::numeric_limits<uint32_t>::max();
        CHECK(sched.evaluate(t0, true, false, false, false) == ScriptTickDecision::defer);
        sched.deferred_calls = std::numeric_limits<uint32_t>::max() - 1u;
        CHECK(sched.evaluate(t0 + us(10), true, false, false, false) ==
              ScriptTickDecision::dispatch_fallback);
        CHECK(!sched.deferring);
        CHECK(sched.deferred_calls == 0u);
    }

    {
        auto sched = make_60hz_scheduler();
        const TimePoint t0 = TimePoint{} + ms(8400);
        CHECK(sched.evaluate(t0, true, false, false, false) == ScriptTickDecision::defer);
        sched.next_tick = t0 - ms(10);
        CHECK(sched.evaluate(t0 - ms(5), true, true, false, false) == ScriptTickDecision::defer);
        CHECK(sched.deferring);
        CHECK(sched.deferred_calls == 2u);
    }
    return true;
}

bool test_scheduler_commit_and_reset_invariants()
{
    {
        auto sched = make_60hz_scheduler();
        const TimePoint t0 = TimePoint{} + ms(9000);
        const double dt = sched.commit_dispatch(t0);
        CHECK(dt == 0.001);
        CHECK(sched.initialized_clock);
        CHECK(sched.last_tick == t0);
        CHECK(sched.next_tick == t0 + sched.tick_interval);
        CHECK(sched.evaluate(t0 + ms(1), true, true, true, true) == ScriptTickDecision::not_due);
        CHECK(sched.evaluate(t0 + sched.tick_interval, true, true, true, true) ==
              ScriptTickDecision::dispatch_rich);
    }

    {
        auto sched = make_60hz_scheduler();
        const TimePoint t0 = TimePoint{} + ms(9100);
        (void)sched.commit_dispatch(t0);
        CHECK(sched.commit_dispatch(t0 - ms(50)) == 0.001);
        CHECK(sched.commit_dispatch(t0 + ms(10000)) == 0.25);
    }

    {
        auto sched = make_60hz_scheduler();
        sched.ped_only_defer_wait = ms(22);
        sched.fallback_defer_wait = ms(95);
        sched.fallback_max_deferred_calls = 128u;
        const TimePoint t0 = TimePoint{} + ms(9200);
        CHECK(sched.evaluate(t0, true, false, false, false) == ScriptTickDecision::defer);
        sched.rich_pin.note_probed(t0, kRichThreadA, true);

        sched.reset(ms(-25));
        CHECK(sched.tick_interval == Duration::zero());
        CHECK(!sched.initialized_clock);
        CHECK(!sched.deferring);
        CHECK(sched.deferred_calls == 0u);
        CHECK(sched.last_tick == TimePoint{});
        CHECK(sched.next_tick == TimePoint{});
        CHECK(sched.first_deferred_at == TimePoint{});
        CHECK(sched.rich_pin.pinned == 0u);
        CHECK(sched.ped_only_defer_wait == ms(22));
        CHECK(sched.fallback_defer_wait == ms(95));
        CHECK(sched.fallback_max_deferred_calls == 128u);
    }

    {
        auto sched = make_60hz_scheduler();
        const TimePoint t0 = TimePoint{} + ms(9300);
        sched.tick_interval = ms(-100);
        (void)sched.commit_dispatch(t0);
        CHECK(sched.next_tick == t0);

        sched.tick_interval = Duration::max();
        (void)sched.commit_dispatch(t0);
        CHECK(sched.next_tick == TimePoint::max());
    }
    return true;
}

bool test_profile_schema_filename_helpers()
{
    CHECK(is_profile_schema_filename("schema.json"));
    CHECK(is_profile_schema_filename("SCHEMA.JSON"));
    CHECK(is_profile_schema_filename("profiles/Schema.Json"));
    CHECK(is_profile_schema_filename("profile.schema.json"));
    CHECK(is_profile_schema_filename("vise.profile.SCHEMA.JSON"));
    CHECK(is_profile_schema_filename("natives.schema.json"));

    CHECK(!is_profile_schema_filename("1.0.2.1.json"));
    CHECK(!is_profile_schema_filename("myschema.json"));
    CHECK(!is_profile_schema_filename("natives.1.0.2.1.json"));
    CHECK(!is_profile_schema_filename("schema.txt"));

    CHECK(is_native_map_filename("natives.1.0.2.1.json"));
    CHECK(is_native_map_filename("NATIVES.example.JSON"));
    CHECK(!is_native_map_filename("1.0.2.1.json"));

    CHECK(is_json_schema_document(kJsonSchemaDoc));
    CHECK(!is_json_schema_document(kValidProfileJson));
    CHECK(!is_json_schema_document("not valid json"));
    return true;
}

bool test_profile_directory_skips_schemas_without_warnings()
{
    ScopedTempDir temp_dir;
    CHECK(temp_dir.create("vise-profile-dir-test"));

    CHECK(write_text_file(temp_dir.path() / "schema.json", kJsonSchemaDoc));
    CHECK(write_text_file(temp_dir.path() / "Profile.Schema.JSON", kJsonSchemaDoc));
    CHECK(write_text_file(temp_dir.path() / "custom_meta_def.json", kJsonSchemaDoc));
    CHECK(write_text_file(temp_dir.path() / "1.0.2.1.json", kValidProfileJson));
    CHECK(write_text_file(temp_dir.path() / "natives.1.0.2.1.json", kNativeMapDoc));
    CHECK(write_text_file(temp_dir.path() / "README.txt", "ignored"));

    const ProfileDirectoryLoadResult loaded = load_profiles_from_directory(temp_dir.path());
    CHECK(loaded.directory_available);
    CHECK(loaded.profiles.size() == 1u);
    CHECK(loaded.profiles[0].profile.build == "1.0.2.1");
    CHECK(loaded.native_map_paths.size() == 1u);
    CHECK(loaded.skipped_schema_paths.size() == 3u);
    CHECK(loaded.failures.empty());

    CHECK(write_text_file(temp_dir.path() / "broken.json", "{\"schema\": \"vise.profile.v1\", \"bad\": 1}"));
    const ProfileDirectoryLoadResult with_broken = load_profiles_from_directory(temp_dir.path());
    CHECK(with_broken.directory_available);
    CHECK(with_broken.profiles.size() == 1u);
    CHECK(with_broken.skipped_schema_paths.size() == 3u);
    CHECK(with_broken.failures.size() == 1u);
    CHECK(with_broken.failures[0].path.filename() == "broken.json");

    const ProfileDirectoryLoadResult missing =
        load_profiles_from_directory(temp_dir.path() / "does-not-exist");
    CHECK(!missing.directory_available);
    CHECK(missing.profiles.empty());
    CHECK(missing.failures.empty());

    return true;
}

bool test_repo_profiles_directory_clean()
{
    const auto profiles_path = std::filesystem::path(repo_profiles_dir);
    const ProfileDirectoryLoadResult loaded = load_profiles_from_directory(profiles_path);
    CHECK(loaded.directory_available);
    CHECK(!loaded.profiles.empty());
    CHECK(!loaded.native_map_paths.empty());
    CHECK(!loaded.skipped_schema_paths.empty());
    CHECK(loaded.failures.empty());
    return true;
}

}  

int main()
{
    struct TestCase {
        const char* name;
        bool (*fn)();
    };

    const TestCase cases[] = {
        {"core_runtime_c11_header", []() { return vise_core_runtime_c11_header_check() == 1; }},
        {"scheduler_60fps", test_scheduler_60fps},
        {"scheduler_20fps", test_scheduler_20fps},
        {"scheduler_5fps", test_scheduler_5fps},
        {"scheduler_ped_only_deferral", test_scheduler_ped_only_deferral},
        {"scheduler_veh_task_preference", test_scheduler_veh_task_preference},
        {"scheduler_main_menu_time_fallback", test_scheduler_main_menu_time_fallback},
        {"scheduler_main_menu_call_count_fallback", test_scheduler_main_menu_call_count_fallback},
        {"scheduler_non_running_vm_never_rich", test_scheduler_non_running_vm_never_rich},
        {"rich_pin_skips_non_pinned_and_dispatches_pinned",
         test_rich_pin_skips_non_pinned_and_dispatches_pinned},
        {"rich_pin_fallback_reacquires", test_rich_pin_fallback_reacquires},
        {"rich_pin_clears_when_no_longer_rich_or_context_fails",
         test_rich_pin_clears_when_no_longer_rich_or_context_fails},
        {"rich_pin_reset_clears", test_rich_pin_reset_clears},
        {"rich_pin_fallback_window_bounds", test_rich_pin_fallback_window_bounds},
        {"rich_pin_edge_cases", test_rich_pin_edge_cases},
        {"scheduler_veh_only_and_partial_task_matrix",
         test_scheduler_veh_only_and_partial_task_matrix},
        {"scheduler_threshold_and_counter_edge_cases",
         test_scheduler_threshold_and_counter_edge_cases},
        {"scheduler_commit_and_reset_invariants", test_scheduler_commit_and_reset_invariants},
        {"profile_schema_filename_helpers", test_profile_schema_filename_helpers},
        {"profile_directory_skips_schemas_without_warnings",
         test_profile_directory_skips_schemas_without_warnings},
        {"repo_profiles_directory_clean", test_repo_profiles_directory_clean},
    };

    int failed = 0;
    for (const auto& tc : cases) {
        if (!tc.fn()) {
            std::fprintf(stderr, "[FAIL] %s\n", tc.name);
            ++failed;
        }
    }

    if (failed != 0) {
        std::fprintf(stderr, "vise_core_reliability_tests: %d test(s) failed\n", failed);
        return 1;
    }

    std::printf("vise_core_reliability_tests: all %zu tests passed\n",
                sizeof(cases) / sizeof(cases[0]));
    return 0;
}
