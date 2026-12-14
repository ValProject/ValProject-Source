#include "mnk_config.hpp"
#include "mnk_mapper.hpp"
#include "sdl3_bridge.hpp"

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <filesystem>
#include <limits>
#include <string>

namespace {

int g_failures = 0;

void check(bool cond, const char* expr, int line) {
    if (!cond) {
        std::fprintf(stderr, "FAIL (line %d): %s\n", line, expr);
        ++g_failures;
    }
}

#define EXPECT(cond) check((cond), #cond, __LINE__)

void test_x_key_fixes_qte_and_never_fires_trigger() {
    vise_mnk::MnkMapper mapper{};
    vise_mnk::MnkConfig cfg{};
    vise_mnk::MnkInputSnapshot in{};
    in.key_x = true;

    const auto pad = mapper.update(in, cfg);
    EXPECT(pad.wButtons == vise_mnk::kBtnX);
    EXPECT(pad.bRightTrigger == 0u);
    EXPECT(pad.bLeftTrigger == 0u);
    EXPECT(pad.sThumbLX == 0 && pad.sThumbLY == 0);
    EXPECT(pad.sThumbRX == 0 && pad.sThumbRY == 0);
}

void test_lmb_and_rmb_triggers() {
    vise_mnk::MnkMapper mapper{};
    vise_mnk::MnkConfig cfg{};

    {
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_lmb = true;
        const auto pad = mapper.update(in, cfg);
        EXPECT(pad.bRightTrigger == 255u);
        EXPECT(pad.bLeftTrigger == 0u);
        EXPECT((pad.wButtons & vise_mnk::kBtnX) == 0u);
        EXPECT(pad.wButtons == 0u);
    }

    {
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_rmb = true;
        const auto pad = mapper.update(in, cfg);
        EXPECT(pad.bLeftTrigger == 255u);
        EXPECT(pad.bRightTrigger == 0u);
        EXPECT(pad.wButtons == 0u);
    }

    {
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_look_active = false;
        in.mouse_buttons_allowed = false;
        in.mouse_lmb = true;
        in.mouse_rmb = true;
        const auto pad = mapper.update(in, cfg);
        EXPECT(pad.bRightTrigger == 0u);
        EXPECT(pad.bLeftTrigger == 0u);
    }
}

void test_wasd_cardinal_diagonal_and_walk() {
    vise_mnk::MnkMapper mapper{};
    vise_mnk::MnkConfig cfg{};

    {
        vise_mnk::MnkInputSnapshot in{};
        in.key_w = true;
        const auto pad = mapper.update(in, cfg);
        EXPECT(pad.sThumbLX == 0);
        EXPECT(pad.sThumbLY == 32767);
    }

    {
        vise_mnk::MnkInputSnapshot in{};
        in.key_w = true;
        in.key_d = true;
        const auto pad = mapper.update(in, cfg);
        EXPECT(pad.sThumbLX > 23100 && pad.sThumbLX < 23240);
        EXPECT(pad.sThumbLY > 23100 && pad.sThumbLY < 23240);
        const double mag = std::hypot(static_cast<double>(pad.sThumbLX), static_cast<double>(pad.sThumbLY));
        EXPECT(std::fabs(mag - 32767.0) < 5.0);
    }

    {
        vise_mnk::MnkInputSnapshot in{};
        in.key_w = true;
        in.key_s = true;
        in.key_a = true;
        in.key_d = true;
        const auto pad = mapper.update(in, cfg);
        EXPECT(pad.sThumbLX == 0);
        EXPECT(pad.sThumbLY == 0);
    }

    {
        vise_mnk::MnkInputSnapshot in{};
        in.key_w = true;
        in.key_left_alt = true;
        const auto pad = mapper.update(in, cfg);
        EXPECT(pad.sThumbLX == 0);
        EXPECT(pad.sThumbLY > 14500 && pad.sThumbLY < 15000);
    }
}

void test_all_face_bumper_stick_dpad_menu_bindings() {
    vise_mnk::MnkMapper mapper{};
    vise_mnk::MnkConfig cfg{};

    auto expect_btn = [&](auto setter, std::uint16_t expected_btn) {
        vise_mnk::MnkInputSnapshot in{};
        setter(in);
        const auto pad = mapper.update(in, cfg);
        EXPECT(pad.wButtons == expected_btn);
        EXPECT(pad.bLeftTrigger == 0u);
        EXPECT(pad.bRightTrigger == 0u);
    };

    expect_btn([](auto& s) { s.key_space = true; }, vise_mnk::kBtnX);
    expect_btn([](auto& s) { s.key_shift = true; }, vise_mnk::kBtnA);
    expect_btn([](auto& s) { s.key_enter = true; }, vise_mnk::kBtnA);
    expect_btn([](auto& s) { s.key_r = true; }, vise_mnk::kBtnB);
    expect_btn([](auto& s) { s.key_backspace = true; }, vise_mnk::kBtnB);
    expect_btn([](auto& s) { s.key_f = true; }, vise_mnk::kBtnY);
    expect_btn([](auto& s) { s.key_tab = true; }, vise_mnk::kBtnLeftShoulder);
    expect_btn([](auto& s) { s.key_q = true; }, vise_mnk::kBtnRightShoulder);
    expect_btn([](auto& s) { s.key_left_ctrl = true; }, vise_mnk::kBtnLeftThumb);
    expect_btn([](auto& s) { s.key_c = true; }, vise_mnk::kBtnRightThumb);
    expect_btn([](auto& s) { s.mouse_mmb = true; }, vise_mnk::kBtnRightThumb);
    expect_btn([](auto& s) { s.key_v = true; }, vise_mnk::kBtnBack);
    expect_btn([](auto& s) { s.key_esc = true; }, vise_mnk::kBtnStart);
    expect_btn([](auto& s) { s.key_p = true; }, vise_mnk::kBtnStart);
    expect_btn([](auto& s) { s.key_e = true; }, vise_mnk::kBtnDpadRight);
    expect_btn([](auto& s) { s.key_z = true; }, vise_mnk::kBtnDpadDown);
    expect_btn([](auto& s) { s.key_up = true; }, vise_mnk::kBtnDpadUp);
    expect_btn([](auto& s) { s.key_down = true; }, vise_mnk::kBtnDpadDown);
    expect_btn([](auto& s) { s.key_left = true; }, vise_mnk::kBtnDpadLeft);
    expect_btn([](auto& s) { s.key_right = true; }, vise_mnk::kBtnDpadRight);
}

void test_mouse_look_sensitivity_invert_and_radial_clamping() {
    vise_mnk::MnkConfig cfg{};
    cfg.sensitivity = 1.0f;
    cfg.aim_sens_mult = 0.60f;
    cfg.deadzone_comp = 0.0f;
    cfg.invert_y = false;

    {
        vise_mnk::MnkMapper mapper{};
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_look_active = true;
        in.mouse_dx = 10.0f;
        in.mouse_dy = -10.0f;
        const auto pad = mapper.update(in, cfg);
        EXPECT(pad.sThumbRX > 17000 && pad.sThumbRX < 19000);
        EXPECT(pad.sThumbRY > 17000 && pad.sThumbRY < 19000);

        in.mouse_dx = 0.0f;
        in.mouse_dy = 0.0f;
        const auto decayed = mapper.update(in, cfg);
        EXPECT(decayed.sThumbRX > 0 && decayed.sThumbRX < pad.sThumbRX);
        EXPECT(decayed.sThumbRY > 0 && decayed.sThumbRY < pad.sThumbRY);
    }

    {
        vise_mnk::MnkMapper mapper{};
        vise_mnk::MnkConfig inv_cfg = cfg;
        inv_cfg.invert_y = true;
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_look_active = true;
        in.mouse_dy = -10.0f;
        const auto pad = mapper.update(in, inv_cfg);
        EXPECT(pad.sThumbRY < -17000);
    }

    {
        vise_mnk::MnkMapper mapper{};
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_look_active = true;
        in.mouse_dx = 100000.0f;
        const auto px = mapper.update(in, cfg);
        EXPECT(px.sThumbRX == 32767);
        EXPECT(px.sThumbRY == 0);

        mapper.reset();
        in.mouse_dx = 0.0f;
        in.mouse_dy = 100000.0f;
        const auto py = mapper.update(in, cfg);
        EXPECT(py.sThumbRX == 0);
        EXPECT(py.sThumbRY == -32767);

        mapper.reset();
        in.mouse_dx = 100000.0f;
        in.mouse_dy = 100000.0f;
        const auto pd = mapper.update(in, cfg);
        const double mag = std::hypot(static_cast<double>(pd.sThumbRX), static_cast<double>(pd.sThumbRY));
        EXPECT(pd.sThumbRX > 23100 && pd.sThumbRX < 23240);
        EXPECT(pd.sThumbRY < -23100 && pd.sThumbRY > -23240);
        EXPECT(std::fabs(mag - 32767.0) < 5.0);

        mapper.reset();
        in.mouse_dx = 400.0f;
        in.mouse_dy = -100.0f;
        const auto p41 = mapper.update(in, cfg);
        const double mag41 = std::hypot(static_cast<double>(p41.sThumbRX), static_cast<double>(p41.sThumbRY));
        EXPECT(std::fabs(mag41 - 32767.0) < 5.0);
        const double ratio = static_cast<double>(p41.sThumbRX) / static_cast<double>(p41.sThumbRY);
        EXPECT(std::fabs(ratio - 4.0) < 0.01);
    }

    {
        vise_mnk::MnkMapper mapper{};
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_look_active = false;
        in.key_i = true;
        in.key_l = true;
        const auto pad = mapper.update(in, cfg);
        EXPECT(pad.sThumbRX > 23100 && pad.sThumbRX < 23240);
        EXPECT(pad.sThumbRY > 23100 && pad.sThumbRY < 23240);
    }
}

void test_ads_aim_sens_mult_scaling_and_clamping() {
    {
        vise_mnk::MnkConfig cfg{};
        cfg.deadzone_comp = 0.0f;
        EXPECT(std::fabs(cfg.aim_sens_mult - 0.60f) < 0.001f);

        vise_mnk::MnkMapper m_hip{};
        vise_mnk::MnkMapper m_ads{};
        vise_mnk::MnkInputSnapshot hip{};
        hip.mouse_look_active = true;
        hip.mouse_dx = 10.0f;

        vise_mnk::MnkInputSnapshot ads = hip;
        ads.mouse_rmb = true;

        const auto p_hip = m_hip.update(hip, cfg);
        const auto p_ads = m_ads.update(ads, cfg);
        EXPECT(p_ads.bLeftTrigger == 255u);
        EXPECT(p_hip.bLeftTrigger == 0u);
        const double ratio = static_cast<double>(p_ads.sThumbRX) / static_cast<double>(p_hip.sThumbRX);
        EXPECT(std::fabs(ratio - 0.60) < 0.01);
    }

    {
        vise_mnk::MnkConfig cfg{};
        cfg.deadzone_comp = 0.0f;
        cfg.aim_sens_mult = 9.0f;  

        vise_mnk::MnkMapper m_hip{};
        vise_mnk::MnkMapper m_ads{};
        vise_mnk::MnkInputSnapshot hip{};
        hip.mouse_look_active = true;
        hip.mouse_dx = 5.0f;
        vise_mnk::MnkInputSnapshot ads = hip;
        ads.mouse_rmb = true;

        const auto p_hip = m_hip.update(hip, cfg);
        const auto p_ads = m_ads.update(ads, cfg);
        const double ratio = static_cast<double>(p_ads.sThumbRX) / static_cast<double>(p_hip.sThumbRX);
        EXPECT(std::fabs(ratio - 1.50) < 0.01);
    }

    {
        vise_mnk::MnkConfig cfg{};
        cfg.deadzone_comp = 0.0f;
        cfg.aim_sens_mult = 0.01f;  

        vise_mnk::MnkMapper m_hip{};
        vise_mnk::MnkMapper m_ads{};
        vise_mnk::MnkInputSnapshot hip{};
        hip.mouse_look_active = true;
        hip.mouse_dx = 10.0f;
        vise_mnk::MnkInputSnapshot ads = hip;
        ads.mouse_rmb = true;

        const auto p_hip = m_hip.update(hip, cfg);
        const auto p_ads = m_ads.update(ads, cfg);
        const double ratio = static_cast<double>(p_ads.sThumbRX) / static_cast<double>(p_hip.sThumbRX);
        EXPECT(std::fabs(ratio - 0.15) < 0.01);
    }
}

void test_2d_radial_deadzone_compensation_and_zero_drift() {
    vise_mnk::MnkConfig cfg{};
    EXPECT(std::fabs(cfg.deadzone_comp - 0.14f) < 0.001f);

    {
        vise_mnk::MnkConfig max_dz = cfg;
        max_dz.deadzone_comp = 0.35f;
        vise_mnk::MnkMapper mapper{};
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_look_active = true;
        for (int i = 0; i < 10; ++i) {
            const auto pad = mapper.update(in, max_dz);
            EXPECT(pad.sThumbRX == 0);
            EXPECT(pad.sThumbRY == 0);
        }
    }

    {
        vise_mnk::MnkConfig micro_cfg{};
        micro_cfg.sensitivity = 0.25f;
        micro_cfg.aim_sens_mult = 0.30f;
        micro_cfg.deadzone_comp = 0.14f;

        vise_mnk::MnkMapper mapper{};
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_look_active = true;
        in.mouse_rmb = true;
        in.mouse_dx = 1.0f;
        in.mouse_dy = 0.0f;

        const auto pad = mapper.update(in, micro_cfg);
        const int min_dz_axis = static_cast<int>(std::lround(0.14 * 32767.0));
        EXPECT(pad.sThumbRX > min_dz_axis);
        EXPECT(pad.sThumbRY == 0);
    }

    {
        vise_mnk::MnkMapper m1{};
        vise_mnk::MnkInputSnapshot in1{};
        in1.mouse_look_active = true;
        in1.mouse_dx = 3.0f;
        in1.mouse_dy = -4.0f;  

        const auto p1 = m1.update(in1, cfg);
        const double mag1 = std::hypot(static_cast<double>(p1.sThumbRX), static_cast<double>(p1.sThumbRY));
        const double expected_raw_mag = 5.0 * static_cast<double>(vise_mnk::MnkMapper::kBaseMouseScale);
        const double expected_boosted = (0.14 + expected_raw_mag * (1.0 - 0.14)) * 32767.0;
        EXPECT(std::fabs(mag1 - expected_boosted) < 10.0);
        const double dir_ratio = static_cast<double>(p1.sThumbRX) / static_cast<double>(p1.sThumbRY);
        EXPECT(std::fabs(dir_ratio - 0.75) < 0.005);

        vise_mnk::MnkMapper m2{};
        vise_mnk::MnkInputSnapshot in2{};
        in2.mouse_look_active = true;
        in2.mouse_dx = 1.0f;
        in2.mouse_dy = 2.0f;  
        const auto p2 = m2.update(in2, cfg);
        EXPECT(p2.sThumbRX > 0);
        EXPECT(p2.sThumbRY < 0);
        const double ratio2 = static_cast<double>(p2.sThumbRX) / static_cast<double>(-p2.sThumbRY);
        EXPECT(std::fabs(ratio2 - 0.5) < 0.005);
    }

    {
        vise_mnk::MnkMapper m_small{};
        vise_mnk::MnkMapper m_med{};
        vise_mnk::MnkMapper m_large{};
        vise_mnk::MnkInputSnapshot s{};
        s.mouse_look_active = true;
        s.mouse_dx = 1.0f;
        const auto ps = m_small.update(s, cfg);
        s.mouse_dx = 6.0f;
        const auto pm = m_med.update(s, cfg);
        s.mouse_dx = 15.0f;
        const auto pl = m_large.update(s, cfg);
        EXPECT(ps.sThumbRX > 4500);
        EXPECT(pm.sThumbRX > ps.sThumbRX);
        EXPECT(pl.sThumbRX > pm.sThumbRX);
        EXPECT(pl.sThumbRX <= 32767);
    }
}

void test_low_fps_smooth_decay_reversal_and_nan_safety() {
    vise_mnk::MnkConfig cfg{};
    cfg.sensitivity = 1.0f;
    cfg.deadzone_comp = 0.14f;
    cfg.mouse_smoothing = 0.35f;

    {
        vise_mnk::MnkMapper mapper{};
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_look_active = true;
        in.mouse_dx = 10.0f;
        const auto p0 = mapper.update(in, cfg);
        EXPECT(p0.sThumbRX > 18000);

        in.mouse_dx = 0.0f;
        std::int16_t prev = p0.sThumbRX;
        for (int t = 1; t <= vise_mnk::MnkMapper::kMaxDecayTicks; ++t) {
            const auto pt = mapper.update(in, cfg);
            EXPECT(pt.sThumbRX >= 0 && pt.sThumbRX < prev);
            prev = pt.sThumbRX;
        }
        const auto p_stop = mapper.update(in, cfg);
        EXPECT(p_stop.sThumbRX == 0);
        EXPECT(p_stop.sThumbRY == 0);
    }

    {
        vise_mnk::MnkMapper mapper{};
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_look_active = true;
        in.mouse_dx = 15.0f;
        const auto p_right = mapper.update(in, cfg);
        EXPECT(p_right.sThumbRX > 20000);

        in.mouse_dx = -4.0f;
        const auto p_left = mapper.update(in, cfg);
        EXPECT(p_left.sThumbRX < -4500);
    }

    {
        vise_mnk::MnkConfig raw_cfg = cfg;
        raw_cfg.mouse_smoothing = 0.0f;
        vise_mnk::MnkMapper mapper{};
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_look_active = true;
        in.mouse_dx = 10.0f;
        const auto p0 = mapper.update(in, raw_cfg);
        EXPECT(p0.sThumbRX > 18000);

        in.mouse_dx = 0.0f;
        const auto p1 = mapper.update(in, raw_cfg);
        EXPECT(p1.sThumbRX == 0 && p1.sThumbRY == 0);
    }

    {
        vise_mnk::MnkMapper mapper{};
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_look_active = true;
        in.mouse_dx = std::numeric_limits<float>::quiet_NaN();
        in.mouse_dy = std::numeric_limits<float>::infinity();
        const auto p_bad = mapper.update(in, cfg);
        EXPECT(p_bad.sThumbRX == 0 && p_bad.sThumbRY == 0);

        in.mouse_dx = 5.0f;
        in.mouse_dy = 0.0f;
        const auto p_ok = mapper.update(in, cfg);
        EXPECT(p_ok.sThumbRX > 10000);
    }
}

void test_menu_open_unfocused_and_disabled_suppression() {
    vise_mnk::MnkMapper mapper{};
    vise_mnk::MnkConfig cfg{};

    {
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_look_active = true;
        in.mouse_dx = 12.0f;
        const auto pad = mapper.update(in, cfg);
        EXPECT(pad.sThumbRX > 0);
    }

    {
        vise_mnk::MnkInputSnapshot in{};
        in.menu_open = true;
        in.mouse_look_active = true;
        in.key_w = true;
        in.key_x = true;
        in.key_enter = true;
        in.key_up = true;
        in.mouse_lmb = true;
        in.mouse_rmb = true;
        in.mouse_dx = 15.0f;
        const auto pad = mapper.update(in, cfg);
        EXPECT(pad == vise_mnk::VirtualGamepad{});
    }

    {
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_look_active = true;
        const auto pad = mapper.update(in, cfg);
        EXPECT(pad == vise_mnk::VirtualGamepad{});
    }

    {
        vise_mnk::MnkInputSnapshot in{};
        in.focused = false;
        in.key_w = true;
        in.key_x = true;
        in.mouse_lmb = true;
        const auto pad = mapper.update(in, cfg);
        EXPECT(pad == vise_mnk::VirtualGamepad{});
    }

    {
        vise_mnk::MnkConfig off_cfg{};
        off_cfg.enabled = false;
        vise_mnk::MnkInputSnapshot in{};
        in.key_w = true;
        in.key_x = true;
        in.mouse_lmb = true;
        const auto pad = mapper.update(in, off_cfg);
        EXPECT(pad == vise_mnk::VirtualGamepad{});
    }
}

void test_mouse_wheel_pulses() {
    {
        vise_mnk::MnkMapper mapper{};
        vise_mnk::MnkConfig def_cfg{};
        EXPECT(def_cfg.mouse_wheel_enabled == false);

        vise_mnk::MnkInputSnapshot in{};
        in.mouse_wheel = 1;
        const auto p_up = mapper.update(in, def_cfg);
        EXPECT(p_up.wButtons == 0u);

        in.mouse_wheel = -1;
        const auto p_dn = mapper.update(in, def_cfg);
        EXPECT(p_dn.wButtons == 0u);
    }

    {
        vise_mnk::MnkMapper mapper{};
        vise_mnk::MnkConfig cfg{};
        cfg.mouse_wheel_enabled = true;

        vise_mnk::MnkInputSnapshot in{};
        in.mouse_wheel = 1;
        for (int t = 0; t < vise_mnk::MnkMapper::kWheelPulseTicks; ++t) {
            const auto p = mapper.update(in, cfg);
            EXPECT((p.wButtons & vise_mnk::kBtnDpadUp) != 0u);
            EXPECT((p.wButtons & vise_mnk::kBtnDpadDown) == 0u);
            in.mouse_wheel = 0;
        }
        const auto p_done = mapper.update(in, cfg);
        EXPECT(p_done.wButtons == 0u);

        in.mouse_wheel = -1;
        const auto p_dn1 = mapper.update(in, cfg);
        EXPECT((p_dn1.wButtons & vise_mnk::kBtnDpadDown) != 0u);

        cfg.mouse_wheel_enabled = false;
        in.mouse_wheel = 0;
        const auto p_cancel = mapper.update(in, cfg);
        EXPECT(p_cancel.wButtons == 0u);
    }
}

void test_ini_config_parsing_serialization_and_file_roundtrip() {
    const vise_mnk::MnkConfig def{};
    EXPECT(def.enabled == true);
    EXPECT(def.mouse_look_on_start == false);
    EXPECT(std::fabs(def.sensitivity - 1.00f) < 0.001f);
    EXPECT(std::fabs(def.aim_sens_mult - 0.60f) < 0.001f);
    EXPECT(std::fabs(def.deadzone_comp - 0.14f) < 0.001f);
    EXPECT(std::fabs(def.mouse_smoothing - 0.35f) < 0.001f);
    EXPECT(def.invert_y == false);
    EXPECT(std::fabs(def.walk_scale - 0.45f) < 0.001f);
    EXPECT(def.mouse_wheel_enabled == false);

    const char* sample =
        "# comment\n"
        "[vise-mnk]\n"
        "enabled = 1\n"
        "mouse_look_on_start = true ; inline comment\n"
        "sensitivity = 1.75\n"
        "aim_sens_mult = 0.50\n"
        "deadzone_comp = 0.18\n"
        "mouse_smoothing = 0.25\n"
        "invert_y = yes\n"
        "walk_scale = 0.40\n"
        "mouse_wheel_enabled = on\n";

    const auto parsed = vise_mnk::parse_config_text(sample);
    EXPECT(parsed.enabled == true);
    EXPECT(parsed.mouse_look_on_start == true);
    EXPECT(std::fabs(parsed.sensitivity - 1.75f) < 0.001f);
    EXPECT(std::fabs(parsed.aim_sens_mult - 0.50f) < 0.001f);
    EXPECT(std::fabs(parsed.deadzone_comp - 0.18f) < 0.001f);
    EXPECT(std::fabs(parsed.mouse_smoothing - 0.25f) < 0.001f);
    EXPECT(parsed.invert_y == true);
    EXPECT(std::fabs(parsed.walk_scale - 0.40f) < 0.001f);
    EXPECT(parsed.mouse_wheel_enabled == true);

    const std::string text = vise_mnk::serialize_mnk_config(parsed);
    const auto reparsed = vise_mnk::parse_config_text(text);
    EXPECT(reparsed.enabled == parsed.enabled);
    EXPECT(reparsed.mouse_look_on_start == parsed.mouse_look_on_start);
    EXPECT(std::fabs(reparsed.sensitivity - parsed.sensitivity) < 0.01f);
    EXPECT(std::fabs(reparsed.aim_sens_mult - parsed.aim_sens_mult) < 0.01f);
    EXPECT(std::fabs(reparsed.deadzone_comp - parsed.deadzone_comp) < 0.01f);
    EXPECT(std::fabs(reparsed.mouse_smoothing - parsed.mouse_smoothing) < 0.01f);
    EXPECT(reparsed.invert_y == parsed.invert_y);
    EXPECT(std::fabs(reparsed.walk_scale - parsed.walk_scale) < 0.01f);
    EXPECT(reparsed.mouse_wheel_enabled == parsed.mouse_wheel_enabled);

    const auto legacy = vise_mnk::parse_config_text(
        "aim_sensitivity = 0.72\n"
        "wheel_dpad = true\n");
    EXPECT(std::fabs(legacy.aim_sens_mult - 0.72f) < 0.001f);
    EXPECT(legacy.mouse_wheel_enabled == true);

    const auto clamped = vise_mnk::parse_config_text(
        "sensitivity = 999.0\n"
        "aim_sens_mult = -5.0\n"
        "deadzone_comp = 0.99\n"
        "mouse_smoothing = 4.2\n"
        "walk_scale = bogus\n");
    EXPECT(std::fabs(clamped.sensitivity - vise_mnk::kSensitivityMax) < 0.001f);
    EXPECT(std::fabs(clamped.aim_sens_mult - vise_mnk::kAimSensMultMin) < 0.001f);
    EXPECT(std::fabs(clamped.deadzone_comp - vise_mnk::kDeadzoneCompMax) < 0.001f);
    EXPECT(std::fabs(clamped.mouse_smoothing - vise_mnk::kMouseSmoothingMax) < 0.001f);
    EXPECT(std::fabs(clamped.walk_scale - vise_mnk::kWalkScaleDefault) < 0.001f);

    const auto clamped_low_high = vise_mnk::parse_config_text(
        "sensitivity = -1.0\n"
        "aim_sens_mult = 5.0\n"
        "deadzone_comp = -0.5\n"
        "mouse_smoothing = -0.2\n"
        "walk_scale = 0.01\n");
    EXPECT(std::fabs(clamped_low_high.sensitivity - vise_mnk::kSensitivityMin) < 0.001f);
    EXPECT(std::fabs(clamped_low_high.aim_sens_mult - vise_mnk::kAimSensMultMax) < 0.001f);
    EXPECT(std::fabs(clamped_low_high.deadzone_comp - vise_mnk::kDeadzoneCompMin) < 0.001f);
    EXPECT(std::fabs(clamped_low_high.mouse_smoothing - vise_mnk::kMouseSmoothingMin) < 0.001f);
    EXPECT(std::fabs(clamped_low_high.walk_scale - vise_mnk::kWalkScaleMin) < 0.001f);

    std::error_code ec;
    const auto tmp_path = std::filesystem::temp_directory_path(ec) / "vise_mnk_unit_test_roundtrip.ini";
    if (!ec) {
        EXPECT(vise_mnk::save_mnk_config(tmp_path, parsed));
        bool found = false;
        const auto loaded = vise_mnk::load_mnk_config(tmp_path, &found);
        EXPECT(found);
        EXPECT(loaded.enabled == parsed.enabled);
        EXPECT(std::fabs(loaded.sensitivity - parsed.sensitivity) < 0.01f);
        EXPECT(std::fabs(loaded.aim_sens_mult - parsed.aim_sens_mult) < 0.01f);
        EXPECT(std::fabs(loaded.deadzone_comp - parsed.deadzone_comp) < 0.01f);
        EXPECT(std::fabs(loaded.mouse_smoothing - parsed.mouse_smoothing) < 0.01f);
        EXPECT(loaded.invert_y == parsed.invert_y);
        EXPECT(loaded.mouse_wheel_enabled == parsed.mouse_wheel_enabled);
        std::filesystem::remove(tmp_path, ec);
    }
}

void test_sdl3_button_mapping_all_14_buttons() {
    struct MappingCase {
        std::uint16_t xinput_bit;
        int sdl_index;
    };
    constexpr MappingCase kCases[] = {
        {vise_mnk::kBtnA,             vise_mnk::kSdlBtnSouth},
        {vise_mnk::kBtnB,             vise_mnk::kSdlBtnEast},
        {vise_mnk::kBtnX,             vise_mnk::kSdlBtnWest},
        {vise_mnk::kBtnY,             vise_mnk::kSdlBtnNorth},
        {vise_mnk::kBtnBack,          vise_mnk::kSdlBtnBack},
        {vise_mnk::kBtnStart,         vise_mnk::kSdlBtnStart},
        {vise_mnk::kBtnLeftThumb,     vise_mnk::kSdlBtnLeftStick},
        {vise_mnk::kBtnRightThumb,    vise_mnk::kSdlBtnRightStick},
        {vise_mnk::kBtnLeftShoulder,  vise_mnk::kSdlBtnLeftShoulder},
        {vise_mnk::kBtnRightShoulder, vise_mnk::kSdlBtnRightShoulder},
        {vise_mnk::kBtnDpadUp,        vise_mnk::kSdlBtnDpadUp},
        {vise_mnk::kBtnDpadDown,      vise_mnk::kSdlBtnDpadDown},
        {vise_mnk::kBtnDpadLeft,      vise_mnk::kSdlBtnDpadLeft},
        {vise_mnk::kBtnDpadRight,     vise_mnk::kSdlBtnDpadRight},
    };

    for (const auto& c : kCases) {
        vise_mnk::VirtualGamepad pad{};
        pad.wButtons = c.xinput_bit;
        const auto sdl = vise_mnk::xinput_to_sdl_state(pad);
        for (int i = 0; i < static_cast<int>(vise_mnk::kSdlButtonCount); ++i) {
            EXPECT(sdl.buttons[static_cast<std::size_t>(i)] == (i == c.sdl_index));
        }
        EXPECT(!sdl.buttons[vise_mnk::kSdlBtnGuide]);
    }
}

void test_sdl3_axis_y_polarity_and_triggers() {
    vise_mnk::MnkMapper mapper{};
    vise_mnk::MnkConfig cfg{};
    cfg.deadzone_comp = 0.0f;

    {
        vise_mnk::MnkInputSnapshot in{};
        in.key_w = true;
        const auto sdl = vise_mnk::xinput_to_sdl_state(mapper.update(in, cfg));
        EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisLeftX] == 0);
        EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisLeftY] == -32767);
        EXPECT(sdl.virtual_axes[vise_mnk::kSdlAxisLeftY] == -32767);
    }

    {
        vise_mnk::MnkInputSnapshot in{};
        in.key_s = true;
        const auto sdl = vise_mnk::xinput_to_sdl_state(mapper.update(in, cfg));
        EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisLeftY] == 32767);
        EXPECT(sdl.virtual_axes[vise_mnk::kSdlAxisLeftY] == 32767);
    }

    {
        vise_mnk::MnkInputSnapshot in{};
        in.key_d = true;
        const auto sdl = vise_mnk::xinput_to_sdl_state(mapper.update(in, cfg));
        EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisLeftX] == 32767);
        EXPECT(sdl.virtual_axes[vise_mnk::kSdlAxisLeftX] == 32767);
    }

    {
        mapper.reset();
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_look_active = true;
        in.mouse_dx = 10.0f;
        in.mouse_dy = -10.0f;
        const auto sdl = vise_mnk::xinput_to_sdl_state(mapper.update(in, cfg));
        EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisRightX] > 17000);
        EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisRightY] < -17000);
        EXPECT(sdl.virtual_axes[vise_mnk::kSdlAxisRightY] == sdl.gamepad_axes[vise_mnk::kSdlAxisRightY]);
    }

    {
        mapper.reset();
        vise_mnk::MnkConfig inv = cfg;
        inv.invert_y = true;
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_look_active = true;
        in.mouse_dy = -10.0f;
        const auto sdl = vise_mnk::xinput_to_sdl_state(mapper.update(in, inv));
        EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisRightY] > 17000);
    }

    EXPECT(vise_mnk::negate_stick_axis(-32768) == 32767);
    EXPECT(vise_mnk::negate_stick_axis(32767) == -32767);
    EXPECT(vise_mnk::negate_stick_axis(0) == 0);

    EXPECT(vise_mnk::trigger_byte_to_sdl_gamepad_axis(0u) == 0);
    EXPECT(vise_mnk::trigger_byte_to_sdl_gamepad_axis(128u) == 16448);
    EXPECT(vise_mnk::trigger_byte_to_sdl_gamepad_axis(255u) == 32767);

    EXPECT(vise_mnk::trigger_byte_to_sdl_virtual_axis(0u) == -32768);
    EXPECT(vise_mnk::trigger_byte_to_sdl_virtual_axis(128u) == 128);
    EXPECT(vise_mnk::trigger_byte_to_sdl_virtual_axis(255u) == 32767);
}

