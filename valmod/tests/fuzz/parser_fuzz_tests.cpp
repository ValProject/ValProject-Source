
#include <vise/code_locator.hpp>
#include <vise/core_config.hpp>
#include <vise/native_registry.hpp>
#include <vise/pattern_scanner.hpp>
#include <vise/profile.hpp>

#include "menu_settings.hpp"
#include "mnk_config.hpp"
#include "saved_locations.hpp"
#include "vehicle_favorites.hpp"
#include "vfs_config.hpp"
#include "vfs_index.hpp"

#include <algorithm>
#include <array>
#include <chrono>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <filesystem>
#include <limits>
#include <span>
#include <string>
#include <string_view>
#include <vector>

namespace {

[[noreturn]] void fail_invariant(const char* target,
                                 const char* invariant,
                                 std::string_view sample)
{
    std::fprintf(stderr,
                 "[VISE-FUZZ FAIL] target=%s invariant=\"%s\" input_len=%zu prefix=\"",
                 target,
                 invariant,
                 sample.size());
    const std::size_t preview = std::min<std::size_t>(sample.size(), 96u);
    for (std::size_t i = 0u; i < preview; ++i) {
        const unsigned char c = static_cast<unsigned char>(sample[i]);
        if (c >= 0x20u && c <= 0x7Eu && c != '"' && c != '\\') {
            std::fputc(static_cast<int>(c), stderr);
        } else {
            std::fprintf(stderr, "\\x%02X", static_cast<unsigned>(c));
        }
    }
    std::fprintf(stderr, "\"\n");
    std::fflush(stderr);
    std::abort();
}

#define VISE_FUZZ_ASSERT(target, cond, sample) \
    do {                                       \
        if (!(cond)) {                         \
            fail_invariant((target), #cond, (sample)); \
        }                                      \
    } while (false)

bool contains_control_chars(std::string_view sv) noexcept
{
    for (const char ch : sv) {
        const unsigned char c = static_cast<unsigned char>(ch);
        if (c < 0x20u || c == 0x7Fu) {
            return true;
        }
    }
    return false;
}

bool has_parent_segment(std::string_view sv) noexcept
{
    std::size_t pos = 0u;
    while (pos <= sv.size()) {
        std::size_t sep = sv.find_first_of("/\\", pos);
        if (sep == std::string_view::npos) {
            sep = sv.size();
        }
        if (sv.substr(pos, sep - pos) == "..") {
            return true;
        }
        if (sep == sv.size()) {
            break;
        }
        pos = sep + 1u;
    }
    return false;
}

std::string_view as_string_view(std::span<const uint8_t> bytes) noexcept
{
    return std::string_view(reinterpret_cast<const char*>(bytes.data()), bytes.size());
}

std::span<const std::byte> as_byte_span(std::span<const uint8_t> bytes) noexcept
{
    return std::span<const std::byte>(reinterpret_cast<const std::byte*>(bytes.data()),
                                      bytes.size());
}

void fuzz_core_config(std::span<const uint8_t> bytes)
{
    const std::string_view text = as_string_view(bytes);
    const auto res = vise::core::parse_core_config(text);

    if (text.size() > 256u * 1024u) {
        VISE_FUZZ_ASSERT("core_config", !res.ok, text);
        return;
    }
    if (text.find('\0') != std::string_view::npos) {
        VISE_FUZZ_ASSERT("core_config", !res.ok, text);
        return;
    }

    if (res.ok) {
        VISE_FUZZ_ASSERT("core_config",
                         res.config.tick_hz >= 1u && res.config.tick_hz <= 240u,
                         text);
        VISE_FUZZ_ASSERT("core_config",
                         res.config.poll_interval_ms >= 5u && res.config.poll_interval_ms <= 1000u,
                         text);
        for (const std::string& dir :
             {res.config.profiles_dir, res.config.plugins_dir, res.config.scripts_dir}) {
            VISE_FUZZ_ASSERT("core_config", !dir.empty(), text);
            VISE_FUZZ_ASSERT("core_config", !contains_control_chars(dir), text);
            VISE_FUZZ_ASSERT("core_config", !has_parent_segment(dir), text);
            VISE_FUZZ_ASSERT("core_config", dir.front() != '/' && dir.front() != '\\', text);
            VISE_FUZZ_ASSERT("core_config", dir.find(':') == std::string::npos, text);
        }
    } else {
        VISE_FUZZ_ASSERT("core_config", !res.error.empty(), text);
    }
}

void fuzz_pattern_scanner(std::span<const uint8_t> bytes)
{
    const std::string_view text = as_string_view(bytes);
    const auto parsed = vise::core::parse_pattern(text);

    if (parsed.error == vise::core::PatternError::none) {
        VISE_FUZZ_ASSERT("pattern_scanner",
                         parsed.pattern.length >= 1u &&
                             parsed.pattern.length <= vise::core::max_pattern_bytes,
                         text);
        bool has_concrete = false;
        for (std::size_t i = 0u; i < parsed.pattern.length; ++i) {
            if (!parsed.pattern.bytes[i].wildcard) {
                has_concrete = true;
                break;
            }
        }
        VISE_FUZZ_ASSERT("pattern_scanner", has_concrete, text);

        const auto region = as_byte_span(bytes);
        const auto first_hit = vise::core::scan_pattern(region, parsed.pattern, 0u);
        if (first_hit.has_value()) {
            VISE_FUZZ_ASSERT("pattern_scanner",
                             *first_hit + parsed.pattern.length <= region.size(),
                             text);
            for (std::size_t i = 0u; i < parsed.pattern.length; ++i) {
                if (!parsed.pattern.bytes[i].wildcard) {
                    const uint8_t actual =
                        std::to_integer<uint8_t>(region[*first_hit + i]);
                    VISE_FUZZ_ASSERT("pattern_scanner",
                                     actual == parsed.pattern.bytes[i].value,
                                     text);
                }
            }
        }

        std::array<std::size_t, 16u> offsets{};
        const std::size_t count = vise::core::scan_all_patterns(region, parsed.pattern, offsets);
        if (first_hit.has_value()) {
            VISE_FUZZ_ASSERT("pattern_scanner", count >= 1u && offsets[0] == *first_hit, text);
        } else {
            VISE_FUZZ_ASSERT("pattern_scanner", count == 0u, text);
        }
    } else {
        VISE_FUZZ_ASSERT("pattern_scanner", parsed.pattern.length == 0u, text);
    }

    if (bytes.size() >= 4u) {
        const auto region = as_byte_span(bytes);
        const std::size_t instr_off = bytes[0] % (bytes.size() + 4u);
        const std::size_t disp_off = bytes[1] % 16u;
        const std::size_t instr_len = bytes[2] % 20u;
        const auto resolved =
            vise::core::resolve_rip_relative(region, instr_off, disp_off, instr_len);
        if (resolved.has_value()) {
            VISE_FUZZ_ASSERT("pattern_scanner", *resolved <= region.size(), text);
        }
    }
}

void fuzz_code_locator(std::span<const uint8_t> bytes)
{
    const std::string_view text = as_string_view(bytes);
    const auto raw_bytes = as_byte_span(bytes);

    const uint32_t image_size =
        bytes.size() >= 4u
            ? (static_cast<uint32_t>(bytes[0]) |
               (static_cast<uint32_t>(bytes[1]) << 8u) |
               (static_cast<uint32_t>(bytes[2]) << 16u) |
               (static_cast<uint32_t>(bytes[3]) << 24u))
            : static_cast<uint32_t>(bytes.size());
    const auto ranges = vise::core::executable_code_ranges(raw_bytes, image_size);
    for (const auto& r : ranges) {
        VISE_FUZZ_ASSERT("code_locator", r.size > 0u, text);
        VISE_FUZZ_ASSERT("code_locator",
                         static_cast<uint64_t>(r.rva) + static_cast<uint64_t>(r.size) <=
                             static_cast<uint64_t>(image_size),
                         text);
    }

    const std::size_t split = bytes.size() / 2u;
    const std::string_view scan_str = text.substr(0u, std::min<std::size_t>(split, 128u));
    const std::string_view expect_str =
        text.substr(split, std::min<std::size_t>(bytes.size() - split, 64u));

    std::vector<vise::core::LocatorStep> steps;
    vise::core::LocatorStep s1{};
    s1.name = "anchor";
    s1.scan = std::string(scan_str);
    if (!bytes.empty() && (bytes[0] & 1u) != 0u) {
        s1.expect = std::string(expect_str);
    }
    steps.push_back(std::move(s1));

    if (bytes.size() >= 3u) {
        vise::core::LocatorStep s2{};
        s2.name = "target";
        s2.from = "anchor";
        if ((bytes[1] & 1u) != 0u) {
            s2.rel32 = static_cast<uint32_t>(bytes[2]) + 1u;
        } else {
            s2.offset = static_cast<uint32_t>(bytes[2]) + 1u;
        }
        steps.push_back(std::move(s2));
    }

    const std::string check_err = vise::core::check_locator(steps);

    std::array<vise::core::CodeRange, 1u> code_ranges{{
        vise::core::CodeRange{0u, static_cast<uint32_t>(raw_bytes.size())},
    }};
    vise::core::LocatorImage img{};
    img.image = raw_bytes;
    img.code = code_ranges;

    const auto located = vise::core::locate_code(steps, img);
    if (!check_err.empty()) {
        VISE_FUZZ_ASSERT("code_locator", !located.ok, text);
    }
    if (located.ok) {
        VISE_FUZZ_ASSERT("code_locator", located.error.empty(), text);
        VISE_FUZZ_ASSERT("code_locator", located.found.size() == steps.size(), text);
        for (const auto& entry : located.found) {
            VISE_FUZZ_ASSERT("code_locator", entry.rva < raw_bytes.size(), text);
        }
    }
}

void fuzz_profile(std::span<const uint8_t> bytes)
{
    const std::string_view text = as_string_view(bytes);
    const auto parsed = vise::core::parse_profile_json(text);
    if (parsed.error == vise::core::ProfileError::none) {
        VISE_FUZZ_ASSERT("profile", !parsed.profile.schema.empty(), text);
        VISE_FUZZ_ASSERT("profile", !parsed.profile.build.empty(), text);
    }

    (void)vise::core::is_json_schema_document(text);

    const auto pe = vise::core::inspect_pe_header(as_byte_span(bytes));
    if (pe.has_value()) {
        VISE_FUZZ_ASSERT("profile", pe->image_size > 0u, text);
    }
}

void fuzz_native_map(std::span<const uint8_t> bytes)
{
    const std::string_view text = as_string_view(bytes);
    const auto parsed = vise::core::parse_native_map_json(text);
    if (parsed.error == vise::core::NativeMapError::none) {
        for (const auto& entry : parsed.entries) {
            VISE_FUZZ_ASSERT("native_map", entry.rva != 0u, text);
            VISE_FUZZ_ASSERT("native_map", !entry.name.empty(), text);
        }
    }
}

void fuzz_vfs_config(std::span<const uint8_t> bytes)
{
    const std::string_view text = as_string_view(bytes);
    const vise_vfs::VfsConfig cfg = vise_vfs::parse_config_text(text);

    VISE_FUZZ_ASSERT("vfs_config", cfg.max_files >= 16u && cfg.max_files <= 524288u, text);
    VISE_FUZZ_ASSERT("vfs_config", !cfg.mods_dir.empty(), text);
    VISE_FUZZ_ASSERT("vfs_config", !cfg.stream_dir.empty(), text);
    VISE_FUZZ_ASSERT("vfs_config", !contains_control_chars(cfg.mods_dir), text);
    VISE_FUZZ_ASSERT("vfs_config", !contains_control_chars(cfg.stream_dir), text);
}

void fuzz_vfs_paths(std::span<const uint8_t> bytes)
{
    const std::string_view text = as_string_view(bytes);
    std::string normalized;
    const bool ok = vise_vfs::normalize_vfs_path(text, normalized);

    if (!ok) {
        VISE_FUZZ_ASSERT("vfs_paths", normalized.empty(), text);
    } else {
        VISE_FUZZ_ASSERT("vfs_paths", !normalized.empty(), text);
        VISE_FUZZ_ASSERT("vfs_paths", !contains_control_chars(normalized), text);
        VISE_FUZZ_ASSERT("vfs_paths", normalized.find('\\') == std::string::npos, text);
        VISE_FUZZ_ASSERT("vfs_paths", normalized.find("//") == std::string::npos, text);
        VISE_FUZZ_ASSERT("vfs_paths", !has_parent_segment(normalized), text);

        const std::size_t colon = normalized.find(':');
        VISE_FUZZ_ASSERT("vfs_paths",
                         colon != std::string::npos && colon >= 1u && colon <= 64u,
                         text);
        VISE_FUZZ_ASSERT("vfs_paths",
                         normalized.find(':', colon + 1u) == std::string::npos,
                         text);
        VISE_FUZZ_ASSERT("vfs_paths",
                         colon + 2u <= normalized.size() && normalized[colon + 1u] == '/',
                         text);

        for (const char ch : normalized) {
            VISE_FUZZ_ASSERT("vfs_paths", !(ch >= 'A' && ch <= 'Z'), text);
        }

        std::string normalized_again;
        const bool ok2 = vise_vfs::normalize_vfs_path(normalized, normalized_again);
        VISE_FUZZ_ASSERT("vfs_paths", ok2 && normalized_again == normalized, text);
    }

    if (text.find('\0') == std::string_view::npos && text.size() <= 512u) {
        std::string rel_key;
        std::string mount;
        const std::filesystem::path p(text);
        const bool rok = vise_vfs::relative_disk_path_to_vfs_key(p, rel_key, &mount);
        if (rok) {
            VISE_FUZZ_ASSERT("vfs_paths", !rel_key.empty() && !mount.empty(), text);
            VISE_FUZZ_ASSERT("vfs_paths", !has_parent_segment(rel_key), text);
            VISE_FUZZ_ASSERT("vfs_paths", !contains_control_chars(rel_key), text);
        } else {
            VISE_FUZZ_ASSERT("vfs_paths", rel_key.empty(), text);
        }
    }
}

void fuzz_menu_settings(std::span<const uint8_t> bytes)
{
    const std::string_view text = as_string_view(bytes);

    vise_menu::MenuProfileData profile{};
    if (vise_menu::MenuSettingsStore::parse_json(text, profile)) {
        VISE_FUZZ_ASSERT("menu_settings",
                         profile.ui.theme >= 0 &&
                             profile.ui.theme < static_cast<int>(vise_menu::ThemeId::Count),
                         text);
        VISE_FUZZ_ASSERT("menu_settings",
                         std::isfinite(profile.ui.width) &&
                             profile.ui.width >= 0.18f && profile.ui.width <= 0.30f,
                         text);
        VISE_FUZZ_ASSERT("menu_settings",
                         std::isfinite(profile.ui.pos_x) &&
                             profile.ui.pos_x >= 0.01f && profile.ui.pos_x <= 0.75f,
                         text);
        VISE_FUZZ_ASSERT("menu_settings",
                         std::isfinite(profile.ui.pos_y) &&
                             profile.ui.pos_y >= 0.01f && profile.ui.pos_y <= 0.40f,
                         text);
        VISE_FUZZ_ASSERT("menu_settings",
                         std::isfinite(profile.prefs.fast_run_mult) &&
                             profile.prefs.fast_run_mult >= 1.0f &&
                             profile.prefs.fast_run_mult <= 3.0f,
                         text);
        VISE_FUZZ_ASSERT("menu_settings",
                         std::isfinite(profile.prefs.boost_speed) &&
                             profile.prefs.boost_speed >= 30.0f &&
                             profile.prefs.boost_speed <= 150.0f,
                         text);
        VISE_FUZZ_ASSERT("menu_settings",
                         profile.prefs.longarm_carry_limit >= 2 &&
                             profile.prefs.longarm_carry_limit <= 50,
                         text);
        VISE_FUZZ_ASSERT("menu_settings",
                         std::isfinite(profile.prefs.noclip_speed) &&
                             profile.prefs.noclip_speed >= 5.0f &&
                             profile.prefs.noclip_speed <= 150.0f,
                         text);
        VISE_FUZZ_ASSERT("menu_settings",
                         std::isfinite(profile.prefs.freecam_speed) &&
                             profile.prefs.freecam_speed >= 5.0f &&
                             profile.prefs.freecam_speed <= 150.0f,
                         text);
        VISE_FUZZ_ASSERT("menu_settings",
                         profile.bookmarks.size() <= vise_menu::kMaxCustomBookmarks,
                         text);
        for (const auto& bm : profile.bookmarks) {
            VISE_FUZZ_ASSERT("menu_settings", !bm.name.empty() && bm.name.size() <= 96u, text);
            VISE_FUZZ_ASSERT("menu_settings", !contains_control_chars(bm.name), text);
        }
    }

    if (text.find('\0') == std::string_view::npos && text.size() <= 256u) {
        const std::filesystem::path candidate(text);
        const bool safe = vise_menu::menu_settings_detail::is_safe_settings_path(candidate);
        if (safe) {
            for (const auto& part : candidate) {
                VISE_FUZZ_ASSERT("menu_settings_path", part != "..", text);
            }
            VISE_FUZZ_ASSERT("menu_settings_path",
                             !candidate.filename().empty() &&
                                 candidate.filename() != "." &&
                                 candidate.filename() != "..",
                             text);
        }
    }
}

void fuzz_vehicle_favorites(std::span<const uint8_t> bytes)
{
    const std::string_view text = as_string_view(bytes);
    vise_menu::VehicleFavoritesStore store;
    if (store.parse_json(text)) {
        VISE_FUZZ_ASSERT("vehicle_favorites",
                         store.favorites().size() <= vise_menu::VehicleFavoritesStore::kMaxFavorites,
                         text);
        VISE_FUZZ_ASSERT("vehicle_favorites",
                         store.presets().size() <= vise_menu::VehicleFavoritesStore::kMaxPresets,
                         text);
        VISE_FUZZ_ASSERT("vehicle_favorites",
                         store.recent_spawns().size() <=
                             vise_menu::VehicleFavoritesStore::kMaxRecentSpawns,
                         text);
        for (const auto& pr : store.presets()) {
            VISE_FUZZ_ASSERT("vehicle_favorites", !pr.model.empty(), text);
            VISE_FUZZ_ASSERT("vehicle_favorites",
                             std::isfinite(pr.top_speed_mult) &&
                                 pr.top_speed_mult >= 1.0f && pr.top_speed_mult <= 5.0f,
                             text);
            VISE_FUZZ_ASSERT("vehicle_favorites",
                             pr.lights_mode >= 0 && pr.lights_mode <= 3,
                             text);
        }

        const std::string serialized = store.serialize_json();
        vise_menu::VehicleFavoritesStore round_trip;
        VISE_FUZZ_ASSERT("vehicle_favorites", round_trip.parse_json(serialized), text);
        const bool any_ctrl_fav = std::any_of(
            store.favorites().begin(), store.favorites().end(),
            [](const std::string& f) { return contains_control_chars(f); });
        const bool any_ctrl_preset = std::any_of(
            store.presets().begin(), store.presets().end(),
            [](const vise_menu::VehiclePreset& pr) { return contains_control_chars(pr.model); });
        const bool any_ctrl_recent = std::any_of(
            store.recent_spawns().begin(), store.recent_spawns().end(),
            [](const vise_menu::RecentVehicleEntry& r) { return contains_control_chars(r.model); });
        if (!any_ctrl_fav) {
            VISE_FUZZ_ASSERT("vehicle_favorites",
                             round_trip.favorites().size() == store.favorites().size(),
                             text);
        }
        if (!any_ctrl_preset) {
            VISE_FUZZ_ASSERT("vehicle_favorites",
                             round_trip.presets().size() == store.presets().size(),
                             text);
        }
        if (!any_ctrl_recent) {
            VISE_FUZZ_ASSERT("vehicle_favorites",
                             round_trip.recent_spawns().size() == store.recent_spawns().size(),
                             text);
        }
    }
}

void fuzz_saved_locations(std::span<const uint8_t> bytes)
{
    const std::string_view text = as_string_view(bytes);
    vise_menu::SavedLocationStore store;
    if (store.parse_json(text)) {
        VISE_FUZZ_ASSERT("saved_locations",
                         store.size() <= vise_menu::SavedLocationStore::kMaxLocations,
                         text);
        for (const auto& loc : store.locations()) {
            VISE_FUZZ_ASSERT("saved_locations", !loc.name.empty() && !loc.zone_name.empty(), text);
            VISE_FUZZ_ASSERT("saved_locations",
                             !contains_control_chars(loc.name) &&
                                 !contains_control_chars(loc.zone_name),
                             text);
            VISE_FUZZ_ASSERT("saved_locations",
                             std::isfinite(loc.x) && loc.x >= -50000.0f && loc.x <= 50000.0f,
                             text);
            VISE_FUZZ_ASSERT("saved_locations",
                             std::isfinite(loc.y) && loc.y >= -50000.0f && loc.y <= 50000.0f,
                             text);
            VISE_FUZZ_ASSERT("saved_locations",
                             std::isfinite(loc.z) && loc.z >= -50000.0f && loc.z <= 50000.0f,
                             text);
            VISE_FUZZ_ASSERT("saved_locations",
                             std::isfinite(loc.heading_deg) &&
                                 loc.heading_deg >= 0.0f && loc.heading_deg < 360.0f,
                             text);
        }

        const std::string serialized = store.serialize_json();
        vise_menu::SavedLocationStore round_trip;
        VISE_FUZZ_ASSERT("saved_locations", round_trip.parse_json(serialized), text);
        VISE_FUZZ_ASSERT("saved_locations", round_trip.size() == store.size(), text);
    }
}

void fuzz_mnk_config(std::span<const uint8_t> bytes)
{
    const std::string_view text = as_string_view(bytes);
    const vise_mnk::MnkConfig cfg = vise_mnk::parse_config_text(text);

    auto check_bounds = [&](const vise_mnk::MnkConfig& c) {
        VISE_FUZZ_ASSERT("mnk_config",
                         std::isfinite(c.sensitivity) &&
                             c.sensitivity >= vise_mnk::kSensitivityMin &&
                             c.sensitivity <= vise_mnk::kSensitivityMax,
                         text);
        VISE_FUZZ_ASSERT("mnk_config",
                         std::isfinite(c.aim_sens_mult) &&
                             c.aim_sens_mult >= vise_mnk::kAimSensMultMin &&
                             c.aim_sens_mult <= vise_mnk::kAimSensMultMax,
                         text);
        VISE_FUZZ_ASSERT("mnk_config",
                         std::isfinite(c.deadzone_comp) &&
                             c.deadzone_comp >= vise_mnk::kDeadzoneCompMin &&
                             c.deadzone_comp <= vise_mnk::kDeadzoneCompMax,
                         text);
        VISE_FUZZ_ASSERT("mnk_config",
                         std::isfinite(c.mouse_smoothing) &&
                             c.mouse_smoothing >= vise_mnk::kMouseSmoothingMin &&
                             c.mouse_smoothing <= vise_mnk::kMouseSmoothingMax,
                         text);
        VISE_FUZZ_ASSERT("mnk_config",
                         std::isfinite(c.walk_scale) &&
                             c.walk_scale >= vise_mnk::kWalkScaleMin &&
                             c.walk_scale <= vise_mnk::kWalkScaleMax,
                         text);
    };

    check_bounds(cfg);

    const std::string serialized = vise_mnk::serialize_mnk_config(cfg);
    const vise_mnk::MnkConfig rt = vise_mnk::parse_config_text(serialized);
    check_bounds(rt);
    VISE_FUZZ_ASSERT("mnk_config", rt.enabled == cfg.enabled, text);
    VISE_FUZZ_ASSERT("mnk_config", rt.mouse_look_on_start == cfg.mouse_look_on_start, text);
    VISE_FUZZ_ASSERT("mnk_config", rt.invert_y == cfg.invert_y, text);
    VISE_FUZZ_ASSERT("mnk_config", rt.mouse_wheel_enabled == cfg.mouse_wheel_enabled, text);
    VISE_FUZZ_ASSERT("mnk_config", std::fabs(rt.sensitivity - cfg.sensitivity) <= 0.015f, text);
    VISE_FUZZ_ASSERT("mnk_config", std::fabs(rt.aim_sens_mult - cfg.aim_sens_mult) <= 0.015f, text);
    VISE_FUZZ_ASSERT("mnk_config", std::fabs(rt.deadzone_comp - cfg.deadzone_comp) <= 0.015f, text);
    VISE_FUZZ_ASSERT("mnk_config",
                     std::fabs(rt.mouse_smoothing - cfg.mouse_smoothing) <= 0.015f,
                     text);
    VISE_FUZZ_ASSERT("mnk_config", std::fabs(rt.walk_scale - cfg.walk_scale) <= 0.015f, text);
}

using TargetFn = void (*)(std::span<const uint8_t>);

constexpr std::array<TargetFn, 11u> kTargets = {{
    &fuzz_core_config,
    &fuzz_pattern_scanner,
    &fuzz_code_locator,
    &fuzz_profile,
    &fuzz_native_map,
    &fuzz_vfs_config,
    &fuzz_vfs_paths,
    &fuzz_menu_settings,
    &fuzz_vehicle_favorites,
    &fuzz_saved_locations,
    &fuzz_mnk_config,
}};

void dispatch_fuzz_input(const uint8_t* data, std::size_t size)
{
    if (data == nullptr || size == 0u) {
        for (TargetFn fn : kTargets) {
            fn(std::span<const uint8_t>{});
        }
        return;
    }
    const std::size_t idx = static_cast<std::size_t>(data[0]) % kTargets.size();
    kTargets[idx](std::span<const uint8_t>(data + 1u, size - 1u));
}

}  

#ifdef VISE_LIBFUZZER

extern "C" int LLVMFuzzerTestOneInput(const uint8_t* data, std::size_t size)
{
    dispatch_fuzz_input(data, size);
    return 0;
}

#else

namespace {

struct SplitMix64 {
    uint64_t state;

