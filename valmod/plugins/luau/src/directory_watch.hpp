#pragma once

#include "luau_config.hpp"

#include <cstddef>
#include <filesystem>
#include <map>
#include <optional>
#include <set>
#include <string>

namespace vise::luau {

class DirectoryWatch {
public:
    using Sources = std::map<std::u8string, std::string>;
    using Names = std::set<std::u8string>;

    explicit DirectoryWatch(std::filesystem::path directory,
                            std::size_t max_scripts = default_max_scripts,
                            std::size_t max_source_bytes = default_max_source_bytes);
    const std::filesystem::path& directory() const noexcept { return directory_; }
    std::size_t max_scripts() const noexcept { return max_scripts_; }
    std::size_t max_source_bytes() const noexcept { return max_source_bytes_; }
    const Sources* poll(double seconds);
    const Names& oversized() const noexcept;
    void accept() noexcept { pending_ = false; }
    bool unavailable() const noexcept { return unavailable_; }

private:
    struct Snapshot {
        Sources sources;
        Names oversized;

        bool operator==(const Snapshot&) const = default;
    };

    std::optional<Snapshot> read_snapshot() const;

    std::filesystem::path directory_;
    std::size_t max_scripts_ = default_max_scripts;
    std::size_t max_source_bytes_ = default_max_source_bytes;
    std::optional<Snapshot> observed_;
    double until_poll_ = 0;
    bool pending_ = false;
    bool unavailable_ = false;
};

}  