void test_sdl3_x_qte_fix_and_lmb_rmb_triggers() {
    vise_mnk::MnkMapper mapper{};
    vise_mnk::MnkConfig cfg{};

    {
        vise_mnk::MnkInputSnapshot in{};
        in.key_x = true;
        const auto sdl = vise_mnk::xinput_to_sdl_state(mapper.update(in, cfg));
        EXPECT(sdl.buttons[vise_mnk::kSdlBtnWest]);
        EXPECT(!sdl.buttons[vise_mnk::kSdlBtnSouth]);
        EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisRightTrigger] == 0);
        EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisLeftTrigger] == 0);
        EXPECT(sdl.virtual_axes[vise_mnk::kSdlAxisRightTrigger] == -32768);
        EXPECT(sdl.virtual_axes[vise_mnk::kSdlAxisLeftTrigger] == -32768);
    }

    {
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_lmb = true;
        const auto sdl = vise_mnk::xinput_to_sdl_state(mapper.update(in, cfg));
        EXPECT(!sdl.buttons[vise_mnk::kSdlBtnWest]);
        EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisRightTrigger] == 32767);
        EXPECT(sdl.virtual_axes[vise_mnk::kSdlAxisRightTrigger] == 32767);
        EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisLeftTrigger] == 0);
        EXPECT(sdl.virtual_axes[vise_mnk::kSdlAxisLeftTrigger] == -32768);
    }

    {
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_rmb = true;
        const auto sdl = vise_mnk::xinput_to_sdl_state(mapper.update(in, cfg));
        EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisLeftTrigger] == 32767);
        EXPECT(sdl.virtual_axes[vise_mnk::kSdlAxisLeftTrigger] == 32767);
        EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisRightTrigger] == 0);
        EXPECT(sdl.virtual_axes[vise_mnk::kSdlAxisRightTrigger] == -32768);
    }
}

