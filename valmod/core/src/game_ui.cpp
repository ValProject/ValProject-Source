#include <vise/game_ui_runtime.hpp>

#include <vise/fault_guard.hpp>

#include <algorithm>
#include <array>
#include <cctype>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <filesystem>
#include <iterator>
#include <string>
#include <utility>
#include <vector>

#ifdef _WIN32
#ifndef WIN32_LEAN_AND_MEAN
#  define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#  define NOMINMAX
#endif
#include <windows.h>
#include <wincodec.h>
#endif

namespace vise::core {
namespace {


struct SymbolSpec {
    const char* name;
    uint32_t rva;
    const char* pattern;
};

constexpr uint32_t hud_manager_getter_rva = 0x1390610u;
constexpr uint32_t hud_post_rva = 0x1CA1CD0u;
constexpr uint32_t hud_allocate_rva = 0x4F97130u;
constexpr uint32_t hud_set_string_rva = 0xC1B970u;
constexpr uint32_t hud_lock_rva = 0x4B40u;
constexpr uint32_t hud_unlock_rva = 0x4D9DAB0u;
constexpr uint32_t hud_ctor_type0_rva = 0x587B1A0u;
constexpr uint32_t hud_ctor_type1_rva = 0x237E6E0u;
constexpr uint32_t hud_ctor_type3_rva = 0x237F7D0u;
constexpr uint32_t hud_ctor_type4_rva = 0x237EA50u;
constexpr uint32_t hud_ctor_type6_rva = 0x237F6F0u;
constexpr uint32_t hud_ctor_type7_rva = 0x237F610u;
constexpr uint32_t hud_ctor_type8_rva = 0x237E7D0u;
constexpr uint32_t hud_ctor_type11_rva = 0x5A7A130u;
constexpr uint32_t hud_ctor_type12_rva = 0x237F0E0u;
constexpr uint32_t prompt_lookup_rva = 0x29E8D30u;
constexpr uint32_t prompt_set_text_rva = 0x508D30u;
constexpr uint32_t picture_create_texture_rva = 0x34BEB0u;
constexpr uint32_t picture_make_dictionary_rva = 0x1D5A370u;
constexpr uint32_t picture_add_texture_rva = 0x5C061F0u;
constexpr uint32_t picture_register_dictionary_rva = 0x1D5A3E0u;
constexpr uint32_t picture_key_exists_rva = 0x1D5A310u;
constexpr uint32_t picture_slot_holders_rva = 0x503F4F0u;
constexpr uint32_t picture_remove_slot_rva = 0x25EFAF0u;
constexpr uint32_t picture_release_texture_rva = 0x4FB0380u;
constexpr uint32_t picture_store_lookup_rva = 0x1A2FED0u;
constexpr uint32_t picture_wrap_rva = 0x4036F20u;
constexpr uint32_t picture_ready_test_rva = 0x13B8A20u;
constexpr uint32_t picture_natural_size_rva = 0x15BE960u;
constexpr uint32_t radio_object_global_rva = 0x4AB5CDF8u;
constexpr uint32_t radio_vtable_rva = 0x61DA110u;
constexpr uint32_t radio_parser_rva = 0x5B23F90u;
constexpr uint32_t radio_reader_rva = 0x2462970u;
constexpr std::size_t radio_entry_size = 0x18u;
constexpr std::size_t radio_max_entries = 64u;
constexpr uint32_t picture_store_rva = 0x0AB42E88u;
constexpr bool enable_picture_path = false;
constexpr uint32_t picture_store_vtable_rva = 0x61CF7C0u;

constexpr uint32_t text_hash_base = 0x4C415250u;
constexpr uint32_t text_hash_first = text_hash_base + 1u;
constexpr std::size_t text_hook_max_entries = 256u;
constexpr std::size_t page_body_max = 4096u;
constexpr uint64_t text_any_table = 0xFFFFFFFEA5B67FD4ull;
constexpr uint32_t text_fixed_settings_hash = 0x4D214AACu;

constexpr uint32_t page_action_a = 0xBECD815Au;
constexpr uint32_t page_action_b = 0x946F81F8u;
constexpr uint32_t page_action_x = 0x2C7A6CD3u;
constexpr uint32_t page_action_y = 0x8980CFABu;
constexpr uint32_t page_action_fifth = 0xB93B4F98u;
constexpr uint32_t page_background_hashes[] = {
    0u,         0x0BE3F066u, 0x9E2894F1u, 0x6F1DB6BCu,
    0x5F9E8F30u, 0x87E45FB3u, 0x750CBA04u,
};

constexpr SymbolSpec hud_symbols[] = {
    {"hud.manager_getter", hud_manager_getter_rva, "48 8B 05 ?? ?? ?? ?? C3"},
    {"hud.post", hud_post_rva, "56 57 55 53 48 83 EC 38 4C 89 C6 45 8B 40 34"},
    {"hud.allocate", hud_allocate_rva, "BA 10 00 00 00 E9"},
    {"hud.set_string", hud_set_string_rva,
     "56 57 48 83 EC 28 48 89 CE 48 89 D1 BA FF FF FF FF"},
    {"hud.lock", hud_lock_rva, "41 57 41 56 56 57 55 53 48 83 EC 28 8B 69 1C"},
    {"hud.unlock", hud_unlock_rva,
     "48 8B 01 FF 49 10 75 2A 49 B8 00 00 00 00 FF FF"},
    {"hud.ctor_type0", hud_ctor_type0_rva, "56 48 83 EC 20 31 D2 48 89 CE E8"},
    {"hud.ctor_type1", hud_ctor_type1_rva,
     "56 48 83 EC 20 BA 01 00 00 00 48 89 CE E8"},
    {"hud.ctor_type3", hud_ctor_type3_rva,
     "56 48 83 EC 20 BA 03 00 00 00 48 89 CE E8"},
    {"hud.ctor_type4", hud_ctor_type4_rva,
     "56 48 83 EC 20 BA 04 00 00 00 48 89 CE E8"},
    {"hud.ctor_type6", hud_ctor_type6_rva,
     "56 48 83 EC 20 BA 06 00 00 00 48 89 CE E8"},
    {"hud.ctor_type7", hud_ctor_type7_rva,
     "56 48 83 EC 20 BA 07 00 00 00 48 89 CE E8"},
    {"hud.ctor_type8", hud_ctor_type8_rva,
     "56 48 83 EC 20 BA 08 00 00 00 48 89 CE E8"},
    {"hud.ctor_type11", hud_ctor_type11_rva,
     "56 48 83 EC 20 BA 0B 00 00 00 48 89 CE E8"},
    {"hud.ctor_type12", hud_ctor_type12_rva,
     "56 48 83 EC 20 BA 0C 00 00 00 48 89 CE E8"},
};

constexpr SymbolSpec prompt_symbols[] = {
    {"prompt.lookup", prompt_lookup_rva, "56 48 83 EC 20 E8"},
    {"prompt.set_text", prompt_set_text_rva, "48 85 C9 74 12 4D 85 C0 75 05 E9"},
};

constexpr SymbolSpec picture_symbols[] = {
    {"picture.create_texture", picture_create_texture_rva,
     "41 57 41 56 41 55 41 54 56 57 55 53 48 83 EC 68"},
    {"picture.make_dictionary", picture_make_dictionary_rva,
     "56 48 83 EC 20 48 89 CE E8"},
    {"picture.add_texture", picture_add_texture_rva,
     "56 57 53 48 83 EC 30 48 89 CF 89 54 24 24"},
    {"picture.register_dictionary", picture_register_dictionary_rva,
     "41 57 41 56 56 57 55 53 48 83 EC 28 48 89 CF 48 8B 09"},
    {"picture.key_exists", picture_key_exists_rva,
     "44 8B 91 98 00 00 00 49 89 D0 48 89 D0 31 D2"},
    {"picture.slot_holders", picture_slot_holders_rva,
     "41 56 56 57 53 48 83 EC 28 89 D6 89 CF E8"},
    {"picture.remove_slot", picture_remove_slot_rva,
     "41 56 56 57 53 48 83 EC 28 48 8B 01 48 89 CF"},
    {"picture.release_texture", picture_release_texture_rva,
     "56 48 83 EC 20 66 B8 FF FF 66 F0 0F C1 41 46"},
};

constexpr SymbolSpec override_symbols[] = {
    {"picture.store_lookup", picture_store_lookup_rva,
     "41 56 56 57 55 53 48 83 EC 60"},
    {"picture.wrap", picture_wrap_rva,
     "41 57 41 56 41 54 56 57 55 53 48 83 EC 60"},
    {"picture.ready_test", picture_ready_test_rva,
     "41 57 41 56 41 55 41 54 56 57 53 48 83 EC 30"},
    {"picture.natural_size", picture_natural_size_rva,
     "56 48 83 EC 20 48 C7 01 00 00 00 00 48 85 D2"},
};

constexpr SymbolSpec page_symbols[] = {
    {"text.lookup", 0x37580D0u, "41 57 41 56 41 55 41 54 56 57 55 53 48 83 EC 78"},
    {"page.alert_manager", 0x53D54B0u, "48 8B 05 41 F9 A4 04 C3"},
    {"page.push", 0x23598B0u, "41 57 41 56 41 54 56 57 55 53 48 83 EC 50"},
    {"page.remove", 0x2358900u, "41 57 41 56 56 57 53 48 83 EC 20"},
    {"page.update", 0x2359A50u, "48 83 EC 28 4C 89 4C 24 20 45 31 C9"},
    {"page.button_event", 0x2358620u,
     "41 57 41 56 41 55 41 54 56 57 55 53 48 83 EC 38"},
};

constexpr SymbolSpec radio_symbols[] = {
    {"radio.parser", radio_parser_rva,
     "56 57 53 48 81 EC C0 00 00 00 48 8D 5C 24 28 48 89 CF"},
    {"radio.reader", radio_reader_rva,
     "66 85 D2 74 11 0F B7 C2 44 39 01 74 12 48 83 C1 18 48 FF C8 75 F2"},
};

constexpr SymbolSpec pause_symbols[] = {
    {"pause.parse_array", 0x4062610u,
     "55 41 57 41 56 41 55 41 54 56 57 53 48 81 EC A8 00 00 00"},
    {"pause.copy_element", 0x40786E0u,
     "41 57 41 56 56 57 53 48 83 EC 20 48 89 CF B9 68 00 00 00"},
    {"pause.insert_after", 0x4FB59E0u,
     "56 57 48 83 EC 28 48 39 CA 74 38 48 89 D6 48 89 CF"},
    {"pause.attach", 0x57E5AB0u,
     "41 57 41 56 56 57 53 48 83 EC 50 80 B9 7E 01 00 00 00"},
    {"pause.send", 0x591110u,
     "56 57 48 83 EC 28 48 8B 01 48 89 D6 48 89 CF"},
    {"pause.route", 0x22BEE30u,
     "56 57 53 48 83 EC 30 48 89 CF 48 89 D6 8B 49 1C"},
};

constexpr SymbolSpec settings_symbols[] = {
    {"settings.section_count", 0x239E0A0u,
     "41 56 56 57 53 48 83 EC 28 48 89 CF 48 8B 89 20 02 00 00"},
    {"settings.row_maker", 0x23A1050u,
     "56 57 53 48 83 EC 20 48 8B 01 48 89 CE 48 85 C0"},
    {"settings.growth", 0x22BE480u,
     "41 56 56 57 53 48 83 EC 28 4C 8D 74 24 20 89 D3"},
    {"settings.section_find", 0x239E120u,
     "56 57 53 48 83 EC 20 48 85 D2 74 0B 48 89 D0"},
    {"settings.value_change", 0x23A7A20u,
     "41 57 41 56 41 55 41 54 56 57 55 53 48 81 EC 38 07 00 00"},
    {"settings.row_refresh", 0x23A39C0u,
     "41 57 41 56 56 57 55 53 48 83 EC 58 48 8B 41 40"},
    {"settings.row_labels", 0x23A36D0u,
     "41 56 56 57 53 48 83 EC 28 48 8B 41 40"},
};

struct DataPointerCheck {
    uint32_t rva;
    uint32_t offset;
    uint32_t value_rva;
};
constexpr DataPointerCheck pause_data_checks[] = {
    {0x6310470u, 0, 0x22CC910u},  
    {0x6317300u, 0, 0x2A85380u},  
    {0x6317340u, 0, 0x2A853D0u},  
    {0x6318160u, 0, 0x2A506A0u},  
};
constexpr DataPointerCheck settings_data_checks[] = {
    {0x61CAE80u, 0, 0x239F170u},    
    {0x61CAE80u, 0x38u, 0x23A39C0u},  
    {0x61CAE80u, 0x40u, 0x23A36D0u},  
    {0x61A2C90u, 0, 0x22B8540u},    
    {0x61A38E0u, 0, 0x22B9440u},    
};

constexpr uint32_t pause_settings_label = 0x2226FB22u;  
constexpr uint32_t pause_row_vtable_rva = 0x6310470u;
constexpr uint32_t pause_focus_gained_rva = 0x6317300u;
constexpr uint32_t pause_focus_lost_rva = 0x6317340u;
constexpr uint32_t pause_event_a_rva = 0x6318160u;
constexpr uint32_t settings_section_title_hash = text_fixed_settings_hash;
constexpr uint32_t settings_display_tab = 0x8CB118F1u;
constexpr uint32_t settings_visual_effects_section = 0x96851F91u;
constexpr uint32_t settings_switch_row_vtable_rva = 0x61CAE80u;
constexpr uint32_t settings_text_vtable_rva = 0x61A2C90u;
constexpr uint32_t settings_text_derived_vtable_rva = 0x61A38E0u;
constexpr std::size_t pause_row_text_label_offset = 0x198u;
constexpr std::size_t pause_row_text_resolved_offset = 0x190u;
constexpr std::size_t row_children_count_offset = 0x16Cu;
constexpr std::size_t row_children_array_offset = 0x170u;
constexpr std::size_t widget_vtable_offset = 0x0u;
constexpr std::size_t settings_row_reference_offset = 0x40u;
constexpr std::size_t settings_row_label_offset = 0x1Cu;
constexpr std::size_t settings_row_help_offset = 0x20u;
constexpr std::size_t settings_row_checked_offset = 0x69u;
constexpr std::size_t settings_rows_tab_offset = 0x22Cu;
constexpr std::size_t settings_sections_count_offset = 0x21Cu;
constexpr std::size_t settings_sections_array_offset = 0x220u;
constexpr std::size_t settings_section_room_offset = 0x0u;
constexpr std::size_t settings_section_count_offset = 0x4u;
constexpr std::size_t settings_section_rows_offset = 0x8u;
constexpr std::size_t settings_section_hash_offset = 0x10u;
constexpr std::size_t settings_section_size = 0x20u;

constexpr uint32_t hud_lock_object_rva = 0xAAD44E0u;  
constexpr std::size_t hud_symbol_count = std::size(hud_symbols);
constexpr std::size_t prompt_symbol_count = std::size(prompt_symbols);
constexpr std::size_t picture_symbol_count = std::size(picture_symbols);
constexpr std::size_t override_symbol_count = std::size(override_symbols);
constexpr std::size_t page_symbol_count = std::size(page_symbols);
constexpr std::size_t radio_symbol_count = std::size(radio_symbols);
constexpr std::size_t pause_symbol_count = std::size(pause_symbols);
constexpr std::size_t settings_symbol_count = std::size(settings_symbols);
constexpr std::size_t pause_data_check_count = std::size(pause_data_checks);
constexpr std::size_t settings_data_check_count = std::size(settings_data_checks);
static_assert(hud_symbol_count == 15u, "the HUD table must cover manager, post, allocator, "
                                      "string setter, lock, unlock and nine constructors");
static_assert(prompt_symbol_count == 2u, "the prompt table covers lookup and plain-text setter");
static_assert(picture_symbol_count == 8u, "the picture table covers create, dictionary, register, "
                                          "exists, slot holders/remove and texture release");
static_assert(override_symbol_count == 4u, "the override table covers store lookup, wrap, ready "
                                           "test and natural size");
static_assert(page_symbol_count == 6u, "the page table covers text lookup, alert manager, push, "
                                       "remove, update and button events");
static_assert(radio_symbol_count == 2u, "the radio table covers the parser and its reader");
static_assert(pause_symbol_count == 6u, "the pause table covers parse/copy/insert, attach, send "
                                        "and route");
static_assert(settings_symbol_count == 7u, "the Settings table covers count, maker, growth, "
                                           "section find, value change and the two row slots");

constexpr uint32_t notice_max_seconds = 60u;
constexpr std::size_t text_max = 255u;

#ifdef _WIN32
constexpr bool picture_decoding_available = true;
#else
constexpr bool picture_decoding_available = false;  
#endif

constexpr std::size_t rec_category = 0x34u;
constexpr std::size_t rec_buttons = 0x38u;
constexpr std::size_t rec_sound_a = 0x3Cu;
constexpr std::size_t rec_sound_b = 0x40u;
constexpr std::size_t rec_type = 0x48u;
constexpr std::size_t rec_seconds = 0x4Cu;

constexpr std::size_t type0_picture_a = 0x60u;
constexpr std::size_t type0_picture_b = 0x98u;
constexpr std::size_t type0_title = 0xD0u;
constexpr std::size_t type1_line_below = 0x58u;
constexpr std::size_t type1_title = 0x60u;
constexpr std::size_t type2_text = 0x60u;
constexpr std::size_t type7_title = 0x60u;
constexpr std::size_t type7_line = 0x70u;
constexpr std::size_t type8_title = 0x58u;
constexpr std::size_t type8_body = 0x60u;
constexpr std::size_t type12_picture = 0x58u;
constexpr std::size_t type12_title = 0x98u;
constexpr std::size_t type12_line = 0xA8u;

template <typename T>
void put(uint8_t* record, std::size_t offset, T value) noexcept
{
    std::memcpy(record + offset, &value, sizeof(value));
}

struct MatchContext {
    const uint8_t* address = nullptr;
    const char* pattern = nullptr;
    bool equal = false;
};

bool is_hex_digit(char c) noexcept
{
    return (c >= '0' && c <= '9') || (c >= 'a' && c <= 'f') || (c >= 'A' && c <= 'F');
}

int hex_value(char c) noexcept
{
    if (c >= '0' && c <= '9')
        return c - '0';
    if (c >= 'a' && c <= 'f')
        return c - 'a' + 10;
    return c - 'A' + 10;
}

void match_thunk(void* user)
{
    auto& ctx = *static_cast<MatchContext*>(user);
    const char* p = ctx.pattern;
    std::size_t i = 0;
    while (*p) {
        while (*p == ' ')
            ++p;
        if (!*p)
            break;
        if (p[0] == '?' && p[1] == '?') {
            ++i;
            p += 2;
        } else if (is_hex_digit(p[0]) && p[1] && is_hex_digit(p[1])) {
            const auto expected =
                static_cast<uint8_t>((hex_value(p[0]) << 4) | hex_value(p[1]));
            if (ctx.address[i] != expected)
                return;
            ++i;
            p += 2;
        } else {
            return;
        }
    }
    ctx.equal = true;
}

std::size_t pattern_length(const char* pattern) noexcept
{
    std::size_t count = 0;
    const char* p = pattern;
    while (*p) {
        while (*p == ' ')
            ++p;
        if (!*p)
            break;
        if (p[0] == '?' && p[1] == '?')
            p += 2;
        else if (is_hex_digit(p[0]) && p[1] && is_hex_digit(p[1]))
            p += 2;
        else
            return 0u;
        ++count;
    }
    return count;
}

bool pattern_matches(const void* address, const char* pattern) noexcept
{
    if (!address || !pattern)
        return false;
    MatchContext ctx{static_cast<const uint8_t*>(address), pattern, false};
    const auto report = invoke_guarded(match_thunk, &ctx);
    return !report.faulted && ctx.equal;
}

struct TextProbe {
    const char* source = nullptr;
    std::array<char, text_max + 1u> bytes{};
    std::size_t length = 0u;
    bool terminated = false;
};

void text_probe_thunk(void* user)
{
    auto& probe = *static_cast<TextProbe*>(user);
    for (std::size_t i = 0; i < probe.bytes.size(); ++i) {
        const char c = probe.source[i];
        if (c == '\0') {
            probe.length = i;
            probe.terminated = true;
            return;
        }
        probe.bytes[i] = c;
    }
}

bool read_text(const char* source, std::string& out) noexcept
{
    out.clear();
    if (!source)
        return true;
    TextProbe probe{};
    probe.source = source;
    if (invoke_guarded(text_probe_thunk, &probe).faulted || !probe.terminated)
        return false;
    for (std::size_t i = 0; i < probe.length; ++i) {
        const auto c = static_cast<unsigned char>(probe.bytes[i]);
        if (c < 0x20u || c == 0x7Fu)
            return false;
    }
    try {
        out.assign(probe.bytes.data(), probe.length);
    } catch (...) {
        return false;
    }
    return true;
}

struct PathProbe {
    const char* source = nullptr;
    std::array<char, 1024> bytes{};
    std::size_t length = 0u;
    bool terminated = false;
};

void path_probe_thunk(void* user)
{
    auto& probe = *static_cast<PathProbe*>(user);
    for (std::size_t i = 0; i < probe.bytes.size(); ++i) {
        const char c = probe.source[i];
        if (c == '\0') {
            probe.length = i;
            probe.terminated = true;
            return;
        }
        probe.bytes[i] = c;
    }
}

bool read_path_text(const char* source, std::string& out) noexcept
{
    out.clear();
    if (!source)
        return false;
    PathProbe probe{};
    probe.source = source;
    if (invoke_guarded(path_probe_thunk, &probe).faulted || !probe.terminated)
        return false;
    for (std::size_t i = 0; i < probe.length; ++i) {
        const auto c = static_cast<unsigned char>(probe.bytes[i]);
        if (c < 0x20u || c == 0x7Fu)
            return false;
    }
    try {
        out.assign(probe.bytes.data(), probe.length);
    } catch (...) {
        return false;
    }
    return true;
}

bool valid_picture_path(
    const GameUiRuntime& runtime,
    const char* path,
    std::string& canonical_out) noexcept
{
    std::string text;
    if (!read_path_text(path, text) || text.empty())
        return false;

    const auto dot = text.find_last_of('.');
    if (dot == std::string::npos)
        return false;
    std::string extension = text.substr(dot + 1u);
    for (char& c : extension)
        c = static_cast<char>(std::tolower(static_cast<unsigned char>(c)));
    if (extension != "png" && extension != "jpg" && extension != "jpeg" &&
        extension != "bmp" && extension != "gif")
        return false;

    try {
        const auto to_path = [](std::string_view text) {
            return std::filesystem::path(
                std::u8string(reinterpret_cast<const char8_t*>(text.data()), text.size()));
        };
        const std::filesystem::path base = std::filesystem::weakly_canonical(
            to_path(runtime.scripts_dir));
        std::filesystem::path candidate = to_path(text);
        if (candidate.is_relative())
            candidate = base / candidate;
        candidate = std::filesystem::weakly_canonical(candidate);

        std::error_code ec;
        const auto rel = std::filesystem::relative(candidate, base, ec);
        if (ec || rel.empty())
            return false;
        for (const auto& part : rel) {
            if (part == "..")
                return false;
        }
        if (!std::filesystem::is_regular_file(candidate, ec) || ec)
            return false;
        const auto size = std::filesystem::file_size(candidate, ec);
        if (ec || size == 0u || size > 8u * 1024u * 1024u)
            return false;
        const auto utf8 = candidate.u8string();
        canonical_out.assign(utf8.begin(), utf8.end());
        return true;
    } catch (...) {
        return false;
    }
}



uint64_t picture_key_for_name(std::string_view name) noexcept
{
    constexpr uint64_t c1 = 0x87C37B91114253D5ull;
    constexpr uint64_t c2 = 0x4CF5AD432745937Full;
    const auto rotl = [](uint64_t x, unsigned r) { return (x << r) | (x >> (64u - r)); };
    const auto fmix = [](uint64_t k) {
        k ^= k >> 33u;
        k *= 0xFF51AFD7ED558CCDull;
        k ^= k >> 33u;
        k *= 0xC4CEB9FE1A85EC53ull;
        k ^= k >> 33u;
        return k;
    };
    const auto byte_at = [name](std::size_t i) -> uint8_t {
        char c = name[i];
        if (c >= 'A' && c <= 'Z')
            c = static_cast<char>(c - 'A' + 'a');
        else if (c == '\\')
            c = '/';
        return static_cast<uint8_t>(c);
    };

    uint64_t h1 = 0u;
    uint64_t h2 = 0u;
    const std::size_t length = name.size();
    const std::size_t blocks = length / 16u;
    for (std::size_t i = 0; i < blocks; ++i) {
        uint64_t k1 = 0u;
        uint64_t k2 = 0u;
        for (std::size_t b = 0; b < 8u; ++b) {
            k1 |= static_cast<uint64_t>(byte_at(i * 16u + b)) << (b * 8u);
            k2 |= static_cast<uint64_t>(byte_at(i * 16u + 8u + b)) << (b * 8u);
        }
        k1 *= c1;
        k1 = rotl(k1, 31u);
        k1 *= c2;
        h1 ^= k1;
        h1 = rotl(h1, 27u);
        h1 += h2;
        h1 = h1 * 5u + 0x52DCE729u;
        k2 *= c2;
        k2 = rotl(k2, 33u);
        k2 *= c1;
        h2 ^= k2;
        h2 = rotl(h2, 31u);
        h2 += h1;
        h2 = h2 * 5u + 0x38495AB5u;
    }

    const std::size_t tail = length - blocks * 16u;
    uint64_t k1 = 0u;
    uint64_t k2 = 0u;
    for (std::size_t i = tail; i > 8u; --i)
        k2 ^= static_cast<uint64_t>(byte_at(blocks * 16u + i - 1u)) << ((i - 9u) * 8u);
    if (tail > 8u) {
        k2 *= c2;
        k2 = rotl(k2, 33u);
        k2 *= c1;
        h2 ^= k2;
    }
    const std::size_t low = tail < 8u ? tail : 8u;
    for (std::size_t i = low; i > 0u; --i)
        k1 ^= static_cast<uint64_t>(byte_at(blocks * 16u + i - 1u)) << ((i - 1u) * 8u);
    if (low > 0u) {
        k1 *= c1;
        k1 = rotl(k1, 31u);
        k1 *= c2;
        h1 ^= k1;
    }

    h1 ^= static_cast<uint64_t>(length);
    h2 ^= static_cast<uint64_t>(length);
    h1 += h2;
    h2 += h1;
    h1 = fmix(h1);
    h2 = fmix(h2);
    h1 += h2;
    h2 += h1;
    return h1;
}

#ifdef _WIN32
bool decode_picture_file(
    const std::string& utf8_path,
    std::vector<uint8_t>& rgba,
    uint32_t& width,
    uint32_t& height) noexcept
{
    rgba.clear();
    width = 0u;
    height = 0u;

    IWICImagingFactory* factory = nullptr;
    IWICBitmapDecoder* decoder = nullptr;
    IWICBitmapFrameDecode* frame = nullptr;
    IWICFormatConverter* converter = nullptr;
    const auto release = [&]() {
        if (converter)
            converter->Release();
        if (frame)
            frame->Release();
        if (decoder)
            decoder->Release();
        if (factory)
            factory->Release();
    };

    try {
        static std::once_flag com_once;
        std::call_once(com_once, []() { (void)CoInitializeEx(nullptr, COINIT_MULTITHREADED); });
        const std::filesystem::path native(
            std::u8string(reinterpret_cast<const char8_t*>(utf8_path.data()), utf8_path.size()));
        if (FAILED(CoCreateInstance(CLSID_WICImagingFactory, nullptr, CLSCTX_INPROC_SERVER,
                                    IID_PPV_ARGS(&factory))) ||
            !factory)
            return false;
        if (FAILED(factory->CreateDecoderFromFilename(native.c_str(), nullptr, GENERIC_READ,
                                                      WICDecodeMetadataCacheOnDemand, &decoder)) ||
            !decoder)
            return false;
        if (FAILED(decoder->GetFrame(0u, &frame)) || !frame)
            return false;
        if (FAILED(factory->CreateFormatConverter(&converter)) || !converter)
            return false;
        if (FAILED(converter->Initialize(frame, GUID_WICPixelFormat32bppRGBA,
                                         WICBitmapDitherTypeNone, nullptr, 0.0,
                                         WICBitmapPaletteTypeCustom)))
            return false;
        UINT w = 0u;
        UINT h = 0u;
        if (FAILED(converter->GetSize(&w, &h)) || w == 0u || h == 0u || w > 2048u ||
            h > 2048u)
            return false;
        const UINT stride = w * 4u;
        const UINT size = stride * h;
        rgba.resize(size);
        if (FAILED(converter->CopyPixels(nullptr, stride, size, rgba.data())))
            return false;
        width = w;
        height = h;
        release();
        return true;
    } catch (...) {
        release();
        return false;
    }
}
#else
bool decode_picture_file(
    const std::string&,
    std::vector<uint8_t>& rgba,
    uint32_t& width,
    uint32_t& height) noexcept
{
    rgba.clear();
    width = 0u;
    height = 0u;
    return false;
}
#endif




struct TextEntry {
    const void* const* vtable;
    const char* text;
};

bool VISE_CALL text_entry_get(TextEntry* entry, int, void* record) noexcept
{
    if (!entry || !entry->text || !record)
        return false;
    *reinterpret_cast<const char**>(static_cast<uint8_t*>(record) + 0x18u) = entry->text;
    return true;
}

bool VISE_CALL text_entry_other(TextEntry*, int, void*) noexcept
{
    return false;
}

const void* const g_text_entry_vtable[6] = {
    reinterpret_cast<const void*>(&text_entry_other),
    reinterpret_cast<const void*>(&text_entry_get),
    reinterpret_cast<const void*>(&text_entry_other),
    reinterpret_cast<const void*>(&text_entry_other),
    reinterpret_cast<const void*>(&text_entry_other),
    reinterpret_cast<const void*>(&text_entry_other),
};

class TextHook {
public:
    static TextHook& instance() noexcept
    {
        static TextHook hook;
        return hook;
    }

