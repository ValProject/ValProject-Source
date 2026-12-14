#pragma once

#include <cstddef>
#include <filesystem>
#include <map>
#include <optional>
#include <string>
#include <string_view>
#include <variant>
#include <vector>

namespace vise::luau {

inline constexpr std::size_t max_storage_bytes = 64u * 1024u;
inline constexpr std::size_t max_menu_bridge_bytes = 32u * 1024u;
inline constexpr std::size_t max_storage_keys = 256u;
inline constexpr std::size_t max_storage_key_bytes = 128u;
inline constexpr std::size_t max_storage_stem_bytes = 64u;
inline constexpr std::size_t max_data_depth = 8u;
inline constexpr std::size_t max_data_nodes = 512u;
inline constexpr std::size_t max_data_string_bytes = 16u * 1024u;
inline constexpr std::size_t max_event_string_bytes = 4u * 1024u;

struct DataValue;
using DataArray = std::vector<DataValue>;
using DataObject = std::map<std::string, DataValue>;

struct DataValue {
    using Storage = std::variant<std::monostate, bool, double, std::string, DataArray, DataObject>;

    Storage value;

    DataValue() = default;
    DataValue(std::nullptr_t) : value(std::monostate{}) {}
    DataValue(bool v) : value(v) {}
    DataValue(double v) : value(v) {}
    DataValue(std::string v) : value(std::move(v)) {}
    DataValue(DataArray v) : value(std::move(v)) {}
    DataValue(DataObject v) : value(std::move(v)) {}

    bool is_null() const noexcept { return std::holds_alternative<std::monostate>(value); }
    bool is_bool() const noexcept { return std::holds_alternative<bool>(value); }
    bool is_number() const noexcept { return std::holds_alternative<double>(value); }
    bool is_string() const noexcept { return std::holds_alternative<std::string>(value); }
    bool is_array() const noexcept { return std::holds_alternative<DataArray>(value); }
    bool is_object() const noexcept { return std::holds_alternative<DataObject>(value); }

    bool operator==(const DataValue& other) const = default;
};

bool serialize_json(const DataValue& root, std::string& out,
                    std::size_t max_bytes = max_storage_bytes) noexcept;

bool parse_json(std::string_view json, DataValue& out,
                std::size_t max_bytes = max_storage_bytes,
                std::size_t max_depth = max_data_depth + 2u,
                std::size_t max_nodes = max_data_nodes * 2u) noexcept;

std::optional<std::filesystem::path> resolve_storage_path(
    const std::filesystem::path& scripts_dir, std::string_view script_stem) noexcept;

bool is_valid_storage_key(std::string_view key) noexcept;

std::optional<std::filesystem::path> resolve_menu_bridge_dir() noexcept;

bool write_menu_bridge_json(std::string_view json_text,
                            const std::filesystem::path& bridge_dir_override = {}) noexcept;

std::optional<std::string> read_menu_bridge_cmd_json(
    const std::filesystem::path& bridge_dir_override = {}) noexcept;

class ScriptStorage {
public:
    ScriptStorage() = default;
    explicit ScriptStorage(std::filesystem::path file_path,
                           std::size_t max_bytes = max_storage_bytes);

    const std::filesystem::path& file_path() const noexcept { return file_path_; }
    bool disk_backed() const noexcept { return !file_path_.empty(); }
    std::size_t max_bytes() const noexcept { return max_bytes_; }
    void set_max_bytes(std::size_t max_bytes) noexcept;

    bool load() noexcept;

    const DataValue* get(std::string_view key) const noexcept;
    bool set(std::string_view key, DataValue value) noexcept;
    bool remove(std::string_view key) noexcept;
    bool clear() noexcept;
    std::vector<std::string> keys() const;
    std::size_t size() const noexcept { return entries_.size(); }

private:
    bool persist_locked(const DataObject& candidate) noexcept;

    std::filesystem::path file_path_;
    std::size_t max_bytes_ = max_storage_bytes;
    DataObject entries_;
};

}  
