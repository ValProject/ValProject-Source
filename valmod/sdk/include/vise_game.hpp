#pragma once


#include "vise.hpp"
#include "vise_natives.hpp"

#include <bit>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <optional>
#include <string_view>
#include <type_traits>

namespace vise::game {

inline constexpr float kPi = 3.14159265358979323846f;
inline constexpr float kDegToRad = kPi / 180.0f;
inline constexpr float kRadToDeg = 180.0f / kPi;
inline constexpr int32_t kMaxWantedLevel = 6;

[[nodiscard]] constexpr float deg_to_rad(float degrees) noexcept
{
    return degrees * kDegToRad;
}

[[nodiscard]] constexpr float rad_to_deg(float radians) noexcept
{
    return radians * kRadToDeg;
}

[[nodiscard]] constexpr bool handles_equal(vise::NativeHandle a, vise::NativeHandle b) noexcept
{
    return a.lo == b.lo && a.hi == b.hi;
}

[[nodiscard]] inline bool is_finite(vise::Vec3 v) noexcept
{
    return std::isfinite(v.x) && std::isfinite(v.y) && std::isfinite(v.z);
}

[[nodiscard]] inline vise::Vec3 rot_rad_to_forward(vise::Vec3 rot_rad) noexcept
{
    const float cos_x = std::cos(rot_rad.x);
    return {
        -std::sin(rot_rad.z) * cos_x,
        std::cos(rot_rad.z) * cos_x,
        std::sin(rot_rad.x),
    };
}

namespace detail {

template <typename>
inline constexpr bool kAlwaysFalse = false;

[[nodiscard]] constexpr uint8_t ascii_lower(char c) noexcept
{
    const auto u = static_cast<uint8_t>(static_cast<unsigned char>(c));
    if (u >= static_cast<uint8_t>('A') && u <= static_cast<uint8_t>('Z'))
        return static_cast<uint8_t>(u + static_cast<uint8_t>('a' - 'A'));
    return u;
}

[[nodiscard]] constexpr uint8_t model_lower(char c) noexcept
{
    if (c == '\\')
        return static_cast<uint8_t>('/');
    return ascii_lower(c);
}

[[nodiscard]] constexpr uint64_t rotl64(uint64_t x, uint32_t r) noexcept
{
    return (x << r) | (x >> (64u - r));
}

[[nodiscard]] constexpr uint64_t fmix64(uint64_t k) noexcept
{
    k ^= k >> 33u;
    k *= 0xff51afd7ed558ccdULL;
    k ^= k >> 33u;
    k *= 0xc4ceb9fe1a85ec53ULL;
    k ^= k >> 33u;
    return k;
}

[[nodiscard]] constexpr float clamp_f32(float v, float lo, float hi) noexcept
{
    if (v < lo)
        return lo;
    if (v > hi)
        return hi;
    return v;
}

[[nodiscard]] constexpr int32_t clamp_i32(int32_t v, int32_t lo, int32_t hi) noexcept
{
    if (v < lo)
        return lo;
    if (v > hi)
        return hi;
    return v;
}

[[nodiscard]] constexpr uint64_t pack_f32_pair(float lo, float hi) noexcept
{
    const auto lo_bits = std::bit_cast<uint32_t>(lo);
    const auto hi_bits = std::bit_cast<uint32_t>(hi);
    return static_cast<uint64_t>(lo_bits) | (static_cast<uint64_t>(hi_bits) << 32u);
}

}  

[[nodiscard]] constexpr uint32_t joaat32(std::string_view text) noexcept
{
    uint32_t h = 0u;
    for (char ch : text) {
        h += static_cast<uint32_t>(detail::ascii_lower(ch));
        h += (h << 10u);
        h ^= (h >> 6u);
    }
    h += (h << 3u);
    h ^= (h >> 11u);
    h += (h << 15u);
    return h;
}

[[nodiscard]] constexpr uint64_t model_hash64(std::string_view text) noexcept
{
    constexpr uint64_t c1 = 0x87c37b91114253d5ULL;
    constexpr uint64_t c2 = 0x4cf5ad432745937fULL;

    const std::size_t len = text.size();
    const std::size_t nblocks = len / 16u;
    uint64_t h1 = 0u;
    uint64_t h2 = 0u;

    for (std::size_t i = 0u; i < nblocks; ++i) {
        uint64_t k1 = 0u;
        uint64_t k2 = 0u;
        const std::size_t base = i * 16u;
        for (std::size_t b = 0u; b < 8u; ++b) {
            k1 |= static_cast<uint64_t>(detail::model_lower(text[base + b])) << (b * 8u);
            k2 |= static_cast<uint64_t>(detail::model_lower(text[base + 8u + b])) << (b * 8u);
        }

        k1 *= c1;
        k1 = detail::rotl64(k1, 31u);
        k1 *= c2;
        h1 ^= k1;

        h1 = detail::rotl64(h1, 27u);
        h1 += h2;
        h1 = h1 * 5u + 0x52dce729ULL;

        k2 *= c2;
        k2 = detail::rotl64(k2, 33u);
        k2 *= c1;
        h2 ^= k2;

        h2 = detail::rotl64(h2, 31u);
        h2 += h1;
        h2 = h2 * 5u + 0x38495ab5ULL;
    }

    const std::size_t tail = nblocks * 16u;
    uint64_t k1 = 0u;
    uint64_t k2 = 0u;

    switch (len & 15u) {
    case 15u: k2 ^= static_cast<uint64_t>(detail::model_lower(text[tail + 14u])) << 48u; [[fallthrough]];
    case 14u: k2 ^= static_cast<uint64_t>(detail::model_lower(text[tail + 13u])) << 40u; [[fallthrough]];
    case 13u: k2 ^= static_cast<uint64_t>(detail::model_lower(text[tail + 12u])) << 32u; [[fallthrough]];
    case 12u: k2 ^= static_cast<uint64_t>(detail::model_lower(text[tail + 11u])) << 24u; [[fallthrough]];
    case 11u: k2 ^= static_cast<uint64_t>(detail::model_lower(text[tail + 10u])) << 16u; [[fallthrough]];
    case 10u: k2 ^= static_cast<uint64_t>(detail::model_lower(text[tail + 9u])) << 8u; [[fallthrough]];
    case 9u:
        k2 ^= static_cast<uint64_t>(detail::model_lower(text[tail + 8u]));
        k2 *= c2;
        k2 = detail::rotl64(k2, 33u);
        k2 *= c1;
        h2 ^= k2;
        [[fallthrough]];
    case 8u: k1 ^= static_cast<uint64_t>(detail::model_lower(text[tail + 7u])) << 56u; [[fallthrough]];
    case 7u: k1 ^= static_cast<uint64_t>(detail::model_lower(text[tail + 6u])) << 48u; [[fallthrough]];
    case 6u: k1 ^= static_cast<uint64_t>(detail::model_lower(text[tail + 5u])) << 40u; [[fallthrough]];
    case 5u: k1 ^= static_cast<uint64_t>(detail::model_lower(text[tail + 4u])) << 32u; [[fallthrough]];
    case 4u: k1 ^= static_cast<uint64_t>(detail::model_lower(text[tail + 3u])) << 24u; [[fallthrough]];
    case 3u: k1 ^= static_cast<uint64_t>(detail::model_lower(text[tail + 2u])) << 16u; [[fallthrough]];
    case 2u: k1 ^= static_cast<uint64_t>(detail::model_lower(text[tail + 1u])) << 8u; [[fallthrough]];
    case 1u:
        k1 ^= static_cast<uint64_t>(detail::model_lower(text[tail + 0u]));
        k1 *= c1;
        k1 = detail::rotl64(k1, 31u);
        k1 *= c2;
        h1 ^= k1;
        break;
    default:
        break;
    }

    h1 ^= static_cast<uint64_t>(len);
    h2 ^= static_cast<uint64_t>(len);

    h1 += h2;
    h2 += h1;

    h1 = detail::fmix64(h1);
    h2 = detail::fmix64(h2);

    h1 += h2;
    return h1;
}

struct alignas(16) AlignedVec3 {
    float x = 0.0f;
    float y = 0.0f;
    float z = 0.0f;
    float w = 0.0f;

    [[nodiscard]] constexpr vise::Vec3 to_vec3() const noexcept { return {x, y, z}; }

    [[nodiscard]] static constexpr AlignedVec3 from_vec3(vise::Vec3 v) noexcept
    {
        return {v.x, v.y, v.z, 0.0f};
    }
};

static_assert(alignof(AlignedVec3) == 16u, "AlignedVec3 must be 16-byte aligned for vmovaps");
static_assert(sizeof(AlignedVec3) == 16u, "AlignedVec3 must be 16 bytes");

class NativeInvoker {
public:
    NativeInvoker() noexcept = default;
    NativeInvoker(vise::Host host) noexcept : host_(host) {}
    explicit NativeInvoker(const vise_host_api_v1* host) noexcept : host_(host) {}

    void bind(vise::Host host) noexcept { host_ = host; }
    void bind(const vise_host_api_v1* host) noexcept { host_ = vise::Host(host); }

    [[nodiscard]] vise::Host host() const noexcept { return host_; }

    [[nodiscard]] bool ready() const noexcept
    {
        return static_cast<bool>(host_) && host_.has_natives();
    }

    template <typename T>
    static bool push_arg(vise::NativeCall& nc, const T& value) noexcept
    {
        using V = std::decay_t<T>;
        if constexpr (std::is_same_v<V, vise::NativeHandle>) {
            return nc.push_handle(value);
        } else if constexpr (std::is_same_v<V, vise::Vec3>) {
            return nc.push_vec3(value);
        } else if constexpr (std::is_same_v<V, bool>) {
            return nc.push_bool(value);
        } else if constexpr (std::is_same_v<V, uint8_t>) {
            return nc.push_u32(static_cast<uint32_t>(value));
        } else if constexpr (std::is_same_v<V, float>) {
            return nc.push_f32(value);
        } else if constexpr (std::is_same_v<V, int32_t>) {
            return nc.push_i32(value);
        } else if constexpr (std::is_same_v<V, uint32_t>) {
            return nc.push_u32(value);
        } else if constexpr (std::is_same_v<V, int64_t>) {
            return nc.push_i64(value);
        } else if constexpr (std::is_same_v<V, uint64_t>) {
            return nc.push_u64(value);
        } else if constexpr (std::is_pointer_v<V>) {
            return nc.push_u64(static_cast<uint64_t>(reinterpret_cast<std::uintptr_t>(value)));
        } else {
            static_assert(detail::kAlwaysFalse<V>, "Unsupported native argument type");
            return false;
        }
    }

    template <typename Ret>
    [[nodiscard]] static Ret read_return(const vise::NativeCall& nc) noexcept
    {
        if constexpr (std::is_same_v<Ret, bool>) {
            return nc.return_bool();
        } else if constexpr (std::is_same_v<Ret, int32_t>) {
            return nc.return_i32();
        } else if constexpr (std::is_same_v<Ret, uint32_t>) {
            return static_cast<uint32_t>(nc.return_u64());
        } else if constexpr (std::is_same_v<Ret, int64_t>) {
            return static_cast<int64_t>(nc.return_u64());
        } else if constexpr (std::is_same_v<Ret, uint64_t>) {
            return nc.return_u64();
        } else if constexpr (std::is_same_v<Ret, float>) {
            return nc.return_f32();
        } else if constexpr (std::is_same_v<Ret, vise::NativeHandle>) {
            return nc.return_handle();
        } else if constexpr (std::is_same_v<Ret, vise::Vec3>) {
            return nc.return_vec3();
        } else {
            static_assert(detail::kAlwaysFalse<Ret>, "Unsupported native return type");
            return Ret{};
        }
    }

    template <typename... Args>
    bool invoke_void(uint64_t native_hash, const Args&... args) const noexcept
    {
        if (!ready())
            return false;
        vise::NativeCall nc{};
        if (!(push_arg(nc, args) && ...))
            return false;
        return host_.invoke_native(native_hash, nc) == VISE_OK;
    }

    template <typename Ret, typename... Args>
    [[nodiscard]] std::optional<Ret> try_call(uint64_t native_hash, const Args&... args) const noexcept
    {
        static_assert(!std::is_void_v<Ret>, "Use invoke_void() for void-returning natives");
        if (!ready())
            return std::nullopt;
        vise::NativeCall nc{};
        if (!(push_arg(nc, args) && ...))
            return std::nullopt;
        if (host_.invoke_native(native_hash, nc) != VISE_OK)
            return std::nullopt;
        return read_return<Ret>(nc);
    }

    template <typename Ret = void, typename... Args>
    Ret call(uint64_t native_hash, const Args&... args) const noexcept
    {
        if constexpr (std::is_void_v<Ret>) {
            (void)invoke_void(native_hash, args...);
            return;
        } else {
            const auto result = try_call<Ret>(native_hash, args...);
            return result.has_value() ? *result : Ret{};
        }
    }

    bool call_raw(uint64_t native_hash, vise::NativeCall& nc) const noexcept
    {
        if (!ready())
            return false;
        return host_.invoke_native(native_hash, nc) == VISE_OK;
    }

private:
    vise::Host host_{nullptr};
};

class Entity {
public:
    Entity() noexcept = default;
    Entity(NativeInvoker inv, vise::NativeHandle handle) noexcept : inv_(inv), handle_(handle) {}
    Entity(vise::Host host, vise::NativeHandle handle) noexcept : inv_(host), handle_(handle) {}
    Entity(const vise_host_api_v1* host, vise::NativeHandle handle) noexcept
        : inv_(host), handle_(handle)
    {
    }

    [[nodiscard]] vise::NativeHandle handle() const noexcept { return handle_; }
    [[nodiscard]] bool valid() const noexcept { return handle_.valid(); }
    explicit operator bool() const noexcept { return valid(); }

    [[nodiscard]] bool exists() const noexcept
    {
        return valid() && inv_.call<bool>(vise::natives::ENTITY::DOES_ENTITY_EXIST, handle_);
    }

    [[nodiscard]] vise::Vec3 coords(bool alive = true) const noexcept
    {
        if (!valid())
            return {};
        return inv_.call<vise::Vec3>(vise::natives::ENTITY::GET_ENTITY_COORDS, handle_, alive);
    }

    bool set_coords(vise::Vec3 pos, bool x_axis = false, bool y_axis = false, bool z_axis = false,
                    float unk = 0.0f) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::ENTITY::SET_ENTITY_COORDS_NO_OFFSET,
                                handle_, pos, x_axis, y_axis, z_axis, unk);
    }

    bool set_coords_and_heading(vise::Vec3 pos, float heading_radians, bool clear_area = false,
                                bool keep_tasks = false, float unk = 0.0f) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::ENTITY::_SET_ENTITY_COORDS_AND_HEADING_NO_OFFSET,
                                handle_, pos, heading_radians, clear_area, keep_tasks, unk);
    }

    bool teleport(vise::Vec3 pos, float heading_radians) const noexcept
    {
        return set_coords_and_heading(pos, heading_radians, false, false, 0.0f);
    }

    bool teleport(vise::Vec3 pos) const noexcept
    {
        if (!valid())
            return false;
        const float current = heading_rad();
        return teleport(pos, std::isfinite(current) ? current : 0.0f);
    }

    [[nodiscard]] float heading_rad() const noexcept
    {
        if (!valid())
            return 0.0f;
        return inv_.call<float>(vise::natives::ENTITY::GET_ENTITY_HEADING, handle_);
    }

    [[nodiscard]] float heading_deg() const noexcept { return rad_to_deg(heading_rad()); }

    bool set_heading_rad(float radians) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::ENTITY::SET_ENTITY_HEADING, handle_, radians);
    }

    bool set_heading_deg(float degrees) const noexcept
    {
        return set_heading_rad(deg_to_rad(degrees));
    }

    [[nodiscard]] vise::Vec3 rotation_rad(int32_t rot_order = 2) const noexcept
    {
        if (!valid())
            return {};
        return inv_.call<vise::Vec3>(vise::natives::ENTITY::GET_ENTITY_ROTATION, handle_, rot_order);
    }

    bool set_rotation_rad(vise::Vec3 rot_rad, int32_t rot_order = 2,
                          bool dead_check = true) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::ENTITY::SET_ENTITY_ROTATION,
                                handle_, rot_rad, rot_order, dead_check);
    }

    [[nodiscard]] vise::Vec3 forward() const noexcept
    {
        if (!valid())
            return {};
        return inv_.call<vise::Vec3>(vise::natives::ENTITY::GET_ENTITY_FORWARD_VECTOR, handle_);
    }

    [[nodiscard]] float speed() const noexcept
    {
        if (!valid())
            return 0.0f;
        return inv_.call<float>(vise::natives::ENTITY::GET_ENTITY_SPEED, handle_);
    }

    [[nodiscard]] vise::Vec3 speed_vector(bool relative = false) const noexcept
    {
        if (!valid())
            return {};
        return inv_.call<vise::Vec3>(vise::natives::ENTITY::GET_ENTITY_SPEED_VECTOR,
                                     handle_, relative);
    }

    [[nodiscard]] vise::Vec3 get_velocity(int32_t bone_index = -1) const noexcept
    {
        if (!valid())
            return {};
        return inv_.call<vise::Vec3>(vise::natives::ENTITY::GET_ENTITY_VELOCITY,
                                     handle_, bone_index);
    }

    bool set_velocity(vise::Vec3 velocity) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::ENTITY::SET_ENTITY_VELOCITY, handle_, velocity);
    }

    [[nodiscard]] uint64_t model_hash() const noexcept
    {
        if (!valid())
            return 0u;
        return inv_.call<uint64_t>(vise::natives::ENTITY::GET_ENTITY_MODEL, handle_);
    }

    [[nodiscard]] int32_t health() const noexcept
    {
        if (!valid())
            return 0;
        return inv_.call<int32_t>(vise::natives::ENTITY::GET_ENTITY_HEALTH, handle_);
    }

    [[nodiscard]] int32_t max_health() const noexcept
    {
        if (!valid())
            return 0;
        return inv_.call<int32_t>(vise::natives::ENTITY::GET_ENTITY_MAX_HEALTH, handle_);
    }

    bool set_max_health(int32_t value) const noexcept
    {
        if (!valid() || value < 0)
            return false;
        return inv_.invoke_void(vise::natives::ENTITY::SET_ENTITY_MAX_HEALTH, handle_, value);
    }

    bool set_health(int32_t value, vise::NativeHandle instigator = {},
                    bool respect_invincible = false, bool p4 = false) const noexcept
    {
        if (!valid() || value < 0)
            return false;
        return inv_.invoke_void(vise::natives::ENTITY::SET_ENTITY_HEALTH,
                                handle_, value, instigator, respect_invincible, p4);
    }

    bool set_invincible(bool enabled) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::ENTITY::SET_ENTITY_INVINCIBLE, handle_, enabled);
    }

    bool set_visible(bool visible) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::ENTITY::SET_ENTITY_VISIBLE, handle_, visible);
    }

    bool set_alpha(int32_t alpha, bool skin = false) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::ENTITY::SET_ENTITY_ALPHA, handle_, alpha, skin);
    }

    bool reset_alpha() const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::ENTITY::RESET_ENTITY_ALPHA, handle_);
    }

    bool set_has_gravity(bool enabled) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::ENTITY::SET_ENTITY_HAS_GRAVITY, handle_, enabled);
    }

    bool freeze_entity_position(bool frozen) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::ENTITY::FREEZE_ENTITY_POSITION, handle_, frozen);
    }

    static bool freeze_entity_position(NativeInvoker inv, vise::NativeHandle entity,
                                       bool frozen) noexcept
    {
        return Entity(inv, entity).freeze_entity_position(frozen);
    }

    bool set_frozen(bool frozen) const noexcept { return freeze_entity_position(frozen); }

    bool set_entity_collision(bool toggle, bool keep_physics = true,
                              bool p3 = false) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::ENTITY::SET_ENTITY_COLLISION,
                                handle_, toggle, keep_physics, p3);
    }

    static bool set_entity_collision(NativeInvoker inv, vise::NativeHandle entity,
                                     bool toggle, bool keep_physics = true,
                                     bool p3 = false) noexcept
    {
        return Entity(inv, entity).set_entity_collision(toggle, keep_physics, p3);
    }

    bool set_collision_disabled(bool enabled, bool keep_physics = true) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::ENTITY::SET_ENTITY_COMPLETELY_DISABLE_COLLISION,
                                handle_, enabled, keep_physics);
    }

    [[nodiscard]] bool is_entity_dead() const noexcept
    {
        if (!valid())
            return false;
        return inv_.call<bool>(vise::natives::ENTITY::IS_ENTITY_DEAD, handle_);
    }

    [[nodiscard]] static bool is_entity_dead(NativeInvoker inv,
                                             vise::NativeHandle entity) noexcept
    {
        return Entity(inv, entity).is_entity_dead();
    }

    bool delete_entity_safe(vise::NativeHandle& entity,
                            bool claim_mission_entity = false) const noexcept
    {
        static_assert(sizeof(vise::NativeHandle) == 16u,
                      "ENTITY::DELETE_ENTITY requires a 16-byte handle buffer");
        if (!entity.valid())
            return false;
        alignas(16) vise::NativeHandle aligned_handle = entity;
        if (claim_mission_entity) {
            (void)inv_.invoke_void(vise::natives::ENTITY::SET_ENTITY_AS_MISSION_ENTITY,
                                   aligned_handle, true, true);
        }
        const bool ok = inv_.invoke_void(vise::natives::ENTITY::DELETE_ENTITY, &aligned_handle);
        entity = aligned_handle;
        return ok;
    }

    bool delete_entity_safe(bool claim_mission_entity = false) noexcept
    {
        return delete_entity_safe(handle_, claim_mission_entity);
    }

    static bool delete_entity_safe(NativeInvoker inv, vise::NativeHandle& entity,
                                   bool claim_mission_entity = false) noexcept
    {
        return Entity(inv, {}).delete_entity_safe(entity, claim_mission_entity);
    }

    bool delete_deferred() const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::ENTITY::_DELETE_ENTITY_DEFERRED, handle_);
    }

protected:
    NativeInvoker inv_{};
    vise::NativeHandle handle_{};
};

class Vehicle : public Entity {
public:
    using Entity::Entity;

    static constexpr int32_t kLightsOff = 1;
    static constexpr int32_t kLightsOn  = 2;

    static constexpr int32_t kDoorLockNone      = 0;
    static constexpr int32_t kDoorLockUnlocked  = 1;
    static constexpr int32_t kDoorLockLocked    = 2;
    static constexpr int32_t kDoorLockPartially = 11;
    static constexpr int32_t kMaxDoorLockStatus = 20;

    static constexpr int32_t kScriptDoorCount   = 6;    
    static constexpr int32_t kScriptWindowCount = 12;   
    static constexpr int32_t kScriptTyreCount   = 8;    
    static constexpr float kMinTopSpeedModPct   = -99.0f;
    static constexpr float kMaxTopSpeedModPct   = 100.0f;

    struct PetrolStatus {
        float capacity = 0.0f;
        float level = 0.0f;
    };

    static constexpr uint32_t kModNitrousBasic    = 0x587B20F4u;  
    static constexpr uint32_t kModTrackerBasic    = 0x8BC8BE8Du;  
    static constexpr uint32_t kModTrackerAdvanced = 0xBCD8A25Fu;  
    static constexpr uint32_t kModTrackerMilitary = 0x6CFDDD3Eu;  

    static constexpr uint32_t kModSlotBoost               = 0xCF237743u;  
    static constexpr uint32_t kModSlotTracker             = 0x8C570222u;  
    static constexpr uint32_t kModSlotChassis             = 0xD418625Eu;  
    static constexpr uint32_t kModSlotUtility             = 0xDAF5042Eu;  
    static constexpr uint32_t kModSlotPropsetExterior     = 0x232D2B5Fu;  
    static constexpr uint32_t kModSlotPropsetInterior     = 0xAC89920Du;  
    static constexpr uint32_t kModSlotInteriorPropset     = 0x9E7C10CFu;  
    static constexpr uint32_t kModSlotInterior            = 0x216993EAu;  
    static constexpr uint32_t kModSlotInteriorAccessories = 0xD628C6ADu;  
    static constexpr uint32_t kModSlotCargo               = 0xF225A922u;  
    static constexpr uint32_t kModSlotRoof                = 0xBC96A7E5u;  
    static constexpr uint32_t kModSlotConvertibleRoof     = 0xA67FA144u;  
    static constexpr uint32_t kModSlotPaint1Colour        = 0xFDB508CBu;  
    static constexpr uint32_t kModSlotPaint2Colour        = 0x96853611u;  
    static constexpr uint32_t kModSlotPaint3Colour        = 0x5A3D8325u;  

