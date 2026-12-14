
if(WIN32)
    add_library(vise_mnk_asi SHARED
        src/plugin_entry.cpp
    )

    set_target_properties(vise_mnk_asi PROPERTIES
        PREFIX ""
        OUTPUT_NAME "vise-mnk"
        SUFFIX ".asi"
    )

    target_compile_definitions(vise_mnk_asi PRIVATE
        UNICODE
        _UNICODE
        WIN32_LEAN_AND_MEAN
        NOMINMAX
    )

    target_link_libraries(vise_mnk_asi PRIVATE
        vise::sdk
        user32
    )

    target_compile_features(vise_mnk_asi PRIVATE cxx_std_20)

    if(MSVC)
        target_compile_options(vise_mnk_asi PRIVATE /W4 /permissive- /utf-8)
    else()
        target_compile_options(vise_mnk_asi PRIVATE -Wall -Wextra -Wpedantic)
    endif()
endif()

if(BUILD_TESTING)
    add_executable(vise_mnk_tests
        tests/mnk_tests.cpp
    )
    target_include_directories(vise_mnk_tests PRIVATE
        "${CMAKE_CURRENT_SOURCE_DIR}/src"
    )
    target_compile_features(vise_mnk_tests PRIVATE cxx_std_20)
    if(MSVC)
        target_compile_options(vise_mnk_tests PRIVATE /W4 /permissive- /utf-8)
    else()
        target_compile_options(vise_mnk_tests PRIVATE -Wall -Wextra -Wpedantic)
    endif()
    add_test(
        NAME vise.offline.mnk_unit
        COMMAND vise_mnk_tests
    )

    if(WIN32 AND VISE_BUILD_HOSTS AND TARGET vise_offline_core)
        add_executable(vise_mnk_offline_smoke
            tests/offline_smoke.cpp
        )
        target_link_libraries(vise_mnk_offline_smoke PRIVATE vise::offline_core)
        target_compile_features(vise_mnk_offline_smoke PRIVATE cxx_std_20)
        add_dependencies(vise_mnk_offline_smoke vise_mnk_asi)
        if(MSVC)
            target_compile_options(vise_mnk_offline_smoke PRIVATE /W4 /permissive- /utf-8)
        else()
            target_compile_options(vise_mnk_offline_smoke PRIVATE -Wall -Wextra -Wpedantic)
        endif()
        add_test(
            NAME vise.offline.mnk_plugin_smoke
            COMMAND vise_mnk_offline_smoke $<TARGET_FILE:vise_mnk_asi>
        )
    endif()
endif()