    uint32_t add(std::string_view text) noexcept
    {
        if (text.empty() || text.size() > text_max)
            return 0u;
        for (const char c : text) {
            const auto byte = static_cast<unsigned char>(c);
            if (byte < 0x20u || byte == 0x7Fu)
                return 0u;
        }
        try {
            std::lock_guard<std::mutex> guard(mutex_);
            for (std::size_t i = 0; i < text_hook_max_entries; ++i) {
                const uint32_t hash = hashes_[i].load(std::memory_order_acquire);
                if (hash != 0u && slots_[i].text == text)
                    return hash;
            }
            for (std::size_t i = 0; i < text_hook_max_entries; ++i) {
                if (hashes_[i].load(std::memory_order_acquire) != 0u)
                    continue;
                slots_[i].text.assign(text.begin(), text.end());
                slots_[i].entry.vtable = g_text_entry_vtable;
                slots_[i].entry.text = slots_[i].text.c_str();
                const uint32_t hash = text_hash_first + static_cast<uint32_t>(i);
                hashes_[i].store(hash, std::memory_order_release);
                return hash;
            }
        } catch (...) {
        }
        return 0u;
    }

    void* lookup(uint32_t hash) noexcept
    {
        if (hash == text_fixed_settings_hash) {
            for (std::size_t i = 0; i < fixed_max; ++i) {
                if (fixed_hashes_[i].load(std::memory_order_acquire) == hash)
                    return &fixed_slots_[i].entry;
            }
        }
        if (hash < text_hash_first || hash >= text_hash_first + text_hook_max_entries)
            return nullptr;
        const std::size_t index = hash - text_hash_first;
        if (hashes_[index].load(std::memory_order_acquire) != hash)
            return nullptr;
        return &slots_[index].entry;
    }

    bool add_fixed(uint32_t hash, std::string_view text) noexcept
    {
        if (hash != text_fixed_settings_hash || text.empty() || text.size() > text_max)
            return false;
        for (const char c : text) {
            const auto byte = static_cast<unsigned char>(c);
            if (byte < 0x20u || byte == 0x7Fu)
                return false;
        }
        try {
            std::lock_guard<std::mutex> guard(mutex_);
            for (std::size_t i = 0; i < fixed_max; ++i) {
                if (fixed_hashes_[i].load(std::memory_order_acquire) == hash) {
                    std::memcpy(fixed_slots_[i].text.data(), text.data(), text.size());
                    fixed_slots_[i].text[text.size()] = '\0';
                    fixed_slots_[i].entry.text = fixed_slots_[i].text.data();
                    return true;
                }
            }
            for (std::size_t i = 0; i < fixed_max; ++i) {
                if (fixed_hashes_[i].load(std::memory_order_acquire) != 0u)
                    continue;
                std::memcpy(fixed_slots_[i].text.data(), text.data(), text.size());
                fixed_slots_[i].text[text.size()] = '\0';
                fixed_slots_[i].entry.vtable = g_text_entry_vtable;
                fixed_slots_[i].entry.text = fixed_slots_[i].text.data();
                fixed_hashes_[i].store(hash, std::memory_order_release);
                return true;
            }
        } catch (...) {
        }
        return false;
    }

    bool is_ours(uint32_t hash) noexcept
    {
        return lookup(hash) != nullptr;
    }

    void reset() noexcept
    {
        std::lock_guard<std::mutex> guard(mutex_);
        for (std::size_t i = 0; i < text_hook_max_entries; ++i) {
            hashes_[i].store(0u, std::memory_order_release);
            slots_[i].text.clear();
            slots_[i].entry = {};
        }
        for (std::size_t i = 0; i < fixed_max; ++i) {
            fixed_hashes_[i].store(0u, std::memory_order_release);
            fixed_slots_[i].text.fill('\0');
            fixed_slots_[i].entry = {};
        }
    }

private:
    static constexpr std::size_t fixed_max = 2u;
    struct Slot {
        std::string text;
        TextEntry entry{};
    };
    struct FixedSlot {
        std::array<char, text_max + 1u> text{};
        TextEntry entry{};
    };
    std::array<std::atomic<uint32_t>, text_hook_max_entries> hashes_{};
    std::array<Slot, text_hook_max_entries> slots_{};
    std::array<std::atomic<uint32_t>, fixed_max> fixed_hashes_{};
    std::array<FixedSlot, fixed_max> fixed_slots_{};
    std::mutex mutex_;
};

constexpr std::size_t page_max_handles = 8u;

struct PageEntry {
    uint64_t handle = 0u;
    uint32_t heading = 0u;
    int32_t action = 0;
};

class PageEvents {
public:
    static PageEvents& instance() noexcept
    {
        static PageEvents events;
        return events;
    }

    bool add(uint64_t handle, uint32_t heading) noexcept
    {
        if (handle == 0u)
            return false;
        std::lock_guard<std::mutex> guard(mutex_);
        for (auto& entry : pages_) {
            if (entry.handle == handle) {
                entry.heading = heading;
                entry.action = 0;
                return true;
            }
        }
        for (auto& entry : pages_) {
            if (entry.handle == 0u) {
                entry = {handle, heading, 0};
                return true;
            }
        }
        return false;
    }

    bool remove(uint64_t handle) noexcept
    {
        std::lock_guard<std::mutex> guard(mutex_);
        for (auto& entry : pages_) {
            if (entry.handle == handle) {
                entry = {};
                return true;
            }
        }
        return false;
    }

    void record(uint64_t handle, uint32_t action_hash) noexcept
    {
        int32_t slot = 0;
        if (action_hash == page_action_a)
            slot = 1;
        else if (action_hash == page_action_b)
            slot = 2;
        else if (action_hash == page_action_x)
            slot = 3;
        else if (action_hash == page_action_y)
            slot = 4;
        else if (action_hash == page_action_fifth)
            slot = 5;
        else
            return;
        std::lock_guard<std::mutex> guard(mutex_);
        for (auto& entry : pages_) {
            if (entry.handle == handle) {
                entry.action = slot;
                return;
            }
        }
    }

    int32_t take(uint64_t handle) noexcept
    {
        std::lock_guard<std::mutex> guard(mutex_);
        for (auto& entry : pages_) {
            if (entry.handle == handle) {
                const int32_t action = entry.action;
                entry.action = 0;
                return action;
            }
        }
        return -1;
    }

    bool heading(uint64_t handle, uint32_t& out) noexcept
    {
        std::lock_guard<std::mutex> guard(mutex_);
        for (const auto& entry : pages_) {
            if (entry.handle == handle) {
                out = entry.heading;
                return true;
            }
        }
        return false;
    }

    void set_heading(uint64_t handle, uint32_t heading) noexcept
    {
        std::lock_guard<std::mutex> guard(mutex_);
        for (auto& entry : pages_) {
            if (entry.handle == handle) {
                entry.heading = heading;
                return;
            }
        }
    }

