#pragma once

#include <vise/process_scanner.hpp>
#include <vise/profile.hpp>

#include <cstddef>
#include <cstdint>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

namespace vise::linux_preload {

struct ProcMapEntry {
    uint64_t start = 0;
    uint64_t end = 0;
    bool readable = false;
    bool writable = false;
    bool executable = false;
    bool is_private = false;
    uint64_t offset = 0;
    uint32_t dev_major = 0;
    uint32_t dev_minor = 0;
    uint64_t inode = 0;
    std::string pathname;

    uint64_t size() const noexcept
    {
        return (end > start) ? (end - start) : 0u;
    }

    bool is_anonymous() const noexcept
    {
        return pathname.empty();
    }

    bool contains(uint64_t address, uint64_t length = 1u) const noexcept
    {
        if (length == 0u || end <= start)
            return false;
        if (address < start || address >= end)
            return false;
        return length <= (end - address);
    }
};

using MemoryReaderFn = bool (*)(uint64_t address,
                                std::byte* out,
                                std::size_t length,
                                void* user) noexcept;

std::optional<ProcMapEntry> parse_proc_maps_line(std::string_view line);

std::vector<ProcMapEntry> parse_proc_maps(std::string_view maps_text);

bool is_range_executable(const std::vector<ProcMapEntry>& maps,
                         uint64_t address,
                         uint64_t length) noexcept;

bool has_executable_mapping_in_range(const std::vector<ProcMapEntry>& maps,
                                     uint64_t image_base,
                                     uint64_t image_size) noexcept;

std::optional<vise::core::MappedImageMatch> find_mapped_pe_in_maps(
    const std::vector<ProcMapEntry>& maps,
    const vise::core::Profile& profile,
    MemoryReaderFn reader,
    void* reader_user = nullptr) noexcept;

bool read_proc_self_maps(std::string& out_text);

std::optional<vise::core::MappedImageMatch> find_live_mapped_pe_for_profile(
    const vise::core::Profile& profile) noexcept;

}  
