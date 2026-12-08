#include "openvdb_c_api.h"
#include <openvdb/openvdb.h>
#include <openvdb/io/File.h>
#include <openvdb/tools/Interpolation.h>
#include <algorithm>
#include <cmath>
#include <cstring>
#include <cstdint>
#include <iomanip>
#include <limits>
#include <memory>
#include <mutex>
#include <sstream>
#include <string>
#include <unordered_map>

namespace {
std::once_flag init_flag;
struct NativeGridHandle {
    openvdb::FloatGrid::Ptr grid;
    std::size_t gridCount;
    std::string semantic;
    std::string gridClass;
};
// Opaque monotonically allocated IDs travel through the legacy void* ABI.
// They are never dereferenced or reused, preventing stale-handle ABA.
std::mutex handles_mutex;
std::uintptr_t next_handle_id = 1;
std::unordered_map<std::uintptr_t, std::shared_ptr<NativeGridHandle>> handles;

std::shared_ptr<NativeGridHandle> acquireHandle(void* opaque) {
    if (!opaque) return {};
    const auto id = reinterpret_cast<std::uintptr_t>(opaque);
    std::lock_guard<std::mutex> guard(handles_mutex);
    const auto it = handles.find(id);
    return it == handles.end() ? std::shared_ptr<NativeGridHandle>{} : it->second;
}

bool supported(const std::string& name, const openvdb::FloatGrid& grid,
               std::string& semantic, std::string& cls) {
    if (grid.valueType() != "float") return false;
    if (name == "density" || name == "smoke_density" || name == "fog_density") {
        semantic = "density";
        cls = "fog-volume";
        return grid.getGridClass() == openvdb::GRID_FOG_VOLUME;
    }
    if (name == "smoke_level_set") {
        semantic = "level-set";
        cls = "level-set";
        return grid.getGridClass() == openvdb::GRID_LEVEL_SET;
    }
    return false;
}

std::string make_record(const openvdb::FloatGrid& grid, std::size_t gridCount,
                        const std::string& semantic, const std::string& cls, bool& valid) {
    const auto active = grid.evalActiveVoxelBoundingBox();
    if (active.empty() || grid.activeVoxelCount() == 0 || gridCount == 0) {
        valid = false;
        return {};
    }
    const auto& transform = grid.transform();
    const openvdb::Vec3d origin = transform.indexToWorld(openvdb::Vec3d(0.0));
    const openvdb::Vec3d axisX = transform.indexToWorld(openvdb::Vec3d(1, 0, 0)) - origin;
    const openvdb::Vec3d axisY = transform.indexToWorld(openvdb::Vec3d(0, 1, 0)) - origin;
    const openvdb::Vec3d axisZ = transform.indexToWorld(openvdb::Vec3d(0, 0, 1)) - origin;
    const double voxel = axisX.length();
    const auto dot = [](const openvdb::Vec3d& a, const openvdb::Vec3d& b) {
        return a.x() * b.x() + a.y() * b.y() + a.z() * b.z();
    };
    const double scale = std::max(1.0, voxel);
    const double square = std::max(1.0, voxel * voxel);
    const bool basis = std::isfinite(voxel) && voxel > 0
        && std::abs(axisY.length() - voxel) <= 1e-8 * scale
        && std::abs(axisZ.length() - voxel) <= 1e-8 * scale
        && std::abs(dot(axisX, axisY)) <= 1e-8 * square
        && std::abs(dot(axisX, axisZ)) <= 1e-8 * square
        && std::abs(dot(axisY, axisZ)) <= 1e-8 * square;

    openvdb::Vec3d worldMin(std::numeric_limits<double>::infinity());
    openvdb::Vec3d worldMax(-std::numeric_limits<double>::infinity());
    bool affine = true;
    for (int corner = 0; corner < 8; ++corner) {
        const openvdb::Vec3d index(
            (corner & 1) ? active.max().x() + 0.5 : active.min().x() - 0.5,
            (corner & 2) ? active.max().y() + 0.5 : active.min().y() - 0.5,
            (corner & 4) ? active.max().z() + 0.5 : active.min().z() - 0.5);
        const auto world = transform.indexToWorld(index);
        const auto predicted = origin + axisX * index.x() + axisY * index.y() + axisZ * index.z();
        affine = affine && (world - predicted).length() <= 1e-8 * std::max(1.0, world.length());
        for (int axis = 0; axis < 3; ++axis) {
            worldMin[axis] = std::min(worldMin[axis], world[axis]);
            worldMax[axis] = std::max(worldMax[axis], world[axis]);
        }
    }
    valid = basis && affine && std::isfinite(grid.tree().getValue(active.min()));
    if (!valid) return {};

    const auto vectorJson = [](std::ostringstream& out, const openvdb::Vec3d& value) {
        out << "[" << value.x() << "," << value.y() << "," << value.z() << "]";
    };
    std::ostringstream out;
    out << std::setprecision(17)
        << "{\"record\":\"openvdb_grid_metadata\",\"schemaVersion\":1"
        << ",\"gridName\":\"" << grid.getName() << "\",\"fieldType\":\"float\""
        << ",\"semantic\":\"" << semantic << "\",\"gridClass\":\"" << cls << "\""
        << ",\"gridCount\":" << gridCount
        << ",\"activeVoxelCount\":" << grid.activeVoxelCount()
        << ",\"voxelSizeMeters\":" << voxel << ",\"indexToWorld\":["
        << axisX.x() << "," << axisX.y() << "," << axisX.z() << ",0,"
        << axisY.x() << "," << axisY.y() << "," << axisY.z() << ",0,"
        << axisZ.x() << "," << axisZ.y() << "," << axisZ.z() << ",0,"
        << origin.x() << "," << origin.y() << "," << origin.z() << ",1]"
        << ",\"activeIndexBounds\":{\"min\":";
    vectorJson(out, openvdb::Vec3d(active.min().x(), active.min().y(), active.min().z()));
    out << ",\"max\":";
    vectorJson(out, openvdb::Vec3d(active.max().x(), active.max().y(), active.max().z()));
    out << "},\"boundsWorldMeters\":{\"min\":";
    vectorJson(out, worldMin);
    out << ",\"max\":";
    vectorJson(out, worldMax);
    out << "},\"valid\":true}";
    return out.str();
}

int32_t copyRecord(const std::string& record, char* output, size_t capacity, size_t* required) {
    if (!required) return 1;
    *required = record.size() + 1;
    if (!output || capacity < *required) return 6;
    std::memcpy(output, record.c_str(), *required);
    return 0;
}

int32_t loadGrid(const char* path, const char* name, std::unique_ptr<NativeGridHandle>& result) {
    std::call_once(init_flag, [] { openvdb::initialize(); });
    openvdb::io::File file(path);
    file.open();
    const std::size_t count = file.getGrids()->size();
    openvdb::GridBase::Ptr base;
    try {
        base = file.readGrid(name);
    } catch (...) {
        file.close();
        return 3;
    }
    auto grid = openvdb::gridPtrCast<openvdb::FloatGrid>(base);
    file.close();
    if (!grid) return 4;
    std::string semantic, cls;
    if (!supported(name, *grid, semantic, cls)) return 4;
    bool valid = false;
    const auto record = make_record(*grid, count, semantic, cls, valid);
    if (!valid || record.empty()) return 5;
    result = std::make_unique<NativeGridHandle>();
    result->grid = std::move(grid);
    result->gridCount = count;
    result->semantic = std::move(semantic);
    result->gridClass = std::move(cls);
    return 0;
}
} // namespace

