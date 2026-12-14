#pragma once

#include "natives.hpp"
#include "object_ped_catalog.hpp"

#include <array>
#include <cstdint>
#include <string>
#include <string_view>
#include <vector>

namespace vise_menu::scarlett {

[[nodiscard]] uintptr_t game_image_base() noexcept;

[[nodiscard]] bool is_exec_rva(uintptr_t rva) noexcept;

inline constexpr uint32_t kCurrencyCashHash           = 0x7C407083u;  
inline constexpr uint32_t kPathsetPlayerCurrency      = 0x96F2DE61u;  
inline constexpr uint32_t kPathsetPlayerCurrencyBank  = 0x545AA73Au;  
inline constexpr uint32_t kPathsetPlayerCurrencyStash = 0xA1768710u;  

enum class CashBucket : int {
    Wallet = 0,
    Bank   = 1,
    Stash  = 2,
    Count  = 3,
};

[[nodiscard]] constexpr uint32_t cash_bucket_pathset_hash(CashBucket bucket) noexcept {
    switch (bucket) {
        case CashBucket::Bank:  return kPathsetPlayerCurrencyBank;
        case CashBucket::Stash: return kPathsetPlayerCurrencyStash;
        case CashBucket::Wallet:
        default:                return kPathsetPlayerCurrency;
    }
}

[[nodiscard]] constexpr const char* cash_bucket_name(CashBucket bucket) noexcept {
    switch (bucket) {
        case CashBucket::Bank:  return "Bank";
        case CashBucket::Stash: return "Stash";
        case CashBucket::Wallet:
        default:                return "Wallet";
    }
}

[[nodiscard]] bool read_cash_bucket(CashBucket bucket, int64_t& out_amount) noexcept;
[[nodiscard]] bool read_cash_bucket_native(const natives::Invoker& inv,
                                           vise::NativeHandle ped,
                                           CashBucket bucket,
                                           int64_t& out_amount) noexcept;
[[nodiscard]] bool set_cash_bucket(CashBucket bucket, int64_t new_amount, int64_t& out_actual) noexcept;
[[nodiscard]] bool add_cash_bucket(CashBucket bucket, int64_t delta, int64_t& out_actual) noexcept;

[[nodiscard]] bool read_wallet_cash(int64_t& out_amount) noexcept;
[[nodiscard]] bool set_wallet_cash(int64_t new_amount, int64_t& out_actual) noexcept;
[[nodiscard]] bool add_wallet_cash(int64_t delta, int64_t& out_actual) noexcept;

struct VehiclePoolSnapshot {
    uintptr_t storage = 0;
    uint32_t stride = 0;
    uint32_t capacity = 0;
    uintptr_t slots = 0;
    uint32_t mask = 0;
    std::vector<uint32_t> states;
};

[[nodiscard]] bool vehicle_spawner_ready() noexcept;
[[nodiscard]] bool snapshot_vehicle_pool(VehiclePoolSnapshot& out) noexcept;

[[nodiscard]] bool submit_vehicle_create(uint64_t model_hash,
                                         vise::Vec3 pos,
                                         float heading_rad,
                                         uint32_t& out_request_id,
                                         int& out_status) noexcept;

[[nodiscard]] int find_spawned_vehicle(const natives::Invoker& inv,
                                       const VehiclePoolSnapshot& before,
                                       uint64_t model_hash,
                                       vise::Vec3 target_pos,
                                       vise::NativeHandle& out_vehicle) noexcept;

[[nodiscard]] bool find_nearest_empty_vehicle(const natives::Invoker& inv,
                                              vise::Vec3 player_pos,
                                              float max_distance,
                                              vise::NativeHandle& out_vehicle) noexcept;

[[nodiscard]] std::vector<vise::NativeHandle> find_nearby_vehicles(const natives::Invoker& inv,
                                                                   vise::Vec3 center,
                                                                   float max_distance,
                                                                   vise::NativeHandle exclude_vehicle = {},
                                                                   size_t max_results = 256u) noexcept;

[[nodiscard]] bool scan_managed_entity_array(const uint64_t* raw_buf,
                                             std::vector<vise::NativeHandle>& out,
                                             size_t cap = 256u) noexcept;

void unlock_and_clear_hotwire(const natives::Invoker& inv,
                              vise::NativeHandle vehicle) noexcept;

[[nodiscard]] bool weapon_acquire_ready() noexcept;
[[nodiscard]] bool submit_weapon_acquire(vise::NativeHandle ped,
                                         uint32_t weapon_key,
                                         uint32_t ammo_quantity) noexcept;

[[nodiscard]] bool set_entity_visibility_safe(const natives::Invoker& inv,
                                              vise::NativeHandle entity,
                                              bool visible) noexcept;

inline constexpr uint8_t kPlayerResetExplosiveAmmo  = 0x01u;
inline constexpr uint8_t kPlayerResetFireAmmo       = 0x02u;
inline constexpr uint8_t kPlayerResetExplosiveMelee = 0x04u;
inline constexpr uint8_t kPlayerResetSuperJump      = 0x08u;

[[nodiscard]] bool apply_player_reset_flags(vise::NativeHandle ped, uint8_t flag_mask) noexcept;

[[nodiscard]] bool set_ped_move_rate_unclamped(vise::NativeHandle ped,
                                               float rate,
                                               bool active) noexcept;

inline constexpr uint32_t kPersCharJason = 0x072B3FF4u;  
inline constexpr uint32_t kPersCharLucia = 0xD058819Fu;  

[[nodiscard]] constexpr const char* protagonist_name_from_hash(uint32_t perschar_hash) noexcept {
    if (perschar_hash == kPersCharJason) {
        return "Jason";
    }
    if (perschar_hash == kPersCharLucia) {
        return "Lucia";
    }
    return "";
}

[[nodiscard]] bool read_player_switch_in_progress(uint8_t& out_in_progress) noexcept;

enum class ClockPauseRoute : uint8_t {
    Native = 0,            
    DirectGlobalFlag = 1,  
};

[[nodiscard]] constexpr ClockPauseRoute select_clock_pause_route(
    bool game_image_mapped,
    bool script_handler_probe_ready,
    bool has_script_handler) noexcept {
    if (!game_image_mapped) {
        return ClockPauseRoute::Native;
    }
    if (script_handler_probe_ready && has_script_handler) {
        return ClockPauseRoute::Native;
    }
    return ClockPauseRoute::DirectGlobalFlag;
}

[[nodiscard]] bool set_clock_paused_safe(const natives::Invoker& inv, bool paused) noexcept;

inline constexpr uint32_t kPedScriptLockSourceHash = 0x48391B87u;

enum class PedLockKind : int32_t {
    Freeze = 0,
    Collision = 2,
};

[[nodiscard]] constexpr uint64_t pack_ped_lock_key(
    uint32_t thread_id,
    uint32_t source_hash = kPedScriptLockSourceHash) noexcept {
    return (static_cast<uint64_t>(source_hash) << 32u) | static_cast<uint64_t>(thread_id);
}

[[nodiscard]] bool clear_ped_script_lock(vise::NativeHandle ped,
                                         PedLockKind kind,
                                         bool has_owner_tid,
                                         int32_t owner_tid,
                                         int32_t cur_tid,
                                         bool drain_all_script_locks = true) noexcept;

inline constexpr uint32_t kNitrousCategoryHash = 0xCF237743u;  
inline constexpr uint32_t kNitrousPartHash     = 0x587B20F4u;  
inline constexpr uint32_t kTrackerSlotHash     = 0x8C570222u;  
inline constexpr uint32_t kBasicTrackerHash    = 0x8BC8BE8Du;  
inline constexpr uint32_t kTrackerTier2Hash    = 0x3A402C7Eu;  
inline constexpr uint32_t kAdvancedTrackerHash = 0xBCD8A25Fu;  
inline constexpr uint32_t kTrackerTier4Hash    = 0x2147F71Cu;  
inline constexpr uint32_t kMilitaryTrackerHash = 0x6CFDDD3Eu;  

struct VerifiedModPart {
    uint32_t hash;
    uint32_t slot_hash;
    const char* internal_name;
    const char* display_name;
    const char* description;
};

inline constexpr std::array<VerifiedModPart, 6> kVerifiedModParts = {{
    {kNitrousPartHash,     kNitrousCategoryHash, "NITROUS_BOOST_BASIC", "Nitrous Boost (Basic)", "Installs binary-verified 1.0.2.1 nitrous boost part in BOOST slot."},
    {kBasicTrackerHash,    kTrackerSlotHash,     "BASIC_TRACKER",       "Basic Tracker (Tier 1)", "Installs binary-verified 1.0.2.1 Tier 1 tracker (flag 0x2000)."},
    {kTrackerTier2Hash,    kTrackerSlotHash,     "TRACKER_TIER_2",      "Tracker Tier 2 (0x3A402C7E)", "Installs binary-verified 1.0.2.1 Tier 2 tracker (flag 0x4000)."},
    {kAdvancedTrackerHash, kTrackerSlotHash,     "ADVANCED_TRACKER",    "Advanced Tracker (Tier 3)", "Installs binary-verified 1.0.2.1 Tier 3 tracker (flag 0x8000)."},
    {kTrackerTier4Hash,    kTrackerSlotHash,     "TRACKER_TIER_4",      "Tracker Tier 4 (0x2147F71C)", "Installs binary-verified 1.0.2.1 Tier 4 tracker (flag 0x10000)."},
    {kMilitaryTrackerHash, kTrackerSlotHash,     "MILITARY_TRACKER",    "Military Tracker (Tier 5)", "Installs binary-verified 1.0.2.1 Tier 5 tracker (flag 0x20000)."},
}};

[[nodiscard]] constexpr const char* mod_part_name_from_hash(uint32_t part_hash) noexcept {
    for (const auto& part : kVerifiedModParts) {
        if (part.hash == part_hash) {
            return part.display_name;
        }
    }
    return "";
}

[[nodiscard]] bool read_vehicle_mod_part(vise::NativeHandle vehicle,
                                         uint32_t category_hash,
                                         uint32_t& out_part_hash) noexcept;

inline constexpr uint32_t kSlotPaint1         = 0xFDB508CBu;  
inline constexpr uint32_t kSlotPaint2         = 0x96853611u;  
inline constexpr uint32_t kSlotPaint3         = 0x5A3D8325u;  
inline constexpr uint32_t kSlotPaintSecondary = 0x32A87BF6u;  

inline constexpr uint32_t kTraitPaint         = 0x03u;  
inline constexpr uint32_t kTraitPlateText     = 0x48u;  
inline constexpr uint32_t kTraitPlateStyle    = 0x49u;  
inline constexpr uint32_t kTraitWindowTint    = 0x86u;  

struct VehiclePaintPreset {
    const char* name;
    const char* description;
    uint8_t primary_r;
    uint8_t primary_g;
    uint8_t primary_b;
    uint8_t secondary_r;
    uint8_t secondary_g;
    uint8_t secondary_b;
};

inline constexpr std::array<VehiclePaintPreset, 8> kVehiclePaintPresets = {{
    {"Vice Sunset",      "Leonida magenta-pink primary with warm sunset orange accent.", 255, 62, 142, 255, 158, 44},
    {"Midnight Chrome",  "Deep midnight steel primary with crisp silver-chrome accent.", 26, 34, 51, 200, 214, 232},
    {"Matte Stealth",    "Low-sheen charcoal primary with dark graphite secondary.",     22, 24, 29, 36, 40, 48},
    {"Pearlescent Cyan", "Oceanic indigo primary with electric Vice cyan secondary.",    13, 76, 115, 46, 232, 255},
    {"Neon Blue",        "Vibrant neon cobalt primary with bright aqua accent.",         10, 102, 255, 0, 229, 255},
    {"Classic Red",      "Iconic Rosso Corsa red primary with jet black secondary.",     200, 29, 37, 30, 30, 36},
    {"Leonida Emerald",  "Rich tropical emerald primary with champagne gold accent.",    20, 138, 82, 212, 175, 55},
    {"Sunset Gold",      "Metallic gold primary with deep espresso-bronze secondary.",   230, 168, 23, 32, 26, 20},
}};

struct PaintModItem {
    uint32_t mod_item_hash = 0u;
    uint32_t slot_hash = 0u;
    uint8_t r = 0u;
    uint8_t g = 0u;
    uint8_t b = 0u;
};

[[nodiscard]] bool find_closest_paint_mod_item(const std::vector<PaintModItem>& items,
                                               uint8_t target_r,
                                               uint8_t target_g,
                                               uint8_t target_b,
                                               uint32_t preferred_slot_hash,
                                               uint32_t& out_mod_item_hash) noexcept;

[[nodiscard]] std::vector<PaintModItem> enumerate_paint_mod_items(const natives::Invoker& inv) noexcept;

[[nodiscard]] std::vector<uint32_t> enumerate_trait_mod_items(uint32_t trait_id) noexcept;

inline constexpr uint32_t kRadioStationOffHash     = 0x077E9145u;  
inline constexpr uint32_t kPostFxNightVision       = 0xBA6F5E18u;  
inline constexpr uint32_t kPostFxThermalVision     = 0x26B87DACu;  
inline constexpr uint32_t kPostFxCamPushInNeutral  = 0x15B714F1u;  
inline constexpr uint32_t kPostFxPlayerImpactFall  = 0x4C70DCAAu;  
inline constexpr uint32_t kPostFxSwitchHudIn       = 0xB2895E1Bu;  

struct VerifiedPostFxEntry {
    uint32_t stack_hash;
    const char* name;
    const char* display_name;
    const char* description;
};

inline constexpr std::array<VerifiedPostFxEntry, 5> kVerifiedPostFxPresets = {{
    {kPostFxNightVision,      "NightVision",      "NightVision",      "Binary-verified 1.0.2.1 NightVision AnimPostFX stack (0xBA6F5E18)."},
    {kPostFxThermalVision,    "ThermalVision",    "ThermalVision",    "Binary-verified 1.0.2.1 ThermalVision AnimPostFX stack (0x26B87DAC)."},
    {kPostFxCamPushInNeutral, "CamPushInNeutral", "CamPushInNeutral", "Binary-verified 1.0.2.1 camera push-in AnimPostFX stack (0x15B714F1)."},
    {kPostFxPlayerImpactFall, "PlayerImpactFall", "PlayerImpactFall", "Binary-verified 1.0.2.1 fall impact AnimPostFX stack (0x4C70DCAA)."},
    {kPostFxSwitchHudIn,      "SwitchHUDIn",      "SwitchHUDIn",      "Binary-verified 1.0.2.1 character-switch HUD AnimPostFX stack (0xB2895E1B)."},
}};

inline constexpr uint32_t kLightGroupHeadlights     = 0xC6A2C4F2u;  
inline constexpr uint32_t kLightGroupFullbeam       = 0xE3A0BAC9u;  
inline constexpr uint32_t kLightGroupAuxDrl         = 0x3EDD8F5Cu;  
inline constexpr uint32_t kLightGroupBrake          = 0x6D5BC0DCu;  
inline constexpr uint32_t kLightGroupIndicatorLeft  = 0xE91D4563u;  
inline constexpr uint32_t kLightGroupIndicatorRight = 0xF9C8D7FCu;  
inline constexpr uint32_t kLightGroupInterior       = 0xBD3F844Bu;  
inline constexpr uint32_t kLightGroupTaxi           = 0x5D24F2B3u;  

struct VerifiedLightGroup {
    uint32_t hash;
    const char* display_name;
    const char* description;
};

inline constexpr std::array<VerifiedLightGroup, 8> kVerifiedLightGroups = {{
    {kLightGroupHeadlights,     "Light Group: Headlights",      "Overrides verified Headlights / Low Beams group (0xC6A2C4F2) via _SET_LIGHTS_STATE."},
    {kLightGroupFullbeam,       "Light Group: High Beams",      "Overrides verified Fullbeam / High Beams group (0xE3A0BAC9) via _SET_LIGHTS_STATE."},
    {kLightGroupAuxDrl,         "Light Group: DRL / Parking",   "Overrides verified DRL / Parking Lights group (0x3EDD8F5C) via _SET_LIGHTS_STATE."},
    {kLightGroupBrake,          "Light Group: Brake Lights",    "Overrides verified Brake Lights group (0x6D5BC0DC) via _SET_LIGHTS_STATE."},
    {kLightGroupIndicatorLeft,  "Light Group: Left Indicator",  "Overrides verified Left Turn Indicator group (0xE91D4563) via _SET_LIGHTS_STATE."},
    {kLightGroupIndicatorRight, "Light Group: Right Indicator", "Overrides verified Right Turn Indicator group (0xF9C8D7FC) via _SET_LIGHTS_STATE."},
    {kLightGroupInterior,       "Light Group: Interior Cabin",  "Overrides verified Interior Cabin Light group (0xBD3F844B) via _SET_LIGHTS_STATE."},
    {kLightGroupTaxi,           "Light Group: Taxi Roof Light", "Overrides verified Taxi Roof Light group (0x5D24F2B3) via _SET_LIGHTS_STATE."},
}};

inline constexpr std::size_t kMaxPlateTextLen = 8u;

inline constexpr std::array<const char*, 6> kPlatePresets = {{
    "VISE",
    "LEONIDA",
    "VICE6",
    "JASON",
    "LUCIA",
    "OUTLAW",
}};

[[nodiscard]] std::string sanitize_plate_text(std::string_view raw);

[[nodiscard]] bool plate_writer_ready() noexcept;

[[nodiscard]] bool read_vehicle_plate_text(vise::NativeHandle vehicle,
                                           std::string& out_text) noexcept;

[[nodiscard]] bool set_vehicle_plate_text(vise::NativeHandle vehicle,
                                          std::string_view raw_text,
                                          std::string* out_applied = nullptr) noexcept;

[[nodiscard]] std::vector<uint32_t> read_loaded_weather_hashes() noexcept;
[[nodiscard]] bool read_weather_frozen_flag(uint8_t& out_frozen) noexcept;

[[nodiscard]] uint64_t pick_loaded_ped_model_hash64(size_t pick_index = 0u) noexcept;

[[nodiscard]] std::vector<LiveModelEntry> enumerate_loaded_ped_models(size_t max_entries = 512u) noexcept;

[[nodiscard]] std::vector<LiveModelEntry> enumerate_loaded_object_models(size_t max_entries = 512u) noexcept;

using ::vise_menu::evaluate_human_scale_prop_aabb;

[[nodiscard]] std::vector<LiveModelEntry> enumerate_human_scale_props(size_t max_results = 256u) noexcept;

inline constexpr uint64_t kPedTaskTypeHash     = 0x50C400F33D4A0D55ULL;
inline constexpr uint64_t kVehicleTaskTypeHash = 0xB160382E3F59FF92ULL;
inline constexpr uint64_t kObjectTaskTypeHash  = 0x5A67CA801EB43EC7ULL;

struct AsyncEntityTask {
    bool active = false;
    bool is_item_task = false;
    uint64_t holder[4]{};
    uint32_t strong_handle = 0u;
    int32_t tls_slot = -1;
    int32_t frames_polled = 0;
    int32_t max_frames = 300;
    int32_t submit_retries = 0;
};

[[nodiscard]] bool async_task_spawner_ready() noexcept;
[[nodiscard]] int32_t current_game_tls_slot() noexcept;
[[nodiscard]] uint32_t find_script_task_token(uint64_t type_hash) noexcept;
[[nodiscard]] bool is_transient_task_token_reason(std::string_view reason) noexcept;

[[nodiscard]] bool submit_ped_create_task(const natives::Invoker& inv,
                                          uint64_t model64,
                                          vise::Vec3 pos,
                                          float heading_rad,
                                          AsyncEntityTask& out_task,
                                          std::string* out_reason = nullptr) noexcept;

[[nodiscard]] bool submit_object_create_task(const natives::Invoker& inv,
                                             uint64_t model64,
                                             vise::Vec3 pos,
                                             bool dynamic,
                                             bool force_object,
                                             uint32_t flags,
                                             AsyncEntityTask& out_task,
                                             std::string* out_reason = nullptr) noexcept;

enum class GiveItemFit : uint64_t {
    Keep       = 0ULL,                         
    SwapDrop   = 1ULL | (1ULL << 32u),         
    SwapRemove = 1ULL | (2ULL << 32u),         
    Store      = 2ULL,                         
};

[[nodiscard]] bool submit_give_item_task(const natives::Invoker& inv,
                                         vise::NativeHandle ped,
                                         uint32_t item_hash,
                                         int count,
                                         AsyncEntityTask& out_task,
                                         std::string* out_reason = nullptr) noexcept;

[[nodiscard]] bool submit_give_item_task_ex(const natives::Invoker& inv,
                                            vise::NativeHandle ped,
                                            uint32_t item_hash,
                                            int count,
                                            GiveItemFit fit_mode,
                                            AsyncEntityTask& out_task,
                                            std::string* out_reason = nullptr) noexcept;

[[nodiscard]] int poll_async_entity_task(AsyncEntityTask& task,
                                         vise::NativeHandle& out_handle,
                                         bool& out_refused) noexcept;

struct WardrobeOwnedItem {
    uint32_t item_hash = 0u;
    uint32_t slot_hash = 0u;
    bool worn = false;
    uint64_t guid[2]{};
};

struct PlayerWardrobeState {
    int32_t inventory_id = -1;
    uint32_t character_slot = 0u;
    uint64_t wardrobe_guid[2]{};
    bool is_male = true;  
    std::vector<WardrobeOwnedItem> items;