void test_sdl3_menu_suppression_zeroes_state() {
    vise_mnk::MnkMapper mapper{};
    vise_mnk::MnkConfig cfg{};

    vise_mnk::MnkInputSnapshot in{};
    in.menu_open = true;
    in.mouse_look_active = true;
    in.key_w = true;
    in.key_x = true;
    in.key_shift = true;
    in.mouse_lmb = true;
    in.mouse_rmb = true;
    in.mouse_dx = 25.0f;
    in.mouse_dy = -25.0f;

    const auto sdl = vise_mnk::xinput_to_sdl_state(mapper.update(in, cfg));
    for (std::size_t i = 0u; i < vise_mnk::kSdlButtonCount; ++i) {
        EXPECT(!sdl.buttons[i]);
    }
    EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisLeftX] == 0);
    EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisLeftY] == 0);
    EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisRightX] == 0);
    EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisRightY] == 0);
    EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisLeftTrigger] == 0);
    EXPECT(sdl.gamepad_axes[vise_mnk::kSdlAxisRightTrigger] == 0);
    EXPECT(sdl.virtual_axes[vise_mnk::kSdlAxisLeftTrigger] == -32768);
    EXPECT(sdl.virtual_axes[vise_mnk::kSdlAxisRightTrigger] == -32768);
}