    bool repair() const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::SET_VEHICLE_FIXED, handle_);
    }

    bool set_dirt_level(float level) const noexcept
    {
        if (!valid() || !std::isfinite(level))
            return false;
        const float clamped = detail::clamp_f32(level, 0.0f, 1.0f);
        return inv_.invoke_void(vise::natives::VEHICLE::SET_VEHICLE_DIRT_LEVEL, handle_, clamped);
    }

    static bool set_dirt_level(NativeInvoker inv, vise::NativeHandle veh, float level) noexcept
    {
        return Vehicle(inv, veh).set_dirt_level(level);
    }

    bool wash() const noexcept { return set_dirt_level(0.0f); }

    bool set_tyres_can_burst(bool can_burst) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::SET_VEHICLE_TYRES_CAN_BURST,
                                handle_, can_burst);
    }

    bool set_tyre_bulletproof(int32_t tyre_index, bool bulletproof) const noexcept
    {
        if (!valid() || tyre_index < 0 || tyre_index >= kScriptTyreCount)
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::_SET_VEHICLE_TYRE_BULLETPROOF,
                                handle_, tyre_index, bulletproof);
    }

    bool set_tyre_fixed(int32_t tyre_index) const noexcept
    {
        if (!valid() || tyre_index < 0 || tyre_index >= kScriptTyreCount)
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::SET_VEHICLE_TYRE_FIXED,
                                handle_, tyre_index);
    }

    bool set_on_ground_properly(bool p1 = true, int32_t p2 = 0, bool p3 = false) const noexcept
    {
        if (!valid())
            return false;
        return inv_.call<bool>(vise::natives::VEHICLE::SET_VEHICLE_ON_GROUND_PROPERLY,
                               handle_, p1, p2, p3);
    }

    static bool set_on_ground_properly(NativeInvoker inv, vise::NativeHandle veh,
                                       bool p1 = true, int32_t p2 = 0, bool p3 = false) noexcept
    {
        return Vehicle(inv, veh).set_on_ground_properly(p1, p2, p3);
    }

    [[nodiscard]] bool is_on_all_wheels() const noexcept
    {
        if (!valid())
            return false;
        return inv_.call<bool>(vise::natives::VEHICLE::IS_VEHICLE_ON_ALL_WHEELS, handle_);
    }

    bool set_forward_speed(float speed_mps, bool p2 = false) const noexcept
    {
        if (!valid() || !std::isfinite(speed_mps))
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::SET_VEHICLE_FORWARD_SPEED,
                                handle_, speed_mps, p2);
    }

    static bool set_forward_speed(NativeInvoker inv, vise::NativeHandle veh,
                                  float speed_mps, bool p2 = false) noexcept
    {
        return Vehicle(inv, veh).set_forward_speed(speed_mps, p2);
    }

    bool set_engine_on(bool on, bool instantly = true,
                       bool disable_auto_start = false) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::SET_VEHICLE_ENGINE_ON,
                                handle_, on, instantly, disable_auto_start);
    }

    bool set_engine_health(float normalized_health) const noexcept
    {
        if (!valid() || !std::isfinite(normalized_health))
            return false;
        const float clamped = detail::clamp_f32(normalized_health, 0.0f, 1.0f);
        return inv_.invoke_void(vise::natives::VEHICLE::SET_VEHICLE_ENGINE_HEALTH,
                                handle_, clamped);
    }

    static bool set_engine_health(NativeInvoker inv, vise::NativeHandle veh,
                                  float normalized_health) noexcept
    {
        return Vehicle(inv, veh).set_engine_health(normalized_health);
    }

    [[nodiscard]] float engine_health() const noexcept
    {
        if (!valid())
            return 0.0f;
        return inv_.call<float>(vise::natives::VEHICLE::GET_VEHICLE_ENGINE_HEALTH, handle_);
    }

    bool set_body_health(float normalized_health) const noexcept
    {
        if (!valid() || !std::isfinite(normalized_health))
            return false;
        const float clamped = detail::clamp_f32(normalized_health, 0.0f, 1.0f);
        return inv_.invoke_void(vise::natives::VEHICLE::SET_VEHICLE_BODY_HEALTH,
                                handle_, clamped);
    }

    static bool set_body_health(NativeInvoker inv, vise::NativeHandle veh,
                                float normalized_health) noexcept
    {
        return Vehicle(inv, veh).set_body_health(normalized_health);
    }

    [[nodiscard]] float body_health() const noexcept
    {
        if (!valid())
            return 0.0f;
        return inv_.call<float>(vise::natives::VEHICLE::GET_VEHICLE_BODY_HEALTH, handle_);
    }

    bool set_petrol_tank_health(float normalized_health) const noexcept
    {
        if (!valid() || !std::isfinite(normalized_health))
            return false;
        const float clamped = detail::clamp_f32(normalized_health, 0.0f, 1.0f);
        return inv_.invoke_void(vise::natives::VEHICLE::SET_VEHICLE_PETROL_TANK_HEALTH,
                                handle_, clamped);
    }

    static bool set_petrol_tank_health(NativeInvoker inv, vise::NativeHandle veh,
                                       float normalized_health) noexcept
    {
        return Vehicle(inv, veh).set_petrol_tank_health(normalized_health);
    }

    [[nodiscard]] float petrol_tank_health() const noexcept
    {
        if (!valid())
            return 0.0f;
        return inv_.call<float>(vise::natives::VEHICLE::GET_VEHICLE_PETROL_TANK_HEALTH, handle_);
    }

    bool set_lights(int32_t mode) const noexcept
    {
        if (!valid() || (mode != kLightsOff && mode != kLightsOn))
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::SET_VEHICLE_LIGHTS, handle_, mode);
    }

    static bool set_lights(NativeInvoker inv, vise::NativeHandle veh, int32_t mode) noexcept
    {
        return Vehicle(inv, veh).set_lights(mode);
    }

    bool set_all_lights_on(bool on) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::_SET_VEHICLE_ALL_LIGHTS_ON, handle_, on);
    }

    static bool set_all_lights_on(NativeInvoker inv, vise::NativeHandle veh, bool on) noexcept
    {
        return Vehicle(inv, veh).set_all_lights_on(on);
    }

    bool set_fullbeam(bool on) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::SET_VEHICLE_FULLBEAM, handle_, on);
    }

    bool set_doors_locked(int32_t lock_state) const noexcept
    {
        if (!valid() || lock_state < 0 || lock_state > kMaxDoorLockStatus)
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::SET_VEHICLE_DOORS_LOCKED,
                                handle_, lock_state);
    }

    static bool set_doors_locked(NativeInvoker inv, vise::NativeHandle veh,
                                 int32_t lock_state) noexcept
    {
        return Vehicle(inv, veh).set_doors_locked(lock_state);
    }

    [[nodiscard]] int32_t door_lock_status() const noexcept
    {
        if (!valid())
            return 0;
        return inv_.call<int32_t>(vise::natives::VEHICLE::GET_VEHICLE_DOOR_LOCK_STATUS, handle_);
    }

    bool set_individual_door_locked(int32_t door_index, int32_t lock_state) const noexcept
    {
        if (!valid() || door_index < 0 || door_index >= kScriptDoorCount ||
            lock_state < 0 || lock_state > kMaxDoorLockStatus)
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::SET_VEHICLE_INDIVIDUAL_DOORS_LOCKED,
                                handle_, door_index, lock_state);
    }

    bool set_doors_locked_for_ped(vise::NativeHandle ped, bool locked) const noexcept
    {
        if (!valid() || !ped.valid())
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::_SET_VEHICLE_DOORS_LOCKED_FOR_PED,
                                handle_, ped, locked);
    }

    static bool set_doors_locked_for_ped(NativeInvoker inv, vise::NativeHandle veh,
                                         vise::NativeHandle ped, bool locked) noexcept
    {
        return Vehicle(inv, veh).set_doors_locked_for_ped(ped, locked);
    }

    bool set_gravity(bool enabled) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::SET_VEHICLE_GRAVITY, handle_, enabled);
    }

    bool modify_top_speed(float pct_delta) const noexcept
    {
        if (!valid() || !std::isfinite(pct_delta))
            return false;
        const float clamped = detail::clamp_f32(pct_delta, kMinTopSpeedModPct, kMaxTopSpeedModPct);
        return inv_.invoke_void(vise::natives::VEHICLE::MODIFY_VEHICLE_TOP_SPEED,
                                handle_, clamped);
    }


    [[nodiscard]] bool has_nitrous() const noexcept
    {
        if (!valid())
            return false;
        return inv_.call<bool>(vise::natives::VEHICLE::_HAS_NITROUS, handle_);
    }

    [[nodiscard]] bool is_nitrous_active() const noexcept
    {
        if (!valid())
            return false;
        return inv_.call<bool>(vise::natives::VEHICLE::IS_NITROUS_ACTIVE, handle_);
    }

    bool override_nitrous_capacity(float capacity) const noexcept
    {
        if (!valid() || !std::isfinite(capacity) || capacity < 0.0f)
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::_OVERRIDE_NITROUS_CAPACITY,
                                handle_, capacity);
    }

    static bool override_nitrous_capacity(NativeInvoker inv, vise::NativeHandle veh,
                                          float capacity) noexcept
    {
        return Vehicle(inv, veh).override_nitrous_capacity(capacity);
    }

    bool set_nitrous_level(float normalized_level) const noexcept
    {
        if (!valid() || !std::isfinite(normalized_level))
            return false;
        const float clamped = detail::clamp_f32(normalized_level, 0.0f, 1.0f);
        return inv_.invoke_void(vise::natives::VEHICLE::_SET_NITROUS_LEVEL, handle_, clamped);
    }

    static bool set_nitrous_level(NativeInvoker inv, vise::NativeHandle veh,
                                  float normalized_level) noexcept
    {
        return Vehicle(inv, veh).set_nitrous_level(normalized_level);
    }

    [[nodiscard]] std::optional<PetrolStatus> petrol_capacity_and_level() const noexcept
    {
        if (!valid())
            return std::nullopt;
        float capacity = 0.0f;
        float level = 0.0f;
        if (!inv_.invoke_void(vise::natives::VEHICLE::_GET_VEHICLE_PETROL_CAPACITY_AND_LEVEL,
                              handle_, &capacity, &level))
            return std::nullopt;
        return PetrolStatus{capacity, level};
    }

    bool set_petrol_level_fraction(float fraction) const noexcept
    {
        if (!valid() || !std::isfinite(fraction))
            return false;
        const float clamped = detail::clamp_f32(fraction, 0.0f, 1.0f);
        return inv_.invoke_void(vise::natives::VEHICLE::_SET_PETROL_LEVEL_FRACTION,
                                handle_, clamped);
    }

    static bool set_petrol_level_fraction(NativeInvoker inv, vise::NativeHandle veh,
                                          float fraction) noexcept
    {
        return Vehicle(inv, veh).set_petrol_level_fraction(fraction);
    }

    bool set_min_petrol_level_fraction(float min_fraction) const noexcept
    {
        if (!valid() || !std::isfinite(min_fraction))
            return false;
        const float clamped = detail::clamp_f32(min_fraction, 0.0f, 1.0f);
        return inv_.invoke_void(vise::natives::VEHICLE::_SET_MIN_PETROL_LEVEL_FRACTION,
                                handle_, clamped);
    }

    static bool set_min_petrol_level_fraction(NativeInvoker inv, vise::NativeHandle veh,
                                              float min_fraction) noexcept
    {
        return Vehicle(inv, veh).set_min_petrol_level_fraction(min_fraction);
    }

    bool set_infinite_fuel(bool enabled) const noexcept
    {
        return set_min_petrol_level_fraction(enabled ? 1.0f : 0.0f);
    }

    bool add_mod_item(uint32_t mod_hash, bool p2 = false) const noexcept
    {
        if (!valid() || mod_hash == 0u)
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::_ADD_MOD_ITEM_TO_VEHICLE,
                                handle_, mod_hash, p2);
    }

    bool add_mod_item(std::string_view mod_name, bool p2 = false) const noexcept
    {
        return add_mod_item(joaat32(mod_name), p2);
    }

    static bool add_mod_item(NativeInvoker inv, vise::NativeHandle veh, uint32_t mod_hash,
                             bool p2 = false) noexcept
    {
        return Vehicle(inv, veh).add_mod_item(mod_hash, p2);
    }

    bool remove_mod_item(uint32_t mod_hash) const noexcept
    {
        if (!valid() || mod_hash == 0u)
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::_REMOVE_MOD_ITEM_FROM_VEHICLE,
                                handle_, mod_hash);
    }

    bool remove_mod_item(std::string_view mod_name) const noexcept
    {
        return remove_mod_item(joaat32(mod_name));
    }

    static bool remove_mod_item(NativeInvoker inv, vise::NativeHandle veh,
                                uint32_t mod_hash) noexcept
    {
        return Vehicle(inv, veh).remove_mod_item(mod_hash);
    }

    bool set_mod_kit(int32_t kit) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::SET_VEHICLE_MOD_KIT, handle_, kit);
    }

    static bool set_mod_kit(NativeInvoker inv, vise::NativeHandle veh, int32_t kit) noexcept
    {
        return Vehicle(inv, veh).set_mod_kit(kit);
    }

    [[nodiscard]] bool is_mod_installed(uint32_t mod_hash) const noexcept
    {
        if (!valid() || mod_hash == 0u)
            return false;
        return inv_.call<bool>(vise::natives::VEHICLE::_IS_MOD_INSTALLED_ON_VEHICLE,
                               handle_, mod_hash);
    }

    [[nodiscard]] uint32_t current_mod_in_slot(uint32_t slot_hash) const noexcept
    {
        if (!valid() || slot_hash == 0u)
            return 0u;
        return inv_.call<uint32_t>(vise::natives::VEHICLE::_GET_CURRENT_MOD_ITEM_IN_SLOT_ON_VEHICLE,
                                   handle_, slot_hash);
    }

    [[nodiscard]] bool get_mod_flag(uint32_t slot_or_flag_hash) const noexcept
    {
        if (!valid() || slot_or_flag_hash == 0u)
            return false;
        return inv_.call<bool>(vise::natives::VEHICLE::_GET_VEHICLE_MOD_FLAG,
                               handle_, slot_or_flag_hash);
    }

    bool warp_ped_into(vise::NativeHandle ped, int32_t seat_index = -1) const noexcept
    {
        if (!valid() || !ped.valid())
            return false;
        return inv_.invoke_void(vise::natives::TASK::TASK_WARP_PED_INTO_VEHICLE,
                                ped, handle_, seat_index);
    }

    [[nodiscard]] vise::NativeHandle ped_in_seat(int32_t seat_index = -1) const noexcept
    {
        if (!valid())
            return {};
        return inv_.call<vise::NativeHandle>(vise::natives::VEHICLE::GET_LAST_PED_IN_VEHICLE_SEAT,
                                             handle_, seat_index);
    }
};

struct PedConfigFlag {
    static constexpr int32_t kMinFlag = 0;
    static constexpr int32_t kMaxFlag = 1115;  
    static constexpr int32_t kCount   = 1116;

    static constexpr int32_t kDisableExitThroughWindscreen       = 6;    
    static constexpr int32_t kKeepRelationshipGroupAfterCleanUp  = 31;   
    static constexpr int32_t kPreventAutoShuffleToDriversSeat    = 51;   
    static constexpr int32_t kDisableExplosionReactions          = 59;   
    static constexpr int32_t kNoCriticalHits                     = 209;  
    static constexpr int32_t kDrownsInWater                      = 211;  
    static constexpr int32_t kNeverLeavesGroup                   = 222;  
    static constexpr int32_t kInfiniteStamina                    = 540;  
    static constexpr int32_t kDisablePlayerLockon                = 724;  

    [[nodiscard]] static constexpr bool is_valid(int32_t flag_id) noexcept
    {
        return flag_id >= kMinFlag && flag_id <= kMaxFlag;
    }
};

enum class AcquaintanceType : int32_t {
    None    = 0,  
    Respect = 1,  
    Like    = 2,  
    Ignore  = 3,  
    Dislike = 4,  
    Hate    = 5,  
};

struct CombatAttribute {
    static constexpr int32_t kMinAttribute = 0;
    static constexpr int32_t kMaxAttribute = 162;  
    static constexpr int32_t kCount        = 163;

    static constexpr int32_t kAlwaysFight      = 7;    
    static constexpr int32_t kAlwaysFlee       = 8;    
    static constexpr int32_t kPerfectAccuracy  = 79;   
    static constexpr int32_t kUseCover         = 102;  
    static constexpr int32_t kUseInfiniteClips = 107;  

    [[nodiscard]] static constexpr bool is_valid(int32_t attribute_id) noexcept
    {
        return attribute_id >= kMinAttribute && attribute_id <= kMaxAttribute;
    }
};

class Ped : public Entity {
public:
    using Entity::Entity;

    static constexpr int32_t kArmourZoneCount = 6;

    static constexpr uint32_t kRelNoRelationship = 0x252FF97Du;  
    static constexpr uint32_t kRelPlayer         = 0x6F0783F5u;  
    static constexpr uint32_t kRelCop            = 0xA49E591Cu;  
    static constexpr uint32_t kRelMilitary       = 0xAD7B8C13u;  
    static constexpr uint32_t kRelLaw            = 0x11CA4541u;  
    static constexpr uint32_t kRelCompanion      = 0x880E50D5u;  

    bool set_armour_zone(int32_t zone, float value,
                         bool apply_as_damage_when_lower = false) const noexcept
    {
        if (!valid() || zone < 0 || zone >= kArmourZoneCount || !std::isfinite(value))
            return false;
        const float clamped = value < 0.0f ? 0.0f : value;
        return inv_.invoke_void(vise::natives::PED::_FORCE_SET_PED_ARMOUR_ON_BODY_PART,
                                handle_, clamped, zone, apply_as_damage_when_lower);
    }

    static bool set_armour_zone(NativeInvoker inv, vise::NativeHandle ped, int32_t zone,
                                float value, bool apply_as_damage_when_lower = false) noexcept
    {
        return Ped(inv, ped).set_armour_zone(zone, value, apply_as_damage_when_lower);
    }

    bool set_armour_zone_health(int32_t zone, float value) const noexcept
    {
        if (!valid() || zone < 0 || zone >= kArmourZoneCount || !std::isfinite(value))
            return false;
        const float clamped = value < 0.0f ? 0.0f : value;
        return inv_.invoke_void(vise::natives::PED::_SET_PED_ARMOUR_ZONE_HEALTH,
                                handle_, clamped, zone);
    }

    static bool set_armour_zone_health(NativeInvoker inv, vise::NativeHandle ped, int32_t zone,
                                       float value) noexcept
    {
        return Ped(inv, ped).set_armour_zone_health(zone, value);
    }

    bool set_armour_all_zones(float per_zone_value,
                              bool apply_as_damage_when_lower = false) const noexcept
    {
        if (!valid() || !std::isfinite(per_zone_value))
            return false;
        bool all_ok = true;
        for (int32_t zone = 0; zone < kArmourZoneCount; ++zone) {
            if (!set_armour_zone(zone, per_zone_value, apply_as_damage_when_lower))
                all_ok = false;
        }
        return all_ok;
    }

    static bool set_armour_all_zones(NativeInvoker inv, vise::NativeHandle ped,
                                     float per_zone_value,
                                     bool apply_as_damage_when_lower = false) noexcept
    {
        return Ped(inv, ped).set_armour_all_zones(per_zone_value, apply_as_damage_when_lower);
    }

    [[nodiscard]] float get_total_armour() const noexcept
    {
        if (!valid())
            return 0.0f;
        return inv_.call<float>(vise::natives::PED::_GET_PED_TOTAL_ARMOUR, handle_);
    }

    [[nodiscard]] static float get_total_armour(NativeInvoker inv, vise::NativeHandle ped) noexcept
    {
        return Ped(inv, ped).get_total_armour();
    }

    [[nodiscard]] int32_t ped_max_health() const noexcept
    {
        if (!valid())
            return 0;
        return inv_.call<int32_t>(vise::natives::PED::GET_PED_MAX_HEALTH, handle_);
    }

    bool set_ped_max_health(int32_t max_hp) const noexcept
    {
        if (!valid() || max_hp < 0)
            return false;
        return inv_.invoke_void(vise::natives::PED::SET_PED_MAX_HEALTH, handle_, max_hp);
    }

    bool set_config_flag(int32_t flag_id, bool value) const noexcept
    {
        if (!valid() || !PedConfigFlag::is_valid(flag_id))
            return false;
        return inv_.invoke_void(vise::natives::PED::SET_PED_CONFIG_FLAG,
                                handle_, flag_id, value);
    }

    static bool set_config_flag(NativeInvoker inv, vise::NativeHandle ped, int32_t flag_id,
                                bool value) noexcept
    {
        return Ped(inv, ped).set_config_flag(flag_id, value);
    }

    [[nodiscard]] bool get_config_flag(int32_t flag_id) const noexcept
    {
        if (!valid() || !PedConfigFlag::is_valid(flag_id))
            return false;
        return inv_.call<bool>(vise::natives::PED::GET_PED_CONFIG_FLAG, handle_, flag_id);
    }

    [[nodiscard]] static bool get_config_flag(NativeInvoker inv, vise::NativeHandle ped,
                                              int32_t flag_id) noexcept
    {
        return Ped(inv, ped).get_config_flag(flag_id);
    }

    bool set_combat_attribute(int32_t attribute_id, bool enabled) const noexcept
    {
        if (!valid() || !CombatAttribute::is_valid(attribute_id))
            return false;
        return inv_.invoke_void(vise::natives::PED::SET_PED_COMBAT_ATTRIBUTES,
                                handle_, attribute_id, enabled);
    }

    static bool set_combat_attribute(NativeInvoker inv, vise::NativeHandle ped,
                                     int32_t attribute_id, bool enabled) noexcept
    {
        return Ped(inv, ped).set_combat_attribute(attribute_id, enabled);
    }

    bool set_can_ragdoll(bool enabled) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::PED::SET_PED_CAN_RAGDOLL, handle_, enabled);
    }

    static bool set_can_ragdoll(NativeInvoker inv, vise::NativeHandle ped, bool enabled) noexcept
    {
        return Ped(inv, ped).set_can_ragdoll(enabled);
    }

    bool set_can_ragdoll_from_player_impact(bool enabled) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::PED::SET_PED_CAN_RAGDOLL_FROM_PLAYER_IMPACT,
                                handle_, enabled);
    }

    static bool set_can_ragdoll_from_player_impact(NativeInvoker inv, vise::NativeHandle ped,
                                                   bool enabled) noexcept
    {
        return Ped(inv, ped).set_can_ragdoll_from_player_impact(enabled);
    }

    bool set_seatbelt(bool enabled) const noexcept
    {
        return set_config_flag(PedConfigFlag::kDisableExitThroughWindscreen, enabled);
    }

    static bool set_seatbelt(NativeInvoker inv, vise::NativeHandle ped, bool enabled) noexcept
    {
        return Ped(inv, ped).set_seatbelt(enabled);
    }

    bool set_infinite_stamina(bool enabled) const noexcept
    {
        return set_config_flag(PedConfigFlag::kInfiniteStamina, enabled);
    }

    static bool set_infinite_stamina(NativeInvoker inv, vise::NativeHandle ped,
                                     bool enabled) noexcept
    {
        return Ped(inv, ped).set_infinite_stamina(enabled);
    }

    bool set_no_critical_hits(bool enabled) const noexcept
    {
        return set_config_flag(PedConfigFlag::kNoCriticalHits, enabled);
    }

    static bool set_no_critical_hits(NativeInvoker inv, vise::NativeHandle ped,
                                     bool enabled) noexcept
    {
        return Ped(inv, ped).set_no_critical_hits(enabled);
    }

    bool set_never_drown(bool enabled) const noexcept
    {
        return set_config_flag(PedConfigFlag::kDrownsInWater, !enabled);
    }

    static bool set_never_drown(NativeInvoker inv, vise::NativeHandle ped, bool enabled) noexcept
    {
        return Ped(inv, ped).set_never_drown(enabled);
    }

    bool set_never_leaves_group(bool enabled) const noexcept
    {
        return set_config_flag(PedConfigFlag::kNeverLeavesGroup, enabled);
    }

    static bool set_never_leaves_group(NativeInvoker inv, vise::NativeHandle ped,
                                       bool enabled) noexcept
    {
        return Ped(inv, ped).set_never_leaves_group(enabled);
    }

    [[nodiscard]] vise::NativeHandle get_ped_group_index() const noexcept
    {
        if (!valid())
            return {};
        return inv_.call<vise::NativeHandle>(vise::natives::PED::GET_PED_GROUP_INDEX, handle_);
    }

    [[nodiscard]] vise::NativeHandle get_ped_group_index(vise::NativeHandle ped) const noexcept
    {
        if (!ped.valid())
            return {};
        return inv_.call<vise::NativeHandle>(vise::natives::PED::GET_PED_GROUP_INDEX, ped);
    }

    [[nodiscard]] static vise::NativeHandle get_ped_group_index(NativeInvoker inv,
                                                                vise::NativeHandle ped) noexcept
    {
        return Ped(inv, ped).get_ped_group_index();
    }

    bool set_as_group_leader(vise::NativeHandle group) const noexcept
    {
        return set_as_group_leader(handle_, group, true);
    }

    bool set_as_group_leader(vise::NativeHandle ped, vise::NativeHandle group,
                             bool force_replace = true) const noexcept
    {
        if (!ped.valid() || !group.valid())
            return false;
        return inv_.invoke_void(vise::natives::PED::SET_PED_AS_GROUP_LEADER,
                                ped, group, force_replace);
    }

    static bool set_as_group_leader(NativeInvoker inv, vise::NativeHandle ped,
                                    vise::NativeHandle group,
                                    bool force_replace = true) noexcept
    {
        return Ped(inv, ped).set_as_group_leader(ped, group, force_replace);
    }

    bool set_as_group_member(vise::NativeHandle group) const noexcept
    {
        return set_as_group_member(handle_, group);
    }

    bool set_as_group_member(vise::NativeHandle ped, vise::NativeHandle group) const noexcept
    {
        if (!ped.valid() || !group.valid())
            return false;
        return inv_.invoke_void(vise::natives::PED::SET_PED_AS_GROUP_MEMBER, ped, group);
    }

    static bool set_as_group_member(NativeInvoker inv, vise::NativeHandle ped,
                                    vise::NativeHandle group) noexcept
    {
        return Ped(inv, ped).set_as_group_member(ped, group);
    }

    bool add_relationship_group(uint32_t group_hash, uint32_t* out_hash = nullptr) const noexcept
    {
        if (group_hash == 0u)
            return false;
        uint32_t local_out = 0u;
        uint32_t* target = out_hash ? out_hash : &local_out;
        return inv_.call<bool>(vise::natives::PED::ADD_RELATIONSHIP_GROUP, group_hash, target);
    }

    bool add_relationship_group(std::string_view group_name,
                                uint32_t* out_hash = nullptr) const noexcept
    {
        return add_relationship_group(joaat32(group_name), out_hash);
    }

    static bool add_relationship_group(NativeInvoker inv, uint32_t group_hash,
                                       uint32_t* out_hash = nullptr) noexcept
    {
        return Ped(inv, {}).add_relationship_group(group_hash, out_hash);
    }

    bool set_relationship_between_groups(AcquaintanceType type, uint32_t group1_hash,
                                         uint32_t group2_hash) const noexcept
    {
        const auto rel = static_cast<int32_t>(type);
        if (rel < static_cast<int32_t>(AcquaintanceType::None) ||
            rel > static_cast<int32_t>(AcquaintanceType::Hate)) {
            return false;
        }
        if (group1_hash == 0u || group2_hash == 0u ||
            group1_hash == kRelNoRelationship || group2_hash == kRelNoRelationship) {
            return false;
        }
        return inv_.invoke_void(vise::natives::PED::SET_RELATIONSHIP_BETWEEN_GROUPS,
                                rel, group1_hash, group2_hash);
    }

    static bool set_relationship_between_groups(NativeInvoker inv, AcquaintanceType type,
                                                uint32_t group1_hash,
                                                uint32_t group2_hash) noexcept
    {
        return Ped(inv, {}).set_relationship_between_groups(type, group1_hash, group2_hash);
    }

    bool delete_ped(vise::NativeHandle& ped, bool claim_mission_entity = false) const noexcept
    {
        static_assert(sizeof(vise::NativeHandle) == 16u,
                      "PED::DELETE_PED requires a 16-byte handle buffer");
        if (!ped.valid())
            return false;
        alignas(16) vise::NativeHandle aligned_handle = ped;
        if (claim_mission_entity) {
            (void)inv_.invoke_void(vise::natives::ENTITY::SET_ENTITY_AS_MISSION_ENTITY,
                                   aligned_handle, true, true);
        }
        const bool ok = inv_.invoke_void(vise::natives::PED::DELETE_PED, &aligned_handle);
        ped = aligned_handle;
        return ok;
    }

    static bool delete_ped(NativeInvoker inv, vise::NativeHandle& ped,
                           bool claim_mission_entity = false) noexcept
    {
        return Ped(inv, {}).delete_ped(ped, claim_mission_entity);
    }

    bool set_gravity(bool enabled) const noexcept
    {
        if (!valid())
            return false;
        return inv_.invoke_void(vise::natives::PED::SET_PED_GRAVITY, handle_, enabled);
    }
};

