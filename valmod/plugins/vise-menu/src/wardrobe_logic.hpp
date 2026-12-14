#pragma once

#include "natives.hpp"

#include <cstddef>
#include <cstdint>
#include <optional>
#include <vector>

namespace vise_menu::wardrobe_logic {

inline constexpr uint32_t kWardrobeBodyMaleItem   = 0x28B9713Fu;
inline constexpr uint32_t kWardrobeBodyFemaleItem = 0xF31883A7u;

[[nodiscard]] inline constexpr bool is_wardrobe_body_item(uint32_t item_hash) noexcept {
    return item_hash == kWardrobeBodyMaleItem || item_hash == kWardrobeBodyFemaleItem;
}

[[nodiscard]] inline constexpr bool is_full_body_wardrobe_category(uint16_t cat) noexcept {
    return cat == 7u || cat == 8u || cat == 9u || cat == 29u;
}

[[nodiscard]] inline constexpr bool is_top_or_bottom_wardrobe_category(uint16_t cat) noexcept {
    return (cat <= 6u) || (cat >= 10u && cat <= 14u);
}

[[nodiscard]] inline constexpr bool strip_tag_affects_full_body(uint32_t tag_hash) noexcept {
    return (tag_hash == natives::joaat32("outfits")) ||
           (tag_hash == natives::joaat32("shirts_full")) ||
           (tag_hash == natives::joaat32("pants"));
}

[[nodiscard]] inline constexpr bool wardrobe_category_matches_strip_tag(
    uint32_t tag_hash,
    uint16_t cat) noexcept {
    if (tag_hash == natives::joaat32("outfits")) {
        return is_full_body_wardrobe_category(cat);
    }
    if (tag_hash == natives::joaat32("hats")) {
        return cat == 17u || cat == 18u;
    }
    if (tag_hash == natives::joaat32("eyewear")) {
        return cat == 20u;
    }
    if (tag_hash == natives::joaat32("masks")) {
        return cat == 19u;
    }
    if (tag_hash == natives::joaat32("shirts_full")) {
        return cat == 0u || cat == 1u || cat == 2u || cat == 3u || cat == 6u;
    }
    if (tag_hash == natives::joaat32("coats")) {
        return cat == 4u || cat == 5u;
    }
    if (tag_hash == natives::joaat32("pants")) {
        return cat >= 10u && cat <= 14u;
    }
    if (tag_hash == natives::joaat32("boots")) {
        return cat == 15u || cat == 16u;
    }
    if (tag_hash == natives::joaat32("accessories")) {
        return cat == 21u || cat == 26u || cat == 27u || cat == 28u;
    }
    if (tag_hash == natives::joaat32("jewelry")) {
        return cat >= 22u && cat <= 25u;
    }
    return false;
}

[[nodiscard]] inline constexpr bool wardrobe_category_should_strip(
    uint32_t tag_hash,
    uint16_t cat) noexcept {
    return wardrobe_category_matches_strip_tag(tag_hash, cat) ||
           (strip_tag_affects_full_body(tag_hash) && is_full_body_wardrobe_category(cat));
}

template <typename ContainerRange>
[[nodiscard]] inline std::optional<std::size_t> select_wardrobe_container_index(
    const ContainerRange& containers,
    int want_male,
    bool resolved_is_male) noexcept {
    if (containers.empty()) {
        return std::nullopt;
    }
    const bool want_is_male = (want_male >= 0) ? (want_male != 0) : resolved_is_male;
    for (std::size_t i = 0u; i < containers.size(); ++i) {
        if (containers[i].is_male == want_is_male) {
            return i;
        }
    }
    if (want_male >= 0) {
        return std::nullopt;
    }
    return std::size_t{0u};
}

struct WardrobeStripPlan {
    std::vector<std::size_t> item_indices;
    bool affects_full_body = false;
    bool should_clear_story_overrides = false;
};

template <typename ItemRange, typename CategoryLookup>
[[nodiscard]] inline WardrobeStripPlan plan_wardrobe_strip(
    const ItemRange& items,
    uint32_t tag_hash,
    bool clear_story_overrides,
    CategoryLookup&& lookup_category) {
    WardrobeStripPlan plan{};
    if (tag_hash == 0u) {
        return plan;
    }
    plan.affects_full_body = strip_tag_affects_full_body(tag_hash);
    for (std::size_t i = 0u; i < items.size(); ++i) {
        const auto& item = items[i];
        if (!item.worn || is_wardrobe_body_item(item.item_hash)) {
            continue;
        }
        const std::optional<uint16_t> cat = lookup_category(item.item_hash);
        if (cat.has_value() && wardrobe_category_should_strip(tag_hash, *cat)) {
            plan.item_indices.push_back(i);
        }
    }
    plan.should_clear_story_overrides =
        clear_story_overrides && (!plan.item_indices.empty() || plan.affects_full_body);
    return plan;
}

enum WardrobeBodyPlace : uint32_t {
    kPlaceNone  = 0u,
    kPlaceTop   = 1u << 0u,
    kPlaceLegs  = 1u << 1u,
    kPlaceOuter = 1u << 2u,
    kPlaceVest  = 1u << 3u,
    kPlaceBra   = 1u << 4u,
    kPlaceFeet  = 1u << 5u,
    kPlaceSocks = 1u << 6u,
    kPlaceHead  = 1u << 7u,
};

struct WardrobePlaceMask {
    uint32_t places = kPlaceNone;
    uint32_t replaces = kPlaceNone;
};

[[nodiscard]] inline constexpr WardrobePlaceMask wardrobe_category_places(uint16_t cat) noexcept {
    switch (cat) {
        case 0u:   
        case 1u:   
        case 2u:   
        case 3u:   
            return {kPlaceTop, kPlaceTop};
        case 4u:   
            return {kPlaceOuter, kPlaceOuter};
        case 5u:   
            return {kPlaceVest, kPlaceVest};
        case 6u:   
            return {kPlaceBra, kPlaceBra | kPlaceTop};
        case 7u:   
            return {kPlaceTop | kPlaceLegs | kPlaceBra, kPlaceTop | kPlaceLegs | kPlaceBra};
        case 8u:   
        case 9u:   
            return {kPlaceTop | kPlaceLegs, kPlaceTop | kPlaceLegs};
        case 10u:  
        case 11u:  
        case 12u:  
        case 13u:  
        case 14u:  
            return {kPlaceLegs, kPlaceLegs};
        case 15u:  
            return {kPlaceFeet, kPlaceFeet};
        case 16u:  
            return {kPlaceSocks, kPlaceSocks};
        case 17u:  
        case 18u:  
            return {kPlaceHead, kPlaceHead};
        case 29u:  
            return {kPlaceTop | kPlaceLegs | kPlaceOuter | kPlaceVest | kPlaceBra,
                    kPlaceTop | kPlaceLegs | kPlaceOuter | kPlaceVest | kPlaceBra};
        default:
            return {kPlaceNone, kPlaceNone};
    }
}

[[nodiscard]] inline constexpr bool wardrobe_categories_conflict(
    uint16_t existing_cat,
    uint16_t new_cat) noexcept {
    if (existing_cat == new_cat) {
        return true;
    }
    const WardrobePlaceMask existing_mask = wardrobe_category_places(existing_cat);
    const WardrobePlaceMask new_mask = wardrobe_category_places(new_cat);
    return (existing_mask.places & new_mask.replaces) != 0u;
}

inline void append_metaped_categories_for_wardrobe_category(
    uint16_t cat,
    std::vector<uint32_t>& out) {
    auto add_triplet = [&](uint32_t base_h, uint32_t alt_h, uint32_t proxy_h) {
        auto push_unique = [&](uint32_t h) {
            if (h == 0u) return;
            for (const uint32_t e : out) {
                if (e == h) return;
            }
            out.push_back(h);
        };
        push_unique(base_h);
        push_unique(alt_h);
        push_unique(proxy_h);
    };
    auto add_top_group = [&]() {
        add_triplet(0xB7174333u, 0x2530336Du, 0x1D36A415u);  
        add_triplet(0x3F50F104u, 0xCDC8E407u, 0xC18815D6u);  
        add_triplet(0x1B3E549Cu, 0xD0C4E8D3u, 0xC4F25EB5u);  
        add_triplet(0x690FFEE0u, 0x2CAA4535u, 0x332E92D8u);  
        add_triplet(0x70D4BE6Au, 0x0818A780u, 0x7C3C43E7u);  
        add_triplet(0xE067789Fu, 0xF6DA9DB6u, 0x98647411u);  
        add_triplet(0x1FA32872u, 0x12E116B2u, 0xDBF778A1u);  
        add_triplet(0x596DBAB8u, 0xF6D4976Du, 0u);           
    };
    auto add_legs_group = [&]() {
        add_triplet(0x1D4C528Au, 0xC9A23663u, 0xAED56539u);  
        add_triplet(0x917311A8u, 0x49C12CE0u, 0xF5D208E9u);  
        add_triplet(0xA0E3AB7Fu, 0xDAB87ACEu, 0xFC364CF7u);  
        add_triplet(0x768BC00Au, 0x3E3E663Eu, 0xC78A7E1Bu);  
        add_triplet(0xE067789Fu, 0xF6DA9DB6u, 0x98647411u);  
        add_triplet(0x1FA32872u, 0x12E116B2u, 0xDBF778A1u);  
        add_triplet(0x596DBAB8u, 0xF6D4976Du, 0u);           
    };
    auto add_bra_group = [&]() {
        add_triplet(0xA997270Cu, 0x05028601u, 0xF8B760F6u);  
        add_triplet(0xB26E035Du, 0x156C4292u, 0x8BE5B104u);  
    };
    switch (cat) {
        case 0u: case 1u: case 2u: case 3u: add_top_group(); break;
        case 4u:
            add_triplet(0xB82D0DBAu, 0xAD664D61u, 0x53D302D9u);  
            add_triplet(0xE06D30CEu, 0xECE2D351u, 0x9DEBFCC2u);  
            break;
        case 5u:
            add_triplet(0x485EE834u, 0x52B16A2Eu, 0x995B4F19u);  
            add_triplet(0xAC641C9Au, 0x69BE105Fu, 0x58FED40Cu);  
            break;
        case 6u: add_bra_group(); add_top_group(); break;
        case 7u: add_top_group(); add_legs_group(); add_bra_group(); break;
        case 8u: case 9u: add_top_group(); add_legs_group(); break;
        case 10u: case 11u: case 12u: case 13u: case 14u: add_legs_group(); break;
        case 15u:
            add_triplet(0xD7C6BADDu, 0xC694E875u, 0xF861E7CAu);  
            add_triplet(0x777EC6EFu, 0x2393DFC8u, 0xABDEF141u);  
            break;
        case 16u: add_triplet(0x7B420F92u, 0x0F8C1911u, 0x6034E61Eu); break;  
        case 17u: add_triplet(0x9925C067u, 0x1D79B81Cu, 0xF9C3EB12u); break;  
        case 18u: add_triplet(0x119F1244u, 0xFC12C26Eu, 0x6AA98185u); break;  
        case 19u:
            add_triplet(0x7505EF42u, 0xAD29236Eu, 0xD06BD5B2u);  
            add_triplet(0xB8F8D0AEu, 0x2406AF37u, 0x5519B61Au);  
            break;
        case 20u:
            add_triplet(0xD49A5421u, 0xBE054C73u, 0x1C1DD8CEu);  
            add_triplet(0x7A4CDFC3u, 0xBD36AE49u, 0x3599A872u);  
            break;
        case 21u: add_triplet(0xBCC9A791u, 0xC721C2ABu, 0x29972BF5u); break;  
        case 22u:
            add_triplet(0x284F1925u, 0xC9789984u, 0x357638EAu);  
            add_triplet(0x5FC29285u, 0xFE75E818u, 0xE55253E8u);  
            break;
        case 23u: add_triplet(0x7FE84E9Eu, 0xFA35111Fu, 0x5B72184Au); break;  
        case 24u: add_triplet(0xE42FA6F7u, 0u, 0u); break;                    
        case 25u: add_triplet(0x7939AA29u, 0x804BC50Du, 0x7B434C9Au); break;  
        case 26u: add_triplet(0xEABE0032u, 0xBF41715Du, 0x8947A41Cu); break;  
        case 27u:
            add_triplet(0xA0D27180u, 0x874E227Fu, 0x1C25FCFFu);  
            add_triplet(0x8D150D40u, 0xB699A081u, 0x5FA93914u);  
            add_triplet(0xB57E3AA1u, 0x9B20585Au, 0x6A3525F3u);  
            add_triplet(0xBC87A0F7u, 0xF8F6EA7Du, 0xB6AA477Fu);  
            add_triplet(0x36F78B53u, 0x198C9A6Eu, 0xBB96160Du);  
            break;
        case 28u:
            add_triplet(0xF8BB65BEu, 0xD61925EEu, 0x67C09EC8u);  
            add_triplet(0x23858DCEu, 0xDF42DDF8u, 0x12805080u);  
            add_triplet(0x8E88BCDEu, 0xF31023B4u, 0xD8814344u);  
            break;
        case 29u:
            add_top_group();
            add_legs_group();
            add_bra_group();
            add_triplet(0xB82D0DBAu, 0xAD664D61u, 0x53D302D9u);  
            add_triplet(0xE06D30CEu, 0xECE2D351u, 0x9DEBFCC2u);  
            add_triplet(0x485EE834u, 0x52B16A2Eu, 0x995B4F19u);  
            break;
        case 39u: add_triplet(0x1B2AE76Cu, 0x0F334493u, 0x4835F342u); break;  
        default: break;
    }
}

inline void append_conflicting_other_metaped_categories(
    uint16_t cat,
    std::vector<uint32_t>& out) {
    auto add_triplet = [&](uint32_t base_h, uint32_t alt_h, uint32_t proxy_h) {
        auto push_unique = [&](uint32_t h) {
            if (h == 0u) return;
            for (const uint32_t e : out) {
                if (e == h) return;
            }
            out.push_back(h);
        };
        push_unique(base_h);
        push_unique(alt_h);
        push_unique(proxy_h);
    };
    auto add_tshirts_tanks = [&]() {
        add_triplet(0xB7174333u, 0x2530336Du, 0x1D36A415u);  
        add_triplet(0x3F50F104u, 0xCDC8E407u, 0xC18815D6u);  
    };
    auto add_shirts = [&]() {
        add_triplet(0x1B3E549Cu, 0xD0C4E8D3u, 0xC4F25EB5u);  
    };
    auto add_sweatshirts = [&]() {
        add_triplet(0x690FFEE0u, 0x2CAA4535u, 0x332E92D8u);  
    };
    auto add_hoodies = [&]() {
        add_triplet(0x70D4BE6Au, 0x0818A780u, 0x7C3C43E7u);  
    };
    auto add_dress = [&]() {
        add_triplet(0xE067789Fu, 0xF6DA9DB6u, 0x98647411u);  
    };
    auto add_swimsuit = [&]() {
        add_triplet(0x1FA32872u, 0x12E116B2u, 0xDBF778A1u);  
    };
    auto add_costume = [&]() {
        add_triplet(0x596DBAB8u, 0xF6D4976Du, 0u);           
    };
    auto add_pants = [&]() {
        add_triplet(0x1D4C528Au, 0xC9A23663u, 0xAED56539u);  
    };
    auto add_shorts = [&]() {
        add_triplet(0x917311A8u, 0x49C12CE0u, 0xF5D208E9u);  
    };
    auto add_skirts = [&]() {
        add_triplet(0xA0E3AB7Fu, 0xDAB87ACEu, 0xFC364CF7u);  
    };
    auto add_bras = [&]() {
        add_triplet(0xA997270Cu, 0x05028601u, 0xF8B760F6u);  
        add_triplet(0xB26E035Du, 0x156C4292u, 0x8BE5B104u);  
    };
    switch (cat) {
        case 0u:  
            add_shirts(); add_sweatshirts(); add_hoodies(); add_dress(); add_swimsuit(); add_costume();
            break;
        case 1u:  
            add_tshirts_tanks(); add_sweatshirts(); add_hoodies(); add_dress(); add_swimsuit(); add_costume();
            break;
        case 2u:  
            add_tshirts_tanks(); add_shirts(); add_hoodies(); add_dress(); add_swimsuit(); add_costume();
            break;
        case 3u:  
            add_tshirts_tanks(); add_shirts(); add_sweatshirts(); add_dress(); add_swimsuit(); add_costume();
            break;
        case 6u:  
            add_tshirts_tanks(); add_shirts(); add_sweatshirts(); add_hoodies(); add_dress(); add_swimsuit(); add_costume();
            break;
        case 7u:  
            add_tshirts_tanks(); add_shirts(); add_sweatshirts(); add_hoodies(); add_dress(); add_costume();
            add_pants(); add_shorts(); add_skirts(); add_bras();
            break;
        case 8u:  
            add_tshirts_tanks(); add_shirts(); add_sweatshirts(); add_hoodies(); add_swimsuit(); add_costume();
            add_pants(); add_shorts(); add_skirts();
            break;
        case 9u:  
            add_tshirts_tanks(); add_shirts(); add_sweatshirts(); add_hoodies(); add_dress(); add_swimsuit();
            add_pants(); add_shorts(); add_skirts();
            break;
        case 10u:  
            add_shorts(); add_skirts(); add_dress(); add_swimsuit(); add_costume();
            break;
        case 11u:  
            add_pants(); add_skirts(); add_dress(); add_swimsuit(); add_costume();
            break;
        case 12u:  
            add_pants(); add_shorts(); add_dress(); add_swimsuit(); add_costume();
            break;
        case 13u:  
        case 14u:  
            add_pants(); add_shorts(); add_skirts(); add_dress(); add_swimsuit(); add_costume();
            break;
        default:
            break;
    }
}

template <typename WornItemRange, typename CategoryLookup>
[[nodiscard]] inline std::vector<uint32_t> build_live_dress_piece_list(
    const WornItemRange& inventory_items,
    std::vector<uint32_t>& session_live_items,
    uint32_t target_item_hash,
    bool equip_on,
    CategoryLookup&& lookup_category) {
    const std::optional<uint16_t> target_cat =
        (target_item_hash != 0u) ? lookup_category(target_item_hash) : std::nullopt;

    auto conflicts_with_target = [&](uint32_t existing_hash) -> bool {
        if (existing_hash == 0u || is_wardrobe_body_item(existing_hash)) {
            return true;
        }
        if (existing_hash == target_item_hash) {
            return true;
        }
        if (!equip_on || !target_cat.has_value()) {
            return false;
        }
        const std::optional<uint16_t> existing_cat = lookup_category(existing_hash);
        return existing_cat.has_value() && wardrobe_categories_conflict(*existing_cat, *target_cat);
    };

    std::vector<uint32_t> next_session;
    next_session.reserve(session_live_items.size() + 1u);
    for (const uint32_t h : session_live_items) {
        if (!conflicts_with_target(h)) {
            next_session.push_back(h);
        }
    }
    if (equip_on && target_item_hash != 0u && !is_wardrobe_body_item(target_item_hash)) {
        next_session.push_back(target_item_hash);
    }
    session_live_items = std::move(next_session);

    std::vector<uint32_t> pieces;
    pieces.reserve(session_live_items.size() + 16u);
    auto push_unique = [&](uint32_t h) {
        if (h == 0u || is_wardrobe_body_item(h)) {
            return;
        }
        for (const uint32_t e : pieces) {
            if (e == h) {
                return;
            }
        }
        pieces.push_back(h);
    };

    for (const auto& inv_item : inventory_items) {
        if (!inv_item.worn || is_wardrobe_body_item(inv_item.item_hash)) {
            continue;
        }
        if (inv_item.item_hash == target_item_hash && !equip_on) {
            continue;
        }
        bool blocked_by_session = false;
        const std::optional<uint16_t> inv_cat = lookup_category(inv_item.item_hash);
        if (inv_cat.has_value()) {
            for (const uint32_t sh : session_live_items) {
                if (sh == inv_item.item_hash) {
                    blocked_by_session = true;
                    break;
                }
                const std::optional<uint16_t> scat = lookup_category(sh);
                if (scat.has_value() && wardrobe_categories_conflict(*inv_cat, *scat)) {
                    blocked_by_session = true;
                    break;
                }
            }
        }
        if (!blocked_by_session) {
            push_unique(inv_item.item_hash);
        }
    }
    for (const uint32_t h : session_live_items) {
        push_unique(h);
    }
    return pieces;
}

}  