void test_sdl3_version_formatting() {
    char buf[32]{};
    vise_mnk::format_sdl_version(3004022, buf, sizeof(buf));
    EXPECT(std::string(buf) == "3.4.22");
    vise_mnk::format_sdl_version(3002008, buf, sizeof(buf));
    EXPECT(std::string(buf) == "3.2.8");
    vise_mnk::format_sdl_version(0, buf, sizeof(buf));
    EXPECT(std::string(buf) == "0.0.0");
}

void test_ini_bom_sections_overflow_and_paths() {
    {
        const std::string bom_section =
            "\xEF\xBB\xBF[VISE-MNK]\r\n"
            "enabled = 0\r\n"
            "sensitivity = 2.25\r\n";
        const auto cfg = vise_mnk::parse_config_text(bom_section);
        EXPECT(cfg.enabled == false);
        EXPECT(std::fabs(cfg.sensitivity - 2.25f) < 0.001f);
    }

    {
        const std::string bom_key = "\xEF\xBB\xBF""enabled = 0\nsensitivity = 1.50\n";
        const auto cfg = vise_mnk::parse_config_text(bom_key);
        EXPECT(cfg.enabled == false);
        EXPECT(std::fabs(cfg.sensitivity - 1.50f) < 0.001f);
    }

    {
        const char* multi_sec =
            "sensitivity = 1.20\n"
            "[other]\n"
            "enabled = 0\n"
            "sensitivity = 4.90\n"
            "[unclosed\n"
            "invert_y = 1\n"
            "[vise-mnk] trailing_junk\n"
            "walk_scale = 0.75\n"
            "[vise-mnk] # inline comment\n"
            "aim_sens_mult = 0.85\n";
        const auto cfg = vise_mnk::parse_config_text(multi_sec);
        EXPECT(cfg.enabled == true);
        EXPECT(cfg.invert_y == false);
        EXPECT(std::fabs(cfg.sensitivity - 1.20f) < 0.001f);
        EXPECT(std::fabs(cfg.walk_scale - vise_mnk::kWalkScaleDefault) < 0.001f);
        EXPECT(std::fabs(cfg.aim_sens_mult - 0.85f) < 0.001f);
    }

    {
        const char* huge_ini =
            "sensitivity = 999999999999999999999999999999999999999999999\n"
            "aim_sens_mult = -999999999999999999999999999999999999999999999\n"
            "deadzone_comp = 999999999999999999999999999999999999999999999abc\n"
            "mouse_smoothing = NaN\n"
            "walk_scale = inf\n";
        const auto cfg = vise_mnk::parse_config_text(huge_ini);
        EXPECT(std::fabs(cfg.sensitivity - vise_mnk::kSensitivityMax) < 0.001f);
        EXPECT(std::fabs(cfg.aim_sens_mult - vise_mnk::kAimSensMultMin) < 0.001f);
        EXPECT(std::fabs(cfg.deadzone_comp - vise_mnk::kDeadzoneCompDefault) < 0.001f);
        EXPECT(std::fabs(cfg.mouse_smoothing - vise_mnk::kMouseSmoothingDefault) < 0.001f);
        EXPECT(std::fabs(cfg.walk_scale - vise_mnk::kWalkScaleDefault) < 0.001f);
    }

    {
        EXPECT(vise_mnk::detail::format_fixed_2(std::numeric_limits<float>::quiet_NaN()) == "0.00");
        EXPECT(vise_mnk::detail::format_fixed_2(std::numeric_limits<float>::infinity()) == "0.00");
        EXPECT(vise_mnk::detail::format_fixed_2(-std::numeric_limits<float>::infinity()) == "0.00");
        EXPECT(vise_mnk::detail::format_fixed_2(1e30f) == "1000000000000000.00");
        EXPECT(vise_mnk::detail::format_fixed_2(-1e30f) == "-1000000000000000.00");
    }

    {
        vise_mnk::MnkConfig bad{};
        bad.sensitivity = std::numeric_limits<float>::quiet_NaN();
        bad.aim_sens_mult = std::numeric_limits<float>::infinity();
        bad.deadzone_comp = -std::numeric_limits<float>::infinity();
        bad.mouse_smoothing = std::numeric_limits<float>::quiet_NaN();
        bad.walk_scale = std::numeric_limits<float>::quiet_NaN();

        const auto fixed = vise_mnk::clamp_mnk_config(bad);
        EXPECT(std::fabs(fixed.sensitivity - vise_mnk::kSensitivityDefault) < 0.001f);
        EXPECT(std::fabs(fixed.aim_sens_mult - vise_mnk::kAimSensMultDefault) < 0.001f);
        EXPECT(std::fabs(fixed.deadzone_comp - vise_mnk::kDeadzoneCompDefault) < 0.001f);
        EXPECT(std::fabs(fixed.mouse_smoothing - vise_mnk::kMouseSmoothingDefault) < 0.001f);
        EXPECT(std::fabs(fixed.walk_scale - vise_mnk::kWalkScaleDefault) < 0.001f);

        vise_mnk::MnkMapper mapper{};
        vise_mnk::MnkInputSnapshot in{};
        in.mouse_look_active = true;
        in.mouse_dx = std::numeric_limits<float>::max();
        in.mouse_dy = -std::numeric_limits<float>::max();
        const auto pad = mapper.update(in, bad);
        const double mag = std::hypot(static_cast<double>(pad.sThumbRX), static_cast<double>(pad.sThumbRY));
        EXPECT(pad.sThumbRX > 23100 && pad.sThumbRX < 23240);
        EXPECT(pad.sThumbRY > 23100 && pad.sThumbRY < 23240);
        EXPECT(std::fabs(mag - 32767.0) < 5.0);
    }

    {
        EXPECT(vise_mnk::resolve_base_dir("/game/plugins") == std::filesystem::path("/game"));
        EXPECT(vise_mnk::resolve_base_dir("/game/plugins/") == std::filesystem::path("/game"));
        EXPECT(vise_mnk::resolve_base_dir("/game/Plugins/") == std::filesystem::path("/game"));
        EXPECT(vise_mnk::resolve_base_dir("/game/mods/") == std::filesystem::path("/game/mods"));
        EXPECT(vise_mnk::resolve_base_dir("/") == std::filesystem::path("/"));
        EXPECT(vise_mnk::resolve_base_dir("plugins") == std::filesystem::path("plugins"));
    }
}