class Task {
public:
    Task() noexcept = default;
    explicit Task(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Task(vise::Host host) noexcept : inv_(host) {}
    explicit Task(const vise_host_api_v1* host) noexcept : inv_(host) {}

    bool clear_ped_tasks_immediately(vise::NativeHandle ped, bool clear_secondary = false,
                                     bool reset_motion_state = false) const noexcept
    {
        if (!ped.valid())
            return false;
        return inv_.invoke_void(vise::natives::TASK::CLEAR_PED_TASKS_IMMEDIATELY,
                                ped, clear_secondary, reset_motion_state);
    }

    static bool clear_ped_tasks_immediately(NativeInvoker inv, vise::NativeHandle ped,
                                            bool clear_secondary = false,
                                            bool reset_motion_state = false) noexcept
    {
        return Task(inv).clear_ped_tasks_immediately(ped, clear_secondary, reset_motion_state);
    }

    bool clear_ped_tasks(vise::NativeHandle ped, bool clear_secondary = false) const noexcept
    {
        if (!ped.valid())
            return false;
        return inv_.invoke_void(vise::natives::TASK::CLEAR_PED_TASKS, ped, clear_secondary);
    }

    static bool clear_ped_tasks(NativeInvoker inv, vise::NativeHandle ped,
                                bool clear_secondary = false) noexcept
    {
        return Task(inv).clear_ped_tasks(ped, clear_secondary);
    }

    bool warp_ped_into_vehicle(vise::NativeHandle ped, vise::NativeHandle vehicle,
                               int32_t seat_index = -1) const noexcept
    {
        if (!ped.valid() || !vehicle.valid())
            return false;
        return inv_.invoke_void(vise::natives::TASK::TASK_WARP_PED_INTO_VEHICLE,
                                ped, vehicle, seat_index);
    }

    bool leave_any_vehicle(vise::NativeHandle ped, int32_t delay_ms = 0,
                           int32_t exit_flags = 0) const noexcept
    {
        if (!ped.valid())
            return false;
        return inv_.invoke_void(vise::natives::TASK::TASK_LEAVE_ANY_VEHICLE,
                                ped, delay_ms, exit_flags);
    }

private:
    NativeInvoker inv_{};
};

class Weapon {
public:
    static constexpr uint32_t kDefaultLongarmCarryLimit  = 2u;   
    static constexpr uint32_t kDefaultShortarmCarryLimit = 2u;   
    static constexpr uint32_t kDefaultClass1CarryLimit   = 1u;   
    static constexpr uint32_t kMinLongarmCarryLimit      = 1u;
    static constexpr uint32_t kMaxLongarmCarryLimit      = 50u;  

    static constexpr int32_t kMinDamageType   = 0;
    static constexpr int32_t kMaxDamageType   = 18;
    static constexpr int32_t kDamageTypeCount = 19;

    Weapon() noexcept = default;
    explicit Weapon(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Weapon(vise::Host host) noexcept : inv_(host) {}
    explicit Weapon(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] bool is_valid(uint32_t weapon_hash) const noexcept
    {
        return inv_.call<bool>(vise::natives::WEAPON::IS_WEAPON_VALID, weapon_hash);
    }

    [[nodiscard]] bool is_valid(std::string_view weapon_name) const noexcept
    {
        return is_valid(joaat32(weapon_name));
    }

    [[nodiscard]] bool ped_has(vise::NativeHandle ped, uint32_t weapon_hash,
                               int32_t p2 = 0, bool p3 = false) const noexcept
    {
        if (!ped.valid())
            return false;
        return inv_.call<bool>(vise::natives::WEAPON::HAS_PED_GOT_WEAPON,
                               ped, weapon_hash, p2, p3);
    }

    [[nodiscard]] bool ped_has(vise::NativeHandle ped, std::string_view weapon_name,
                               int32_t p2 = 0, bool p3 = false) const noexcept
    {
        return ped_has(ped, joaat32(weapon_name), p2, p3);
    }

    [[nodiscard]] std::optional<uint32_t> current_weapon(vise::NativeHandle ped,
                                                         int32_t p2 = 0,
                                                         bool p3 = false) const noexcept
    {
        if (!ped.valid())
            return std::nullopt;
        uint32_t out_hash = 0u;
        const auto ok = inv_.try_call<bool>(vise::natives::WEAPON::GET_CURRENT_PED_WEAPON,
                                            ped, &out_hash, p2, p3);
        if (!ok.has_value() || !*ok)
            return std::nullopt;
        return out_hash;
    }

    bool equip(vise::NativeHandle ped, uint32_t weapon_hash, bool force_in_hand = true,
               int32_t attach_point = 0, bool p4 = false, bool p5 = false,
               int32_t p6 = 4) const noexcept
    {
        if (!ped.valid())
            return false;
        return inv_.invoke_void(vise::natives::WEAPON::SET_CURRENT_PED_WEAPON,
                                ped, weapon_hash, force_in_hand, attach_point, p4, p5, p6);
    }

    bool equip(vise::NativeHandle ped, std::string_view weapon_name, bool force_in_hand = true,
               int32_t attach_point = 0, bool p4 = false, bool p5 = false,
               int32_t p6 = 4) const noexcept
    {
        return equip(ped, joaat32(weapon_name), force_in_hand, attach_point, p4, p5, p6);
    }

    bool refill_current_ammo(vise::NativeHandle ped) const noexcept
    {
        if (!ped.valid())
            return false;
        return inv_.call<bool>(vise::natives::WEAPON::_REFILL_AMMO_IN_CURRENT_PED_WEAPON, ped);
    }

    bool set_infinite_ammo_all(vise::NativeHandle ped, bool enabled) const noexcept
    {
        if (!ped.valid())
            return false;
        return inv_.invoke_void(vise::natives::WEAPON::_SET_PED_INFINITE_AMMO_ALL, ped, enabled);
    }

    static bool set_infinite_ammo_all(NativeInvoker inv, vise::NativeHandle ped,
                                      bool enabled) noexcept
    {
        return Weapon(inv).set_infinite_ammo_all(ped, enabled);
    }

    [[nodiscard]] bool is_infinite_ammo_all(vise::NativeHandle ped) const noexcept
    {
        if (!ped.valid())
            return false;
        return inv_.call<bool>(vise::natives::WEAPON::_GET_PED_UNLIMITED_AMMO_ALL_WEAPONS, ped);
    }

    bool set_infinite_ammo_clip(vise::NativeHandle ped, bool enabled) const noexcept
    {
        if (!ped.valid())
            return false;
        return inv_.invoke_void(vise::natives::WEAPON::_SET_PED_INFINITE_AMMO_CLIP, ped, enabled);
    }

    static bool set_infinite_ammo_clip(NativeInvoker inv, vise::NativeHandle ped,
                                       bool enabled) noexcept
    {
        return Weapon(inv).set_infinite_ammo_clip(ped, enabled);
    }

    [[nodiscard]] bool is_infinite_ammo_clip(vise::NativeHandle ped) const noexcept
    {
        if (!ped.valid())
            return false;
        return inv_.call<bool>(vise::natives::WEAPON::_GET_PED_UNLIMITED_AMMO_CLIP, ped);
    }

    bool set_longarm_carry_limit(int32_t inventory_id, int32_t limit) const noexcept
    {
        if (inventory_id == 0 || inventory_id == -1)
            return false;
        const uint32_t clamped = limit < static_cast<int32_t>(kMinLongarmCarryLimit)
            ? kMinLongarmCarryLimit
            : (limit > static_cast<int32_t>(kMaxLongarmCarryLimit)
                   ? kMaxLongarmCarryLimit
                   : static_cast<uint32_t>(limit));
        return inv_.call<bool>(vise::natives::INVENTORY::_SET_LONGARM_CARRY_LIMIT,
                               inventory_id, clamped);
    }

    bool set_longarm_carry_limit(vise::NativeHandle ped, int32_t limit) const noexcept
    {
        if (!ped.valid())
            return false;
        const auto inv_id = inv_.try_call<int32_t>(
            vise::natives::INVENTORY::_INVENTORY_GET_INVENTORY_ID_FROM_PED, ped);
        if (!inv_id.has_value() || *inv_id == 0 || *inv_id == -1)
            return false;
        return set_longarm_carry_limit(*inv_id, limit);
    }

    static bool set_longarm_carry_limit(NativeInvoker inv, int32_t inventory_id,
                                        int32_t limit) noexcept
    {
        return Weapon(inv).set_longarm_carry_limit(inventory_id, limit);
    }

    static bool set_longarm_carry_limit(NativeInvoker inv, vise::NativeHandle ped,
                                        int32_t limit) noexcept
    {
        return Weapon(inv).set_longarm_carry_limit(ped, limit);
    }

    bool reset_longarm_carry_limit(int32_t inventory_id) const noexcept
    {
        if (inventory_id == 0 || inventory_id == -1)
            return false;
        return inv_.call<bool>(vise::natives::INVENTORY::_RESET_LONGARM_CARRY_LIMIT, inventory_id);
    }

    bool set_outgoing_damage_multiplier_for_type(vise::NativeHandle ped, int32_t damage_type,
                                                 float multiplier) const noexcept
    {
        if (!ped.valid() || damage_type < kMinDamageType || damage_type > kMaxDamageType ||
            !std::isfinite(multiplier))
            return false;
        const float clamped = multiplier < 0.0f ? 0.0f : multiplier;
        return inv_.invoke_void(vise::natives::PED::_SET_DAMAGE_MODIFIER_FOR_DAMAGE_TYPE,
                                ped, damage_type, clamped);
    }

    bool set_outgoing_damage_multiplier(vise::NativeHandle ped, float multiplier) const noexcept
    {
        if (!ped.valid() || !std::isfinite(multiplier))
            return false;
        const float clamped = multiplier < 0.0f ? 0.0f : multiplier;
        bool all_ok = true;
        for (int32_t dmg_type = kMinDamageType; dmg_type <= kMaxDamageType; ++dmg_type) {
            if (!inv_.invoke_void(vise::natives::PED::_SET_DAMAGE_MODIFIER_FOR_DAMAGE_TYPE,
                                  ped, dmg_type, clamped))
                all_ok = false;
        }
        return all_ok;
    }

    static bool set_outgoing_damage_multiplier(NativeInvoker inv, vise::NativeHandle ped,
                                               float multiplier) noexcept
    {
        return Weapon(inv).set_outgoing_damage_multiplier(ped, multiplier);
    }

private:
    NativeInvoker inv_{};
};

class Player {
public:
    static constexpr int32_t kMaxWantedLevel = 6;

    Player() noexcept = default;
    explicit Player(NativeInvoker inv, int32_t player_index = 0) noexcept
        : inv_(inv), player_index_(player_index)
    {
    }
    explicit Player(vise::Host host, int32_t player_index = 0) noexcept
        : inv_(host), player_index_(player_index)
    {
    }
    explicit Player(const vise_host_api_v1* host, int32_t player_index = 0) noexcept
        : inv_(host), player_index_(player_index)
    {
    }

    [[nodiscard]] static Player local(NativeInvoker inv) noexcept { return Player(inv, 0); }
    [[nodiscard]] static Player local(vise::Host host) noexcept { return Player(host, 0); }
    [[nodiscard]] static Player local(const vise_host_api_v1* host) noexcept
    {
        return Player(host, 0);
    }

    [[nodiscard]] int32_t index() const noexcept { return player_index_; }

    [[nodiscard]] int32_t id() const noexcept
    {
        return inv_.call<int32_t>(vise::natives::PLAYER::PLAYER_ID);
    }

    [[nodiscard]] vise::NativeHandle ped_handle() const noexcept
    {
        auto h = inv_.call<vise::NativeHandle>(vise::natives::PLAYER::GET_PLAYER_PED, player_index_);
        if (!h.valid() && player_index_ == 0)
            h = inv_.call<vise::NativeHandle>(vise::natives::PLAYER::PLAYER_PED_ID);
        return h;
    }

    [[nodiscard]] Ped ped() const noexcept { return Ped(inv_, ped_handle()); }

    [[nodiscard]] Vehicle current_vehicle(bool include_last = false) const noexcept
    {
        const auto h = ped_handle();
        if (!h.valid())
            return {};
        const auto veh = inv_.call<vise::NativeHandle>(
            vise::natives::PED::GET_VEHICLE_PED_IS_USING, h, include_last);
        return Vehicle(inv_, veh);
    }

    bool warp_into_vehicle(const Vehicle& veh, int32_t seat_index = -1) const noexcept
    {
        return veh.warp_ped_into(ped_handle(), seat_index);
    }

    bool set_invincible(bool enabled) const noexcept
    {
        const auto h = ped_handle();
        const bool ent_ok = h.valid() &&
            inv_.invoke_void(vise::natives::ENTITY::SET_ENTITY_INVINCIBLE, h, enabled);
        const bool plr_ok =
            inv_.invoke_void(vise::natives::PLAYER::SET_PLAYER_INVINCIBLE, player_index_, enabled);
        return ent_ok && plr_ok;
    }

    bool set_police_ignore(bool enabled) const noexcept
    {
        const auto h = ped_handle();
        if (!h.valid())
            return false;
        return inv_.invoke_void(vise::natives::PLAYER::SET_POLICE_IGNORE_PLAYER, h, enabled);
    }

    bool set_everyone_ignore(bool enabled) const noexcept
    {
        const auto h = ped_handle();
        if (!h.valid())
            return false;
        return inv_.invoke_void(vise::natives::PLAYER::SET_EVERYONE_IGNORE_PLAYER, h, enabled);
    }

    [[nodiscard]] int32_t get_wanted_level() const noexcept
    {
        const auto h = ped_handle();
        if (!h.valid())
            return 0;
        return inv_.call<int32_t>(vise::natives::PLAYER::GET_PLAYER_WANTED_LEVEL, h);
    }

    [[nodiscard]] int32_t wanted_level() const noexcept { return get_wanted_level(); }

    bool set_wanted_level(int32_t level) const noexcept
    {
        const auto h = ped_handle();
        if (!h.valid())
            return false;
        const int32_t clamped = level < 0 ? 0 : (level > kMaxWantedLevel ? kMaxWantedLevel : level);
        return inv_.invoke_void(vise::natives::PLAYER::SET_PLAYER_WANTED_LEVEL, h, clamped);
    }

    [[nodiscard]] bool is_wanted_level_greater(int32_t level) const noexcept
    {
        const auto h = ped_handle();
        if (!h.valid())
            return false;
        return inv_.call<bool>(vise::natives::PLAYER::IS_PLAYER_WANTED_LEVEL_GREATER, h, level);
    }

    bool clear_wanted_level() const noexcept
    {
        const auto h = ped_handle();
        if (!h.valid())
            return false;
        return inv_.invoke_void(vise::natives::PLAYER::CLEAR_PLAYER_WANTED_LEVEL, h);
    }

    bool set_max_wanted_level(int32_t max_level) const noexcept
    {
        const int32_t clamped =
            max_level < 0 ? 0 : (max_level > kMaxWantedLevel ? kMaxWantedLevel : max_level);
        return inv_.invoke_void(vise::natives::PLAYER::SET_MAX_WANTED_LEVEL, clamped);
    }

    [[nodiscard]] int32_t max_wanted_level() const noexcept
    {
        return inv_.call<int32_t>(vise::natives::PLAYER::GET_MAX_WANTED_LEVEL);
    }

    [[nodiscard]] int32_t max_health() const noexcept
    {
        const auto h = ped_handle();
        if (!h.valid())
            return 0;
        return inv_.call<int32_t>(vise::natives::PED::GET_PED_MAX_HEALTH, h);
    }

    bool heal() const noexcept
    {
        const auto p = ped();
        if (!p.valid())
            return false;
        const int32_t max_hp = inv_.call<int32_t>(vise::natives::PED::GET_PED_MAX_HEALTH, p.handle());
        return p.set_health(max_hp > 0 ? max_hp : 200);
    }

    bool set_can_ragdoll(bool enabled) const noexcept
    {
        const auto h = ped_handle();
        if (!h.valid())
            return false;
        return inv_.invoke_void(vise::natives::PED::SET_PED_CAN_RAGDOLL, h, enabled);
    }

    bool set_move_rate(float multiplier) const noexcept
    {
        const auto h = ped_handle();
        if (!h.valid())
            return false;
        return inv_.invoke_void(vise::natives::PED::SET_PED_MOVE_RATE_OVERRIDE, h, multiplier);
    }

    bool restore_stamina(float amount = 1.0f) const noexcept
    {
        const auto h = ped_handle();
        if (!h.valid())
            return false;
        return inv_.invoke_void(vise::natives::PED::_RESTORE_PED_STAMINA, h, amount);
    }

    bool set_explosive_ammo_cheat(bool enabled) const noexcept
    {
        if (player_index_ < 0 || player_index_ > 255)
            return false;
        return inv_.invoke_void(vise::natives::PLAYER::_SET_EXPLOSIVE_AMMO_CHEAT,
                                static_cast<uint8_t>(player_index_), enabled);
    }

    static bool set_explosive_ammo_cheat(NativeInvoker inv, uint8_t player_index,
                                         bool enabled) noexcept
    {
        return Player(inv, static_cast<int32_t>(player_index)).set_explosive_ammo_cheat(enabled);
    }

    bool set_fire_ammo_cheat(bool enabled) const noexcept
    {
        if (player_index_ < 0 || player_index_ > 255)
            return false;
        return inv_.invoke_void(vise::natives::PLAYER::_SET_FORCE_PLAYER_CHEAT_FLAG,
                                static_cast<uint8_t>(player_index_), enabled);
    }

    static bool set_fire_ammo_cheat(NativeInvoker inv, uint8_t player_index,
                                    bool enabled) noexcept
    {
        return Player(inv, static_cast<int32_t>(player_index)).set_fire_ammo_cheat(enabled);
    }

    [[nodiscard]] bool is_shooting() const noexcept
    {
        const auto h = ped_handle();
        if (!h.valid())
            return false;
        return inv_.call<bool>(vise::natives::PED::IS_PED_SHOOTING, h);
    }

    [[nodiscard]] vise::Vec3 coords(bool alive = true) const noexcept { return ped().coords(alive); }
    [[nodiscard]] float heading_rad() const noexcept { return ped().heading_rad(); }
    [[nodiscard]] float heading_deg() const noexcept { return ped().heading_deg(); }
    bool teleport(vise::Vec3 pos) const noexcept { return ped().teleport(pos); }
    bool teleport(vise::Vec3 pos, float heading_radians) const noexcept
    {
        return ped().teleport(pos, heading_radians);
    }

private:
    NativeInvoker inv_{};
    int32_t player_index_ = 0;
};

class Camera {
public:
    static constexpr uint32_t kCamDefaultAnimated = 0x397ED48Cu;  
    static constexpr uint32_t kShakeDrunk         = 0x38208C89u;  
    static constexpr uint32_t kShakeHand          = 0xEC6AA82Du;  

    static constexpr float kMinFovDeg = 1.0f;
    static constexpr float kMaxFovDeg = 130.0f;

    Camera() noexcept = default;
    explicit Camera(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Camera(vise::Host host) noexcept : inv_(host) {}
    explicit Camera(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] vise::Vec3 coords() const noexcept
    {
        return inv_.call<vise::Vec3>(vise::natives::CAMERA::GET_GAMEPLAY_CAM_COORD);
    }

    [[nodiscard]] vise::Vec3 cam_rot_rad(int32_t rot_order = 2) const noexcept
    {
        return inv_.call<vise::Vec3>(vise::natives::CAMERA::GET_GAMEPLAY_CAM_ROT, rot_order);
    }

    [[nodiscard]] vise::Vec3 cam_rot_deg(int32_t rot_order = 2) const noexcept
    {
        const auto r = cam_rot_rad(rot_order);
        return {rad_to_deg(r.x), rad_to_deg(r.y), rad_to_deg(r.z)};
    }

    [[nodiscard]] vise::Vec3 cam_forward(int32_t rot_order = 2) const noexcept
    {
        return rot_rad_to_forward(cam_rot_rad(rot_order));
    }

    [[nodiscard]] float fov() const noexcept
    {
        return inv_.call<float>(vise::natives::CAMERA::GET_GAMEPLAY_CAM_FOV);
    }

    bool set_shake_amplitude(float amplitude) const noexcept
    {
        return inv_.invoke_void(vise::natives::CAMERA::SET_GAMEPLAY_CAM_SHAKE_AMPLITUDE, amplitude);
    }

    [[nodiscard]] int32_t create_camera(uint32_t cam_hash = kCamDefaultAnimated,
                                        bool active = true) const noexcept
    {
        if (cam_hash == 0u)
            return 0;
        return inv_.call<int32_t>(vise::natives::CAMERA::CREATE_CAMERA, cam_hash, active);
    }

    [[nodiscard]] int32_t create_camera(std::string_view cam_name,
                                        bool active = true) const noexcept
    {
        return create_camera(joaat32(cam_name), active);
    }

    [[nodiscard]] int32_t create_camera_with_params(uint32_t cam_hash, vise::Vec3 pos,
                                                    vise::Vec3 rot_rad, float fov_deg = 50.0f,
                                                    bool active = true,
                                                    int32_t rot_order = 2) const noexcept
    {
        if (cam_hash == 0u || !is_finite(pos) || !is_finite(rot_rad) || !std::isfinite(fov_deg))
            return 0;
        if (rot_order < 0 || rot_order > 5)
            return 0;
        const float clamped_fov =
            fov_deg < kMinFovDeg ? kMinFovDeg : (fov_deg > kMaxFovDeg ? kMaxFovDeg : fov_deg);
        return inv_.call<int32_t>(vise::natives::CAMERA::CREATE_CAMERA_WITH_PARAMS,
                                  cam_hash, pos, rot_rad, clamped_fov, active, rot_order);
    }

    [[nodiscard]] bool does_cam_exist(int32_t cam) const noexcept
    {
        if (cam == 0)
            return false;
        return inv_.call<bool>(vise::natives::CAMERA::DOES_CAM_EXIST, cam);
    }

    bool set_active(int32_t cam, bool active) const noexcept
    {
        if (cam == 0)
            return false;
        return inv_.invoke_void(vise::natives::CAMERA::SET_CAM_ACTIVE, cam, active);
    }

    bool set_coord(int32_t cam, vise::Vec3 pos, bool p2 = true) const noexcept
    {
        if (cam == 0 || !is_finite(pos))
            return false;
        return inv_.invoke_void(vise::natives::CAMERA::SET_CAM_COORD, cam, pos, p2);
    }

    bool set_rot(int32_t cam, vise::Vec3 rot_rad, int32_t rot_order = 2,
                 bool p3 = true) const noexcept
    {
        if (cam == 0 || !is_finite(rot_rad) || rot_order < 0 || rot_order > 5)
            return false;
        return inv_.invoke_void(vise::natives::CAMERA::SET_CAM_ROT, cam, rot_rad, rot_order, p3);
    }

    bool set_fov(int32_t cam, float fov_deg) const noexcept
    {
        if (cam == 0 || !std::isfinite(fov_deg))
            return false;
        const float clamped =
            fov_deg < kMinFovDeg ? kMinFovDeg : (fov_deg > kMaxFovDeg ? kMaxFovDeg : fov_deg);
        return inv_.invoke_void(vise::natives::CAMERA::SET_CAM_FOV, cam, clamped);
    }

    [[nodiscard]] vise::Vec3 get_coord(int32_t cam) const noexcept
    {
        if (cam == 0)
            return {};
        return inv_.call<vise::Vec3>(vise::natives::CAMERA::GET_CAM_COORD, cam);
    }

    [[nodiscard]] vise::Vec3 get_rot_rad(int32_t cam, int32_t rot_order = 2) const noexcept
    {
        if (cam == 0 || rot_order < 0 || rot_order > 5)
            return {};
        return inv_.call<vise::Vec3>(vise::natives::CAMERA::GET_CAM_ROT, cam, rot_order);
    }

    [[nodiscard]] float get_fov(int32_t cam) const noexcept
    {
        if (cam == 0)
            return 0.0f;
        return inv_.call<float>(vise::natives::CAMERA::GET_CAM_FOV, cam);
    }

    bool render_script_cams(bool render, bool ease = false, int32_t ease_time_ms = 0,
                            bool force_relative_if_paused = true,
                            bool use_blend_out_struct = false,
                            int32_t rendering_options = 0) const noexcept
    {
        return inv_.invoke_void(vise::natives::CAMERA::RENDER_SCRIPT_CAMS,
                                render, ease, ease_time_ms, force_relative_if_paused,
                                use_blend_out_struct, rendering_options);
    }

    bool destroy_cam(int32_t cam, bool p1 = false) const noexcept
    {
        if (cam == 0)
            return false;
        return inv_.invoke_void(vise::natives::CAMERA::DESTROY_CAM, cam, p1);
    }

    bool shake_gameplay(uint32_t shake_hash, float amplitude = 1.0f) const noexcept
    {
        if (shake_hash == 0u || !std::isfinite(amplitude))
            return false;
        return inv_.invoke_void(vise::natives::CAMERA::SHAKE_GAMEPLAY_CAM, shake_hash, amplitude);
    }

    bool shake_cam(int32_t cam, uint32_t shake_hash, float amplitude = 1.0f) const noexcept
    {
        if (cam == 0 || shake_hash == 0u || !std::isfinite(amplitude))
            return false;
        return inv_.invoke_void(vise::natives::CAMERA::SHAKE_CAM, cam, shake_hash, amplitude);
    }

    [[nodiscard]] int32_t create_cam(uint32_t cam_hash = kCamDefaultAnimated,
                                     bool active = true) const noexcept
    {
        return create_camera(cam_hash, active);
    }

    [[nodiscard]] int32_t create_cam(std::string_view cam_name, bool active = true) const noexcept
    {
        return create_camera(cam_name, active);
    }

    bool set_cam_coord(int32_t cam, vise::Vec3 pos, bool p2 = true) const noexcept
    {
        return set_coord(cam, pos, p2);
    }

    bool set_cam_rot(int32_t cam, vise::Vec3 rot_rad, int32_t rot_order = 2,
                     bool p3 = true) const noexcept
    {
        return set_rot(cam, rot_rad, rot_order, p3);
    }

    bool set_cam_rot_deg(int32_t cam, vise::Vec3 rot_deg, int32_t rot_order = 2,
                         bool p3 = true) const noexcept
    {
        if (!is_finite(rot_deg))
            return false;
        return set_rot(cam, {deg_to_rad(rot_deg.x), deg_to_rad(rot_deg.y), deg_to_rad(rot_deg.z)},
                       rot_order, p3);
    }

    bool set_cam_fov(int32_t cam, float fov_deg) const noexcept
    {
        return set_fov(cam, fov_deg);
    }

    [[nodiscard]] vise::Vec3 get_rot_deg(int32_t cam, int32_t rot_order = 2) const noexcept
    {
        const auto r = get_rot_rad(cam, rot_order);
        return {rad_to_deg(r.x), rad_to_deg(r.y), rad_to_deg(r.z)};
    }

    bool detach_cam(int32_t cam) const noexcept
    {
        if (cam == 0)
            return false;
        return inv_.invoke_void(vise::natives::CAMERA::DETACH_CAM, cam);
    }

private:
    NativeInvoker inv_{};
};

class Freecam {
public:
    Freecam() noexcept = default;
    explicit Freecam(NativeInvoker inv) noexcept : cam_(inv) {}
    explicit Freecam(vise::Host host) noexcept : cam_(host) {}
    explicit Freecam(const vise_host_api_v1* host) noexcept : cam_(host) {}

    [[nodiscard]] int32_t handle() const noexcept { return handle_; }
    [[nodiscard]] bool active() const noexcept { return handle_ != 0; }
    explicit operator bool() const noexcept { return active(); }

    bool begin(vise::Vec3 pos, vise::Vec3 rot_rad, float fov_deg = 60.0f,
               uint32_t cam_hash = Camera::kCamDefaultAnimated, int32_t rot_order = 2) noexcept
    {
        if (!is_finite(pos) || !is_finite(rot_rad) || !std::isfinite(fov_deg))
            return false;
        if (handle_ != 0)
            (void)end();
        const int32_t created = cam_.create_cam(cam_hash, true);
        if (created == 0)
            return false;
        handle_ = created;
        bool ok = cam_.set_cam_coord(handle_, pos);
        ok = cam_.set_cam_rot(handle_, rot_rad, rot_order) && ok;
        ok = cam_.set_cam_fov(handle_, fov_deg) && ok;
        ok = cam_.set_active(handle_, true) && ok;
        ok = cam_.render_script_cams(true) && ok;
        return ok;
    }

