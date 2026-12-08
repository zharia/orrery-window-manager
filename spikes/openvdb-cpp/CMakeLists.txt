cmake_minimum_required(VERSION 3.20)
project(orrery_openvdb_evaluation LANGUAGES CXX)

find_package(OpenVDB REQUIRED)

add_executable(orrery_openvdb_evaluation main.cpp)
target_compile_features(orrery_openvdb_evaluation PRIVATE cxx_std_17)
target_link_libraries(orrery_openvdb_evaluation PRIVATE OpenVDB::openvdb)
