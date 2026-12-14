#include <vise/fiber_scheduler.hpp>

#include <array>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <limits>
#include <vector>

namespace {

using vise::core::FiberScheduler;

#define CHECK(...)                                                                \
    do {                                                                          \
        if (!(__VA_ARGS__)) {                                                     \
            std::fprintf(stderr, "%s:%d: %s\n", __func__, __LINE__, #__VA_ARGS__); \
            return false;                                                         \
        }                                                                         \
    } while (false)

#if defined(_WIN32) || defined(__linux__)

struct TraceContext {
    std::vector<int>* trace = nullptr;
    int fiber_tag = 0;
    int final_stack_checksum = 0;
    bool yield_ok = true;
};

void timed_loop_fiber(void* user)
{
    auto* ctx = static_cast<TraceContext*>(user);
    int acc = ctx->fiber_tag * 100;
    std::array<int, 4> local_vals{3, 5, 7, 11};

    ctx->trace->push_back(ctx->fiber_tag * 10 + 1);
    acc += local_vals[0];
    if (FiberScheduler::yield_ms(0.0) != VISE_OK) {
        ctx->yield_ok = false;
        return;
    }

    ctx->trace->push_back(ctx->fiber_tag * 10 + 2);
    acc += local_vals[1];
    if (FiberScheduler::yield_ms(250.0) != VISE_OK) {
        ctx->yield_ok = false;
        return;
    }

    ctx->trace->push_back(ctx->fiber_tag * 10 + 3);
    acc += local_vals[2];
    if (FiberScheduler::yield_ms(0.0) != VISE_OK) {
        ctx->yield_ok = false;
        return;
    }

    ctx->trace->push_back(ctx->fiber_tag * 10 + 4);
    acc += local_vals[3];
    ctx->final_stack_checksum = acc;
}

void zero_yield_loop_fiber(void* user)
{
    auto* ctx = static_cast<TraceContext*>(user);
    int local_counter = 10;

    for (int step = 1; step <= 4; ++step) {
        ctx->trace->push_back(ctx->fiber_tag * 10 + step);
        local_counter += step;
        if (step < 4) {
            if (FiberScheduler::yield_ms(0.0) != VISE_OK) {
                ctx->yield_ok = false;
                return;
            }
        }
    }
    ctx->final_stack_checksum = local_counter;
}

bool test_multi_step_fibers_and_timed_wakeups()
{
    FiberScheduler scheduler;
    CHECK(scheduler.active_count() == 0u);

    std::vector<int> trace;
    TraceContext ctx_a{&trace, 1, 0, true};
    TraceContext ctx_b{&trace, 2, 0, true};

    vise_handle_t handle_a{};
    vise_handle_t handle_b{};
    CHECK(scheduler.spawn(timed_loop_fiber, &ctx_a, &handle_a) == VISE_OK);
    CHECK(scheduler.spawn(zero_yield_loop_fiber, &ctx_b, &handle_b) == VISE_OK);
    CHECK(vise_handle_valid(handle_a));
    CHECK(vise_handle_valid(handle_b));
    CHECK(scheduler.active_count() == 2u);

    CHECK(scheduler.tick(0.0) == VISE_OK);
    CHECK(trace == (std::vector<int>{11, 21}));
    CHECK(scheduler.active_count() == 2u);

    CHECK(scheduler.tick(0.0) == VISE_OK);
    CHECK(trace == (std::vector<int>{11, 21, 12, 22}));
    CHECK(scheduler.active_count() == 2u);

    CHECK(scheduler.tick(0.125) == VISE_OK);
    CHECK(trace == (std::vector<int>{11, 21, 12, 22, 23}));
    CHECK(scheduler.active_count() == 2u);

    CHECK(scheduler.tick(0.0) == VISE_OK);
    CHECK(trace == (std::vector<int>{11, 21, 12, 22, 23, 24}));
    CHECK(scheduler.active_count() == 1u);

    CHECK(scheduler.tick(0.125) == VISE_OK);
    CHECK(trace == (std::vector<int>{11, 21, 12, 22, 23, 24, 13}));
    CHECK(scheduler.active_count() == 1u);

    CHECK(scheduler.tick(0.0) == VISE_OK);
    CHECK(trace == (std::vector<int>{11, 21, 12, 22, 23, 24, 13, 14}));
    CHECK(scheduler.active_count() == 0u);

    CHECK(ctx_a.yield_ok);
    CHECK(ctx_b.yield_ok);
    CHECK(ctx_a.final_stack_checksum == 100 + 3 + 5 + 7 + 11);
    CHECK(ctx_b.final_stack_checksum == 10 + 1 + 2 + 3 + 4);
    return true;
}

void oneshot_fiber(void* user)
{
    auto* runs = static_cast<int*>(user);
    ++(*runs);
}

bool test_completion_slot_reuse_and_generation()
{
    FiberScheduler scheduler;

    int runs_first = 0;
    vise_handle_t first{};
    CHECK(scheduler.spawn(oneshot_fiber, &runs_first, &first) == VISE_OK);
    CHECK(first.id == 1u);
    CHECK(first.generation == 1u);
    CHECK(scheduler.active_count() == 1u);

    CHECK(scheduler.tick(0.016) == VISE_OK);
    CHECK(runs_first == 1);
    CHECK(scheduler.active_count() == 0u);

    CHECK(scheduler.cancel(first) == VISE_ERR_NOT_FOUND);

    int runs_second = 0;
    vise_handle_t second{};
    CHECK(scheduler.spawn(oneshot_fiber, &runs_second, &second) == VISE_OK);
    CHECK(second.id == first.id);
    CHECK(second.generation == first.generation + 1u);
    CHECK(scheduler.active_count() == 1u);

    CHECK(scheduler.cancel(first) == VISE_ERR_NOT_FOUND);
    CHECK(scheduler.active_count() == 1u);

    CHECK(scheduler.tick(0.016) == VISE_OK);
    CHECK(runs_second == 1);
    CHECK(scheduler.active_count() == 0u);
    return true;
}

struct CancelTargetContext {
    int step = 0;
};

void yielding_target_fiber(void* user)
{
    auto* ctx = static_cast<CancelTargetContext*>(user);
    ctx->step = 1;
    (void)FiberScheduler::yield_ms(0.0);
    ctx->step = 2;
    (void)FiberScheduler::yield_ms(0.0);
    ctx->step = 3;
}

struct PeerCancelContext {
    FiberScheduler* scheduler = nullptr;
    vise_handle_t target{};
    vise_status_t cancel_status = VISE_ERR_INTERNAL;
    int runs = 0;
};

void peer_canceler_fiber(void* user)
{
    auto* ctx = static_cast<PeerCancelContext*>(user);
    ctx->runs = 1;
    (void)FiberScheduler::yield_ms(0.0);
    ctx->runs = 2;
    ctx->cancel_status = ctx->scheduler->cancel(ctx->target);
}

struct SelfCancelContext {
    FiberScheduler* scheduler = nullptr;
    vise_handle_t self{};
    vise_status_t first_cancel_status = VISE_ERR_INTERNAL;
    vise_status_t second_cancel_status = VISE_ERR_INTERNAL;
    int step = 0;
};

void self_canceling_fiber(void* user)
{
    auto* ctx = static_cast<SelfCancelContext*>(user);
    ctx->step = 1;
    ctx->first_cancel_status = ctx->scheduler->cancel(ctx->self);
    ctx->second_cancel_status = ctx->scheduler->cancel(ctx->self);
    (void)FiberScheduler::yield_ms(0.0);
    ctx->step = 2;
}

bool test_mid_flight_cancel_other_and_self()
{
    FiberScheduler scheduler;

    CancelTargetContext host_target{};
    vise_handle_t h_host_target{};
    CHECK(scheduler.spawn(yielding_target_fiber, &host_target, &h_host_target) == VISE_OK);
    CHECK(scheduler.tick(0.0) == VISE_OK);
    CHECK(host_target.step == 1);
    CHECK(scheduler.active_count() == 1u);

    CHECK(scheduler.cancel(h_host_target) == VISE_OK);
    CHECK(scheduler.active_count() == 0u);
    CHECK(scheduler.cancel(h_host_target) == VISE_ERR_NOT_FOUND);

    CHECK(scheduler.tick(1.0) == VISE_OK);
    CHECK(host_target.step == 1);

    CancelTargetContext peer_target{};
    PeerCancelContext peer_canceler{&scheduler, {}, VISE_ERR_INTERNAL, 0};

    vise_handle_t h_canceler{};
    vise_handle_t h_peer_target{};
    CHECK(scheduler.spawn(peer_canceler_fiber, &peer_canceler, &h_canceler) == VISE_OK);
    CHECK(scheduler.spawn(yielding_target_fiber, &peer_target, &h_peer_target) == VISE_OK);
    peer_canceler.target = h_peer_target;

    CHECK(scheduler.tick(0.0) == VISE_OK);
    CHECK(peer_canceler.runs == 1);
    CHECK(peer_target.step == 1);
    CHECK(scheduler.active_count() == 2u);

    CHECK(scheduler.tick(0.0) == VISE_OK);
    CHECK(peer_canceler.runs == 2);
    CHECK(peer_canceler.cancel_status == VISE_OK);
    CHECK(peer_target.step == 1);
    CHECK(scheduler.active_count() == 0u);
    CHECK(scheduler.cancel(h_peer_target) == VISE_ERR_NOT_FOUND);

    CHECK(scheduler.tick(1.0) == VISE_OK);
    CHECK(peer_target.step == 1);

    SelfCancelContext self_ctx{&scheduler, {}, VISE_ERR_INTERNAL, VISE_ERR_INTERNAL, 0};
    CHECK(scheduler.spawn(self_canceling_fiber, &self_ctx, &self_ctx.self) == VISE_OK);
    CHECK(scheduler.active_count() == 1u);

    CHECK(scheduler.tick(0.0) == VISE_OK);
    CHECK(self_ctx.step == 1);
    CHECK(self_ctx.first_cancel_status == VISE_OK);
    CHECK(self_ctx.second_cancel_status == VISE_ERR_NOT_FOUND);
    CHECK(scheduler.active_count() == 0u);
    CHECK(scheduler.cancel(self_ctx.self) == VISE_ERR_NOT_FOUND);

    CHECK(scheduler.tick(1.0) == VISE_OK);
    CHECK(self_ctx.step == 1);
    return true;
}

struct InFiberValidationContext {
    FiberScheduler* scheduler = nullptr;
    vise_status_t neg_status = VISE_OK;
    vise_status_t over_max_status = VISE_OK;
    vise_status_t nan_status = VISE_OK;
    vise_status_t inf_status = VISE_OK;
    vise_status_t reentrant_tick_status = VISE_OK;
    vise_status_t max_wait_status = VISE_ERR_INTERNAL;
    int stage = 0;
};

void validation_probe_fiber(void* user)
{
    auto* ctx = static_cast<InFiberValidationContext*>(user);
    ctx->stage = 1;

    ctx->neg_status = FiberScheduler::yield_ms(-0.5);
    ctx->over_max_status = FiberScheduler::yield_ms(FiberScheduler::max_wait_ms + 1.0);
    ctx->nan_status = FiberScheduler::yield_ms(std::numeric_limits<double>::quiet_NaN());
    ctx->inf_status = FiberScheduler::yield_ms(std::numeric_limits<double>::infinity());
    ctx->reentrant_tick_status = ctx->scheduler->tick(0.016);

    ctx->max_wait_status = FiberScheduler::yield_ms(FiberScheduler::max_wait_ms);
    ctx->stage = 2;
}

void sleeper_fiber(void* user)
{
    auto* runs = static_cast<int*>(user);
    ++(*runs);
    (void)FiberScheduler::yield_ms(1000.0);
    ++(*runs);
}

bool test_validation_and_capacity()
{
    CHECK(FiberScheduler::yield_ms(0.0) == VISE_ERR_UNAVAILABLE);
    CHECK(FiberScheduler::yield_ms(100.0) == VISE_ERR_UNAVAILABLE);
    CHECK(FiberScheduler::yield_ms(-1.0) == VISE_ERR_UNAVAILABLE);

    FiberScheduler scheduler;

    CHECK(scheduler.spawn(oneshot_fiber, nullptr, nullptr) == VISE_ERR_INVALID_ARG);
    vise_handle_t bad_handle{99u, 77u};
    CHECK(scheduler.spawn(nullptr, nullptr, &bad_handle) == VISE_ERR_INVALID_ARG);
    CHECK(bad_handle.id == 0u);
    CHECK(bad_handle.generation == 0u);

    CHECK(scheduler.cancel(vise_handle_t{0u, 0u}) == VISE_ERR_NOT_FOUND);
    CHECK(scheduler.cancel(vise_handle_t{1u, 1u}) == VISE_ERR_NOT_FOUND);
    CHECK(scheduler.cancel(vise_handle_t{999u, 1u}) == VISE_ERR_NOT_FOUND);

    CHECK(scheduler.tick(-0.001) == VISE_ERR_INVALID_ARG);
    CHECK(scheduler.tick(-10.0) == VISE_ERR_INVALID_ARG);
    CHECK(scheduler.tick(std::numeric_limits<double>::quiet_NaN()) == VISE_ERR_INVALID_ARG);
    CHECK(scheduler.tick(std::numeric_limits<double>::infinity()) == VISE_ERR_INVALID_ARG);
    CHECK(scheduler.tick(-std::numeric_limits<double>::infinity()) == VISE_ERR_INVALID_ARG);

    InFiberValidationContext probe{&scheduler};
    vise_handle_t h_probe{};
    CHECK(scheduler.spawn(validation_probe_fiber, &probe, &h_probe) == VISE_OK);

    CHECK(scheduler.tick(0.0) == VISE_OK);
    CHECK(probe.stage == 1);
    CHECK(probe.neg_status == VISE_ERR_INVALID_ARG);
    CHECK(probe.over_max_status == VISE_ERR_INVALID_ARG);
    CHECK(probe.nan_status == VISE_ERR_INVALID_ARG);
    CHECK(probe.inf_status == VISE_ERR_INVALID_ARG);
    CHECK(probe.reentrant_tick_status == VISE_ERR_UNAVAILABLE);
    CHECK(scheduler.active_count() == 1u);

    CHECK(scheduler.tick(59.875) == VISE_OK);
    CHECK(probe.stage == 1);
    CHECK(scheduler.tick(0.125) == VISE_OK);
    CHECK(probe.stage == 2);
    CHECK(probe.max_wait_status == VISE_OK);
    CHECK(scheduler.active_count() == 0u);

    std::array<int, FiberScheduler::max_fibers> run_counts{};
    std::array<vise_handle_t, FiberScheduler::max_fibers> handles{};
    for (std::size_t i = 0; i < FiberScheduler::max_fibers; ++i) {
        CHECK(scheduler.spawn(sleeper_fiber, &run_counts[i], &handles[i]) == VISE_OK);
        CHECK(vise_handle_valid(handles[i]));
    }
    CHECK(scheduler.active_count() == FiberScheduler::max_fibers);

    vise_handle_t overflow{55u, 66u};
    CHECK(scheduler.spawn(sleeper_fiber, &run_counts[0], &overflow) == VISE_ERR_OUT_OF_MEMORY);
    CHECK(overflow.id == 0u);
    CHECK(overflow.generation == 0u);
    CHECK(scheduler.active_count() == FiberScheduler::max_fibers);

    CHECK(scheduler.tick(0.0) == VISE_OK);
    for (std::size_t i = 0; i < FiberScheduler::max_fibers; ++i)
        CHECK(run_counts[i] == 1);

    scheduler.clear();
    CHECK(scheduler.active_count() == 0u);
    for (std::size_t i = 0; i < FiberScheduler::max_fibers; ++i)
        CHECK(scheduler.cancel(handles[i]) == VISE_ERR_NOT_FOUND);

    vise_handle_t reused{};
    int reused_runs = 0;
    CHECK(scheduler.spawn(oneshot_fiber, &reused_runs, &reused) == VISE_OK);
    CHECK(reused.id == handles[0].id);
    CHECK(reused.generation == handles[0].generation + 1u);
    CHECK(scheduler.tick(0.0) == VISE_OK);
    CHECK(reused_runs == 1);
    CHECK(scheduler.active_count() == 0u);
    return true;
}

bool test_preexisting_host_fiber_preserved()
{
    FiberScheduler outer;
    int outer_runs = 0;
    vise_handle_t h_outer{};
    CHECK(outer.spawn(sleeper_fiber, &outer_runs, &h_outer) == VISE_OK);
    CHECK(outer.tick(0.0) == VISE_OK);
    CHECK(outer_runs == 1);

    {
        FiberScheduler inner;
        int inner_runs = 0;
        vise_handle_t h_inner{};
        CHECK(inner.spawn(oneshot_fiber, &inner_runs, &h_inner) == VISE_OK);
        CHECK(inner.tick(0.0) == VISE_OK);
        CHECK(inner_runs == 1);
    }

    CHECK(outer.tick(1.0) == VISE_OK);
    CHECK(outer_runs == 2);
    CHECK(outer.active_count() == 0u);
    return true;
}

#else

void stub_fiber(void*)
{
}

bool test_unsupported_platform_stub()
{
    FiberScheduler scheduler;
    CHECK(scheduler.active_count() == 0u);

    CHECK(scheduler.spawn(stub_fiber, nullptr, nullptr) == VISE_ERR_INVALID_ARG);
    vise_handle_t handle{12u, 34u};
    CHECK(scheduler.spawn(nullptr, nullptr, &handle) == VISE_ERR_INVALID_ARG);
    CHECK(handle.id == 0u);
    CHECK(handle.generation == 0u);

    handle = vise_handle_t{12u, 34u};
    CHECK(scheduler.spawn(stub_fiber, nullptr, &handle) == VISE_ERR_NOT_SUPPORTED);
    CHECK(handle.id == 0u);
    CHECK(handle.generation == 0u);

    CHECK(scheduler.cancel(vise_handle_t{1u, 1u}) == VISE_ERR_NOT_SUPPORTED);
    CHECK(scheduler.tick(0.016) == VISE_ERR_NOT_SUPPORTED);
    CHECK(FiberScheduler::yield_ms(0.0) == VISE_ERR_NOT_SUPPORTED);
    scheduler.clear();
    CHECK(scheduler.active_count() == 0u);
    return true;
}

#endif

}  

int main()
{
#if defined(_WIN32) || defined(__linux__)
    if (!test_multi_step_fibers_and_timed_wakeups())
        return 1;
    if (!test_completion_slot_reuse_and_generation())
        return 1;
    if (!test_mid_flight_cancel_other_and_self())
        return 1;
    if (!test_validation_and_capacity())
        return 1;
    if (!test_preexisting_host_fiber_preserved())
        return 1;
#else
    if (!test_unsupported_platform_stub())
        return 1;
#endif

    std::puts("VISE fiber scheduler tests passed");
    return 0;
}
