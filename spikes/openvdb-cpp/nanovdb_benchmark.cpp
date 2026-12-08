#include <openvdb/openvdb.h>
#include <openvdb/tools/Interpolation.h>
#include <nanovdb/util/OpenToNanoVDB.h>
#include <nanovdb/util/SampleFromVoxels.h>
#define PNANOVDB_C
#define PNANOVDB_ADDRESS_32
#define PNANOVDB_BUF_BOUNDS_CHECK
#include <nanovdb/PNanoVDB.h>

#include <algorithm>
#include <array>
#include <chrono>
#include <cmath>
#include <cstdint>
#include <cstdlib>
#include <iomanip>
#include <iostream>
#include <numeric>
#include <string>
#include <utility>
#include <vector>

namespace {
using Clock = std::chrono::steady_clock;
constexpr std::size_t kSampleCount = 65536;
constexpr int kWarmupPasses = 2;
constexpr int kMeasuredPasses = 7;

struct Result {
    double nanosecondsPerSample = 0.0;
    double checksum = 0.0;
    std::size_t activeSamples = 0;
};

template <typename Operation>
Result measure(Operation&& operation) {
    std::vector<double> durations;
    durations.reserve(kMeasuredPasses);
    double checksum = 0.0;
    std::size_t activeSamples = 0;
    for (int pass = 0; pass < kWarmupPasses + kMeasuredPasses; ++pass) {
        const auto start = Clock::now();
        const auto result = operation();
        const auto elapsed = std::chrono::duration_cast<std::chrono::nanoseconds>(
            Clock::now() - start).count();
        checksum += result.first;
        activeSamples += result.second;
        if (pass >= kWarmupPasses) durations.push_back(static_cast<double>(elapsed));
    }
    std::sort(durations.begin(), durations.end());
    return {
        durations[durations.size() / 2] / static_cast<double>(kSampleCount),
        checksum,
        activeSamples
    };
}

openvdb::Coord nearestOpenVdbIndex(const openvdb::Vec3d& index) {
    return openvdb::Coord(
        static_cast<int>(std::floor(index[0] + 0.5)),
        static_cast<int>(std::floor(index[1] + 0.5)),
        static_cast<int>(std::floor(index[2] + 0.5)));
}

nanovdb::Coord nearestNanoIndex(const nanovdb::Vec3d& index) {
    return nanovdb::Coord(
        static_cast<int>(std::floor(index[0] + 0.5)),
        static_cast<int>(std::floor(index[1] + 0.5)),
        static_cast<int>(std::floor(index[2] + 0.5)));
}

void require(bool condition, const char* message) {
    if (!condition) {
        std::cerr << "NanoVDB evaluation failure: " << message << '\n';
        std::exit(1);
    }
}
class PointerlessNanoSampler {
public:
    explicit PointerlessNanoSampler(nanovdb::GridHandle<nanovdb::HostBuffer>& handle) {
        require(handle.size() % sizeof(std::uint32_t) == 0,
            "NanoVDB buffer is not word aligned");
        require(handle.size() <= std::numeric_limits<std::uint32_t>::max(),
            "NanoVDB buffer exceeds 32-bit pointerless addressing");
        mBuffer = pnanovdb_make_buf(
            reinterpret_cast<std::uint32_t*>(handle.data()), handle.size() / sizeof(std::uint32_t));
        mGrid.address.byte_offset = 0;
        const auto tree = pnanovdb_grid_get_tree(mBuffer, mGrid);
        const auto root = pnanovdb_tree_get_root(mBuffer, tree);
        mMap = pnanovdb_grid_get_map(mBuffer, mGrid);
        pnanovdb_readaccessor_init(&mAccessor, root);
        require(pnanovdb_grid_get_grid_type(mBuffer, mGrid) == PNANOVDB_GRID_TYPE_FLOAT,
            "pointerless grid type is not FloatGrid");
    }

