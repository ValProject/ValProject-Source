
#include <vise.h>

#include <atomic>
#include <cstdint>
#include <cstring>

#ifdef _WIN32
#  ifndef WIN32_LEAN_AND_MEAN
#    define WIN32_LEAN_AND_MEAN
#  endif
#  include <windows.h>
#endif

#ifdef __cplusplus
extern "C" {
#endif

#define VISE_MENU_EXT_ABI_MAJOR 1
#define VISE_MENU_EXT_ABI_MINOR 0

typedef uint64_t vise_menu_ext_handle_t;

typedef void (VISE_CALL *vise_menu_action_fn)(void* user);
typedef void (VISE_CALL *vise_menu_toggle_fn)(void* user, int32_t enabled);

typedef struct vise_menu_ext_v1 {
    uint32_t size;
    uint16_t abi_major;
    uint16_t abi_minor;

    vise_status_t (VISE_CALL *register_submenu)(
        const char* page_id,
        const char* title,
        const char* description,
        vise_menu_ext_handle_t* out_handle);

    vise_status_t (VISE_CALL *unregister_submenu)(
        vise_menu_ext_handle_t handle);

    vise_status_t (VISE_CALL *register_action)(
        const char* page_id,
        const char* label,
        const char* description,
        vise_menu_action_fn fn,
        void* user,
        vise_menu_ext_handle_t* out_handle);

    vise_status_t (VISE_CALL *register_toggle)(
        const char* page_id,
        const char* label,
        const char* description,
        int32_t initial_value,
        vise_menu_toggle_fn fn,
        void* user,
        vise_menu_ext_handle_t* out_handle);

    vise_status_t (VISE_CALL *unregister_item)(
        vise_menu_ext_handle_t handle);

    vise_status_t (VISE_CALL *set_toggle_state)(
        vise_menu_ext_handle_t handle,
        int32_t enabled);
} vise_menu_ext_v1;

typedef const vise_menu_ext_v1* (VISE_CALL *vise_menu_get_ext_v1_fn)(void);

static inline int vise_menu_ext_compatible(const vise_menu_ext_v1* ext)
{
    if (!ext || ext->size < sizeof(vise_menu_ext_v1))
        return 0;
    if (ext->abi_major != VISE_MENU_EXT_ABI_MAJOR)
        return 0;
    return 1;
}

#ifdef __cplusplus
}
#endif

namespace {

constexpr const char* kPluginName    = "custom-menu-sample";
constexpr const char* kPluginVersion = "1.0.0";
constexpr const char* kPluginAuthor  = "VISE";
constexpr const char* kSubmenuId     = "sdk_sample_mod";

struct PluginState {
    const vise_host_api_v1* host = nullptr;
    vise_handle_t tick_handle{};

    const vise_menu_ext_v1* menu_ext = nullptr;
    vise_menu_ext_handle_t submenu_handle = 0;
    vise_menu_ext_handle_t toggle_handle  = 0;
    vise_menu_ext_handle_t action_handle  = 0;
    bool menu_attached = false;
    bool warned_no_menu = false;
    double menu_retry_elapsed = 0.0;

