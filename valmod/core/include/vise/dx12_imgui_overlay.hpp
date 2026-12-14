#pragma once

#include <vise/dx12_hook_discovery.hpp>
#include <vise/dx12_overlay_host.hpp>
#include <vise/offline_core.hpp>
#include <vise/vtable_hook.hpp>

#include <array>
#include <atomic>
#include <bitset>
#include <cstddef>
#include <cstdint>
#include <filesystem>
#include <functional>
#include <mutex>
#include <string>
#include <unordered_map>
#include <vector>

#ifdef _WIN32

#ifndef WIN32_LEAN_AND_MEAN
#  define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#  define NOMINMAX
#endif

#include <windows.h>
#include <d3d12.h>
#include <dxgi1_4.h>
#include <wrl/client.h>

struct ImGuiContext;
struct ImGui_ImplDX12_InitInfo;

namespace vise::core {

struct ViseUiDrawBridge {
    uint32_t size = sizeof(ViseUiDrawBridge);
    void* ctx = nullptr;

    int (VISE_CALL* begin_window)(void* ctx, const char* title,
                                  float x, float y, float w, float h,
                                  uint32_t flags) = nullptr;
    void (VISE_CALL* end_window)(void* ctx) = nullptr;
    void (VISE_CALL* text)(void* ctx, const char* text) = nullptr;
    int (VISE_CALL* button)(void* ctx, const char* label) = nullptr;
    int (VISE_CALL* checkbox)(void* ctx, const char* label, int* in_out_checked) = nullptr;
    int (VISE_CALL* slider_float)(void* ctx, const char* label,
                                  float* in_out_val, float min_v, float max_v) = nullptr;
    int (VISE_CALL* slider_int)(void* ctx, const char* label,
                                int* in_out_val, int min_v, int max_v) = nullptr;
    void (VISE_CALL* separator)(void* ctx) = nullptr;
    void (VISE_CALL* same_line)(void* ctx) = nullptr;
    void (VISE_CALL* push_style_color)(void* ctx, uint32_t target,
                                       float r, float g, float b, float a) = nullptr;
    void (VISE_CALL* pop_style_color)(void* ctx, int count) = nullptr;
    void (VISE_CALL* draw_rect)(void* ctx, float x, float y, float w, float h,
                                float r, float g, float b, float a, float rounding) = nullptr;
    void (VISE_CALL* draw_text)(void* ctx, float x, float y, const char* text,
                                float r, float g, float b, float a) = nullptr;
    void (VISE_CALL* draw_line)(void* ctx, float x1, float y1, float x2, float y2,
                                float r, float g, float b, float a, float thickness) = nullptr;
    int (VISE_CALL* draw_image)(void* ctx, const char* path,
                                float x, float y, float w, float h,
                                float r, float g, float b, float a) = nullptr;
    uint32_t (VISE_CALL* load_font)(void* ctx, const char* path, float size_px) = nullptr;
    int (VISE_CALL* push_font)(void* ctx, uint32_t font_id) = nullptr;
    void (VISE_CALL* pop_font)(void* ctx) = nullptr;
    void (VISE_CALL* measure_text)(void* ctx, const char* text, uint32_t font_id,
                                   float* out_w, float* out_h) = nullptr;
    void (VISE_CALL* draw_text_ex)(void* ctx, float x, float y, const char* text,
                                   float r, float g, float b, float a,
                                   uint32_t font_id) = nullptr;
};

ViseUiDrawBridge make_imgui_ui_draw_bridge() noexcept;

struct Dx12OverlayStatus {
    std::string vise_version = "0.1.0";
    std::string matched_build = "unmatched";
    uint64_t tick_count = 0u;
    uint32_t active_plugins = 0u;
    uint32_t verified_natives = 0u;
};

struct Dx12ImGuiStats {
    uint64_t frames_rendered = 0u;
    uint64_t present_calls = 0u;
    uint64_t execute_lists_calls = 0u;
    uint32_t width = 0u;
    uint32_t height = 0u;
    uint32_t buffer_count = 0u;
    uint32_t resize_count = 0u;
    bool imgui_initialized = false;
    bool visible = false;
    bool wndproc_hooked = false;
    HRESULT last_hr = S_OK;
};

class Dx12ImGuiOverlay {
public:
    static constexpr uint32_t max_buffers = Dx12OverlayHost::max_buffers;
    static constexpr uint32_t srv_heap_capacity = 128u;
    static constexpr std::size_t present_vtable_slot = Dx12SwapChainHook::present_vtable_slot;
    static constexpr std::size_t resize_buffers_vtable_slot = Dx12SwapChainHook::resize_buffers_vtable_slot;
    static constexpr std::size_t execute_lists_vtable_slot = Dx12VtableDiscovery::command_queue_execute_lists_slot;

    using RenderCallback = void (*)(void* user);
    using RenderFn = std::function<void()>;
    using StatusProvider = std::function<Dx12OverlayStatus()>;

    struct Config {
        bool prefer_warp = false;
        bool enable_f2_toggle = true;
        bool use_default_window = true;
    };