    void reset() noexcept
    {
        std::lock_guard<std::mutex> guard(mutex_);
        pages_.fill({});
    }

private:
    std::array<PageEntry, page_max_handles> pages_{};
    std::mutex mutex_;
};

std::atomic<void*> g_text_original{nullptr};
std::atomic<void*> g_button_original{nullptr};

using TextLookupFn = void* (*)(void*, uint32_t, uint8_t, void*);
using ButtonEventFn = void (*)(void*, void*);

struct LongTextProbe {
    const char* source = nullptr;
    std::array<char, page_body_max + 1u> bytes{};
    std::size_t length = 0u;
    bool terminated = false;
};

void long_text_probe_thunk(void* user)
{
    auto& probe = *static_cast<LongTextProbe*>(user);
    for (std::size_t i = 0; i < probe.bytes.size(); ++i) {
        const char c = probe.source[i];
        if (c == '\0') {
            probe.length = i;
            probe.terminated = true;
            return;
        }
        probe.bytes[i] = c;
    }
}

bool read_page_text(const char* source, std::string& out) noexcept
{
    out.clear();
    if (!source)
        return true;
    LongTextProbe probe{};
    probe.source = source;
    if (invoke_guarded(long_text_probe_thunk, &probe).faulted || !probe.terminated)
        return false;
    try {
        out.assign(probe.bytes.data(), probe.length);
    } catch (...) {
        return false;
    }
    return true;
}



struct LockCall {
    void (*fn)(void*) = nullptr;
    void* lock = nullptr;
};

void lock_thunk(void* user)
{
    const auto& call = *static_cast<const LockCall*>(user);
    call.fn(call.lock);
}

bool call_lock(const GameUiRuntime& runtime, bool take) noexcept
{
    const auto fn = take ? runtime.game.lock : runtime.game.unlock;
    if (!fn || !runtime.game.native_lock)
        return false;
    LockCall call{fn, runtime.game.native_lock};
    return !invoke_guarded(lock_thunk, &call).faulted;
}

void report(GameUiRuntime& runtime, const char* what) noexcept
{
    if (!runtime.log)
        return;
    try {
        runtime.log(runtime.log_user, what);
    } catch (...) {
    }
}

void refresh_game_ui_status(GameUiRuntime& runtime) noexcept
{
    const char* pause_state = runtime.pause_ready
                                  ? "ready"
                                  : (runtime.pause_symbols_ok ? "symbols_ok" : "not_supported");
    const char* settings_state =
        runtime.settings_ready
            ? "ready"
            : (runtime.settings_symbols_ok ? "symbols_ok" : "not_supported");
    char menu_status[96] = {};
    if (std::strcmp(pause_state, "not_supported") == 0 &&
        std::strcmp(settings_state, "not_supported") == 0) {
        std::snprintf(menu_status, sizeof(menu_status), "pause/settings=not_supported");
    } else if (std::strcmp(pause_state, settings_state) == 0) {
        std::snprintf(menu_status, sizeof(menu_status), "pause/settings=%s", pause_state);
    } else {
        std::snprintf(menu_status, sizeof(menu_status), "pause=%s; settings=%s", pause_state,
                      settings_state);
    }

    std::array<char, 768> status{};
    std::snprintf(
        status.data(), status.size(),
        "hud=%s (types 0,1,3,4,6,7,8,11,12; verified %u of %u); "
        "prompt=%s (verified %u of %u); groups=prompts; "
        "pictures=%s (verified %u of %u, override=%s); pages=%s (verified %u of %u); "
        "radio=%s (verified %u of %u); phone=not_supported; %s",
        runtime.hud_ready ? "ready" : "unavailable", runtime.status_hud_verified,
        static_cast<unsigned>(hud_symbol_count),
        runtime.prompt_ready ? "ready" : "unavailable", runtime.status_prompt_verified,
        static_cast<unsigned>(prompt_symbol_count),
        runtime.picture_ready ? "ready" : "unavailable", runtime.status_picture_verified,
        static_cast<unsigned>(picture_symbol_count),
        runtime.picture_override_symbols_ok ? "symbols_ok" : "unavailable",
        runtime.page_symbols_ok ? "symbols_ok" : "unavailable", runtime.status_page_verified,
        static_cast<unsigned>(page_symbol_count),
        runtime.radio_symbols_ok ? "symbols_ok" : "unavailable", runtime.status_radio_verified,
        static_cast<unsigned>(radio_symbol_count), menu_status);
    runtime.status_text = status;
}

bool hud_usable(const GameUiRuntime& runtime) noexcept
{
    return runtime.hud_ready && !runtime.hud_disabled.load(std::memory_order_acquire) &&
           runtime.thread_ready && runtime.thread_ready();
}

bool prompt_usable(GameUiRuntime& runtime) noexcept
{
    if (!runtime.prompt_ready || runtime.prompt_disabled.load(std::memory_order_acquire) ||
        !runtime.script_ready || !runtime.script_ready() || !runtime.natives)
        return false;
    constexpr uint64_t required[] = {
        gameui_prompt_register_begin_hash,   gameui_prompt_set_control_action_hash,
        gameui_prompt_set_type_hash,         gameui_prompt_set_standard_mode_hash,
        gameui_prompt_end_registration_hash, gameui_prompt_is_just_pressed_hash,
        gameui_prompt_delete_hash,
    };
    for (const uint64_t hash : required) {
        if (!runtime.natives->contains(hash))
            return false;
    }
    return true;
}

vise_status_t invoke_native(
    GameUiRuntime& runtime,
    uint64_t hash,
    NativeCallContext& ctx) noexcept
{
    if (!runtime.natives)
        return VISE_ERR_NOT_SUPPORTED;
    return runtime.natives->invoke(hash, ctx);
}

struct NoticeSpec {
    uint32_t type = 0u;
    uint32_t record_size = 0u;
    float seconds = 0.0f;
    uint32_t category = 0u;
};

bool notice_spec(int32_t kind, NoticeSpec& out) noexcept
{
    switch (kind) {
    case VISE_GAMEUI_NOTICE_TIP:
        out = {4u, 0x68u, 7.5f, 0xEDE11BCFu};
        return true;
    case VISE_GAMEUI_NOTICE_TOAST:
        out = {11u, 0x68u, 5.0f, 0u};
        return true;
    case VISE_GAMEUI_NOTICE_BANNER:
        out = {0u, 0xD8u, 4.0f, 0xB603BEDAu};
        return true;
    case VISE_GAMEUI_NOTICE_BIG:
        out = {1u, 0x70u, 4.0f, 0u};
        return true;
    case VISE_GAMEUI_NOTICE_CARD:
        out = {12u, 0xC8u, 5.0f, 0x33104E7Cu};
        return true;
    case VISE_GAMEUI_NOTICE_CHOICE:
        out = {7u, 0xF8u, 8.0f, 0xF77A5ECEu};
        return true;
    default:
        return false;
    }
}

bool hud_spec(int32_t type, NoticeSpec& out) noexcept
{
    switch (type) {
    case 0: out = {0u, 0xD8u, 4.0f, 0xB603BEDAu}; return true;
    case 1: out = {1u, 0x70u, 4.0f, 0u}; return true;
    case 3: out = {3u, 0x80u, 4.0f, 0u}; return true;
    case 4: out = {4u, 0x68u, 7.5f, 0xEDE11BCFu}; return true;
    case 6: out = {6u, 0x70u, 4.0f, 0u}; return true;
    case 7: out = {7u, 0xF8u, 8.0f, 0xF77A5ECEu}; return true;
    case 8: out = {8u, 0x88u, 4.0f, 0u}; return true;
    case 11: out = {11u, 0x68u, 5.0f, 0u}; return true;
    case 12: out = {12u, 0xC8u, 5.0f, 0x33104E7Cu}; return true;
    default: return false;  
    }
}

struct BuildNotice {
    const GameUiGame* game = nullptr;
    GameUiRuntime* runtime = nullptr;
    NoticeSpec spec{};
    uint64_t picture = 0u;
    const char* title = nullptr;
    const char* body = nullptr;
    uint32_t id = 0u;
    bool built = false;
};

bool picture_texture_hash(
    GameUiRuntime& runtime,
    uint64_t key,
    uint32_t& texture_hash) noexcept
{
    std::lock_guard<std::mutex> guard(runtime.picture_mutex);
    for (const auto& entry : runtime.pictures) {
        if (entry.key == key) {
            texture_hash = entry.texture_hash;
            return true;
        }
    }
    return false;
}

void build_notice_thunk(void* user)
{
    auto& build = *static_cast<BuildNotice*>(user);
    const GameUiGame& game = *build.game;
    void* const manager = game.message_manager();
    if (!manager)
        return;

    void* (*ctor)(void*) = nullptr;
    switch (build.spec.type) {
    case 0u: ctor = game.ctor_type0; break;
    case 1u: ctor = game.ctor_type1; break;
    case 3u: ctor = game.ctor_type3; break;
    case 4u: ctor = game.ctor_type4; break;
    case 6u: ctor = game.ctor_type6; break;
    case 7u: ctor = game.ctor_type7; break;
    case 8u: ctor = game.ctor_type8; break;
    case 11u: ctor = game.ctor_type11; break;
    case 12u: ctor = game.ctor_type12; break;
    default: return;
    }
    if (!ctor)
        return;

    auto* const record = static_cast<uint8_t*>(game.allocate(build.spec.record_size));
    if (!record)
        return;
    ctor(record);

    put<uint32_t>(record, rec_category, build.spec.category);
    put<uint32_t>(record, rec_buttons, 0u);
    put<uint32_t>(record, rec_sound_a, 0u);
    put<uint32_t>(record, rec_sound_b, 0u);
    put<uint32_t>(record, rec_type, build.spec.type);
    put<float>(record, rec_seconds, build.spec.seconds);

    const bool has_title = build.title && build.title[0] != '\0';
    const bool has_body = build.body && build.body[0] != '\0';

    switch (build.spec.type) {
    case 0u: {
        const char* const text = has_title ? build.title : build.body;
        if (text && text[0])
            game.set_string(record + type0_title, text);
        if (build.picture != 0u) {
            put<uint64_t>(record, type0_picture_a, build.picture);
            put<uint64_t>(record, type0_picture_b, build.picture);
        }
        break;
    }
    case 1u: {
        const char* const primary = has_title ? build.title : build.body;
        if (primary && primary[0])
            game.set_string(record + type1_title, primary);
        if (has_title && has_body)
            game.set_string(record + type1_line_below, build.body);
        break;
    }
    case 3u:
    case 4u:
    case 6u:
    case 11u: {
        const char* const text = has_body ? build.body : build.title;
        if (text && text[0])
            game.set_string(record + type2_text, text);
        break;
    }
    case 7u: {
        if (has_title)
            game.set_string(record + type7_title, build.title);
        if (has_body)
            game.set_string(record + type7_line, build.body);
        break;
    }
    case 8u: {
        if (has_title)
            game.set_string(record + type8_title, build.title);
        if (has_body)
            game.set_string(record + type8_body, build.body);
        break;
    }
    case 12u: {
        if (has_title)
            game.set_string(record + type12_title, build.title);
        if (has_body)
            game.set_string(record + type12_line, build.body);
        if (build.picture != 0u) {
            uint32_t texture_hash = 0u;
            if (build.runtime &&
                picture_texture_hash(*build.runtime, build.picture, texture_hash)) {
                put<uint64_t>(record, type12_picture, 0u);
                put<uint64_t>(record, 0x60u, build.picture);
                put<uint32_t>(record, 0x68u, texture_hash);
            } else {
                put<uint64_t>(record, type12_picture, build.picture);
            }
        }
        break;
    }
    default:
        return;
    }

    build.id = game.post(manager, build.spec.type, record);
    build.built = true;
}

struct CreatedPrompts {
    std::array<uint32_t, 4> ids{};
    uint32_t count = 0u;
};

void delete_created_prompts(GameUiRuntime& runtime, CreatedPrompts& prompts) noexcept;
vise_status_t prompt_create_impl(
    GameUiRuntime& runtime,
    const char* desc,
    bool track,
    uint32_t* out_id) noexcept;
vise_status_t prompt_pressed_raw(
    GameUiRuntime& runtime,
    uint32_t id,
    int32_t* out_pressed) noexcept;

vise_status_t post_notice_impl(
    GameUiRuntime& runtime,
    NoticeSpec spec,
    const char* title,
    const char* body,
    uint64_t picture,
    float seconds,
    const char* const* answers,
    uint32_t answer_count,
    uint32_t* out_id) noexcept
{
    if (!out_id)
        return VISE_ERR_INVALID_ARG;
    *out_id = 0u;

    std::string title_text;
    std::string body_text;
    if (!read_text(title, title_text) || !read_text(body, body_text))
        return VISE_ERR_INVALID_ARG;
    if (title_text.empty() && body_text.empty())
        return VISE_ERR_INVALID_ARG;

    if (!std::isfinite(seconds) || seconds > static_cast<float>(notice_max_seconds))
        return VISE_ERR_INVALID_ARG;
    if (seconds > 0.0f)
        spec.seconds = seconds;

    CreatedPrompts prompts{};
    if (answer_count > 0u) {
        if (spec.type != 7u || !answers || answer_count > 4u)
            return VISE_ERR_INVALID_ARG;
        if (!prompt_usable(runtime))
            return runtime.prompt_ready ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;
        for (uint32_t i = 0; i < answer_count; ++i) {
            std::string label;
            if (!read_text(answers[i], label) || label.empty()) {
                delete_created_prompts(runtime, prompts);
                return VISE_ERR_INVALID_ARG;
            }
            uint32_t prompt_id = 0u;
            if (prompt_create_impl(runtime, label.c_str(), false, &prompt_id) != VISE_OK) {
                delete_created_prompts(runtime, prompts);
                return VISE_ERR_INTERNAL;
            }
            prompts.ids[prompts.count++] = prompt_id;
        }
    }

    if (!hud_usable(runtime)) {
        delete_created_prompts(runtime, prompts);
        return runtime.hud_ready ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;
    }

    if (!call_lock(runtime, true)) {
        delete_created_prompts(runtime, prompts);
        runtime.hud_disabled.store(true, std::memory_order_release);
        report(runtime, "game ui: HUD lock faulted; notices are off until the game restarts");
        return VISE_ERR_INTERNAL;
    }

    BuildNotice build{};
    build.game = &runtime.game;
    build.runtime = &runtime;
    build.spec = spec;
    build.picture = picture;
    build.title = title_text.c_str();
    build.body = body_text.c_str();
    const auto build_report = invoke_guarded(build_notice_thunk, &build);

    if (!call_lock(runtime, false)) {
        delete_created_prompts(runtime, prompts);
        runtime.hud_disabled.store(true, std::memory_order_release);
        report(runtime, "game ui: HUD unlock faulted; notices are off until the game restarts");
        return VISE_ERR_INTERNAL;
    }
    if (build_report.faulted) {
        delete_created_prompts(runtime, prompts);
        runtime.hud_disabled.store(true, std::memory_order_release);
        report(runtime, "game ui: HUD message build faulted; notices are off until the game restarts");
        return VISE_ERR_INTERNAL;
    }
    if (!build.built || build.id == 0u) {
        delete_created_prompts(runtime, prompts);
        return VISE_ERR_INTERNAL;  
    }

    {
        std::lock_guard<std::mutex> guard(runtime.track_mutex);
        auto slot = std::find_if(runtime.notices.begin(), runtime.notices.end(),
                                 [](const GameUiRuntime::NoticeEntry& entry) {
                                     return entry.id == 0u;
                                 });
        if (slot != runtime.notices.end())
            *slot = {build.id, spec.type, prompts.count, prompts.ids};
        else
            delete_created_prompts(runtime, prompts);
    }
    *out_id = build.id;
    return VISE_OK;
}

vise_status_t notice_show_impl(
    GameUiRuntime& runtime,
    int32_t kind,
    const char* title,
    const char* body,
    uint64_t picture,
    float seconds,
    const char* const* answers,
    uint32_t answer_count,
    uint32_t* out_id) noexcept
{
    NoticeSpec spec{};
    if (!notice_spec(kind, spec))
        return VISE_ERR_NOT_SUPPORTED;
    return post_notice_impl(runtime, spec, title, body, picture, seconds, answers, answer_count,
                            out_id);
}

vise_status_t hud_show_impl(
    GameUiRuntime& runtime,
    int32_t type,
    const char* title,
    const char* body,
    uint64_t picture,
    float seconds,
    const char* const* answers,
    uint32_t answer_count,
    uint32_t* out_id) noexcept
{
    if (type == 2)
        return VISE_ERR_NOT_SUPPORTED;  
    NoticeSpec spec{};
    if (!hud_spec(type, spec))
        return VISE_ERR_NOT_SUPPORTED;
    return post_notice_impl(runtime, spec, title, body, picture, seconds, answers, answer_count,
                            out_id);
}

vise_status_t notice_cancel_impl(GameUiRuntime& runtime, uint32_t id) noexcept
{
    if (id == 0u)
        return VISE_ERR_INVALID_ARG;
    if (!runtime.thread_ready || !runtime.thread_ready())
        return VISE_ERR_UNAVAILABLE;

    uint32_t type = 0u;
    CreatedPrompts prompts{};
    bool found = false;
    {
        std::lock_guard<std::mutex> guard(runtime.track_mutex);
        for (auto& entry : runtime.notices) {
            if (entry.id == id) {
                type = entry.type;
                prompts.count = entry.prompt_count;
                prompts.ids = entry.prompts;
                entry = {};
                found = true;
                break;
            }
        }
    }
    if (found) {
        delete_created_prompts(runtime, prompts);
        NativeCallContext ctx{};
        ctx.push_i32(static_cast<int32_t>(type));
        ctx.push_i32(static_cast<int32_t>(id));
        const vise_status_t status =
            invoke_native(runtime, gameui_clear_message_request_hash, ctx);
        if (status != VISE_OK) {
            std::lock_guard<std::mutex> guard(runtime.track_mutex);
            for (auto& entry : runtime.notices) {
                if (entry.id == 0u) {
                    entry = {id, type, prompts.count, prompts.ids};
                    break;
                }
            }
        }
        return status;
    }
    return VISE_ERR_NOT_FOUND;
}

struct PromptTextCall {
    GameUiGame* game = nullptr;
    int32_t handle = 0;
    const char* text = nullptr;
    bool found = false;
    bool set = false;
};

void prompt_text_thunk(void* user)
{
    auto& call = *static_cast<PromptTextCall*>(user);
    void* const prompt = call.game->prompt_lookup(call.handle);
    if (!prompt)
        return;
    call.found = true;
    call.game->prompt_set_text(prompt, 0u, call.text);
    call.set = true;
}

bool delete_prompt(GameUiRuntime& runtime, uint32_t handle) noexcept
{
    NativeCallContext ctx{};
    ctx.push_i32(static_cast<int32_t>(handle));
    return invoke_native(runtime, gameui_prompt_delete_hash, ctx) == VISE_OK;
}

bool invoke_prompt_int(
    GameUiRuntime& runtime,
    uint64_t hash,
    uint32_t handle,
    int32_t value) noexcept
{
    NativeCallContext ctx{};
    ctx.push_i32(static_cast<int32_t>(handle));
    ctx.push_i32(value);
    return invoke_native(runtime, hash, ctx) == VISE_OK;
}

vise_status_t prompt_create_impl(
    GameUiRuntime& runtime,
    const char* desc,
    bool track,
    uint32_t* out_id) noexcept
{
    if (!out_id)
        return VISE_ERR_INVALID_ARG;
    *out_id = 0u;

    std::string text;
    if (!read_text(desc, text) || text.empty())
        return VISE_ERR_INVALID_ARG;

    if (!prompt_usable(runtime))
        return runtime.prompt_ready ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;

    NativeCallContext begin{};
    if (invoke_native(runtime, gameui_prompt_register_begin_hash, begin) != VISE_OK)
        return VISE_ERR_INTERNAL;
    const int32_t handle = begin.return_i32(0);
    if (handle == 0)
        return VISE_ERR_INTERNAL;

    const auto fail = [&runtime, handle](vise_status_t status) {
        (void)delete_prompt(runtime, static_cast<uint32_t>(handle));
        return status;
    };

    if (!invoke_prompt_int(runtime, gameui_prompt_set_type_hash,
                           static_cast<uint32_t>(handle), 7))
        return fail(VISE_ERR_INTERNAL);
    if (!invoke_prompt_int(runtime, gameui_prompt_set_type_hash,
                           static_cast<uint32_t>(handle), 17))
        return fail(VISE_ERR_INTERNAL);
    if (!invoke_prompt_int(runtime, gameui_prompt_set_control_action_hash,
                           static_cast<uint32_t>(handle),
                           static_cast<int32_t>(gameui_prompt_control_action)))
        return fail(VISE_ERR_INTERNAL);
    if (!invoke_prompt_int(runtime, gameui_prompt_set_standard_mode_hash,
                           static_cast<uint32_t>(handle), 0))
        return fail(VISE_ERR_INTERNAL);

    if (!call_lock(runtime, true)) {
        runtime.prompt_disabled.store(true, std::memory_order_release);
        report(runtime, "game ui: prompt lock faulted; prompts are off until the game restarts");
        return fail(VISE_ERR_INTERNAL);
    }
    PromptTextCall call{&runtime.game, handle, text.c_str(), false, false};
    const auto text_report = invoke_guarded(prompt_text_thunk, &call);
    const bool unlocked = call_lock(runtime, false);
    if (!unlocked || text_report.faulted) {
        runtime.prompt_disabled.store(true, std::memory_order_release);
        report(runtime, "game ui: prompt text faulted; prompts are off until the game restarts");
        return fail(VISE_ERR_INTERNAL);
    }
    if (!call.found || !call.set)
        return fail(VISE_ERR_INTERNAL);

    NativeCallContext end{};
    end.push_i32(handle);
    if (invoke_native(runtime, gameui_prompt_end_registration_hash, end) != VISE_OK)
        return fail(VISE_ERR_INTERNAL);

    if (track) {
        std::lock_guard<std::mutex> guard(runtime.track_mutex);
        auto slot = std::find_if(runtime.prompts.begin(), runtime.prompts.end(),
                                 [](const GameUiRuntime::PromptEntry& entry) {
                                     return entry.id == 0u;
                                 });
        if (slot != runtime.prompts.end())
            *slot = {static_cast<uint32_t>(handle)};
    }
    *out_id = static_cast<uint32_t>(handle);
    return VISE_OK;
}

vise_status_t prompt_show_impl(
    GameUiRuntime& runtime,
    const char* desc,
    uint32_t* out_id) noexcept
{
    return prompt_create_impl(runtime, desc, true, out_id);
}

vise_status_t prompt_pressed_raw(
    GameUiRuntime& runtime,
    uint32_t id,
    int32_t* out_pressed) noexcept
{
    if (!out_pressed || id == 0u)
        return VISE_ERR_INVALID_ARG;
    *out_pressed = 0;
    if (!prompt_usable(runtime))
        return runtime.prompt_ready ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;

    NativeCallContext ctx{};
    ctx.push_i32(static_cast<int32_t>(id));
    if (invoke_native(runtime, gameui_prompt_is_just_pressed_hash, ctx) != VISE_OK)
        return VISE_ERR_INTERNAL;
    *out_pressed = ctx.return_u64(0) != 0u ? 1 : 0;
    return VISE_OK;
}

void delete_created_prompts(GameUiRuntime& runtime, CreatedPrompts& prompts) noexcept
{
    for (uint32_t i = 0; i < prompts.count; ++i) {
        if (prompts.ids[i] != 0u)
            (void)delete_prompt(runtime, prompts.ids[i]);
    }
    prompts = {};
}

bool is_tracked_prompt(GameUiRuntime& runtime, uint32_t id) noexcept
{
    std::lock_guard<std::mutex> guard(runtime.track_mutex);
    return std::any_of(runtime.prompts.begin(), runtime.prompts.end(),
                       [id](const GameUiRuntime::PromptEntry& entry) { return entry.id == id; });
}

void untrack_prompt(GameUiRuntime& runtime, uint32_t id) noexcept
{
    std::lock_guard<std::mutex> guard(runtime.track_mutex);
    for (auto& entry : runtime.prompts) {
        if (entry.id == id)
            entry = {};
    }
}

vise_status_t prompt_pressed_impl(
    GameUiRuntime& runtime,
    uint32_t id,
    int32_t* out_pressed) noexcept
{
    if (!out_pressed || id == 0u)
        return VISE_ERR_INVALID_ARG;
    *out_pressed = 0;
    if (!prompt_usable(runtime))
        return runtime.prompt_ready ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;
    if (!is_tracked_prompt(runtime, id))
        return VISE_ERR_NOT_FOUND;

    return prompt_pressed_raw(runtime, id, out_pressed);
}

vise_status_t prompt_hide_impl(GameUiRuntime& runtime, uint32_t id) noexcept
{
    if (id == 0u)
        return VISE_ERR_INVALID_ARG;
    if (!prompt_usable(runtime))
        return runtime.prompt_ready ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;
    if (!is_tracked_prompt(runtime, id))
        return VISE_ERR_NOT_FOUND;
    const vise_status_t status = delete_prompt(runtime, id) ? VISE_OK : VISE_ERR_INTERNAL;
    if (status == VISE_OK)
        untrack_prompt(runtime, id);
    return status;
}


vise_status_t group_show_impl(
    GameUiRuntime& runtime,
    const char* heading,
    const char* const* choices,
    uint32_t choice_count,
    uint32_t* out_id) noexcept
{
    if (!out_id || !choices || choice_count == 0u || choice_count > 4u)
        return VISE_ERR_INVALID_ARG;
    *out_id = 0u;

    std::string heading_text;
    if (!read_text(heading, heading_text))
        return VISE_ERR_INVALID_ARG;
    if (!prompt_usable(runtime))
        return runtime.prompt_ready ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;

    CreatedPrompts prompts{};
    for (uint32_t i = 0; i < choice_count; ++i) {
        std::string choice;
        if (!read_text(choices[i], choice) || choice.empty()) {
            delete_created_prompts(runtime, prompts);
            return VISE_ERR_INVALID_ARG;
        }
        std::string label = heading_text.empty() ? choice : heading_text + " " + choice;
        if (label.size() > text_max) {
            delete_created_prompts(runtime, prompts);
            return VISE_ERR_INVALID_ARG;
        }
        uint32_t prompt_id = 0u;
        if (prompt_create_impl(runtime, label.c_str(), false, &prompt_id) != VISE_OK) {
            delete_created_prompts(runtime, prompts);
            return VISE_ERR_INTERNAL;
        }
        prompts.ids[prompts.count++] = prompt_id;
    }

    uint32_t group_id = 0u;
    {
        std::lock_guard<std::mutex> guard(runtime.track_mutex);
        group_id = runtime.next_group_id++;
        if (group_id == 0u)
            group_id = runtime.next_group_id++;
        const auto slot = std::find_if(runtime.groups.begin(), runtime.groups.end(),
                                       [](const GameUiRuntime::GroupEntry& entry) {
                                           return entry.id == 0u;
                                       });
        if (slot == runtime.groups.end()) {
            delete_created_prompts(runtime, prompts);
            return VISE_ERR_OUT_OF_MEMORY;
        }
        *slot = {group_id, prompts.count, prompts.ids};
    }
    *out_id = group_id;
    return VISE_OK;
}

vise_status_t group_poll_impl(
    GameUiRuntime& runtime,
    uint32_t id,
    int32_t* out_choice) noexcept
{
    if (!out_choice || id == 0u)
        return VISE_ERR_INVALID_ARG;
    *out_choice = 0;
    if (!prompt_usable(runtime))
        return runtime.prompt_ready ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;

    GameUiRuntime::GroupEntry group{};
    {
        std::lock_guard<std::mutex> guard(runtime.track_mutex);
        const auto it = std::find_if(runtime.groups.begin(), runtime.groups.end(),
                                     [id](const GameUiRuntime::GroupEntry& entry) {
                                         return entry.id == id;
                                     });
        if (it == runtime.groups.end())
            return VISE_ERR_NOT_FOUND;
        group = *it;
        *it = {};
    }

    for (uint32_t i = 0; i < group.prompt_count; ++i) {
        int32_t pressed = 0;
        if (prompt_pressed_raw(runtime, group.prompts[i], &pressed) == VISE_OK && pressed != 0) {
            for (uint32_t p = 0; p < group.prompt_count; ++p)
                (void)delete_prompt(runtime, group.prompts[p]);
            *out_choice = static_cast<int32_t>(i + 1u);
            return VISE_OK;
        }
    }
    {
        std::lock_guard<std::mutex> guard(runtime.track_mutex);
        const auto slot = std::find_if(runtime.groups.begin(), runtime.groups.end(),
                                       [](const GameUiRuntime::GroupEntry& entry) {
                                           return entry.id == 0u;
                                       });
        if (slot != runtime.groups.end())
            *slot = group;
        else
            return VISE_ERR_INTERNAL;
    }
    return VISE_OK;
}

vise_status_t group_close_impl(GameUiRuntime& runtime, uint32_t id) noexcept
{
    if (id == 0u)
        return VISE_ERR_INVALID_ARG;
    GameUiRuntime::GroupEntry group{};
    {
        std::lock_guard<std::mutex> guard(runtime.track_mutex);
        const auto it = std::find_if(runtime.groups.begin(), runtime.groups.end(),
                                     [id](const GameUiRuntime::GroupEntry& entry) {
                                         return entry.id == id;
                                     });
        if (it == runtime.groups.end())
            return VISE_ERR_NOT_FOUND;
        group = *it;
        *it = {};
    }
    for (uint32_t i = 0; i < group.prompt_count; ++i)
        (void)delete_prompt(runtime, group.prompts[i]);
    return VISE_OK;
}

vise_status_t hud_poll_impl(
    GameUiRuntime& runtime,
    uint32_t id,
    int32_t* out_answer) noexcept
{
    if (!out_answer || id == 0u)
        return VISE_ERR_INVALID_ARG;
    *out_answer = 0;

    GameUiRuntime::NoticeEntry entry{};
    {
        std::lock_guard<std::mutex> guard(runtime.track_mutex);
        const auto it = std::find_if(runtime.notices.begin(), runtime.notices.end(),
                                     [id](const GameUiRuntime::NoticeEntry& notice) {
                                         return notice.id == id;
                                     });
        if (it == runtime.notices.end())
            return VISE_ERR_NOT_FOUND;
        entry = *it;
    }
    if (entry.type != 7u)
        return VISE_ERR_NOT_SUPPORTED;
    if (entry.prompt_count == 0u)
        return VISE_OK;
    if (!prompt_usable(runtime))
        return runtime.prompt_ready ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;

    for (uint32_t i = 0; i < entry.prompt_count; ++i) {
        int32_t pressed = 0;
        if (prompt_pressed_raw(runtime, entry.prompts[i], &pressed) == VISE_OK && pressed != 0) {
            for (uint32_t p = 0; p < entry.prompt_count; ++p)
                (void)delete_prompt(runtime, entry.prompts[p]);
            std::lock_guard<std::mutex> guard(runtime.track_mutex);
            for (auto& notice : runtime.notices) {
                if (notice.id == id) {
                    notice.prompt_count = 0u;
                    notice.prompts = {};
                    break;
                }
            }
            *out_answer = static_cast<int32_t>(i + 1u);
            return VISE_OK;
        }
    }
    return VISE_OK;
}

namespace {

struct TextureDescBytes {
    uint16_t width = 0u;
    uint16_t height = 0u;
    uint16_t mips = 1u;
    uint8_t unk6 = 1u;
    uint8_t format = 0x1Cu;  
    uint8_t unk8 = 0xFFu;
    uint8_t unk9 = 0u;
    uint8_t unk10 = 1u;
};

struct TextureSourceBytes {
    const void* pixels = nullptr;
    uint64_t size = 0u;
    uint64_t reserved[3]{};
};

struct PictureInsert {
    GameUiGame* game = nullptr;
    uint64_t image_base = 0u;
    uint64_t key = 0u;
    uint32_t texture_hash = 0u;
    uint32_t width = 0u;
    uint32_t height = 0u;
    std::vector<uint8_t>* pixels = nullptr;
    bool store_ok = false;
    bool created = false;
    bool collision = false;
    bool registered = false;
    void* texture = nullptr;
    void* dictionary = nullptr;
    uint32_t slot = 0x3FFFFFu;
};

void picture_insert_thunk(void* user)
{
    auto& insert = *static_cast<PictureInsert*>(user);
    GameUiGame& game = *insert.game;

    void* const store = game.picture_store;
    const void* const vtable = *reinterpret_cast<void* const*>(store);
    if (vtable != reinterpret_cast<const void*>(
                      static_cast<uintptr_t>(insert.image_base + picture_store_vtable_rva)))
        return;
    insert.store_ok = true;

    if (game.key_exists(store, insert.key)) {
        insert.collision = true;
        return;
    }

    TextureDescBytes desc{};
    desc.width = static_cast<uint16_t>(insert.width);
    desc.height = static_cast<uint16_t>(insert.height);

    TextureSourceBytes source{};
    source.pixels = insert.pixels->data();
    source.size = static_cast<uint64_t>(insert.pixels->size());

    std::array<uint8_t, 0x30> extra{};
    insert.texture = game.create_texture(0u, &desc, 0u, 2u, &source, 8u, 0u, extra.data(),
                                         0u, nullptr);
    if (!insert.texture)
        return;
    insert.created = true;

    auto* dictionary = static_cast<uint8_t*>(game.allocate(0x40u));
    if (!dictionary) {
        game.release_texture(insert.texture);
        insert.texture = nullptr;
        insert.created = false;
        return;
    }
    game.make_dictionary(dictionary);
    if (!game.add_texture(dictionary, insert.texture_hash, insert.texture)) {
        auto* count = reinterpret_cast<uint32_t*>(dictionary + 0x18u);
        if (std::atomic_ref<uint32_t>(*count).fetch_sub(1, std::memory_order_acq_rel) == 1u) {
            auto* const* const vtable_slots = *reinterpret_cast<void* const* const*>(dictionary);
            reinterpret_cast<void (*)(void*, int)>(vtable_slots[0])(dictionary, 1);
        }
        game.release_texture(insert.texture);
        insert.texture = nullptr;
        insert.created = false;
        return;
    }

    void* store_slot = store;
    uint32_t slot = 0x3FFFFFu;
    game.register_dictionary(&store_slot, &slot, insert.key, dictionary);
    if (slot == 0x3FFFFFu) {
        auto* count = reinterpret_cast<uint32_t*>(dictionary + 0x18u);
        if (std::atomic_ref<uint32_t>(*count).fetch_sub(1, std::memory_order_acq_rel) == 1u) {
            auto* const* const vtable_slots = *reinterpret_cast<void* const* const*>(dictionary);
            reinterpret_cast<void (*)(void*, int)>(vtable_slots[0])(dictionary, 1);
        }
        return;
    }

    insert.dictionary = dictionary;
    insert.slot = slot;
    insert.registered = true;
}

struct PictureRelease {
    GameUiGame* game = nullptr;
    uint64_t image_base = 0u;
    void* texture = nullptr;
    void* dictionary = nullptr;
    uint32_t slot = 0u;
    bool store_ok = false;
    bool busy = false;
    bool removed = false;
};

void picture_release_thunk(void* user)
{
    auto& release = *static_cast<PictureRelease*>(user);
    GameUiGame& game = *release.game;
    void* const store = game.picture_store;
    const void* const vtable = *reinterpret_cast<void* const*>(store);
    if (vtable != reinterpret_cast<const void*>(
                      static_cast<uintptr_t>(release.image_base + picture_store_vtable_rva)))
        return;
    release.store_ok = true;

    const uint32_t holders = game.slot_holders(store, release.slot);
    const auto texture_holders = *reinterpret_cast<const uint16_t*>(
        static_cast<const uint8_t*>(release.texture) + 0x46u);
    if (holders > 1u || texture_holders > 1u) {
        release.busy = true;
        return;
    }

    auto* count = reinterpret_cast<uint32_t*>(static_cast<uint8_t*>(release.dictionary) + 0x18u);
    if (std::atomic_ref<uint32_t>(*count).fetch_sub(1, std::memory_order_acq_rel) == 1u) {
        auto* const* const vtable_slots =
            *reinterpret_cast<void* const* const*>(release.dictionary);
        reinterpret_cast<void (*)(void*, int)>(vtable_slots[0])(release.dictionary, 1);
    }
    void* store_slot = store;
    game.remove_slot(&store_slot, release.slot);
    release.removed = true;
}

}  

vise_status_t picture_load_impl(
    GameUiRuntime& runtime,
    const char* path,
    const char* name,
    uint64_t* out_key) noexcept
{
    if (!out_key)
        return VISE_ERR_INVALID_ARG;
    *out_key = 0u;
    if (!runtime.thread_ready || !runtime.thread_ready())
        return VISE_ERR_UNAVAILABLE;

    std::string canonical;
    if (!valid_picture_path(runtime, path, canonical))
        return VISE_ERR_INVALID_ARG;

    std::string picture_name;
    if (name && name[0]) {
        if (!read_text(name, picture_name) || picture_name.empty())
            return VISE_ERR_INVALID_ARG;
    } else {
        try {
            const std::filesystem::path candidate(
                std::u8string(reinterpret_cast<const char8_t*>(canonical.data()),
                              canonical.size()));
            const auto stem = candidate.stem().u8string();
            picture_name.assign(stem.begin(), stem.end());
        } catch (...) {
            return VISE_ERR_INVALID_ARG;
        }
    }
    if (picture_name.empty() || picture_name.size() > text_max)
        return VISE_ERR_INVALID_ARG;

    const uint64_t key = picture_key_for_name(picture_name);
    if (key == 0u)
        return VISE_ERR_INVALID_ARG;

    {
        std::lock_guard<std::mutex> guard(runtime.picture_mutex);
        bool has_room = false;
        for (const auto& entry : runtime.pictures) {
            if (entry.key == key) {
                if (entry.path == canonical) {
                    *out_key = key;
                    return VISE_OK;
                }
                return VISE_ERR_INVALID_ARG;
            }
            if (entry.path == canonical)
                return VISE_ERR_INVALID_ARG;  
            if (entry.key == 0u)
                has_room = true;
        }
        if (!has_room)
            return VISE_ERR_OUT_OF_MEMORY;
    }

    if (!runtime.picture_ready)
        return VISE_ERR_NOT_SUPPORTED;

    std::vector<uint8_t> pixels;
    uint32_t width = 0u;
    uint32_t height = 0u;
    if (!decode_picture_file(canonical, pixels, width, height) || pixels.empty() ||
        width == 0u || height == 0u || pixels.size() != static_cast<std::size_t>(width) * height * 4u)
        return VISE_ERR_INVALID_ARG;

    if (!call_lock(runtime, true)) {
        runtime.picture_ready = false;
        report(runtime, "game ui: picture lock faulted; pictures are off until the game restarts");
        return VISE_ERR_INTERNAL;
    }

    PictureInsert insert{};
    insert.game = &runtime.game;
    insert.image_base = runtime.image_base;
    insert.key = key;
    insert.texture_hash = joaat(picture_name);
    insert.width = width;
    insert.height = height;
    insert.pixels = &pixels;
    const auto insert_report = invoke_guarded(picture_insert_thunk, &insert);

    (void)call_lock(runtime, false);
    if (insert_report.faulted) {
        runtime.picture_ready = false;
        report(runtime,
               "game ui: picture insertion faulted; pictures are off until the game restarts");
        return VISE_ERR_INTERNAL;
    }
    if (!insert.store_ok)
        return VISE_ERR_UNAVAILABLE;
    if (insert.collision)
        return VISE_ERR_INVALID_ARG;
    if (!insert.created || !insert.registered)
        return VISE_ERR_INTERNAL;

    {
        std::lock_guard<std::mutex> guard(runtime.picture_mutex);
        for (auto& entry : runtime.pictures) {
            if (entry.key == 0u) {
                entry.key = key;
                entry.texture_hash = insert.texture_hash;
                entry.slot = insert.slot;
                entry.width = width;
                entry.height = height;
                entry.dictionary = insert.dictionary;
                entry.texture = insert.texture;
                entry.path = canonical;
                entry.name = picture_name;
                break;
            }
        }
    }
    *out_key = key;
    {
        std::array<char, 320> line{};
        std::snprintf(line.data(), line.size(),
                      "game ui picture: loaded '%s' as '%s' %ux%u key=0x%016llX",
                      canonical.c_str(), picture_name.c_str(), width, height,
                      static_cast<unsigned long long>(key));
        report(runtime, line.data());
    }
    return VISE_OK;
}

vise_status_t picture_release_impl(GameUiRuntime& runtime, uint64_t key) noexcept
{
    if (key == 0u)
        return VISE_ERR_INVALID_ARG;
    if (!runtime.thread_ready || !runtime.thread_ready())
        return VISE_ERR_UNAVAILABLE;

    GameUiRuntime::PictureEntry entry{};
    bool found = false;
    {
        std::lock_guard<std::mutex> guard(runtime.picture_mutex);
        for (const auto& picture : runtime.pictures) {
            if (picture.key == key) {
                entry = picture;
                found = true;
                break;
            }
        }
    }
    if (!found)
        return VISE_ERR_NOT_FOUND;
    if (!runtime.picture_ready)
        return VISE_ERR_NOT_SUPPORTED;

    if (!call_lock(runtime, true)) {
        runtime.picture_ready = false;
        report(runtime, "game ui: picture lock faulted; pictures are off until the game restarts");
        return VISE_ERR_INTERNAL;
    }

    PictureRelease release{};
    release.game = &runtime.game;
    release.image_base = runtime.image_base;
    release.texture = entry.texture;
    release.dictionary = entry.dictionary;
    release.slot = entry.slot;
    const auto release_report = invoke_guarded(picture_release_thunk, &release);

    (void)call_lock(runtime, false);
    if (release_report.faulted) {
        runtime.picture_ready = false;
        report(runtime,
               "game ui: picture release faulted; pictures are off until the game restarts");
        return VISE_ERR_INTERNAL;
    }
    if (!release.store_ok)
        return VISE_ERR_UNAVAILABLE;
    if (release.busy)
        return VISE_ERR_UNAVAILABLE;  
    if (!release.removed)
        return VISE_ERR_INTERNAL;

    {
        std::lock_guard<std::mutex> guard(runtime.picture_mutex);
        for (auto& picture : runtime.pictures) {
            if (picture.key == key)
                picture = {};
        }
        for (auto& alias : runtime.aliases) {
            if (alias.picture_key == key)
                alias = {};
        }
    }
    return VISE_OK;
}

vise_status_t picture_bind_impl(
    GameUiRuntime& runtime,
    uint64_t asset_key,
    uint64_t picture_key) noexcept
{
    if (asset_key == 0u || picture_key == 0u)
        return VISE_ERR_INVALID_ARG;
    if (!runtime.thread_ready || !runtime.thread_ready())
        return VISE_ERR_UNAVAILABLE;
    if (!runtime.picture_ready)
        return VISE_ERR_NOT_SUPPORTED;

    std::lock_guard<std::mutex> guard(runtime.picture_mutex);
    bool picture_found = false;
    for (const auto& picture : runtime.pictures) {
        if (picture.key == picture_key) {
            picture_found = true;
            break;
        }
    }
    if (!picture_found)
        return VISE_ERR_NOT_FOUND;
    for (auto& alias : runtime.aliases) {
        if (alias.asset_key == asset_key) {
            alias.picture_key = picture_key;
            return VISE_OK;
        }
    }
    for (auto& alias : runtime.aliases) {
        if (alias.asset_key == 0u) {
            alias = {asset_key, picture_key};
            return VISE_OK;
        }
    }
    return VISE_ERR_OUT_OF_MEMORY;
}



struct AlertButtonConfig {
    uint32_t labels[5]{};
    uint8_t hold_flags = 0u;
    uint8_t pad[3]{};
};
static_assert(sizeof(AlertButtonConfig) == 0x18u);

struct PagePushCall {
    GameUiGame* game = nullptr;
    uint32_t heading = 0u;
    const char* body = nullptr;
    const AlertButtonConfig* buttons = nullptr;
    uint8_t priority = 0u;
    uint32_t background = 0u;
    uint64_t handle = 0u;
};

void page_push_thunk(void* user)
{
    auto& call = *static_cast<PagePushCall*>(user);
    void* const manager = call.game->alert_manager();
    if (!manager)
        return;
    call.handle = call.game->alert_push(manager, call.heading, call.body, call.buttons,
                                       call.priority, call.background);
}

struct PageHandleCall {
    GameUiGame* game = nullptr;
    uint64_t handle = 0u;
    uint32_t heading = 0u;
    const char* body = nullptr;
    bool update = false;
    bool removed = false;
};

void page_handle_thunk(void* user)
{
    auto& call = *static_cast<PageHandleCall*>(user);
    void* const manager = call.game->alert_manager();
    if (!manager)
        return;

    if (call.update) {
        call.game->alert_update(manager, call.handle, call.heading, call.body);
        return;
    }
    call.game->alert_remove(manager, call.handle);
    call.removed = true;
}

vise_status_t page_show_impl(
    GameUiRuntime& runtime,
    const char* heading,
    const char* body,
    const char* const* buttons,
    uint32_t button_count,
    uint32_t priority,
    uint32_t background,
    uint64_t* out_handle) noexcept
{
    if (!out_handle)
        return VISE_ERR_INVALID_ARG;
    *out_handle = 0u;
    if (!runtime.thread_ready || !runtime.thread_ready())
        return VISE_ERR_UNAVAILABLE;
    if (!runtime.page_ready)
        return runtime.page_symbols_ok ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;
    if (!buttons || button_count == 0u || button_count > 5u || priority > 255u ||
        background > 6u)
        return VISE_ERR_INVALID_ARG;

    std::string heading_text;
    std::string body_text;
    if (!read_text(heading, heading_text) || heading_text.empty())
        return VISE_ERR_INVALID_ARG;
    if (!read_page_text(body, body_text) || body_text.empty())
        return VISE_ERR_INVALID_ARG;

    AlertButtonConfig config{};
    for (uint32_t i = 0; i < button_count; ++i) {
        std::string label;
        if (!read_text(buttons[i], label) || label.empty())
            return VISE_ERR_INVALID_ARG;
        const uint32_t hash = TextHook::instance().add(label);
        if (hash == 0u)
            return VISE_ERR_OUT_OF_MEMORY;
        config.labels[i] = hash;
    }

    const uint32_t heading_hash = TextHook::instance().add(heading_text);
    if (heading_hash == 0u)
        return VISE_ERR_OUT_OF_MEMORY;

    PagePushCall call{};
    call.game = &runtime.game;
    call.heading = heading_hash;
    call.body = body_text.c_str();
    call.buttons = &config;
    call.priority = static_cast<uint8_t>(priority);
    call.background = page_background_hashes[background];
    const auto fault = invoke_guarded(page_push_thunk, &call);
    if (fault.faulted) {
        runtime.page_ready = false;
        report(runtime, "game ui: page push faulted; pages are off until the game restarts");
        return VISE_ERR_INTERNAL;
    }
    if (call.handle == 0u)
        return VISE_ERR_INTERNAL;
    if (!PageEvents::instance().add(call.handle, heading_hash)) {
        PageHandleCall remove{&runtime.game, call.handle, 0u, nullptr, false, false};
        (void)invoke_guarded(page_handle_thunk, &remove);
        return VISE_ERR_OUT_OF_MEMORY;
    }
    *out_handle = call.handle;
    return VISE_OK;
}

vise_status_t page_close_impl(GameUiRuntime& runtime, uint64_t handle) noexcept
{
    if (handle == 0u)
        return VISE_ERR_INVALID_ARG;
    if (!runtime.thread_ready || !runtime.thread_ready())
        return VISE_ERR_UNAVAILABLE;
    if (!runtime.page_ready)
        return runtime.page_symbols_ok ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;

    (void)PageEvents::instance().remove(handle);

    PageHandleCall call{};
    call.game = &runtime.game;
    call.handle = handle;
    const auto fault = invoke_guarded(page_handle_thunk, &call);
    if (fault.faulted) {
        runtime.page_ready = false;
        report(runtime,
               "game ui: page remove faulted; pages are off until the game restarts");
        return VISE_ERR_INTERNAL;
    }
    return call.removed ? VISE_OK : VISE_ERR_UNAVAILABLE;
}

vise_status_t page_update_impl(
    GameUiRuntime& runtime,
    uint64_t handle,
    const char* heading,
    const char* body) noexcept
{
    if (handle == 0u)
        return VISE_ERR_INVALID_ARG;
    if (!runtime.thread_ready || !runtime.thread_ready())
        return VISE_ERR_UNAVAILABLE;
    if (!runtime.page_ready)
        return runtime.page_symbols_ok ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;

    uint32_t heading_hash = 0u;
    if (!PageEvents::instance().heading(handle, heading_hash))
        return VISE_ERR_NOT_FOUND;

    std::string body_text;
    if (!read_page_text(body, body_text) || body_text.empty())
        return VISE_ERR_INVALID_ARG;
    if (heading && heading[0]) {
        std::string heading_text;
        if (!read_text(heading, heading_text) || heading_text.empty())
            return VISE_ERR_INVALID_ARG;
        heading_hash = TextHook::instance().add(heading_text);
        if (heading_hash == 0u)
            return VISE_ERR_OUT_OF_MEMORY;
    }

    PageHandleCall call{};
    call.game = &runtime.game;
    call.handle = handle;
    call.heading = heading_hash;
    call.body = body_text.c_str();
    call.update = true;
    const auto fault = invoke_guarded(page_handle_thunk, &call);
    if (fault.faulted) {
        runtime.page_ready = false;
        report(runtime,
                       "game ui: page update faulted; pages are off until the game restarts");
        return VISE_ERR_INTERNAL;
    }
    PageEvents::instance().set_heading(handle, heading_hash);
    return VISE_OK;
}

vise_status_t page_poll_impl(
    GameUiRuntime& runtime,
    uint64_t handle,
    int32_t* out_slot) noexcept
{
    if (!out_slot || handle == 0u)
        return VISE_ERR_INVALID_ARG;
    if (!runtime.thread_ready || !runtime.thread_ready())
        return VISE_ERR_UNAVAILABLE;
    const int32_t slot = PageEvents::instance().take(handle);
    if (slot < 0)
        return VISE_ERR_NOT_FOUND;
    *out_slot = slot;
    return VISE_OK;
}

bool find_picture_by_key(
    GameUiRuntime& runtime,
    uint64_t key,
    uint64_t& picture_key,
    uint32_t& texture_hash,
    uint32_t& width,
    uint32_t& height) noexcept;
bool refresh_radio_from_global(GameUiRuntime& runtime) noexcept;
bool rebuild_radio_table_locked(GameUiRuntime& runtime) noexcept;

vise_status_t radio_station_add_impl(
    GameUiRuntime& runtime,
    const char* label,
    uint64_t picture_key,
    uint32_t* out_id) noexcept
{
    if (!out_id)
        return VISE_ERR_INVALID_ARG;
    *out_id = 0u;
    if (!runtime.thread_ready || !runtime.thread_ready())
        return VISE_ERR_UNAVAILABLE;
    if (!runtime.radio_ready)
        return runtime.radio_symbols_ok ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;
    if (runtime.radio_disabled.load(std::memory_order_acquire))
        return VISE_ERR_UNAVAILABLE;

    std::string label_text;
    if (!read_text(label, label_text) || label_text.empty())
        return VISE_ERR_INVALID_ARG;
    const uint32_t display_hash = TextHook::instance().add(label_text);
    if (display_hash == 0u)
        return VISE_ERR_OUT_OF_MEMORY;

    uint32_t icon_hash = 0u;
    if (picture_key != 0u) {
        uint64_t found_key = 0u;
        uint32_t hash = 0u;
        uint32_t width = 0u;
        uint32_t height = 0u;
        if (!find_picture_by_key(runtime, picture_key, found_key, hash, width, height))
            return VISE_ERR_NOT_FOUND;
        icon_hash = hash;
    }

    if (!runtime.radio_object)
        (void)refresh_radio_from_global(runtime);

    std::lock_guard<std::mutex> guard(runtime.radio_mutex);
    for (auto& station : runtime.radio_stations) {
        if (station.id != 0u && station.display_name == display_hash) {
            if (picture_key != 0u) {
                station.icon_key = picture_key;
                station.icon_hash = icon_hash;
                if (runtime.radio_object && !rebuild_radio_table_locked(runtime))
                    return VISE_ERR_INTERNAL;
            }
            *out_id = station.id;
            return VISE_OK;
        }
    }

    auto slot = std::find_if(runtime.radio_stations.begin(), runtime.radio_stations.end(),
                             [](const GameUiRuntime::RadioStation& station) {
                                 return station.id == 0u;
                             });
    if (slot == runtime.radio_stations.end())
        return VISE_ERR_OUT_OF_MEMORY;

    uint32_t id = runtime.next_radio_id++;
    if (id == 0u)
        id = runtime.next_radio_id++;
    slot->id = id;
    slot->station_name = display_hash;
    slot->display_name = display_hash;
    slot->icon_key = picture_key;
    slot->icon_hash = icon_hash;

    if (runtime.radio_object && !rebuild_radio_table_locked(runtime)) {
        *slot = {};
        return VISE_ERR_OUT_OF_MEMORY;
    }
    *out_id = id;
    return VISE_OK;
}

vise_status_t radio_station_remove_impl(GameUiRuntime& runtime, uint32_t id) noexcept
{
    if (id == 0u)
        return VISE_ERR_INVALID_ARG;
    if (!runtime.thread_ready || !runtime.thread_ready())
        return VISE_ERR_UNAVAILABLE;
    if (!runtime.radio_ready)
        return runtime.radio_symbols_ok ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;

    std::lock_guard<std::mutex> guard(runtime.radio_mutex);
    bool found = false;
    for (auto& station : runtime.radio_stations) {
        if (station.id == id) {
            station = {};
            found = true;
            break;
        }
    }
    if (!found)
        return VISE_ERR_NOT_FOUND;
    if (runtime.radio_object && !rebuild_radio_table_locked(runtime))
        return VISE_ERR_INTERNAL;
    return VISE_OK;
}

vise_status_t radio_tile_set_impl(
    GameUiRuntime& runtime,
    uint32_t id,
    uint64_t picture_key) noexcept
{
    if (id == 0u)
        return VISE_ERR_INVALID_ARG;
    if (!runtime.thread_ready || !runtime.thread_ready())
        return VISE_ERR_UNAVAILABLE;
    if (!runtime.radio_ready)
        return runtime.radio_symbols_ok ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;

    uint32_t icon_hash = 0u;
    if (picture_key != 0u) {
        uint64_t found_key = 0u;
        uint32_t hash = 0u;
        uint32_t width = 0u;
        uint32_t height = 0u;
        if (!find_picture_by_key(runtime, picture_key, found_key, hash, width, height))
            return VISE_ERR_NOT_FOUND;
        icon_hash = hash;
    }

    std::lock_guard<std::mutex> guard(runtime.radio_mutex);
    for (auto& station : runtime.radio_stations) {
        if (station.id == id) {
            station.icon_key = picture_key;
            station.icon_hash = icon_hash;
            if (runtime.radio_object && !rebuild_radio_table_locked(runtime))
                return VISE_ERR_INTERNAL;
            return VISE_OK;
        }
    }
    return VISE_ERR_NOT_FOUND;
}


constexpr std::size_t pause_max_rows = 4u;
constexpr std::size_t settings_max_rows = 8u;
constexpr std::size_t source_first_child_offset = 0x48u;
constexpr std::size_t source_next_sibling_offset = 0x30u;
constexpr std::size_t source_child_count_offset = 0x60u;
constexpr std::size_t widget_child_count_offset = row_children_count_offset;
constexpr std::size_t widget_child_array_offset = row_children_array_offset;
constexpr std::size_t widget_children_limit = 512u;
constexpr std::size_t walk_depth_limit = 32u;
constexpr std::size_t walk_node_limit = 4096u;
constexpr std::size_t pause_body_max = 255u;

void* read_pointer(const void* base, std::size_t offset) noexcept
{
    void* value = nullptr;
    std::memcpy(&value, static_cast<const uint8_t*>(base) + offset, sizeof(value));
    return value;
}

uint32_t read_u32(const void* base, std::size_t offset) noexcept
{
    uint32_t value = 0u;
    std::memcpy(&value, static_cast<const uint8_t*>(base) + offset, sizeof(value));
    return value;
}

void write_u32(void* base, std::size_t offset, uint32_t value) noexcept
{
    std::memcpy(static_cast<uint8_t*>(base) + offset, &value, sizeof(value));
}

uint32_t pause_active_count(GameUiRuntime& runtime) noexcept
{
    std::lock_guard<std::mutex> guard(runtime.pause_mutex);
    uint32_t count = 0u;
    for (const auto& row : runtime.pause_rows)
        count += row.active ? 1u : 0u;
    return count;
}

vise_status_t pause_row_add_impl(
    GameUiRuntime& runtime, const char* label, uint32_t* out_id) noexcept
{
    if (!out_id || !label)
        return VISE_ERR_INVALID_ARG;
    *out_id = 0u;
    if (!runtime.thread_ready || !runtime.thread_ready())
        return VISE_ERR_UNAVAILABLE;
    if (!runtime.pause_ready)
        return runtime.pause_symbols_ok ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;

    std::string text;
    if (!read_text(label, text) || text.empty())
        return VISE_ERR_INVALID_ARG;
    text.resize(std::min(text.size(), pause_body_max));

    const uint32_t label_hash = TextHook::instance().add(text);
    if (label_hash == 0u)
        return VISE_ERR_OUT_OF_MEMORY;
    uint32_t button_hash = TextHook::instance().add("Back");
    if (button_hash == 0u)
        button_hash = label_hash;

    std::lock_guard<std::mutex> guard(runtime.pause_mutex);
    for (auto& row : runtime.pause_rows) {
        if (!row.active)
            continue;
        if (row.body == text)
            return VISE_ERR_INVALID_ARG;  
    }
    for (auto& row : runtime.pause_rows) {
        if (row.active)
            continue;
        row.active = true;
        row.id = runtime.next_pause_id++;
        row.label = label_hash;
        row.button = button_hash;
        row.body = text;
        row.widget = nullptr;
        row.page = 0u;
        *out_id = row.id;
        return VISE_OK;
    }
    return VISE_ERR_OUT_OF_MEMORY;
}

vise_status_t pause_row_remove_impl(GameUiRuntime& runtime, uint32_t id) noexcept
{
    if (id == 0u)
        return VISE_ERR_INVALID_ARG;
    if (!runtime.thread_ready || !runtime.thread_ready())
        return VISE_ERR_UNAVAILABLE;
    if (!runtime.pause_ready)
        return runtime.pause_symbols_ok ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;

    uint64_t page = 0u;
    int32_t index = -1;
    {
        std::lock_guard<std::mutex> guard(runtime.pause_mutex);
        for (std::size_t i = 0; i < runtime.pause_rows.size(); ++i) {
            auto& row = runtime.pause_rows[i];
            if (row.active && row.id == id) {
                page = row.page;
                row.page = 0u;
                row.active = false;
                row.body.clear();
                row.widget = nullptr;
                index = static_cast<int32_t>(i);
                break;
            }
        }
        if (index >= 0 && runtime.pause_focused == index)
            runtime.pause_focused = -1;
    }
    if (index < 0)
        return VISE_ERR_NOT_FOUND;

    if (page != 0u) {
        PageEvents::instance().remove(page);
        PageHandleCall call{};
        call.game = &runtime.game;
        call.handle = page;
        (void)invoke_guarded(page_handle_thunk, &call);
    }
    return VISE_OK;
}

void pause_open_page(GameUiRuntime& runtime, int32_t index) noexcept
{
    if (!runtime.page_ready || index < 0 ||
        static_cast<std::size_t>(index) >= runtime.pause_rows.size())
        return;

    uint32_t heading = 0u;
    uint32_t button = 0u;
    std::array<char, pause_body_max + 1u> body{};
    {
        std::lock_guard<std::mutex> guard(runtime.pause_mutex);
        auto& row = runtime.pause_rows[static_cast<std::size_t>(index)];
        if (!row.active || row.page != 0u)
            return;
        heading = row.label;
        button = row.button;
        const std::size_t length = std::min(row.body.size(), pause_body_max);
        std::memcpy(body.data(), row.body.data(), length);
        body[length] = '\0';
    }

    AlertButtonConfig config{};
    config.labels[0] = button;
    PagePushCall call{};
    call.game = &runtime.game;
    call.heading = heading;
    call.body = body.data();
    call.buttons = &config;
    call.priority = 0u;
    call.background = 0u;
    const auto fault = invoke_guarded(page_push_thunk, &call);
    if (fault.faulted || call.handle == 0u)
        return;
    if (!PageEvents::instance().add(call.handle, heading)) {
        PageHandleCall remove{};
        remove.game = &runtime.game;
        remove.handle = call.handle;
        (void)invoke_guarded(page_handle_thunk, &remove);
        return;
    }

    bool kept = false;
    {
        std::lock_guard<std::mutex> guard(runtime.pause_mutex);
        auto& row = runtime.pause_rows[static_cast<std::size_t>(index)];
        if (row.active && row.page == 0u) {
            row.page = call.handle;
            kept = true;
        }
    }
    if (!kept) {
        PageEvents::instance().remove(call.handle);
        PageHandleCall remove{};
        remove.game = &runtime.game;
        remove.handle = call.handle;
        (void)invoke_guarded(page_handle_thunk, &remove);
    }
}

void pause_page_button(GameUiRuntime& runtime, uint64_t handle) noexcept
{
    if (handle == 0u)
        return;
    bool found = false;
    {
        std::lock_guard<std::mutex> guard(runtime.pause_mutex);
        for (auto& row : runtime.pause_rows) {
            if (row.page == handle) {
                row.page = 0u;
                found = true;
            }
        }
    }
    if (!found)
        return;
    PageEvents::instance().remove(handle);
    PageHandleCall call{};
    call.game = &runtime.game;
    call.handle = handle;
    (void)invoke_guarded(page_handle_thunk, &call);
}


vise_status_t settings_require_ready(GameUiRuntime& runtime) noexcept
{
    if (!runtime.thread_ready || !runtime.thread_ready())
        return VISE_ERR_UNAVAILABLE;
    if (!runtime.settings_ready)
        return runtime.settings_symbols_ok ? VISE_ERR_UNAVAILABLE : VISE_ERR_NOT_SUPPORTED;
    return VISE_OK;
}

vise_status_t settings_section_add_impl(
    GameUiRuntime& runtime, const char* name, uint32_t* out_id) noexcept
{
    if (!out_id || !name)
        return VISE_ERR_INVALID_ARG;
    *out_id = 0u;
    const vise_status_t ready = settings_require_ready(runtime);
    if (ready != VISE_OK)
        return ready;

    std::string text;
    if (!read_text(name, text) || text.empty())
        return VISE_ERR_INVALID_ARG;

    std::lock_guard<std::mutex> guard(runtime.settings_mutex);
    if (!TextHook::instance().add_fixed(settings_section_title_hash, text))
        return VISE_ERR_OUT_OF_MEMORY;
    runtime.settings_section_name = text;
    runtime.settings_section_id = runtime.next_settings_id++;
    runtime.settings_section_active = true;
    for (auto& row : runtime.settings_rows)
        row = {};
    runtime.settings_values.fill(0u);
    *out_id = runtime.settings_section_id;
    return VISE_OK;
}

vise_status_t settings_section_remove_impl(GameUiRuntime& runtime, uint32_t id) noexcept
{
    if (id == 0u)
        return VISE_ERR_INVALID_ARG;
    const vise_status_t ready = settings_require_ready(runtime);
    if (ready != VISE_OK)
        return ready;

    std::lock_guard<std::mutex> guard(runtime.settings_mutex);
    if (!runtime.settings_section_active || runtime.settings_section_id != id)
        return VISE_ERR_NOT_FOUND;
    runtime.settings_section_active = false;
    runtime.settings_section_name.clear();
    for (auto& row : runtime.settings_rows)
        row = {};
    runtime.settings_values.fill(0u);
    return VISE_OK;
}

vise_status_t settings_row_add_impl(
    GameUiRuntime& runtime,
    uint32_t section_id,
    const char* label,
    int32_t kind,
    int32_t value,
    uint32_t* out_id) noexcept
{
    if (!out_id || !label || (value != 0 && value != 1))
        return VISE_ERR_INVALID_ARG;
    *out_id = 0u;
    if (kind != 0)
        return VISE_ERR_NOT_SUPPORTED;  
    const vise_status_t ready = settings_require_ready(runtime);
    if (ready != VISE_OK)
        return ready;

    std::string text;
    if (!read_text(label, text) || text.empty())
        return VISE_ERR_INVALID_ARG;

    const uint32_t label_hash = TextHook::instance().add(text);
    if (label_hash == 0u)
        return VISE_ERR_OUT_OF_MEMORY;

    std::lock_guard<std::mutex> guard(runtime.settings_mutex);
    if (!runtime.settings_section_active || runtime.settings_section_id != section_id)
        return VISE_ERR_NOT_FOUND;
    for (std::size_t i = 0; i < runtime.settings_rows.size(); ++i) {
        auto& row = runtime.settings_rows[i];
        if (row.active)
            continue;
        row = {};
        row.active = true;
        row.id = runtime.next_settings_id++;
        row.section = section_id;
        row.label = label_hash;
        row.text = text;
        runtime.settings_values[i] = static_cast<uint8_t>(value);
        row.value = runtime.settings_values[i];
        row.changed = false;
        *out_id = row.id;
        return VISE_OK;
    }
    return VISE_ERR_OUT_OF_MEMORY;
}

vise_status_t settings_row_remove_impl(GameUiRuntime& runtime, uint32_t id) noexcept
{
    if (id == 0u)
        return VISE_ERR_INVALID_ARG;
    const vise_status_t ready = settings_require_ready(runtime);
    if (ready != VISE_OK)
        return ready;

    std::lock_guard<std::mutex> guard(runtime.settings_mutex);
    for (std::size_t i = 0; i < runtime.settings_rows.size(); ++i) {
        auto& row = runtime.settings_rows[i];
        if (row.active && row.id == id) {
            row.active = false;
            row.text.clear();
            runtime.settings_values[i] = 0u;
            return VISE_OK;
        }
    }
    return VISE_ERR_NOT_FOUND;
}

vise_status_t settings_row_poll_impl(
    GameUiRuntime& runtime,
    uint32_t id,
    int32_t* out_value,
    int32_t* out_changed) noexcept
{
    if (!out_value || !out_changed || id == 0u)
        return VISE_ERR_INVALID_ARG;
    const vise_status_t ready = settings_require_ready(runtime);
    if (ready != VISE_OK)
        return ready;

    std::lock_guard<std::mutex> guard(runtime.settings_mutex);
    for (std::size_t i = 0; i < runtime.settings_rows.size(); ++i) {
        auto& row = runtime.settings_rows[i];
        if (row.active && row.id == id) {
            *out_value = static_cast<int32_t>(runtime.settings_values[i]);
            *out_changed = row.changed ? 1 : 0;
            row.changed = false;
            return VISE_OK;
        }
    }
    return VISE_ERR_NOT_FOUND;
}


bool is_pause_list_shape(void* element) noexcept
{
    if (read_u32(element, source_child_count_offset) != 7u)
        return false;
    void* child = read_pointer(element, source_first_child_offset);
    void* settings_child = nullptr;
    void* stack_child = nullptr;
    uint32_t first_count = 0u;
    bool same_rows = true;
    std::size_t index = 0u;
    for (; child && index < 7u; child = read_pointer(child, source_next_sibling_offset), ++index) {
        const uint32_t child_count = read_u32(child, source_child_count_offset);
        if (index == 0u) {
            first_count = child_count;
        } else if (index <= 5u && child_count != first_count) {
            same_rows = false;
        }
        if (index == 5u)
            settings_child = child;
        if (index == 6u)
            stack_child = child;
    }
    if (index != 7u || !settings_child || !stack_child || !same_rows || first_count < 3u)
        return false;
    if (read_u32(stack_child, source_child_count_offset) != 3u)
        return false;
    return true;
}

bool widget_class_is(GameUiRuntime& runtime, void* widget, uint32_t rva) noexcept
{
    return widget && read_pointer(widget, widget_vtable_offset) ==
                        reinterpret_cast<void*>(static_cast<uintptr_t>(runtime.image_base + rva));
}

bool find_text_with_hash(
    GameUiRuntime& runtime,
    void* node,
    uint32_t hash,
    std::size_t depth,
    void** out) noexcept
{
    if (!node || depth > 8u)
        return false;
    const bool text = widget_class_is(runtime, node, settings_text_vtable_rva) ||
                      widget_class_is(runtime, node, settings_text_derived_vtable_rva);
    if (text && read_u32(node, pause_row_text_label_offset) == hash) {
        *out = node;
        return true;
    }
    const uint32_t count = read_u32(node, widget_child_count_offset);
    void* const array = read_pointer(node, widget_child_array_offset);
    if (!array || count == 0u || count > widget_children_limit)
        return false;
    auto* const children = static_cast<void* const*>(array);
    for (uint32_t i = 0; i < count; ++i) {
        if (find_text_with_hash(runtime, children[i], hash, depth + 1u, out))
            return true;
    }
    return false;
}

void set_text_hashes(
    GameUiRuntime& runtime, void* node, uint32_t hash, std::size_t depth) noexcept
{
    if (!node || depth > 8u)
        return;
    const bool text = widget_class_is(runtime, node, settings_text_vtable_rva) ||
                      widget_class_is(runtime, node, settings_text_derived_vtable_rva);
    if (text && read_u32(node, pause_row_text_label_offset) == pause_settings_label) {
        write_u32(node, pause_row_text_label_offset, hash);
        std::memset(static_cast<uint8_t*>(node) + pause_row_text_resolved_offset, 0,
                    sizeof(void*));
    }
    const uint32_t count = read_u32(node, widget_child_count_offset);
    void* const array = read_pointer(node, widget_child_array_offset);
    if (!array || count == 0u || count > widget_children_limit)
        return;
    auto* const children = static_cast<void* const*>(array);
    for (uint32_t i = 0; i < count; ++i)
        set_text_hashes(runtime, children[i], hash, depth + 1u);
}

struct AttachWalk {
    GameUiRuntime* runtime = nullptr;
    std::size_t nodes = 0u;
    bool found_pause_list = false;
    std::array<uint32_t, pause_max_rows> labels{};
    std::size_t label_count = 0u;
};

void attach_walk(AttachWalk& walk, void* node, std::size_t depth) noexcept
{
    if (!node || depth > walk_depth_limit || walk.nodes >= walk_node_limit)
        return;
    ++walk.nodes;

    const uint32_t count = read_u32(node, widget_child_count_offset);
    void* const array = read_pointer(node, widget_child_array_offset);
    if (array && count > 0u && count <= widget_children_limit) {
        auto* const children = static_cast<void* const*>(array);
        std::array<void*, 12> rows{};
        std::size_t row_count = 0u;
        for (uint32_t i = 0; i < count; ++i) {
            void* const child = children[i];
            if (!widget_class_is(*walk.runtime, child, pause_row_vtable_rva))
                continue;
            if (row_count < rows.size())
                rows[row_count] = child;
            ++row_count;
        }
        if (!walk.found_pause_list && row_count >= 6u && rows[5]) {
            void* label_widget = nullptr;
            if (find_text_with_hash(*walk.runtime, rows[5], pause_settings_label, 0u,
                                    &label_widget)) {
                walk.found_pause_list = true;
                std::size_t assigned = 0u;
                for (std::size_t i = 6u;
                     i < row_count && assigned < walk.label_count; ++i, ++assigned) {
                    void* const row = rows[i];
                    set_text_hashes(*walk.runtime, row, walk.labels[assigned], 0u);
                    std::lock_guard<std::mutex> guard(walk.runtime->pause_mutex);
                    for (auto& entry : walk.runtime->pause_rows) {
                        if (entry.active && entry.label == walk.labels[assigned]) {
                            entry.widget = row;
                            break;
                        }
                    }
                }
                {
                    std::lock_guard<std::mutex> guard(walk.runtime->pause_mutex);
                    walk.runtime->pause_focused = -1;
                }
            }
        }
        for (uint32_t i = 0; i < count; ++i)
            attach_walk(walk, children[i], depth + 1u);
        return;
    }

}

std::array<uint8_t, 0x18> settings_reference_from_row(void* row) noexcept
{
    std::array<uint8_t, 0x18> reference{};
    std::memcpy(reference.data(),
                static_cast<const uint8_t*>(row) + settings_row_reference_offset,
                reference.size());
    return reference;
}

void* find_settings_section(void* rows, uint32_t hash) noexcept
{
    const uint32_t count = read_u32(rows, settings_sections_count_offset);
    void* const array = read_pointer(rows, settings_sections_array_offset);
    if (!array || count == 0u || count > 512u)
        return nullptr;
    auto* const sections = static_cast<uint8_t*>(array);
    for (uint32_t i = 0; i < count; ++i) {
        void* const section = sections + static_cast<std::size_t>(i) * settings_section_size;
        if (read_u32(section, settings_section_hash_offset) == hash)
            return section;
    }
    return nullptr;
}

void* first_bool_row_reference(GameUiRuntime& runtime, void* section) noexcept
{
    const uint32_t count = read_u32(section, settings_section_count_offset);
    void* const array = read_pointer(section, settings_section_rows_offset);
    if (!array || count == 0u || count > 512u)
        return nullptr;
    auto* const rows = static_cast<void* const*>(array);
    for (uint32_t i = 0; i < count; ++i) {
        void* const row = rows[i];
        if (row && read_pointer(row, widget_vtable_offset) ==
                       reinterpret_cast<void*>(static_cast<uintptr_t>(
                           runtime.image_base + settings_switch_row_vtable_rva)))
            return row;
    }
    return nullptr;
}

bool push_settings_row(GameUiRuntime& runtime, void* section, void* row) noexcept
{
    uint32_t room = read_u32(section, settings_section_room_offset);
    uint32_t count = read_u32(section, settings_section_count_offset);
    if (count >= room) {
        const uint32_t capacity = room == 0u ? 4u : room * 2u;
        runtime.game.settings_growth(section, capacity);
        room = read_u32(section, settings_section_room_offset);
        if (count >= room)
            return false;
    }
    void* const array = read_pointer(section, settings_section_rows_offset);
    if (!array)
        return false;
    static_cast<void**>(array)[count] = row;
    write_u32(section, settings_section_count_offset, count + 1u);
    return true;
}

struct PauseInsertCall {
    GameUiRuntime* runtime = nullptr;
    void* settings = nullptr;
    std::size_t wanted = 0u;
};

void pause_insert_thunk(void* user) noexcept
{
    auto& call = *static_cast<PauseInsertCall*>(user);
    void* previous = call.settings;
    for (std::size_t i = 0; i < call.wanted && call.settings && previous; ++i) {
        void* const copy = call.runtime->game.pause_copy_element(call.settings);
        if (!copy)
            break;
        call.runtime->game.pause_insert_after(copy, previous);
        previous = copy;
    }
}

struct AttachWalkCall {
    AttachWalk* walk = nullptr;
    void* root = nullptr;
};

void attach_walk_thunk(void* user) noexcept
{
    auto& call = *static_cast<AttachWalkCall*>(user);
    attach_walk(*call.walk, call.root, 0u);
}

struct SettingsBuildCall {
    GameUiRuntime* runtime = nullptr;
    void* rows = nullptr;
    std::array<uint32_t, settings_max_rows> labels{};
    std::array<std::size_t, settings_max_rows> slots{};
    std::array<uint8_t, settings_max_rows> values{};
    std::size_t row_count = 0u;
    int added = 0;
};

void settings_build_thunk(void* user) noexcept
{
    auto& call = *static_cast<SettingsBuildCall*>(user);
    void* const visual = find_settings_section(call.rows, settings_visual_effects_section);
    if (!visual)
        return;
    void* const reference = first_bool_row_reference(*call.runtime, visual);
    if (!reference)
        return;

    struct SectionKey {
        uint32_t hash;
        uint32_t extra;
    };
    SectionKey key{settings_section_title_hash, 0u};
    void* const section =
        call.runtime->game.settings_section_find(call.rows, reinterpret_cast<uint32_t*>(&key));
    if (!section)
        return;

    for (std::size_t i = 0; i < call.row_count; ++i) {
        auto reference_copy = settings_reference_from_row(reference);
        void* const value = &call.runtime->settings_values[call.slots[i]];
        std::memcpy(reference_copy.data() + 0x10u, &value, sizeof(value));
        void* const row = call.runtime->game.settings_row_maker(reference_copy.data());
        if (!row)
            continue;
        write_u32(row, settings_row_label_offset, call.labels[i]);
        write_u32(row, settings_row_help_offset, 0u);
        call.runtime->game.settings_row_refresh(row);
        call.runtime->game.settings_row_labels(row);
        static_cast<uint8_t*>(row)[settings_row_checked_offset] = call.values[i] ? 1u : 0u;
        if (!push_settings_row(*call.runtime, section, row))
            continue;
        ++call.added;
    }
}


vise_status_t VISE_CALL api_status(void* ctx, const char** out_text) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!out_text || !runtime)
        return VISE_ERR_INVALID_ARG;
    *out_text = runtime->status_text.data();
    return VISE_OK;
}

