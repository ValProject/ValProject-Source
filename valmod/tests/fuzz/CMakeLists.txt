option(VISE_LIBFUZZER "Build vise_parser_fuzz_tests with libFuzzer (LLVMFuzzerTestOneInput)" OFF)

add_executable(vise_parser_fuzz_tests
    parser_fuzz_tests.cpp
)

target_link_libraries(vise_parser_fuzz_tests PRIVATE vise::offline_core)
target_include_directories(vise_parser_fuzz_tests PRIVATE
    "${PROJECT_SOURCE_DIR}/plugins/vise-vfs/src"
    "${PROJECT_SOURCE_DIR}/plugins/vise-menu/src"
    "${PROJECT_SOURCE_DIR}/plugins/vise-mnk/src"
)
target_compile_features(vise_parser_fuzz_tests PRIVATE cxx_std_20)

if(MSVC)
    target_compile_options(vise_parser_fuzz_tests PRIVATE /W4 /permissive- /utf-8)
else()
    target_compile_options(vise_parser_fuzz_tests PRIVATE -Wall -Wextra -Wpedantic)
endif()

if(VISE_LIBFUZZER)
    target_compile_definitions(vise_parser_fuzz_tests PRIVATE VISE_LIBFUZZER=1)
    if(CMAKE_CXX_COMPILER_ID MATCHES "Clang")
        target_compile_options(vise_parser_fuzz_tests PRIVATE -fsanitize=fuzzer)
        target_link_options(vise_parser_fuzz_tests PRIVATE -fsanitize=fuzzer)
    endif()
else()
    add_test(NAME vise.offline.parser_fuzz_smoke COMMAND vise_parser_fuzz_tests)
    set_tests_properties(vise.offline.parser_fuzz_smoke PROPERTIES TIMEOUT 15)
endif()