    std::pair<float, bool> sample(const std::array<double, 3>& position) {
        pnanovdb_vec3_t world{
            static_cast<float>(position[0]),
            static_cast<float>(position[1]),
            static_cast<float>(position[2])
        };
        const pnanovdb_vec3_t index = pnanovdb_map_apply_inverse(mBuffer, mMap, &world);
        const int x0 = static_cast<int>(std::floor(index.x));
        const int y0 = static_cast<int>(std::floor(index.y));
        const int z0 = static_cast<int>(std::floor(index.z));
        const float fx = index.x - static_cast<float>(x0);
        const float fy = index.y - static_cast<float>(y0);
        const float fz = index.z - static_cast<float>(z0);

        const auto valueAt = [&](int x, int y, int z) {
            pnanovdb_coord_t coord{x, y, z};
            const auto address = pnanovdb_readaccessor_get_value_address(
                PNANOVDB_GRID_TYPE_FLOAT, mBuffer, &mAccessor, &coord);
            return pnanovdb_read_float(mBuffer, address);
        };
        const float c00 = valueAt(x0, y0, z0) * (1.0f - fx)
            + valueAt(x0 + 1, y0, z0) * fx;
        const float c10 = valueAt(x0, y0 + 1, z0) * (1.0f - fx)
            + valueAt(x0 + 1, y0 + 1, z0) * fx;
        const float c01 = valueAt(x0, y0, z0 + 1) * (1.0f - fx)
            + valueAt(x0 + 1, y0, z0 + 1) * fx;
        const float c11 = valueAt(x0, y0 + 1, z0 + 1) * (1.0f - fx)
            + valueAt(x0 + 1, y0 + 1, z0 + 1) * fx;
        const float c0 = c00 * (1.0f - fy) + c10 * fy;
        const float c1 = c01 * (1.0f - fy) + c11 * fy;
        const float value = c0 * (1.0f - fz) + c1 * fz;

        pnanovdb_coord_t nearest{
            static_cast<int>(std::floor(index.x + 0.5f)),
            static_cast<int>(std::floor(index.y + 0.5f)),
            static_cast<int>(std::floor(index.z + 0.5f))
        };
        const bool active = pnanovdb_readaccessor_is_active(
            PNANOVDB_GRID_TYPE_FLOAT, mBuffer, &mAccessor, &nearest) != 0;
        return {value, active};
    }

private:
    pnanovdb_buf_t mBuffer{};
    pnanovdb_grid_handle_t mGrid{};
    pnanovdb_map_handle_t mMap{};
    pnanovdb_readaccessor_t mAccessor{};
};

} // namespace