    bool begin_from_gameplay(uint32_t cam_hash = Camera::kCamDefaultAnimated,
                             int32_t rot_order = 2) noexcept
    {
        const auto pos = cam_.coords();
        const auto rot = cam_.cam_rot_rad(rot_order);
        const float fov_deg = cam_.fov();
        return begin(pos, rot, fov_deg > 0.0f ? fov_deg : 60.0f, cam_hash, rot_order);
    }

    bool set_coord(vise::Vec3 pos) const noexcept
    {
        return handle_ != 0 && cam_.set_cam_coord(handle_, pos);
    }

    bool set_rot_rad(vise::Vec3 rot_rad, int32_t rot_order = 2) const noexcept
    {
        return handle_ != 0 && cam_.set_cam_rot(handle_, rot_rad, rot_order);
    }

    bool set_rot_deg(vise::Vec3 rot_deg, int32_t rot_order = 2) const noexcept
    {
        return handle_ != 0 && cam_.set_cam_rot_deg(handle_, rot_deg, rot_order);
    }

    bool set_fov(float fov_deg) const noexcept
    {
        return handle_ != 0 && cam_.set_cam_fov(handle_, fov_deg);
    }

    bool update(vise::Vec3 pos, vise::Vec3 rot_rad, float fov_deg,
                int32_t rot_order = 2) const noexcept
    {
        if (handle_ == 0 || !is_finite(pos) || !is_finite(rot_rad) || !std::isfinite(fov_deg))
            return false;
        bool ok = cam_.set_cam_coord(handle_, pos);
        ok = cam_.set_cam_rot(handle_, rot_rad, rot_order) && ok;
        ok = cam_.set_cam_fov(handle_, fov_deg) && ok;
        return ok;
    }

    bool end(bool ease = false, int32_t ease_time_ms = 0) noexcept
    {
        if (handle_ == 0)
            return false;
        const int32_t h = handle_;
        handle_ = 0;
        const bool render_ok = cam_.render_script_cams(false, ease, ease_time_ms);
        const bool destroy_ok = cam_.destroy_cam(h);
        return render_ok && destroy_ok;
    }

private:
    Camera cam_{};
    int32_t handle_ = 0;
};

class World {
public:
    static constexpr uint32_t kWeatherThunder = 0xB677829Fu;  
    static constexpr uint32_t kWeatherHail    = 0x75A9E268u;  
    static constexpr uint32_t kWeatherRain    = 0x54A69840u;  
    static constexpr uint32_t kWeatherSnow    = 0xEFB6EFF6u;  
    static constexpr uint32_t kWeatherFog     = 0xD61BDE01u;  
    static constexpr uint32_t kWeatherSun     = 0x47AE791Au;  
    static constexpr uint32_t kWeatherWind    = 0x35369828u;  

    static constexpr int32_t kDefaultMsPerGameMinute = 5000;

    struct ClockTime {
        int32_t hours = 0;
        int32_t minutes = 0;
        int32_t seconds = 0;
    };

    struct WeatherState {
        uint32_t prev_hash = 0u;
        uint32_t next_hash = 0u;
        float blend = 0.0f;
    };

    struct GroundHit {
        float z = 0.0f;
        vise::Vec3 normal{};
    };

    struct RaycastHit {
        bool hit = false;
        vise::Vec3 coords{};
        vise::Vec3 normal{};
        vise::NativeHandle entity{};
    };

    World() noexcept = default;
    explicit World(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit World(vise::Host host) noexcept : inv_(host) {}
    explicit World(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] int32_t clock_hours() const noexcept
    {
        return inv_.call<int32_t>(vise::natives::CLOCK::GET_CLOCK_HOURS);
    }

    [[nodiscard]] int32_t clock_minutes() const noexcept
    {
        return inv_.call<int32_t>(vise::natives::CLOCK::GET_CLOCK_MINUTES);
    }

    [[nodiscard]] int32_t clock_seconds() const noexcept
    {
        return inv_.call<int32_t>(vise::natives::CLOCK::GET_CLOCK_SECONDS);
    }

    [[nodiscard]] ClockTime clock_time() const noexcept
    {
        return {clock_hours(), clock_minutes(), clock_seconds()};
    }

    bool set_clock_time(int32_t hours, int32_t minutes, int32_t seconds = 0,
                        bool skip_time_event = false) const noexcept
    {
        return inv_.invoke_void(vise::natives::CLOCK::SET_CLOCK_TIME,
                                hours, minutes, seconds, skip_time_event);
    }

    bool pause_clock(bool paused) const noexcept
    {
        return inv_.invoke_void(vise::natives::CLOCK::PAUSE_CLOCK, paused);
    }

    [[nodiscard]] bool is_clock_paused() const noexcept
    {
        return inv_.call<bool>(vise::natives::CLOCK::_IS_CLOCK_PAUSED);
    }

    [[nodiscard]] bool is_night_time() const noexcept
    {
        return inv_.call<bool>(vise::natives::CLOCK::_IS_NIGHT_TIME);
    }

    [[nodiscard]] int32_t ms_per_game_minute() const noexcept
    {
        return inv_.call<int32_t>(vise::natives::CLOCK::GET_MILLISECONDS_PER_GAME_MINUTE);
    }

    bool set_ms_per_game_minute(uint32_t ms) const noexcept
    {
        return inv_.invoke_void(vise::natives::CLOCK::_SET_MILLISECONDS_PER_GAME_MINUTE, ms);
    }

    bool reset_ms_per_game_minute() const noexcept
    {
        return inv_.invoke_void(vise::natives::CLOCK::_RESET_MILLISECONDS_PER_GAME_MINUTE);
    }

    [[nodiscard]] std::optional<WeatherState> weather_state() const noexcept
    {
        WeatherState state{};
        if (!inv_.invoke_void(vise::natives::MISC::GET_CURR_WEATHER_STATE,
                              &state.prev_hash, &state.next_hash, &state.blend)) {
            return std::nullopt;
        }
        return state;
    }

    bool set_curr_weather_state(uint32_t prev_hash, uint32_t next_hash, float blend = 0.0f,
                                bool freeze = true) const noexcept
    {
        if (!std::isfinite(blend))
            return false;
        const float clamped = detail::clamp_f32(blend, 0.0f, 1.0f);
        return inv_.invoke_void(vise::natives::MISC::SET_CURR_WEATHER_STATE,
                                prev_hash, next_hash, clamped, freeze);
    }

    bool set_weather(uint32_t prev_hash, uint32_t next_hash, float blend = 0.0f,
                     bool freeze = true) const noexcept
    {
        return set_curr_weather_state(prev_hash, next_hash, blend, freeze);
    }

    bool set_weather(uint32_t weather_hash, bool freeze = true) const noexcept
    {
        return set_curr_weather_state(weather_hash, weather_hash, 0.0f, freeze);
    }

    bool set_weather(std::string_view weather_name, bool freeze = true) const noexcept
    {
        return set_weather(joaat32(weather_name), freeze);
    }

    bool set_weather_type(uint32_t weather_hash, bool set_now = true, bool persist = true,
                          bool transition = false, float transition_time_seconds = 0.0f,
                          bool lock_flag = false, bool clear_wetness = false) const noexcept
    {
        if (!std::isfinite(transition_time_seconds) || transition_time_seconds < 0.0f)
            return false;
        return inv_.invoke_void(vise::natives::MISC::SET_WEATHER_TYPE, weather_hash, set_now,
                                persist, transition, transition_time_seconds, lock_flag,
                                clear_wetness);
    }

    bool set_weather_type(std::string_view weather_name, bool set_now = true, bool persist = true,
                          bool transition = false, float transition_time_seconds = 0.0f,
                          bool lock_flag = false, bool clear_wetness = false) const noexcept
    {
        return set_weather_type(joaat32(weather_name), set_now, persist, transition,
                                transition_time_seconds, lock_flag, clear_wetness);
    }

    bool clear_override_weather() const noexcept
    {
        return inv_.invoke_void(vise::natives::MISC::CLEAR_OVERRIDE_WEATHER);
    }

    bool clear_weather_persist() const noexcept
    {
        return inv_.invoke_void(vise::natives::MISC::CLEAR_WEATHER_TYPE_PERSIST);
    }

    bool set_weather_frozen(bool frozen) const noexcept
    {
        return inv_.invoke_void(vise::natives::MISC::_SET_WEATHER_TYPE_FROZEN, frozen);
    }

    [[nodiscard]] bool is_weather_frozen() const noexcept
    {
        return inv_.call<bool>(vise::natives::MISC::_GET_WEATHER_TYPE_FROZEN);
    }

    bool force_lightning() const noexcept
    {
        return inv_.invoke_void(vise::natives::MISC::FORCE_LIGHTNING_FLASH);
    }

    bool set_rain(float intensity) const noexcept
    {
        return inv_.invoke_void(vise::natives::MISC::SET_RAIN, intensity);
    }

    bool set_wind_speed(float speed) const noexcept
    {
        if (!std::isfinite(speed))
            return false;
        return inv_.invoke_void(vise::natives::MISC::SET_WIND_SPEED, speed);
    }

    [[nodiscard]] float wind_speed() const noexcept
    {
        return inv_.call<float>(vise::natives::MISC::GET_WIND_SPEED);
    }

    bool set_surface_wetness_override(float wetness) const noexcept
    {
        if (!std::isfinite(wetness))
            return false;
        return inv_.invoke_void(vise::natives::MISC::SET_WIND_DIRECTION, wetness);
    }

    bool clear_surface_wetness_override() const noexcept
    {
        return inv_.invoke_void(vise::natives::MISC::_CLEAR_WIND_DIRECTION);
    }

    bool set_puddle_level_override(float puddle_level) const noexcept
    {
        if (!std::isfinite(puddle_level))
            return false;
        return inv_.invoke_void(vise::natives::MISC::_SET_PUDDLE_LEVEL_OVERRIDE, puddle_level);
    }

    bool clear_puddle_level_override() const noexcept
    {
        return inv_.invoke_void(vise::natives::MISC::_CLEAR_PUDDLE_LEVEL_OVERRIDE);
    }

    bool remove_wetness() const noexcept
    {
        return inv_.invoke_void(vise::natives::MISC::_REMOVE_WETNESS);
    }

    static constexpr float kMinSafeTimeScale = 0.01f;
    static constexpr float kMaxSafeTimeScale = 1.0f;

    bool set_time_scale(float scale, bool force = false) const noexcept
    {
        if (!std::isfinite(scale))
            return false;
        float effective = scale;
        if (!force) {
            if (effective < kMinSafeTimeScale)
                effective = kMinSafeTimeScale;
            else if (effective > kMaxSafeTimeScale)
                effective = kMaxSafeTimeScale;
        }
        return inv_.invoke_void(vise::natives::MISC::SET_TIME_SCALE, effective);
    }

    [[nodiscard]] float script_time_scale() const noexcept
    {
        return inv_.call<float>(vise::natives::MISC::_GET_SCRIPT_TIME_SCALE);
    }

    bool reset_time_scale() const noexcept
    {
        return set_time_scale(kMaxSafeTimeScale, false);
    }

    bool reset_time_scale_effects() const noexcept
    {
        return inv_.invoke_void(vise::natives::MISC::_RESET_TIME_SCALE_EFFECTS);
    }

    bool set_slow_motion(float factor = 0.25f) const noexcept
    {
        return set_time_scale(factor, false);
    }

    bool clear_area(vise::Vec3 center, float radius, uint32_t flags = 0u) const noexcept
    {
        return inv_.invoke_void(vise::natives::MISC::CLEAR_AREA, center, radius, flags);
    }

    [[nodiscard]] bool is_waypoint_active() const noexcept
    {
        return inv_.call<bool>(vise::natives::MAP::IS_WAYPOINT_ACTIVE);
    }

    [[nodiscard]] std::optional<vise::Vec3> waypoint_coords() const noexcept
    {
        if (!is_waypoint_active())
            return std::nullopt;
        return inv_.try_call<vise::Vec3>(vise::natives::MAP::_GET_WAYPOINT_COORDS);
    }

    [[nodiscard]] std::optional<float> get_ground_z(vise::Vec3 probe,
                                                    vise::Vec3* out_normal = nullptr) const noexcept
    {
        if (!is_finite(probe))
            return std::nullopt;
        float ground_z = 0.0f;
        if (out_normal != nullptr) {
            alignas(16) AlignedVec3 aligned_normal{};
            const auto ok = inv_.try_call<bool>(
                vise::natives::MISC::GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD,
                probe, &ground_z, &aligned_normal);
            if (!ok.has_value() || !*ok)
                return std::nullopt;
            *out_normal = aligned_normal.to_vec3();
            return ground_z;
        }
        const auto ok = inv_.try_call<bool>(
            vise::natives::MISC::GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD,
            probe, &ground_z, static_cast<AlignedVec3*>(nullptr));
        if (!ok.has_value() || !*ok)
            return std::nullopt;
        return ground_z;
    }

    [[nodiscard]] std::optional<GroundHit> ground_z_and_normal(vise::Vec3 probe) const noexcept
    {
        vise::Vec3 normal{};
        const auto z = get_ground_z(probe, &normal);
        if (!z.has_value())
            return std::nullopt;
        return GroundHit{*z, normal};
    }

    [[nodiscard]] std::optional<GroundHit> get_ground_z_and_normal(vise::Vec3 probe) const noexcept
    {
        return ground_z_and_normal(probe);
    }

    [[nodiscard]] bool get_ground_z_and_normal(vise::Vec3 probe, float& out_z,
                                               vise::Vec3& out_normal) const noexcept
    {
        const auto hit = get_ground_z_and_normal(probe);
        if (!hit.has_value())
            return false;
        out_z = hit->z;
        out_normal = hit->normal;
        return true;
    }

    [[nodiscard]] static std::optional<GroundHit> get_ground_z_and_normal(
        NativeInvoker inv, vise::Vec3 probe) noexcept
    {
        return World(inv).get_ground_z_and_normal(probe);
    }

    [[nodiscard]] static bool get_ground_z_and_normal(NativeInvoker inv, vise::Vec3 probe,
                                                      float& out_z,
                                                      vise::Vec3& out_normal) noexcept
    {
        return World(inv).get_ground_z_and_normal(probe, out_z, out_normal);
    }

    [[nodiscard]] std::optional<RaycastHit> raycast(vise::Vec3 from, vise::Vec3 to,
                                                    int32_t flags = -1,
                                                    vise::NativeHandle ignore_entity = {},
                                                    int32_t options = 4) const noexcept
    {
        const auto shape = inv_.try_call<int32_t>(
            vise::natives::SHAPETEST::START_EXPENSIVE_SYNCHRONOUS_SHAPE_TEST_LOS_PROBE,
            from, to, flags, ignore_entity, options);
        if (!shape.has_value() || *shape == 0)
            return std::nullopt;

        int32_t did_hit = 0;
        AlignedVec3 hit_coords{};
        AlignedVec3 hit_normal{};
        vise::NativeHandle hit_entity{};
        const auto status = inv_.try_call<int32_t>(
            vise::natives::SHAPETEST::GET_SHAPE_TEST_RESULT,
            *shape, &did_hit, &hit_coords, &hit_normal, &hit_entity, false);
        if (!status.has_value() || *status != 2)
            return std::nullopt;

        return RaycastHit{
            did_hit != 0,
            hit_coords.to_vec3(),
            hit_normal.to_vec3(),
            hit_entity,
        };
    }

    [[nodiscard]] bool is_model_valid(uint64_t hash64) const noexcept
    {
        return inv_.call<bool>(vise::natives::STREAMING::IS_MODEL_VALID, hash64);
    }

    [[nodiscard]] bool is_model_valid(std::string_view model_name) const noexcept
    {
        return is_model_valid(model_hash64(model_name));
    }

    [[nodiscard]] bool is_model_vehicle(uint64_t hash64) const noexcept
    {
        return inv_.call<bool>(vise::natives::STREAMING::IS_MODEL_A_VEHICLE, hash64);
    }

    [[nodiscard]] bool is_model_vehicle(std::string_view model_name) const noexcept
    {
        return is_model_vehicle(model_hash64(model_name));
    }

    bool request_model(uint64_t hash64) const noexcept
    {
        return inv_.invoke_void(vise::natives::STREAMING::REQUEST_MODEL, hash64);
    }

    bool request_model(std::string_view model_name) const noexcept
    {
        return request_model(model_hash64(model_name));
    }

    [[nodiscard]] bool has_model_loaded(uint64_t hash64) const noexcept
    {
        return inv_.call<bool>(vise::natives::STREAMING::HAS_MODEL_LOADED, hash64);
    }

    [[nodiscard]] bool has_model_loaded(std::string_view model_name) const noexcept
    {
        return has_model_loaded(model_hash64(model_name));
    }

    bool release_model(uint64_t hash64) const noexcept
    {
        return inv_.invoke_void(vise::natives::STREAMING::SET_MODEL_AS_NO_LONGER_NEEDED, hash64);
    }

    bool release_model(std::string_view model_name) const noexcept
    {
        return release_model(model_hash64(model_name));
    }

private:
    NativeInvoker inv_{};
};

class Protagonist {
public:
    static constexpr uint32_t kPersCharJason = 0x072B3FF4u;  
    static constexpr uint32_t kPersCharLucia = 0xD058819Fu;  

    Protagonist() noexcept = default;
    explicit Protagonist(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Protagonist(vise::Host host) noexcept : inv_(host) {}
    explicit Protagonist(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] uint32_t get_character_hash(uint8_t player_idx = 0u) const noexcept
    {
        return inv_.call<uint32_t>(vise::natives::PLAYER::_GET_PLAYER_CHARACTER_HASH,
                                   static_cast<uint32_t>(player_idx));
    }

    [[nodiscard]] bool is_jason(uint8_t player_idx = 0u) const noexcept
    {
        return get_character_hash(player_idx) == kPersCharJason;
    }

    [[nodiscard]] bool is_lucia(uint8_t player_idx = 0u) const noexcept
    {
        return get_character_hash(player_idx) == kPersCharLucia;
    }

    [[nodiscard]] uint32_t get_partner_character_hash() const noexcept
    {
        return inv_.call<uint32_t>(vise::natives::PLAYER::_GET_PARTNER_PLAYER_CHARACTER_HASH);
    }

    [[nodiscard]] vise::NativeHandle get_partner_ped() const noexcept
    {
        return inv_.call<vise::NativeHandle>(vise::natives::PLAYER::_GET_PARTNER_PED);
    }

    [[nodiscard]] bool is_swap_active() const noexcept
    {
        return inv_.call<bool>(vise::natives::PLAYER::_GET_PLAYER_CHARACTER_SWAP_ACTIVE);
    }

    [[nodiscard]] bool is_ped_ready_for_switch(vise::NativeHandle ped) const noexcept
    {
        if (!ped.valid())
            return false;
        return inv_.call<bool>(vise::natives::PLAYER::_IS_PROTAGONIST_PED_READY_FOR_SWITCH, ped);
    }

    bool change_player_to_ped(uint8_t player_idx, vise::NativeHandle ped,
                              bool keep_tasks = false, bool p3 = false,
                              bool p4 = false) const noexcept
    {
        if (!ped.valid())
            return false;
        return inv_.call<bool>(vise::natives::PLAYER::_CHANGE_PLAYER_TO_PED,
                               static_cast<uint32_t>(player_idx), ped, keep_tasks, p3, p4);
    }

    [[nodiscard]] bool is_perschar_ready(uint32_t perschar_hash) const noexcept
    {
        if (perschar_hash == 0u)
            return false;
        return inv_.call<bool>(vise::natives::PERSCHAR::_IS_PERSISTENT_CHARACTER_ENTITY_READY,
                               perschar_hash);
    }

    [[nodiscard]] vise::NativeHandle query_perschar(uint32_t perschar_hash) const noexcept
    {
        if (perschar_hash == 0u)
            return {};
        return inv_.call<vise::NativeHandle>(
            vise::natives::PERSCHAR::_QUERY_PERSCHAR_INDEX_FROM_HASH, perschar_hash);
    }

    [[nodiscard]] vise::NativeHandle get_perschar_ped(vise::NativeHandle perschar) const noexcept
    {
        if (!perschar.valid())
            return {};
        return inv_.call<vise::NativeHandle>(vise::natives::PERSCHAR::_GET_PERSCHAR_PED_INDEX,
                                             perschar);
    }

    [[nodiscard]] uint64_t change_player_perschar_async(uint32_t perschar_hash,
                                                        bool p1 = false,
                                                        bool p2 = false,
                                                        bool p3 = false,
                                                        uint64_t callback_handle = 0u,
                                                        int32_t script_res_id = 0) const noexcept
    {
        if (perschar_hash == 0u)
            return 0u;
        if ((static_cast<uint32_t>(script_res_id) & 0x40000000u) != 0u)
            return 0u;
        return inv_.call<uint64_t>(vise::natives::PLAYER::_CHANGE_PLAYER_PERSCHAR_ASYNC,
                                   perschar_hash, p1, p2, p3, callback_handle, script_res_id);
    }

private:
    NativeInvoker inv_{};
};

enum class ExplosionTag : int32_t {
    DontCare              = -1,
    Grenade               = 0,
    StickyBomb            = 1,
    Molotov               = 2,
    MolotovVolatile       = 3,
    HiOctane              = 4,
    Car                   = 5,
    Plane                 = 6,
    PetrolPump            = 7,
    DirSteam              = 8,
    DirFlame              = 9,
    DirWaterHydrant       = 10,
    Boat                  = 11,
    Bullet                = 12,
    SmokeGrenade          = 13,
    BzGas                 = 14,
    GasCanister           = 15,
    Extinguisher          = 16,
    Train                 = 17,
    DirFlameExplode       = 18,
    VehicleBullet         = 19,
    BirdCrap              = 20,
    Firework              = 21,
    Torpedo               = 22,
    TorpedoUnderwater     = 23,
    Lantern               = 24,
    Dynamite              = 25,
    DynamiteStack         = 26,
    DynamiteVolatile      = 27,
    AirTank               = 28,
    PlacedDynamite        = 29,
    FireArrow             = 30,
    DynamiteArrow         = 31,
    PhosphorousBullet     = 32,
    LightningStrike       = 33,
    TrackingArrow         = 34,
    Motorbike             = 35,
    DirGasCanister        = 36,
    Flare                 = 37,
    Rocket                = 38,
    Tanker                = 39,
    TankShell             = 40,
    GasCanisterSmall      = 41,
    GasCanisterMedium     = 42,
    GasCanisterLarge      = 43,
    PetrolCan             = 44,
    Truck                 = 45,
    ExtinguisherFoam      = 46,
    ExtinguisherPowder    = 47,
    ExtinguisherWater     = 48,
    DirAir                = 52,
    Flashbang             = 53,
    ProximityMine         = 54,
    GasBarrel             = 55,
    Heli                  = 56,
    CarEngine             = 57,
    BreachingCharge       = 58,
    CarElectric           = 61,
    DirWaterHydrantLow    = 63,
};

class Fire {
public:
    using ExplosionTag = vise::game::ExplosionTag;

    static constexpr int32_t kMinExplosionTag = -1;
    static constexpr int32_t kMaxExplosionTag = 67;

    [[nodiscard]] static constexpr bool is_valid_explosion_tag(int32_t tag) noexcept
    {
        return tag >= kMinExplosionTag && tag <= kMaxExplosionTag;
    }

    Fire() noexcept = default;
    explicit Fire(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Fire(vise::Host host) noexcept : inv_(host) {}
    explicit Fire(const vise_host_api_v1* host) noexcept : inv_(host) {}

    bool add_explosion(vise::Vec3 pos, ExplosionTag tag, float damage_scale = 1.0f,
                       bool audible = true, bool invisible = false,
                       float cam_shake = 1.0f) const noexcept
    {
        return inv_.invoke_void(vise::natives::FIRE::ADD_EXPLOSION,
                                pos, static_cast<int32_t>(tag), damage_scale,
                                audible, invisible, cam_shake);
    }

    bool add_explosion_with_user_vfx(vise::Vec3 pos, ExplosionTag tag, uint32_t vfx_hash,
                                     float damage_scale = 1.0f, bool audible = true,
                                     bool invisible = false,
                                     float cam_shake = 1.0f) const noexcept
    {
        return inv_.invoke_void(vise::natives::FIRE::ADD_EXPLOSION_WITH_USER_VFX,
                                pos, static_cast<int32_t>(tag), vfx_hash, damage_scale,
                                audible, invisible, cam_shake);
    }

    bool add_owned_explosion(vise::NativeHandle owner, vise::Vec3 pos, ExplosionTag tag,
                             float damage_scale = 1.0f, bool audible = true,
                             bool invisible = false, float cam_shake = 1.0f) const noexcept
    {
        if (!owner.valid())
            return false;
        return inv_.invoke_void(vise::natives::FIRE::ADD_OWNED_EXPLOSION,
                                owner, pos, static_cast<int32_t>(tag), damage_scale,
                                audible, invisible, cam_shake);
    }

    [[nodiscard]] bool is_explosion_in_sphere(ExplosionTag tag, vise::Vec3 center,
                                              float radius) const noexcept
    {
        return inv_.call<bool>(vise::natives::FIRE::IS_EXPLOSION_IN_SPHERE,
                               static_cast<int32_t>(tag), center, radius);
    }

private:
    NativeInvoker inv_{};
};

class Audio {
public:
    static constexpr uint32_t kRadioOff              = 0x077E9145u;  
    static constexpr uint32_t kRadioGenreAll         = 0x73BBEA9Cu;  
    static constexpr uint32_t kRadioGenreOff         = 0x14AEB456u;  
    static constexpr uint32_t kRadioGenreUnspecified = 0x52286504u;  

