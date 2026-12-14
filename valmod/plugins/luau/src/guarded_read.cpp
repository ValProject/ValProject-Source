#include "guarded_read.hpp"

#include <algorithm>
#include <cstring>
#if defined(__linux__)
#include <atomic>
#include <cerrno>
#endif

#if defined(_WIN32)
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#elif defined(__linux__)
#include <fcntl.h>
#include <sys/syscall.h>
#include <sys/types.h>
#include <sys/uio.h>
#include <unistd.h>
#endif

namespace vise::luau {

#if defined(_WIN32) || defined(__linux__)

namespace {

constexpr std::uint64_t lowest_address = 0x10000u;
#if defined(_WIN32)
constexpr std::uint64_t highest_address = 0x00007FFFFFFEFFFFull;
#else
constexpr std::uint64_t highest_address = 0x00FFFFFFFFFFFFFFull;
#endif

#if defined(_WIN32)
std::size_t copy_some(std::uintptr_t cursor, char* out, std::size_t want) noexcept
{
    constexpr DWORD readable = PAGE_READONLY | PAGE_READWRITE | PAGE_WRITECOPY |
                               PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE |
                               PAGE_EXECUTE_WRITECOPY;
    MEMORY_BASIC_INFORMATION mbi{};
    if (VirtualQuery(reinterpret_cast<const void*>(cursor), &mbi, sizeof(mbi)) == 0)
        return 0u;
    if (mbi.State != MEM_COMMIT || (mbi.Protect & (PAGE_GUARD | PAGE_NOACCESS)) != 0u ||
        (mbi.Protect & readable) == 0u) {
        return 0u;
    }
    const std::uintptr_t region_end =
        reinterpret_cast<std::uintptr_t>(mbi.BaseAddress) + mbi.RegionSize;
    if (region_end <= cursor)
        return 0u;

    const std::size_t count = std::min(want, static_cast<std::size_t>(region_end - cursor));
    SIZE_T copied = 0;
    if (!ReadProcessMemory(GetCurrentProcess(), reinterpret_cast<const void*>(cursor), out, count,
                           &copied) ||
        copied != count) {
        return 0u;
    }
    return count;
}
#else
std::atomic<bool> vm_read_refused{false};

bool copy_through_pipe(std::uintptr_t cursor, char* out, std::size_t count) noexcept
{
    int ends[2] = {-1, -1};
    if (pipe2(ends, O_CLOEXEC | O_NONBLOCK) != 0)
        return false;
    ssize_t moved = 0;
    do {
        moved = static_cast<ssize_t>(
            syscall(SYS_write, ends[1], reinterpret_cast<const void*>(cursor), count));
    } while (moved < 0 && errno == EINTR);
    bool whole = moved >= 0 && static_cast<std::size_t>(moved) == count;
    if (whole) {
        do {
            moved = static_cast<ssize_t>(syscall(SYS_read, ends[0], out, count));
        } while (moved < 0 && errno == EINTR);
        whole = moved >= 0 && static_cast<std::size_t>(moved) == count;
    }
    close(ends[0]);
    close(ends[1]);
    return whole;
}

std::size_t copy_some(std::uintptr_t cursor, char* out, std::size_t want) noexcept
{
    constexpr std::size_t page = 0x1000u;
    const std::size_t count =
        std::min(want, page - static_cast<std::size_t>(cursor & (page - 1u)));
    if (!vm_read_refused.load(std::memory_order_relaxed)) {
        const iovec local{out, count};
        const iovec remote{reinterpret_cast<void*>(cursor), count};
        ssize_t copied = 0;
        do {
            copied = process_vm_readv(getpid(), &local, 1, &remote, 1, 0);
        } while (copied < 0 && errno == EINTR);
        if (copied >= 0)
            return static_cast<std::size_t>(copied) == count ? count : 0u;
        if (errno != EPERM && errno != ENOSYS)
            return 0u;
        vm_read_refused.store(true, std::memory_order_relaxed);
    }
    return copy_through_pipe(cursor, out, count) ? count : 0u;
}
#endif

}  

CStringRead read_c_string(std::uint64_t address, char* out, std::size_t capacity) noexcept
{
    if (!out || capacity == 0u || address < lowest_address || address > highest_address)
        return {};

    auto cursor = static_cast<std::uintptr_t>(address);
    std::size_t total = 0;
    while (total < capacity) {
        const std::size_t count = copy_some(cursor, out + total, capacity - total);
        if (count == 0u)
            return {};
        if (const void* end = std::memchr(out + total, 0, count))
            return {true, static_cast<std::size_t>(static_cast<const char*>(end) - out)};
        total += count;
        cursor += count;
    }
    return {true, capacity};
}

bool read_bytes(std::uint64_t address, void* out, std::size_t size) noexcept
{
    if (!out || size == 0u || address < lowest_address || address > highest_address ||
        size > highest_address - address + 1u) {
        return false;
    }

    auto cursor = static_cast<std::uintptr_t>(address);
    auto* to = static_cast<char*>(out);
    std::size_t total = 0;
    while (total < size) {
        const std::size_t count = copy_some(cursor, to + total, size - total);
        if (count == 0u)
            return false;
        total += count;
        cursor += count;
    }
    return true;
}

#else

CStringRead read_c_string(std::uint64_t, char*, std::size_t) noexcept
{
    return {};
}

bool read_bytes(std::uint64_t, void*, std::size_t) noexcept
{
    return false;
}

#endif

}  
