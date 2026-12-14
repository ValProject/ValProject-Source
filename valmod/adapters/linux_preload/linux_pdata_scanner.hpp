#pragma once

#include <cstddef>
#include <cstdint>
#include <optional>
#include <span>
#include <vector>

namespace vise::linux_preload {

inline constexpr uint16_t pe_dos_signature = 0x5A4Du;
inline constexpr uint32_t pe_nt_signature = 0x00004550u;
inline constexpr uint16_t pe_optional_hdr64_magic = 0x020Bu;
inline constexpr uint32_t pe_directory_entry_exception = 3u;

struct PeRuntimeFunction {
    uint32_t begin_address = 0;
    uint32_t end_address = 0;
    uint32_t unwind_data = 0;
};

static_assert(sizeof(PeRuntimeFunction) == 12u);

struct PdataDirectoryInfo {
    uint32_t exception_rva = 0;
    uint32_t exception_size = 0;
    uint32_t image_size = 0;
};

struct DiscoveredNative {
    uint64_t hash = 0;
    uint32_t rva = 0;
};

std::optional<PdataDirectoryInfo> parse_pe64_pdata_directory(
    std::span<const uint8_t> image_bytes) noexcept;

bool extract_gta6_native_hash_from_stub(const uint8_t* entry,
                                        const uint8_t* image_begin,
                                        const uint8_t* image_end,
                                        uint64_t expected_hash,
                                        uint64_t& out_hash) noexcept;

bool extract_gta6_native_hash_from_stub(std::span<const uint8_t> image_bytes,
                                        uint32_t entry_rva,
                                        uint64_t expected_hash,
                                        uint64_t& out_hash) noexcept;

std::vector<DiscoveredNative> scan_pdata_natives(std::span<const uint8_t> image_bytes);

}  
