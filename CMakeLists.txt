cmake_minimum_required(VERSION 3.25)

# La versión se define una sola vez, en Cargo.toml
file(STRINGS Cargo.toml version_line REGEX "^version = " LIMIT_COUNT 1)
string(REGEX REPLACE "^version = \"(.*)\"$" "\\1" tirion_version "${version_line}")
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS Cargo.toml)

project(tirion VERSION ${tirion_version} LANGUAGES CXX)

if(NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE Release)
endif()

set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

option(TIRION_WERROR "Trata los avisos de C++ como errores" OFF)

find_package(Qt6 6.8 REQUIRED COMPONENTS Widgets)
find_package(Threads REQUIRED)
find_program(CARGO cargo REQUIRED)
qt_standard_project_setup()
include(CTest)
include(GNUInstallDirs)

# ---------- Lógica en Rust ----------
set(cargo_target_dir ${CMAKE_BINARY_DIR}/cargo)
if(CMAKE_BUILD_TYPE STREQUAL "Debug")
    set(cargo_profile dev)
    set(rust_library ${cargo_target_dir}/debug/libtirion.a)
else()
    set(cargo_profile release)
    set(rust_library ${cargo_target_dir}/release/libtirion.a)
endif()

# Cargo decide qué recompilar, por eso se llama siempre
add_custom_target(rust_build
    COMMAND ${CARGO} build --locked --quiet --package tirion-ffi
            --profile ${cargo_profile} --target-dir ${cargo_target_dir}
    WORKING_DIRECTORY ${CMAKE_SOURCE_DIR}
    BYPRODUCTS ${rust_library}
    VERBATIM
)
add_library(tirion_rust STATIC IMPORTED)
set_target_properties(tirion_rust PROPERTIES IMPORTED_LOCATION ${rust_library})
target_link_libraries(tirion_rust INTERFACE Threads::Threads ${CMAKE_DL_LIBS} m)
add_dependencies(tirion_rust rust_build)

# ---------- Ventana en Qt ----------
add_library(tirion_app STATIC
    app/src/core.h
    app/src/core.cpp
    app/src/documentview.h
    app/src/documentview.cpp
    app/src/icons.h
    app/src/icons.cpp
    app/src/mainwindow.h
    app/src/mainwindow.cpp
    app/src/searchbar.h
    app/src/searchbar.cpp
    app/src/sidebar.h
    app/src/sidebar.cpp
    app/src/theme.h
    app/src/theme.cpp
)
target_include_directories(tirion_app PUBLIC app/src PRIVATE crates/tirion-ffi/include)
target_link_libraries(tirion_app PUBLIC Qt6::Widgets PRIVATE tirion_rust)
target_compile_definitions(tirion_app PUBLIC QT_NO_CAST_FROM_ASCII QT_NO_CAST_TO_ASCII)
target_compile_options(tirion_app PUBLIC
    -Wall -Wextra -Wpedantic -Wshadow -Wconversion
    $<$<BOOL:${TIRION_WERROR}>:-Werror>
)

qt_add_executable(tirion app/src/main.cpp)
target_link_libraries(tirion PRIVATE tirion_app)
target_compile_definitions(tirion PRIVATE TIRION_VERSION="${PROJECT_VERSION}")
install(TARGETS tirion RUNTIME)
install(FILES packaging/tirion.desktop DESTINATION ${CMAKE_INSTALL_DATADIR}/applications)
install(FILES packaging/tirion.svg DESTINATION ${CMAKE_INSTALL_DATADIR}/icons/hicolor/scalable/apps)

# ---------- Pruebas ----------
if(BUILD_TESTING)
    find_package(Qt6 6.8 REQUIRED COMPONENTS Test)
    qt_add_executable(tst_app app/tests/tst_app.cpp)
    target_link_libraries(tst_app PRIVATE tirion_app Qt6::Test)
    add_test(NAME app COMMAND tst_app)
    # Sin el tema ni los atajos del escritorio: el resultado es igual en cualquier equipo
    set_tests_properties(app PROPERTIES ENVIRONMENT
        "QT_QPA_PLATFORM=offscreen;QT_QPA_PLATFORMTHEME=;XDG_CURRENT_DESKTOP=")
    add_test(NAME core
        COMMAND ${CARGO} test --locked --quiet --workspace --target-dir ${cargo_target_dir}
        WORKING_DIRECTORY ${CMAKE_SOURCE_DIR}
    )
endif()
