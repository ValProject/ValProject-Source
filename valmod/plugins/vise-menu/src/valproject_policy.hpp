#pragma once
#include <cstdint>
namespace valproject {
inline constexpr int64_t max_cash_balance = 1000000000LL;
inline constexpr int64_t cash_floor(int bucket, bool billion = false) noexcept { return bucket == 0 ? 20000LL : (bucket == 1 && billion ? max_cash_balance : 10000000LL); }
inline constexpr bool refill_needed(bool enabled, bool readable, int bucket, int64_t balance, bool billion = false) noexcept {
    return enabled && readable && bucket >= 0 && bucket < 3 && balance >= 0 && balance < cash_floor(bucket, billion);
}
}
