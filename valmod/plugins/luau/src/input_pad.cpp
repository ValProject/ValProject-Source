#include "input_pad.hpp"

#include <chrono>

#ifdef _WIN32
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#endif

namespace vise::luau {

namespace {

struct PadButtonName {
    std::string_view name;
    std::uint32_t mask;
};

constexpr std::array<PadButtonName, 44> kPadButtons{{
    {"A", pad_a},
    {"B", pad_b},
    {"X", pad_x},
    {"Y", pad_y},
    {"CROSS", pad_a},
    {"CIRCLE", pad_b},
    {"SQUARE", pad_x},
    {"TRIANGLE", pad_y},
    {"LB", pad_left_shoulder},
    {"RB", pad_right_shoulder},
    {"L1", pad_left_shoulder},
    {"R1", pad_right_shoulder},
    {"LEFT_SHOULDER", pad_left_shoulder},
    {"RIGHT_SHOULDER", pad_right_shoulder},
    {"LT", pad_left_trigger},
    {"RT", pad_right_trigger},
    {"L2", pad_left_trigger},
    {"R2", pad_right_trigger},
    {"LEFT_TRIGGER", pad_left_trigger},
    {"RIGHT_TRIGGER", pad_right_trigger},
    {"LS", pad_left_stick},
    {"RS", pad_right_stick},
    {"L3", pad_left_stick},
    {"R3", pad_right_stick},
    {"LEFT_STICK", pad_left_stick},
    {"RIGHT_STICK", pad_right_stick},
    {"START", pad_start},
    {"OPTIONS", pad_start},
    {"BACK", pad_back},
    {"VIEW", pad_back},
    {"SELECT", pad_back},
    {"SHARE", pad_back},
    {"DPAD_UP", pad_dpad_up},
    {"DPAD_DOWN", pad_dpad_down},
    {"DPAD_LEFT", pad_dpad_left},
    {"DPAD_RIGHT", pad_dpad_right},
    {"DPADUP", pad_dpad_up},
    {"DPADDOWN", pad_dpad_down},
    {"DPADLEFT", pad_dpad_left},
    {"DPADRIGHT", pad_dpad_right},
    {"DUP", pad_dpad_up},
    {"DDOWN", pad_dpad_down},
    {"DLEFT", pad_dpad_left},
    {"DRIGHT", pad_dpad_right},
}};

struct PadAxisName {
    std::string_view name;
    std::size_t index;
};

constexpr std::array<PadAxisName, 14> kPadAxes{{
    {"LX", pad_axis_lx},
    {"LY", pad_axis_ly},
    {"RX", pad_axis_rx},
    {"RY", pad_axis_ry},
    {"LT", pad_axis_lt},
    {"RT", pad_axis_rt},
    {"LEFT_X", pad_axis_lx},
    {"LEFT_Y", pad_axis_ly},
    {"RIGHT_X", pad_axis_rx},
    {"RIGHT_Y", pad_axis_ry},
    {"L2", pad_axis_lt},
    {"R2", pad_axis_rt},
    {"LEFT_TRIGGER", pad_axis_lt},
    {"RIGHT_TRIGGER", pad_axis_rt},
}};

constexpr std::size_t max_pad_name_bytes = 16u;

constexpr int left_stick_dead_zone = 7849;
constexpr int right_stick_dead_zone = 8689;
constexpr int trigger_threshold = 30;
constexpr int stick_max = 32767;

bool to_upper_name(std::string_view name, std::array<char, max_pad_name_bytes>& buffer,
                   std::string_view& upper) noexcept
{
    if (name.empty() || name.size() > buffer.size())
        return false;
    for (std::size_t i = 0; i < name.size(); ++i) {
        const char ch = name[i];
        buffer[i] = (ch >= 'a' && ch <= 'z') ? static_cast<char>(ch - 'a' + 'A') : ch;
    }
    upper = std::string_view(buffer.data(), name.size());
    return true;
}

float normalize_stick(std::int16_t value, int dead_zone) noexcept
{
    const int signed_value = value;
    const int magnitude = signed_value < 0 ? -signed_value : signed_value;
    if (magnitude <= dead_zone)
        return 0.0f;
    const float scaled =
        static_cast<float>(magnitude - dead_zone) / static_cast<float>(stick_max - dead_zone);
    const float clamped = scaled > 1.0f ? 1.0f : scaled;
    return signed_value < 0 ? -clamped : clamped;
}

struct PadBackend {
    bool requested = false;
    PadState state{};
#ifdef _WIN32
    using GetStateFn = DWORD(WINAPI*)(DWORD, void*);
    GetStateFn get_state = nullptr;
    DWORD active_slot = 4u;
    std::chrono::steady_clock::time_point next_scan{};
#endif
};

PadBackend g_pad;

#ifdef _WIN32
struct XInputGamepadRaw {
    std::uint16_t wButtons;
    std::uint8_t bLeftTrigger;
    std::uint8_t bRightTrigger;
    std::int16_t sThumbLX;
    std::int16_t sThumbLY;
    std::int16_t sThumbRX;
    std::int16_t sThumbRY;
};
static_assert(sizeof(XInputGamepadRaw) == 12);

struct XInputStateRaw {
    std::uint32_t dwPacketNumber;
    XInputGamepadRaw Gamepad;
};
static_assert(sizeof(XInputStateRaw) == 16);

constexpr DWORD xinput_slot_count = 4u;
constexpr auto rescan_interval = std::chrono::milliseconds(500);

PadBackend::GetStateFn find_loaded_xinput() noexcept
{
    static constexpr const wchar_t* module_names[] = {
        L"xinput1_4.dll",
        L"xinput9_1_0.dll",
        L"xinput1_3.dll",
    };
    for (const wchar_t* name : module_names) {
        HMODULE module = nullptr;
        if (!::GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_PIN, name, &module) || !module)
            continue;
        if (const auto fn = reinterpret_cast<PadBackend::GetStateFn>(
                ::GetProcAddress(module, "XInputGetState"))) {
            return fn;
        }
    }
    return nullptr;
}

PadState read_slot(const XInputStateRaw& raw) noexcept
{
    const auto& pad = raw.Gamepad;
    return make_pad_state(pad.wButtons, pad.bLeftTrigger, pad.bRightTrigger, pad.sThumbLX,
                          pad.sThumbLY, pad.sThumbRX, pad.sThumbRY);
}

void poll_xinput() noexcept
{
    XInputStateRaw raw{};
    if (g_pad.get_state && g_pad.active_slot < xinput_slot_count &&
        g_pad.get_state(g_pad.active_slot, &raw) == ERROR_SUCCESS) {
        g_pad.state = read_slot(raw);
        return;
    }
    g_pad.active_slot = xinput_slot_count;
    g_pad.state = PadState{};

    const auto now = std::chrono::steady_clock::now();
    if (now < g_pad.next_scan)
        return;
    g_pad.next_scan = now + rescan_interval;

    if (!g_pad.get_state)
        g_pad.get_state = find_loaded_xinput();
    if (!g_pad.get_state)
        return;
    for (DWORD slot = 0u; slot < xinput_slot_count; ++slot) {
        raw = XInputStateRaw{};
        if (g_pad.get_state(slot, &raw) == ERROR_SUCCESS) {
            g_pad.active_slot = slot;
            g_pad.state = read_slot(raw);
            return;
        }
    }
}
#endif

}  