int main() {
    openvdb::initialize();

    auto source = openvdb::FloatGrid::create(0.0f);
    source->setName("density");
    source->setGridClass(openvdb::GRID_FOG_VOLUME);
    source->setTransform(openvdb::math::Transform::createLinearTransform(0.5));
    auto sourceAccessor = source->getAccessor();
    for (int z = -24; z <= 24; ++z) {
        for (int y = -24; y <= 24; ++y) {
            for (int x = -24; x <= 24; ++x) {
                const double distance = std::sqrt(double(x*x + y*y + z*z));
                if (distance <= 24.0) {
                    sourceAccessor.setValueOn(
                        openvdb::Coord(x, y, z),
                        static_cast<float>(1.0 - distance / 30.0));
                }
            }
        }
    }

    const auto conversionStart = Clock::now();
    auto nanoHandle = nanovdb::openToNanoVDB(*source);
    const auto conversionNs = std::chrono::duration_cast<std::chrono::nanoseconds>(
        Clock::now() - conversionStart).count();
    const auto* nanoGrid = nanoHandle.grid<float>();
    require(nanoGrid != nullptr, "NanoVDB conversion did not produce a FloatGrid");

    auto openAccessor = source->getConstAccessor();
    auto nanoAccessor = nanoGrid->getAccessor();
    using OpenSampler = openvdb::tools::GridSampler<
        openvdb::FloatGrid::ConstAccessor, openvdb::tools::BoxSampler>;
    using NanoSampler = nanovdb::SampleFromVoxels<decltype(nanoAccessor), 1>;
    OpenSampler openSampler(openAccessor, source->transform());
    NanoSampler nanoSampler(nanoAccessor);
    PointerlessNanoSampler pointerlessSampler(nanoHandle);

    std::vector<std::array<double, 3>> positions(kSampleCount);
    for (std::size_t i = 0; i < kSampleCount; ++i) {
        positions[i] = {
            (static_cast<double>((i * 37) % 129) - 64.0) * 0.25,
            (static_cast<double>((i * 53) % 129) - 64.0) * 0.25,
            (static_cast<double>((i * 97) % 129) - 64.0) * 0.25
        };
    }

    // Validate interpolation and active-state parity before collecting timings.
    for (const auto& position : positions) {
        const openvdb::Vec3d openWorld(position[0], position[1], position[2]);
        const openvdb::Vec3d openIndex = source->transform().worldToIndex(openWorld);
        const nanovdb::Vec3d nanoWorld(position[0], position[1], position[2]);
        const nanovdb::Vec3d nanoIndex = nanoGrid->worldToIndex(nanoWorld);
        const float openValue = openSampler.wsSample(openWorld);
        const float nanoValue = nanoSampler(nanoIndex);
        const bool openActive = source->tree().isValueOn(nearestOpenVdbIndex(openIndex));
        const bool nanoActive = nanoGrid->tree().isActive(nearestNanoIndex(nanoIndex));
        require(std::isfinite(openValue) && std::isfinite(nanoValue),
            "non-finite interpolated sample");
        require(std::abs(openValue - nanoValue) <= 1e-5f,
            "OpenVDB and NanoVDB interpolation differ");
        require(openActive == nanoActive,
            "OpenVDB and NanoVDB active-state results differ");
        const auto pointerless = pointerlessSampler.sample(position);
        require(std::abs(openValue - pointerless.first) <= 1e-4f,
            "NanoVDB pointerless interpolation differs");
        require(openActive == pointerless.second,
            "NanoVDB pointerless active-state result differs");
    }

    const auto openResult = measure([&] {
        double checksum = 0.0;
        std::size_t active = 0;
        for (const auto& position : positions) {
            const openvdb::Vec3d world(position[0], position[1], position[2]);
            const openvdb::Vec3d index = source->transform().worldToIndex(world);
            checksum += openSampler.wsSample(world);
            active += source->tree().isValueOn(nearestOpenVdbIndex(index)) ? 1u : 0u;
        }
        return std::make_pair(checksum, active);
    });

    const auto nanoResult = measure([&] {
        double checksum = 0.0;
        std::size_t active = 0;
        for (const auto& position : positions) {
            const nanovdb::Vec3d world(position[0], position[1], position[2]);
            const nanovdb::Vec3d index = nanoGrid->worldToIndex(world);
            checksum += nanoSampler(index);
            active += nanoGrid->tree().isActive(nearestNanoIndex(index)) ? 1u : 0u;
        }
        return std::make_pair(checksum, active);
    });

    require(std::abs(openResult.checksum - nanoResult.checksum) <= 1e-3,
        "timed sampling checksums differ");
    require(openResult.activeSamples == nanoResult.activeSamples,
        "timed active-sample counts differ");

    const auto pointerlessResult = measure([&] {
        double checksum = 0.0;
        std::size_t active = 0;
        for (const auto& position : positions) {
            const auto sample = pointerlessSampler.sample(position);
            checksum += sample.first;
            active += sample.second ? 1u : 0u;
        }
        return std::make_pair(checksum, active);
    });

    const double checksumTolerance = 1e-5 * static_cast<double>(kSampleCount)
        * static_cast<double>(kWarmupPasses + kMeasuredPasses);
    require(std::abs(openResult.checksum - nanoResult.checksum) <= checksumTolerance,
        "OpenVDB and NanoVDB timed checksums differ");
    require(std::abs(nanoResult.checksum - pointerlessResult.checksum) <= checksumTolerance,
        "NanoVDB and pointerless timed checksums differ");
    require(openResult.activeSamples == nanoResult.activeSamples
        && nanoResult.activeSamples == pointerlessResult.activeSamples,
        "timed active-sample counts differ");

    const double openThroughput = 1e9 / openResult.nanosecondsPerSample;
    const double nanoThroughput = 1e9 / nanoResult.nanosecondsPerSample;
    const double pointerlessThroughput = 1e9 / pointerlessResult.nanosecondsPerSample;
    std::cout << std::setprecision(9)
              << "nanovdb_conversion,source_bytes=" << source->memUsage()
              << ",nano_bytes=" << nanoHandle.size()
              << ",conversion_ns=" << conversionNs
              << ",byte_ratio=" << static_cast<double>(nanoHandle.size())
                    / static_cast<double>(source->memUsage())
              << '\n'
              << "representation,sample_count,ns_per_sample,samples_per_second,active_samples,checksum\n"
              << "openvdb," << kSampleCount << ',' << openResult.nanosecondsPerSample << ','
              << openThroughput << ',' << openResult.activeSamples / (kWarmupPasses + kMeasuredPasses)
              << ',' << openResult.checksum << '\n'
              << "nanovdb," << kSampleCount << ',' << nanoResult.nanosecondsPerSample << ','
              << nanoThroughput << ',' << nanoResult.activeSamples / (kWarmupPasses + kMeasuredPasses)
              << ',' << nanoResult.checksum << '\n'
              << "pnanovdb_pointerless," << kSampleCount << ','
              << pointerlessResult.nanosecondsPerSample << ',' << pointerlessThroughput << ','
              << pointerlessResult.activeSamples / (kWarmupPasses + kMeasuredPasses)
              << ',' << pointerlessResult.checksum << '\n';
    return 0;
}
