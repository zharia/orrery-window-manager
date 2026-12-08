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
#include <limits>
#include <iomanip>
#include <string>
#include <stdexcept>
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

constexpr int kRaymarchImageSize = 96;
constexpr double kRaymarchCameraZ = 12.0;
constexpr double kRaymarchFarZ = -12.0;
constexpr double kRaymarchStep = 0.25;

struct RaymarchStats {
    std::size_t visiblePixels = 0;
    double accumulatedAlpha = 0.0;
    std::size_t integratedSamples = 0;
};

RaymarchStats raymarchDensity(
    const openvdb::FloatGrid& grid, const std::vector<double>& opaqueDepthBuffer) {
    using Sampler = openvdb::tools::GridSampler<
        openvdb::FloatGrid::ConstAccessor, openvdb::tools::BoxSampler>;
    Sampler sampler(grid.getConstAccessor(), grid.transform());
    constexpr double extinction = 1.2;
    constexpr std::size_t expectedDepthSamples =
        static_cast<std::size_t>(kRaymarchImageSize * kRaymarchImageSize);
    if (opaqueDepthBuffer.size() != expectedDepthSamples) {
        throw std::invalid_argument("opaque depth buffer has an unexpected size");
    }
    if (!std::all_of(opaqueDepthBuffer.begin(), opaqueDepthBuffer.end(), [](double depth) {
            return std::isfinite(depth) && depth >= kRaymarchFarZ && depth <= kRaymarchCameraZ;
        })) {
        throw std::invalid_argument("opaque depth buffer contains invalid camera-space depth");
    }

    RaymarchStats stats;
    // Orthographic camera looking down -Z. Each pixel has its own opaque
    // world-space depth; integration stops at the first opaque surface.
    for (int py = 0; py < kRaymarchImageSize; ++py) {
        for (int px = 0; px < kRaymarchImageSize; ++px) {
            const std::size_t pixel = static_cast<std::size_t>(
                py * kRaymarchImageSize + px);
            const double opaqueDepth = opaqueDepthBuffer[pixel];
            const double x = (static_cast<double>(px) / (kRaymarchImageSize - 1) - 0.5) * 20.0;
            const double y = (0.5 - static_cast<double>(py) / (kRaymarchImageSize - 1)) * 20.0;
            double transmittance = 1.0;
            for (double z = kRaymarchCameraZ; z > opaqueDepth; z -= kRaymarchStep) {
                ++stats.integratedSamples;
                const float density = sampler.wsSample(openvdb::Vec3d(x, y, z));
                if (density > 0.0f) {
                    transmittance *= std::exp(
                        -static_cast<double>(density) * extinction * kRaymarchStep);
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
    density->setGridClass(openvdb::GRID_FOG_VOLUME);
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
    smoke->setGridClass(openvdb::GRID_FOG_VOLUME);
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
    fog->setGridClass(openvdb::GRID_FOG_VOLUME);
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
    const std::size_t loadedGridCount = reopened.getGrids()->size();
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
    const auto inspectFloatGrid = [loadedGridCount](
        const openvdb::FloatGrid& grid, const char* expectedName) {
        const openvdb::CoordBBox activeBounds = grid.evalActiveVoxelBoundingBox();
        const auto& transform = grid.transform();
        const openvdb::Vec3d origin = transform.indexToWorld(openvdb::Vec3d(0.0));
        const openvdb::Vec3d axisX = transform.indexToWorld(openvdb::Vec3d(1.0, 0.0, 0.0)) - origin;
        const openvdb::Vec3d axisY = transform.indexToWorld(openvdb::Vec3d(0.0, 1.0, 0.0)) - origin;
        const openvdb::Vec3d axisZ = transform.indexToWorld(openvdb::Vec3d(0.0, 0.0, 1.0)) - origin;
        const double voxelSize = axisX.length();
        const auto dot = [](const openvdb::Vec3d& a, const openvdb::Vec3d& b) {
            return a.x() * b.x() + a.y() * b.y() + a.z() * b.z();
        };
        const bool isotropicOrthonormal =
            std::abs(axisY.length() - voxelSize) <= 1e-8
            && std::abs(axisZ.length() - voxelSize) <= 1e-8
            && std::abs(dot(axisX, axisY)) <= 1e-8
            && std::abs(dot(axisX, axisZ)) <= 1e-8
            && std::abs(dot(axisY, axisZ)) <= 1e-8;

        std::string gridClass = "unknown";
        switch (grid.getGridClass()) {
            case openvdb::GRID_FOG_VOLUME: gridClass = "fog-volume"; break;
            case openvdb::GRID_LEVEL_SET: gridClass = "level-set"; break;
            case openvdb::GRID_STAGGERED: gridClass = "staggered"; break;
            default: break;
        }
        const std::string semantic =
            std::string(expectedName) == "smoke_level_set" ? "level-set" : "density";

        openvdb::Vec3d worldMin(
            std::numeric_limits<double>::infinity(),
            std::numeric_limits<double>::infinity(),
            std::numeric_limits<double>::infinity());
        openvdb::Vec3d worldMax(
            -std::numeric_limits<double>::infinity(),
            -std::numeric_limits<double>::infinity(),
            -std::numeric_limits<double>::infinity());
        bool affineTransform = true;
        for (int corner = 0; corner < 8; ++corner) {
            // Bounds describe voxel cell extents, not merely the centres of
            // the first and last active voxels.
            const openvdb::Vec3d index(
                (corner & 1) ? activeBounds.max().x() + 0.5 : activeBounds.min().x() - 0.5,
                (corner & 2) ? activeBounds.max().y() + 0.5 : activeBounds.min().y() - 0.5,
                (corner & 4) ? activeBounds.max().z() + 0.5 : activeBounds.min().z() - 0.5);
            const openvdb::Vec3d world = transform.indexToWorld(index);
            const openvdb::Vec3d predicted = origin
                + axisX * index.x() + axisY * index.y() + axisZ * index.z();
            const double affineError = (world - predicted).length();
            affineTransform = affineTransform
                && affineError <= 1e-8 * std::max(1.0, world.length());
            for (int axis = 0; axis < 3; ++axis) {
                worldMin[axis] = std::min(worldMin[axis], world[axis]);
                worldMax[axis] = std::max(worldMax[axis], world[axis]);
            }
        }

        const bool valid = grid.getName() == expectedName
            && grid.valueType() == "float"
            && loadedGridCount > 0
            && grid.activeVoxelCount() > 0
            && !activeBounds.empty()
            && isotropicOrthonormal
            && affineTransform
            && std::isfinite(grid.tree().getValue(activeBounds.min()))
            && std::isfinite(voxelSize) && voxelSize > 0.0;
        const auto vectorJson = [](const openvdb::Vec3d& value) {
            std::cout << "[" << value.x() << "," << value.y() << "," << value.z() << "]";
        };

        std::cout << std::setprecision(17)
                  << "{\"record\":\"openvdb_grid_metadata\",\"schemaVersion\":1"
                  << ",\"gridName\":\"" << grid.getName() << "\""
                  << ",\"fieldType\":\"float\""
                  << ",\"semantic\":\"" << semantic << "\""
                  << ",\"gridClass\":\"" << gridClass << "\""
                  << ",\"gridCount\":" << loadedGridCount
                  << ",\"activeVoxelCount\":" << grid.activeVoxelCount()
                  << ",\"voxelSizeMeters\":" << voxelSize
                  << ",\"indexToWorld\":["
                  << axisX.x() << "," << axisX.y() << "," << axisX.z() << ",0,"
                  << axisY.x() << "," << axisY.y() << "," << axisY.z() << ",0,"
                  << axisZ.x() << "," << axisZ.y() << "," << axisZ.z() << ",0,"
                  << origin.x() << "," << origin.y() << "," << origin.z() << ",1]"
                  << ",\"activeIndexBounds\":{\"min\":";
        vectorJson(openvdb::Vec3d(
            activeBounds.min().x(), activeBounds.min().y(), activeBounds.min().z()));
        std::cout << ",\"max\":";
        vectorJson(openvdb::Vec3d(
            activeBounds.max().x(), activeBounds.max().y(), activeBounds.max().z()));
        std::cout << "},\"boundsWorldMeters\":{\"min\":";
        vectorJson(worldMin);
        std::cout << ",\"max\":";
        vectorJson(worldMax);
        std::cout << "},\"valid\":" << (valid ? "true" : "false") << "}\n";
        return valid;
    };
    if (!inspectFloatGrid(*loadedDensity, "density")
        || !inspectFloatGrid(*loadedSmoke, "smoke_density")
        || !inspectFloatGrid(*loadedFog, "fog_density")
        || !inspectFloatGrid(*loadedLevelSet, "smoke_level_set")) {
        std::cerr << "OpenVDB grid metadata extraction failed\n";
        return 1;
    }

    std::cout << "openvdb_volume_roundtrip,cloud_voxels="
              << loadedDensity->activeVoxelCount()
              << ",smoke_voxels=" << loadedSmoke->activeVoxelCount()
              << ",fog_voxels=" << loadedFog->activeVoxelCount()
              << ",levelset_voxels=" << loadedLevelSet->activeVoxelCount()
              << '\n';

    const std::size_t pixelCount = static_cast<std::size_t>(
        kRaymarchImageSize * kRaymarchImageSize);
    const std::vector<double> frontHalfDepth(pixelCount, 0.0);
    const std::vector<double> fullyOccludedDepth(pixelCount, 9.0);
    const std::vector<double> fullVolumeDepth(pixelCount, kRaymarchFarZ);
    std::vector<double> varyingDepth(pixelCount);
    for (int py = 0; py < kRaymarchImageSize; ++py) {
        for (int px = 0; px < kRaymarchImageSize; ++px) {
            const double horizontal = static_cast<double>(px) / (kRaymarchImageSize - 1);
            varyingDepth[static_cast<std::size_t>(py * kRaymarchImageSize + px)] =
                kRaymarchCameraZ - horizontal * (kRaymarchCameraZ - kRaymarchFarZ);
        }
    }

    const auto occluded = raymarchDensity(*loadedDensity, fullyOccludedDepth);
    const auto frontHalf = raymarchDensity(*loadedDensity, frontHalfDepth);
    const auto fullVolume = raymarchDensity(*loadedDensity, fullVolumeDepth);
    const auto varyingOcclusion = raymarchDensity(*loadedDensity, varyingDepth);
    if (occluded.accumulatedAlpha != 0.0
        || frontHalf.accumulatedAlpha <= 0.0
        || fullVolume.accumulatedAlpha <= frontHalf.accumulatedAlpha
        || varyingOcclusion.accumulatedAlpha <= 0.0
        || varyingOcclusion.accumulatedAlpha >= fullVolume.accumulatedAlpha) {
        std::cerr << "depth-aware volume compositing invariants failed\n";
        return 1;
    }
    std::cout << "volume_depth_compositing,occluded_alpha=" << occluded.accumulatedAlpha
              << ",front_half_alpha=" << frontHalf.accumulatedAlpha
              << ",full_alpha=" << fullVolume.accumulatedAlpha
              << ",varying_depth_alpha=" << varyingOcclusion.accumulatedAlpha
              << ",varying_integrated_samples=" << varyingOcclusion.integratedSamples
              << '\n';

    const auto raymarchAndReport = [&frontHalfDepth, pixelCount](const char* effect, const openvdb::FloatGrid& grid) {
        RaymarchStats stats;
        const auto elapsed = timeNanoseconds([&] {
            stats = raymarchDensity(grid, frontHalfDepth);
        });
        if (stats.visiblePixels == 0 || !std::isfinite(stats.accumulatedAlpha)) {
            std::cerr << effect << " volume raymarch produced no valid samples\n";
            return false;
        }
        std::cout << "volume_cpu_raymarch,effect=" << effect
                  << ",image=96x96,depth_buffer=per_pixel,ns=" << elapsed
                  << ",visible_pixels=" << stats.visiblePixels
                  << ",mean_alpha=" << stats.accumulatedAlpha / static_cast<double>(pixelCount)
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