    Audio() noexcept = default;
    explicit Audio(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Audio(vise::Host host) noexcept : inv_(host) {}
    explicit Audio(const vise_host_api_v1* host) noexcept : inv_(host) {}

    bool skip_radio_forward() const noexcept
    {
        return inv_.invoke_void(vise::natives::AUDIO::SKIP_RADIO_FORWARD);
    }

    bool skip_radio_station_forward(uint32_t station_hash, float seconds) const noexcept
    {
        if (station_hash == 0u)
            return false;
        return inv_.call<bool>(vise::natives::AUDIO::_SKIP_RADIO_STATION_FORWARD,
                               station_hash, seconds);
    }

    bool change_entity_radio_station(vise::NativeHandle entity, uint32_t station_hash,
                                     bool p2 = true, bool p3 = false) const noexcept
    {
        if (!entity.valid() || station_hash == 0u)
            return false;
        return inv_.call<bool>(vise::natives::AUDIO::_CHANGE_ENTITY_RADIO_STATION,
                               entity, station_hash, p2, p3);
    }

    bool change_entity_radio_station(vise::NativeHandle entity, std::string_view station_name,
                                     bool p2 = true, bool p3 = false) const noexcept
    {
        return change_entity_radio_station(entity, joaat32(station_name), p2, p3);
    }

    [[nodiscard]] uint32_t get_player_radio_station_hash() const noexcept
    {
        return inv_.call<uint32_t>(vise::natives::AUDIO::_GET_PLAYER_RADIO_STATION_HASH);
    }

    [[nodiscard]] uint32_t get_player_radio_station_genre() const noexcept
    {
        return inv_.call<uint32_t>(vise::natives::AUDIO::GET_PLAYER_RADIO_STATION_GENRE);
    }

    [[nodiscard]] uint32_t get_entity_radio_station(vise::NativeHandle entity) const noexcept
    {
        if (!entity.valid())
            return 0u;
        return inv_.call<uint32_t>(vise::natives::AUDIO::_GET_ENTITY_RADIO_STATION, entity);
    }

    [[nodiscard]] int32_t get_num_unlocked_radio_stations() const noexcept
    {
        return inv_.call<int32_t>(vise::natives::AUDIO::GET_NUM_UNLOCKED_RADIO_STATIONS);
    }

    [[nodiscard]] uint32_t get_radio_station_hash(int32_t station_index) const noexcept
    {
        return inv_.call<uint32_t>(vise::natives::AUDIO::GET_RADIO_STATION_NAME, station_index);
    }

    [[nodiscard]] bool is_local_player_radio_on() const noexcept
    {
        return inv_.call<bool>(vise::natives::AUDIO::_GET_LOCAL_PLAYER_RADIO_IS_ON);
    }

    bool turn_player_radio_on(bool force_immediate = true) const noexcept
    {
        return inv_.call<bool>(vise::natives::AUDIO::_TURN_PLAYER_RADIO_ON, force_immediate);
    }

    bool turn_player_radio_off(bool force_immediate = true) const noexcept
    {
        return inv_.invoke_void(vise::natives::AUDIO::_TURN_PLAYER_RADIO_OFF, force_immediate);
    }

    bool turn_entity_radio_on(vise::NativeHandle entity, bool flag = true) const noexcept
    {
        if (!entity.valid())
            return false;
        return inv_.call<bool>(vise::natives::AUDIO::_TURN_ENTITY_RADIO_ON, entity, flag);
    }

    bool turn_entity_radio_off(vise::NativeHandle entity, bool flag = true) const noexcept
    {
        if (!entity.valid())
            return false;
        return inv_.call<bool>(vise::natives::AUDIO::_TURN_ENTITY_RADIO_OFF, entity, flag);
    }

private:
    NativeInvoker inv_{};
};

class Object {
public:
    static constexpr uint64_t kModelConstructionLift  = 0x2C99CD370F6D3C78ULL;  
    static constexpr uint64_t kModelDiggerBatchLod    = 0x0F828B7EB52D3D7FULL;  
    static constexpr uint64_t kModelBulldozerBatchLod = 0xEF24DB635D63C5D7ULL;  
    static constexpr uint64_t kModelDumpBatchLod      = 0x192FE84A3ACCA51CULL;  
    static constexpr uint64_t kModelCraneBatchLod     = 0xD046F493065B4D13ULL;  

    Object() noexcept = default;
    explicit Object(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Object(vise::Host host) noexcept : inv_(host) {}
    explicit Object(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] uint64_t create_object(uint64_t model_mm3_64, vise::Vec3 pos,
                                         bool is_network, bool script_host_obj,
                                         bool dynamic, bool p6 = false,
                                         bool p7 = false) const noexcept
    {
        if (model_mm3_64 == 0u)
            return 0u;
        return inv_.call<uint64_t>(vise::natives::OBJECT::CREATE_OBJECT,
                                   model_mm3_64,
                                   pos,
                                   is_network,
                                   script_host_obj,
                                   uint64_t{0u},
                                   dynamic,
                                   static_cast<uint32_t>(p6 ? 1u : 0u),
                                   uint64_t{0u},
                                   static_cast<int32_t>(p7 ? 1 : 0));
    }

    [[nodiscard]] uint64_t create_object(std::string_view model_name, vise::Vec3 pos,
                                         bool is_network, bool script_host_obj,
                                         bool dynamic, bool p6 = false,
                                         bool p7 = false) const noexcept
    {
        return create_object(model_hash64(model_name), pos, is_network, script_host_obj,
                             dynamic, p6, p7);
    }

    [[nodiscard]] uint64_t create_object_no_offset(uint64_t model_mm3_64, vise::Vec3 pos,
                                                   bool is_network, bool script_host_obj,
                                                   bool dynamic, bool force_to_be_object = true,
                                                   uint32_t flags = 0u,
                                                   uint64_t owner_handle = 0u,
                                                   int32_t script_res_id = 0) const noexcept
    {
        if (model_mm3_64 == 0u)
            return 0u;
        if ((static_cast<uint32_t>(script_res_id) & 0x40000000u) != 0u)
            return 0u;
        return inv_.call<uint64_t>(vise::natives::OBJECT::CREATE_OBJECT_NO_OFFSET,
                                   model_mm3_64,
                                   pos,
                                   is_network,
                                   script_host_obj,
                                   uint64_t{0u},
                                   dynamic,
                                   force_to_be_object,
                                   flags,
                                   owner_handle,
                                   script_res_id);
    }

    bool delete_object(vise::NativeHandle& obj) const noexcept
    {
        static_assert(sizeof(vise::NativeHandle) == 16u,
                      "OBJECT::DELETE_OBJECT requires a 16-byte handle buffer");
        if (!obj.valid())
            return false;
        alignas(16) vise::NativeHandle aligned_handle = obj;
        const bool ok = inv_.invoke_void(vise::natives::OBJECT::DELETE_OBJECT, &aligned_handle);
        obj = aligned_handle;
        return ok;
    }

    bool place_on_ground_properly(vise::NativeHandle obj, bool p1 = false,
                                  bool p2 = false) const noexcept
    {
        if (!obj.valid())
            return false;
        return inv_.call<bool>(vise::natives::OBJECT::PLACE_OBJECT_ON_GROUND_PROPERLY,
                               obj, p1, p2);
    }

private:
    NativeInvoker inv_{};
};

class Graphics {
public:
    static constexpr uint32_t kPostFxNightVision       = 0xBA6F5E18u;  
    static constexpr uint32_t kPostFxThermalVision     = 0x26B87DACu;  
    static constexpr uint32_t kPostFxCamPushInNeutral  = 0x15B714F1u;  
    static constexpr uint32_t kPostFxUiPauseTransition = 0x233BEDAAu;  
    static constexpr uint32_t kPostFxPlayerImpactFall  = 0x4C70DCAAu;  
    static constexpr uint32_t kPostFxSwitchHudIn       = 0xB2895E1Bu;  
    static constexpr uint32_t kPostFxHudPauseMenu      = 0xF4089660u;  

    Graphics() noexcept = default;
    explicit Graphics(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Graphics(vise::Host host) noexcept : inv_(host) {}
    explicit Graphics(const vise_host_api_v1* host) noexcept : inv_(host) {}

    bool animpostfx_play(uint32_t stack_hash) const noexcept
    {
        if (stack_hash == 0u)
            return false;
        return inv_.invoke_void(vise::natives::GRAPHICS::_PLAY_ANIMPOSTFX_STACKHASH, stack_hash);
    }

    bool animpostfx_play(std::string_view stack_name) const noexcept
    {
        return animpostfx_play(joaat32(stack_name));
    }

    bool animpostfx_play_timed(uint32_t stack_hash, int32_t duration_ms) const noexcept
    {
        if (stack_hash == 0u)
            return false;
        return inv_.invoke_void(vise::natives::GRAPHICS::_PLAY_ANIMPOSTFX_STACKHASH_TIMED,
                                stack_hash, duration_ms);
    }

    bool animpostfx_play_timed(std::string_view stack_name, int32_t duration_ms) const noexcept
    {
        return animpostfx_play_timed(joaat32(stack_name), duration_ms);
    }

    bool animpostfx_stop(uint32_t stack_hash) const noexcept
    {
        if (stack_hash == 0u)
            return false;
        return inv_.invoke_void(vise::natives::GRAPHICS::_STOP_ANIMPOSTFX_STACKHASH, stack_hash);
    }

    bool animpostfx_stop(std::string_view stack_name) const noexcept
    {
        return animpostfx_stop(joaat32(stack_name));
    }

    bool animpostfx_stop_all() const noexcept
    {
        return inv_.invoke_void(vise::natives::GRAPHICS::ANIMPOSTFX_STOP_ALL);
    }

    [[nodiscard]] bool animpostfx_is_playing(uint32_t stack_hash) const noexcept
    {
        if (stack_hash == 0u)
            return false;
        return inv_.call<bool>(vise::natives::GRAPHICS::_IS_ANIMPOSTFX_STACKHASH_PLAYING,
                               stack_hash);
    }

    [[nodiscard]] bool animpostfx_is_playing(std::string_view stack_name) const noexcept
    {
        return animpostfx_is_playing(joaat32(stack_name));
    }

    bool animpostfx_force_finish(uint32_t stack_hash) const noexcept
    {
        if (stack_hash == 0u)
            return false;
        return inv_.invoke_void(vise::natives::GRAPHICS::_FORCE_FINISH_ANIMPOSTFX_STACKHASH,
                                stack_hash);
    }

    bool set_timecycle_modifier(uint32_t modifier_hash) const noexcept
    {
        if (modifier_hash == 0u)
            return false;
        return inv_.invoke_void(vise::natives::GRAPHICS::_SET_TIMECYCLE_MODIFIER_BY_HASH,
                                modifier_hash);
    }

    bool set_timecycle_modifier(std::string_view modifier_name) const noexcept
    {
        return set_timecycle_modifier(joaat32(modifier_name));
    }

    bool set_timecycle_modifier_strength(float strength) const noexcept
    {
        return inv_.invoke_void(vise::natives::GRAPHICS::SET_TIMECYCLE_MODIFIER_STRENGTH,
                                strength);
    }

    bool set_transition_timecycle_modifier(uint32_t modifier_hash,
                                           float transition_seconds) const noexcept
    {
        if (modifier_hash == 0u)
            return false;
        return inv_.invoke_void(vise::natives::GRAPHICS::SET_TRANSITION_TIMECYCLE_MODIFIER,
                                modifier_hash, transition_seconds);
    }

    bool set_transition_timecycle_modifier(std::string_view modifier_name,
                                           float transition_seconds) const noexcept
    {
        return set_transition_timecycle_modifier(joaat32(modifier_name), transition_seconds);
    }

    bool transition_out_of_timecycle_modifier(float transition_seconds) const noexcept
    {
        return inv_.invoke_void(vise::natives::GRAPHICS::SET_TRANSITION_OUT_OF_TIMECYCLE_MODIFIER,
                                transition_seconds);
    }

    bool clear_timecycle_modifier() const noexcept
    {
        return inv_.invoke_void(vise::natives::GRAPHICS::CLEAR_TIMECYCLE_MODIFIER);
    }

    bool set_nightvision(bool enabled) const noexcept
    {
        return inv_.invoke_void(vise::natives::GRAPHICS::SET_NIGHTVISION, enabled);
    }

    [[nodiscard]] bool is_using_nightvision() const noexcept
    {
        return inv_.call<bool>(vise::natives::GRAPHICS::GET_USINGNIGHTVISION);
    }

    bool set_thermal_vision(bool enabled) const noexcept
    {
        return inv_.invoke_void(vise::natives::GRAPHICS::_SET_THERMAL_VISION_ACTIVE, enabled);
    }

private:
    NativeInvoker inv_{};
};

class Map {
public:
    static constexpr uint32_t kColorWhite         = 0x41DD2EAFu;  
    static constexpr uint32_t kColorYellow        = 0x96085F9Cu;  
    static constexpr uint32_t kColorRed           = 0x333FC632u;  
    static constexpr uint32_t kBlipStyleDebugPink = 0x9A7FB0BFu;  
    static constexpr uint32_t kBlipStyleNorth     = 0xA41C8E01u;  
    static constexpr uint32_t kBlipCompassNorth   = 0xE6BBF69Du;  
    static constexpr uint32_t kBlipCompassSouth   = 0xD2A0A319u;  
    static constexpr uint32_t kBlipCompassEast    = 0xB1974EAEu;  
    static constexpr uint32_t kBlipCompassWest    = 0x490F931Eu;  

    Map() noexcept = default;
    explicit Map(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Map(vise::Host host) noexcept : inv_(host) {}
    explicit Map(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] bool is_waypoint_active() const noexcept
    {
        return inv_.call<bool>(vise::natives::MAP::IS_WAYPOINT_ACTIVE);
    }

    [[nodiscard]] std::optional<vise::Vec3> get_waypoint_coords() const noexcept
    {
        if (!is_waypoint_active())
            return std::nullopt;
        return inv_.try_call<vise::Vec3>(vise::natives::MAP::_GET_WAYPOINT_COORDS);
    }

    bool set_new_waypoint_at_coord(float x, float y, float z, int32_t p3 = 0) const noexcept
    {
        if (!std::isfinite(x) || !std::isfinite(y) || !std::isfinite(z))
            return false;
        return inv_.invoke_void(vise::natives::HUD::_SET_NEW_WAYPOINT_AT_COORD, x, y, z, p3);
    }

    bool set_new_waypoint_at_coord(vise::Vec3 pos, int32_t p3 = 0) const noexcept
    {
        return set_new_waypoint_at_coord(pos.x, pos.y, pos.z, p3);
    }

    bool set_waypoint_off() const noexcept
    {
        return inv_.invoke_void(vise::natives::MAP::SET_WAYPOINT_OFF);
    }

    bool clear_gps_player_waypoint() const noexcept
    {
        return inv_.invoke_void(vise::natives::MAP::CLEAR_GPS_PLAYER_WAYPOINT);
    }

    bool set_show_minimap_override(bool show) const noexcept
    {
        return inv_.invoke_void(vise::natives::MAP::_SET_SHOW_MINIMAP_OVERRIDE, show);
    }


    [[nodiscard]] int32_t add_blip_for_coords(uint32_t style_hash, vise::Vec3 pos) const noexcept
    {
        if (style_hash == 0u || !is_finite(pos))
            return 0;
        return inv_.call<int32_t>(vise::natives::MAP::BLIP_ADD_FOR_COORDS, style_hash, pos);
    }

    [[nodiscard]] int32_t add_blip_for_coords(std::string_view style_name,
                                              vise::Vec3 pos) const noexcept
    {
        return add_blip_for_coords(joaat32(style_name), pos);
    }

    [[nodiscard]] static int32_t add_blip_for_coords(NativeInvoker inv, uint32_t style_hash,
                                                     vise::Vec3 pos) noexcept
    {
        return Map(inv).add_blip_for_coords(style_hash, pos);
    }

    [[nodiscard]] int32_t add_blip_for_entity(uint32_t style_hash, vise::NativeHandle entity,
                                              int32_t p2 = 0, int32_t p3 = 0,
                                              vise::Vec3 offset = {},
                                              bool p5 = false) const noexcept
    {
        if (style_hash == 0u || !entity.valid() || !is_finite(offset))
            return 0;
        return inv_.call<int32_t>(vise::natives::MAP::BLIP_ADD_FOR_ENTITY,
                                  style_hash, entity, p2, p3, offset, p5);
    }

    [[nodiscard]] int32_t add_blip_for_entity(std::string_view style_name,
                                              vise::NativeHandle entity,
                                              int32_t p2 = 0, int32_t p3 = 0,
                                              vise::Vec3 offset = {},
                                              bool p5 = false) const noexcept
    {
        return add_blip_for_entity(joaat32(style_name), entity, p2, p3, offset, p5);
    }

    [[nodiscard]] static int32_t add_blip_for_entity(NativeInvoker inv, uint32_t style_hash,
                                                     vise::NativeHandle entity,
                                                     int32_t p2 = 0, int32_t p3 = 0,
                                                     vise::Vec3 offset = {},
                                                     bool p5 = false) noexcept
    {
        return Map(inv).add_blip_for_entity(style_hash, entity, p2, p3, offset, p5);
    }

    [[nodiscard]] bool does_blip_exist(int32_t blip) const noexcept
    {
        if (blip == 0)
            return false;
        return inv_.call<bool>(vise::natives::MAP::DOES_BLIP_EXIST, blip);
    }

    [[nodiscard]] static bool does_blip_exist(NativeInvoker inv, int32_t blip) noexcept
    {
        return Map(inv).does_blip_exist(blip);
    }

    bool remove_blip(int32_t& blip) const noexcept
    {
        static_assert(sizeof(int32_t) == 4u, "MAP::REMOVE_BLIP requires a 4-byte int32_t*");
        if (blip == 0)
            return false;
        int32_t local_blip = blip;
        const bool ok = inv_.invoke_void(vise::natives::MAP::REMOVE_BLIP, &local_blip);
        blip = local_blip;
        return ok;
    }

    bool remove_blip(int32_t* blip) const noexcept
    {
        if (blip == nullptr)
            return false;
        return remove_blip(*blip);
    }

    static bool remove_blip(NativeInvoker inv, int32_t& blip) noexcept
    {
        return Map(inv).remove_blip(blip);
    }

    static bool remove_blip(NativeInvoker inv, int32_t* blip) noexcept
    {
        return Map(inv).remove_blip(blip);
    }

    bool set_blip_sprite(int32_t blip, uint32_t sprite_hash,
                         bool update_label = true) const noexcept
    {
        if (blip == 0 || sprite_hash == 0u)
            return false;
        return inv_.invoke_void(vise::natives::MAP::SET_BLIP_SPRITE,
                                blip, sprite_hash, update_label);
    }

    bool set_blip_sprite(int32_t blip, std::string_view sprite_name,
                         bool update_label = true) const noexcept
    {
        return set_blip_sprite(blip, joaat32(sprite_name), update_label);
    }

    static bool set_blip_sprite(NativeInvoker inv, int32_t blip, uint32_t sprite_hash,
                                bool update_label = true) noexcept
    {
        return Map(inv).set_blip_sprite(blip, sprite_hash, update_label);
    }

    bool set_blip_scale(int32_t blip, float scale) const noexcept
    {
        if (blip == 0 || !std::isfinite(scale) || scale <= 0.0f)
            return false;
        return inv_.call<bool>(vise::natives::HUD::SET_BLIP_SCALE, blip, scale);
    }

    static bool set_blip_scale(NativeInvoker inv, int32_t blip, float scale) noexcept
    {
        return Map(inv).set_blip_scale(blip, scale);
    }

private:
    NativeInvoker inv_{};
};

class Streaming {
public:
    Streaming() noexcept = default;
    explicit Streaming(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Streaming(vise::Host host) noexcept : inv_(host) {}
    explicit Streaming(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] bool load_scene_start_sphere(vise::Vec3 pos, float radius,
                                               int32_t flags = 0) const noexcept
    {
        if (!is_finite(pos) || !std::isfinite(radius) || radius <= 0.0f)
            return false;
        return inv_.call<bool>(vise::natives::STREAMING::LOAD_SCENE_START_SPHERE,
                               pos, radius, flags);
    }

    [[nodiscard]] bool is_load_scene_active() const noexcept
    {
        return inv_.call<bool>(vise::natives::STREAMING::IS_LOAD_SCENE_ACTIVE);
    }

    [[nodiscard]] bool is_load_scene_loaded() const noexcept
    {
        return inv_.call<bool>(vise::natives::STREAMING::IS_LOAD_SCENE_LOADED);
    }

    bool load_scene_stop() const noexcept
    {
        return inv_.invoke_void(vise::natives::STREAMING::LOAD_SCENE_STOP);
    }

    [[nodiscard]] bool is_player_switch_in_progress() const noexcept
    {
        return inv_.call<bool>(vise::natives::STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS);
    }

    bool request_collision_at_coord(vise::Vec3 pos) const noexcept
    {
        if (!is_finite(pos))
            return false;
        return inv_.invoke_void(vise::natives::STREAMING::REQUEST_COLLISION_AT_COORD, pos);
    }

    bool set_focus_pos_and_vel(vise::Vec3 pos, vise::Vec3 vel = {}) const noexcept
    {
        if (!is_finite(pos) || !is_finite(vel))
            return false;
        return inv_.invoke_void(vise::natives::STREAMING::SET_FOCUS_POS_AND_VEL, pos, vel);
    }

    bool set_focus_entity(vise::NativeHandle entity) const noexcept
    {
        if (!entity.valid())
            return false;
        return inv_.invoke_void(vise::natives::STREAMING::SET_FOCUS_ENTITY, entity);
    }

    bool clear_focus() const noexcept
    {
        return inv_.invoke_void(vise::natives::STREAMING::CLEAR_FOCUS);
    }

    [[nodiscard]] bool is_focus_set() const noexcept
    {
        return inv_.call<bool>(vise::natives::STREAMING::_IS_FOCUS_SET);
    }

    [[nodiscard]] bool is_model_valid(uint64_t hash64) const noexcept
    {
        return inv_.call<bool>(vise::natives::STREAMING::IS_MODEL_VALID, hash64);
    }

    [[nodiscard]] bool is_model_valid(std::string_view model_name) const noexcept
    {
        return is_model_valid(model_hash64(model_name));
    }

    bool request_model(uint64_t hash64) const noexcept
    {
        return inv_.invoke_void(vise::natives::STREAMING::REQUEST_MODEL, hash64);
    }

    bool request_model(std::string_view model_name) const noexcept
    {
        return request_model(model_hash64(model_name));
    }

    [[nodiscard]] bool has_model_loaded(uint64_t hash64) const noexcept
    {
        return inv_.call<bool>(vise::natives::STREAMING::HAS_MODEL_LOADED, hash64);
    }

    [[nodiscard]] bool has_model_loaded(std::string_view model_name) const noexcept
    {
        return has_model_loaded(model_hash64(model_name));
    }

    bool release_model(uint64_t hash64) const noexcept
    {
        return inv_.invoke_void(vise::natives::STREAMING::SET_MODEL_AS_NO_LONGER_NEEDED, hash64);
    }

    bool release_model(std::string_view model_name) const noexcept
    {
        return release_model(model_hash64(model_name));
    }

private:
    NativeInvoker inv_{};
};

class Inventory {
public:
    static constexpr uint32_t kCurrencyCash  = 0x7C407083u;  
    static constexpr uint32_t kPathsetWallet = 0x96F2DE61u;  
    static constexpr uint32_t kPathsetBank   = 0x545AA73Au;  
    static constexpr uint32_t kPathsetStash  = 0xA1768710u;  

    static constexpr uint32_t kSlotNone = 0xA1212100u;  
    static constexpr uint32_t kSlotTool = 0xC4DE1C03u;  

    static constexpr uint32_t kPrefixProtagonist = 0xC0000000u;  
    static constexpr uint32_t kPrefixMission     = 0xD0000000u;

    static constexpr uint32_t kMinLongarmCarryLimit = Weapon::kMinLongarmCarryLimit;
    static constexpr uint32_t kMaxLongarmCarryLimit = Weapon::kMaxLongarmCarryLimit;

    Inventory() noexcept = default;
    explicit Inventory(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Inventory(vise::Host host) noexcept : inv_(host) {}
    explicit Inventory(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] int32_t get_inventory_id_from_ped(vise::NativeHandle ped) const noexcept
    {
        if (!ped.valid())
            return -1;
        const auto id = inv_.try_call<int32_t>(
            vise::natives::INVENTORY::_INVENTORY_GET_INVENTORY_ID_FROM_PED, ped);
        return id.has_value() ? *id : -1;
    }

    [[nodiscard]] int32_t get_character_inventory_id(int32_t char_index) const noexcept
    {
        const auto id = inv_.try_call<int32_t>(
            vise::natives::INVENTORY::_INVENTORY_GET_CHARACTER_INVENTORY_ID, char_index);
        return id.has_value() ? *id : -1;
    }

    [[nodiscard]] int64_t get_item_quantity_in_pathset(int32_t inventory_id,
                                                       uint32_t item_hash,
                                                       uint32_t pathset_hash) const noexcept
    {
        if (inventory_id == 0 || inventory_id == -1 || item_hash == 0u || pathset_hash == 0u)
            return 0;
        return inv_.call<int64_t>(
            vise::natives::INVENTORY::_INVENTORY_GET_ITEM_QUANTITY_IN_PATHSET,
            inventory_id, item_hash, pathset_hash);
    }

    [[nodiscard]] static int64_t get_item_quantity_in_pathset(NativeInvoker inv,
                                                              int32_t inventory_id,
                                                              uint32_t item_hash,
                                                              uint32_t pathset_hash) noexcept
    {
        return Inventory(inv).get_item_quantity_in_pathset(inventory_id, item_hash, pathset_hash);
    }

    [[nodiscard]] int64_t get_wallet_cash(int32_t inventory_id) const noexcept
    {
        return get_item_quantity_in_pathset(inventory_id, kCurrencyCash, kPathsetWallet);
    }

    [[nodiscard]] int64_t get_bank_cash(int32_t inventory_id) const noexcept
    {
        return get_item_quantity_in_pathset(inventory_id, kCurrencyCash, kPathsetBank);
    }

    [[nodiscard]] int64_t get_stash_cash(int32_t inventory_id) const noexcept
    {
        return get_item_quantity_in_pathset(inventory_id, kCurrencyCash, kPathsetStash);
    }

    bool set_longarm_carry_limit(int32_t inventory_id, int32_t limit) const noexcept
    {
        return Weapon(inv_).set_longarm_carry_limit(inventory_id, limit);
    }

    bool reset_longarm_carry_limit(int32_t inventory_id) const noexcept
    {
        return Weapon(inv_).reset_longarm_carry_limit(inventory_id);
    }

private:
    NativeInvoker inv_{};
};

class Clock {
public:
    static constexpr int32_t kDefaultMsPerGameMinute = World::kDefaultMsPerGameMinute;

    using Time = World::ClockTime;

    Clock() noexcept = default;
    explicit Clock(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Clock(vise::Host host) noexcept : inv_(host) {}
    explicit Clock(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] int32_t hours() const noexcept
    {
        return inv_.call<int32_t>(vise::natives::CLOCK::GET_CLOCK_HOURS);
    }

    [[nodiscard]] int32_t minutes() const noexcept
    {
        return inv_.call<int32_t>(vise::natives::CLOCK::GET_CLOCK_MINUTES);
    }

    [[nodiscard]] int32_t seconds() const noexcept
    {
        return inv_.call<int32_t>(vise::natives::CLOCK::GET_CLOCK_SECONDS);
    }

    [[nodiscard]] Time time() const noexcept
    {
        return {hours(), minutes(), seconds()};
    }

    bool set_time(int32_t h, int32_t m, int32_t s = 0,
                  bool skip_time_event = false) const noexcept
    {
        return inv_.invoke_void(vise::natives::CLOCK::SET_CLOCK_TIME, h, m, s, skip_time_event);
    }

    bool set_clock_time(int32_t h, int32_t m, int32_t s = 0,
                        bool skip_time_event = false) const noexcept
    {
        return set_time(h, m, s, skip_time_event);
    }

    bool advance_to(int32_t h, int32_t m, int32_t s = 0) const noexcept
    {
        return inv_.invoke_void(vise::natives::CLOCK::ADVANCE_CLOCK_TIME_TO, h, m, s);
    }

    bool add_time(int32_t h, int32_t m, int32_t s = 0) const noexcept
    {
        return inv_.invoke_void(vise::natives::CLOCK::ADD_TO_CLOCK_TIME, h, m, s);
    }

    bool pause(bool paused) const noexcept
    {
        return inv_.invoke_void(vise::natives::CLOCK::PAUSE_CLOCK, paused);
    }

    [[nodiscard]] bool is_paused() const noexcept
    {
        return inv_.call<bool>(vise::natives::CLOCK::_IS_CLOCK_PAUSED);
    }

    [[nodiscard]] bool is_night_time() const noexcept
    {
        return inv_.call<bool>(vise::natives::CLOCK::_IS_NIGHT_TIME);
    }

    [[nodiscard]] int32_t ms_per_game_minute() const noexcept
    {
        return inv_.call<int32_t>(vise::natives::CLOCK::GET_MILLISECONDS_PER_GAME_MINUTE);
    }

    bool set_ms_per_game_minute(uint32_t ms) const noexcept
    {
        return inv_.invoke_void(vise::natives::CLOCK::_SET_MILLISECONDS_PER_GAME_MINUTE, ms);
    }

    bool reset_ms_per_game_minute() const noexcept
    {
        return inv_.invoke_void(vise::natives::CLOCK::_RESET_MILLISECONDS_PER_GAME_MINUTE);
    }

    [[nodiscard]] float sky_time_of_day() const noexcept
    {
        return inv_.call<float>(vise::natives::CLOCK::_GET_SKY_TIME_OF_DAY);
    }

    [[nodiscard]] float sunrise_time() const noexcept
    {
        return inv_.call<float>(vise::natives::CLOCK::_GET_SUNRISE_TIME);
    }

    [[nodiscard]] float sunset_time() const noexcept
    {
        return inv_.call<float>(vise::natives::CLOCK::_GET_SUNSET_TIME);
    }

private:
    NativeInvoker inv_{};
};

class Water {
public:
    static constexpr int32_t kBeaufortAuto      = -1;
    static constexpr int32_t kBeaufortMin       = -1;
    static constexpr int32_t kBeaufortCalm      = 0;
    static constexpr int32_t kBeaufortHurricane = 12;
    static constexpr int32_t kBeaufortMax       = 12;
    static constexpr float kDefaultCalmedWaveScaler  = 1.0f;
    static constexpr float kDefaultWaterHeightOffset = 0.0f;

