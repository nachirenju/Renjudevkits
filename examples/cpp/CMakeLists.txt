cmake_minimum_required(VERSION 3.16)
project(renju_cpp_example LANGUAGES CXX)

set(RENJU_INCLUDE_DIR "${CMAKE_CURRENT_LIST_DIR}/../../crates/renju-ffi/include"
    CACHE PATH "Directory containing renju.hpp")
set(RENJU_LIBRARY_DIR "${CMAKE_CURRENT_LIST_DIR}/../../target/release"
    CACHE PATH "Directory containing the built Renju shared library")

add_executable(renju_cpp_example main.cpp)
target_compile_features(renju_cpp_example PRIVATE cxx_std_17)
target_include_directories(renju_cpp_example PRIVATE "${RENJU_INCLUDE_DIR}")

if(MSVC)
    set(RENJU_LINK_FILE "${RENJU_LIBRARY_DIR}/renju_ffi.dll.lib")
elseif(WIN32)
    set(RENJU_LINK_FILE "${RENJU_LIBRARY_DIR}/librenju_ffi.dll.a")
else()
    set(RENJU_LINK_FILE "${RENJU_LIBRARY_DIR}/librenju_ffi${CMAKE_SHARED_LIBRARY_SUFFIX}")
endif()
if(NOT EXISTS "${RENJU_LINK_FILE}")
    message(FATAL_ERROR "Renju library missing: ${RENJU_LINK_FILE}. Build renju-ffi with Cargo and set RENJU_LIBRARY_DIR.")
endif()
target_link_libraries(renju_cpp_example PRIVATE "${RENJU_LINK_FILE}")

if(WIN32)
    add_custom_command(TARGET renju_cpp_example POST_BUILD
        COMMAND ${CMAKE_COMMAND} -E copy_if_different
          "${RENJU_LIBRARY_DIR}/renju_ffi.dll" "$<TARGET_FILE_DIR:renju_cpp_example>")
endif()

enable_testing()
add_test(NAME renju_cpp_example COMMAND renju_cpp_example --check)