vise_status_t VISE_CALL api_notice_show(
    void* ctx,
    int32_t kind,
    const char* title,
    const char* body,
    uint64_t picture_key,
    float seconds,
    const char* const* answers,
    uint32_t answer_count,
    uint32_t* out_id) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!runtime)
        return VISE_ERR_INVALID_ARG;
    return notice_show_impl(*runtime, kind, title, body, picture_key, seconds, answers,
                            answer_count, out_id);
}

vise_status_t VISE_CALL api_hud_show(
    void* ctx,
    int32_t type,
    const char* title,
    const char* body,
    uint64_t picture_key,
    float seconds,
    const char* const* answers,
    uint32_t answer_count,
    uint32_t* out_id) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!runtime)
        return VISE_ERR_INVALID_ARG;
    return hud_show_impl(*runtime, type, title, body, picture_key, seconds, answers,
                         answer_count, out_id);
}

vise_status_t VISE_CALL api_hud_poll(
    void* ctx,
    uint32_t id,
    int32_t* out_answer) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    return runtime ? hud_poll_impl(*runtime, id, out_answer) : VISE_ERR_INVALID_ARG;
}

vise_status_t VISE_CALL api_notice_cancel(void* ctx, uint32_t id) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    return runtime ? notice_cancel_impl(*runtime, id) : VISE_ERR_INVALID_ARG;
}

