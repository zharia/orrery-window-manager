#include <openvdb/openvdb.h>
#include <openvdb/io/File.h>
#include <openvdb/tools/LevelSetSphere.h>
#include <openvdb/tools/PointIndexGrid.h>

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdlib>
#include <filesystem>
#include <iostream>
#include <string>
#include <vector>

struct PointArray {
    using PosType = openvdb::Vec3d;
    std::vector<PosType> positions;

    std::size_t size() const { return positions.size(); }
    void getPos(std::size_t index, PosType& position) const {
        position = positions.at(index);
    }
};

template <typename F>
std::uint64_t timeNanoseconds(F&& operation) {
    const auto start = std::chrono::steady_clock::now();
    operation();
    return static_cast<std::uint64_t>(
        std::chrono::duration_cast<std::chrono::nanoseconds>(
            std::chrono::steady_clock::now() - start).count());
}

int main(int argc, char** argv) {
    const std::size_t count = argc > 1
        ? static_cast<std::size_t>(std::strtoull(argv[1], nullptr, 10))
        : 100000;
    if (count == 0 || count > 5000000) {
        std::cerr << "point count must be in [1, 5000000]\n";
        return 2;
    }

    openvdb::initialize();

    PointArray points;
    points.positions.reserve(count);
    const std::size_t side = static_cast<std::size_t>(std::ceil(std::sqrt(static_cast<double>(count))));
    const double spacing = 0.5;
    for (std::size_t index = 0; index < count; ++index) {
        const double x = (static_cast<double>(index % side) - static_cast<double>(side) / 2.0) * spacing;
        const double y = (static_cast<double>(index / side) - static_cast<double>(side) / 2.0) * spacing;
        points.positions.emplace_back(x, y, 0.0);
    }

    const openvdb::Vec3d center(0.0, 0.0, 0.0);
    const double radius = 3.0;
    std::size_t linearHits = 0;
    const auto linearNs = timeNanoseconds([&] {
        for (const auto& point : points.positions) {
            if ((point - center).lengthSqr() <= radius * radius) ++linearHits;
        }
    });

    const double voxelSize = 1.0;
    auto transform = openvdb::math::Transform::createLinearTransform(voxelSize);
    openvdb::tools::PointIndexGrid::Ptr indexGrid;
    const auto buildNs = timeNanoseconds([&] {
        indexGrid = openvdb::tools::createPointIndexGrid<openvdb::tools::PointIndexGrid>(
            points, *transform);
    });

    std::size_t vdbHits = 0;
    const auto queryNs = timeNanoseconds([&] {
        auto accessor = indexGrid->tree().getConstAccessor();
        openvdb::tools::PointIndexIterator<> iterator;
        iterator.searchAndUpdate(center, radius, accessor, points, *transform, true);
        for (; iterator; ++iterator) ++vdbHits;
    });

    std::cout << "openvdb_point_index,points=" << count
              << ",voxel_size=" << voxelSize
              << ",build_ns=" << buildNs
              << ",linear_query_ns=" << linearNs
              << ",vdb_query_ns=" << queryNs
              << ",linear_hits=" << linearHits
              << ",vdb_hits=" << vdbHits
              << ",active_voxels=" << indexGrid->activeVoxelCount()
              << ",active_tiles=" << indexGrid->tree().activeTileCount()
              << '\n';
    if (linearHits != vdbHits) {
        std::cerr << "OpenVDB point query disagrees with linear reference\n";
        return 1;
    }

    // Minimal sparse-volume capability smoke: author density and level-set
    // grids, persist both, reopen, and sample in world coordinates.
    auto density = openvdb::FloatGrid::create(0.0f);
    density->setName("density");
    density->setTransform(transform->copy());
    auto densityAccessor = density->getAccessor();
    for (int z = -8; z <= 8; ++z) {
        for (int y = -8; y <= 8; ++y) {
            for (int x = -8; x <= 8; ++x) {
                const double distance = std::sqrt(double(x*x + y*y + z*z));
                if (distance <= 8.0) {
                    densityAccessor.setValueOn(openvdb::Coord(x, y, z),
                        static_cast<float>(std::max(0.0, 1.0 - distance / 9.0)));
                }
            }
        }
    }
    auto levelSet = openvdb::tools::createLevelSetSphere<openvdb::FloatGrid>(
        4.0, openvdb::Vec3f(0.0f), 0.5);
    levelSet->setName("smoke_level_set");

    const auto filePath = std::filesystem::temp_directory_path() / "orrery-openvdb-evaluation.vdb";
    openvdb::io::File file(filePath.string());
    file.write({density, levelSet});
    file.close();

    openvdb::io::File reopened(filePath.string());
    reopened.open();
    auto loadedDensity = openvdb::gridPtrCast<openvdb::FloatGrid>(reopened.readGrid("density"));
    auto loadedLevelSet = openvdb::gridPtrCast<openvdb::FloatGrid>(reopened.readGrid("smoke_level_set"));
    reopened.close();
    std::filesystem::remove(filePath);

    if (!loadedDensity || !loadedLevelSet
        || !loadedDensity->tree().isValueOn(openvdb::Coord(0, 0, 0))
        || !std::isfinite(loadedDensity->tree().getValue(openvdb::Coord(0, 0, 0)))) {
        std::cerr << "OpenVDB sparse volume round-trip failed\n";
        return 1;
    }

    std::cout << "openvdb_volume_roundtrip,density_voxels="
              << loadedDensity->activeVoxelCount()
              << ",levelset_voxels=" << loadedLevelSet->activeVoxelCount()
              << ",center_density=" << loadedDensity->tree().getValue(openvdb::Coord(0, 0, 0))
              << '\n';
    return 0;
}