std::uint32_t resolve_pad_button(std::string_view name) noexcept
{
    std::array<char, max_pad_name_bytes> buffer{};
    std::string_view upper;
    if (!to_upper_name(name, buffer, upper))
        return 0u;
    for (const auto& entry : kPadButtons) {
        if (entry.name == upper)
            return entry.mask;
    }
    return 0u;
}

int resolve_pad_axis(std::string_view name) noexcept
{
    std::array<char, max_pad_name_bytes> buffer{};
    std::string_view upper;
    if (!to_upper_name(name, buffer, upper))
        return -1;
    for (const auto& entry : kPadAxes) {
        if (entry.name == upper)
            return static_cast<int>(entry.index);
    }
    return -1;
}

PadState make_pad_state(std::uint16_t buttons, std::uint8_t left_trigger,
                        std::uint8_t right_trigger, std::int16_t lx, std::int16_t ly,
                        std::int16_t rx, std::int16_t ry) noexcept
{
    PadState state{};
    state.connected = true;
    state.buttons = buttons;
    if (left_trigger > trigger_threshold)
        state.buttons |= pad_left_trigger;
    if (right_trigger > trigger_threshold)
        state.buttons |= pad_right_trigger;
    state.axes[pad_axis_lx] = normalize_stick(lx, left_stick_dead_zone);
    state.axes[pad_axis_ly] = normalize_stick(ly, left_stick_dead_zone);
    state.axes[pad_axis_rx] = normalize_stick(rx, right_stick_dead_zone);
    state.axes[pad_axis_ry] = normalize_stick(ry, right_stick_dead_zone);
    state.axes[pad_axis_lt] = static_cast<float>(left_trigger) / 255.0f;
    state.axes[pad_axis_rt] = static_cast<float>(right_trigger) / 255.0f;
    return state;
}

void request_pad_polling() noexcept
{
    if (g_pad.requested)
        return;
    g_pad.requested = true;
    poll_pad_backend();
}

void poll_pad_backend() noexcept
{
    if (!g_pad.requested)
        return;
#ifdef _WIN32
    poll_xinput();
#endif
}

const PadState& current_pad_state() noexcept
{
    return g_pad.state;
}

void shutdown_pad_backend() noexcept
{
    g_pad = PadBackend{};
}

}  