    [[nodiscard]] const WardrobeOwnedItem* find_owned(uint32_t item_hash) const noexcept {
        for (const auto& entry : items) {
            if (entry.item_hash == item_hash) {
                return &entry;
            }
        }
        return nullptr;
    }
};

enum class WardrobeEquipStatus : int {
    Failed = 0,
    EquippedImmediately = 1,  
    EnqueuedGiveItem = 2,     
    NotWorn = 3,              
};

[[nodiscard]] uint32_t resolve_ped_perschar_hash(const natives::Invoker& inv,
                                                 vise::NativeHandle ped) noexcept;

[[nodiscard]] bool load_player_wardrobe(const natives::Invoker& inv,
                                        vise::NativeHandle ped,
                                        PlayerWardrobeState& out_state,
                                        int want_male = -1) noexcept;

[[nodiscard]] int32_t set_wardrobe_guid_equipped(const natives::Invoker& inv,
                                                 int32_t inventory_id,
                                                 const uint64_t guid[2],
                                                 bool equip_on,
                                                 uint32_t reason = 0u) noexcept;

[[nodiscard]] bool strip_wardrobe_inventory_slot(const natives::Invoker& inv,
                                                 vise::NativeHandle ped,
                                                 const PlayerWardrobeState& state,
                                                 uint32_t tag_hash,
                                                 size_t* out_unequipped = nullptr,
                                                 bool* out_cleared_preset = nullptr,
                                                 bool clear_story_overrides = true) noexcept;

struct OutfitSlotStripResult {
    bool ped_is_protag = false;
    bool collection_ready = false;
    bool applied = false;
    bool request_pending = false;
    bool knocked_props = false;
    uint32_t inspected = 0u;
    uint32_t removed = 0u;
    uint32_t collection = 0xFFFFFFFFu;
    uint64_t request_lo = 0u;
    uint32_t request_hi = 0u;
    uint32_t distinct_slot_count = 0u;
    uint32_t distinct_slots[8]{};
};

[[nodiscard]] OutfitSlotStripResult strip_ped_outfit_slot(const natives::Invoker& inv,
                                                         vise::NativeHandle ped,
                                                         uint32_t menu_tag_hash) noexcept;

[[nodiscard]] bool clear_story_outfit_overrides(const natives::Invoker& inv,
                                                vise::NativeHandle ped,
                                                uint32_t char_hash) noexcept;

[[nodiscard]] bool remove_ped_metaped_categories(const natives::Invoker& inv,
                                                 vise::NativeHandle ped,
                                                 const uint32_t* categories,
                                                 size_t count,
                                                 std::string* out_reason = nullptr) noexcept;

[[nodiscard]] bool dress_ped_live_items(const natives::Invoker& inv,
                                        vise::NativeHandle ped,
                                        const uint32_t* item_hashes,
                                        size_t count,
                                        std::string* out_reason = nullptr,
                                        uint32_t* out_last_fill_rc = nullptr) noexcept;

[[nodiscard]] WardrobeEquipStatus equip_wardrobe_inventory_item(
    const natives::Invoker& inv,
    vise::NativeHandle ped,
    const PlayerWardrobeState& state,
    uint32_t item_hash,
    bool equip_on,
    AsyncEntityTask& out_give_task,
    std::string* out_reason = nullptr) noexcept;

struct PedPoolSnapshot {
    uintptr_t storage = 0;
    uint32_t stride = 0;
    uint32_t capacity = 0;
    uintptr_t slots = 0;
    uint32_t mask = 0;
    std::vector<uint32_t> states;
};

[[nodiscard]] bool snapshot_ped_pool(PedPoolSnapshot& out) noexcept;

[[nodiscard]] int find_spawned_ped(const natives::Invoker& inv,
                                   const PedPoolSnapshot& before,
                                   uint64_t model_hash,
                                   vise::Vec3 target_pos,
                                   vise::NativeHandle& out_ped) noexcept;

[[nodiscard]] std::vector<NearbyPedEntry> find_nearby_peds(const natives::Invoker& inv,
                                                           vise::NativeHandle player_ped,
                                                           vise::Vec3 player_pos,
                                                           float max_distance = 120.0f,
                                                           size_t max_results = 32u) noexcept;

[[nodiscard]] bool read_ped_body_type(vise::NativeHandle ped, uint32_t& out_body_type) noexcept;

[[nodiscard]] std::vector<LiveOutfitPresetEntry> enumerate_loaded_outfit_presets(size_t max_entries = 256u) noexcept;

[[nodiscard]] std::vector<LiveWardrobeItemEntry> enumerate_loaded_outfit_items(uint32_t body_type,
                                                                               bool include_kits = true,
                                                                               size_t max_entries = 512u) noexcept;

[[nodiscard]] bool firstperson_native_supported(std::string* out_why = nullptr) noexcept;
void firstperson_native_tick(bool want_on, bool paused, double now_seconds) noexcept;
void firstperson_native_shutdown() noexcept;
[[nodiscard]] int firstperson_native_mode() noexcept;
[[nodiscard]] const char* firstperson_native_status(bool want_on,
                                                    bool paused_freecam,
                                                    bool paused_vehicle) noexcept;

}  
