#pragma once

#include <cstddef>
#include <cstdint>

namespace vise::luau {

inline constexpr std::size_t max_native_string_bytes = 4096u;

struct CStringRead {
    bool ok = false;
    std::size_t length = 0;
};

CStringRead read_c_string(std::uint64_t address, char* out, std::size_t capacity) noexcept;

inline constexpr std::size_t max_memory_read_bytes = 4096u;

bool read_bytes(std::uint64_t address, void* out, std::size_t size) noexcept;

}  
