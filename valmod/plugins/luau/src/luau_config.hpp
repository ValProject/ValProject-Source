#pragma once

#include <cstddef>
#include <filesystem>
#include <optional>
#include <string_view>

namespace vise::luau {

inline constexpr std::size_t default_max_scripts = 8u;
inline constexpr std::size_t min_max_scripts = 1u;
inline constexpr std::size_t upper_max_scripts = 64u;

inline constexpr std::size_t default_max_source_bytes = 64u * 1024u;
inline constexpr std::size_t min_max_source_bytes = 4u * 1024u;
inline constexpr std::size_t upper_max_source_bytes = 1024u * 1024u;

inline constexpr std::size_t default_max_storage_bytes = 64u * 1024u;
inline constexpr std::size_t min_max_storage_bytes = 4u * 1024u;
inline constexpr std::size_t upper_max_storage_bytes = 1024u * 1024u;

inline constexpr std::size_t max_module_name_bytes = 128u;
inline constexpr std::size_t max_module_segment_bytes = 64u;
inline constexpr std::size_t max_module_depth = 4u;
inline constexpr std::size_t max_require_depth = 16u;

struct LuauLimits {
    std::size_t max_scripts = default_max_scripts;
    std::size_t max_source_bytes = default_max_source_bytes;
    std::size_t max_storage_bytes = default_max_storage_bytes;

    bool operator==(const LuauLimits&) const = default;
};

LuauLimits clamp_luau_limits(LuauLimits limits) noexcept;

LuauLimits parse_luau_limits_from_ini(std::string_view ini_text) noexcept;

LuauLimits load_luau_limits_for_scripts_dir(const std::filesystem::path& scripts_dir) noexcept;

std::optional<std::filesystem::path> resolve_module_path(
    const std::filesystem::path& scripts_dir, std::string_view module_name) noexcept;

}  
