#include <openvdb/openvdb.h>
#include <openvdb/tools/Interpolation.h>

#include <algorithm>
#include <array>
#include <chrono>
#include <cmath>
#include <cstdint>
#include <iomanip>
#include <iostream>
#include <limits>
#include <vector>

namespace {
using Clock = std::chrono::steady_clock;
constexpr std::size_t kSampleCount = 65536;
constexpr int kWarmupPasses = 2;
constexpr int kMeasuredPasses = 7;
constexpr std::uint32_t kMissingBrick = std::numeric_limits<std::uint32_t>::max();

struct Result {
    double nanosecondsPerSample = 0.0;
    double checksum = 0.0;
};

template <typename Operation>
Result measure(Operation&& operation) {
    std::vector<double> durations;
    durations.reserve(kMeasuredPasses);
    double checksum = 0.0;
    for (int pass = 0; pass < kWarmupPasses + kMeasuredPasses; ++pass) {
        const auto start = Clock::now();
        checksum += operation();
        const auto elapsed = std::chrono::duration_cast<std::chrono::nanoseconds>(
            Clock::now() - start).count();
        if (pass >= kWarmupPasses) durations.push_back(static_cast<double>(elapsed));
    }
    std::sort(durations.begin(), durations.end());
    return {
        durations[durations.size() / 2] / static_cast<double>(kSampleCount),
        checksum
    };
}

class DensityBrickGrid {
public:
    DensityBrickGrid(const openvdb::FloatGrid& source, int brickSize)
        : mBrickSize(brickSize)
        , mBrickVoxelCount(static_cast<std::size_t>(brickSize * brickSize * brickSize)) {
        const auto start = Clock::now();
        openvdb::CoordBBox bounds;
        source.tree().evalActiveVoxelBoundingBox(bounds);
        require(!bounds.empty(), "source density grid has no active voxels");
        mMin = bounds.min();
        mMax = bounds.max();
        mExtentX = mMax.x() - mMin.x() + 1;
        mExtentY = mMax.y() - mMin.y() + 1;
        mExtentZ = mMax.z() - mMin.z() + 1;
        mDimX = (mExtentX + mBrickSize - 1) / mBrickSize;
        mDimY = (mExtentY + mBrickSize - 1) / mBrickSize;
        mDimZ = (mExtentZ + mBrickSize - 1) / mBrickSize;
        const std::size_t mapCount = static_cast<std::size_t>(mDimX)
            * static_cast<std::size_t>(mDimY) * static_cast<std::size_t>(mDimZ);
        mBrickMap.assign(mapCount, kMissingBrick);

        // Allocate only bricks containing at least one active density voxel.
        for (int z = mMin.z(); z <= mMax.z(); ++z) {
            for (int y = mMin.y(); y <= mMax.y(); ++y) {
                for (int x = mMin.x(); x <= mMax.x(); ++x) {
                    if (!source.tree().isValueOn(openvdb::Coord(x, y, z))) continue;
                    const int bx = (x - mMin.x()) / mBrickSize;
                    const int by = (y - mMin.y()) / mBrickSize;
                    const int bz = (z - mMin.z()) / mBrickSize;
                    const std::size_t mapIndex = mapOffset(bx, by, bz);
                    if (mBrickMap[mapIndex] == kMissingBrick) {
                        mBrickMap[mapIndex] = mBrickCount++;
                    }
                }
            }
        }
        mValues.assign(static_cast<std::size_t>(mBrickCount) * mBrickVoxelCount, 0.0f);

        for (int bz = 0; bz < mDimZ; ++bz) {
            for (int by = 0; by < mDimY; ++by) {
                for (int bx = 0; bx < mDimX; ++bx) {
                    const std::uint32_t brick = mBrickMap[mapOffset(bx, by, bz)];
                    if (brick == kMissingBrick) continue;
                    for (int lz = 0; lz < mBrickSize; ++lz) {
                        for (int ly = 0; ly < mBrickSize; ++ly) {
                            for (int lx = 0; lx < mBrickSize; ++lx) {
                                const int x = mMin.x() + bx * mBrickSize + lx;
                                const int y = mMin.y() + by * mBrickSize + ly;
                                const int z = mMin.z() + bz * mBrickSize + lz;
                                if (x > mMax.x() || y > mMax.y() || z > mMax.z()) continue;
                                const std::size_t local = static_cast<std::size_t>(
                                    (lz * mBrickSize + ly) * mBrickSize + lx);
                                mValues[static_cast<std::size_t>(brick) * mBrickVoxelCount + local] =
                                    source.tree().getValue(openvdb::Coord(x, y, z));
                            }
                        }
                    }
                }
            }
        }
        mBuildNanoseconds = std::chrono::duration_cast<std::chrono::nanoseconds>(
            Clock::now() - start).count();
    }

    float sampleWorld(const openvdb::math::Transform& transform,
                      const std::array<double, 3>& world) const {
        const openvdb::Vec3d index = transform.worldToIndex(
            openvdb::Vec3d(world[0], world[1], world[2]));
        const int x0 = static_cast<int>(std::floor(index.x()));
        const int y0 = static_cast<int>(std::floor(index.y()));
        const int z0 = static_cast<int>(std::floor(index.z()));
        const float fx = static_cast<float>(index.x() - x0);
        const float fy = static_cast<float>(index.y() - y0);
        const float fz = static_cast<float>(index.z() - z0);
        const float c00 = fetch(x0, y0, z0) * (1.0f - fx) + fetch(x0 + 1, y0, z0) * fx;
        const float c10 = fetch(x0, y0 + 1, z0) * (1.0f - fx) + fetch(x0 + 1, y0 + 1, z0) * fx;
        const float c01 = fetch(x0, y0, z0 + 1) * (1.0f - fx) + fetch(x0 + 1, y0, z0 + 1) * fx;
        const float c11 = fetch(x0, y0 + 1, z0 + 1) * (1.0f - fx)
            + fetch(x0 + 1, y0 + 1, z0 + 1) * fx;
        const float c0 = c00 * (1.0f - fy) + c10 * fy;
        const float c1 = c01 * (1.0f - fy) + c11 * fy;
        return c0 * (1.0f - fz) + c1 * fz;
    }

