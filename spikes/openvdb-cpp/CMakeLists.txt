cmake_minimum_required(VERSION 3.24)
project(orrery_openvdb_evaluation LANGUAGES CXX)

# Ubuntu's libopenvdb-dev package installs FindOpenVDB.cmake in the
# architecture-specific cmake/OpenVDB directory (not a Config package).
list(APPEND CMAKE_MODULE_PATH
    "/usr/lib/${CMAKE_LIBRARY_ARCHITECTURE}/cmake/OpenVDB")
find_package(OpenVDB REQUIRED)

add_executable(orrery_openvdb_evaluation main.cpp)
target_compile_features(orrery_openvdb_evaluation PRIVATE cxx_std_17)
target_link_libraries(orrery_openvdb_evaluation PRIVATE OpenVDB::openvdb)