    Water() noexcept = default;
    explicit Water(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Water(vise::Host host) noexcept : inv_(host) {}
    explicit Water(const vise_host_api_v1* host) noexcept : inv_(host) {}

    bool override_ocean_beaufort_scale(int32_t scale, bool immediate = false) const noexcept
    {
        const int32_t clamped = detail::clamp_i32(scale, kBeaufortMin, kBeaufortMax);
        return inv_.invoke_void(vise::natives::WATER::_OVERRIDE_OCEAN_BEAUFORT_SCALE,
                                clamped, immediate);
    }

    static bool override_ocean_beaufort_scale(NativeInvoker inv, int32_t scale,
                                              bool immediate = false) noexcept
    {
        return Water(inv).override_ocean_beaufort_scale(scale, immediate);
    }

    bool clear_ocean_beaufort_override(bool immediate = false) const noexcept
    {
        return override_ocean_beaufort_scale(kBeaufortAuto, immediate);
    }

    bool set_global_water_height_offset(float offset) const noexcept
    {
        if (!std::isfinite(offset))
            return false;
        return inv_.invoke_void(vise::natives::WATER::_SET_GLOBAL_WATER_HEIGHT_OFFSET, offset);
    }

    static bool set_global_water_height_offset(NativeInvoker inv, float offset) noexcept
    {
        return Water(inv).set_global_water_height_offset(offset);
    }

    bool reset_global_water_height_offset() const noexcept
    {
        return set_global_water_height_offset(kDefaultWaterHeightOffset);
    }

    bool set_calmed_wave_height_scaler(float scaler) const noexcept
    {
        if (!std::isfinite(scaler) || scaler <= 0.0f)
            return false;
        return inv_.invoke_void(vise::natives::WATER::SET_CALMED_WAVE_HEIGHT_SCALER, scaler);
    }

    static bool set_calmed_wave_height_scaler(NativeInvoker inv, float scaler) noexcept
    {
        return Water(inv).set_calmed_wave_height_scaler(scaler);
    }

    bool reset_calmed_wave_height_scaler() const noexcept
    {
        return set_calmed_wave_height_scaler(kDefaultCalmedWaveScaler);
    }

    [[nodiscard]] std::optional<float> get_water_height(vise::Vec3 pos) const noexcept
    {
        if (!is_finite(pos))
            return std::nullopt;
        float height = 0.0f;
        const auto ok = inv_.try_call<bool>(vise::natives::WATER::GET_WATER_HEIGHT, pos, &height);
        if (!ok.has_value() || !*ok)
            return std::nullopt;
        return height;
    }

    [[nodiscard]] static std::optional<float> get_water_height(NativeInvoker inv,
                                                               vise::Vec3 pos) noexcept
    {
        return Water(inv).get_water_height(pos);
    }

    [[nodiscard]] std::optional<float> get_water_height_no_waves(vise::Vec3 pos) const noexcept
    {
        if (!is_finite(pos))
            return std::nullopt;
        float height = 0.0f;
        const auto ok = inv_.try_call<bool>(vise::natives::WATER::GET_WATER_HEIGHT_NO_WAVES,
                                            pos, &height);
        if (!ok.has_value() || !*ok)
            return std::nullopt;
        return height;
    }

    [[nodiscard]] static std::optional<float> get_water_height_no_waves(NativeInvoker inv,
                                                                        vise::Vec3 pos) noexcept
    {
        return Water(inv).get_water_height_no_waves(pos);
    }

    bool reset_water_grid_centre() const noexcept
    {
        return inv_.invoke_void(vise::natives::WATER::_RESET_WATER_GRID_CENTRE);
    }

    bool clear_water_effect_areas() const noexcept
    {
        return inv_.invoke_void(vise::natives::WATER::_CLEAR_WATER_EFFECT_AREAS);
    }

private:
    NativeInvoker inv_{};
};

class Population {
public:
    static constexpr float kDefaultDensityMultiplier = 1.0f;
    static constexpr float kDefaultChaosMultiplier   = 3.0f;
    static constexpr float kMaxScenarioPedDensity    = 1.0f;

    Population() noexcept = default;
    explicit Population(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Population(vise::Host host) noexcept : inv_(host) {}
    explicit Population(const vise_host_api_v1* host) noexcept : inv_(host) {}

    bool set_vehicle_density_cap(float cap) const noexcept
    {
        if (!std::isfinite(cap) || cap < 0.0f)
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::_SET_VEHICLE_DENSITY_MULTIPLIER_CAP, cap);
    }

    static bool set_vehicle_density_cap(NativeInvoker inv, float cap) noexcept
    {
        return Population(inv).set_vehicle_density_cap(cap);
    }

    bool set_vehicle_density_this_frame(float mult) const noexcept
    {
        if (!std::isfinite(mult) || mult < 0.0f)
            return false;
        return inv_.invoke_void(vise::natives::VEHICLE::SET_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME,
                                mult);
    }

    static bool set_vehicle_density_this_frame(NativeInvoker inv, float mult) noexcept
    {
        return Population(inv).set_vehicle_density_this_frame(mult);
    }

    bool set_random_vehicle_density_this_frame(float mult) const noexcept
    {
        if (!std::isfinite(mult) || mult < 0.0f)
            return false;
        return inv_.invoke_void(
            vise::natives::VEHICLE::SET_RANDOM_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME, mult);
    }

    static bool set_random_vehicle_density_this_frame(NativeInvoker inv, float mult) noexcept
    {
        return Population(inv).set_random_vehicle_density_this_frame(mult);
    }

    bool set_parked_vehicle_density_this_frame(float mult) const noexcept
    {
        if (!std::isfinite(mult) || mult < 0.0f)
            return false;
        return inv_.invoke_void(
            vise::natives::VEHICLE::SET_PARKED_VEHICLE_DENSITY_MULTIPLIER_THIS_FRAME, mult);
    }

    static bool set_parked_vehicle_density_this_frame(NativeInvoker inv, float mult) noexcept
    {
        return Population(inv).set_parked_vehicle_density_this_frame(mult);
    }

    bool set_vehicle_density_on_roads_this_frame(float mult) const noexcept
    {
        if (!std::isfinite(mult) || mult < 0.0f)
            return false;
        return inv_.invoke_void(
            vise::natives::VEHICLE::_SET_VEHICLE_DENSITY_MULTIPLIER_ON_ROADS_THIS_FRAME, mult);
    }

    bool set_ped_density_this_frame(float mult) const noexcept
    {
        if (!std::isfinite(mult) || mult < 0.0f)
            return false;
        return inv_.invoke_void(vise::natives::PED::SET_PED_DENSITY_MULTIPLIER_THIS_FRAME, mult);
    }

    static bool set_ped_density_this_frame(NativeInvoker inv, float mult) noexcept
    {
        return Population(inv).set_ped_density_this_frame(mult);
    }

    bool set_scenario_ped_density_this_frame(float mult) const noexcept
    {
        if (!std::isfinite(mult))
            return false;
        const float clamped = detail::clamp_f32(mult, 0.0f, kMaxScenarioPedDensity);
        return inv_.invoke_void(
            vise::natives::PED::SET_SCENARIO_PED_DENSITY_MULTIPLIER_THIS_FRAME, clamped);
    }

    static bool set_scenario_ped_density_this_frame(NativeInvoker inv, float mult) noexcept
    {
        return Population(inv).set_scenario_ped_density_this_frame(mult);
    }

    bool set_wandering_ped_density_this_frame(float mult) const noexcept
    {
        if (!std::isfinite(mult))
            return false;
        const float clamped = detail::clamp_f32(mult, 0.0f, kMaxScenarioPedDensity);
        return inv_.invoke_void(
            vise::natives::PED::_SET_WANDERING_PED_DENSITY_MULTIPLIER_THIS_FRAME, clamped);
    }

    bool clear_ambient_vehicle_population() const noexcept
    {
        return inv_.invoke_void(vise::natives::VEHICLE::_CLEAR_AMBIENT_VEHICLE_POPULATION);
    }

    bool clear_all_ped_population(bool clear_scenarios = true, bool p1 = true,
                                  bool p2 = true) const noexcept
    {
        return inv_.invoke_void(vise::natives::PED::_CLEAR_ALL_PED_POPULATION,
                                clear_scenarios, p1, p2);
    }

    bool instantly_fill_vehicle_population() const noexcept
    {
        return inv_.invoke_void(vise::natives::VEHICLE::INSTANTLY_FILL_VEHICLE_POPULATION);
    }

    bool instantly_fill_ped_population() const noexcept
    {
        return inv_.invoke_void(vise::natives::PED::INSTANTLY_FILL_PED_POPULATION);
    }

    bool apply_ghost_town_this_frame() const noexcept
    {
        bool ok = set_vehicle_density_this_frame(0.0f);
        ok = set_vehicle_density_on_roads_this_frame(0.0f) && ok;
        ok = set_ped_density_this_frame(0.0f) && ok;
        ok = set_scenario_ped_density_this_frame(0.0f) && ok;
        ok = set_wandering_ped_density_this_frame(0.0f) && ok;
        return ok;
    }

    static bool apply_ghost_town_this_frame(NativeInvoker inv) noexcept
    {
        return Population(inv).apply_ghost_town_this_frame();
    }

    bool apply_chaos_traffic_this_frame(float mult = kDefaultChaosMultiplier) const noexcept
    {
        if (!std::isfinite(mult) || mult < 0.0f)
            return false;
        bool ok = set_vehicle_density_cap(mult);
        ok = set_vehicle_density_this_frame(mult) && ok;
        ok = set_vehicle_density_on_roads_this_frame(mult) && ok;
        ok = set_ped_density_this_frame(mult) && ok;
        return ok;
    }

    static bool apply_chaos_traffic_this_frame(NativeInvoker inv,
                                               float mult = kDefaultChaosMultiplier) noexcept
    {
        return Population(inv).apply_chaos_traffic_this_frame(mult);
    }

    bool clear_area(vise::Vec3 pos, float radius, uint64_t clear_flags_mask = 0u) const noexcept
    {
        if (!is_finite(pos) || !std::isfinite(radius) || radius <= 0.0f)
            return false;
        return inv_.invoke_void(vise::natives::MISC::CLEAR_AREA, pos, radius, clear_flags_mask);
    }

    static bool clear_area(NativeInvoker inv, vise::Vec3 pos, float radius,
                           uint64_t clear_flags_mask = 0u) noexcept
    {
        return Population(inv).clear_area(pos, radius, clear_flags_mask);
    }

private:
    NativeInvoker inv_{};
};

class Pathfind {
public:
    struct VehicleNode {
        vise::Vec3 pos{};
        float heading_rad = 0.0f;

        [[nodiscard]] constexpr float heading_deg() const noexcept
        {
            return rad_to_deg(heading_rad);
        }
    };

    struct SpawnNode {
        vise::Vec3 pos{};
        float heading_deg = 0.0f;

        [[nodiscard]] constexpr float heading_rad() const noexcept
        {
            return deg_to_rad(heading_deg);
        }
    };

    struct StreetInfo {
        uint32_t street_hash = 0u;
        uint32_t crossing_hash = 0u;
    };

    struct RandomNode {
        vise::Vec3 pos{};
        int32_t node_id = 0;
    };

    Pathfind() noexcept = default;
    explicit Pathfind(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Pathfind(vise::Host host) noexcept : inv_(host) {}
    explicit Pathfind(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] std::optional<VehicleNode> closest_vehicle_node(vise::Vec3 pos,
                                                                  int32_t node_flags = 1) const noexcept
    {
        if (!is_finite(pos))
            return std::nullopt;
        alignas(16) AlignedVec3 out_pos{};
        float heading_rad = 0.0f;
        const auto ok = inv_.try_call<bool>(
            vise::natives::PATH::GET_CLOSEST_VEHICLE_NODE_WITH_HEADING,
            pos, &out_pos, &heading_rad, node_flags);
        if (!ok.has_value() || !*ok)
            return std::nullopt;
        return VehicleNode{out_pos.to_vec3(), heading_rad};
    }

    [[nodiscard]] static std::optional<VehicleNode> closest_vehicle_node(
        NativeInvoker inv, vise::Vec3 pos, int32_t node_flags = 1) noexcept
    {
        return Pathfind(inv).closest_vehicle_node(pos, node_flags);
    }

    [[nodiscard]] std::optional<vise::Vec3> safe_ped_coord(vise::Vec3 pos, bool on_ground = true,
                                                           int32_t flags = 0) const noexcept
    {
        if (!is_finite(pos))
            return std::nullopt;
        alignas(16) AlignedVec3 out_pos{};
        const auto ok = inv_.try_call<bool>(
            vise::natives::PATH::GET_SAFE_COORD_FOR_PED, pos, on_ground, &out_pos, flags);
        if (!ok.has_value() || !*ok)
            return std::nullopt;
        return out_pos.to_vec3();
    }

    [[nodiscard]] static std::optional<vise::Vec3> safe_ped_coord(
        NativeInvoker inv, vise::Vec3 pos, bool on_ground = true, int32_t flags = 0) noexcept
    {
        return Pathfind(inv).safe_ped_coord(pos, on_ground, flags);
    }

    [[nodiscard]] std::optional<StreetInfo> street_name_at(vise::Vec3 pos) const noexcept
    {
        if (!is_finite(pos))
            return std::nullopt;
        uint32_t street_hash = 0u;
        uint32_t crossing_hash = 0u;
        if (!inv_.invoke_void(vise::natives::PATH::GET_STREET_NAME_AT_COORD,
                              pos, &street_hash, &crossing_hash)) {
            return std::nullopt;
        }
        return StreetInfo{street_hash, crossing_hash};
    }

    [[nodiscard]] bool is_vehicle_node_id_valid(int32_t node_id) const noexcept
    {
        return inv_.call<bool>(vise::natives::PATH::IS_VEHICLE_NODE_ID_VALID, node_id);
    }

    [[nodiscard]] std::optional<vise::Vec3> vehicle_node_position(int32_t node_id) const noexcept
    {
        if ((static_cast<uint32_t>(node_id) & 0xFFFFu) == 0xFFFFu)
            return std::nullopt;
        alignas(16) AlignedVec3 out_pos{};
        if (!inv_.invoke_void(vise::natives::PATH::GET_VEHICLE_NODE_POSITION, node_id, &out_pos))
            return std::nullopt;
        return out_pos.to_vec3();
    }

    [[nodiscard]] std::optional<SpawnNode> spawn_coords_for_vehicle_node(
        int32_t node_id, vise::Vec3 towards_pos) const noexcept
    {
        if (node_id == 0 || (static_cast<uint32_t>(node_id) & 0xFFFFu) == 0xFFFFu ||
            !is_finite(towards_pos)) {
            return std::nullopt;
        }
        alignas(16) AlignedVec3 out_pos{};
        float heading_deg = 0.0f;
        if (!inv_.invoke_void(vise::natives::PATH::GET_SPAWN_COORDS_FOR_VEHICLE_NODE,
                              node_id, towards_pos, &out_pos, &heading_deg)) {
            return std::nullopt;
        }
        return SpawnNode{out_pos.to_vec3(), heading_deg};
    }

    [[nodiscard]] std::optional<RandomNode> random_vehicle_node(
        vise::Vec3 center, float radius, bool avoid_dead_ends = true) const noexcept
    {
        if (!is_finite(center) || !std::isfinite(radius) || radius <= 0.0f)
            return std::nullopt;
        alignas(16) AlignedVec3 out_pos{};
        int32_t node_id = 0;
        const auto ok = inv_.try_call<bool>(
            vise::natives::PATH::GET_RANDOM_VEHICLE_NODE,
            center, radius, uint64_t{0u}, avoid_dead_ends, uint64_t{0u}, &out_pos, &node_id);
        if (!ok.has_value() || !*ok)
            return std::nullopt;
        return RandomNode{out_pos.to_vec3(), node_id};
    }

    [[nodiscard]] std::optional<float> road_node_speed_limit(int32_t node_id,
                                                             bool in_mph = false) const noexcept
    {
        const auto speed = inv_.try_call<float>(
            vise::natives::PATH::_GET_ROAD_NODE_SPEED_LIMIT, node_id, in_mph);
        if (!speed.has_value() || *speed < 0.0f)
            return std::nullopt;
        return *speed;
    }

    [[nodiscard]] bool is_point_on_road(vise::Vec3 pos) const noexcept
    {
        if (!is_finite(pos))
            return false;
        return inv_.call<bool>(vise::natives::PATH::IS_POINT_ON_ROAD, pos);
    }

    [[nodiscard]] bool is_point_near_road(vise::Vec3 pos, bool p1 = false) const noexcept
    {
        if (!is_finite(pos))
            return false;
        return inv_.call<bool>(vise::natives::PATH::_IS_POINT_NEAR_ROAD, pos, p1);
    }

    [[nodiscard]] bool is_road_node_region_loaded(float x, float y) const noexcept
    {
        if (!std::isfinite(x) || !std::isfinite(y))
            return false;
        const uint64_t packed_xy =
            static_cast<uint64_t>(std::bit_cast<uint32_t>(x)) |
            (static_cast<uint64_t>(std::bit_cast<uint32_t>(y)) << 32u);
        return inv_.call<bool>(vise::natives::PATH::_IS_ROAD_NODE_REGION_LOADED, packed_xy);
    }

    [[nodiscard]] float approx_height_for_point(float x, float y) const noexcept
    {
        if (!std::isfinite(x) || !std::isfinite(y))
            return 0.0f;
        return inv_.call<float>(vise::natives::PATH::GET_APPROX_HEIGHT_FOR_POINT, x, y);
    }

    [[nodiscard]] float approx_floor_for_point(float x, float y) const noexcept
    {
        if (!std::isfinite(x) || !std::isfinite(y))
            return 0.0f;
        return inv_.call<float>(vise::natives::PATH::GET_APPROX_FLOOR_FOR_POINT, x, y);
    }

    [[nodiscard]] std::optional<vise::Vec3> closest_navmesh_point(
        vise::Vec3 pos, float radius = 25.0f, int32_t flags = 0) const noexcept
    {
        if (!is_finite(pos) || !std::isfinite(radius) || radius <= 0.0f)
            return std::nullopt;
        const auto pt = inv_.try_call<vise::Vec3>(
            vise::natives::PATH::_FIND_CLOSEST_NAVMESH_POINT, pos, radius, flags);
        if (!pt.has_value() || (pt->x == 0.0f && pt->y == 0.0f && pt->z == 0.0f))
            return std::nullopt;
        return *pt;
    }

    [[nodiscard]] bool is_navmesh_loaded_in_area(vise::Vec3 min_pos,
                                                 vise::Vec3 max_pos) const noexcept
    {
        if (!is_finite(min_pos) || !is_finite(max_pos))
            return false;
        return inv_.call<bool>(vise::natives::PATH::IS_NAVMESH_LOADED_IN_AREA, min_pos, max_pos);
    }

    [[nodiscard]] bool are_all_navmesh_regions_loaded() const noexcept
    {
        return inv_.call<bool>(vise::natives::PATH::ARE_ALL_NAVMESH_REGIONS_LOADED);
    }

private:
    NativeInvoker inv_{};
};

class Zones {
public:
    static constexpr uint32_t kZoneWorld  = 0x9099ABE4u;  
    static constexpr uint32_t kWaterOcean = 0x7E8E05BFu;  
    static constexpr uint32_t kWaterRiver = 0xBA8B3109u;  
    static constexpr uint32_t kWaterPool  = 0xDA956BABu;  

    static constexpr std::size_t kMaxZoneQueryResults = 16u;

    struct alignas(32) LocationZoneDisplayInfo {
        uint8_t bytes[32]{};
    };

    static_assert(sizeof(LocationZoneDisplayInfo) == 32u,
                  "LocationZoneDisplayInfo must be 32 bytes for vmovdqu ymm0");

    Zones() noexcept = default;
    explicit Zones(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Zones(vise::Host host) noexcept : inv_(host) {}
    explicit Zones(const vise_host_api_v1* host) noexcept : inv_(host) {}

    bool get_all_zones_of_type_at_coord(vise::Vec3 pos, uint32_t zone_type_hash,
                                        uint64_t* out_script_array) const noexcept
    {
        if (!is_finite(pos) || zone_type_hash == 0u || out_script_array == nullptr)
            return false;
        return inv_.invoke_void(vise::natives::MAP::_GET_ALL_ZONES_OF_TYPE_AT_COORD,
                                pos, zone_type_hash, out_script_array);
    }

    [[nodiscard]] std::optional<uint32_t> zone_name_at(
        vise::Vec3 pos, uint32_t zone_type_hash = kZoneWorld) const noexcept
    {
        if (!is_finite(pos) || zone_type_hash == 0u)
            return std::nullopt;
        uint64_t script_array[kMaxZoneQueryResults + 1u]{};
        script_array[0] = static_cast<uint64_t>(kMaxZoneQueryResults);
        if (!get_all_zones_of_type_at_coord(pos, zone_type_hash, script_array))
            return std::nullopt;
        const uint32_t first_hash = static_cast<uint32_t>(script_array[1] & 0xFFFFFFFFULL);
        if (first_hash == 0u)
            return std::nullopt;
        return first_hash;
    }

    [[nodiscard]] static std::optional<uint32_t> zone_name_at(
        NativeInvoker inv, vise::Vec3 pos, uint32_t zone_type_hash = kZoneWorld) noexcept
    {
        return Zones(inv).zone_name_at(pos, zone_type_hash);
    }

    bool set_current_map_zone(uint32_t zone_hash) const noexcept
    {
        if (zone_hash == 0u)
            return false;
        return inv_.invoke_void(vise::natives::MAP::_SET_CURRENT_MAP_ZONE, zone_hash);
    }

    bool set_current_map_zone(std::string_view zone_name) const noexcept
    {
        return set_current_map_zone(joaat32(zone_name));
    }

    bool reset_minimap_current_zone() const noexcept
    {
        return inv_.invoke_void(vise::natives::MAP::_RESET_MINIMAP_CURRENT_ZONE);
    }

    bool set_pausemap_zone_override_active(bool active) const noexcept
    {
        return inv_.invoke_void(vise::natives::MAP::_SET_PAUSEMAP_ZONE_OVERRIDE_ACTIVE, active);
    }

    [[nodiscard]] std::optional<uint8_t> try_get_location_zone_category(
        uint32_t zone_hash) const noexcept
    {
        if (zone_hash == 0u)
            return std::nullopt;
        uint8_t category = 0u;
        const auto ok = inv_.try_call<bool>(
            vise::natives::MISC::_TRY_GET_LOCATION_ZONE_CATEGORY, zone_hash, &category);
        if (!ok.has_value() || !*ok)
            return std::nullopt;
        return category;
    }

    [[nodiscard]] std::optional<uint8_t> try_get_location_zone_flags(
        uint32_t zone_hash) const noexcept
    {
        if (zone_hash == 0u)
            return std::nullopt;
        uint8_t flags = 0u;
        const auto ok = inv_.try_call<bool>(
            vise::natives::MISC::_TRY_GET_LOCATION_ZONE_FLAGS, zone_hash, &flags);
        if (!ok.has_value() || !*ok)
            return std::nullopt;
        return static_cast<uint8_t>(flags & 0x3Fu);
    }

    [[nodiscard]] std::optional<LocationZoneDisplayInfo> try_get_location_zone_display_info(
        uint32_t zone_hash, uint8_t sub_variant_index = 0u) const noexcept
    {
        if (zone_hash == 0u)
            return std::nullopt;
        LocationZoneDisplayInfo info{};
        const auto ok = inv_.try_call<bool>(
            vise::natives::MISC::_TRY_GET_LOCATION_ZONE_DISPLAY_INFO,
            zone_hash, sub_variant_index, &info);
        if (!ok.has_value() || !*ok)
            return std::nullopt;
        return info;
    }

private:
    NativeInvoker inv_{};
};

enum class DispatchType : int32_t {
    Invalid = 0, PoliceAutomobile = 1, PoliceHelicopter = 2, FireDepartment = 3,
    SwatAutomobile = 4, AmbulanceDepartment = 5, PoliceRiders = 6,
    PoliceRoadBlock = 7, SwatHelicopter = 8, PoliceBoat = 9,
    OnFoot = 10, PoliceDogs = 11, Unknown12 = 12, PolicePlane = 13,
};

class Law {
public:
    using DispatchType = vise::game::DispatchType;
    static constexpr int32_t kMinDispatchType = 0;
    static constexpr int32_t kMaxDispatchType = 13;
    static constexpr int32_t kMaxCrimeSeverityExclusive = 9;

    [[nodiscard]] static constexpr bool is_valid_dispatch_type(int32_t v) noexcept { return v >= kMinDispatchType && v <= kMaxDispatchType; }
    [[nodiscard]] static constexpr bool is_valid_dispatch_type(DispatchType v) noexcept { return is_valid_dispatch_type(static_cast<int32_t>(v)); }