vise_status_t VISE_CALL api_prompt_show(void* ctx, const char* desc, uint32_t* out_id) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!runtime)
        return VISE_ERR_INVALID_ARG;
    return prompt_show_impl(*runtime, desc, out_id);
}

vise_status_t VISE_CALL api_prompt_pressed(
    void* ctx,
    uint32_t id,
    int32_t* out_pressed) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!runtime)
        return VISE_ERR_INVALID_ARG;
    return prompt_pressed_impl(*runtime, id, out_pressed);
}

vise_status_t VISE_CALL api_prompt_hide(void* ctx, uint32_t id) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    return runtime ? prompt_hide_impl(*runtime, id) : VISE_ERR_INVALID_ARG;
}

vise_status_t VISE_CALL api_group_show(
    void* ctx,
    const char* heading,
    const char* const* choices,
    uint32_t choice_count,
    uint32_t* out_id) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!runtime)
        return VISE_ERR_INVALID_ARG;
    return group_show_impl(*runtime, heading, choices, choice_count, out_id);
}

vise_status_t VISE_CALL api_group_poll(
    void* ctx,
    uint32_t id,
    int32_t* out_choice) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    return runtime ? group_poll_impl(*runtime, id, out_choice) : VISE_ERR_INVALID_ARG;
}