void test_native_mnk_runner_auto_standby() {
    using vise_mnk::NativeMnkRunnerProbe;

    const char* reason = nullptr;
    EXPECT(vise_mnk::should_auto_standby_for_native_runner(
        false, NativeMnkRunnerProbe{"larp.exe", false, false}, &reason));
    EXPECT(reason != nullptr);

    EXPECT(vise_mnk::should_auto_standby_for_native_runner(
        false, NativeMnkRunnerProbe{"LARPSLOP.EXE", false, false}, &reason));
    EXPECT(vise_mnk::should_auto_standby_for_native_runner(
        false, NativeMnkRunnerProbe{"custom_runner.exe", true, false}, &reason));
    EXPECT(vise_mnk::should_auto_standby_for_native_runner(
        false, NativeMnkRunnerProbe{"custom_runner.exe", false, true}, &reason));

    EXPECT(!vise_mnk::should_auto_standby_for_native_runner(
        true, NativeMnkRunnerProbe{"larp.exe", true, true}, &reason));
    EXPECT(reason != nullptr);

    EXPECT(!vise_mnk::should_auto_standby_for_native_runner(
        false, NativeMnkRunnerProbe{"vesper.exe", false, false}, &reason));
    EXPECT(reason == nullptr);
    EXPECT(!vise_mnk::should_auto_standby_for_native_runner(
        false, NativeMnkRunnerProbe{"revictory.exe", false, false}, &reason));
    EXPECT(reason == nullptr);

    bool explicit_flag = true;
    (void)vise_mnk::parse_config_text("[vise-mnk]\nsensitivity = 1.50\n", &explicit_flag);
    EXPECT(!explicit_flag);

    (void)vise_mnk::parse_config_text("[vise-mnk]\nenabled = 1\n", &explicit_flag);
    EXPECT(explicit_flag);
}

}  

