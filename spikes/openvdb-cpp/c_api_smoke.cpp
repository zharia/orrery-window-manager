#include "openvdb_c_api.h"
#include <openvdb/openvdb.h>
#include <openvdb/io/File.h>
#include <cmath>
#include <cstdlib>
#include <cstdio>
#include <string>
#include <vector>
static void check(bool ok, int line) {
    if (!ok) {
        std::fprintf(stderr, "check failed at line %d\n", line);
        std::abort();
    }
}
#define CHECK(x) check((x), __LINE__)
int main() {
    openvdb::initialize();
    auto grid = openvdb::FloatGrid::create(0.0f);
    grid->setName("density");
    grid->setGridClass(openvdb::GRID_FOG_VOLUME);
    grid->setTransform(openvdb::math::Transform::createLinearTransform(1.0));
    grid->tree().setValueOn(openvdb::Coord(0, 0, 0), .75f);
    const std::string path = "/tmp/orrery-openvdb-c-api-smoke.vdb";
    {
        openvdb::io::File file(path);
        file.write({grid});
        file.close();
    }
    CHECK(orrery_openvdb_abi_version() == 0x00010001U);
    size_t required = 0;
    CHECK(orrery_openvdb_inspect_grid_v1(path.c_str(), "density", nullptr, 0, &required) == 6 && required > 1);
    std::vector<char> output(required);
    CHECK(orrery_openvdb_inspect_grid_v1(path.c_str(), "density", output.data(), output.size(), &required) == 0);
    const std::string json(output.data());
    CHECK(json.find("\"schemaVersion\":1") != std::string::npos);
    CHECK(json.find("\"gridName\":\"density\"") != std::string::npos);
    CHECK(json.find("\"activeVoxelCount\":1") != std::string::npos);
    char tiny[2] = {'x', 'x'};
    CHECK(orrery_openvdb_inspect_grid_v1(path.c_str(), "density", tiny, sizeof(tiny), &required) == 6);
    CHECK(tiny[0] == 'x' && tiny[1] == 'x');
    CHECK(orrery_openvdb_inspect_grid_v1(path.c_str(), "missing", output.data(), output.size(), &required) == 3);
    CHECK(orrery_openvdb_inspect_grid_v1(nullptr, "density", output.data(), output.size(), &required) == 1);

    void* handle = nullptr;
    CHECK(orrery_openvdb_grid_load_v1(path.c_str(), "density", &handle) == 0 && handle != nullptr);
    size_t metadataRequired = 0;
    CHECK(orrery_openvdb_grid_metadata_v1(handle, nullptr, 0, &metadataRequired) == 6 && metadataRequired > 1);
    std::vector<char> handleMetadata(metadataRequired);
    CHECK(orrery_openvdb_grid_metadata_v1(handle, handleMetadata.data(), handleMetadata.size(), &metadataRequired) == 0);
    CHECK(std::string(handleMetadata.data()).find("\"gridName\":\"density\"") != std::string::npos);
    float sample = 0;
    uint8_t active = 0;
    CHECK(orrery_openvdb_grid_sample_world_v1(handle, 0, 0, 0, &sample, &active) == 0);
    CHECK(std::abs(sample - .75f) < 1e-6f && active == 1);
    CHECK(orrery_openvdb_grid_sample_world_v1(handle, 100, 0, 0, &sample, &active) == 0);
    CHECK(sample == 0.0f && active == 0);
    const double positions[] = {0, 0, 0, 100, 0, 0, 0.5, 0, 0};
    float values[3] = {-1, -1, -1};
    uint8_t actives[3] = {9, 9, 9};
    CHECK(orrery_openvdb_grid_sample_world_batch_v1(handle, positions, 3, values, actives) == 0);
    CHECK(std::abs(values[0] - .75f) < 1e-6f && actives[0] == 1);
    CHECK(values[1] == 0.0f && actives[1] == 0);
    CHECK(std::abs(values[2] - .375f) < 1e-6f && actives[2] == 0);
    CHECK(orrery_openvdb_grid_sample_world_batch_v1(handle, positions, 0, values, actives) == 10);
    CHECK(orrery_openvdb_grid_sample_world_batch_v1(handle, nullptr, 3, values, actives) == 1);
    orrery_openvdb_grid_release_v1(handle);
    CHECK(orrery_openvdb_grid_metadata_v1(handle, nullptr, 0, &metadataRequired) == 8);
    if (std::getenv("ORRERY_KEEP_OPENVDB_C_API_FIXTURE") == nullptr) std::remove(path.c_str());
}