    Dx12ImGuiOverlay() noexcept;
    ~Dx12ImGuiOverlay() noexcept;

    Dx12ImGuiOverlay(const Dx12ImGuiOverlay&) = delete;
    Dx12ImGuiOverlay& operator=(const Dx12ImGuiOverlay&) = delete;
    Dx12ImGuiOverlay(Dx12ImGuiOverlay&&) = delete;
    Dx12ImGuiOverlay& operator=(Dx12ImGuiOverlay&&) = delete;

    void set_config(const Config& config) noexcept;
    Config config() const noexcept;

    void set_asset_root(const std::filesystem::path& root);

    HRESULT install(bool prefer_warp = false) noexcept;

    HRESULT install_auto_hook(const Config& config) noexcept;
    HRESULT install_auto_hook() noexcept;

    HRESULT install_for(IDXGISwapChain3* swap_chain,
                        ID3D12CommandQueue* command_queue = nullptr) noexcept;

    void uninstall() noexcept;

    bool installed() const noexcept;

    void set_visible(bool visible) noexcept;
    void toggle_visible() noexcept;
    bool visible() const noexcept;

    void set_toggle_keys(UINT primary_vk, UINT secondary_vk = VK_F2) noexcept;

    void set_status(const Dx12OverlayStatus& status);
    void set_status_provider(StatusProvider provider);

    void set_render_callback(RenderCallback callback, void* user = nullptr) noexcept;
    void set_render_fn(RenderFn fn);
    void set_hud_fn(RenderFn fn);
    void set_core(vise::offline::Core* core,
                  vise::offline::Core::UiTabObserver observer = nullptr,
                  void* observer_ctx = nullptr) noexcept;

    Dx12ImGuiStats stats() const noexcept;
    HWND window() const noexcept;

    bool draw_image_texture(const std::string& relative_path, float x, float y,
                            float w, float h, float r, float g, float b, float a);

    uint32_t load_font(const std::string& relative_path, float size_px);
    int push_font(uint32_t font_id);
    void pop_font();
    void measure_text(const char* text, uint32_t font_id, float* out_w, float* out_h);
    void draw_text_ex(float x, float y, const char* text,
                      float r, float g, float b, float a, uint32_t font_id);

private:
    struct FrameSlot {
        Microsoft::WRL::ComPtr<ID3D12Resource> render_target;
        Microsoft::WRL::ComPtr<ID3D12CommandAllocator> command_allocator;
        D3D12_CPU_DESCRIPTOR_HANDLE rtv_handle{};
        UINT64 fence_value = 0u;
    };

    struct CachedTexture {
        Microsoft::WRL::ComPtr<ID3D12Resource> resource;
        D3D12_CPU_DESCRIPTOR_HANDLE cpu{};
        D3D12_GPU_DESCRIPTOR_HANDLE gpu{};
        int width = 0;
        int height = 0;
    };

    using PresentFn = HRESULT(WINAPI*)(IDXGISwapChain* swap_chain,
                                       UINT sync_interval,
                                       UINT flags);
    using ResizeBuffersFn = HRESULT(WINAPI*)(IDXGISwapChain* swap_chain,
                                             UINT buffer_count,
                                             UINT width,
                                             UINT height,
                                             DXGI_FORMAT new_format,
                                             UINT swap_chain_flags);
    using ExecuteCommandListsFn = void(WINAPI*)(ID3D12CommandQueue* queue,
                                                UINT num_command_lists,
                                                ID3D12CommandList* const* command_lists);

    static HRESULT WINAPI detour_present(IDXGISwapChain* swap_chain,
                                         UINT sync_interval,
                                         UINT flags);
    static HRESULT WINAPI detour_resize_buffers(IDXGISwapChain* swap_chain,
                                                UINT buffer_count,
                                                UINT width,
                                                UINT height,
                                                DXGI_FORMAT new_format,
                                                UINT swap_chain_flags);
    static void WINAPI detour_execute_command_lists(ID3D12CommandQueue* queue,
                                                    UINT num_command_lists,
                                                    ID3D12CommandList* const* command_lists);
    static LRESULT CALLBACK detour_wndproc(HWND hwnd,
                                           UINT message,
                                           WPARAM wparam,
                                           LPARAM lparam);

    static void alloc_srv_descriptor(ImGui_ImplDX12_InitInfo* info,
                                     D3D12_CPU_DESCRIPTOR_HANDLE* out_cpu,
                                     D3D12_GPU_DESCRIPTOR_HANDLE* out_gpu);
    static void free_srv_descriptor(ImGui_ImplDX12_InitInfo* info,
                                    D3D12_CPU_DESCRIPTOR_HANDLE cpu,
                                    D3D12_GPU_DESCRIPTOR_HANDLE gpu);

    void on_execute_command_lists(ID3D12CommandQueue* queue) noexcept;
    void on_present(IDXGISwapChain* swap_chain) noexcept;
    void on_before_resize() noexcept;
    void on_after_resize_succeeded() noexcept;
    LRESULT handle_wndproc(HWND hwnd, UINT message, WPARAM wparam, LPARAM lparam);

