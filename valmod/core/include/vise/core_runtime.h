#ifndef VISE_CORE_RUNTIME_H
#define VISE_CORE_RUNTIME_H


#include <stddef.h>
#include <stdint.h>
#include <wchar.h>

#include <vise.h>

#ifdef __cplusplus
extern "C" {
#endif

#if defined(_WIN32)
#  ifdef VISE_BUILDING_CORE_DLL
#    define VISE_CORE_API __declspec(dllexport)
#  else
#    define VISE_CORE_API __declspec(dllimport)
#  endif
#else
#  if defined(__GNUC__) || defined(__clang__)
#    define VISE_CORE_API __attribute__((visibility("default")))
#  else
#    define VISE_CORE_API
#  endif
#endif

typedef enum vise_core_state {
    VISE_CORE_STOPPED = 0,
    VISE_CORE_WAITING_FOR_IMAGE = 1,
    VISE_CORE_ACTIVE = 2,
    VISE_CORE_FAILED = 3
} vise_core_state_t;

#define VISE_CORE_STATUS_INFO_V1_SIZE 24u

typedef struct vise_core_status_info {
    uint32_t size;
    int32_t state;
    uint32_t loaded_plugins;
    uint32_t failed_plugins;
    uint64_t matched_image_base;
    uint64_t tick_count;
    uint32_t luau_watch_active;
    uint32_t reserved;
} vise_core_status_info_t;

VISE_CORE_API int VISE_CALL vise_core_bootstrap(const wchar_t* root_dir);

VISE_CORE_API int VISE_CALL vise_core_bootstrap_utf8(const char* root_dir);

VISE_CORE_API void VISE_CALL vise_core_shutdown(void);

VISE_CORE_API int VISE_CALL vise_core_get_status(vise_core_status_info_t* out_status);

#ifdef __cplusplus
}
#endif

#endif  