vise_status_t VISE_CALL api_group_close(void* ctx, uint32_t id) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    return runtime ? group_close_impl(*runtime, id) : VISE_ERR_INVALID_ARG;
}

vise_status_t VISE_CALL api_page_show(
    void* ctx,
    const char* heading,
    const char* body,
    const char* const* buttons,
    uint32_t button_count,
    uint32_t priority,
    uint32_t background,
    uint64_t* out_handle) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!runtime)
        return VISE_ERR_INVALID_ARG;
    return page_show_impl(*runtime, heading, body, buttons, button_count, priority, background,
                          out_handle);
}

vise_status_t VISE_CALL api_page_close(void* ctx, uint64_t handle) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    return runtime ? page_close_impl(*runtime, handle) : VISE_ERR_INVALID_ARG;
}

vise_status_t VISE_CALL api_page_update(
    void* ctx,
    uint64_t handle,
    const char* heading,
    const char* body) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    return runtime ? page_update_impl(*runtime, handle, heading, body) : VISE_ERR_INVALID_ARG;
}

vise_status_t VISE_CALL api_page_poll(
    void* ctx,
    uint64_t handle,
    int32_t* out_slot) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    return runtime ? page_poll_impl(*runtime, handle, out_slot) : VISE_ERR_INVALID_ARG;
}

vise_status_t VISE_CALL api_phone_app_add(
    void* ctx, const char* name, const char*, uint64_t, uint32_t* out_id) noexcept
{
    if (!ctx || !name || name[0] == '\0' || !out_id)
        return VISE_ERR_INVALID_ARG;
    *out_id = 0u;
    return VISE_ERR_NOT_SUPPORTED;
}

vise_status_t VISE_CALL api_phone_app_remove(void* ctx, uint32_t id) noexcept
{
    if (!ctx || id == 0u)
        return VISE_ERR_INVALID_ARG;
    return VISE_ERR_NOT_SUPPORTED;
}

vise_status_t VISE_CALL api_phone_reminder_add(
    void* ctx, const char* title, const char* body, uint32_t* out_id) noexcept
{
    if (!ctx || !title || title[0] == '\0' || !body || body[0] == '\0' || !out_id)
        return VISE_ERR_INVALID_ARG;
    *out_id = 0u;
    return VISE_ERR_NOT_SUPPORTED;
}

vise_status_t VISE_CALL api_phone_message_send(
    void* ctx, const char* thread, const char* body, uint32_t* out_id) noexcept
{
    if (!ctx || !thread || thread[0] == '\0' || !body || body[0] == '\0' || !out_id)
        return VISE_ERR_INVALID_ARG;
    *out_id = 0u;
    return VISE_ERR_NOT_SUPPORTED;
}

vise_status_t VISE_CALL api_phone_feed_post(
    void* ctx, const char* title, const char*, uint64_t, uint32_t* out_id) noexcept
{
    if (!ctx || !title || title[0] == '\0' || !out_id)
        return VISE_ERR_INVALID_ARG;
    *out_id = 0u;
    return VISE_ERR_NOT_SUPPORTED;
}

vise_status_t VISE_CALL api_phone_wallpaper_set(void* ctx, uint64_t picture_key) noexcept
{
    if (!ctx || picture_key == 0u)
        return VISE_ERR_INVALID_ARG;
    return VISE_ERR_NOT_SUPPORTED;
}

vise_status_t VISE_CALL api_phone_picture_set(void* ctx, uint64_t picture_key) noexcept
{
    if (!ctx || picture_key == 0u)
        return VISE_ERR_INVALID_ARG;
    return VISE_ERR_NOT_SUPPORTED;
}

vise_status_t VISE_CALL api_pause_row_add(void* ctx, const char* label, uint32_t* out_id) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!runtime)
        return VISE_ERR_INVALID_ARG;
    return pause_row_add_impl(*runtime, label, out_id);
}

vise_status_t VISE_CALL api_pause_row_remove(void* ctx, uint32_t id) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!runtime)
        return VISE_ERR_INVALID_ARG;
    return pause_row_remove_impl(*runtime, id);
}

vise_status_t VISE_CALL api_settings_section_add(
    void* ctx, const char* name, uint32_t* out_id) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!runtime)
        return VISE_ERR_INVALID_ARG;
    return settings_section_add_impl(*runtime, name, out_id);
}

vise_status_t VISE_CALL api_settings_section_remove(void* ctx, uint32_t id) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!runtime)
        return VISE_ERR_INVALID_ARG;
    return settings_section_remove_impl(*runtime, id);
}

vise_status_t VISE_CALL api_settings_row_add(
    void* ctx, uint32_t section, const char* label, uint32_t* out_id) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!runtime)
        return VISE_ERR_INVALID_ARG;
    return settings_row_add_impl(*runtime, section, label, 0, 0, out_id);
}

vise_status_t VISE_CALL api_settings_row_add_ex(
    void* ctx,
    uint32_t section,
    const char* label,
    int32_t kind,
    int32_t value,
    uint32_t* out_id) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!runtime)
        return VISE_ERR_INVALID_ARG;
    return settings_row_add_impl(*runtime, section, label, kind, value, out_id);
}

vise_status_t VISE_CALL api_settings_row_poll(
    void* ctx, uint32_t id, int32_t* out_value, int32_t* out_changed) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!runtime)
        return VISE_ERR_INVALID_ARG;
    return settings_row_poll_impl(*runtime, id, out_value, out_changed);
}

vise_status_t VISE_CALL api_settings_row_remove(void* ctx, uint32_t id) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!runtime)
        return VISE_ERR_INVALID_ARG;
    return settings_row_remove_impl(*runtime, id);
}

vise_status_t VISE_CALL api_radio_station_add(
    void* ctx, const char* label, uint64_t picture_key, uint32_t* out_id) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!runtime)
        return VISE_ERR_INVALID_ARG;
    return radio_station_add_impl(*runtime, label, picture_key, out_id);
}

vise_status_t VISE_CALL api_radio_station_remove(void* ctx, uint32_t id) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    return runtime ? radio_station_remove_impl(*runtime, id) : VISE_ERR_INVALID_ARG;
}

vise_status_t VISE_CALL api_radio_tile_set(
    void* ctx, uint32_t id, uint64_t picture_key) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    return runtime ? radio_tile_set_impl(*runtime, id, picture_key) : VISE_ERR_INVALID_ARG;
}

vise_status_t VISE_CALL api_picture_load(
    void* ctx,
    const char* path,
    const char* name,
    uint64_t* out_key) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    if (!runtime)
        return VISE_ERR_INVALID_ARG;
    return picture_load_impl(*runtime, path, name, out_key);
}

vise_status_t VISE_CALL api_picture_release(void* ctx, uint64_t key) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    return runtime ? picture_release_impl(*runtime, key) : VISE_ERR_INVALID_ARG;
}

vise_status_t VISE_CALL api_picture_bind(
    void* ctx,
    uint64_t asset_key,
    uint64_t picture_key) noexcept
{
    auto* const runtime = static_cast<GameUiRuntime*>(ctx);
    return runtime ? picture_bind_impl(*runtime, asset_key, picture_key)
                   : VISE_ERR_INVALID_ARG;
}

bool verify_symbols(
    const SymbolSpec* specs,
    std::size_t count,
    uint64_t image_base,
    uint32_t image_size,
    uint32_t& verified,
    uint32_t& missing) noexcept
{
    verified = 0u;
    missing = 0u;
    for (std::size_t i = 0; i < count; ++i) {
        const auto& spec = specs[i];
        const std::size_t length = pattern_length(spec.pattern);
        const uint64_t end = static_cast<uint64_t>(spec.rva) + length;
        if (length == 0u || length > 64u || end > image_size ||
            !pattern_matches(reinterpret_cast<const void*>(
                                 static_cast<uintptr_t>(image_base + spec.rva)),
                             spec.pattern)) {
            ++missing;
        } else {
            ++verified;
        }
    }
    return missing == 0u;
}

void fill_hud_symbols(uint64_t image_base, GameUiGame& game) noexcept
{
    const auto at = [image_base](uint32_t rva) {
        return reinterpret_cast<void*>(static_cast<uintptr_t>(image_base + rva));
    };
    game.native_lock = at(hud_lock_object_rva);
    game.lock = reinterpret_cast<void (*)(void*)>(at(hud_lock_rva));
    game.unlock = reinterpret_cast<void (*)(void*)>(at(hud_unlock_rva));
    game.message_manager = reinterpret_cast<void* (*)()>(at(hud_manager_getter_rva));
    game.allocate = reinterpret_cast<void* (*)(uint64_t)>(at(hud_allocate_rva));
    game.set_string =
        reinterpret_cast<void (*)(void*, const char*)>(at(hud_set_string_rva));
    game.post =
        reinterpret_cast<uint32_t (*)(void*, uint32_t, void*)>(at(hud_post_rva));
    game.ctor_type0 = reinterpret_cast<void* (*)(void*)>(at(hud_ctor_type0_rva));
    game.ctor_type1 = reinterpret_cast<void* (*)(void*)>(at(hud_ctor_type1_rva));
    game.ctor_type3 = reinterpret_cast<void* (*)(void*)>(at(hud_ctor_type3_rva));
    game.ctor_type4 = reinterpret_cast<void* (*)(void*)>(at(hud_ctor_type4_rva));
    game.ctor_type6 = reinterpret_cast<void* (*)(void*)>(at(hud_ctor_type6_rva));
    game.ctor_type7 = reinterpret_cast<void* (*)(void*)>(at(hud_ctor_type7_rva));
    game.ctor_type8 = reinterpret_cast<void* (*)(void*)>(at(hud_ctor_type8_rva));
    game.ctor_type11 = reinterpret_cast<void* (*)(void*)>(at(hud_ctor_type11_rva));
    game.ctor_type12 = reinterpret_cast<void* (*)(void*)>(at(hud_ctor_type12_rva));
}

