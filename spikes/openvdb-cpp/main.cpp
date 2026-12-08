#include <openvdb/openvdb.h>
#include <openvdb/io/File.h>
#include <openvdb/tools/LevelSetSphere.h>
#include <openvdb/tools/PointIndexGrid.h>
#include <openvdb/tools/Interpolation.h>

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

struct RaymarchStats {
    std::size_t visiblePixels = 0;
    double accumulatedAlpha = 0.0;
};

RaymarchStats raymarchDensity(const openvdb::FloatGrid& grid) {
    using Sampler = openvdb::tools::GridSampler<
        openvdb::FloatGrid::ConstAccessor, openvdb::tools::BoxSampler>;
    Sampler sampler(grid.getConstAccessor(), grid.transform());
    constexpr int imageSize = 96;
    constexpr double step = 0.25;
    constexpr double extinction = 1.2;
    RaymarchStats stats;

    // Orthographic camera looking down -Z. The synthetic opaque depth plane
    // at z=0 clips integration, preventing samples behind opaque geometry.
    for (int py = 0; py < imageSize; ++py) {
        for (int px = 0; px < imageSize; ++px) {
            const double x = (static_cast<double>(px) / (imageSize - 1) - 0.5) * 20.0;
            const double y = (0.5 - static_cast<double>(py) / (imageSize - 1)) * 20.0;
            double transmittance = 1.0;
            for (double z = 12.0; z > 0.0; z -= step) {
                const float density = sampler.wsSample(openvdb::Vec3d(x, y, z));
                if (density > 0.0f) {
                    transmittance *= std::exp(-static_cast<double>(density) * extinction * step);
                }
                if (transmittance < 0.01) break;
            }
            const double alpha = 1.0 - transmittance;
            stats.accumulatedAlpha += alpha;
            if (alpha > 0.02) ++stats.visiblePixels;
        }
    }
    return stats;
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
            if ((point - center).lengthSqr() < radius * radius) ++linearHits;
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
        auto accessor = indexGrid->getConstAccessor();
        openvdb::tools::PointIndexIterator<> iterator;
        iterator.worldSpaceSearchAndUpdate(center, radius, accessor, points, *transform, true);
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

    // Author distinct sparse cloud, smoke-plume and fog fields plus a
    // level-set boundary, then persist/reload them as one OpenVDB asset.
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

    auto smoke = openvdb::FloatGrid::create(0.0f);
    smoke->setName("smoke_density");
    smoke->setTransform(transform->copy());
    auto smokeAccessor = smoke->getAccessor();
    for (int z = -8; z <= 8; ++z) {
        for (int y = -8; y <= 8; ++y) {
            for (int x = -8; x <= 8; ++x) {
                const double radial = double(x*x + z*z);
                const double vertical = (static_cast<double>(y - 1) / 5.0);
                const double value = 0.9 * std::exp(-radial / 10.0)
                    * std::exp(-0.5 * vertical * vertical);
                if (value > 0.005) {
                    smokeAccessor.setValueOn(
                        openvdb::Coord(x, y, z), static_cast<float>(value));
                }
            }
        }
    }

    auto fog = openvdb::FloatGrid::create(0.0f);
    fog->setName("fog_density");
    fog->setTransform(transform->copy());
    auto fogAccessor = fog->getAccessor();
    for (int z = -8; z <= 8; ++z) {
        for (int y = -8; y <= 8; ++y) {
            for (int x = -8; x <= 8; ++x) {
                fogAccessor.setValueOn(openvdb::Coord(x, y, z), 0.03f);
            }
        }
    }

    auto levelSet = openvdb::tools::createLevelSetSphere<openvdb::FloatGrid>(
        4.0, openvdb::Vec3f(0.0f), 0.5);
    levelSet->setName("smoke_level_set");

    const auto filePath = std::filesystem::temp_directory_path() / "orrery-openvdb-evaluation.vdb";
    openvdb::io::File file(filePath.string());
    file.write({density, smoke, fog, levelSet});
    file.close();

    openvdb::io::File reopened(filePath.string());
    reopened.open();
    auto loadedDensity = openvdb::gridPtrCast<openvdb::FloatGrid>(reopened.readGrid("density"));
    auto loadedSmoke = openvdb::gridPtrCast<openvdb::FloatGrid>(reopened.readGrid("smoke_density"));
    auto loadedFog = openvdb::gridPtrCast<openvdb::FloatGrid>(reopened.readGrid("fog_density"));
    auto loadedLevelSet = openvdb::gridPtrCast<openvdb::FloatGrid>(reopened.readGrid("smoke_level_set"));
    reopened.close();
    std::filesystem::remove(filePath);

    if (!loadedDensity || !loadedSmoke || !loadedFog || !loadedLevelSet
        || !loadedDensity->tree().isValueOn(openvdb::Coord(0, 0, 0))
        || !loadedSmoke->tree().isValueOn(openvdb::Coord(0, 0, 0))
        || !loadedFog->tree().isValueOn(openvdb::Coord(0, 0, 0))
        || !std::isfinite(loadedDensity->tree().getValue(openvdb::Coord(0, 0, 0)))) {
        std::cerr << "OpenVDB sparse volume round-trip failed\n";
        return 1;
    }

    // Extract metadata from the grids actually read back from disk. This is
    // the native-side source of truth that the future Node/Rust adapter must
    // map into VolumeGridMetadata before the TypeScript admission gate.
    const auto inspectFloatGrid = [](const openvdb::FloatGrid& grid, const char* expectedName) {
        openvdb::CoordBBox activeBounds;
        grid.evalActiveVoxelBoundingBox(activeBounds);
        const bool valid = grid.getName() == expectedName
            && grid.valueType() == "float"
            && grid.activeVoxelCount() > 0
            && !activeBounds.empty()
            && std::isfinite(grid.tree().getValue(openvdb::Coord(0, 0, 0)));
        std::cout << "openvdb_grid_metadata,name=" << grid.getName()
                  << ",value_type=" << grid.valueType()
                  << ",active_voxels=" << grid.activeVoxelCount()
                  << ",bbox_min=" << activeBounds.min()
                  << ",bbox_max=" << activeBounds.max()
                  << ",valid=" << (valid ? "true" : "false") << '\\n';
        return valid;
    };
    if (!inspectFloatGrid(*loadedDensity, "density")
        || !inspectFloatGrid(*loadedSmoke, "smoke_density")
        || !inspectFloatGrid(*loadedFog, "fog_density")
        || !inspectFloatGrid(*loadedLevelSet, "smoke_level_set")) {
        std::cerr << "OpenVDB grid metadata extraction failed\\n";
        return 1;
    }

    std::cout << "openvdb_volume_roundtrip,cloud_voxels="
              << loadedDensity->activeVoxelCount()
              << ",smoke_voxels=" << loadedSmoke->activeVoxelCount()
              << ",fog_voxels=" << loadedFog->activeVoxelCount()
              << ",levelset_voxels=" << loadedLevelSet->activeVoxelCount()
              << '\n';

    const auto raymarchAndReport = [](const char* effect, const openvdb::FloatGrid& grid) {
        RaymarchStats stats;
        const auto elapsed = timeNanoseconds([&] {
            stats = raymarchDensity(grid);
        });
        if (stats.visiblePixels == 0 || !std::isfinite(stats.accumulatedAlpha)) {
            std::cerr << effect << " volume raymarch produced no valid samples\n";
            return false;
        }
        std::cout << "volume_cpu_raymarch,effect=" << effect
                  << ",image=96x96,opaque_depth_z=0,ns=" << elapsed
                  << ",visible_pixels=" << stats.visiblePixels
                  << ",mean_alpha=" << stats.accumulatedAlpha / (96.0 * 96.0)
                  << '\n';
        return true;
    };
    if (!raymarchAndReport("cloud", *loadedDensity)
        || !raymarchAndReport("smoke", *loadedSmoke)
        || !raymarchAndReport("fog", *loadedFog)) {
        return 1;
    }
    return 0;
}