    std::atomic<bool> turbo_enabled{false};
    std::atomic<uint32_t> pending_resets{0};
    double active_seconds = 0.0;
};

PluginState g_state{};

vise_str_view_t make_view(const char* text) noexcept
{
    return vise_str_view_t{text, text ? std::strlen(text) : 0u};
}

void log_msg(const vise_host_api_v1* host, vise_log_level_t level, const char* msg) noexcept
{
    if (host && host->log) {
        host->log(host->ctx, level, make_view(msg));
    }
}

const vise_menu_ext_v1* resolve_menu_ext() noexcept
{
#ifdef _WIN32
    HMODULE menu_mod = GetModuleHandleW(L"vise-menu.asi");
    if (!menu_mod) {
        return nullptr;
    }
    auto get_ext = reinterpret_cast<vise_menu_get_ext_v1_fn>(
        GetProcAddress(menu_mod, "vise_menu_get_ext_v1"));
    if (!get_ext) {
        return nullptr;
    }
    const vise_menu_ext_v1* ext = get_ext();
    if (!vise_menu_ext_compatible(ext)) {
        return nullptr;
    }
    if (!ext->register_submenu || !ext->unregister_submenu ||
        !ext->register_action || !ext->register_toggle ||
        !ext->unregister_item || !ext->set_toggle_state) {
        return nullptr;
    }
    return ext;
#else
    return nullptr;
#endif
}

void VISE_CALL on_turbo_toggle(void* user, int32_t enabled)
{
    auto* st = static_cast<PluginState*>(user);
    if (!st) {
        return;
    }
    const bool is_on = (enabled != 0);
    st->turbo_enabled.store(is_on, std::memory_order_relaxed);
    log_msg(st->host, VISE_LOG_INFO,
            is_on ? "[custom-menu-sample] Turbo Mode toggled ON"
                  : "[custom-menu-sample] Turbo Mode toggled OFF");
}

void VISE_CALL on_reset_action(void* user)
{
    auto* st = static_cast<PluginState*>(user);
    if (!st) {
        return;
    }
    st->pending_resets.fetch_add(1u, std::memory_order_acq_rel);
    log_msg(st->host, VISE_LOG_INFO, "[custom-menu-sample] Reset requested from menu");
}

bool try_attach_menu(PluginState& st) noexcept
{
    if (st.menu_attached) {
        return true;
    }

    const vise_menu_ext_v1* ext = resolve_menu_ext();
    if (!ext) {
        return false;
    }

    vise_menu_ext_handle_t sub_h = 0;
    if (ext->register_submenu(
            kSubmenuId,
            "SDK Sample Mod",
            "Mounted via C11 vise_menu_ext_v1 without a custom D3D11 overlay.",
            &sub_h) != VISE_OK) {
        return false;
    }

    vise_menu_ext_handle_t tog_h = 0;
    const int32_t initial_turbo = st.turbo_enabled.load(std::memory_order_relaxed) ? 1 : 0;
    if (ext->register_toggle(
            kSubmenuId,
            "Turbo Mode",
            "Example toggle synced between overlay callbacks and script tick.",
            initial_turbo,
            &on_turbo_toggle,
            &st,
            &tog_h) != VISE_OK) {
        ext->unregister_submenu(sub_h);
        return false;
    }

    vise_menu_ext_handle_t act_h = 0;
    if (ext->register_action(
            kSubmenuId,
            "Reset Mod State",
            "Resets counters and turns Turbo Mode OFF on the next script tick.",
            &on_reset_action,
            &st,
            &act_h) != VISE_OK) {
        ext->unregister_item(tog_h);
        ext->unregister_submenu(sub_h);
        return false;
    }

    st.menu_ext = ext;
    st.submenu_handle = sub_h;
    st.toggle_handle = tog_h;
    st.action_handle = act_h;
    st.menu_attached = true;

    log_msg(st.host, VISE_LOG_INFO,
            "[custom-menu-sample] Mounted under vise-menu -> Extensions & Custom Menus");
    return true;
}

void detach_menu(PluginState& st) noexcept
{
    if (!st.menu_attached) {
        return;
    }

    const vise_menu_ext_v1* ext = resolve_menu_ext();
    if (ext && ext == st.menu_ext) {
        if (st.action_handle != 0) {
            ext->unregister_item(st.action_handle);
        }
        if (st.toggle_handle != 0) {
            ext->unregister_item(st.toggle_handle);
        }
        if (st.submenu_handle != 0) {
            ext->unregister_submenu(st.submenu_handle);
        }
    }

    st.menu_ext = nullptr;
    st.submenu_handle = 0;
    st.toggle_handle = 0;
    st.action_handle = 0;
    st.menu_attached = false;
}

void VISE_CALL on_script_tick(void* user, double dt_seconds)
{
    auto* st = static_cast<PluginState*>(user);
    if (!st || !st->host) {
        return;
    }

    if (!st->menu_attached && !st->warned_no_menu) {
        st->menu_retry_elapsed += (dt_seconds > 0.0 ? dt_seconds : 0.0);
        if (try_attach_menu(*st)) {
        } else if (st->menu_retry_elapsed >= 5.0) {
            st->warned_no_menu = true;
            log_msg(st->host, VISE_LOG_INFO,
                    "[custom-menu-sample] vise-menu.asi not detected; running headless");
        }
    }

    if (st->pending_resets.exchange(0u, std::memory_order_acq_rel) > 0u) {
        st->active_seconds = 0.0;
        st->turbo_enabled.store(false, std::memory_order_relaxed);

        if (st->menu_attached && st->toggle_handle != 0) {
            if (const vise_menu_ext_v1* ext = resolve_menu_ext(); ext && ext == st->menu_ext) {
                ext->set_toggle_state(st->toggle_handle, 0);
            }
        }
        log_msg(st->host, VISE_LOG_INFO, "[custom-menu-sample] State reset complete");
    }

    if (st->turbo_enabled.load(std::memory_order_relaxed) && dt_seconds > 0.0) {
        st->active_seconds += dt_seconds;
    }
}

}  

