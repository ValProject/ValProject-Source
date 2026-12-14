#pragma once

#include <string_view>

namespace vise::luau {

int resolve_virtual_key(std::string_view name) noexcept;

bool is_virtual_key_down_foreground(int vk) noexcept;

void poll_input_backend() noexcept;

void shutdown_input_backend() noexcept;

}  
