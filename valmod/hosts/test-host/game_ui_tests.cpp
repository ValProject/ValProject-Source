
#include <vise/game_ui_runtime.hpp>

#include <array>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <filesystem>
#include <fstream>
#include <map>
#include <string>
#include <vector>

namespace {

using namespace vise::core;

#define CHECK(...)                                                                \
    do {                                                                          \
        if (!(__VA_ARGS__)) {                                                     \
            std::fprintf(stderr, "%s:%d: %s\n", __func__, __LINE__, #__VA_ARGS__); \
            return false;                                                         \
        }                                                                         \
    } while (false)

struct RecordSnapshot {
    std::array<uint8_t, 0x100> bytes{};
    std::size_t size = 0u;
    uint32_t type = 0u;
    void* manager = nullptr;
};

struct Fake {
    std::array<uint8_t, 0x200> record{};
    std::array<uint8_t, 0x40> dictionary{};
    std::array<uint8_t, 0x100> texture{};
    std::array<uint8_t, 0x40> store{};
    RecordSnapshot posted{};
    std::map<std::size_t, std::string> strings;
    std::vector<std::string> calls;
    int lock_depth = 0;
    bool no_manager = false;
    bool fault_in_post = false;
    bool thread_ok = true;
    bool script_ok = true;
    bool key_exists = false;
    uint32_t next_id = 77u;
    uint8_t manager{};
    uint8_t lock_object{};
    uint8_t prompt_object{};
    int32_t prompt_handle = 0;
    uint64_t allocated_size = 0u;
    std::string prompt_text;
    int create_calls = 0;
    int register_calls = 0;
    int remove_calls = 0;
    int dict_dtor_calls = 0;
    uint32_t registered_slot = 5u;
    uint64_t page_handle = 0x1122334455667788ull;
    int page_push_calls = 0;
    int page_remove_calls = 0;
    int page_update_calls = 0;
    uint32_t page_heading = 0u;
    uint32_t page_background = 0u;
    uint8_t page_priority = 0u;
    std::array<uint32_t, 5> page_labels{};
    uint32_t page_label_count = 0u;
    std::string page_body;
};

Fake g_fake;

std::size_t offset_in_record(const void* p)
{
    return static_cast<std::size_t>(static_cast<const uint8_t*>(p) - g_fake.record.data());
}

std::string record_string(std::size_t offset)
{
    const auto it = g_fake.strings.find(offset);
    return it == g_fake.strings.end() ? std::string{} : it->second;
}

template <typename T>
T record_value(std::size_t offset)
{
    T value{};
    std::memcpy(&value, g_fake.posted.bytes.data() + offset, sizeof(value));
    return value;
}

uint32_t read_u32_test(const void* base, std::size_t offset)
{
    uint32_t value = 0u;
    std::memcpy(&value, static_cast<const uint8_t*>(base) + offset, sizeof(value));
    return value;
}

void fake_lock(void* lock)
{
    g_fake.calls.push_back(lock == &g_fake.lock_object ? "lock" : "lock?");
    ++g_fake.lock_depth;
}

void fake_unlock(void* lock)
{
    g_fake.calls.push_back(lock == &g_fake.lock_object ? "unlock" : "unlock?");
    --g_fake.lock_depth;
}

void* fake_manager()
{
    return g_fake.no_manager ? nullptr : &g_fake.manager;
}

void* fake_allocate(uint64_t size)
{
    if (size > g_fake.record.size())
        return nullptr;
    g_fake.allocated_size = size;
    if (size == 0x40u) {
        g_fake.dictionary.fill(0);
        return g_fake.dictionary.data();
    }
    g_fake.record.fill(0xCC);
    return g_fake.record.data();
}

void fake_set_string(void* field, const char* text)
{
    g_fake.strings[offset_in_record(field)] = text ? text : "";
}

uint32_t fake_post(void* manager, uint32_t type, void* record)
{
    if (g_fake.fault_in_post)
        return 0u;
    g_fake.posted.size = static_cast<std::size_t>(g_fake.allocated_size);
    std::memcpy(g_fake.posted.bytes.data(), record, g_fake.posted.bytes.size());
    g_fake.posted.type = type;
    g_fake.posted.manager = manager;
    return g_fake.next_id;
}

template <uint32_t Type>
void* fake_ctor(void* record)
{
    std::memset(record, 0, 0x10);
    return record;
}

void* fake_prompt_lookup(int32_t handle)
{
    g_fake.prompt_handle = handle;
    return handle == 42 ? &g_fake.prompt_object : nullptr;
}

void fake_prompt_set_text(void* prompt, uint32_t, const char* text)
{
    if (prompt == &g_fake.prompt_object)
        g_fake.prompt_text = text ? text : "";
}

void fake_dict_dtor(void*, int)
{
    ++g_fake.dict_dtor_calls;
}

void* g_dict_vtable[1] = {reinterpret_cast<void*>(&fake_dict_dtor)};

void* fake_create_texture(
    uint64_t,
    const void*,
    uint32_t,
    uint32_t,
    const void*,
    uint32_t,
    uint8_t,
    void*,
    uint64_t,
    void*)
{
    ++g_fake.create_calls;
    g_fake.texture.fill(0);
    *reinterpret_cast<uint16_t*>(g_fake.texture.data() + 0x46u) = 1u;
    return g_fake.texture.data();
}

void* fake_make_dictionary(void* dictionary)
{
    *reinterpret_cast<void**>(dictionary) = g_dict_vtable;
    *reinterpret_cast<uint32_t*>(static_cast<uint8_t*>(dictionary) + 0x18u) = 1u;
    return dictionary;
}

bool fake_add_texture(void*, uint32_t, void*)
{
    return true;
}

void fake_register_dictionary(void*, uint32_t* out_slot, uint64_t, void*)
{
    ++g_fake.register_calls;
    *out_slot = g_fake.registered_slot;
}

bool fake_key_exists(void*, uint64_t)
{
    return g_fake.key_exists;
}

uint32_t fake_slot_holders(void*, uint32_t)
{
    return 1u;
}

void fake_remove_slot(void*, uint32_t)
{
    ++g_fake.remove_calls;
}

void fake_release_texture(void*)
{
    ++g_fake.dict_dtor_calls;
}

void* fake_alert_manager()
{
    return &g_fake.manager;
}

uint64_t fake_alert_push(
    void*,
    uint32_t heading,
    const char* body,
    const void* buttons,
    uint8_t priority,
    uint32_t background)
{
    ++g_fake.page_push_calls;
    g_fake.page_heading = heading;
    g_fake.page_body = body ? body : "";
    g_fake.page_priority = priority;
    g_fake.page_background = background;
    g_fake.page_label_count = 0u;
    if (buttons) {
        const auto* labels = static_cast<const uint32_t*>(buttons);
        for (uint32_t i = 0; i < 5u && labels[i] != 0u; ++i) {
            g_fake.page_labels[i] = labels[i];
            ++g_fake.page_label_count;
        }
    }
    return g_fake.page_handle;
}

void fake_alert_remove(void*, uint64_t)
{
    ++g_fake.page_remove_calls;
}

void fake_alert_update(void*, uint64_t, uint32_t heading, const char* body)
{
    ++g_fake.page_update_calls;
    g_fake.page_heading = heading;
    g_fake.page_body = body ? body : "";
}

void fake_button_original(void*, void*) {}

struct PauseSettingsFake {
    int pause_copies = 0;
    int pause_inserts = 0;
    int pause_parse_calls = 0;
    std::array<std::array<uint8_t, 0x68>, 8> pause_copies_storage{};
    int pause_attach_calls = 0;
    int pause_send_calls = 0;
    int pause_route_calls = 0;
    int settings_count_calls = 0;
    int settings_maker_calls = 0;
    int settings_refresh_calls = 0;
    int settings_labels_calls = 0;
    int settings_original_changes = 0;
    int settings_growth_calls = 0;
    int settings_section_find_calls = 0;
    std::array<uint8_t, 0x100> settings_row{};
    std::array<uint8_t, 0x18> settings_reference{};
    uint8_t* our_section = nullptr;
};

PauseSettingsFake g_ps;

void* fake_pause_copy_element(void*)
{
    if (g_ps.pause_copies >= static_cast<int>(g_ps.pause_copies_storage.size()))
        return nullptr;
    auto* const copy = g_ps.pause_copies_storage[g_ps.pause_copies++].data();
    return copy;
}

void fake_pause_insert_after(void*, void*)
{
    ++g_ps.pause_inserts;
}

void fake_pause_parse_array(void*, void*, void*)
{
    ++g_ps.pause_parse_calls;
}

void fake_pause_attach(void*, void*, uint8_t)
{
    ++g_ps.pause_attach_calls;
}

void fake_pause_send(void*, void*)
{
    ++g_ps.pause_send_calls;
}

int fake_pause_route(void*, void*)
{
    ++g_ps.pause_route_calls;
    return 7;
}

int fake_settings_count(void* rows, uint32_t* count)
{
    ++g_ps.settings_count_calls;
    (void)rows;
    if (count)
        *count = 10u;
    return 10;
}

void* fake_settings_row_maker(void* reference)
{
    ++g_ps.settings_maker_calls;
    std::memcpy(g_ps.settings_reference.data(), reference, g_ps.settings_reference.size());
    g_ps.settings_row.fill(0);
    return g_ps.settings_row.data();
}

void fake_settings_growth(void* section, uint32_t capacity)
{
    ++g_ps.settings_growth_calls;
    *reinterpret_cast<uint32_t*>(section) = capacity;
}

void* fake_settings_section_find(void*, uint32_t* hash)
{
    ++g_ps.settings_section_find_calls;
    if (g_ps.our_section && hash)
        *reinterpret_cast<uint32_t*>(g_ps.our_section + 0x10u) = *hash;
    return g_ps.our_section;
}

void fake_settings_row_refresh(void*)
{
    ++g_ps.settings_refresh_calls;
}

void fake_settings_row_labels(void*)
{
    ++g_ps.settings_labels_calls;
}

void fake_settings_value_change(void*, void*)
{
    ++g_ps.settings_original_changes;
}

bool fake_thread_ready() noexcept
{
    return g_fake.thread_ok;
}

bool fake_script_ready() noexcept
{
    return g_fake.script_ok;
}

void fake_log(void*, const char*) noexcept {}

GameUiGame fake_game();

void configure_runtime(GameUiRuntime& runtime, NativeRegistry* natives)
{
    runtime.game = fake_game();
    runtime.natives = natives;
    runtime.thread_ready = &fake_thread_ready;
    runtime.script_ready = &fake_script_ready;
    runtime.log = &fake_log;
    runtime.hud_ready = true;
    runtime.prompt_ready = true;
}

GameUiGame fake_game()
{
    GameUiGame game{};
    game.native_lock = &g_fake.lock_object;
    game.lock = &fake_lock;
    game.unlock = &fake_unlock;
    game.message_manager = &fake_manager;
    game.allocate = &fake_allocate;
    game.set_string = &fake_set_string;
    game.post = &fake_post;
    game.ctor_type0 = &fake_ctor<0>;
    game.ctor_type1 = &fake_ctor<1>;
    game.ctor_type3 = &fake_ctor<3>;
    game.ctor_type4 = &fake_ctor<4>;
    game.ctor_type6 = &fake_ctor<6>;
    game.ctor_type7 = &fake_ctor<7>;
    game.ctor_type8 = &fake_ctor<8>;
    game.ctor_type11 = &fake_ctor<11>;
    game.ctor_type12 = &fake_ctor<12>;
    game.prompt_lookup = &fake_prompt_lookup;
    game.prompt_set_text = &fake_prompt_set_text;
    game.picture_store = g_fake.store.data();
    game.create_texture = &fake_create_texture;
    game.make_dictionary = &fake_make_dictionary;
    game.add_texture = &fake_add_texture;
    game.register_dictionary = &fake_register_dictionary;
    game.key_exists = &fake_key_exists;
    game.slot_holders = &fake_slot_holders;
    game.remove_slot = &fake_remove_slot;
    game.release_texture = &fake_release_texture;
    game.alert_manager = &fake_alert_manager;
    game.alert_push = &fake_alert_push;
    game.alert_remove = &fake_alert_remove;
    game.alert_update = &fake_alert_update;
    game.pause_parse_array = &fake_pause_parse_array;
    game.pause_copy_element = &fake_pause_copy_element;
    game.pause_insert_after = &fake_pause_insert_after;
    game.pause_attach = &fake_pause_attach;
    game.pause_send = &fake_pause_send;
    game.pause_route = &fake_pause_route;
    game.settings_section_count = &fake_settings_count;
    game.settings_row_maker = &fake_settings_row_maker;
    game.settings_growth = &fake_settings_growth;
    game.settings_section_find = &fake_settings_section_find;
    game.settings_value_change = &fake_settings_value_change;
    game.settings_row_refresh = &fake_settings_row_refresh;
    game.settings_row_labels = &fake_settings_row_labels;
    return game;
}

void reset_fake()
{
    g_fake = Fake{};
    g_ps = PauseSettingsFake{};
}


struct PromptCalls {
    int begin = 0;
    int set_type = 0;
    int control = 0;
    int standard = 0;
    int end = 0;
    int pressed_asks = 0;
    int deletes = 0;
};

PromptCalls g_prompts;
int32_t g_last_type = 0;
uint32_t g_last_action = 0u;

vise_status_t fake_prompt_begin(void*, NativeCallContext& ctx) noexcept
{
    ++g_prompts.begin;
    ctx.set_return_i32(42);
    return VISE_OK;
}

vise_status_t fake_prompt_set_type(void*, NativeCallContext& ctx) noexcept
{
    ++g_prompts.set_type;
    g_last_type = ctx.arg_i32(1);
    return VISE_OK;
}

vise_status_t fake_prompt_control(void*, NativeCallContext& ctx) noexcept
{
    ++g_prompts.control;
    g_last_action = static_cast<uint32_t>(ctx.arg_u64(1));
    return VISE_OK;
}

vise_status_t fake_prompt_standard(void*, NativeCallContext&) noexcept
{
    ++g_prompts.standard;
    return VISE_OK;
}

vise_status_t fake_prompt_end(void*, NativeCallContext&) noexcept
{
    ++g_prompts.end;
    return VISE_OK;
}

vise_status_t fake_prompt_pressed(void*, NativeCallContext& ctx) noexcept
{
    ++g_prompts.pressed_asks;
    ctx.set_return_i32(1);
    return VISE_OK;
}

vise_status_t fake_prompt_delete(void*, NativeCallContext&) noexcept
{
    ++g_prompts.deletes;
    return VISE_OK;
}

vise_status_t fake_clear_message(void*, NativeCallContext&) noexcept
{
    return VISE_OK;
}

bool register_fake_prompt_natives(NativeRegistry& registry)
{
    g_prompts = {};
    return registry.register_native(gameui_prompt_register_begin_hash, &fake_prompt_begin) ==
               VISE_OK &&
           registry.register_native(gameui_prompt_set_type_hash, &fake_prompt_set_type) ==
               VISE_OK &&
           registry.register_native(gameui_prompt_set_control_action_hash,
                                    &fake_prompt_control) == VISE_OK &&
           registry.register_native(gameui_prompt_set_standard_mode_hash,
                                    &fake_prompt_standard) == VISE_OK &&
           registry.register_native(gameui_prompt_end_registration_hash, &fake_prompt_end) ==
               VISE_OK &&
           registry.register_native(gameui_prompt_is_just_pressed_hash,
                                    &fake_prompt_pressed) == VISE_OK &&
           registry.register_native(gameui_prompt_delete_hash, &fake_prompt_delete) == VISE_OK &&
           registry.register_native(gameui_clear_message_request_hash, &fake_clear_message) ==
               VISE_OK;
}


bool test_tip_notice()
{
    reset_fake();
    GameUiRuntime runtime{}; configure_runtime(runtime, nullptr);
    const auto* api = make_game_ui_api(runtime);
    CHECK(api && api->size == sizeof(vise_gameui_api_v1));
    CHECK(api->version == VISE_GAMEUI_API_VERSION);
    CHECK(api->available == 1u);

    uint32_t id = 0u;
    CHECK(api->notice_show(api->ctx, VISE_GAMEUI_NOTICE_TIP, "Title", "A tip", 0u, 0.0f, nullptr, 0u,
                           &id) == VISE_OK);
    CHECK(id == 77u);
    CHECK(g_fake.posted.type == 4u);
    CHECK(g_fake.posted.size == 0x68u);
    CHECK(record_value<uint32_t>(0x48u) == 4u);
    CHECK(record_value<uint32_t>(0x34u) == 0xEDE11BCFu);
    CHECK(std::fabs(record_value<float>(0x4Cu) - 7.5f) < 0.001f);
    CHECK(record_string(0x60u) == "A tip");
    CHECK(g_fake.lock_depth == 0);
    return true;
}

bool test_card_notice()
{
    reset_fake();
    GameUiRuntime runtime{}; configure_runtime(runtime, nullptr);
    const auto* api = make_game_ui_api(runtime);

    uint32_t id = 0u;
    CHECK(api->notice_show(api->ctx, VISE_GAMEUI_NOTICE_CARD, "Card title", "Card line",
                           0x1122334455667788ull, 3.0f, nullptr, 0u, &id) == VISE_OK);
    CHECK(id == 77u);
    CHECK(g_fake.posted.type == 12u);
    CHECK(g_fake.posted.size == 0xC8u);
    CHECK(record_value<uint32_t>(0x34u) == 0x33104E7Cu);
    CHECK(std::fabs(record_value<float>(0x4Cu) - 3.0f) < 0.001f);
    CHECK(record_value<uint64_t>(0x58u) == 0x1122334455667788ull);
    CHECK(record_string(0x98u) == "Card title");
    CHECK(record_string(0xA8u) == "Card line");
    return true;
}

bool test_banner_and_big()
{
    reset_fake();
    GameUiRuntime runtime{}; configure_runtime(runtime, nullptr);
    const auto* api = make_game_ui_api(runtime);

    uint32_t id = 0u;
    CHECK(api->notice_show(api->ctx, VISE_GAMEUI_NOTICE_BANNER, "Banner", "", 0u, 0.0f, nullptr, 0u,
                           &id) == VISE_OK);
    CHECK(g_fake.posted.type == 0u);
    CHECK(g_fake.posted.size == 0xD8u);
    CHECK(record_string(0xD0u) == "Banner");

    reset_fake();
    CHECK(api->notice_show(api->ctx, VISE_GAMEUI_NOTICE_BIG, "Headline", "Details", 0u,
                           0.0f, nullptr, 0u, &id) == VISE_OK);
    CHECK(g_fake.posted.type == 1u);
    CHECK(g_fake.posted.size == 0x70u);
    CHECK(record_string(0x60u) == "Headline");
    CHECK(record_string(0x58u) == "Details");
    return true;
}

bool test_choice_and_stubs()
{
    reset_fake();
    GameUiRuntime runtime{}; configure_runtime(runtime, nullptr);
    const auto* api = make_game_ui_api(runtime);
    uint32_t id = 1u;
    CHECK(api->notice_show(api->ctx, VISE_GAMEUI_NOTICE_CHOICE, "Choice", "Body", 0u, 0.0f,
                           nullptr, 0u, &id) == VISE_OK);
    CHECK(id == 77u);
    CHECK(g_fake.posted.type == 7u);
    CHECK(g_fake.posted.size == 0xF8u);
    CHECK(record_value<uint32_t>(0x34u) == 0xF77A5ECEu);
    CHECK(record_string(0x60u) == "Choice");
    CHECK(record_string(0x70u) == "Body");

    CHECK(api->hud_show(api->ctx, 2, "No", "No", 0u, 0.0f, nullptr, 0u, &id) ==
          VISE_ERR_NOT_SUPPORTED);
    CHECK(api->hud_show(api->ctx, 5, "No", "No", 0u, 0.0f, nullptr, 0u, &id) ==
          VISE_ERR_NOT_SUPPORTED);

    CHECK(api->group_show(api->ctx, "Heading", nullptr, 0u, &id) == VISE_ERR_INVALID_ARG);
    CHECK(api->group_close(api->ctx, id) == VISE_ERR_NOT_FOUND);
    const char* page_button[] = {"OK"};
    uint64_t page_handle = 0u;
    CHECK(api->page_show(api->ctx, "head", "body", page_button, 1u, 0u, 0u,
                         &page_handle) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->page_close(api->ctx, 1u) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->phone_app_add(api->ctx, "app", "label", 0u, &id) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->phone_app_remove(api->ctx, 1u) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->phone_reminder_add(api->ctx, "r", "b", &id) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->phone_message_send(api->ctx, "t", "b", &id) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->phone_feed_post(api->ctx, "t", "b", 0u, &id) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->phone_wallpaper_set(api->ctx, 1u) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->phone_picture_set(api->ctx, 1u) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->pause_row_add(api->ctx, "row", &id) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->pause_row_remove(api->ctx, 77u) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->settings_section_add(api->ctx, "sec", &id) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->settings_section_remove(api->ctx, 77u) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->settings_row_add(api->ctx, 1u, "row", &id) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->settings_row_remove(api->ctx, 77u) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->radio_station_add(api->ctx, "station", 1u, &id) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->radio_station_remove(api->ctx, 1u) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->radio_tile_set(api->ctx, 1u, 1u) == VISE_ERR_NOT_SUPPORTED);
    return true;
}

bool test_thread_gate()
{
    reset_fake();
    GameUiRuntime runtime{}; configure_runtime(runtime, nullptr);
    const auto* api = make_game_ui_api(runtime);
    uint32_t id = 0u;
    g_fake.thread_ok = false;
    CHECK(api->notice_show(api->ctx, VISE_GAMEUI_NOTICE_TIP, "T", "B", 0u, 0.0f, nullptr, 0u, &id) ==
          VISE_ERR_UNAVAILABLE);
    CHECK(g_fake.posted.manager == nullptr);
    return true;
}

bool test_prompt()
{
    reset_fake();
    NativeRegistry registry;
    CHECK(register_fake_prompt_natives(registry));
    GameUiRuntime runtime{}; configure_runtime(runtime, &registry);
    const auto* api = make_game_ui_api(runtime);

    uint32_t id = 0u;
    CHECK(api->prompt_show(api->ctx, "Search the crate", &id) == VISE_OK);
    CHECK(id == 42u);
    CHECK(g_prompts.begin == 1);
    CHECK(g_prompts.set_type == 2);
    CHECK(g_prompts.control == 1);
    CHECK(g_last_action == gameui_prompt_control_action);
    CHECK(g_prompts.standard == 1);
    CHECK(g_prompts.end == 1);
    CHECK(g_fake.prompt_handle == 42);
    CHECK(g_fake.prompt_text == "Search the crate");

    int32_t pressed = 0;
    CHECK(api->prompt_pressed(api->ctx, id, &pressed) == VISE_OK);
    CHECK(pressed == 1);
    CHECK(g_prompts.pressed_asks == 1);

    CHECK(api->prompt_hide(api->ctx, id) == VISE_OK);
    CHECK(g_prompts.deletes == 1);
    CHECK(api->prompt_pressed(api->ctx, id, &pressed) == VISE_ERR_NOT_FOUND);
    return true;
}

bool test_prompt_without_natives()
{
    reset_fake();
    g_prompts = {};
    GameUiRuntime runtime{}; configure_runtime(runtime, nullptr);
    runtime.prompt_ready = false;
    const auto* api = make_game_ui_api(runtime);
    uint32_t id = 0u;
    CHECK(api->prompt_show(api->ctx, "No natives", &id) == VISE_ERR_NOT_SUPPORTED);
    CHECK(g_prompts.begin == 0);
    return true;
}

bool test_notice_refusal_frees()
{
    reset_fake();
    GameUiRuntime runtime{}; configure_runtime(runtime, nullptr);
    const auto* api = make_game_ui_api(runtime);
    g_fake.fault_in_post = true;  
    uint32_t id = 0u;
    CHECK(api->notice_show(api->ctx, VISE_GAMEUI_NOTICE_TOAST, "", "Toast", 0u, 0.0f, nullptr, 0u, &id) ==
          VISE_ERR_INTERNAL);
    CHECK(g_fake.lock_depth == 0);
    return true;
}

bool test_raw_types()
{
    reset_fake();
    GameUiRuntime runtime{}; configure_runtime(runtime, nullptr);
    const auto* api = make_game_ui_api(runtime);
    uint32_t id = 0u;

    CHECK(api->hud_show(api->ctx, 3, "Bar", "Green", 0u, 0.0f, nullptr, 0u, &id) == VISE_OK);
    CHECK(g_fake.posted.type == 3u);
    CHECK(g_fake.posted.size == 0x80u);
    CHECK(record_string(0x60u) == "Green");

    reset_fake();
    CHECK(api->hud_show(api->ctx, 6, "", "Pink line", 0u, 0.0f, nullptr, 0u, &id) == VISE_OK);
    CHECK(g_fake.posted.type == 6u);
    CHECK(g_fake.posted.size == 0x70u);
    CHECK(record_string(0x60u) == "Pink line");

    reset_fake();
    CHECK(api->hud_show(api->ctx, 8, "First", "Second", 0u, 0.0f, nullptr, 0u, &id) ==
          VISE_OK);
    CHECK(g_fake.posted.type == 8u);
    CHECK(g_fake.posted.size == 0x88u);
    CHECK(record_string(0x58u) == "First");
    CHECK(record_string(0x60u) == "Second");
    return true;
}

bool test_choice_answers()
{
    reset_fake();
    NativeRegistry registry;
    CHECK(register_fake_prompt_natives(registry));
    GameUiRuntime runtime{}; configure_runtime(runtime, &registry);
    const auto* api = make_game_ui_api(runtime);

    const char* answers[] = {"Yes", "No"};
    uint32_t id = 0u;
    CHECK(api->notice_show(api->ctx, VISE_GAMEUI_NOTICE_CHOICE, "Continue?", "Pick one", 0u,
                           0.0f, answers, 2u, &id) == VISE_OK);
    CHECK(id == 77u);
    CHECK(g_prompts.begin == 2);
    CHECK(g_fake.prompt_text == "No");

    int32_t answer = 0;
    CHECK(api->hud_poll(api->ctx, id, &answer) == VISE_OK);
    CHECK(answer == 1);
    CHECK(g_prompts.deletes == 2);
    CHECK(api->hud_poll(api->ctx, id, &answer) == VISE_OK);
    CHECK(answer == 0);
    return true;
}

bool test_group_prompts()
{
    reset_fake();
    NativeRegistry registry;
    CHECK(register_fake_prompt_natives(registry));
    GameUiRuntime runtime{}; configure_runtime(runtime, &registry);
    const auto* api = make_game_ui_api(runtime);

    const char* choices[] = {"Say hello", "Pop the hood"};
    uint32_t id = 0u;
    CHECK(api->group_show(api->ctx, "Larp", choices, 2u, &id) == VISE_OK);
    CHECK(id >= 0x40000001u);
    CHECK(g_prompts.begin == 2);
    CHECK(g_fake.prompt_text == "Larp Pop the hood");

    int32_t choice = 0;
    CHECK(api->group_poll(api->ctx, id, &choice) == VISE_OK);
    CHECK(choice == 1);
    CHECK(api->group_poll(api->ctx, id, &choice) == VISE_ERR_NOT_FOUND);
    return true;
}

bool test_picture_gate()
{
    reset_fake();
    GameUiRuntime runtime{}; configure_runtime(runtime, nullptr);
    const auto* api = make_game_ui_api(runtime);
    const auto cwd_u8 = std::filesystem::current_path().u8string();
    runtime.scripts_dir.assign(cwd_u8.begin(), cwd_u8.end());

    const auto image = std::filesystem::current_path() / "vise_game_ui_test.png";
    {
        std::ofstream out(image, std::ios::binary);
        out << "not a real png, only the gate is tested";
    }

    uint64_t key = 1u;
    CHECK(api->picture_load(api->ctx, "vise_game_ui_test.png", "test", &key) ==
          VISE_ERR_NOT_SUPPORTED);
    CHECK(key == 0u);
    CHECK(api->picture_load(api->ctx, "../outside.png", "test", &key) == VISE_ERR_INVALID_ARG);
    CHECK(api->picture_load(api->ctx, "vise_game_ui_test.txt", "test", &key) ==
          VISE_ERR_INVALID_ARG);

    std::error_code ec;
    std::filesystem::remove(image, ec);
    return true;
}

bool test_picture_key()
{
    CHECK(game_ui_picture_key("loading_screen_01") == 0x4139DEC467B6636Bull);
    CHECK(game_ui_picture_key("larp_test") == 0x816FDEA548FC0DDBull);
    CHECK(game_ui_picture_key("app_icon_settings") == 0x6FC7906F07CE87BAull);
    CHECK(game_ui_picture_key("Phone_Home_Background_01") == 0xC58E8A5D46542B25ull);
    return true;
}

#ifdef _WIN32
bool test_picture_insertion()
{
    reset_fake();
    const unsigned char png[] = {
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48,
        0x44, 0x52, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x02, 0x08, 0x06, 0x00, 0x00,
        0x00, 0x72, 0xB6, 0x0D, 0x24, 0x00, 0x00, 0x00, 0x12, 0x49, 0x44, 0x41, 0x54, 0x78,
        0x9C, 0x63, 0xF8, 0xCF, 0xC0, 0xF0, 0x1F, 0x0C, 0x81, 0x34, 0x18, 0x00, 0x00, 0x49,
        0xC8, 0x09, 0xF7, 0xF9, 0xAB, 0xB6, 0x0D, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E,
        0x44, 0xAE, 0x42, 0x60, 0x82};
    const auto image = std::filesystem::current_path() / "vise_game_ui_quadrants.png";
    {
        std::ofstream out(image, std::ios::binary);
        out.write(reinterpret_cast<const char*>(png), sizeof(png));
    }

    GameUiRuntime runtime{}; configure_runtime(runtime, nullptr);
    runtime.picture_ready = true;
    runtime.image_base = 0x140000000ull;
    const uint64_t vtable = runtime.image_base + 0x61CF7C0ull;
    std::memcpy(g_fake.store.data(), &vtable, sizeof(vtable));
    const auto cwd_u8 = std::filesystem::current_path().u8string();
    runtime.scripts_dir.assign(cwd_u8.begin(), cwd_u8.end());

    const auto* api = make_game_ui_api(runtime);
    uint64_t key = 0u;
    CHECK(api->picture_load(api->ctx, "vise_game_ui_quadrants.png", "vise_test_quadrants",
                            &key) == VISE_OK);
    CHECK(key == game_ui_picture_key("vise_test_quadrants"));
    CHECK(g_fake.create_calls == 1);
    CHECK(g_fake.register_calls == 1);

    uint64_t again = 0u;
    CHECK(api->picture_load(api->ctx, "vise_game_ui_quadrants.png", "vise_test_quadrants",
                            &again) == VISE_OK);
    CHECK(again == key);
    CHECK(g_fake.create_calls == 1);  

    uint32_t id = 0u;
    CHECK(api->notice_show(api->ctx, VISE_GAMEUI_NOTICE_CARD, "Quadrants", "RGBA", key, 5.0f,
                           nullptr, 0u, &id) == VISE_OK);
    CHECK(record_value<uint64_t>(0x58u) == 0u);
    CHECK(record_value<uint64_t>(0x60u) == key);
    CHECK(record_value<uint32_t>(0x68u) == joaat("vise_test_quadrants"));

    const uint64_t asset_key = 0x1234567890ABCDEFull;
    CHECK(api->picture_bind(api->ctx, asset_key, key) == VISE_OK);
    game_ui_set_override_ready(runtime, true);
    uint64_t reference[2] = {0u, asset_key};
    CHECK(game_ui_picture_ready(reference) == 4);
    uint16_t size[2] = {0u, 0u};
    CHECK(game_ui_picture_size(size, asset_key));
    CHECK(size[0] == 2u && size[1] == 2u);
    game_ui_set_override_ready(runtime, false);

    CHECK(api->picture_release(api->ctx, key) == VISE_OK);
    CHECK(g_fake.remove_calls == 1);
    CHECK(g_fake.dict_dtor_calls == 1);
    CHECK(api->picture_release(api->ctx, key) == VISE_ERR_NOT_FOUND);

    g_fake.key_exists = true;
    uint64_t collision = 0u;
    CHECK(api->picture_load(api->ctx, "vise_game_ui_quadrants.png", "vise_test_other",
                            &collision) == VISE_ERR_INVALID_ARG);
    CHECK(g_fake.create_calls == 1);

    std::error_code ec;
    std::filesystem::remove(image, ec);
    return true;
}
#endif

bool test_text_hook()
{
    game_ui_text_reset();
    const uint32_t hello = game_ui_text_add("Hello");
    const uint32_t hello_again = game_ui_text_add("Hello");
    const uint32_t world = game_ui_text_add("World");
    CHECK(hello != 0u);
    CHECK(hello == hello_again);
    CHECK(world != 0u && world != hello);
    CHECK(hello >= 0x4C415251u && hello <= 0x4C415350u);
    CHECK(game_ui_text_is_ours(hello));
    CHECK(!game_ui_text_is_ours(0x22222222u));

    void* const entry = game_ui_text_lookup_entry(hello);
    CHECK(entry != nullptr);
    uint64_t table = 0u;
    uint64_t found = 0u;
    CHECK(game_ui_text_lookup(&table, hello, 0u, &found) == entry);
    CHECK(table == 0xFFFFFFFEA5B67FD4ull);
    CHECK(found == 0xFFFFFFFEA5B67FD4ull);
    auto* const* const vtable = *static_cast<void* const* const*>(entry);
    CHECK(vtable != nullptr);
    char record[0x30]{};
    const auto get_text = reinterpret_cast<bool (*)(void*, int, void*)>(vtable[1]);
    CHECK(get_text(entry, 0, record));
    CHECK(std::strcmp(*reinterpret_cast<const char**>(record + 0x18u), "Hello") == 0);

    CHECK(game_ui_text_add("") == 0u);
    CHECK(game_ui_text_add(std::string(256u, 'a')) == 0u);
    CHECK(game_ui_text_add("bad\n") == 0u);
    game_ui_text_reset();
    return true;
}

bool test_text_hook_bounds()
{
    game_ui_text_reset();
    for (int i = 0; i < 256; ++i) {
        const std::string text = "vise_text_" + std::to_string(i);
        const uint32_t hash = game_ui_text_add(text);
        CHECK(hash >= 0x4C415251u && hash <= 0x4C415350u);
    }
    CHECK(game_ui_text_add("one_too_many") == 0u);
    game_ui_text_reset();
    return true;
}

bool test_page()
{
    reset_fake();
    game_ui_text_reset();
    game_ui_page_events_reset();
    GameUiRuntime runtime{}; configure_runtime(runtime, nullptr);
    runtime.page_symbols_ok = true;
    runtime.page_ready = true;
    const auto* api = make_game_ui_api(runtime);

    const char* buttons[] = {"OK", "BACK"};
    uint64_t handle = 0u;
    CHECK(api->page_show(api->ctx, "Heading", "Body", buttons, 2u, 3u, 6u, &handle) ==
          VISE_OK);
    CHECK(handle == g_fake.page_handle);
    CHECK(g_fake.page_push_calls == 1);
    CHECK(g_fake.page_heading == game_ui_text_add("Heading"));
    CHECK(g_fake.page_body == "Body");
    CHECK(g_fake.page_priority == 3u);
    CHECK(g_fake.page_background == 0x750CBA04u);
    CHECK(g_fake.page_label_count == 2u);
    CHECK(g_fake.page_labels[0] == game_ui_text_add("OK"));
    CHECK(g_fake.page_labels[1] == game_ui_text_add("BACK"));

    struct Payload {
        uint64_t header;
        uint64_t handle;
        uint32_t action;
        uint32_t pad;
    } payload{0u, handle, 0xBECD815Au, 0u};
    game_ui_button_hook_install(reinterpret_cast<void*>(&fake_button_original));
    game_ui_button_event(nullptr, &payload);

    int32_t slot = 0;
    CHECK(api->page_poll(api->ctx, handle, &slot) == VISE_OK);
    CHECK(slot == 1);
    CHECK(api->page_poll(api->ctx, handle, &slot) == VISE_OK);
    CHECK(slot == 0);

    CHECK(api->page_update(api->ctx, handle, "New heading", "New body") == VISE_OK);
    CHECK(g_fake.page_update_calls == 1);
    CHECK(g_fake.page_heading == game_ui_text_add("New heading"));

    CHECK(api->page_close(api->ctx, handle) == VISE_OK);
    CHECK(g_fake.page_remove_calls == 1);
    CHECK(api->page_poll(api->ctx, handle, &slot) == VISE_ERR_NOT_FOUND);

    CHECK(api->page_close(api->ctx, handle) == VISE_OK);
    CHECK(g_fake.page_remove_calls == 2);

    CHECK(api->page_show(api->ctx, "", "Body", buttons, 1u, 0u, 0u, &handle) ==
          VISE_ERR_INVALID_ARG);
    const char* six[] = {"1", "2", "3", "4", "5", "6"};
    CHECK(api->page_show(api->ctx, "H", "B", six, 6u, 0u, 0u, &handle) ==
          VISE_ERR_INVALID_ARG);
    CHECK(api->page_show(api->ctx, "H", "B", buttons, 2u, 0u, 7u, &handle) ==
          VISE_ERR_INVALID_ARG);

    game_ui_text_reset();
    game_ui_page_events_reset();
    return true;
}

bool test_phone_validation()
{
    reset_fake();
    GameUiRuntime runtime{}; configure_runtime(runtime, nullptr);
    const auto* api = make_game_ui_api(runtime);
    uint32_t id = 0u;

    CHECK(api->phone_app_add(api->ctx, nullptr, "l", 0u, &id) == VISE_ERR_INVALID_ARG);
    CHECK(api->phone_app_add(api->ctx, "app", "l", 0u, nullptr) == VISE_ERR_INVALID_ARG);
    CHECK(api->phone_app_add(api->ctx, "app", "l", 0u, &id) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->phone_app_remove(api->ctx, 0u) == VISE_ERR_INVALID_ARG);
    CHECK(api->phone_app_remove(api->ctx, 1u) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->phone_reminder_add(api->ctx, "", "b", &id) == VISE_ERR_INVALID_ARG);
    CHECK(api->phone_reminder_add(api->ctx, "t", "b", &id) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->phone_message_send(api->ctx, "t", "", &id) == VISE_ERR_INVALID_ARG);
    CHECK(api->phone_message_send(api->ctx, "t", "b", &id) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->phone_feed_post(api->ctx, "", "b", 0u, &id) == VISE_ERR_INVALID_ARG);
    CHECK(api->phone_feed_post(api->ctx, "t", "b", 0u, &id) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->phone_wallpaper_set(api->ctx, 0u) == VISE_ERR_INVALID_ARG);
    CHECK(api->phone_wallpaper_set(api->ctx, 1u) == VISE_ERR_NOT_SUPPORTED);
    CHECK(api->phone_picture_set(api->ctx, 0u) == VISE_ERR_INVALID_ARG);
    CHECK(api->phone_picture_set(api->ctx, 1u) == VISE_ERR_NOT_SUPPORTED);
    return true;
}

bool test_pause_settings_validation()
{
    reset_fake();
    GameUiRuntime runtime{};
    configure_runtime(runtime, nullptr);
    runtime.pause_symbols_ok = true;
    runtime.settings_symbols_ok = true;
    game_ui_set_override_ready(runtime, false);
    game_ui_set_pause_ready(runtime, true);
    game_ui_set_settings_ready(runtime, true);
    const auto* api = make_game_ui_api(runtime);
    CHECK(api->available == 1u);
    uint32_t id = 0u;

    CHECK(api->pause_row_add(api->ctx, nullptr, &id) == VISE_ERR_INVALID_ARG);
    CHECK(api->pause_row_add(api->ctx, "", &id) == VISE_ERR_INVALID_ARG);
    CHECK(api->pause_row_add(api->ctx, "bad\nlabel", &id) == VISE_ERR_INVALID_ARG);
    CHECK(api->pause_row_add(api->ctx, "Row 1", &id) == VISE_OK);
    const uint32_t first = id;
    CHECK(api->pause_row_add(api->ctx, "Row 1", &id) == VISE_ERR_INVALID_ARG);
    CHECK(api->pause_row_add(api->ctx, "Row 2", &id) == VISE_OK);
    CHECK(api->pause_row_add(api->ctx, "Row 3", &id) == VISE_OK);
    CHECK(api->pause_row_add(api->ctx, "Row 4", &id) == VISE_OK);
    CHECK(api->pause_row_add(api->ctx, "Row 5", &id) == VISE_ERR_OUT_OF_MEMORY);
    CHECK(api->pause_row_remove(api->ctx, 0u) == VISE_ERR_INVALID_ARG);
    CHECK(api->pause_row_remove(api->ctx, first) == VISE_OK);
    CHECK(api->pause_row_remove(api->ctx, first) == VISE_ERR_NOT_FOUND);
    g_fake.thread_ok = false;
    CHECK(api->pause_row_add(api->ctx, "Row 5", &id) == VISE_ERR_UNAVAILABLE);
    g_fake.thread_ok = true;

    CHECK(api->settings_section_add(api->ctx, nullptr, &id) == VISE_ERR_INVALID_ARG);
    CHECK(api->settings_section_add(api->ctx, "", &id) == VISE_ERR_INVALID_ARG);
    CHECK(api->settings_section_add(api->ctx, "VISE", &id) == VISE_OK);
    uint32_t section = id;
    CHECK(api->settings_section_add(api->ctx, "Another", &id) == VISE_OK);
    CHECK(id != section);
    section = id;
    CHECK(api->settings_row_add(api->ctx, section + 1u, "Bad section", &id) ==
          VISE_ERR_NOT_FOUND);
    CHECK(api->settings_row_add_ex(api->ctx, section, "Row", 1, 0, &id) ==
          VISE_ERR_NOT_SUPPORTED);
    CHECK(api->settings_row_add_ex(api->ctx, section, "Row", 0, 2, &id) ==
          VISE_ERR_INVALID_ARG);
    for (int i = 0; i < 8; ++i) {
        char label[16] = {};
        std::snprintf(label, sizeof(label), "Setting %d", i);
        CHECK(api->settings_row_add(api->ctx, section, label, &id) == VISE_OK);
        if (i == 0)
            CHECK(api->settings_row_poll(api->ctx, id, nullptr, nullptr) ==
                  VISE_ERR_INVALID_ARG);
    }
    CHECK(api->settings_row_add(api->ctx, section, "Overflow", &id) ==
          VISE_ERR_OUT_OF_MEMORY);

    int32_t value = -1;
    int32_t changed = -1;
    CHECK(api->settings_row_poll(api->ctx, 999999u, &value, &changed) == VISE_ERR_NOT_FOUND);
    CHECK(api->settings_row_remove(api->ctx, 999999u) == VISE_ERR_NOT_FOUND);
    CHECK(api->settings_section_remove(api->ctx, section) == VISE_OK);
    CHECK(api->settings_row_add(api->ctx, section, "Gone", &id) == VISE_ERR_NOT_FOUND);

    const char* status = nullptr;
    CHECK(api->status(api->ctx, &status) == VISE_OK && status);
    CHECK(std::strstr(status, "pause/settings=ready") != nullptr);
    game_ui_set_settings_ready(runtime, false);
    CHECK(std::strstr(runtime.status_text.data(), "pause=ready; settings=") != nullptr);
    runtime.pause_symbols_ok = false;
    runtime.settings_symbols_ok = false;
    game_ui_set_pause_ready(runtime, false);
    game_ui_set_settings_ready(runtime, false);
    CHECK(std::strstr(runtime.status_text.data(), "pause/settings=not_supported") != nullptr);
    return true;
}

bool test_settings_value_change_and_section_count()
{
    reset_fake();
    GameUiRuntime runtime{};
    configure_runtime(runtime, nullptr);
    runtime.pause_symbols_ok = true;
    runtime.settings_symbols_ok = true;
    runtime.image_base = 0x140000000ull;
    game_ui_set_override_ready(runtime, false);
    game_ui_set_pause_ready(runtime, true);
    game_ui_set_settings_ready(runtime, true);
    const auto* api = make_game_ui_api(runtime);
    uint32_t section = 0u;
    uint32_t row = 0u;
    CHECK(api->settings_section_add(api->ctx, "LARP", &section) == VISE_OK);
    CHECK(api->settings_row_add(api->ctx, section, "Green mode", &row) == VISE_OK);

    game_ui_settings_hook_install(
        nullptr,
        reinterpret_cast<void*>(reinterpret_cast<uintptr_t>(&fake_settings_value_change)));
    int32_t value = -1;
    int32_t changed = -1;
    CHECK(api->settings_row_poll(api->ctx, row, &value, &changed) == VISE_OK);
    CHECK(value == 0 && changed == 0);
    runtime.settings_values[0] = 1u;
    game_ui_settings_value_change(nullptr, &runtime.settings_values[0]);
    CHECK(g_ps.settings_original_changes == 0);
    CHECK(api->settings_row_poll(api->ctx, row, &value, &changed) == VISE_OK);
    CHECK(value == 1 && changed == 1);
    CHECK(api->settings_row_poll(api->ctx, row, &value, &changed) == VISE_OK);
    CHECK(changed == 0);
    uint8_t foreign = 1u;
    game_ui_settings_value_change(nullptr, &foreign);
    CHECK(g_ps.settings_original_changes == 1);

    alignas(8) std::array<uint8_t, 0x300> rows{};
    alignas(8) std::array<uint8_t, 0x20> visual{};
    alignas(8) std::array<uint8_t, 0x20> ours{};
    alignas(8) std::array<uint8_t, 0x80> visual_row{};
    void* visual_rows[1] = {visual_row.data()};
    void* our_rows[8] = {};
    g_ps.our_section = ours.data();
    const auto put32 = [](void* base, std::size_t offset, uint32_t v) {
        std::memcpy(static_cast<uint8_t*>(base) + offset, &v, sizeof(v));
    };
    const auto putptr = [](void* base, std::size_t offset, void* v) {
        std::memcpy(static_cast<uint8_t*>(base) + offset, &v, sizeof(v));
    };
    put32(rows.data(), 0x22Cu, 0x8CB118F1u);
    put32(rows.data(), 0x21Cu, 1u);
    putptr(rows.data(), 0x220u, visual.data());
    put32(visual.data(), 0x10u, 0x96851F91u);
    put32(visual.data(), 0x4u, 1u);
    putptr(visual.data(), 0x8u, &visual_rows[0]);
    putptr(visual_row.data(), 0x0u,
           reinterpret_cast<void*>(0x140000000ull + 0x61CAE80ull));
    std::memcpy(visual_row.data() + 0x40u, &g_ps.settings_reference[0], 0x18u);
    putptr(ours.data(), 0x8u, &our_rows[0]);
    game_ui_settings_hook_install(
        reinterpret_cast<void*>(reinterpret_cast<uintptr_t>(&fake_settings_count)),
        reinterpret_cast<void*>(reinterpret_cast<uintptr_t>(&fake_settings_value_change)));

    uint32_t count = 0u;
    const int result = game_ui_settings_section_count(rows.data(), &count);
    CHECK(result == 11);
    CHECK(count == 11u);
    CHECK(g_ps.settings_count_calls == 1);
    CHECK(g_ps.settings_maker_calls == 1);
    CHECK(g_ps.settings_refresh_calls == 1);
    CHECK(g_ps.settings_labels_calls == 1);
    CHECK(g_ps.settings_section_find_calls == 1);
    CHECK(read_u32_test(ours.data(), 0x4u) == 1u);
    CHECK(our_rows[0] == g_ps.settings_row.data());
    CHECK(read_u32_test(g_ps.settings_row.data(), 0x1Cu) != 0u);
    CHECK(read_u32_test(g_ps.settings_row.data(), 0x20u) == 0u);
    CHECK(g_ps.settings_row[0x69u] == 1u);
    const void* bound = nullptr;
    std::memcpy(&bound, g_ps.settings_reference.data() + 0x10u, sizeof(bound));
    CHECK(bound == &runtime.settings_values[0]);
    return true;
}

bool test_pause_parser_detour()
{
    reset_fake();
    GameUiRuntime runtime{};
    configure_runtime(runtime, nullptr);
    runtime.pause_symbols_ok = true;
    runtime.pause_ready = true;
    game_ui_set_override_ready(runtime, false);
    const auto* api = make_game_ui_api(runtime);
    uint32_t id = 0u;
    CHECK(api->pause_row_add(api->ctx, "LARP", &id) == VISE_OK);

    alignas(8) std::array<uint8_t, 0x68> source{};
    std::array<std::array<uint8_t, 0x68>, 7> children{};
    const auto put32 = [](void* base, std::size_t offset, uint32_t v) {
        std::memcpy(static_cast<uint8_t*>(base) + offset, &v, sizeof(v));
    };
    const auto putptr = [](void* base, std::size_t offset, void* v) {
        std::memcpy(static_cast<uint8_t*>(base) + offset, &v, sizeof(v));
    };
    for (std::size_t i = 0; i + 1u < children.size(); ++i) {
        putptr(children[i].data(), 0x30u, children[i + 1u].data());
    }
    for (std::size_t i = 0; i < 6u; ++i)
        put32(children[i].data(), 0x60u, 4u);
    put32(children[6].data(), 0x60u, 3u);
    put32(source.data(), 0x60u, 7u);
    putptr(source.data(), 0x48u, children[0].data());

    game_ui_pause_hook_install(
        reinterpret_cast<void*>(reinterpret_cast<uintptr_t>(&fake_pause_parse_array)),
        reinterpret_cast<void*>(reinterpret_cast<uintptr_t>(&fake_pause_attach)),
        reinterpret_cast<void*>(reinterpret_cast<uintptr_t>(&fake_pause_send)),
        reinterpret_cast<void*>(reinterpret_cast<uintptr_t>(&fake_pause_route)));
    game_ui_pause_parse_array(nullptr, source.data(), nullptr);
    CHECK(g_ps.pause_parse_calls == 1);
    CHECK(g_ps.pause_copies == 1);
    CHECK(g_ps.pause_inserts == 1);
    CHECK(runtime.pause_shape_matches == 1u);
    return true;
}

struct FakeRadio {
    uint8_t object[0x20]{};
    uint8_t storage[0x100]{};
};

FakeRadio g_fake_radio;

void fake_radio_parser(void*, void* storage_field)
{
    auto* const object = static_cast<uint8_t*>(storage_field) - 8u;
    const uint64_t vtable = 0x140000000ull + 0x61DA110ull;
    std::memcpy(object, &vtable, sizeof(vtable));
    *reinterpret_cast<void**>(object + 8u) = g_fake_radio.storage;
    *reinterpret_cast<uint16_t*>(object + 0x10u) = 2u;
    *reinterpret_cast<uint16_t*>(object + 0x12u) = 2u;
    std::memset(g_fake_radio.storage, 0, sizeof(g_fake_radio.storage));
    for (uint32_t i = 0; i < 2u; ++i) {
        uint32_t station = 0x11110000u + i;
        uint32_t display = 0x22220000u + i;
        std::memcpy(g_fake_radio.storage + i * 0x18u, &station, sizeof(station));
        std::memcpy(g_fake_radio.storage + i * 0x18u + 4u, &display, sizeof(display));
    }
}

bool test_radio()
{
    reset_fake();
    g_fake_radio = FakeRadio{};
    game_ui_text_reset();
    GameUiRuntime runtime{}; configure_runtime(runtime, nullptr);
    runtime.image_base = 0x140000000ull;
    runtime.radio_symbols_ok = true;
    game_ui_set_override_ready(runtime, false);  
    game_ui_radio_hook_install(reinterpret_cast<void*>(&fake_radio_parser));
    game_ui_set_radio_ready(runtime, true);
    const auto* api = make_game_ui_api(runtime);

    game_ui_radio_parser(nullptr, g_fake_radio.object + 8u);
    uint32_t id = 0u;
    CHECK(api->radio_station_add(api->ctx, "VISE Radio", 0u, &id) == VISE_OK);
    CHECK(id != 0u);
    CHECK(*reinterpret_cast<uint16_t*>(g_fake_radio.object + 0x10u) == 3u);
    auto* const storage = *reinterpret_cast<uint8_t**>(g_fake_radio.object + 8u);
    uint32_t display = 0u;
    std::memcpy(&display, storage + 2u * 0x18u + 4u, sizeof(display));
    CHECK(display == game_ui_text_add("VISE Radio"));

    CHECK(api->radio_tile_set(api->ctx, id, 0u) == VISE_OK);
    CHECK(api->radio_station_remove(api->ctx, id) == VISE_OK);
    CHECK(*reinterpret_cast<uint16_t*>(g_fake_radio.object + 0x10u) == 2u);

    CHECK(api->radio_station_add(api->ctx, "", 0u, &id) == VISE_ERR_INVALID_ARG);
    CHECK(api->radio_station_remove(api->ctx, 0u) == VISE_ERR_INVALID_ARG);
    CHECK(api->radio_tile_set(api->ctx, 0u, 0u) == VISE_ERR_INVALID_ARG);

    game_ui_set_radio_ready(runtime, false);
    return true;
}

}  

int main()
{
    if (!test_tip_notice() || !test_card_notice() || !test_banner_and_big() ||
        !test_choice_and_stubs() || !test_raw_types() || !test_choice_answers() ||
        !test_group_prompts() || !test_picture_key() || !test_picture_gate() ||
#ifdef _WIN32
        !test_picture_insertion() ||
#endif
        !test_text_hook() || !test_text_hook_bounds() || !test_page() ||
        !test_radio() || !test_phone_validation() || !test_thread_gate() || !test_prompt() ||
        !test_prompt_without_natives() || !test_notice_refusal_frees() ||
        !test_pause_settings_validation() || !test_settings_value_change_and_section_count() ||
        !test_pause_parser_detour()) {
        return 1;
    }
    std::printf("game_ui tests passed\n");
    return 0;
}
