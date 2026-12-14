#pragma once

#include <vise/profile.hpp>

#include <cstdint>
#include <optional>

namespace vise::core {

struct MappedImageMatch {
    std::uintptr_t base_address = 0;
    PeIdentity identity{};
};

std::optional<MappedImageMatch> find_mapped_pe_for_profile(const Profile& profile) noexcept;

}  
