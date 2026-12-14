#ifndef VISE_GAME_UI_RUNTIME_HPP
#define VISE_GAME_UI_RUNTIME_HPP


#include <vise/game_ui.hpp>
#include <vise/native_registry.hpp>

#include <array>
#include <atomic>
#include <mutex>
#include <string>
#include <string_view>
#include <vector>

namespace vise::core {

struct GameUiGame {
    void* native_lock = nullptr;
    void (*lock)(void*) = nullptr;
    void (*unlock)(void*) = nullptr;
    void* (*message_manager)() = nullptr;
    void* (*allocate)(uint64_t) = nullptr;
    void (*set_string)(void*, const char*) = nullptr;
    uint32_t (*post)(void*, uint32_t, void*) = nullptr;
    void* (*ctor_type0)(void*) = nullptr;
    void* (*ctor_type1)(void*) = nullptr;
    void* (*ctor_type3)(void*) = nullptr;
    void* (*ctor_type4)(void*) = nullptr;
    void* (*ctor_type6)(void*) = nullptr;
    void* (*ctor_type7)(void*) = nullptr;
    void* (*ctor_type8)(void*) = nullptr;
    void* (*ctor_type11)(void*) = nullptr;
    void* (*ctor_type12)(void*) = nullptr;
    void* (*prompt_lookup)(int32_t handle) = nullptr;
    void (*prompt_set_text)(void* prompt, uint32_t label_hash, const char* text) = nullptr;

    void* picture_store = nullptr;  
    void* (*create_texture)(
        uint64_t name,
        const void* desc,
        uint32_t a3,
        uint32_t a4,
        const void* source,
        uint32_t flags,
        uint8_t a7,
        void* a8,
        uint64_t a9,
        void* existing) = nullptr;
    void* (*make_dictionary)(void* dictionary) = nullptr;
    bool (*add_texture)(void* dictionary, uint32_t texture_hash, void* texture) = nullptr;
    void (*register_dictionary)(
        void* store_slot,
        uint32_t* out_slot,
        uint64_t key,
        void* dictionary) = nullptr;
    bool (*key_exists)(void* store, uint64_t key) = nullptr;
    uint32_t (*slot_holders)(void* store, uint32_t slot) = nullptr;
    void (*remove_slot)(void* store_slot, uint32_t slot) = nullptr;
    void (*release_texture)(void* texture) = nullptr;
    void* (*store_picture)(void* renderer, uint32_t use, uint64_t key, uint32_t hash,
                           void* part) = nullptr;
    void* (*wrap_picture)(void* renderer, void* texture, uint32_t a3, uint32_t part,
                          uint32_t slot, uint64_t key, void* place) = nullptr;

    void* (*alert_manager)() = nullptr;
    uint64_t (*alert_push)(
        void* manager,
        uint32_t heading_hash,
        const char* body,
        const void* buttons,
        uint8_t priority,
        uint32_t background) = nullptr;
    void (*alert_remove)(void* manager, uint64_t handle) = nullptr;
    void (*alert_update)(
        void* manager,
        uint64_t handle,
        uint32_t heading_hash,
        const char* body) = nullptr;

    void (*pause_parse_array)(void* parser, void* element, void* destination) = nullptr;
    void* (*pause_copy_element)(void* element) = nullptr;
    void (*pause_insert_after)(void* element, void* previous) = nullptr;
    void (*pause_attach)(void* node, void* root, uint8_t first) = nullptr;
    void (*pause_send)(void* widget, void* message) = nullptr;
    int (*pause_route)(void* router, void* event) = nullptr;

    int (*settings_section_count)(void* rows, uint32_t* count) = nullptr;
    void* (*settings_row_maker)(void* reference) = nullptr;
    void (*settings_growth)(void* section, uint32_t capacity) = nullptr;
    void* (*settings_section_find)(void* rows, uint32_t* hash) = nullptr;
    void (*settings_value_change)(void* page, void* address) = nullptr;
    void (*settings_row_refresh)(void* row) = nullptr;
    void (*settings_row_labels)(void* row) = nullptr;
};

struct GameUiRuntime;

const vise_gameui_api_v1* make_game_ui_api(GameUiRuntime& runtime);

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
    uint32_t& out_hud_missing) noexcept;