int main() {
    test_x_key_fixes_qte_and_never_fires_trigger();
    test_lmb_and_rmb_triggers();
    test_wasd_cardinal_diagonal_and_walk();
    test_all_face_bumper_stick_dpad_menu_bindings();
    test_mouse_look_sensitivity_invert_and_radial_clamping();
    test_ads_aim_sens_mult_scaling_and_clamping();
    test_2d_radial_deadzone_compensation_and_zero_drift();
    test_low_fps_smooth_decay_reversal_and_nan_safety();
    test_menu_open_unfocused_and_disabled_suppression();
    test_mouse_wheel_pulses();
    test_ini_config_parsing_serialization_and_file_roundtrip();
    test_sdl3_button_mapping_all_14_buttons();
    test_sdl3_axis_y_polarity_and_triggers();
    test_sdl3_x_qte_fix_and_lmb_rmb_triggers();
    test_sdl3_menu_suppression_zeroes_state();
    test_sdl3_version_formatting();
    test_ini_bom_sections_overflow_and_paths();
    test_native_mnk_runner_auto_standby();

    if (g_failures > 0) {
        std::fprintf(stderr, "vise_mnk_tests FAILED (%d failure(s))\n", g_failures);
        return 1;
    }
    std::puts("vise_mnk_tests PASS");
    return 0;
}