void fill_prompt_symbols(uint64_t image_base, GameUiGame& game) noexcept
{
    const auto at = [image_base](uint32_t rva) {
        return reinterpret_cast<void*>(static_cast<uintptr_t>(image_base + rva));
    };
    game.prompt_lookup =
        reinterpret_cast<void* (*)(int32_t)>(at(prompt_lookup_rva));
    game.prompt_set_text = reinterpret_cast<void (*)(void*, uint32_t, const char*)>(
        at(prompt_set_text_rva));
}

[[maybe_unused]] void fill_picture_symbols(uint64_t image_base, GameUiGame& game) noexcept
{
    const auto at = [image_base](uint32_t rva) {
        return reinterpret_cast<void*>(static_cast<uintptr_t>(image_base + rva));
    };
    game.picture_store = at(picture_store_rva);
    game.create_texture = reinterpret_cast<void* (*)(
        uint64_t, const void*, uint32_t, uint32_t, const void*, uint32_t, uint8_t, void*,
        uint64_t, void*)>(at(picture_create_texture_rva));
    game.make_dictionary =
        reinterpret_cast<void* (*)(void*)>(at(picture_make_dictionary_rva));
    game.add_texture = reinterpret_cast<bool (*)(void*, uint32_t, void*)>(
        at(picture_add_texture_rva));
    game.register_dictionary = reinterpret_cast<void (*)(void*, uint32_t*, uint64_t, void*)>(
        at(picture_register_dictionary_rva));
    game.key_exists =
        reinterpret_cast<bool (*)(void*, uint64_t)>(at(picture_key_exists_rva));
    game.slot_holders =
        reinterpret_cast<uint32_t (*)(void*, uint32_t)>(at(picture_slot_holders_rva));
    game.remove_slot =
        reinterpret_cast<void (*)(void*, uint32_t)>(at(picture_remove_slot_rva));
    game.release_texture = reinterpret_cast<void (*)(void*)>(at(picture_release_texture_rva));
}

void fill_override_symbols(uint64_t image_base, GameUiGame& game) noexcept
{
    const auto at = [image_base](uint32_t rva) {
        return reinterpret_cast<void*>(static_cast<uintptr_t>(image_base + rva));
    };
    game.store_picture = reinterpret_cast<void* (*)(void*, uint32_t, uint64_t, uint32_t,
                                                    void*)>(at(picture_store_lookup_rva));
    game.wrap_picture = reinterpret_cast<void* (*)(void*, void*, uint32_t, uint32_t, uint32_t,
                                                   uint64_t, void*)>(at(picture_wrap_rva));
}

bool verify_picture_gate(uint64_t image_base, uint32_t image_size) noexcept
{
    struct Site {
        uint32_t rva;
        const char* bytes;
    };
    static constexpr Site sites[] = {
        {0x13B88D7u, "E8 44 01 00 00"}, {0x22CAD03u, "E8 18 DD 0E FF"},
        {0x15BE764u, "E8 F7 01 00 00"}, {0x173CB25u, "E8 F6 BE C7 FF"},
        {0x13B89C7u, "E8 04 10 5B 00"},
    };
    for (const auto& site : sites) {
        if (static_cast<uint64_t>(site.rva) + 5u > image_size)
            return false;
        if (!pattern_matches(reinterpret_cast<const void*>(
                                 static_cast<uintptr_t>(image_base + site.rva)),
                             site.bytes))
            return false;
    }
    return true;
}

void fill_page_symbols(uint64_t image_base, GameUiGame& game) noexcept
{
    const auto at = [image_base](uint32_t rva) {
        return reinterpret_cast<void*>(static_cast<uintptr_t>(image_base + rva));
    };
    game.alert_manager = reinterpret_cast<void* (*)()>(at(0x53D54B0u));
    game.alert_push = reinterpret_cast<uint64_t (*)(
        void*, uint32_t, const char*, const void*, uint8_t, uint32_t)>(at(0x23598B0u));
    game.alert_remove =
        reinterpret_cast<void (*)(void*, uint64_t)>(at(0x2358900u));
    game.alert_update = reinterpret_cast<void (*)(void*, uint64_t, uint32_t, const char*)>(
        at(0x2359A50u));
}

void fill_pause_symbols(uint64_t image_base, GameUiGame& game) noexcept
{
    const auto at = [image_base](uint32_t rva) {
        return reinterpret_cast<void*>(static_cast<uintptr_t>(image_base + rva));
    };
    game.pause_parse_array =
        reinterpret_cast<void (*)(void*, void*, void*)>(at(0x4062610u));
    game.pause_copy_element = reinterpret_cast<void* (*)(void*)>(at(0x40786E0u));
    game.pause_insert_after = reinterpret_cast<void (*)(void*, void*)>(at(0x4FB59E0u));
    game.pause_attach =
        reinterpret_cast<void (*)(void*, void*, uint8_t)>(at(0x57E5AB0u));
    game.pause_send = reinterpret_cast<void (*)(void*, void*)>(at(0x591110u));
    game.pause_route = reinterpret_cast<int (*)(void*, void*)>(at(0x22BEE30u));
}

void fill_settings_symbols(uint64_t image_base, GameUiGame& game) noexcept
{
    const auto at = [image_base](uint32_t rva) {
        return reinterpret_cast<void*>(static_cast<uintptr_t>(image_base + rva));
    };
    game.settings_section_count =
        reinterpret_cast<int (*)(void*, uint32_t*)>(at(0x239E0A0u));
    game.settings_row_maker = reinterpret_cast<void* (*)(void*)>(at(0x23A1050u));
    game.settings_growth = reinterpret_cast<void (*)(void*, uint32_t)>(at(0x22BE480u));
    game.settings_section_find =
        reinterpret_cast<void* (*)(void*, uint32_t*)>(at(0x239E120u));
    game.settings_value_change =
        reinterpret_cast<void (*)(void*, void*)>(at(0x23A7A20u));
    game.settings_row_refresh = reinterpret_cast<void (*)(void*)>(at(0x23A39C0u));
    game.settings_row_labels = reinterpret_cast<void (*)(void*)>(at(0x23A36D0u));
}

bool verify_data_checks(
    const DataPointerCheck* checks,
    std::size_t count,
    uint64_t image_base,
    uint32_t image_size) noexcept
{
    for (std::size_t i = 0; i < count; ++i) {
        const auto& check = checks[i];
        const uint64_t at = static_cast<uint64_t>(check.rva) + check.offset;
        if (at + sizeof(uint64_t) > image_size)
            return false;
        uint64_t value = 0u;
        std::memcpy(&value,
                    reinterpret_cast<const void*>(static_cast<uintptr_t>(image_base + at)),
                    sizeof(value));
        if (value != image_base + check.value_rva)
            return false;
    }
    return true;
}

}  

uint64_t game_ui_picture_key(std::string_view name) noexcept
{
    return picture_key_for_name(name);
}

namespace {

std::atomic<GameUiRuntime*> g_active_runtime{nullptr};
std::atomic<void*> g_asset_original{nullptr};
std::atomic<void*> g_ready_original{nullptr};
std::atomic<void*> g_size_original{nullptr};

bool find_picture_by_key(
    GameUiRuntime& runtime,
    uint64_t key,
    uint64_t& picture_key,
    uint32_t& texture_hash,
    uint32_t& width,
    uint32_t& height) noexcept
{
    std::lock_guard<std::mutex> guard(runtime.picture_mutex);
    auto lookup = [&](uint64_t candidate) -> bool {
        for (const auto& entry : runtime.pictures) {
            if (entry.key == candidate) {
                picture_key = entry.key;
                texture_hash = entry.texture_hash;
                width = entry.width;
                height = entry.height;
                return true;
            }
        }
        return false;
    };
    if (lookup(key))
        return true;
    for (const auto& alias : runtime.aliases) {
        if (alias.asset_key == key && alias.picture_key != 0u)
            return lookup(alias.picture_key);
    }
    return false;
}

struct OverrideCall {
    GameUiGame* game = nullptr;
    void* renderer = nullptr;
    void* texture = nullptr;
    void* place = nullptr;
    uint32_t hash = 0u;
    uint32_t part = 0u;
    uint64_t key = 0u;
    void* result = nullptr;
};

void override_store_thunk(void* user)
{
    auto& call = *static_cast<OverrideCall*>(user);
    call.texture = call.game->store_picture(call.renderer, 1u, call.key, call.hash, call.place);
}

void override_wrap_thunk(void* user)
{
    auto& call = *static_cast<OverrideCall*>(user);
    if (!call.texture)
        return;
    call.result = call.game->wrap_picture(call.renderer, call.texture, 0u, call.part,
                                          0x3FFFFFu, call.key, call.place);
}

using AssetOverrideFn = void* (*)(void*, void*, uint64_t, void*);
using ReadyFn = int (*)(void*);
using SizeFn = bool (*)(void*, uint64_t);

}  

void game_ui_override_hook_install(
    void* asset_original,
    void* ready_original,
    void* size_original) noexcept
{
    g_asset_original.store(asset_original, std::memory_order_release);
    g_ready_original.store(ready_original, std::memory_order_release);
    g_size_original.store(size_original, std::memory_order_release);
}

void game_ui_set_override_ready(GameUiRuntime& runtime, bool ready) noexcept
{
    runtime.picture_override = ready && runtime.picture_ready;
    g_active_runtime.store(&runtime, std::memory_order_release);
}

extern "C" void* VISE_CALL game_ui_asset_override(
    void* context,
    void* data,
    uint64_t asset_key,
    void* place) noexcept
{
    GameUiRuntime* const runtime = g_active_runtime.load(std::memory_order_acquire);
    uint64_t picture_key = 0u;
    uint32_t hash = 0u;
    uint32_t width = 0u;
    uint32_t height = 0u;
    if (runtime && runtime->picture_override &&
        find_picture_by_key(*runtime, asset_key, picture_key, hash, width, height)) {
        void* const renderer =
            context ? *reinterpret_cast<void**>(static_cast<uint8_t*>(context) + 0x18u) : nullptr;
        if (!renderer)
            return nullptr;
        std::array<uint8_t, 0x40> place_copy{};
        if (place)
            std::memcpy(place_copy.data(), place, place_copy.size());

        OverrideCall call{};
        call.game = &runtime->game;
        call.renderer = renderer;
        call.place = place_copy.data();
        call.hash = hash;
        call.part = data ? *reinterpret_cast<uint32_t*>(static_cast<uint8_t*>(data) + 0x10u)
                         : 0u;
        call.key = picture_key;
        invoke_guarded(override_store_thunk, &call);
        invoke_guarded(override_wrap_thunk, &call);
        return call.result;
    }
    const auto original = reinterpret_cast<AssetOverrideFn>(
        g_asset_original.load(std::memory_order_acquire));
    return original ? original(context, data, asset_key, place) : nullptr;
}

extern "C" int VISE_CALL game_ui_picture_ready(void* reference) noexcept
{
    GameUiRuntime* const runtime = g_active_runtime.load(std::memory_order_acquire);
    if (runtime && runtime->picture_override && reference) {
        uint64_t key = 0u;
        std::memcpy(&key, static_cast<uint8_t*>(reference) + 8u, sizeof(key));
        uint64_t picture_key = 0u;
        uint32_t hash = 0u;
        uint32_t width = 0u;
        uint32_t height = 0u;
        if (find_picture_by_key(*runtime, key, picture_key, hash, width, height))
            return 4;  
    }
    const auto original =
        reinterpret_cast<ReadyFn>(g_ready_original.load(std::memory_order_acquire));
    return original ? original(reference) : 0;
}

extern "C" bool VISE_CALL game_ui_picture_size(void* out_size, uint64_t key) noexcept
{
    GameUiRuntime* const runtime = g_active_runtime.load(std::memory_order_acquire);
    if (runtime && runtime->picture_override && out_size) {
        uint64_t picture_key = 0u;
        uint32_t hash = 0u;
        uint32_t width = 0u;
        uint32_t height = 0u;
        if (find_picture_by_key(*runtime, key, picture_key, hash, width, height)) {
            *reinterpret_cast<uint16_t*>(out_size) = static_cast<uint16_t>(width);
            *reinterpret_cast<uint16_t*>(static_cast<uint8_t*>(out_size) + 2u) =
                static_cast<uint16_t>(height);
            return true;
        }
    }
    const auto original =
        reinterpret_cast<SizeFn>(g_size_original.load(std::memory_order_acquire));
    return original ? original(out_size, key) : false;
}

namespace {

std::atomic<void*> g_radio_original{nullptr};
using RadioParserFn = void (*)(void*, void*);

struct RadioGlobalProbe {
    uint64_t image_base = 0u;
    void* radio = nullptr;
    uint8_t* storage = nullptr;
    uint16_t count = 0u;
    bool valid = false;
};

void radio_global_probe_thunk(void* user)
{
    auto& probe = *static_cast<RadioGlobalProbe*>(user);
    auto* const global = reinterpret_cast<void**>(
        static_cast<uintptr_t>(probe.image_base + radio_object_global_rva));
    void* const radio = *global;
    if (!radio)
        return;
    if (*reinterpret_cast<void* const*>(radio) != reinterpret_cast<const void*>(
                                                  static_cast<uintptr_t>(probe.image_base +
                                                                         radio_vtable_rva)))
        return;
    const uint16_t count = *reinterpret_cast<uint16_t*>(static_cast<uint8_t*>(radio) + 0x10u);
    const uint16_t room = *reinterpret_cast<uint16_t*>(static_cast<uint8_t*>(radio) + 0x12u);
    auto* const storage = *reinterpret_cast<uint8_t**>(static_cast<uint8_t*>(radio) + 8u);
    if (count > radio_max_entries || room < count || (count != 0u && !storage))
        return;
    probe.radio = radio;
    probe.storage = storage;
    probe.count = count;
    probe.valid = true;
}

void cache_radio_title_entries(
    GameUiRuntime& runtime,
    const uint8_t* storage,
    uint16_t count) noexcept
{
    runtime.radio_title_count = count;
    runtime.radio_title_entries.clear();
    if (count == 0u)
        return;
    try {
        runtime.radio_title_entries.assign(storage, storage + static_cast<std::size_t>(count) *
                                                                    radio_entry_size);
    } catch (...) {
        runtime.radio_title_count = 0u;
    }
}

bool rebuild_radio_table_locked(GameUiRuntime& runtime) noexcept
{
    if (!runtime.radio_object)
        return false;

    std::size_t ours = 0u;
    for (const auto& station : runtime.radio_stations) {
        if (station.id != 0u)
            ++ours;
    }
    const std::size_t title_count = runtime.radio_title_count;
    const std::size_t total = title_count + ours;
    if (total > radio_max_entries)
        return false;

    auto* const storage = static_cast<uint8_t*>(
        runtime.game.allocate(static_cast<uint64_t>(total * radio_entry_size)));
    if (!storage && total != 0u)
        return false;

    if (title_count != 0u) {
        if (runtime.radio_title_entries.size() != title_count * radio_entry_size)
            return false;
        std::memcpy(storage, runtime.radio_title_entries.data(),
                    title_count * radio_entry_size);
    }

    std::size_t index = title_count;
    for (const auto& station : runtime.radio_stations) {
        if (station.id == 0u)
            continue;
        auto* const entry = storage + index * radio_entry_size;
        std::memset(entry, 0, radio_entry_size);
        std::memcpy(entry + 0u, &station.station_name, sizeof(station.station_name));
        std::memcpy(entry + 4u, &station.display_name, sizeof(station.display_name));
        std::memcpy(entry + 8u, &station.icon_key, sizeof(station.icon_key));
        std::memcpy(entry + 0x10u, &station.icon_hash, sizeof(station.icon_hash));
        ++index;
    }

    auto* const radio = static_cast<uint8_t*>(runtime.radio_object);
    *reinterpret_cast<void**>(radio + 8u) = storage;
    *reinterpret_cast<uint16_t*>(radio + 0x10u) = static_cast<uint16_t>(total);
    *reinterpret_cast<uint16_t*>(radio + 0x12u) = static_cast<uint16_t>(total);
    return true;
}

bool refresh_radio_from_global(GameUiRuntime& runtime) noexcept
{
    RadioGlobalProbe probe{};
    probe.image_base = runtime.image_base;
    const auto fault = invoke_guarded(radio_global_probe_thunk, &probe);
    if (fault.faulted || !probe.valid)
        return false;
    std::lock_guard<std::mutex> guard(runtime.radio_mutex);
    runtime.radio_object = probe.radio;
    cache_radio_title_entries(runtime, probe.storage, probe.count);
    return true;
}

void apply_radio_after_parse(GameUiRuntime& runtime, void* radio) noexcept
{
    if (!radio)
        return;
    if (*reinterpret_cast<void* const*>(radio) != reinterpret_cast<const void*>(
                                                  static_cast<uintptr_t>(runtime.image_base +
                                                                         radio_vtable_rva)))
        return;
    std::lock_guard<std::mutex> guard(runtime.radio_mutex);
    runtime.radio_object = radio;
    auto* const bytes = static_cast<uint8_t*>(radio);
    const uint16_t count = *reinterpret_cast<uint16_t*>(bytes + 0x10u);
    auto* const storage = *reinterpret_cast<uint8_t**>(bytes + 8u);
    if (count <= radio_max_entries)
        cache_radio_title_entries(runtime, storage, count);
    else {
        runtime.radio_title_count = 0u;
        runtime.radio_title_entries.clear();
    }
    (void)rebuild_radio_table_locked(runtime);
}

}  

void game_ui_radio_hook_install(void* original) noexcept
{
    g_radio_original.store(original, std::memory_order_release);
}

void game_ui_set_radio_ready(GameUiRuntime& runtime, bool hook_installed) noexcept
{
    runtime.radio_ready = runtime.radio_symbols_ok && hook_installed;
    runtime.radio_disabled.store(false, std::memory_order_release);
    runtime.radio_object = nullptr;
    runtime.radio_title_count = 0u;
    runtime.radio_title_entries.clear();
    {
        std::lock_guard<std::mutex> guard(runtime.radio_mutex);
        runtime.radio_stations.fill({});
        runtime.next_radio_id = 1u;
    }
}

extern "C" void VISE_CALL game_ui_radio_parser(void* parser, void* storage_field) noexcept
{
    const auto original =
        reinterpret_cast<RadioParserFn>(g_radio_original.load(std::memory_order_acquire));
    if (original)
        original(parser, storage_field);

    GameUiRuntime* const runtime = g_active_runtime.load(std::memory_order_acquire);
    if (!runtime || !runtime->radio_ready || !storage_field)
        return;
    apply_radio_after_parse(*runtime, static_cast<uint8_t*>(storage_field) - 8u);
}

uint32_t game_ui_text_add(std::string_view text) noexcept
{
    return TextHook::instance().add(text);
}

void* game_ui_text_lookup_entry(uint32_t hash) noexcept
{
    return TextHook::instance().lookup(hash);
}

bool game_ui_text_is_ours(uint32_t hash) noexcept
{
    return TextHook::instance().is_ours(hash);
}

void game_ui_text_reset() noexcept
{
    TextHook::instance().reset();
}

void game_ui_text_hook_install(void* original) noexcept
{
    g_text_original.store(original, std::memory_order_release);
}

void game_ui_button_hook_install(void* original) noexcept
{
    g_button_original.store(original, std::memory_order_release);
}

void game_ui_set_pages_ready(GameUiRuntime& runtime, bool text_hook_active) noexcept
{
    runtime.page_ready = runtime.page_symbols_ok && text_hook_active;
}

void game_ui_set_pause_ready(GameUiRuntime& runtime, bool ready) noexcept
{
    runtime.pause_ready = ready && runtime.pause_symbols_ok;
    refresh_game_ui_status(runtime);
}

void game_ui_set_settings_ready(GameUiRuntime& runtime, bool ready) noexcept
{
    runtime.settings_ready = ready && runtime.settings_symbols_ok;
    refresh_game_ui_status(runtime);
}

uint32_t game_ui_text_add_fixed(uint32_t hash, std::string_view text) noexcept
{
    return TextHook::instance().add_fixed(hash, text) ? hash : 0u;
}

