#include "valproject_policy.hpp"
#include <cassert>
#include <cstdio>
int main() {
    using valproject::refill_needed;
    for (int b=0;b<3;++b) {
        const auto floor=valproject::cash_floor(b);
        assert(refill_needed(true,true,b,0));
        assert(refill_needed(true,true,b,floor-1));
        assert(!refill_needed(true,true,b,floor));
        assert(!refill_needed(true,true,b,floor+1));
        assert(!refill_needed(false,true,b,0));
        assert(!refill_needed(true,false,b,0));
        assert(!refill_needed(true,true,b,-1));
    }
    assert(!refill_needed(true,true,-1,0));
    assert(!refill_needed(true,true,3,0));
    assert(valproject::max_cash_balance >= valproject::cash_floor(1, true));
    assert(valproject::max_cash_balance < 2147483647LL);
    assert(valproject::cash_floor(1, true) == 1000000000LL);
    assert(valproject::cash_floor(0, true) == 20000LL);
    assert(valproject::cash_floor(2, true) == 10000000LL);
    assert(refill_needed(true, true, 1, 999999999LL, true));
    assert(!refill_needed(true, true, 1, 1000000000LL, true));
    assert(!refill_needed(true, true, 1, 1500000000LL, true));
    assert(!refill_needed(false, true, 1, 0, true));
    assert(!refill_needed(true, false, 1, 0, true));
    puts("PASS: money refill respects enablement, availability, floors and higher balances.");
}