VISE_PLUGIN_ENTRY(const vise_host_api_v1* host, vise_plugin_info_v1* info)
{
    if (!vise_host_compatible(host)) {
        return VISE_ERR_ABI_MISMATCH;
    }
    if (!info || info->size < sizeof(vise_plugin_info_v1) ||
        !host->register_tick || !host->unregister_tick) {
        return VISE_ERR_INVALID_ARG;
    }
    if (g_state.host != nullptr) {
        return VISE_ERR_ALREADY_REGISTERED;
    }

    info->size      = sizeof(vise_plugin_info_v1);
    info->abi_major = VISE_ABI_MAJOR;
    info->abi_minor = VISE_ABI_MINOR;
    info->name      = make_view(kPluginName);
    info->version   = make_view(kPluginVersion);
    info->author    = make_view(kPluginAuthor);

    g_state.host = host;

    int32_t has_tick = 0;
    if (host->query_capability &&
        host->query_capability(host->ctx, make_view("script_tick"), &has_tick) == VISE_OK &&
        has_tick != 0) {
        const vise_status_t st = host->register_tick(
            host->ctx, &on_script_tick, &g_state, &g_state.tick_handle);
        if (st != VISE_OK) {
            g_state.host = nullptr;
            return st;
        }
    }

    if (!try_attach_menu(g_state)) {
        log_msg(host, VISE_LOG_INFO,
                "[custom-menu-sample] Initialized (vise-menu.asi not yet loaded; headless fallback active)");
    }

    return VISE_OK;
}

VISE_PLUGIN_SHUTDOWN(const vise_host_api_v1* host)
{
    if (!g_state.host || (host != nullptr && host != g_state.host)) {
        return;
    }

    const vise_host_api_v1* active_host = host ? host : g_state.host;

    detach_menu(g_state);

    if (active_host && active_host->unregister_tick && vise_handle_valid(g_state.tick_handle)) {
        active_host->unregister_tick(active_host->ctx, g_state.tick_handle);
        g_state.tick_handle = vise_handle_t{0u, 0u};
    }

    log_msg(active_host, VISE_LOG_INFO, "[custom-menu-sample] Unloaded cleanly");

    g_state.host = nullptr;
    g_state.warned_no_menu = false;
    g_state.menu_retry_elapsed = 0.0;
    g_state.active_seconds = 0.0;
    g_state.turbo_enabled.store(false, std::memory_order_relaxed);
    g_state.pending_resets.store(0u, std::memory_order_relaxed);
}