extern "C" uint32_t orrery_openvdb_abi_version(void) {
    return 0x00010001U;
}

extern "C" int32_t orrery_openvdb_inspect_grid_v1(
    const char* path, const char* name, char* output, size_t capacity, size_t* required) {
    if (required) *required = 0;
    if (!path || !*path || !name || !*name || !required || (!output && capacity != 0)) return 1;
    try {
        std::unique_ptr<NativeGridHandle> native;
        const int32_t status = loadGrid(path, name, native);
        if (status != 0) return status;
        bool valid = false;
        const auto record = make_record(*native->grid, native->gridCount,
                                        native->semantic, native->gridClass, valid);
        if (!valid || record.empty()) return 5;
        return copyRecord(record, output, capacity, required);
    } catch (const openvdb::IoError&) {
        return 2;
    } catch (...) {
        return 7;
    }
}

extern "C" int32_t orrery_openvdb_grid_load_v1(
    const char* path, const char* name, void** outputHandle) {
    if (outputHandle) *outputHandle = nullptr;
    if (!path || !*path || !name || !*name || !outputHandle) return 1;
    try {
        std::unique_ptr<NativeGridHandle> native;
        const int32_t status = loadGrid(path, name, native);
        if (status != 0) return status;
        std::uintptr_t id = 0;
        {
            std::lock_guard<std::mutex> guard(handles_mutex);
            if (next_handle_id == 0) return 7;
            id = next_handle_id++;
            handles.emplace(id, std::shared_ptr<NativeGridHandle>(std::move(native)));
        }
        *outputHandle = reinterpret_cast<void*>(id);
        return 0;
    } catch (const openvdb::IoError&) {
        return 2;
    } catch (...) {
        return 7;
    }
}