    HRESULT initialize_renderer(IDXGISwapChain3* swap_chain,
                                ID3D12CommandQueue* command_queue) noexcept;
    HRESULT create_render_targets(uint32_t new_buffer_count) noexcept;
    HRESULT recreate_render_targets() noexcept;
    HRESULT render_imgui_frame() noexcept;
    void draw_overlay_ui() noexcept;
    HRESULT wait_for_fence_value(UINT64 target_value) noexcept;
    HRESULT wait_for_gpu() noexcept;
    void hook_wndproc(HWND hwnd) noexcept;
    void unhook_wndproc() noexcept;
    void shutdown_renderer() noexcept;
    void release_pinned_modules() noexcept;
    bool matches_swap_chain(IDXGISwapChain* swap_chain) const noexcept;
    void rebuild_custom_fonts();
    void* find_custom_font(uint32_t font_id);

    VtableHook present_hook_{};
    VtableHook resize_buffers_hook_{};
    VtableHook execute_lists_hook_{};
    HMODULE pinned_swapchain_module_ = nullptr;
    HMODULE pinned_queue_module_ = nullptr;

    IDXGISwapChain3* target_swap_chain_ = nullptr;
    ID3D12CommandQueue* target_command_queue_ = nullptr;
    std::atomic<ID3D12CommandQueue*> observed_queue_{nullptr};

    Microsoft::WRL::ComPtr<IDXGISwapChain3> swap_chain_;
    Microsoft::WRL::ComPtr<ID3D12CommandQueue> command_queue_;
    Microsoft::WRL::ComPtr<ID3D12Device> device_;
    Microsoft::WRL::ComPtr<ID3D12DescriptorHeap> rtv_heap_;
    Microsoft::WRL::ComPtr<ID3D12DescriptorHeap> srv_heap_;
    Microsoft::WRL::ComPtr<ID3D12GraphicsCommandList> command_list_;
    Microsoft::WRL::ComPtr<ID3D12Fence> fence_;
    HANDLE fence_event_ = nullptr;
    UINT64 next_fence_value_ = 0u;
    UINT rtv_descriptor_size_ = 0u;
    UINT srv_descriptor_size_ = 0u;
    std::bitset<srv_heap_capacity> srv_used_mask_{};
    DXGI_FORMAT rtv_format_ = DXGI_FORMAT_UNKNOWN;
    std::array<FrameSlot, max_buffers> buffers_{};
    std::array<UINT64, max_buffers> imgui_frame_fences_{};
    uint32_t buffer_count_ = 0u;
    uint32_t imgui_frames_in_flight_ = 0u;
    uint64_t imgui_render_index_ = 0u;
    bool buffers_need_recreate_ = false;

    ImGuiContext* imgui_ctx_ = nullptr;
    bool imgui_win32_init_ = false;
    bool imgui_dx12_init_ = false;

    HWND hwnd_ = nullptr;
    WNDPROC original_wndproc_ = nullptr;
    std::atomic<bool> wndproc_hooked_{false};

    CRITICAL_SECTION imgui_lock_{};
    mutable std::mutex config_mutex_{};
    Dx12OverlayStatus status_{};
    StatusProvider status_provider_{};
    RenderCallback render_callback_ = nullptr;
    void* render_callback_user_ = nullptr;
    RenderFn render_fn_{};
    RenderFn hud_fn_{};
    std::atomic<bool> has_hud_fn_{false};
    std::atomic<bool> use_default_window_{true};
    std::atomic<bool> prefer_warp_cfg_{false};
    vise::offline::Core* core_ = nullptr;
    vise::offline::Core::UiTabObserver core_observer_ = nullptr;
    void* core_observer_ctx_ = nullptr;

    std::unordered_map<std::string, CachedTexture> images_{};
    std::filesystem::path asset_root_{};

    struct FontEntry {
        uint32_t handle = 0;
        std::string canonical_utf8;
        float size_px = 0.0f;
        void* font_ptr = nullptr;
        bool loaded = false;
        bool failed = false;
    };
    static constexpr std::size_t max_custom_fonts = 32u;
    mutable std::mutex font_mutex_{};
    std::vector<FontEntry> fonts_{};
    bool fonts_dirty_ = false;
    bool imgui_in_frame_ = false;

    std::atomic<bool> installed_{false};
    std::atomic<bool> renderer_ready_{false};
    std::atomic<bool> visible_{false};
    std::atomic<UINT> primary_toggle_vk_{VK_INSERT};
    std::atomic<UINT> secondary_toggle_vk_{VK_F2};

    std::atomic<uint64_t> frames_rendered_{0u};
    std::atomic<uint64_t> present_calls_{0u};
    std::atomic<uint64_t> execute_lists_calls_{0u};
    std::atomic<uint32_t> width_{0u};
    std::atomic<uint32_t> height_{0u};
    std::atomic<uint32_t> reported_buffer_count_{0u};
    std::atomic<uint32_t> resize_count_{0u};
    std::atomic<HRESULT> last_hr_{S_OK};
};

}  

#endif  
