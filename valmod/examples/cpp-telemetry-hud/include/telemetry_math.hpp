#pragma once


#include <array>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <string>
#include <string_view>

namespace vise::telemetry {

inline constexpr float kPi = 3.14159265358979323846f;
inline constexpr float kTwoPi = 6.28318530717958647692f;
inline constexpr float kRadToDeg = 180.0f / kPi;

inline constexpr float kMpsToMph = 2.2369362920544025f;
inline constexpr float kMpsToKph = 3.6f;

inline constexpr uint64_t kNativeGetEntityHeading = 0x91D0AAF83DCF226AULL;
inline constexpr uint64_t kNativeGetPlayerCharacterHash = 0x6BB683FC651CCE47ULL;

inline constexpr uint32_t kPersCharJason = 0x072B3FF4u;  
inline constexpr uint32_t kPersCharLucia = 0xD058819Fu;  

inline constexpr float kLeonidaMinX = -10156.0f;
inline constexpr float kLeonidaMaxX = 4712.0f;
inline constexpr float kLeonidaMinY = -8574.0f;
inline constexpr float kLeonidaMaxY = 10742.0f;

enum class LeonidaRegion : uint8_t {
    ViceCity = 0,
    ViceBeachKeys = 1,
    SouthCoast = 2,
    PortGellhorn = 3,
    LeonidaHighlands = 4,
    OutOfBounds = 5,
};

struct TelemetrySnapshot {
    uint32_t protagonist_hash = 0u;
    float pos_x = 0.0f;
    float pos_y = 0.0f;
    float pos_z = 0.0f;
    float vel_x = 0.0f;
    float vel_y = 0.0f;
    float vel_z = 0.0f;
    float heading_rad = 0.0f;  
    float vehicle_speed_mps = 0.0f;
    bool in_vehicle = false;
    int32_t health = 0;
    int32_t max_health = 0;
    int32_t wanted_level = 0;
    int32_t clock_hours = 0;
    int32_t clock_minutes = 0;
    bool valid = false;
};

[[nodiscard]] inline float radians_to_degrees_360(float rad) noexcept
{
    if (!std::isfinite(rad))
        return 0.0f;

    float deg = std::fmod(rad * kRadToDeg, 360.0f);
    if (deg < 0.0f)
        deg += 360.0f;
    if (deg >= 360.0f || deg == 0.0f)
        deg = 0.0f;
    return deg;
}

[[nodiscard]] inline float heading_rad_to_compass_bearing_deg(float rad) noexcept
{
    const float ccw_deg = radians_to_degrees_360(rad);
    float bearing = std::fmod(360.0f - ccw_deg, 360.0f);
    if (bearing < 0.0f)
        bearing += 360.0f;
    if (bearing >= 360.0f || bearing == 0.0f)
        bearing = 0.0f;
    return bearing;
}

[[nodiscard]] inline std::string_view compass_label_from_degrees(float heading_deg) noexcept
{
    if (!std::isfinite(heading_deg))
        return "N";

    float norm = std::fmod(heading_deg, 360.0f);
    if (norm < 0.0f)
        norm += 360.0f;
    if (norm >= 360.0f)
        norm = 0.0f;

    static constexpr std::array<std::string_view, 8> kDirections = {
        "N", "NW", "W", "SW", "S", "SE", "E", "NE",
    };

    const auto sector = static_cast<std::size_t>(std::floor((norm + 22.5f) / 45.0f)) % 8u;
    return kDirections[sector];
}

[[nodiscard]] inline std::string_view compass_label_from_radians(float heading_rad) noexcept
{
    return compass_label_from_degrees(radians_to_degrees_360(heading_rad));
}

[[nodiscard]] inline float speed_mps_to_mph(float mps) noexcept
{
    if (!std::isfinite(mps))
        return 0.0f;
    return mps * kMpsToMph;
}

[[nodiscard]] inline float speed_mps_to_kph(float mps) noexcept
{
    if (!std::isfinite(mps))
        return 0.0f;
    return mps * kMpsToKph;
}

[[nodiscard]] inline float velocity_magnitude_3d(float vx, float vy, float vz) noexcept
{
    if (!std::isfinite(vx) || !std::isfinite(vy) || !std::isfinite(vz))
        return 0.0f;
    return std::hypot(vx, vy, vz);
}

[[nodiscard]] inline bool is_within_leonida_bounds(float x, float y) noexcept
{
    if (!std::isfinite(x) || !std::isfinite(y))
        return false;
    return x >= kLeonidaMinX && x <= kLeonidaMaxX &&
           y >= kLeonidaMinY && y <= kLeonidaMaxY;
}

[[nodiscard]] constexpr std::string_view leonida_region_name(LeonidaRegion region) noexcept
{
    switch (region) {
    case LeonidaRegion::ViceCity:         return "Vice City";
    case LeonidaRegion::ViceBeachKeys:    return "Vice Beach / Keys";
    case LeonidaRegion::SouthCoast:       return "South Coast";
    case LeonidaRegion::PortGellhorn:     return "Port Gellhorn";
    case LeonidaRegion::LeonidaHighlands: return "Leonida Highlands";
    case LeonidaRegion::OutOfBounds:      return "Out of Bounds";
    }
    return "Out of Bounds";
}

[[nodiscard]] inline LeonidaRegion classify_leonida_region_id(float x, float y) noexcept
{
    if (!is_within_leonida_bounds(x, y))
        return LeonidaRegion::OutOfBounds;

    if ((y <= -4600.0f && x >= -4000.0f) || (x >= 0.0f && y >= -4600.0f && y <= 2400.0f))
        return LeonidaRegion::ViceBeachKeys;

    if (y < -2200.0f)
        return LeonidaRegion::SouthCoast;

    if (x <= -5600.0f)
        return LeonidaRegion::PortGellhorn;

    if (y >= 2400.0f)
        return LeonidaRegion::LeonidaHighlands;

    return LeonidaRegion::ViceCity;
}

[[nodiscard]] inline std::string_view classify_leonida_region(float x, float y) noexcept
{
    return leonida_region_name(classify_leonida_region_id(x, y));
}

[[nodiscard]] constexpr std::string_view protagonist_name_from_hash(uint32_t pers_char_hash) noexcept
{
    if (pers_char_hash == kPersCharJason)
        return "Jason";
    if (pers_char_hash == kPersCharLucia)
        return "Lucia";
    return "Unknown";
}

[[nodiscard]] inline std::string format_telemetry_line(const TelemetrySnapshot& snap)
{
    const std::string_view protagonist = protagonist_name_from_hash(snap.protagonist_hash);
    const std::string_view region = classify_leonida_region(snap.pos_x, snap.pos_y);
    const float hdg_deg = radians_to_degrees_360(snap.heading_rad);
    const std::string_view compass = compass_label_from_degrees(hdg_deg);

    const float speed_mps = snap.in_vehicle
                                ? snap.vehicle_speed_mps
                                : velocity_magnitude_3d(snap.vel_x, snap.vel_y, snap.vel_z);
    const float mph = speed_mps_to_mph(speed_mps);
    const float kph = speed_mps_to_kph(speed_mps);

    std::array<char, 256> buf{};
    const int written = std::snprintf(
        buf.data(), buf.size(),
        "[%.*s | %.*s] pos=(%.1f, %.1f, %.1f) | hdg=%.1f deg (%.*s) | "
        "%.1f MPH (%.1f KPH) [%s] | HP %d/%d | W%d | %02d:%02d",
        static_cast<int>(protagonist.size()), protagonist.data(),
        static_cast<int>(region.size()), region.data(),
        static_cast<double>(snap.pos_x), static_cast<double>(snap.pos_y),
        static_cast<double>(snap.pos_z),
        static_cast<double>(hdg_deg),
        static_cast<int>(compass.size()), compass.data(),
        static_cast<double>(mph), static_cast<double>(kph),
        snap.in_vehicle ? "VEH" : "FOOT",
        snap.health, snap.max_health,
        snap.wanted_level,
        snap.clock_hours, snap.clock_minutes);

    if (written <= 0)
        return {};
    const auto len = static_cast<std::size_t>(written) < buf.size()
                         ? static_cast<std::size_t>(written)
                         : buf.size() - 1u;
    return std::string(buf.data(), len);
}

[[nodiscard]] inline std::string format_telemetry_hud(const TelemetrySnapshot& snap)
{
    const std::string_view protagonist = protagonist_name_from_hash(snap.protagonist_hash);
    const std::string_view region = classify_leonida_region(snap.pos_x, snap.pos_y);
    const float hdg_deg = radians_to_degrees_360(snap.heading_rad);
    const float bearing_deg = heading_rad_to_compass_bearing_deg(snap.heading_rad);
    const std::string_view compass = compass_label_from_degrees(hdg_deg);

    const float vel_mag_mps = velocity_magnitude_3d(snap.vel_x, snap.vel_y, snap.vel_z);
    const float primary_mps = snap.in_vehicle ? snap.vehicle_speed_mps : vel_mag_mps;
    const float mph = speed_mps_to_mph(primary_mps);
    const float kph = speed_mps_to_kph(primary_mps);

    std::array<char, 512> buf{};
    const int written = std::snprintf(
        buf.data(), buf.size(),
        "VISE TELEMETRY HUD (GTA VI 1.0.2.1)\n"
        "Protagonist : %.*s (0x%08X)\n"
        "Region      : %.*s\n"
        "Position    : X=%.2f  Y=%.2f  Z=%.2f\n"
        "Heading     : %.1f deg %.*s (bearing %.1f deg | %.3f rad)\n"
        "Speed       : %.1f MPH / %.1f KPH (%s, |v|=%.2f m/s)\n"
        "Status      : HP %d/%d | Wanted %d | Clock %02d:%02d",
        static_cast<int>(protagonist.size()), protagonist.data(),
        snap.protagonist_hash,
        static_cast<int>(region.size()), region.data(),
        static_cast<double>(snap.pos_x), static_cast<double>(snap.pos_y),
        static_cast<double>(snap.pos_z),
        static_cast<double>(hdg_deg),
        static_cast<int>(compass.size()), compass.data(),
        static_cast<double>(bearing_deg),
        static_cast<double>(snap.heading_rad),
        static_cast<double>(mph), static_cast<double>(kph),
        snap.in_vehicle ? "Vehicle" : "On Foot",
        static_cast<double>(vel_mag_mps),
        snap.health, snap.max_health,
        snap.wanted_level,
        snap.clock_hours, snap.clock_minutes);

    if (written <= 0)
        return {};
    const auto len = static_cast<std::size_t>(written) < buf.size()
                         ? static_cast<std::size_t>(written)
                         : buf.size() - 1u;
    return std::string(buf.data(), len);
}

}  