    Law() noexcept = default;
    explicit Law(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Law(vise::Host host) noexcept : inv_(host) {}
    explicit Law(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] int32_t wanted_score(vise::NativeHandle ped) const noexcept
    { return ped.valid() ? inv_.call<int32_t>(vise::natives::LAW::GET_WANTED_SCORE, ped) : -1; }
    [[nodiscard]] uint32_t num_law_pursuers(vise::NativeHandle ped) const noexcept
    { return ped.valid() ? inv_.call<uint32_t>(vise::natives::LAW::_GET_NUM_LAW_PURSUERS, ped) : 0u; }
    [[nodiscard]] int32_t wanted_incident_for_ped(vise::NativeHandle ped, int32_t slot = 0, bool inc_inactive = false) const noexcept
    { return (ped.valid() && slot >= 0) ? inv_.call<int32_t>(vise::natives::LAW::_GET_WANTED_INCIDENT_FOR_PED, ped, slot, inc_inactive) : -1; }
    [[nodiscard]] int32_t evasion_state_for_ped(vise::NativeHandle ped, int32_t slot = 0, bool inc_inactive = false) const noexcept
    { return (ped.valid() && slot >= 0) ? inv_.call<int32_t>(vise::natives::LAW::_GET_EVASION_STATE_FOR_PED, ped, slot, inc_inactive) : -1; }
    [[nodiscard]] int32_t threat_state_of_ped(vise::NativeHandle ped) const noexcept
    { return ped.valid() ? inv_.call<int32_t>(vise::natives::LAW::_GET_THREAT_STATE_OF_PED, ped) : 0; }
    [[nodiscard]] float time_since_last_seen_by_law(vise::NativeHandle ped, int32_t slot = 0, bool inc_inactive = false) const noexcept
    { return (ped.valid() && slot >= 0) ? inv_.call<float>(vise::natives::LAW::_GET_TIME_SINCE_LAST_SEEN_BY_LAW, ped, slot, inc_inactive) : -1.0f; }
    [[nodiscard]] bool are_witnesses_active(vise::NativeHandle ped) const noexcept
    { return ped.valid() && inv_.call<bool>(vise::natives::LAW::ARE_WITNESSES_ACTIVE, ped); }
    [[nodiscard]] bool is_law_incident_active(vise::NativeHandle ped, int32_t slot = 0, bool inc_inactive = false) const noexcept
    { return (ped.valid() && slot >= 0) && inv_.call<bool>(vise::natives::LAW::IS_LAW_INCIDENT_ACTIVE, ped, slot, inc_inactive); }

    bool set_dispatch_cops_for_incident(int32_t incident_id, bool enable) const noexcept
    { return incident_id >= 0 && inv_.invoke_void(vise::natives::PLAYER::SET_DISPATCH_COPS_FOR_PLAYER, incident_id, enable); }
    bool set_wanted_suppressed(bool suppressed) const noexcept
    { return inv_.invoke_void(vise::natives::LAW::_SET_WANTED_SUPPRESSED, suppressed); }
    bool set_wanted_level_difficulty(vise::NativeHandle ped, float difficulty) const noexcept
    {
        if (!ped.valid() || !std::isfinite(difficulty) || difficulty < 0.0f || difficulty > 1.0f) return false;
        return inv_.invoke_void(vise::natives::LAW::_SET_WANTED_LEVEL_DIFFICULTY_FOR_PED, ped, difficulty);
    }
    bool suppress_crime_this_frame(vise::NativeHandle ped, uint32_t crime_hash, int32_t max_sev, int32_t min_sev = 0, int32_t flags = 0) const noexcept
    {
        if (!ped.valid() || max_sev < 0 || max_sev >= kMaxCrimeSeverityExclusive || min_sev < 0 || min_sev > max_sev) return false;
        return inv_.invoke_void(vise::natives::LAW::SUPPRESS_CRIME_THIS_FRAME, ped, crime_hash, max_sev, min_sev, flags);
    }
    [[nodiscard]] int32_t num_crimes_suppressed(vise::NativeHandle ped, uint32_t crime_hash = 0u) const noexcept
    { return ped.valid() ? inv_.call<int32_t>(vise::natives::LAW::NUM_CRIMES_SUPPRESSED, ped, crime_hash) : 0; }

    bool set_all_law_ignore_ped(vise::NativeHandle ped, bool v) const noexcept { return ped.valid() && inv_.invoke_void(vise::natives::LAW::_SET_ALL_LAW_IGNORE_PED, ped, v); }
    bool set_all_police_ignore_ped(vise::NativeHandle ped, bool v) const noexcept { return ped.valid() && inv_.invoke_void(vise::natives::LAW::_SET_ALL_POLICE_IGNORE_PED, ped, v); }
    bool set_ambient_law_ignore_ped(vise::NativeHandle ped, bool v) const noexcept { return ped.valid() && inv_.invoke_void(vise::natives::LAW::_SET_AMBIENT_LAW_IGNORE_PED, ped, v); }
    bool set_law_ignore_ped(vise::NativeHandle ped, bool v) const noexcept { return ped.valid() && inv_.invoke_void(vise::natives::LAW::_SET_LAW_IGNORE_PED, ped, v); }
    bool set_force_law_ignore_ped(vise::NativeHandle ped, bool v) const noexcept { return ped.valid() && inv_.invoke_void(vise::natives::LAW::_SET_FORCE_LAW_IGNORE_PED, ped, v); }
    bool set_can_law_arrest_ped(vise::NativeHandle ped, bool v) const noexcept { return ped.valid() && inv_.invoke_void(vise::natives::LAW::_SET_CAN_LAW_ARREST_PED, ped, v); }
    bool set_all_peds_ignore_ped_crimes(vise::NativeHandle ped, bool v) const noexcept { return ped.valid() && inv_.invoke_void(vise::natives::LAW::_SET_ALL_PEDS_IGNORE_PED_CRIMES, ped, v); }
    bool suppress_witnesses_for_ped(vise::NativeHandle ped, bool v) const noexcept { return ped.valid() && inv_.invoke_void(vise::natives::LAW::_SUPPRESS_WITNESSES_FOR_PED, ped, v); }
    bool suppress_witness_reports_for_ped(vise::NativeHandle ped, bool v) const noexcept { return ped.valid() && inv_.invoke_void(vise::natives::LAW::_SUPPRESS_WITNESS_REPORTS_FOR_PED, ped, v); }
    bool suppress_law_detection_for_ped(vise::NativeHandle ped, bool v) const noexcept { return ped.valid() && inv_.invoke_void(vise::natives::LAW::_SUPPRESS_LAW_DETECTION_FOR_PED, ped, v); }
    bool suppress_law_reactions_to_ped(vise::NativeHandle ped, bool v) const noexcept { return ped.valid() && inv_.invoke_void(vise::natives::LAW::_SUPPRESS_LAW_REACTIONS_TO_PED, ped, v); }

    bool request_police_spawn_at_coords(vise::Vec3 spawn_pos, vise::Vec3 target_pos, DispatchType dispatch_type,
                                        vise::NativeHandle target_ped, int32_t incident_slot = 0, bool flag = false) const noexcept
    {
        if (!is_finite(spawn_pos) || !is_finite(target_pos) || !is_valid_dispatch_type(dispatch_type) ||
            dispatch_type == DispatchType::Invalid || !target_ped.valid() || incident_slot < 0) return false;
        return inv_.call<bool>(vise::natives::LAW::_REQUEST_POLICE_SPAWN_AT_COORDS, spawn_pos, target_pos,
                               static_cast<uint32_t>(dispatch_type), target_ped, incident_slot, flag);
    }

private:
    NativeInvoker inv_{};
};

class Path {
public:
    struct NodeHeadingRad { vise::Vec3 pos{}; float heading_rad = 0.0f; };
    struct NodeHeadingDeg { vise::Vec3 pos{}; float heading_deg = 0.0f; };
    struct NodeIdHeadingRad { int32_t node_id = -1; float heading_rad = 0.0f; int32_t num_lanes = 0; };
    struct NodeIdHeadingDeg { int32_t node_id = -1; float heading_deg = 0.0f; int32_t num_lanes = 0; };
    struct RandomNode { vise::Vec3 pos{}; int32_t node_id = 0; };
    struct ClosestRoad { vise::Vec3 start{}; vise::Vec3 end{}; int32_t lanes_a = 0; int32_t lanes_b = 0; float width = 0.0f; };
    struct StreetInfo { uint32_t street_hash = 0u; uint32_t crossing_hash = 0u; };

    static constexpr int32_t kMaxRoadNodeFlagBit = 24;

    [[nodiscard]] static constexpr uint64_t pack_vec2_cell(float x, float y) noexcept
    {
        return static_cast<uint64_t>(std::bit_cast<uint32_t>(x)) |
               (static_cast<uint64_t>(std::bit_cast<uint32_t>(y)) << 32u);
    }

    Path() noexcept = default;
    explicit Path(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Path(vise::Host host) noexcept : inv_(host) {}
    explicit Path(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] std::optional<NodeHeadingRad> closest_vehicle_node_rad(vise::Vec3 pos, int32_t node_flags = 1) const noexcept
    {
        if (!is_finite(pos)) return std::nullopt;
        alignas(16) AlignedVec3 out_pos{};
        float heading_rad = 0.0f;
        const auto ok = inv_.try_call<bool>(vise::natives::PATH::GET_CLOSEST_VEHICLE_NODE_WITH_HEADING, pos, &out_pos, &heading_rad, node_flags);
        if (!ok.has_value() || !*ok) return std::nullopt;
        return NodeHeadingRad{out_pos.to_vec3(), heading_rad};
    }
    [[nodiscard]] std::optional<NodeHeadingDeg> closest_vehicle_node_deg(vise::Vec3 pos, int32_t node_flags = 1) const noexcept
    {
        const auto r = closest_vehicle_node_rad(pos, node_flags);
        return r ? std::optional<NodeHeadingDeg>{NodeHeadingDeg{r->pos, rad_to_deg(r->heading_rad)}} : std::nullopt;
    }

    [[nodiscard]] std::optional<NodeIdHeadingRad> nth_closest_vehicle_node_id_rad(vise::Vec3 pos, int32_t nth = 1, int32_t node_flags = 1) const noexcept
    {
        if (!is_finite(pos) || nth < 1) return std::nullopt;
        float heading_rad = 0.0f;
        int32_t lanes = 0;
        const auto id = inv_.try_call<int32_t>(vise::natives::PATH::GET_NTH_CLOSEST_VEHICLE_NODE_ID_WITH_HEADING, pos, nth, &heading_rad, &lanes, node_flags);
        if (!id.has_value() || *id == -1 || (static_cast<uint32_t>(*id) & 0xFFFFu) == 0xFFFFu) return std::nullopt;
        return NodeIdHeadingRad{*id, heading_rad, lanes};
    }
    [[nodiscard]] std::optional<NodeIdHeadingDeg> nth_closest_vehicle_node_id_deg(vise::Vec3 pos, int32_t nth = 1, int32_t node_flags = 1) const noexcept
    {
        const auto r = nth_closest_vehicle_node_id_rad(pos, nth, node_flags);
        return r ? std::optional<NodeIdHeadingDeg>{NodeIdHeadingDeg{r->node_id, rad_to_deg(r->heading_rad), r->num_lanes}} : std::nullopt;
    }

    [[nodiscard]] std::optional<NodeHeadingDeg> spawn_coords_for_vehicle_node_deg(int32_t node_id, vise::Vec3 towards_pos) const noexcept
    {
        if (node_id == 0 || (static_cast<uint32_t>(node_id) & 0xFFFFu) == 0xFFFFu || !is_finite(towards_pos)) return std::nullopt;
        alignas(16) AlignedVec3 out_pos{};
        float heading_deg = 0.0f;
        if (!inv_.invoke_void(vise::natives::PATH::GET_SPAWN_COORDS_FOR_VEHICLE_NODE, node_id, towards_pos, &out_pos, &heading_deg)) return std::nullopt;
        return NodeHeadingDeg{out_pos.to_vec3(), heading_deg};
    }
    [[nodiscard]] std::optional<NodeHeadingRad> spawn_coords_for_vehicle_node_rad(int32_t node_id, vise::Vec3 towards_pos) const noexcept
    {
        const auto r = spawn_coords_for_vehicle_node_deg(node_id, towards_pos);
        return r ? std::optional<NodeHeadingRad>{NodeHeadingRad{r->pos, deg_to_rad(r->heading_deg)}} : std::nullopt;
    }

    [[nodiscard]] std::optional<NodeHeadingRad> position_by_side_of_road_rad(vise::Vec3 pos, float desired_heading_rad) const noexcept
    {
        if (!is_finite(pos) || !std::isfinite(desired_heading_rad)) return std::nullopt;
        alignas(16) AlignedVec3 out_pos{};
        float out_heading_deg = 0.0f;
        const auto ok = inv_.try_call<bool>(vise::natives::PATH::_GET_POSITION_BY_SIDE_OF_ROAD_USING_HEADING, pos, desired_heading_rad, &out_pos, &out_heading_deg);
        if (!ok.has_value() || !*ok) return std::nullopt;
        return NodeHeadingRad{out_pos.to_vec3(), deg_to_rad(out_heading_deg)};
    }
    [[nodiscard]] std::optional<NodeHeadingDeg> position_by_side_of_road_deg(vise::Vec3 pos, float desired_heading_deg) const noexcept
    {
        if (!is_finite(pos) || !std::isfinite(desired_heading_deg)) return std::nullopt;
        alignas(16) AlignedVec3 out_pos{};
        float out_heading_deg = 0.0f;
        const auto ok = inv_.try_call<bool>(vise::natives::PATH::_GET_POSITION_BY_SIDE_OF_ROAD_USING_HEADING, pos, deg_to_rad(desired_heading_deg), &out_pos, &out_heading_deg);
        if (!ok.has_value() || !*ok) return std::nullopt;
        return NodeHeadingDeg{out_pos.to_vec3(), out_heading_deg};
    }

    [[nodiscard]] std::optional<RandomNode> random_vehicle_node(vise::Vec3 center, float radius, bool avoid_dead_ends = true) const noexcept
    {
        if (!is_finite(center) || !std::isfinite(radius) || radius <= 0.0f) return std::nullopt;
        alignas(16) AlignedVec3 out_pos{};
        int32_t node_id = 0;
        const auto ok = inv_.try_call<bool>(vise::natives::PATH::GET_RANDOM_VEHICLE_NODE, center, radius, uint64_t{0u}, avoid_dead_ends, uint64_t{0u}, &out_pos, &node_id);
        return (ok.has_value() && *ok) ? std::optional<RandomNode>{RandomNode{out_pos.to_vec3(), node_id}} : std::nullopt;
    }
    [[nodiscard]] std::optional<RandomNode> random_water_node(vise::Vec3 center, float radius, bool avoid_dead_ends = true) const noexcept
    {
        if (!is_finite(center) || !std::isfinite(radius) || radius <= 0.0f) return std::nullopt;
        alignas(16) AlignedVec3 out_pos{};
        int32_t node_id = 0;
        const auto ok = inv_.try_call<bool>(vise::natives::PATH::_GET_RANDOM_WATER_NODE, center, radius, uint64_t{0u}, avoid_dead_ends, uint64_t{0u}, &out_pos, &node_id);
        return (ok.has_value() && *ok) ? std::optional<RandomNode>{RandomNode{out_pos.to_vec3(), node_id}} : std::nullopt;
    }

    [[nodiscard]] std::optional<ClosestRoad> closest_road(vise::Vec3 pos) const noexcept
    {
        if (!is_finite(pos)) return std::nullopt;
        alignas(16) AlignedVec3 start{}, end{};
        int32_t lanes_a = 0, lanes_b = 0;
        float width = 0.0f;
        const auto ok = inv_.try_call<bool>(vise::natives::PATH::GET_CLOSEST_ROAD, pos, uint64_t{0u}, uint64_t{0u}, &start, &end, &lanes_a, &lanes_b, &width);
        return (ok.has_value() && *ok) ? std::optional<ClosestRoad>{ClosestRoad{start.to_vec3(), end.to_vec3(), lanes_a, lanes_b, width}} : std::nullopt;
    }

    [[nodiscard]] std::optional<vise::Vec3> vehicle_node_position(int32_t node_id) const noexcept
    {
        if ((static_cast<uint32_t>(node_id) & 0xFFFFu) == 0xFFFFu) return std::nullopt;
        alignas(16) AlignedVec3 out_pos{};
        return inv_.invoke_void(vise::natives::PATH::GET_VEHICLE_NODE_POSITION, node_id, &out_pos) ? std::optional<vise::Vec3>{out_pos.to_vec3()} : std::nullopt;
    }
    [[nodiscard]] bool is_road_node_region_loaded(float x, float y) const noexcept
    { return (std::isfinite(x) && std::isfinite(y)) && inv_.call<bool>(vise::natives::PATH::_IS_ROAD_NODE_REGION_LOADED, pack_vec2_cell(x, y)); }
    [[nodiscard]] bool is_vehicle_node_id_valid(int32_t node_id) const noexcept
    { return inv_.call<bool>(vise::natives::PATH::IS_VEHICLE_NODE_ID_VALID, node_id); }
    [[nodiscard]] bool is_point_on_road(vise::Vec3 pos) const noexcept
    { return is_finite(pos) && inv_.call<bool>(vise::natives::PATH::IS_POINT_ON_ROAD, pos); }
    [[nodiscard]] std::optional<float> road_node_speed_limit(int32_t node_id, bool in_mph = false) const noexcept
    {
        if ((static_cast<uint32_t>(node_id) & 0xFFFFu) == 0xFFFFu) return std::nullopt;
        const auto s = inv_.try_call<float>(vise::natives::PATH::_GET_ROAD_NODE_SPEED_LIMIT, node_id, in_mph);
        return (s.has_value() && *s >= 0.0f) ? s : std::nullopt;
    }
    [[nodiscard]] bool does_road_node_have_flag(int32_t node_id, int32_t flag_bit) const noexcept
    {
        if ((static_cast<uint32_t>(node_id) & 0xFFFFu) == 0xFFFFu || flag_bit < 0 || flag_bit > kMaxRoadNodeFlagBit) return false;
        return inv_.call<bool>(vise::natives::PATH::_DOES_ROAD_NODE_HAVE_FLAG, node_id, flag_bit);
    }
    [[nodiscard]] std::optional<StreetInfo> street_name_at(vise::Vec3 pos) const noexcept
    {
        if (!is_finite(pos)) return std::nullopt;
        uint32_t street = 0u, crossing = 0u;
        return inv_.invoke_void(vise::natives::PATH::GET_STREET_NAME_AT_COORD, pos, &street, &crossing) ? std::optional<StreetInfo>{StreetInfo{street, crossing}} : std::nullopt;
    }

private:
    NativeInvoker inv_{};
};

class Interior {
public:
    struct LocationAndNameHash { vise::Vec3 pos{}; uint64_t mlo_name_hash64 = 0u; };

