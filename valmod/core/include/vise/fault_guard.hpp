#pragma once

#include <array>
#include <cstddef>
#include <cstdint>
#include <string>

#ifdef exception_code
#  undef exception_code
#endif

namespace vise::core {

inline constexpr std::uint32_t fault_access_read = 0u;
inline constexpr std::uint32_t fault_access_write = 1u;
inline constexpr std::uint32_t fault_access_dep = 8u;

struct FaultReport {
    bool faulted = false;
    std::uint32_t exception_code = 0;
    std::uint64_t exception_address = 0;
    std::uint64_t fault_ip = 0;
    std::uint64_t fault_addr = 0;
    std::uint32_t access_type = 0;
    bool has_access_info = false;
    std::uint64_t module_base = 0;
    std::uint64_t module_rva = 0;
    std::array<char, 128> module_name{};
};

using GuardedFn = void (*)(void* user);

FaultReport invoke_guarded(GuardedFn fn, void* user) noexcept;

const char* fault_code_name(std::uint32_t exception_code) noexcept;

const char* fault_exception_name(std::uint32_t exception_code) noexcept;

std::size_t format_fault_report_into(const FaultReport& report,
                                     char* out,
                                     std::size_t capacity) noexcept;

std::string format_fault_report(const FaultReport& report);

}  