    std::uint32_t brickCount() const { return mBrickCount; }
    std::uint64_t bytes() const {
        return static_cast<std::uint64_t>(mBrickMap.size() * sizeof(std::uint32_t)
            + mValues.size() * sizeof(float));
    }
    std::int64_t buildNanoseconds() const { return mBuildNanoseconds; }

private:
    void require(bool condition, const char* message) const {
        if (!condition) {
            std::cerr << "Brick atlas evaluation failure: " << message << '\n';
            std::exit(1);
        }
    }

    std::size_t mapOffset(int x, int y, int z) const {
        return (static_cast<std::size_t>(z) * static_cast<std::size_t>(mDimY)
            + static_cast<std::size_t>(y)) * static_cast<std::size_t>(mDimX)
            + static_cast<std::size_t>(x);
    }

    float fetch(int x, int y, int z) const {
        const int rx = x - mMin.x();
        const int ry = y - mMin.y();
        const int rz = z - mMin.z();
        if (rx < 0 || ry < 0 || rz < 0
            || rx >= mExtentX || ry >= mExtentY || rz >= mExtentZ) return 0.0f;
        const int bx = rx / mBrickSize;
        const int by = ry / mBrickSize;
        const int bz = rz / mBrickSize;
        const std::uint32_t brick = mBrickMap[mapOffset(bx, by, bz)];
        if (brick == kMissingBrick) return 0.0f;
        const int lx = rx % mBrickSize;
        const int ly = ry % mBrickSize;
        const int lz = rz % mBrickSize;
        const std::size_t local = static_cast<std::size_t>(
            (lz * mBrickSize + ly) * mBrickSize + lx);
        return mValues[static_cast<std::size_t>(brick) * mBrickVoxelCount + local];
    }

    int mBrickSize;
    std::size_t mBrickVoxelCount;
    openvdb::Coord mMin;
    openvdb::Coord mMax;
    int mExtentX = 0, mExtentY = 0, mExtentZ = 0;
    int mDimX = 0, mDimY = 0, mDimZ = 0;
    std::uint32_t mBrickCount = 0;
    std::vector<std::uint32_t> mBrickMap;
    std::vector<float> mValues;
    std::int64_t mBuildNanoseconds = 0;
};

void require(bool condition, const char* message) {
    if (!condition) {
        std::cerr << "Brick atlas evaluation failure: " << message << '\n';
        std::exit(1);
    }
}
} // namespace

int main() {
    openvdb::initialize();
    auto source = openvdb::FloatGrid::create(0.0f);
    source->setName("density");
    source->setGridClass(openvdb::GRID_FOG_VOLUME);
    source->setTransform(openvdb::math::Transform::createLinearTransform(0.5));
    auto accessor = source->getAccessor();
    for (int z = -24; z <= 24; ++z) {
        for (int y = -24; y <= 24; ++y) {
            for (int x = -24; x <= 24; ++x) {
                const double distance = std::sqrt(double(x*x + y*y + z*z));
                if (distance <= 24.0) {
                    accessor.setValueOn(openvdb::Coord(x, y, z),
                        static_cast<float>(1.0 - distance / 30.0));
                }
            }
        }
    }

    using Sampler = openvdb::tools::GridSampler<
        openvdb::FloatGrid::ConstAccessor, openvdb::tools::BoxSampler>;
    Sampler reference(source->getConstAccessor(), source->transform());
    std::vector<std::array<double, 3>> positions(kSampleCount);
    for (std::size_t i = 0; i < kSampleCount; ++i) {
        positions[i] = {
            (static_cast<double>((i * 37) % 129) - 64.0) * 0.25,
            (static_cast<double>((i * 53) % 129) - 64.0) * 0.25,
            (static_cast<double>((i * 97) % 129) - 64.0) * 0.25
        };
    }

    std::cout << std::setprecision(9)
              << "brick_size,brick_count,map_bytes,value_bytes,total_bytes,build_ns,ns_per_sample,samples_per_second,checksum\n";
    for (const int brickSize : {4, 8, 16}) {
        DensityBrickGrid bricks(*source, brickSize);
        for (const auto& position : positions) {
            const float expected = reference.wsSample(
                openvdb::Vec3d(position[0], position[1], position[2]));
            const float actual = bricks.sampleWorld(source->transform(), position);
            require(std::abs(expected - actual) <= 1e-5f,
                "brick atlas interpolation differs from OpenVDB");
        }
        const Result result = measure([&] {
            double checksum = 0.0;
            for (const auto& position : positions) {
                checksum += bricks.sampleWorld(source->transform(), position);
            }
            return checksum;
        });
        const double throughput = 1e9 / result.nanosecondsPerSample;
        const std::uint64_t valueBytes = static_cast<std::uint64_t>(
            bricks.brickCount()) * static_cast<std::uint64_t>(brickSize * brickSize * brickSize)
            * sizeof(float);
        const std::uint64_t mapBytes = bricks.bytes() - valueBytes;
        std::cout << brickSize << ',' << bricks.brickCount() << ',' << mapBytes << ','
                  << valueBytes << ',' << bricks.bytes() << ',' << bricks.buildNanoseconds()
                  << ',' << result.nanosecondsPerSample << ',' << throughput << ','
                  << result.checksum << '\n';
    }
    return 0;
}
