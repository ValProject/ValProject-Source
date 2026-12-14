#pragma once

#include <vise/code_locator.hpp>

#include <cstddef>
#include <cstdint>
#include <filesystem>
#include <optional>
#include <span>
#include <string>
#include <string_view>
#include <vector>

namespace vise::core {

struct PeIdentity {
    uint16_t machine = 0;
    uint32_t image_size = 0;
    uint32_t coff_timestamp = 0;
    std::string sha256;
};

struct ScriptTickHook {
    uint32_t rva = 0;
    std::vector<uint8_t> prologue;
    uint32_t patch_len = 0;
};

struct ScriptContextProbe {
    uint32_t rva = 0;
    std::vector<uint8_t> prologue;
    std::vector<LocatorStep> locate;
};

inline constexpr std::string_view script_context_locate_step = "function";

struct CodeCheck {
    uint32_t rva = 0;
    std::vector<uint8_t> bytes;
};

struct HudHintHook {
    uint32_t native_lock = 0;
    uint32_t lock = 0;
    uint32_t unlock = 0;
    uint32_t message_manager = 0;
    uint32_t allocate = 0;
    uint32_t base_init = 0;
    uint32_t part_init = 0;
    uint32_t set_string = 0;
    uint32_t post = 0;
    uint32_t vtable = 0;
    uint32_t vtable2 = 0;
    std::vector<CodeCheck> code_checks;
    std::vector<LocatorStep> locate;
};

struct InteractionTextHook {
    uint32_t native_lock = 0;
    uint32_t lock = 0;
    uint32_t unlock = 0;
    uint32_t set_text = 0;
    std::vector<LocatorStep> locate;
};

struct TextLabelsHook {
    uint32_t text_lock = 0;
    uint32_t lock = 0;
    uint32_t unlock = 0;
    uint32_t find_entry = 0;
    uint32_t get_words = 0;
    std::vector<LocatorStep> locate;
};

struct TextMessagesHook {
    uint32_t tables = 0;
    uint32_t array_type = 0;
    uint32_t heap_base = 0;
    uint32_t young_base = 0;
    uint32_t card_table = 0;
    uint32_t heaps = 0;
    uint32_t enter_heap = 0;
    uint32_t leave_heap = 0;
    uint32_t new_array = 0;
    uint32_t new_object = 0;
    uint32_t lock_heap = 0;
    uint32_t unlock_heap = 0;
    std::vector<LocatorStep> locate;
};

struct NativeWatchHook {
    std::string name;
    uint32_t rva = 0;
    std::vector<uint8_t> prologue;
    uint32_t move_len = 0;
};

struct Profile {
    std::string schema;
    std::string build;
    std::string executable;
    std::string sha256;
    uint32_t pe_image_size = 0;
    uint32_t coff_timestamp = 0;
    bool identity_verified = false;
    bool integration_verified = false;
    std::optional<std::string> adapter;
    std::vector<std::string> approved_runner_builds;
    std::vector<std::string> capabilities;
    std::string notes;
    std::optional<ScriptTickHook> script_tick;
    std::optional<ScriptContextProbe> script_context;
    std::optional<HudHintHook> hud_hint;
    std::optional<InteractionTextHook> interaction_text;
    std::optional<TextLabelsHook> text_labels;
    std::optional<TextMessagesHook> text_messages;
    std::vector<NativeWatchHook> native_watch;
};

enum class ProfileError {
    none,
    io_error,
    json_syntax,
    invalid_schema,
    missing_field,
    invalid_field,
    unknown_field,
};

struct ProfileParseResult {
    ProfileError error = ProfileError::none;
    Profile profile{};
    std::string message;
};

ProfileParseResult parse_profile_json(std::string_view json_text);
ProfileParseResult load_profile_file(const std::filesystem::path& path);

bool is_profile_schema_filename(const std::filesystem::path& path);
bool is_native_map_filename(const std::filesystem::path& path);
bool is_json_schema_document(std::string_view json_text) noexcept;

struct LoadedProfileEntry {
    std::filesystem::path path;
    Profile profile{};
};

struct ProfileLoadFailure {
    std::filesystem::path path;
    ProfileError error = ProfileError::none;
    std::string message;
};

struct ProfileDirectoryLoadResult {
    bool directory_available = false;
    std::vector<LoadedProfileEntry> profiles;
    std::vector<std::filesystem::path> native_map_paths;
    std::vector<std::filesystem::path> skipped_schema_paths;
    std::vector<ProfileLoadFailure> failures;
};

ProfileDirectoryLoadResult load_profiles_from_directory(const std::filesystem::path& profiles_dir);

std::optional<PeIdentity> inspect_pe_header(std::span<const std::byte> image_bytes) noexcept;

enum class ProfileMatchStatus {
    matched,
    image_size_mismatch,
    timestamp_mismatch,
    sha256_mismatch,
};

struct ProfileMatchResult {
    ProfileMatchStatus status = ProfileMatchStatus::matched;
    bool integration_verified = false;
    std::string message;
};

ProfileMatchResult match_profile(const Profile& profile, const PeIdentity& identity);

}  
