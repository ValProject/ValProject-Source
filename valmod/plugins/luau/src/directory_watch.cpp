#include "directory_watch.hpp"

#include <algorithm>
#include <cmath>
#include <fstream>
#include <utility>
#include <vector>

namespace vise::luau {

namespace {
constexpr double poll_seconds = 0.25;
constexpr std::size_t min_directory_limit = 64;

std::filesystem::path normalize_watch_directory(std::filesystem::path dir)
{
    if (dir.empty())
        return dir;
    dir = dir.lexically_normal();
    while (!dir.has_filename() && dir.has_relative_path()) {
        std::filesystem::path parent = dir.parent_path();
        if (parent == dir)
            break;
        dir = std::move(parent);
    }
    return dir;
}
}

DirectoryWatch::DirectoryWatch(std::filesystem::path directory, std::size_t max_scripts,
                               std::size_t max_source_bytes)
    : directory_(normalize_watch_directory(std::move(directory))),
      max_scripts_(std::clamp(max_scripts, min_max_scripts, upper_max_scripts)),
      max_source_bytes_(
          std::clamp(max_source_bytes, min_max_source_bytes, upper_max_source_bytes))
{
}

const DirectoryWatch::Names& DirectoryWatch::oversized() const noexcept
{
    static const Names none;
    return observed_ ? observed_->oversized : none;
}

std::optional<DirectoryWatch::Snapshot> DirectoryWatch::read_snapshot() const
{
    std::error_code error;
    if (!std::filesystem::is_directory(std::filesystem::symlink_status(directory_, error)) || error)
        return std::nullopt;

    std::filesystem::directory_iterator it(directory_, error), end;
    Snapshot snapshot;
    Sources& sources = snapshot.sources;
    std::size_t scanned = 0;
    const std::size_t directory_limit = std::max(min_directory_limit, max_scripts_ * 4u);
    std::vector<char> contents(max_source_bytes_ + 1u);
    for (; !error && it != end; it.increment(error)) {
        if (++scanned > directory_limit)
            return std::nullopt;
        const auto& path = it->path();
        if (path.extension() != ".luau")
            continue;

        const auto status = it->symlink_status(error);
        if (error)
            return std::nullopt;
        if (!std::filesystem::is_regular_file(status))
            continue;
        std::ifstream file(path, std::ios::binary);
        if (!file.is_open())
            return std::nullopt;
        file.read(contents.data(), static_cast<std::streamsize>(contents.size()));
        if (file.bad())
            return std::nullopt;
        if (!file.eof() || file.gcount() > static_cast<std::streamsize>(max_source_bytes_)) {
            snapshot.oversized.insert(path.filename().u8string());
            continue;
        }
        if (sources.size() == max_scripts_)
            return std::nullopt;

        sources.emplace(path.filename().u8string(),
                        std::string(contents.data(), static_cast<std::size_t>(file.gcount())));
    }
    if (error)
        return std::nullopt;
    return snapshot;
}

const DirectoryWatch::Sources* DirectoryWatch::poll(double seconds)
{
    if (std::isfinite(seconds) && seconds > 0)
        until_poll_ -= seconds;
    if (until_poll_ > 0)
        return nullptr;
    until_poll_ = poll_seconds;

    auto next = read_snapshot();
    unavailable_ = !next;
    if (!next) {
        observed_.reset();
        pending_ = false;
        return nullptr;
    }
    if (!observed_ || *observed_ != *next) {
        observed_ = std::move(next);
        pending_ = true;
        return nullptr;
    }
    if (!std::exchange(pending_, false))
        return nullptr;

    return &observed_->sources;
}

}  