extern "C" int32_t orrery_openvdb_grid_metadata_v1(
    void* handle, char* output, size_t capacity, size_t* required) {
    if (required) *required = 0;
    if (!handle || !required || (!output && capacity != 0)) return 1;
    try {
        const auto native = acquireHandle(handle);
        if (!native) return 8;
        bool valid = false;
        const auto record = make_record(*native->grid, native->gridCount,
                                        native->semantic, native->gridClass, valid);
        if (!valid || record.empty()) return 5;
        return copyRecord(record, output, capacity, required);
    } catch (...) {
        return 7;
    }
}

extern "C" int32_t orrery_openvdb_grid_sample_world_v1(
    void* handle, double x, double y, double z, float* outputValue, uint8_t* outputActive) {
    if (!handle || !outputValue || !outputActive
        || !std::isfinite(x) || !std::isfinite(y) || !std::isfinite(z)) return 1;
    try {
        const auto native = acquireHandle(handle);
        if (!native) return 8;
        const auto& grid = *native->grid;
        const openvdb::Vec3d world(x, y, z);
        const openvdb::Vec3d index = grid.transform().worldToIndex(world);
        const double maxCoord = static_cast<double>(std::numeric_limits<int>::max() - 2);
        if (!std::isfinite(index.x()) || !std::isfinite(index.y()) || !std::isfinite(index.z())
            || std::abs(index.x()) > maxCoord || std::abs(index.y()) > maxCoord
            || std::abs(index.z()) > maxCoord) return 1;
        const openvdb::Coord nearest(
            static_cast<int>(std::floor(index.x() + 0.5)),
            static_cast<int>(std::floor(index.y() + 0.5)),
            static_cast<int>(std::floor(index.z() + 0.5)));
        using Sampler = openvdb::tools::GridSampler<
            openvdb::FloatGrid::ConstAccessor, openvdb::tools::BoxSampler>;
        Sampler sampler(grid.getConstAccessor(), grid.transform());
        const float value = sampler.wsSample(world);
        if (!std::isfinite(value)) return 9;
        *outputValue = value;
        *outputActive = grid.tree().isValueOn(nearest) ? 1 : 0;
        return 0;
    } catch (...) {
        return 7;
    }
}


extern "C" int32_t orrery_openvdb_grid_sample_world_batch_v1(
    void* handle, const double* positions, size_t count,
    float* outputValues, uint8_t* outputActive) {
    constexpr size_t maxBatchCount = 65536;
    if (!handle || !positions || !outputValues || !outputActive) return 1;
    if (count == 0 || count > maxBatchCount) return 10;
    for (size_t i = 0; i < count * 3; ++i) {
        if (!std::isfinite(positions[i])) return 1;
    }
    try {
        const auto native = acquireHandle(handle);
        if (!native) return 8;
        const auto& grid = *native->grid;
        using Sampler = openvdb::tools::GridSampler<
            openvdb::FloatGrid::ConstAccessor, openvdb::tools::BoxSampler>;
        Sampler sampler(grid.getConstAccessor(), grid.transform());
        const double maxCoord = static_cast<double>(std::numeric_limits<int>::max() - 2);
        for (size_t i = 0; i < count; ++i) {
            const openvdb::Vec3d world(positions[i * 3], positions[i * 3 + 1], positions[i * 3 + 2]);
            const openvdb::Vec3d index = grid.transform().worldToIndex(world);
            if (!std::isfinite(index.x()) || !std::isfinite(index.y()) || !std::isfinite(index.z())
                || std::abs(index.x()) > maxCoord || std::abs(index.y()) > maxCoord
                || std::abs(index.z()) > maxCoord) return 1;
            const openvdb::Coord nearest(
                static_cast<int>(std::floor(index.x() + 0.5)),
                static_cast<int>(std::floor(index.y() + 0.5)),
                static_cast<int>(std::floor(index.z() + 0.5)));
            const float value = sampler.wsSample(world);
            if (!std::isfinite(value)) return 9;
            outputValues[i] = value;
            outputActive[i] = grid.tree().isValueOn(nearest) ? 1 : 0;
        }
        return 0;
    } catch (...) {
        return 7;
    }
}

extern "C" void orrery_openvdb_grid_release_v1(void* handle) {
    if (!handle) return;
    try {
        const auto id = reinterpret_cast<std::uintptr_t>(handle);
        std::lock_guard<std::mutex> guard(handles_mutex);
        handles.erase(id);
    } catch (...) {
        // Never let a C++ exception cross the C ABI during destruction.
    }
}
