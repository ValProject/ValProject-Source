#pragma once

#include <array>
#include <cstddef>
#include <cstdint>
#include <optional>

namespace vise::core {

struct ProgramTaskCacheEntry {
    uintptr_t program = 0u;
    uint32_t range_count = 0u;
    uint8_t flags = 0u;
};

template <std::size_t Capacity = 256u>
struct ProgramTaskFlagsCache {
    static_assert(Capacity > 0u, "ProgramTaskFlagsCache capacity must be non-zero");

    std::array<ProgramTaskCacheEntry, Capacity> entries{};
    std::size_t cursor = 0u;

    void clear() noexcept
    {
        entries.fill(ProgramTaskCacheEntry{});
        cursor = 0u;
    }

    template <typename ScanFn>
    uint8_t lookup_or_scan(uintptr_t prog, uint32_t range_count, ScanFn&& scan)
        noexcept(noexcept(scan(prog, range_count)))
    {
        if (prog == 0u || range_count == 0u)
            return 0u;

        for (const auto& entry : entries) {
            if (entry.program == prog && entry.range_count == range_count)
                return entry.flags;
        }

        const std::optional<uint8_t> scanned = scan(prog, range_count);
        if (!scanned.has_value())
            return 0u;

        for (auto& entry : entries) {
            if (entry.program == prog) {
                entry.range_count = range_count;
                entry.flags = *scanned;
                return *scanned;
            }
        }

        entries[cursor] = ProgramTaskCacheEntry{prog, range_count, *scanned};
        cursor = (cursor + 1u) % entries.size();
        return *scanned;
    }
};

}  