    Interior() noexcept = default;
    explicit Interior(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Interior(vise::Host host) noexcept : inv_(host) {}
    explicit Interior(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] int32_t at_coords(vise::Vec3 pos) const noexcept
    { return is_finite(pos) ? inv_.call<int32_t>(vise::natives::INTERIOR::GET_INTERIOR_AT_COORDS, pos) : 0; }
    [[nodiscard]] int32_t at_coords_with_type(vise::Vec3 pos, uint64_t mlo_hash64) const noexcept
    { return (is_finite(pos) && mlo_hash64 != 0u) ? inv_.call<int32_t>(vise::natives::INTERIOR::GET_INTERIOR_AT_COORDS_WITH_TYPE, pos, mlo_hash64) : 0; }
    [[nodiscard]] int32_t at_coords_with_type(vise::Vec3 pos, std::string_view mlo_name) const noexcept
    { return at_coords_with_type(pos, model_hash64(mlo_name)); }
    [[nodiscard]] int32_t by_name_hash(uint64_t mlo_hash64) const noexcept
    { return mlo_hash64 != 0u ? inv_.call<int32_t>(vise::natives::INTERIOR::_GET_INTERIOR_BY_NAME_HASH, mlo_hash64) : 0; }
    [[nodiscard]] int32_t by_name(std::string_view mlo_name) const noexcept
    { return by_name_hash(model_hash64(mlo_name)); }
    [[nodiscard]] std::optional<LocationAndNameHash> location_and_name_hash(int32_t interior_id) const noexcept
    {
        if (interior_id <= 0) return std::nullopt;
        alignas(16) AlignedVec3 out_pos{};
        uint64_t out_hash64 = 0u;
        if (!inv_.invoke_void(vise::natives::INTERIOR::GET_INTERIOR_LOCATION_AND_NAMEHASH, interior_id, &out_pos, &out_hash64)) return std::nullopt;
        return LocationAndNameHash{out_pos.to_vec3(), out_hash64};
    }

    [[nodiscard]] int32_t from_entity(vise::NativeHandle e) const noexcept { return e.valid() ? inv_.call<int32_t>(vise::natives::INTERIOR::GET_INTERIOR_FROM_ENTITY, e) : 0; }
    [[nodiscard]] int32_t from_primary_view() const noexcept { return inv_.call<int32_t>(vise::natives::INTERIOR::GET_INTERIOR_FROM_PRIMARY_VIEW); }
    [[nodiscard]] int32_t from_collision(vise::Vec3 pos) const noexcept { return is_finite(pos) ? inv_.call<int32_t>(vise::natives::INTERIOR::GET_INTERIOR_FROM_COLLISION, pos) : 0; }
    [[nodiscard]] bool is_collision_marked_outside(vise::Vec3 pos) const noexcept { return is_finite(pos) && inv_.call<bool>(vise::natives::INTERIOR::IS_COLLISION_MARKED_OUTSIDE, pos); }
    [[nodiscard]] bool is_valid(int32_t id) const noexcept { return id > 0 && inv_.call<bool>(vise::natives::INTERIOR::IS_VALID_INTERIOR, id); }
    [[nodiscard]] bool is_ready(int32_t id) const noexcept { return id > 0 && inv_.call<bool>(vise::natives::INTERIOR::IS_INTERIOR_READY, id); }
    bool pin_in_memory(int32_t id) const noexcept { return id > 0 && inv_.invoke_void(vise::natives::INTERIOR::PIN_INTERIOR_IN_MEMORY, id); }
    bool unpin(int32_t id) const noexcept { return id > 0 && inv_.invoke_void(vise::natives::INTERIOR::UNPIN_INTERIOR, id); }
    bool set_disabled(int32_t id, bool disable) const noexcept { return id > 0 && inv_.invoke_void(vise::natives::INTERIOR::DISABLE_INTERIOR, id, disable); }

    bool activate_entity_set(int32_t id, uint32_t hash, int32_t p2 = 0, bool p3 = false) const noexcept
    { return (id > 0 && hash != 0u) && inv_.invoke_void(vise::natives::INTERIOR::ACTIVATE_INTERIOR_ENTITY_SET, id, hash, p2, p3); }
    bool activate_entity_set(int32_t id, std::string_view name, int32_t p2 = 0, bool p3 = false) const noexcept
    { return activate_entity_set(id, joaat32(name), p2, p3); }
    bool deactivate_entity_set(int32_t id, uint32_t hash, bool p2 = false) const noexcept
    { return (id > 0 && hash != 0u) && inv_.invoke_void(vise::natives::INTERIOR::DEACTIVATE_INTERIOR_ENTITY_SET, id, hash, p2); }
    bool deactivate_entity_set(int32_t id, std::string_view name, bool p2 = false) const noexcept
    { return deactivate_entity_set(id, joaat32(name), p2); }
    [[nodiscard]] bool is_entity_set_active(int32_t id, uint32_t hash) const noexcept
    { return (id > 0 && hash != 0u) && inv_.call<bool>(vise::natives::INTERIOR::IS_INTERIOR_ENTITY_SET_ACTIVE, id, hash); }
    [[nodiscard]] bool is_entity_set_active(int32_t id, std::string_view name) const noexcept { return is_entity_set_active(id, joaat32(name)); }
    [[nodiscard]] bool is_entity_set_disabled(int32_t id, uint32_t hash) const noexcept
    { return (id > 0 && hash != 0u) && inv_.call<bool>(vise::natives::INTERIOR::_IS_INTERIOR_ENTITY_SET_DISABLED, id, hash); }
    [[nodiscard]] bool is_entity_set_valid(int32_t id, uint32_t hash) const noexcept
    { return (id > 0 && hash != 0u) && inv_.call<bool>(vise::natives::INTERIOR::_IS_INTERIOR_ENTITY_SET_VALID, id, hash); }
    bool clear_entity_set_disabled(int32_t id, uint32_t hash) const noexcept
    { return (id > 0 && hash != 0u) && inv_.invoke_void(vise::natives::INTERIOR::SET_INTERIOR_ACTIVE, id, hash); }

    bool force_room_for_entity(vise::NativeHandle e, int32_t id) const noexcept { return (e.valid() && id > 0) && inv_.invoke_void(vise::natives::INTERIOR::FORCE_ROOM_FOR_ENTITY, e, id); }
    bool clear_room_for_entity(vise::NativeHandle e) const noexcept { return e.valid() && inv_.invoke_void(vise::natives::INTERIOR::CLEAR_ROOM_FOR_ENTITY, e); }
    bool retain_entity(vise::NativeHandle e, int32_t id) const noexcept { return (e.valid() && id > 0) && inv_.invoke_void(vise::natives::INTERIOR::RETAIN_ENTITY_IN_INTERIOR, e, id); }
    [[nodiscard]] uint32_t room_key_from_entity(vise::NativeHandle e) const noexcept { return e.valid() ? inv_.call<uint32_t>(vise::natives::INTERIOR::GET_ROOM_KEY_FROM_ENTITY, e) : 0u; }
    [[nodiscard]] int32_t room_key_for_game_viewport() const noexcept { return inv_.call<int32_t>(vise::natives::INTERIOR::GET_ROOM_KEY_FOR_GAME_VIEWPORT); }

private:
    NativeInvoker inv_{};
};

class Script {
public:
    Script() noexcept = default;
    explicit Script(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Script(vise::Host host) noexcept : inv_(host) {}
    explicit Script(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] bool does_script_exist(uint32_t script_name_hash) const noexcept
    { return script_name_hash != 0u && inv_.call<bool>(vise::natives::SCRIPT::DOES_SCRIPT_EXIST, script_name_hash); }
    [[nodiscard]] bool does_script_exist(std::string_view script_name) const noexcept
    { return does_script_exist(joaat32(script_name)); }

    [[nodiscard]] bool does_script_with_name_hash_exist(uint32_t script_name_hash) const noexcept
    { return script_name_hash != 0u && inv_.call<bool>(vise::natives::SCRIPT::DOES_SCRIPT_WITH_NAME_HASH_EXIST, script_name_hash); }
    [[nodiscard]] bool does_script_with_name_hash_exist(std::string_view script_name) const noexcept
    { return does_script_with_name_hash_exist(joaat32(script_name)); }

    [[nodiscard]] bool has_script_loaded(uint32_t script_name_hash) const noexcept
    { return script_name_hash != 0u && inv_.call<bool>(vise::natives::SCRIPT::HAS_SCRIPT_WITH_NAME_HASH_LOADED, script_name_hash); }
    [[nodiscard]] bool has_script_loaded(std::string_view script_name) const noexcept
    { return has_script_loaded(joaat32(script_name)); }

    [[nodiscard]] uint64_t request_script_async(uint32_t script_name_hash, uint64_t callback_or_handle = 0u, int32_t script_resource_id = 0) const noexcept
    {
        if (script_name_hash == 0u || script_resource_id < 0) return 0u;
        return inv_.call<uint64_t>(vise::natives::SCRIPT::_REQUEST_SCRIPT_WITH_NAME_HASH_ASYNC, script_name_hash, callback_or_handle, script_resource_id);
    }
    [[nodiscard]] uint64_t request_script_async(std::string_view script_name, uint64_t callback_or_handle = 0u, int32_t script_resource_id = 0) const noexcept
    { return request_script_async(joaat32(script_name), callback_or_handle, script_resource_id); }

    bool set_script_as_no_longer_needed(uint32_t script_name_hash) const noexcept
    { return script_name_hash != 0u && inv_.invoke_void(vise::natives::SCRIPT::SET_SCRIPT_WITH_NAME_HASH_AS_NO_LONGER_NEEDED, script_name_hash); }
    bool set_script_as_no_longer_needed(std::string_view script_name) const noexcept
    { return set_script_as_no_longer_needed(joaat32(script_name)); }

    [[nodiscard]] int32_t this_thread_id() const noexcept
    { return inv_.call<int32_t>(vise::natives::SCRIPT::GET_ID_OF_THIS_THREAD); }

    [[nodiscard]] bool is_thread_active(int32_t thread_id, bool include_exiting_or_paused = false) const noexcept
    { return thread_id > 0 && inv_.call<bool>(vise::natives::SCRIPT::IS_THREAD_ACTIVE, thread_id, include_exiting_or_paused); }

    bool terminate_thread(int32_t thread_id) const noexcept
    { return thread_id > 0 && inv_.invoke_void(vise::natives::SCRIPT::TERMINATE_THREAD, thread_id); }

    [[nodiscard]] bool is_thread_exit_requested() const noexcept
    { return inv_.call<bool>(vise::natives::SCRIPT::IS_THREAD_EXIT_REQUESTED); }

    bool request_thread_exit(int32_t thread_id) const noexcept
    { return thread_id > 0 && inv_.invoke_void(vise::natives::SCRIPT::_REQUEST_THREAD_EXIT, thread_id); }

    [[nodiscard]] uint32_t this_script_name_hash() const noexcept
    { return inv_.call<uint32_t>(vise::natives::SCRIPT::GET_HASH_OF_THIS_SCRIPT_NAME); }

    [[nodiscard]] uint32_t script_name_hash_for_thread(int32_t thread_id) const noexcept
    { return thread_id > 0 ? inv_.call<uint32_t>(vise::natives::SCRIPT::GET_NAME_OF_SCRIPT_WITH_THIS_ID, thread_id) : 0u; }

    bool reset_thread_iterator() const noexcept
    { return inv_.invoke_void(vise::natives::SCRIPT::SCRIPT_THREAD_ITERATOR_RESET); }

    [[nodiscard]] int32_t next_thread_id() const noexcept
    { return inv_.call<int32_t>(vise::natives::SCRIPT::SCRIPT_THREAD_ITERATOR_GET_NEXT_THREAD_ID); }

    [[nodiscard]] vise::NativeHandle thread_guid(int32_t thread_id) const noexcept
    { return thread_id > 0 ? inv_.call<vise::NativeHandle>(vise::natives::SCRIPT::_GET_SCRIPT_THREAD_GUID, thread_id) : vise::NativeHandle{}; }

    bool set_thread_priority(int32_t thread_id, uint8_t priority) const noexcept
    { return thread_id > 0 && inv_.invoke_void(vise::natives::SCRIPT::_SET_SCRIPT_THREAD_PRIORITY, thread_id, priority); }

    bool set_global_block_accessible(uint32_t block_bitmask) const noexcept
    { return block_bitmask != 0u && inv_.invoke_void(vise::natives::SCRIPT::SET_GLOBAL_BLOCK_CAN_BE_ACCESSED, block_bitmask); }

    bool set_no_loading_screen(bool disable) const noexcept
    { return inv_.invoke_void(vise::natives::SCRIPT::SET_NO_LOADING_SCREEN, disable); }

    bool shutdown_loading_screen() const noexcept
    { return inv_.invoke_void(vise::natives::SCRIPT::SHUTDOWN_LOADING_SCREEN); }

    [[nodiscard]] int32_t find_script_handler_thread(uint32_t handler_hash) const noexcept
    { return handler_hash != 0u ? inv_.call<int32_t>(vise::natives::SCRIPT::_FIND_SCRIPT_HANDLER_THREAD, handler_hash) : 0; }
    [[nodiscard]] int32_t find_script_handler_thread(std::string_view handler_name) const noexcept
    { return find_script_handler_thread(joaat32(handler_name)); }

private:
    NativeInvoker inv_{};
};

class PersChar {
public:
    PersChar() noexcept = default;
    explicit PersChar(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit PersChar(vise::Host host) noexcept : inv_(host) {}
    explicit PersChar(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] vise::NativeHandle create(uint32_t pers_char_hash) const noexcept
    { return pers_char_hash != 0u ? inv_.call<vise::NativeHandle>(vise::natives::PERSCHAR::_CREATE_PERSISTENT_CHARACTER, pers_char_hash) : vise::NativeHandle{}; }
    [[nodiscard]] vise::NativeHandle create(std::string_view pers_char_name) const noexcept
    { return create(joaat32(pers_char_name)); }

    [[nodiscard]] vise::NativeHandle query_from_hash(uint32_t pers_char_hash) const noexcept
    { return pers_char_hash != 0u ? inv_.call<vise::NativeHandle>(vise::natives::PERSCHAR::_QUERY_PERSCHAR_INDEX_FROM_HASH, pers_char_hash) : vise::NativeHandle{}; }
    [[nodiscard]] vise::NativeHandle query_from_name(std::string_view pers_char_name) const noexcept
    { return query_from_hash(joaat32(pers_char_name)); }

    [[nodiscard]] vise::NativeHandle from_ped(vise::NativeHandle ped) const noexcept
    { return ped.valid() ? inv_.call<vise::NativeHandle>(vise::natives::PERSCHAR::_GET_PERSCHAR_INDEX_FROM_PED_INDEX, ped) : vise::NativeHandle{}; }

    [[nodiscard]] vise::NativeHandle ped_handle(vise::NativeHandle pers_char) const noexcept
    { return pers_char.valid() ? inv_.call<vise::NativeHandle>(vise::natives::PERSCHAR::_GET_PERSCHAR_PED_INDEX, pers_char) : vise::NativeHandle{}; }

    [[nodiscard]] uint32_t info_hash(vise::NativeHandle pers_char) const noexcept
    { return pers_char.valid() ? inv_.call<uint32_t>(vise::natives::PERSCHAR::_GET_PERSCHAR_INFO_HASH, pers_char) : 0u; }

    [[nodiscard]] uint64_t model_hash(uint32_t pers_char_hash) const noexcept
    { return pers_char_hash != 0u ? inv_.call<uint64_t>(vise::natives::PERSCHAR::_GET_PERSCHAR_MODEL_NAME, pers_char_hash) : 0u; }
    [[nodiscard]] uint64_t model_hash(std::string_view pers_char_name) const noexcept
    { return model_hash(joaat32(pers_char_name)); }

    [[nodiscard]] uint32_t name_hash(uint32_t pers_char_hash) const noexcept
    { return pers_char_hash != 0u ? inv_.call<uint32_t>(vise::natives::PERSCHAR::_GET_PERSCHAR_NAME, pers_char_hash) : 0u; }
    [[nodiscard]] uint32_t name_hash(std::string_view pers_char_name) const noexcept
    { return name_hash(joaat32(pers_char_name)); }

    [[nodiscard]] uint32_t type(uint32_t pers_char_hash) const noexcept
    { return pers_char_hash != 0u ? inv_.call<uint32_t>(vise::natives::PERSCHAR::_GET_PERSCHAR_TYPE, pers_char_hash) : 0u; }
    [[nodiscard]] uint32_t type(std::string_view pers_char_name) const noexcept
    { return type(joaat32(pers_char_name)); }

    [[nodiscard]] bool is_valid(vise::NativeHandle pers_char) const noexcept
    { return pers_char.valid() && inv_.call<bool>(vise::natives::PERSCHAR::_IS_PERSISTENT_CHARACTER_VALID, pers_char); }

    [[nodiscard]] bool is_entity_ready(uint32_t pers_char_hash) const noexcept
    { return pers_char_hash != 0u && inv_.call<bool>(vise::natives::PERSCHAR::_IS_PERSISTENT_CHARACTER_ENTITY_READY, pers_char_hash); }
    [[nodiscard]] bool is_entity_ready(std::string_view pers_char_name) const noexcept
    { return is_entity_ready(joaat32(pers_char_name)); }

    [[nodiscard]] vise::NativeHandle force_spawn(vise::NativeHandle pers_char) const noexcept
    { return pers_char.valid() ? inv_.call<vise::NativeHandle>(vise::natives::PERSCHAR::_FORCE_SPAWN_PERSCHAR, pers_char) : vise::NativeHandle{}; }

    [[nodiscard]] uint64_t force_spawn_async(vise::NativeHandle pers_char, uint64_t callback_or_handle = 0u, int32_t script_resource_id = 0) const noexcept
    {
        if (!pers_char.valid() || script_resource_id < 0) return 0u;
        return inv_.call<uint64_t>(vise::natives::PERSCHAR::_FORCE_SPAWN_PERSCHAR_ASYNC, pers_char, callback_or_handle, script_resource_id);
    }

    bool set_model(uint32_t pers_char_hash, uint64_t model_hash64_val) const noexcept
    { return (pers_char_hash != 0u && model_hash64_val != 0u) && inv_.invoke_void(vise::natives::PERSCHAR::_SET_PERSCHAR_MODEL, pers_char_hash, model_hash64_val); }
    bool set_model(std::string_view pers_char_name, std::string_view model_name) const noexcept
    { return set_model(joaat32(pers_char_name), model_hash64(model_name)); }

    bool set_outfit(uint32_t pers_char_hash, uint32_t outfit_hash) const noexcept
    { return (pers_char_hash != 0u && outfit_hash != 0u) && inv_.invoke_void(vise::natives::PERSCHAR::_SET_PERSCHAR_OUTFIT, pers_char_hash, outfit_hash); }
    bool set_outfit(std::string_view pers_char_name, std::string_view outfit_name) const noexcept
    { return set_outfit(joaat32(pers_char_name), joaat32(outfit_name)); }

private:
    NativeInvoker inv_{};
};

class PropSet {
public:
    static constexpr int32_t kMinVehicleSlot = 0;
    static constexpr int32_t kMaxVehicleSlot = 7;

    [[nodiscard]] static constexpr bool is_valid_vehicle_slot(int32_t slot) noexcept
    { return slot >= kMinVehicleSlot && slot <= kMaxVehicleSlot; }

    PropSet() noexcept = default;
    explicit PropSet(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit PropSet(vise::Host host) noexcept : inv_(host) {}
    explicit PropSet(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] bool request(uint32_t propset_hash) const noexcept
    { return propset_hash != 0u && inv_.call<bool>(vise::natives::PROPSET::_REQUEST_PROP_SET_2, propset_hash); }
    [[nodiscard]] bool request(std::string_view propset_name) const noexcept
    { return request(joaat32(propset_name)); }

    [[nodiscard]] bool has_loaded(uint32_t propset_hash) const noexcept
    { return propset_hash != 0u && inv_.call<bool>(vise::natives::PROPSET::_HAS_PROP_SET_LOADED_2, propset_hash); }
    [[nodiscard]] bool has_loaded(std::string_view propset_name) const noexcept
    { return has_loaded(joaat32(propset_name)); }

    bool modify_objects(uint32_t propset_hash) const noexcept
    { return propset_hash != 0u && inv_.invoke_void(vise::natives::PROPSET::_MODIFY_OBJECTS_IN_PROP_SET, propset_hash); }
    bool modify_objects(std::string_view propset_name) const noexcept
    { return modify_objects(joaat32(propset_name)); }

    bool add_for_vehicle(vise::NativeHandle vehicle, uint32_t propset_hash) const noexcept
    { return (vehicle.valid() && propset_hash != 0u) && inv_.invoke_void(vise::natives::PROPSET::_ADD_PROP_SET_FOR_VEHICLE, vehicle, propset_hash); }
    bool add_for_vehicle(vise::NativeHandle vehicle, std::string_view propset_name) const noexcept
    { return add_for_vehicle(vehicle, joaat32(propset_name)); }

    [[nodiscard]] bool are_vehicle_prop_sets_loaded(vise::NativeHandle vehicle) const noexcept
    { return vehicle.valid() && inv_.call<bool>(vise::natives::PROPSET::_ARE_VEHICLE_PROP_SETS_LOADED, vehicle); }

    [[nodiscard]] int32_t num_vehicle_prop_sets(vise::NativeHandle vehicle) const noexcept
    { return vehicle.valid() ? inv_.call<int32_t>(vise::natives::PROPSET::_GET_NUM_VEHICLE_PROP_SETS, vehicle) : 0; }

    [[nodiscard]] vise::NativeHandle vehicle_prop_set(vise::NativeHandle vehicle, int32_t slot_index) const noexcept
    {
        if (!vehicle.valid() || !is_valid_vehicle_slot(slot_index)) return {};
        return inv_.call<vise::NativeHandle>(vise::natives::PROPSET::_GET_VEHICLE_PROP_SET, vehicle, slot_index);
    }

    bool delete_prop_set(vise::NativeHandle propset, bool force_or_flag = false) const noexcept
    { return propset.valid() && inv_.invoke_void(vise::natives::PROPSET::_DELETE_PROP_SET, propset, force_or_flag); }

    [[nodiscard]] int32_t entities_from_prop_set(vise::NativeHandle propset, int32_t item_set_id,
                                                 uint64_t filter_mask = 0u, bool p3 = false, bool p4 = false) const noexcept
    {
        if (!propset.valid() || item_set_id < 0) return 0;
        return inv_.call<int32_t>(vise::natives::PROPSET::_GET_ENTITIES_FROM_PROP_SET, propset, item_set_id, filter_mask, p3, p4);
    }

private:
    NativeInvoker inv_{};
};


class AnimScene {
public:
    AnimScene() noexcept = default;
    explicit AnimScene(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit AnimScene(vise::Host host) noexcept : inv_(host) {}
    explicit AnimScene(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] bool is_cutscene_playing() const noexcept
    { return inv_.call<bool>(vise::natives::ANIMSCENE::_IS_CUTSCENE_PLAYING); }

    [[nodiscard]] uint64_t create(uint32_t anim_scene_hash, uint64_t flags_or_playback_list = 0u,
                                  uint32_t p2 = 0u, bool hold_last_frame = false, bool looped = false) const noexcept
    {
        if (anim_scene_hash == 0u) return 0u;
        return inv_.call<uint64_t>(vise::natives::ANIMSCENE::CREATE_ANIM_SCENE,
                                   anim_scene_hash, flags_or_playback_list, p2, hold_last_frame, looped);
    }
    [[nodiscard]] uint64_t create(std::string_view anim_scene_name, uint64_t flags_or_playback_list = 0u,
                                  uint32_t p2 = 0u, bool hold_last_frame = false, bool looped = false) const noexcept
    { return create(joaat32(anim_scene_name), flags_or_playback_list, p2, hold_last_frame, looped); }

    [[nodiscard]] bool can_create(uint32_t anim_scene_hash) const noexcept
    { return anim_scene_hash != 0u && inv_.call<bool>(vise::natives::ANIMSCENE::_CAN_CREATE_ANIM_SCENE, anim_scene_hash); }
    [[nodiscard]] bool can_create(std::string_view anim_scene_name) const noexcept
    { return can_create(joaat32(anim_scene_name)); }

    [[nodiscard]] bool is_entity_playing(vise::NativeHandle entity, uint32_t p1 = 0u,
                                         vise::NativeHandle scene_or_guid = {}) const noexcept
    {
        if (!entity.valid()) return false;
        return inv_.call<bool>(vise::natives::ANIMSCENE::IS_ENTITY_PLAYING_ANIM_SCENE, entity, p1, scene_or_guid);
    }

    [[nodiscard]] uint64_t take_ownership(uint32_t anim_scene_id) const noexcept
    { return anim_scene_id != 0u ? inv_.call<uint64_t>(vise::natives::ANIMSCENE::TAKE_OWNERSHIP_OF_ANIM_SCENE, anim_scene_id) : 0u; }

    [[nodiscard]] uint64_t find_scene_for_entity(vise::NativeHandle entity) const noexcept
    { return entity.valid() ? inv_.call<uint64_t>(vise::natives::ANIMSCENE::_FIND_SCENE_FOR_ENTITY, entity) : 0u; }

    [[nodiscard]] bool is_registered(uint32_t anim_scene_name_hash) const noexcept
    { return anim_scene_name_hash != 0u && inv_.call<bool>(vise::natives::ANIMSCENE::_IS_ANIM_SCENE_REGISTERED, anim_scene_name_hash); }
    [[nodiscard]] bool is_registered(std::string_view anim_scene_name) const noexcept
    { return is_registered(joaat32(anim_scene_name)); }

    [[nodiscard]] int32_t set_breakout_archetype(vise::NativeHandle ped, uint32_t archetype_hash) const noexcept
    {
        if (!ped.valid() || archetype_hash == 0u) return 0;
        return inv_.call<int32_t>(vise::natives::ANIMSCENE::_SET_BREAKOUT_ARCHETYPE, ped, archetype_hash);
    }
    [[nodiscard]] int32_t set_breakout_archetype(vise::NativeHandle ped, std::string_view archetype_name) const noexcept
    { return set_breakout_archetype(ped, joaat32(archetype_name)); }

private:
    NativeInvoker inv_{};
};

struct HudScreenPos {
    float x = 0.0f;
    float y = 0.0f;
    int32_t status = -1;
};

struct HudColorRgba {
    int32_t r = 0;
    int32_t g = 0;
    int32_t b = 0;
    int32_t a = 0;
};

class Hud {
public:
    Hud() noexcept = default;
    explicit Hud(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit Hud(vise::Host host) noexcept : inv_(host) {}
    explicit Hud(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] bool set_blip_scale(int32_t blip_handle, float scale) const noexcept
    {
        if (blip_handle <= 0 || !std::isfinite(scale) || scale <= 0.0f) return false;
        return inv_.call<bool>(vise::natives::HUD::SET_BLIP_SCALE, blip_handle, scale);
    }

    [[nodiscard]] bool set_blip_scale_2d(int32_t blip_handle, float scale_x, float scale_y) const noexcept
    {
        if (blip_handle <= 0 || !std::isfinite(scale_x) || !std::isfinite(scale_y) ||
            scale_x <= 0.0f || scale_y <= 0.0f)
            return false;
        return inv_.call<bool>(vise::natives::HUD::SET_BLIP_SCALE_2D, blip_handle, scale_x, scale_y);
    }

    bool set_radar_zoom(int32_t zoom_level) const noexcept
    { return zoom_level >= 0 && inv_.invoke_void(vise::natives::HUD::SET_RADAR_ZOOM, zoom_level); }

    bool set_radar_zoom_to_distance(float distance) const noexcept
    { return (std::isfinite(distance) && distance >= 0.0f) && inv_.invoke_void(vise::natives::HUD::SET_RADAR_ZOOM_TO_DISTANCE, distance); }

    [[nodiscard]] std::optional<HudScreenPos> screen_position_from_world(vise::Vec3 world_pos) const noexcept
    {
        if (!is_finite(world_pos)) return std::nullopt;
        float sx = 0.0f;
        float sy = 0.0f;
        const auto status = inv_.try_call<int32_t>(
            vise::natives::HUD::GET_HUD_SCREEN_POSITION_FROM_WORLD_POSITION,
            world_pos, &sx, &sy);
        if (!status.has_value()) return std::nullopt;
        return HudScreenPos{sx, sy, *status};
    }

    [[nodiscard]] std::optional<HudColorRgba> color_from_name(uint32_t color_hash) const noexcept
    {
        if (color_hash == 0u) return std::nullopt;
        int32_t r = 0;
        int32_t g = 0;
        int32_t b = 0;
        int32_t a = 0;
        if (!inv_.invoke_void(vise::natives::HUD::_GET_COLOR_FROM_NAME, color_hash, &r, &g, &b, &a))
            return std::nullopt;
        return HudColorRgba{r, g, b, a};
    }
    [[nodiscard]] std::optional<HudColorRgba> color_from_name(std::string_view color_name) const noexcept
    { return color_from_name(joaat32(color_name)); }

    bool set_ui_state(int32_t state) const noexcept
    { return state >= 0 && inv_.invoke_void(vise::natives::HUD::_SET_UI_STATE, state); }

    bool set_ui_state_colour(uint32_t color_hash) const noexcept
    { return color_hash != 0u && inv_.invoke_void(vise::natives::HUD::_SET_UI_STATE_COLOUR, color_hash); }
    bool set_ui_state_colour(std::string_view color_name) const noexcept
    { return set_ui_state_colour(joaat32(color_name)); }

private:
    NativeInvoker inv_{};
};

class PostFx {
public:
    PostFx() noexcept = default;
    explicit PostFx(NativeInvoker inv) noexcept : inv_(inv) {}
    explicit PostFx(vise::Host host) noexcept : inv_(host) {}
    explicit PostFx(const vise_host_api_v1* host) noexcept : inv_(host) {}

    [[nodiscard]] int32_t timecycle_modifier_index() const noexcept
    {
        const auto idx = inv_.try_call<int32_t>(vise::natives::GRAPHICS::GET_TIMECYCLE_MODIFIER_INDEX);
        return idx.has_value() ? *idx : -1;
    }

    bool set_atmosphere_timecycle_param(uint32_t modifier_hash, int32_t param_index, float value) const noexcept
    {
        if (modifier_hash == 0u || param_index < 0 || !std::isfinite(value)) return false;
        return inv_.invoke_void(vise::natives::GRAPHICS::_SET_ATMOSPHERE_TIMECYCLE_PARAM,
                                modifier_hash, param_index, detail::clamp_f32(value, 0.0f, 1.0f));
    }
    bool set_atmosphere_timecycle_param(std::string_view modifier_name, int32_t param_index, float value) const noexcept
    { return set_atmosphere_timecycle_param(joaat32(modifier_name), param_index, value); }

    bool stop_all_by_tag(uint32_t tag_hash) const noexcept
    { return tag_hash != 0u && inv_.invoke_void(vise::natives::GRAPHICS::_STOP_ALL_ANIMPOSTFX_BY_TAG, tag_hash); }
    bool stop_all_by_tag(std::string_view tag_name) const noexcept
    { return stop_all_by_tag(joaat32(tag_name)); }

    [[nodiscard]] uint32_t get_stack_hash(uint32_t effect_name_hash) const noexcept
    { return effect_name_hash != 0u ? inv_.call<uint32_t>(vise::natives::GRAPHICS::_ANIMPOSTFX_GET_STACKHASH, effect_name_hash) : 0u; }
    [[nodiscard]] uint32_t get_stack_hash(std::string_view effect_name) const noexcept
    { return get_stack_hash(joaat32(effect_name)); }

    bool preload(uint32_t stack_hash) const noexcept
    { return stack_hash != 0u && inv_.invoke_void(vise::natives::GRAPHICS::_PRELOAD_POSTFX, stack_hash); }
    bool preload(std::string_view stack_name) const noexcept
    { return preload(joaat32(stack_name)); }

    [[nodiscard]] bool is_preloading(uint32_t stack_hash) const noexcept
    { return stack_hash != 0u && inv_.call<bool>(vise::natives::GRAPHICS::ANIMPOSTFX_IS_PRELOADING_BY_STACKHASH, stack_hash); }
    [[nodiscard]] bool is_preloading(std::string_view stack_name) const noexcept
    { return is_preloading(joaat32(stack_name)); }

    bool release(uint32_t stack_hash) const noexcept
    { return stack_hash != 0u && inv_.invoke_void(vise::natives::GRAPHICS::_RELEASE_ANIMPOSTFX_STACKHASH, stack_hash); }
    bool release(std::string_view stack_name) const noexcept
    { return release(joaat32(stack_name)); }

    bool set_strength(uint32_t stack_hash, float strength) const noexcept
    {
        if (stack_hash == 0u || !std::isfinite(strength)) return false;
        return inv_.invoke_void(vise::natives::GRAPHICS::_SET_ANIMPOSTFX_STRENGTH, stack_hash, strength);
    }
    bool set_strength(std::string_view stack_name, float strength) const noexcept
    { return set_strength(joaat32(stack_name), strength); }

    bool set_transition_params(uint32_t stack_hash, float in_x, float in_y,
                               float out_x, float out_y, float duration_or_blend) const noexcept
    {
        if (stack_hash == 0u || !std::isfinite(in_x) || !std::isfinite(in_y) ||
            !std::isfinite(out_x) || !std::isfinite(out_y) ||
            !std::isfinite(duration_or_blend) || duration_or_blend < 0.0f)
            return false;
        return inv_.invoke_void(vise::natives::GRAPHICS::_SET_ANIMPOSTFX_TRANSITION_PARAMS,
                                stack_hash,
                                detail::pack_f32_pair(in_x, in_y),
                                detail::pack_f32_pair(out_x, out_y),
                                duration_or_blend);
    }
    bool set_transition_params(std::string_view stack_name, float in_x, float in_y,
                               float out_x, float out_y, float duration_or_blend) const noexcept
    { return set_transition_params(joaat32(stack_name), in_x, in_y, out_x, out_y, duration_or_blend); }

    bool set_user_potency(uint32_t stack_hash, int32_t slot_or_mode, float potency) const noexcept
    {
        if (stack_hash == 0u || slot_or_mode < 0 || !std::isfinite(potency)) return false;
        return inv_.invoke_void(vise::natives::GRAPHICS::_SET_ANIMPOSTFX_USER_POTENCY,
                                stack_hash, slot_or_mode, potency);
    }
    bool set_user_potency(std::string_view stack_name, int32_t slot_or_mode, float potency) const noexcept
    { return set_user_potency(joaat32(stack_name), slot_or_mode, potency); }

    bool set_position(uint32_t stack_hash, vise::Vec3 world_pos, float radius,
                      bool flag0 = false, bool flag1 = false,
                      bool flag2 = false, bool flag3 = false) const noexcept
    {
        if (stack_hash == 0u || !is_finite(world_pos) || !std::isfinite(radius) || radius < 0.0f)
            return false;
        return inv_.invoke_void(vise::natives::GRAPHICS::_SET_ANIMPOSTFX_POSITION,
                                stack_hash, world_pos, radius, flag0, flag1, flag2, flag3);
    }
    bool set_position(std::string_view stack_name, vise::Vec3 world_pos, float radius,
                      bool flag0 = false, bool flag1 = false,
                      bool flag2 = false, bool flag3 = false) const noexcept
    { return set_position(joaat32(stack_name), world_pos, radius, flag0, flag1, flag2, flag3); }

    bool attach_volume(uint32_t stack_hash, int32_t volume_handle, int32_t mode = 0) const noexcept
    {
        if (stack_hash == 0u || volume_handle <= 0 || mode < 0) return false;
        return inv_.invoke_void(vise::natives::GRAPHICS::_SET_ANIMPOSTFX_ATTACH_VOLUME,
                                stack_hash, volume_handle, mode);
    }
    bool attach_volume(std::string_view stack_name, int32_t volume_handle, int32_t mode = 0) const noexcept
    { return attach_volume(joaat32(stack_name), volume_handle, mode); }

    bool set_target_entity(uint32_t stack_hash, vise::NativeHandle entity) const noexcept
    {
        if (stack_hash == 0u || !entity.valid()) return false;
        return inv_.invoke_void(vise::natives::GRAPHICS::_ANIMPOSTFX_SET_TARGET_ENTITY, stack_hash, entity);
    }
    bool set_target_entity(std::string_view stack_name, vise::NativeHandle entity) const noexcept
    { return set_target_entity(joaat32(stack_name), entity); }

    bool suspend_updates(bool suspend) const noexcept
    { return inv_.invoke_void(vise::natives::GRAPHICS::_ANIMPOSTFX_SUSPEND_UPDATES, suspend); }

private:
    NativeInvoker inv_{};
};

}  
