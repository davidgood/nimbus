cmake_minimum_required(VERSION 3.25)

project(Nimbus
    VERSION 0.1.0
    DESCRIPTION "Native KDE cloud storage client"
    LANGUAGES CXX
)

find_package(ECM 6.0 REQUIRED NO_MODULE)
set(CMAKE_MODULE_PATH ${ECM_MODULE_PATH})
include(KDEInstallDirs)
include(ECMUninstallTarget)
include(ECMFindQmlModule)

ecm_find_qmlmodule(org.kde.kirigami REQUIRED)
find_package(KF6 REQUIRED COMPONENTS QQC2DesktopStyle)
find_program(CARGO_EXECUTABLE cargo REQUIRED)

# Cargo writes the dev profile to debug/ and the release profile to release/.
set(release_config "$<CONFIG:Release,RelWithDebInfo,MinSizeRel>")
set(cargo_dir "${CMAKE_CURRENT_BINARY_DIR}/cargo")
set(cargo_output "${cargo_dir}/$<IF:${release_config},release,debug>")

add_custom_target(nimbus ALL
    COMMAND "${CARGO_EXECUTABLE}" build
            --target-dir "${cargo_dir}"
            --profile "$<IF:${release_config},release,dev>"
    WORKING_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}"
    USES_TERMINAL
    VERBATIM
)

install(PROGRAMS "${cargo_output}/nimbus${CMAKE_EXECUTABLE_SUFFIX}"
        DESTINATION "${KDE_INSTALL_BINDIR}")
install(FILES com.programminggoody.nimbus.desktop
        DESTINATION "${KDE_INSTALL_APPDIR}")