struct GameUiRuntime {
    GameUiGame game{};
    NativeRegistry* natives = nullptr;
    std::string scripts_dir;
    uint64_t image_base = 0u;
    bool (*thread_ready)() noexcept = nullptr;
    bool (*script_ready)() noexcept = nullptr;
    void (*log)(void* user, const char* text) noexcept = nullptr;
    void* log_user = nullptr;
    bool hud_ready = false;
    bool prompt_ready = false;
    bool picture_ready = false;  
    bool picture_override_symbols_ok = false;
    bool picture_override = false;  
    bool page_symbols_ok = false;
    bool page_ready = false;  
    bool radio_symbols_ok = false;
    bool radio_ready = false;
    std::atomic<bool> radio_disabled{false};
    bool pause_symbols_ok = false;
    bool pause_ready = false;     
    bool settings_symbols_ok = false;
    bool settings_ready = false;  
    std::atomic<bool> hud_disabled{false};
    std::atomic<bool> prompt_disabled{false};

    struct PauseRowEntry {
        bool active = false;
        uint32_t id = 0u;
        uint32_t label = 0u;   
        uint32_t button = 0u;  
        std::string body;
        void* widget = nullptr;  
        uint64_t page = 0u;      
    };
    struct SettingsRowEntry {
        bool active = false;
        uint32_t id = 0u;
        uint32_t section = 0u;
        uint32_t label = 0u;  
        std::string text;
        uint8_t value = 0u;     
        bool changed = false;   
    };
    std::mutex pause_mutex;  
    std::array<PauseRowEntry, 4> pause_rows{};
    int32_t pause_focused = -1;
    uint32_t pause_shape_matches = 0u;
    std::mutex settings_mutex;  
    std::array<SettingsRowEntry, 8> settings_rows{};
    std::array<uint8_t, 8> settings_values{};  
    uint32_t settings_section_id = 0u;
    bool settings_section_active = false;
    std::string settings_section_name;
    uint32_t next_settings_id = 0x4C415300u;  
    uint32_t next_pause_id = 0x4C415200u;

    struct NoticeEntry {
        uint32_t id = 0u;
        uint32_t type = 0u;
        uint32_t prompt_count = 0u;
        std::array<uint32_t, 4> prompts{};
    };
    struct PromptEntry {
        uint32_t id = 0u;
    };
    struct GroupEntry {
        uint32_t id = 0u;
        uint32_t prompt_count = 0u;
        std::array<uint32_t, 4> prompts{};
    };
    struct PictureEntry {
        uint64_t key = 0u;
        uint32_t texture_hash = 0u;
        uint32_t slot = 0u;
        uint32_t width = 0u;
        uint32_t height = 0u;
        void* dictionary = nullptr;
        void* texture = nullptr;
        std::string path;
        std::string name;
    };
    struct PictureAlias {
        uint64_t asset_key = 0u;
        uint64_t picture_key = 0u;
    };
    std::mutex picture_mutex;  
    std::array<PictureEntry, 16> pictures{};
    std::array<PictureAlias, 16> aliases{};
    std::mutex track_mutex;
    std::array<NoticeEntry, 32> notices{};
    std::array<PromptEntry, 32> prompts{};
    std::array<GroupEntry, 16> groups{};
    uint32_t next_group_id = 0x40000001u;

    struct RadioStation {
        uint32_t id = 0u;
        uint32_t station_name = 0u;
        uint32_t display_name = 0u;
        uint64_t icon_key = 0u;
        uint32_t icon_hash = 0u;
    };
    std::mutex radio_mutex;  
    std::array<RadioStation, 16> radio_stations{};
    uint32_t next_radio_id = 1u;
    std::vector<uint8_t> radio_title_entries;  
    uint32_t radio_title_count = 0u;
    void* radio_object = nullptr;

    std::array<char, 768> status_text{};
    uint32_t status_hud_verified = 0u;
    uint32_t status_hud_missing = 0u;
    uint32_t status_prompt_verified = 0u;
    uint32_t status_picture_verified = 0u;
    uint32_t status_page_verified = 0u;
    uint32_t status_radio_verified = 0u;
    uint32_t status_pause_verified = 0u;
    uint32_t status_settings_verified = 0u;
    vise_gameui_api_v1 api{};

