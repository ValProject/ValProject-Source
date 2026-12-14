#pragma once


#include <array>
#include <cstddef>
#include <cstdint>
#include <optional>
#include <span>
#include <string>
#include <string_view>
#include <vector>

namespace vise::core {

struct LocatorRef {
    uint32_t rel32 = 0u;
    std::string to{};  
};

struct LocatorStep {
    std::string name{};
    std::string scan{};
    std::array<LocatorRef, 2> refs{};
    std::string from{};
    uint32_t rel32 = 0u;
    uint32_t offset = 0u;
    std::string expect{};
};

struct CodeRange {
    uint32_t rva = 0u;
    uint32_t size = 0u;
};

struct LocatorImage {
    std::span<const std::byte> image;
    std::span<const CodeRange> code;
};

inline constexpr std::size_t locator_max_steps = 32u;
inline constexpr std::size_t locator_max_matches = 64u;

struct LocatedAddress {
    std::string_view name;
    uint32_t rva = 0u;
};

struct LocatorResult {
    bool ok = false;
    std::vector<LocatedAddress> found;  
    std::string error;                  

    std::optional<uint32_t> rva(std::string_view name) const noexcept;
};

std::string check_locator(std::span<const LocatorStep> steps);

LocatorResult locate_code(std::span<const LocatorStep> steps, const LocatorImage& image);

std::vector<CodeRange> executable_code_ranges(std::span<const std::byte> headers,
                                              uint32_t image_size);

}  