namespace {

std::atomic<void*> g_pause_parse_original{nullptr};
std::atomic<void*> g_pause_attach_original{nullptr};
std::atomic<void*> g_pause_send_original{nullptr};
std::atomic<void*> g_pause_route_original{nullptr};
std::atomic<void*> g_settings_count_original{nullptr};
std::atomic<void*> g_settings_change_original{nullptr};

}  

void game_ui_pause_hook_install(
    void* parse_original,
    void* attach_original,
    void* send_original,
    void* route_original) noexcept
{
    g_pause_parse_original.store(parse_original, std::memory_order_release);
    g_pause_attach_original.store(attach_original, std::memory_order_release);
    g_pause_send_original.store(send_original, std::memory_order_release);
    g_pause_route_original.store(route_original, std::memory_order_release);
}

void game_ui_settings_hook_install(void* count_original, void* change_original) noexcept
{
    g_settings_count_original.store(count_original, std::memory_order_release);
    g_settings_change_original.store(change_original, std::memory_order_release);
}

namespace {

void* pause_settings_source(void* element) noexcept
{
    void* child = read_pointer(element, source_first_child_offset);
    for (std::size_t index = 0; child && index < 5u;
         child = read_pointer(child, source_next_sibling_offset), ++index) {
    }
    return child;
}

void pause_close_open_pages(GameUiRuntime& runtime) noexcept
{
    std::array<uint64_t, pause_max_rows> handles{};
    std::size_t count = 0u;
    {
        std::lock_guard<std::mutex> guard(runtime.pause_mutex);
        for (auto& row : runtime.pause_rows) {
            if (row.page != 0u) {
                if (count < handles.size())
                    handles[count++] = row.page;
                row.page = 0u;
            }
        }
    }
    for (std::size_t i = 0; i < count; ++i) {
        PageEvents::instance().remove(handles[i]);
        PageHandleCall call{};
        call.game = &runtime.game;
        call.handle = handles[i];
        (void)invoke_guarded(page_handle_thunk, &call);
    }
}

}  

extern "C" void VISE_CALL game_ui_pause_parse_array(
    void* parser, void* element, void* destination) noexcept
{
    const auto original =
        reinterpret_cast<void (*)(void*, void*, void*)>(
            g_pause_parse_original.load(std::memory_order_acquire));
    if (!original)
        return;
    GameUiRuntime* const runtime = g_active_runtime.load(std::memory_order_acquire);
    thread_local int depth = 0;
    if (!runtime || !runtime->pause_ready || !element || depth != 0 ||
        pause_active_count(*runtime) == 0u || !is_pause_list_shape(element)) {
        ++depth;
        original(parser, element, destination);
        --depth;
        return;
    }

    std::size_t wanted = 0u;
    {
        std::lock_guard<std::mutex> guard(runtime->pause_mutex);
        for (const auto& row : runtime->pause_rows)
            wanted += row.active ? 1u : 0u;
        ++runtime->pause_shape_matches;
    }
    PauseInsertCall insert{};
    insert.runtime = runtime;
    insert.settings = pause_settings_source(element);
    insert.wanted = wanted;
    const auto insert_report = invoke_guarded(pause_insert_thunk, &insert);
    if (insert_report.faulted) {
        runtime->pause_ready = false;
        report(*runtime, "game ui pause rows: parser insertion faulted; pause rows are off "
                         "until the game restarts");
        original(parser, element, destination);
        return;
    }

    ++depth;
    original(parser, element, destination);
    --depth;
}

extern "C" void VISE_CALL game_ui_pause_attach(
    void* node, void* root, uint8_t first) noexcept
{
    const auto original = reinterpret_cast<void (*)(void*, void*, uint8_t)>(
        g_pause_attach_original.load(std::memory_order_acquire));
    if (!original)
        return;
    GameUiRuntime* const runtime = g_active_runtime.load(std::memory_order_acquire);
    if (!runtime || !runtime->pause_ready || !root) {
        original(node, root, first);
        return;
    }

    AttachWalk walk{};
    walk.runtime = runtime;
    {
        std::lock_guard<std::mutex> guard(runtime->pause_mutex);
        for (const auto& row : runtime->pause_rows) {
            if (row.active && walk.label_count < walk.labels.size())
                walk.labels[walk.label_count++] = row.label;
        }
    }
    AttachWalkCall walk_call{&walk, root};
    const auto walk_report = invoke_guarded(attach_walk_thunk, &walk_call);
    if (walk_report.faulted) {
        runtime->pause_ready = false;
        report(*runtime, "game ui pause rows: widget walk faulted; pause rows are off until "
                         "the game restarts");
        original(node, root, first);
        return;
    }

    if (walk.found_pause_list) {
        pause_close_open_pages(*runtime);
        uint32_t matches = 0u;
        {
            std::lock_guard<std::mutex> guard(runtime->pause_mutex);
            matches = runtime->pause_shape_matches;
            runtime->pause_shape_matches = 0u;
        }
        char text[160] = {};
        std::snprintf(text, sizeof(text),
                      "our rows went into %u sources of the pause list since the last attach",
                      matches);
        report(*runtime, text);
    }

    original(node, root, first);
}

extern "C" void VISE_CALL game_ui_pause_send(void* widget, void* message) noexcept
{
    const auto original = reinterpret_cast<void (*)(void*, void*)>(
        g_pause_send_original.load(std::memory_order_acquire));
    if (!original) {
        return;
    }
    GameUiRuntime* const runtime = g_active_runtime.load(std::memory_order_acquire);
    if (runtime && runtime->pause_ready && widget && message) {
        void* const vtable = read_pointer(message, 0u);
        const auto offset = reinterpret_cast<uintptr_t>(vtable) -
                            static_cast<uintptr_t>(runtime->image_base);
        if (offset == pause_focus_gained_rva || offset == pause_focus_lost_rva) {
            std::lock_guard<std::mutex> guard(runtime->pause_mutex);
            for (std::size_t i = 0; i < runtime->pause_rows.size(); ++i) {
                if (!runtime->pause_rows[i].active ||
                    runtime->pause_rows[i].widget != widget)
                    continue;
                if (offset == pause_focus_gained_rva)
                    runtime->pause_focused = static_cast<int32_t>(i);
                else if (runtime->pause_focused == static_cast<int32_t>(i))
                    runtime->pause_focused = -1;
                break;
            }
        }
    }
    original(widget, message);
}

extern "C" int VISE_CALL game_ui_pause_route(void* router, void* event) noexcept
{
    const auto original = reinterpret_cast<int (*)(void*, void*)>(
        g_pause_route_original.load(std::memory_order_acquire));
    if (!original)
        return 0;
    GameUiRuntime* const runtime = g_active_runtime.load(std::memory_order_acquire);
    if (runtime && runtime->pause_ready && event) {
        void* const vtable = read_pointer(event, 0u);
        const auto offset = reinterpret_cast<uintptr_t>(vtable) -
                            static_cast<uintptr_t>(runtime->image_base);
        if (offset == pause_event_a_rva) {
            int32_t focused = -1;
            bool active = false;
            bool page_open = false;
            {
                std::lock_guard<std::mutex> guard(runtime->pause_mutex);
                focused = runtime->pause_focused;
                if (focused >= 0 &&
                    static_cast<std::size_t>(focused) < runtime->pause_rows.size()) {
                    active = runtime->pause_rows[static_cast<std::size_t>(focused)].active;
                }
                for (const auto& row : runtime->pause_rows)
                    page_open = page_open || (row.active && row.page != 0u);
            }
            if (active) {
                if (!page_open)
                    pause_open_page(*runtime, focused);
                return 1;  
            }
        }
    }
    return original(router, event);
}

extern "C" int VISE_CALL game_ui_settings_section_count(
    void* rows, uint32_t* count) noexcept
{
    const auto original = reinterpret_cast<int (*)(void*, uint32_t*)>(
        g_settings_count_original.load(std::memory_order_acquire));
    if (!original)
        return 0;
    int result = original(rows, count);
    GameUiRuntime* const runtime = g_active_runtime.load(std::memory_order_acquire);
    if (!runtime || !runtime->settings_ready || !rows)
        return result;
    if (read_u32(rows, settings_rows_tab_offset) != settings_display_tab)
        return result;

    SettingsBuildCall build{};
    build.runtime = runtime;
    build.rows = rows;
    {
        std::lock_guard<std::mutex> guard(runtime->settings_mutex);
        if (!runtime->settings_section_active)
            return result;
        for (std::size_t i = 0; i < runtime->settings_rows.size(); ++i) {
            if (!runtime->settings_rows[i].active)
                continue;
            if (build.row_count < build.labels.size()) {
                build.labels[build.row_count] = runtime->settings_rows[i].label;
                build.slots[build.row_count] = i;
                build.values[build.row_count] = runtime->settings_values[i];
                ++build.row_count;
            }
        }
    }
    if (build.row_count == 0u)
        return result;

    const auto build_report = invoke_guarded(settings_build_thunk, &build);
    if (build_report.faulted) {
        runtime->settings_ready = false;
        report(*runtime, "game ui settings rows: builder faulted; Settings rows are off until "
                         "the game restarts");
        return result;
    }
    if (count && build.added > 0)
        *count += static_cast<uint32_t>(build.added);
    return result + build.added;
}

extern "C" void VISE_CALL game_ui_settings_value_change(void* page, void* address) noexcept
{
    const auto original = reinterpret_cast<void (*)(void*, void*)>(
        g_settings_change_original.load(std::memory_order_acquire));
    GameUiRuntime* const runtime = g_active_runtime.load(std::memory_order_acquire);
    if (runtime && runtime->settings_ready && address) {
        std::lock_guard<std::mutex> guard(runtime->settings_mutex);
        for (std::size_t i = 0; i < runtime->settings_rows.size(); ++i) {
            if (address != static_cast<void*>(&runtime->settings_values[i]))
                continue;
            if (runtime->settings_rows[i].active) {
                runtime->settings_rows[i].changed = true;
                runtime->settings_rows[i].value =
                    *static_cast<const uint8_t*>(address);
            }
            return;
        }
    }
    if (original)
        original(page, address);
}

void game_ui_page_events_reset() noexcept
{
    PageEvents::instance().reset();
}

extern "C" void* VISE_CALL game_ui_text_lookup(
    void* table,
    uint32_t hash,
    uint8_t exact,
    void* table_found) noexcept
{
    if (void* const entry = TextHook::instance().lookup(hash)) {
        if (table)
            *static_cast<uint64_t*>(table) = text_any_table;
        if (table_found)
            *static_cast<uint64_t*>(table_found) = text_any_table;
        return entry;
    }
    const auto original = reinterpret_cast<TextLookupFn>(
        g_text_original.load(std::memory_order_acquire));
    return original ? original(table, hash, exact, table_found) : nullptr;
}

extern "C" void VISE_CALL game_ui_button_event(void* manager, void* payload) noexcept
{
    uint64_t handle = 0u;
    uint32_t action = 0u;
    if (payload) {
        std::memcpy(&handle, static_cast<const uint8_t*>(payload) + 8u, sizeof(handle));
        std::memcpy(&action, static_cast<const uint8_t*>(payload) + 0x10u, sizeof(action));
        if (handle != 0u)
            PageEvents::instance().record(handle, action);
    }
    const auto original = reinterpret_cast<ButtonEventFn>(
        g_button_original.load(std::memory_order_acquire));
    if (original)
        original(manager, payload);

    if (handle != 0u &&
        (action == page_action_a || action == page_action_b || action == page_action_x ||
         action == page_action_y || action == page_action_fifth)) {
        if (GameUiRuntime* const runtime = g_active_runtime.load(std::memory_order_acquire))
            pause_page_button(*runtime, handle);
    }
}

GameUiRuntime::~GameUiRuntime() noexcept
{
    GameUiRuntime* expected = this;
    g_active_runtime.compare_exchange_strong(expected, nullptr, std::memory_order_acq_rel);
}

const vise_gameui_api_v1* make_game_ui_api(GameUiRuntime& runtime)
{
    g_active_runtime.store(&runtime, std::memory_order_release);
    auto& api = runtime.api;
    api = {};
    api.size = static_cast<uint32_t>(sizeof(vise_gameui_api_v1));
    api.version = VISE_GAMEUI_API_VERSION;
    api.available = (runtime.hud_ready || runtime.prompt_ready || runtime.picture_ready ||
                     runtime.page_ready || runtime.pause_ready || runtime.settings_ready)
                        ? 1u
                        : 0u;
    api.ctx = &runtime;
    api.status = &api_status;
    api.notice_show = &api_notice_show;
    api.notice_cancel = &api_notice_cancel;
    api.hud_show = &api_hud_show;
    api.hud_poll = &api_hud_poll;
    api.prompt_show = &api_prompt_show;
    api.prompt_pressed = &api_prompt_pressed;
    api.prompt_hide = &api_prompt_hide;
    api.group_show = &api_group_show;
    api.group_poll = &api_group_poll;
    api.group_close = &api_group_close;
    api.page_show = &api_page_show;
    api.page_close = &api_page_close;
    api.page_update = &api_page_update;
    api.page_poll = &api_page_poll;
    api.phone_app_add = &api_phone_app_add;
    api.phone_app_remove = &api_phone_app_remove;
    api.phone_reminder_add = &api_phone_reminder_add;
    api.phone_message_send = &api_phone_message_send;
    api.phone_feed_post = &api_phone_feed_post;
    api.phone_wallpaper_set = &api_phone_wallpaper_set;
    api.phone_picture_set = &api_phone_picture_set;
    api.pause_row_add = &api_pause_row_add;
    api.pause_row_remove = &api_pause_row_remove;
    api.settings_section_add = &api_settings_section_add;
    api.settings_section_remove = &api_settings_section_remove;
    api.settings_row_add = &api_settings_row_add;
    api.settings_row_remove = &api_settings_row_remove;
    api.settings_row_add_ex = &api_settings_row_add_ex;
    api.settings_row_poll = &api_settings_row_poll;
    api.radio_station_add = &api_radio_station_add;
    api.radio_station_remove = &api_radio_station_remove;
    api.radio_tile_set = &api_radio_tile_set;
    api.picture_load = &api_picture_load;
    api.picture_release = &api_picture_release;
    api.picture_bind = &api_picture_bind;
    return &api;
}

bool init_game_ui(
    GameUiRuntime& runtime,
    uint64_t image_base,
    uint32_t image_size,
    std::string_view build,
    std::string_view scripts_dir,
    NativeRegistry* natives,
    bool (*thread_ready)() noexcept,
    bool (*script_ready)() noexcept,
    void (*log)(void* user, const char* text) noexcept,
    void* log_user,
    uint32_t& out_hud_verified,
    uint32_t& out_hud_missing) noexcept
{
    runtime.game = {};
    runtime.natives = natives;
    runtime.scripts_dir.assign(scripts_dir.begin(), scripts_dir.end());
    runtime.image_base = image_base;
    runtime.thread_ready = thread_ready;
    runtime.script_ready = script_ready;
    runtime.log = log;
    runtime.log_user = log_user;
    runtime.hud_ready = false;
    runtime.prompt_ready = false;
    runtime.picture_ready = false;
    runtime.picture_override_symbols_ok = false;
    runtime.picture_override = false;
    runtime.page_symbols_ok = false;
    runtime.page_ready = false;
    runtime.radio_symbols_ok = false;
    runtime.radio_ready = false;
    runtime.radio_disabled.store(false, std::memory_order_release);
    runtime.radio_object = nullptr;
    runtime.radio_title_count = 0u;
    runtime.radio_title_entries.clear();
    runtime.pause_symbols_ok = false;
    runtime.pause_ready = false;
    runtime.settings_symbols_ok = false;
    runtime.settings_ready = false;
    runtime.hud_disabled.store(false, std::memory_order_release);
    runtime.prompt_disabled.store(false, std::memory_order_release);
    game_ui_text_reset();
    game_ui_page_events_reset();
    {
        std::lock_guard<std::mutex> guard(runtime.track_mutex);
        runtime.notices.fill({});
        runtime.prompts.fill({});
        runtime.groups.fill({});
        runtime.next_group_id = 0x40000001u;
    }
    {
        std::lock_guard<std::mutex> guard(runtime.picture_mutex);
        runtime.pictures.fill({});
        runtime.aliases.fill({});
    }
    {
        std::lock_guard<std::mutex> guard(runtime.pause_mutex);
        runtime.pause_rows.fill({});
        runtime.pause_focused = -1;
        runtime.pause_shape_matches = 0u;
        runtime.next_pause_id = 0x4C415200u;
    }
    {
        std::lock_guard<std::mutex> guard(runtime.settings_mutex);
        runtime.settings_rows.fill({});
        runtime.settings_values.fill(0u);
        runtime.settings_section_id = 0u;
        runtime.settings_section_active = false;
        runtime.settings_section_name.clear();
        runtime.next_settings_id = 0x4C415300u;
    }

    out_hud_verified = 0u;
    out_hud_missing = static_cast<uint32_t>(hud_symbol_count);

    if (build != "1.0.2.1") {
        std::array<char, 768> status{};
        std::snprintf(status.data(), status.size(),
                      "unsupported build '%.*s' (only 1.0.2.1 has an address table); "
                      "every surface is not_supported",
                      static_cast<int>(build.size()), build.data());
        runtime.status_text = status;
        return false;
    }

    uint32_t hud_verified = 0u;
    uint32_t hud_missing = 0u;
    const bool hud_verified_all = verify_symbols(hud_symbols, hud_symbol_count, image_base,
                                                 image_size, hud_verified, hud_missing);
    out_hud_verified = hud_verified;
    out_hud_missing = hud_missing;
    if (hud_verified_all && hud_lock_object_rva < image_size) {
        fill_hud_symbols(image_base, runtime.game);
        runtime.hud_ready = true;
    }

    uint32_t prompt_verified = 0u;
    uint32_t prompt_missing = 0u;
    const bool prompt_verified_all =
        verify_symbols(prompt_symbols, prompt_symbol_count, image_base, image_size,
                       prompt_verified, prompt_missing);
    if (prompt_verified_all && natives) {
        fill_prompt_symbols(image_base, runtime.game);
        runtime.prompt_ready = true;
    }

    uint32_t picture_verified = 0u;
    uint32_t picture_missing = 0u;
    const bool picture_verified_all =
        verify_symbols(picture_symbols, picture_symbol_count, image_base, image_size,
                       picture_verified, picture_missing);
    if constexpr (enable_picture_path && picture_decoding_available) {
        if (picture_verified_all && picture_store_rva < image_size) {
            fill_picture_symbols(image_base, runtime.game);
            runtime.picture_ready = true;
        }
    } else {
        (void)picture_verified_all;
    }

    uint32_t override_verified = 0u;
    uint32_t override_missing = 0u;
    const bool override_verified_all =
        verify_symbols(override_symbols, override_symbol_count, image_base, image_size,
                       override_verified, override_missing);
    if (override_verified_all && verify_picture_gate(image_base, image_size)) {
        fill_override_symbols(image_base, runtime.game);
        runtime.picture_override_symbols_ok = true;
    }

    uint32_t page_verified = 0u;
    uint32_t page_missing = 0u;
    const bool page_verified_all =
        verify_symbols(page_symbols, page_symbol_count, image_base, image_size, page_verified,
                       page_missing);
    if (page_verified_all) {
        fill_page_symbols(image_base, runtime.game);
        runtime.page_symbols_ok = true;
    }

    uint32_t radio_verified = 0u;
    uint32_t radio_missing = 0u;
    runtime.radio_symbols_ok = verify_symbols(radio_symbols, radio_symbol_count, image_base,
                                              image_size, radio_verified, radio_missing);

    uint32_t pause_verified = 0u;
    uint32_t pause_missing = 0u;
    const bool pause_verified_all =
        verify_symbols(pause_symbols, pause_symbol_count, image_base, image_size, pause_verified,
                       pause_missing);
    if (pause_verified_all &&
        verify_data_checks(pause_data_checks, pause_data_check_count, image_base, image_size)) {
        fill_pause_symbols(image_base, runtime.game);
        runtime.pause_symbols_ok = true;
    }

    uint32_t settings_verified = 0u;
    uint32_t settings_missing = 0u;
    const bool settings_verified_all =
        verify_symbols(settings_symbols, settings_symbol_count, image_base, image_size,
                       settings_verified, settings_missing);
    if (settings_verified_all &&
        verify_data_checks(settings_data_checks, settings_data_check_count, image_base,
                           image_size)) {
        fill_settings_symbols(image_base, runtime.game);
        runtime.settings_symbols_ok = true;
    }

    runtime.status_hud_verified = hud_verified;
    runtime.status_hud_missing = hud_missing;
    runtime.status_prompt_verified = prompt_verified;
    runtime.status_picture_verified = picture_verified;
    runtime.status_page_verified = page_verified;
    runtime.status_radio_verified = radio_verified;
    runtime.status_pause_verified = pause_verified;
    runtime.status_settings_verified = settings_verified;
    refresh_game_ui_status(runtime);

    return runtime.hud_ready || runtime.prompt_ready || runtime.picture_ready ||
           runtime.page_symbols_ok || runtime.radio_symbols_ok || runtime.pause_symbols_ok ||
           runtime.settings_symbols_ok;
}

}  