    GameUiRuntime() = default;
    ~GameUiRuntime() noexcept;
};

inline constexpr uint64_t gameui_clear_message_request_hash = 0x028F05B3DB4CB0FAull;
inline constexpr uint64_t gameui_prompt_register_begin_hash = 0xA5AE6BE6FB06821Bull;
inline constexpr uint64_t gameui_prompt_set_control_action_hash = 0x6B5F7DA74ACAD48Bull;
inline constexpr uint64_t gameui_prompt_set_type_hash = 0x6406DC4E0B5A3BAFull;
inline constexpr uint64_t gameui_prompt_set_standard_mode_hash = 0x66888BE43399A986ull;
inline constexpr uint64_t gameui_prompt_end_registration_hash = 0x5DD527460855D969ull;
inline constexpr uint64_t gameui_prompt_is_just_pressed_hash = 0xE2C0533AD878339Eull;
inline constexpr uint64_t gameui_prompt_delete_hash = 0xB2EC30A6FF121772ull;
inline constexpr uint32_t gameui_prompt_control_action = 0x5181713Du;  

uint64_t game_ui_picture_key(std::string_view name) noexcept;

uint32_t game_ui_text_add(std::string_view text) noexcept;
uint32_t game_ui_text_add_fixed(uint32_t hash, std::string_view text) noexcept;
void* game_ui_text_lookup_entry(uint32_t hash) noexcept;
bool game_ui_text_is_ours(uint32_t hash) noexcept;
void game_ui_text_reset() noexcept;
void game_ui_text_hook_install(void* original) noexcept;
void game_ui_button_hook_install(void* original) noexcept;
void game_ui_override_hook_install(
    void* asset_original,
    void* ready_original,
    void* size_original) noexcept;
void game_ui_set_override_ready(GameUiRuntime& runtime, bool ready) noexcept;
void game_ui_set_pages_ready(GameUiRuntime& runtime, bool text_hook_active) noexcept;
void game_ui_radio_hook_install(void* original) noexcept;
void game_ui_set_radio_ready(GameUiRuntime& runtime, bool hook_installed) noexcept;
void game_ui_set_pause_ready(GameUiRuntime& runtime, bool ready) noexcept;
void game_ui_set_settings_ready(GameUiRuntime& runtime, bool ready) noexcept;
void game_ui_pause_hook_install(
    void* parse_original,
    void* attach_original,
    void* send_original,
    void* route_original) noexcept;
void game_ui_settings_hook_install(void* count_original, void* change_original) noexcept;
void game_ui_page_events_reset() noexcept;

extern "C" void VISE_CALL game_ui_pause_parse_array(
    void* parser, void* element, void* destination) noexcept;
extern "C" void VISE_CALL game_ui_pause_attach(
    void* node, void* root, uint8_t first) noexcept;
extern "C" void VISE_CALL game_ui_pause_send(void* widget, void* message) noexcept;
extern "C" int VISE_CALL game_ui_pause_route(void* router, void* event) noexcept;
extern "C" int VISE_CALL game_ui_settings_section_count(
    void* rows, uint32_t* count) noexcept;
extern "C" void VISE_CALL game_ui_settings_value_change(
    void* page, void* address) noexcept;

extern "C" void* VISE_CALL game_ui_asset_override(
    void* context,
    void* data,
    uint64_t asset_key,
    void* place) noexcept;
extern "C" int VISE_CALL game_ui_picture_ready(void* reference) noexcept;
extern "C" bool VISE_CALL game_ui_picture_size(void* out_size, uint64_t key) noexcept;
extern "C" void VISE_CALL game_ui_radio_parser(void* parser, void* storage_field) noexcept;
extern "C" void* VISE_CALL game_ui_text_lookup(
    void* table,
    uint32_t hash,
    uint8_t exact,
    void* table_found) noexcept;
extern "C" void VISE_CALL game_ui_button_event(void* manager, void* payload) noexcept;

}  

#endif  
