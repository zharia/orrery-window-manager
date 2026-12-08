#include <openvdb/openvdb.h>
#include <openvdb/tools/Interpolation.h>
#include <nanovdb/tools/CreateNanoGrid.h>
#include <nanovdb/math/SampleFromVoxels.h>

#include <algorithm>
#include <array>
#include <chrono>
#include <cmath>
#include <cstdint>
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
        static_cast<int>(std::floor(index.x() + 0.5)),
        static_cast<int>(std::floor(index.y() + 0.5)),
        static_cast<int>(std::floor(index.z() + 0.5)));
}

nanovdb::Coord nearestNanoIndex(const nanovdb::Vec3d& index) {
    return nanovdb::Coord(
        static_cast<int>(std::floor(index.x() + 0.5)),
        static_cast<int>(std::floor(index.y() + 0.5)),
        static_cast<int>(std::floor(index.z() + 0.5)));
}

void require(bool condition, const char* message) {
    if (!condition) {
        std::cerr << "NanoVDB evaluation failure: " << message << '\n';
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
    auto nanoHandle = nanovdb::tools::createNanoGrid(*source);
    const auto conversionNs = std::chrono::duration_cast<std::chrono::nanoseconds>(
        Clock::now() - conversionStart).count();
    const auto* nanoGrid = nanoHandle.grid<float>();
    require(nanoGrid != nullptr, "NanoVDB conversion did not produce a FloatGrid");

    auto openAccessor = source->getConstAccessor();
    auto nanoAccessor = nanoGrid->getAccessor();
    using OpenSampler = openvdb::tools::GridSampler<
        openvdb::FloatGrid::ConstAccessor, openvdb::tools::BoxSampler>;
    using NanoSampler = nanovdb::math::SampleFromVoxels<decltype(nanoAccessor), 1>;
    OpenSampler openSampler(openAccessor, source->transform());
    NanoSampler nanoSampler(nanoAccessor);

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

    const double openThroughput = 1e9 / openResult.nanosecondsPerSample;
    const double nanoThroughput = 1e9 / nanoResult.nanosecondsPerSample;
    std::cout << std::setprecision(9)
              << "nanovdb_conversion,source_bytes=" << source->memUsage()
              << ",nano_bytes=" << nanoHandle.bufferSize()
              << ",conversion_ns=" << conversionNs
              << ",byte_ratio=" << static_cast<double>(nanoHandle.bufferSize())
                    / static_cast<double>(source->memUsage())
              << '\n'
              << "representation,sample_count,ns_per_sample,samples_per_second,active_samples,checksum\n"
              << "openvdb," << kSampleCount << ',' << openResult.nanosecondsPerSample << ','
              << openThroughput << ',' << openResult.activeSamples / (kWarmupPasses + kMeasuredPasses)
              << ',' << openResult.checksum << '\n'
              << "nanovdb," << kSampleCount << ',' << nanoResult.nanosecondsPerSample << ','
              << nanoThroughput << ',' << nanoResult.activeSamples / (kWarmupPasses + kMeasuredPasses)
              << ',' << nanoResult.checksum << '\n';
    return 0;
}
