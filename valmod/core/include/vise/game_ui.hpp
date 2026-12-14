#ifndef VISE_GAME_UI_HPP
#define VISE_GAME_UI_HPP


#include <stddef.h>
#include <stdint.h>

#include <vise.h>

#ifdef __cplusplus
extern "C" {
#endif

#define VISE_GAMEUI_API_VERSION 1u

typedef enum vise_gameui_notice_kind {
    VISE_GAMEUI_NOTICE_TIP = 0,
    VISE_GAMEUI_NOTICE_TOAST = 1,
    VISE_GAMEUI_NOTICE_BANNER = 2,
    VISE_GAMEUI_NOTICE_BIG = 3,
    VISE_GAMEUI_NOTICE_CARD = 4,
    VISE_GAMEUI_NOTICE_CHOICE = 5
} vise_gameui_notice_kind_t;

typedef struct vise_gameui_api_v1 {
    uint32_t size;
    uint32_t version;

    uint32_t available;
    uint32_t reserved;

    void* ctx;

    vise_status_t (VISE_CALL* status)(void* ctx, const char** out_text);

    vise_status_t (VISE_CALL* notice_show)(
        void* ctx,
        int32_t kind,
        const char* title,
        const char* body,
        uint64_t picture_key,
        float seconds,
        const char* const* answers,
        uint32_t answer_count,
        uint32_t* out_id);
    vise_status_t (VISE_CALL* notice_cancel)(void* ctx, uint32_t id);

    vise_status_t (VISE_CALL* hud_show)(
        void* ctx,
        int32_t type,
        const char* title,
        const char* body,
        uint64_t picture_key,
        float seconds,
        const char* const* answers,
        uint32_t answer_count,
        uint32_t* out_id);
    vise_status_t (VISE_CALL* hud_poll)(void* ctx, uint32_t id, int32_t* out_answer);

    vise_status_t (VISE_CALL* prompt_show)(void* ctx, const char* desc, uint32_t* out_id);
    vise_status_t (VISE_CALL* prompt_pressed)(void* ctx, uint32_t id, int32_t* out_pressed);
    vise_status_t (VISE_CALL* prompt_hide)(void* ctx, uint32_t id);

    vise_status_t (VISE_CALL* group_show)(
        void* ctx,
        const char* heading,
        const char* const* choices,
        uint32_t choice_count,
        uint32_t* out_id);
    vise_status_t (VISE_CALL* group_poll)(
        void* ctx,
        uint32_t id,
        int32_t* out_choice);
    vise_status_t (VISE_CALL* group_close)(void* ctx, uint32_t id);

    vise_status_t (VISE_CALL* page_show)(
        void* ctx,
        const char* heading,
        const char* body,
        const char* const* buttons,
        uint32_t button_count,
        uint32_t priority,
        uint32_t background,
        uint64_t* out_handle);
    vise_status_t (VISE_CALL* page_close)(void* ctx, uint64_t handle);
    vise_status_t (VISE_CALL* page_update)(
        void* ctx,
        uint64_t handle,
        const char* heading,
        const char* body);
    vise_status_t (VISE_CALL* page_poll)(void* ctx, uint64_t handle, int32_t* out_slot);

    vise_status_t (VISE_CALL* phone_app_add)(
        void* ctx,
        const char* name,
        const char* label,
        uint64_t icon_key,
        uint32_t* out_id);
    vise_status_t (VISE_CALL* phone_app_remove)(void* ctx, uint32_t id);
    vise_status_t (VISE_CALL* phone_reminder_add)(
        void* ctx,
        const char* title,
        const char* body,
        uint32_t* out_id);
    vise_status_t (VISE_CALL* phone_message_send)(
        void* ctx,
        const char* thread,
        const char* body,
        uint32_t* out_id);
    vise_status_t (VISE_CALL* phone_feed_post)(
        void* ctx,
        const char* title,
        const char* body,
        uint64_t picture_key,
        uint32_t* out_id);
    vise_status_t (VISE_CALL* phone_wallpaper_set)(void* ctx, uint64_t picture_key);
    vise_status_t (VISE_CALL* phone_picture_set)(void* ctx, uint64_t picture_key);

    vise_status_t (VISE_CALL* pause_row_add)(void* ctx, const char* label, uint32_t* out_id);
    vise_status_t (VISE_CALL* pause_row_remove)(void* ctx, uint32_t id);
    vise_status_t (VISE_CALL* settings_section_add)(
        void* ctx,
        const char* name,
        uint32_t* out_id);
    vise_status_t (VISE_CALL* settings_section_remove)(void* ctx, uint32_t id);
    vise_status_t (VISE_CALL* settings_row_add)(
        void* ctx,
        uint32_t section_id,
        const char* label,
        uint32_t* out_id);
    vise_status_t (VISE_CALL* settings_row_remove)(void* ctx, uint32_t id);
    vise_status_t (VISE_CALL* settings_row_add_ex)(
        void* ctx,
        uint32_t section_id,
        const char* label,
        int32_t kind,
        int32_t value,
        uint32_t* out_id);
    vise_status_t (VISE_CALL* settings_row_poll)(
        void* ctx,
        uint32_t id,
        int32_t* out_value,
        int32_t* out_changed);

    vise_status_t (VISE_CALL* radio_station_add)(
        void* ctx,
        const char* label,
        uint64_t picture_key,
        uint32_t* out_id);
    vise_status_t (VISE_CALL* radio_station_remove)(void* ctx, uint32_t id);
    vise_status_t (VISE_CALL* radio_tile_set)(
        void* ctx,
        uint32_t station_id,
        uint64_t picture_key);

    vise_status_t (VISE_CALL* picture_load)(
        void* ctx,
        const char* path,
        const char* name,
        uint64_t* out_key);
    vise_status_t (VISE_CALL* picture_release)(void* ctx, uint64_t key);
    vise_status_t (VISE_CALL* picture_bind)(
        void* ctx,
        uint64_t asset_key,
        uint64_t picture_key);
} vise_gameui_api_v1;

#ifdef __cplusplus
}  
#endif

#endif  