    explicit constexpr SplitMix64(uint64_t seed) noexcept : state(seed) {}

    constexpr uint64_t next() noexcept
    {
        uint64_t z = (state += 0x9E3779B97F4A7C15ull);
        z = (z ^ (z >> 30u)) * 0xBF58476D1CE4E5B9ull;
        z = (z ^ (z >> 27u)) * 0x94D049BB133111EBull;
        return z ^ (z >> 31u);
    }

    std::size_t range(std::size_t bound) noexcept
    {
        return bound == 0u ? 0u : static_cast<std::size_t>(next() % bound);
    }
};

std::vector<uint8_t> to_bytes(std::string_view sv)
{
    std::vector<uint8_t> out(sv.size());
    for (std::size_t i = 0u; i < sv.size(); ++i) {
        out[i] = static_cast<uint8_t>(static_cast<unsigned char>(sv[i]));
    }
    return out;
}

constexpr std::array<std::string_view, 34u> kAdversarialTokens = {{
    "../",
    "..\\",
    "/etc/passwd",
    "C:\\Windows\\System32",
    "\\x00",
    "\xEF\xBB\xBF",          
    "\xC0\xAF",              
    "\xE0\x80",              
    "\xF0\x90\x80",          
    "\xFF\xFE",              
    "NaN",
    "Infinity",
    "-Infinity",
    "1e308",
    "-1e308",
    "1e39",
    "2147483648",
    "-2147483649",
    "99999999999999999999999",
    "??",
    "?",
    "48 8B 05 ?? ?? ?? ??",
    "common:/",
    "COMMON:\\data//handling.meta",
    "[vise]",
    "[vfs]",
    "[vise-mnk]",
    "{{{{{{{{",
    "[[[[[[[[",
    "\":\"\\",
    "true",
    "false",
    "MZ",
    "PE",
}};

void mutate_buffer(std::vector<uint8_t>& buf,
                   const std::vector<std::vector<uint8_t>>& corpus,
                   SplitMix64& rng)
{
    constexpr std::size_t kMaxFuzzBuf = 4096u;
    const std::size_t ops = 1u + rng.range(4u);

    for (std::size_t op = 0u; op < ops; ++op) {
        const std::size_t kind = rng.range(10u);
        switch (kind) {
        case 0u: {  
            if (!buf.empty()) {
                const std::size_t pos = rng.range(buf.size());
                buf[pos] ^= static_cast<uint8_t>(1u << rng.range(8u));
            }
            break;
        }
        case 1u: {  
            if (!buf.empty()) {
                constexpr std::array<uint8_t, 12u> kInteresting = {{
                    0x00u, 0x01u, 0x0Au, 0x0Du, 0x20u, 0x22u,
                    0x5Cu, 0x7Fu, 0x80u, 0xC0u, 0xFEu, 0xFFu,
                }};
                const std::size_t pos = rng.range(buf.size());
                buf[pos] = (rng.range(2u) == 0u)
                               ? kInteresting[rng.range(kInteresting.size())]
                               : static_cast<uint8_t>(rng.next() & 0xFFu);
            }
            break;
        }
        case 2u: {  
            if (buf.size() < kMaxFuzzBuf) {
                const std::size_t pos = rng.range(buf.size() + 1u);
                buf.insert(buf.begin() + static_cast<std::ptrdiff_t>(pos), 0x00u);
            }
            break;
        }
        case 3u: {  
            if (buf.size() > 1u) {
                const std::size_t pos = rng.range(buf.size());
                const std::size_t len = 1u + rng.range(std::min<std::size_t>(32u, buf.size() - pos));
                buf.erase(buf.begin() + static_cast<std::ptrdiff_t>(pos),
                          buf.begin() + static_cast<std::ptrdiff_t>(pos + len));
            }
            break;
        }
        case 4u: {  
            if (!buf.empty() && buf.size() < kMaxFuzzBuf / 2u) {
                const std::size_t pos = rng.range(buf.size());
                const std::size_t len = 1u + rng.range(std::min<std::size_t>(64u, buf.size() - pos));
                std::vector<uint8_t> slice(
                    buf.begin() + static_cast<std::ptrdiff_t>(pos),
                    buf.begin() + static_cast<std::ptrdiff_t>(pos + len));
                const std::size_t dst = rng.range(buf.size() + 1u);
                buf.insert(buf.begin() + static_cast<std::ptrdiff_t>(dst),
                           slice.begin(),
                           slice.end());
            }
            break;
        }
        case 5u: {  
            const std::string_view tok = kAdversarialTokens[rng.range(kAdversarialTokens.size())];
            if (buf.size() + tok.size() <= kMaxFuzzBuf) {
                const std::size_t pos = rng.range(buf.size() + 1u);
                buf.insert(buf.begin() + static_cast<std::ptrdiff_t>(pos),
                           reinterpret_cast<const uint8_t*>(tok.data()),
                           reinterpret_cast<const uint8_t*>(tok.data()) + tok.size());
            }
            break;
        }
        case 6u: {  
            if (!buf.empty()) {
                buf.resize(rng.range(buf.size()));
            }
            break;
        }
        case 7u: {  
            if (!corpus.empty()) {
                const auto& other = corpus[rng.range(corpus.size())];
                if (!other.empty() && buf.size() + other.size() <= kMaxFuzzBuf) {
                    const std::size_t cut_a = rng.range(buf.size() + 1u);
                    const std::size_t cut_b = rng.range(other.size());
                    buf.resize(cut_a);
                    buf.insert(buf.end(),
                               other.begin() + static_cast<std::ptrdiff_t>(cut_b),
                               other.end());
                }
            }
            break;
        }
        case 8u: {  
            if (buf.size() + 4u <= kMaxFuzzBuf) {
                const std::array<uint8_t, 3u> bom = {{0xEFu, 0xBBu, 0xBFu}};
                buf.insert(buf.begin(), bom.begin(), bom.end());
            }
            break;
        }
        default: {  
            if (!buf.empty()) {
                const std::size_t pos = rng.range(buf.size());
                const int delta = static_cast<int>(rng.range(17u)) - 8;
                buf[pos] = static_cast<uint8_t>(static_cast<int>(buf[pos]) + delta);
            }
            break;
        }
        }
    }
}

std::vector<std::vector<uint8_t>> build_seed_corpus()
{
    std::vector<std::vector<uint8_t>> seeds;
    const auto add = [&](std::string_view sv) { seeds.push_back(to_bytes(sv)); };

    add("");
    add("\xEF\xBB\xBF");
    add(std::string_view("\x00\x00\x00\x00", 4u));
    add("\xC0\xAF\xE0\x80\xF0\x90\x80\xFF");

    add("[vise]\ntick_hz = 60\npoll_interval_ms = 50\nlog_level = info\n"
        "enable_luau_watch = true\nenable_overlay = false\n"
        "profiles_dir = profiles\nplugins_dir = plugins\nscripts_dir = scripts\n");
    add("\xEF\xBB\xBF[VISE]\r\ntick_hz=240 # max\r\npoll_interval_ms=5 ; min\r\n");
    add("[vise]\nprofiles_dir = ../outside\n");
    add("[vise]\nplugins_dir = a\\..\\..\\b\n");
    add("[vise]\nscripts_dir = C:\\Windows\\Temp\n");
    add("[vise]\ntick_hz = 9999999999999999999999\n");
    add(std::string_view("[vise]\ntick_hz = 60\x00\n", 20u));

    add("48 8B 05 ?? ?? ?? ?? 48 85 C0 74 ?");
    add("?? ?? ?? ?");
    add("48 8B ZZ 00");
    add("4");
    add("0x48 0x8B");

    {
        std::string long_pat;
        long_pat.reserve(257u * 3u);
        for (std::size_t i = 0u; i < 257u; ++i) {
            long_pat += "90 ";
        }
        add(long_pat);
    }

    {
        std::vector<uint8_t> pe(128u, 0u);
        pe[0] = 'M';
        pe[1] = 'Z';
        pe[0x3C] = 0x40u;  
        pe[0x40] = 'P';
        pe[0x41] = 'E';
        pe[0x46] = 0xFFu;  
        pe[0x47] = 0xFFu;
        seeds.push_back(std::move(pe));
    }
    {
        std::vector<uint8_t> pe_ovf(128u, 0u);
        pe_ovf[0] = 'M';
        pe_ovf[1] = 'Z';
        pe_ovf[0x3C] = 0xFFu;
        pe_ovf[0x3D] = 0xFFu;
        pe_ovf[0x3E] = 0xFFu;
        pe_ovf[0x3F] = 0xFFu;  
        seeds.push_back(std::move(pe_ovf));
    }

    add(R"({"schema":"vise.profile.v1","build":"1.0.2.1","executable":"game.exe"})");
    add(R"({"schema":"vise.native_map.v1","build":"1.0.2.1","natives":[{"hash":"0x0123456789ABCDEF","name":"SYSTEM::WAIT","rva":"0x1234"}]})");

    {
        std::string deep_obj(512u, '{');
        deep_obj.append(512u, '}');
        add(deep_obj);
        std::string deep_arr(512u, '[');
        deep_arr.append(512u, ']');
        add(deep_arr);
    }

    add("[vfs]\nenabled = true\nmods_dir = \"mods/custom\"\nstream_dir = 'mods/stream'\nmax_files = 99999999999999999\n");
    add("COMMON:\\data\\\\handling.meta");
    add("common:/../etc/passwd");
    add("common:\\a\\b\\..\\..\\secret.txt");
    add("..:/escape/file.rpf");
    add("common:/././.");
    add("common:/a:b/file.meta");
    add(std::string("common:/") + std::string(1100u, 'a'));

    add(R"({"version":1,"ui":{"theme":2,"pos_x":0.1,"pos_y":0.1,"width":0.22,"ui_scale":1.0,"menu_opacity":0.9,"toggle_vk":115},"tuning":{"fast_run_mult":1.5,"boost_speed":80.0,"longarm_carry_limit":4,"noclip_speed":40.0,"freecam_speed":30.0},"bookmarks":[{"name":"Beach","x":100.5,"y":-200.25,"z":15.0,"heading_rad":1.57}]})");
    add(R"({"ui":{"theme":9999,"width":NaN,"pos_x":Infinity,"pos_y":-Infinity},"bookmarks":[{"name":"Bad","x":NaN,"y":Infinity,"z":-Infinity}]})");
    add(R"({"favorites":["adder","ZENTORNO","  "],"presets":[{"name":"Track","model":"adder","top_speed_mult":3.5,"lights_mode":2,"god_mode":true}],"recent":[{"model":"adder","display_name":"Adder"}]})");
    add(R"({"schema_version":1,"locations":[{"name":"Vice Beach","x":123.4,"y":567.8,"z":12.0,"heading_deg":-45.0,"zone_name":"Vice Beach"}]})");
    add(R"({"locations":[{"name":"Extreme","x":999999.0,"y":-999999.0,"z":0.0,"heading_deg":725.5,"zone_name":"\t\n"}]})");

    add("[vise-mnk]\nenabled = 1\nsensitivity = 2.50\naim_sens_mult = 0.75\ndeadzone_comp = 0.20\nmouse_smoothing = 0.40\nwalk_scale = 0.50\ninvert_y = true\n");
    add("[vise_mnk]\nsensitivity = 9999999999999999999999.99\naim_sens_mult = -9999999999999999999999\ndeadzone_comp = NaN\nmouse_smoothing = Infinity\nwalk_scale = 1e308\n");

    return seeds;
}

void run_targeted_adversarial_vectors()
{
    {
        std::vector<uint8_t> huge(256u * 1024u + 64u, static_cast<uint8_t>(' '));
        fuzz_core_config(huge);
    }

    constexpr std::array<std::string_view, 8u> kTraversalPayloads = {{
        "../secret",
        "..\\secret",
        "a/b/../../secret",
        "a\\b/..\\..\\secret",
        "/etc/passwd",
        "C:\\Windows\\System32",
        "valid/..\\escape",
        "..",
    }};
    for (const std::string_view payload : kTraversalPayloads) {
        const std::string ini = "[vise]\nprofiles_dir = " + std::string(payload) + "\n";
        const auto res = vise::core::parse_core_config(ini);
        VISE_FUZZ_ASSERT("core_config_traversal", !res.ok, ini);

        const std::string vfs_raw = "common:/" + std::string(payload);
        std::string vfs_out;
        const bool vfs_ok = vise_vfs::normalize_vfs_path(vfs_raw, vfs_out);
        if (payload.find("..") != std::string_view::npos ||
            payload.find(':') != std::string_view::npos) {
            VISE_FUZZ_ASSERT("vfs_path_traversal", !vfs_ok && vfs_out.empty(), vfs_raw);
        }
    }

    VISE_FUZZ_ASSERT("menu_settings_path",
                     !vise_menu::menu_settings_detail::is_safe_settings_path({}),
                     "");
    VISE_FUZZ_ASSERT("menu_settings_path",
                     !vise_menu::menu_settings_detail::is_safe_settings_path(".."),
                     "..");
    VISE_FUZZ_ASSERT("menu_settings_path",
                     !vise_menu::menu_settings_detail::is_safe_settings_path("a/../b.json"),
                     "a/../b.json");
}

}  

int main(int argc, char** argv)
{
    uint64_t seed = 0x56495345F0222026ull;  
    std::size_t iterations = 12100u;        

    for (int i = 1; i < argc; ++i) {
        const std::string_view arg(argv[i]);
        if (arg == "--seed" && i + 1 < argc) {
            seed = std::strtoull(argv[++i], nullptr, 0);
        } else if (arg == "--iterations" && i + 1 < argc) {
            iterations = static_cast<std::size_t>(std::strtoull(argv[++i], nullptr, 0));
        }
    }

    const auto t0 = std::chrono::steady_clock::now();

    run_targeted_adversarial_vectors();

    const auto corpus = build_seed_corpus();

    for (const auto& seed_bytes : corpus) {
        for (TargetFn fn : kTargets) {
            fn(seed_bytes);
        }
    }

    SplitMix64 rng(seed);
    std::vector<uint8_t> buf;
    buf.reserve(4096u);

    for (std::size_t iter = 0u; iter < iterations; ++iter) {
        const auto& base = corpus[rng.range(corpus.size())];
        buf.assign(base.begin(), base.end());
        mutate_buffer(buf, corpus, rng);

        const std::size_t target_idx = iter % kTargets.size();
        kTargets[target_idx](buf);
    }

    for (std::size_t i = 0u; i < 256u; ++i) {
        const auto& base = corpus[rng.range(corpus.size())];
        buf.clear();
        buf.push_back(static_cast<uint8_t>(i % kTargets.size()));
        buf.insert(buf.end(), base.begin(), base.end());
        mutate_buffer(buf, corpus, rng);
        dispatch_fuzz_input(buf.data(), buf.size());
    }

    const auto t1 = std::chrono::steady_clock::now();
    const auto elapsed_ms =
        std::chrono::duration_cast<std::chrono::milliseconds>(t1 - t0).count();

    std::printf("vise_parser_fuzz_tests: PASS (seed=0x%016llX, targets=%zu, seeds=%zu, "
                "mutations=%zu, elapsed=%lld ms)\n",
                static_cast<unsigned long long>(seed),
                kTargets.size(),
                corpus.size(),
                iterations,
                static_cast<long long>(elapsed_ms));
    return 0;
}

#endif  
