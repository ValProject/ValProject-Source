#pragma once

#include <array>
#include <cstddef>
#include <cstdint>
#include <string_view>

namespace vise::luau {

inline constexpr std::uint32_t pad_dpad_up = 0x0001u;
inline constexpr std::uint32_t pad_dpad_down = 0x0002u;
inline constexpr std::uint32_t pad_dpad_left = 0x0004u;
inline constexpr std::uint32_t pad_dpad_right = 0x0008u;
inline constexpr std::uint32_t pad_start = 0x0010u;
inline constexpr std::uint32_t pad_back = 0x0020u;
inline constexpr std::uint32_t pad_left_stick = 0x0040u;
inline constexpr std::uint32_t pad_right_stick = 0x0080u;
inline constexpr std::uint32_t pad_left_shoulder = 0x0100u;
inline constexpr std::uint32_t pad_right_shoulder = 0x0200u;
inline constexpr std::uint32_t pad_a = 0x1000u;
inline constexpr std::uint32_t pad_b = 0x2000u;
inline constexpr std::uint32_t pad_x = 0x4000u;
inline constexpr std::uint32_t pad_y = 0x8000u;
inline constexpr std::uint32_t pad_left_trigger = 0x10000u;
inline constexpr std::uint32_t pad_right_trigger = 0x20000u;

inline constexpr std::size_t pad_axis_lx = 0u;
inline constexpr std::size_t pad_axis_ly = 1u;
inline constexpr std::size_t pad_axis_rx = 2u;
inline constexpr std::size_t pad_axis_ry = 3u;
inline constexpr std::size_t pad_axis_lt = 4u;
inline constexpr std::size_t pad_axis_rt = 5u;
inline constexpr std::size_t pad_axis_count = 6u;

struct PadState {
    bool connected = false;
    std::uint32_t buttons = 0u;
    std::array<float, pad_axis_count> axes{};

    bool operator==(const PadState&) const = default;
};

std::uint32_t resolve_pad_button(std::string_view name) noexcept;

int resolve_pad_axis(std::string_view name) noexcept;

PadState make_pad_state(std::uint16_t buttons, std::uint8_t left_trigger,
                        std::uint8_t right_trigger, std::int16_t lx, std::int16_t ly,
                        std::int16_t rx, std::int16_t ry) noexcept;

void request_pad_polling() noexcept;

void poll_pad_backend() noexcept;

const PadState& current_pad_state() noexcept;

void shutdown_pad_backend() noexcept;

}  
