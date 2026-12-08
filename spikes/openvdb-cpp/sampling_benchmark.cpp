#include "openvdb_c_api.h"

#include <openvdb/openvdb.h>
#include <openvdb/io/File.h>

#include <algorithm>
#include <array>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <iostream>
#include <numeric>
#include <string>
#include <vector>

namespace {
using Clock = std::chrono::steady_clock;
constexpr std::size_t kSampleCount = 65536;
constexpr int kMeasuredPasses = 7;
constexpr int kWarmupPasses = 2;
constexpr std::array<std::size_t, 8> kBatchSizes{
    1, 16, 64, 256, 1024, 4096, 16384, 65536
};

struct Result {
    double nanosecondsPerSample = 0.0;
    double checksum = 0.0;
};

template <typename Operation>
Result measure(Operation&& operation, int passes) {
    std::vector<double> durations;
    durations.reserve(static_cast<std::size_t>(passes));
    double checksum = 0.0;
    for (int pass = 0; pass < passes; ++pass) {
        const auto start = Clock::now();
        checksum += operation();
        const auto elapsed = std::chrono::duration_cast<std::chrono::nanoseconds>(
            Clock::now() - start).count();
        if (pass >= kWarmupPasses) durations.push_back(static_cast<double>(elapsed));
    }
    std::sort(durations.begin(), durations.end());
    return {durations[durations.size() / 2] / static_cast<double>(kSampleCount), checksum};
}

void require(bool condition, const char* message) {
    if (!condition) {
        std::cerr << "benchmark failure: " << message << '\n';
        std::exit(1);
    }
}
} // namespace

int main() {
    openvdb::initialize();
    const std::string path = "/tmp/orrery-openvdb-sampling-benchmark.vdb";

    auto grid = openvdb::FloatGrid::create(0.0f);
    grid->setName("density");
    grid->setGridClass(openvdb::GRID_FOG_VOLUME);
    grid->setTransform(openvdb::math::Transform::createLinearTransform(0.5));
    auto accessor = grid->getAccessor();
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
    {
        openvdb::io::File file(path);
        file.write({grid});
        file.close();
    }

    void* handle = nullptr;
    require(orrery_openvdb_grid_load_v1(path.c_str(), "density", &handle) == 0 && handle,
        "could not load benchmark grid");

    std::vector<double> positions(kSampleCount * 3);
    for (std::size_t i = 0; i < kSampleCount; ++i) {
        // Deterministic, spatially distributed samples spanning active and background space.
        const auto x = static_cast<int>((i * 37) % 129) - 64;
        const auto y = static_cast<int>((i * 53) % 129) - 64;
        const auto z = static_cast<int>((i * 97) % 129) - 64;
        positions[i * 3] = static_cast<double>(x) * 0.25;
        positions[i * 3 + 1] = static_cast<double>(y) * 0.25;
        positions[i * 3 + 2] = static_cast<double>(z) * 0.25;
    }

    std::vector<float> scalarValues(kSampleCount);
    std::vector<std::uint8_t> scalarActive(kSampleCount);
    const auto scalar = measure([&] {
        double checksum = 0.0;
        for (std::size_t i = 0; i < kSampleCount; ++i) {
            require(orrery_openvdb_grid_sample_world_v1(
                handle, positions[i * 3], positions[i * 3 + 1], positions[i * 3 + 2],
                &scalarValues[i], &scalarActive[i]) == 0, "scalar sample failed");
            checksum += scalarValues[i] + static_cast<double>(scalarActive[i]);
        }
        return checksum;
    }, kWarmupPasses + kMeasuredPasses);

    std::cout << "batch_size,sample_count,scalar_ns_per_sample,batch_ns_per_sample,speedup\n";
    for (const std::size_t batchSize : kBatchSizes) {
        std::vector<float> values(kSampleCount);
        std::vector<std::uint8_t> active(kSampleCount);
        const auto batched = measure([&] {
            double checksum = 0.0;
            for (std::size_t offset = 0; offset < kSampleCount; offset += batchSize) {
                const std::size_t count = std::min(batchSize, kSampleCount - offset);
                require(orrery_openvdb_grid_sample_world_batch_v1(
                    handle, positions.data() + offset * 3, count,
                    values.data() + offset, active.data() + offset) == 0,
                    "batch sample failed");
            }
            for (std::size_t i = 0; i < kSampleCount; ++i) {
                require(std::abs(values[i] - scalarValues[i]) <= 1e-6f
                    && active[i] == scalarActive[i], "scalar/batch result mismatch");
                checksum += values[i] + static_cast<double>(active[i]);
            }
            return checksum;
        }, kWarmupPasses + kMeasuredPasses);
        require(std::abs(batched.checksum - scalar.checksum) <= 1e-4,
            "scalar/batch checksum mismatch");
        const double speedup = scalar.nanosecondsPerSample / batched.nanosecondsPerSample;
        std::cout << batchSize << ',' << kSampleCount << ','
                  << scalar.nanosecondsPerSample << ',' << batched.nanosecondsPerSample
                  << ',' << speedup << '\n';
    }

    orrery_openvdb_grid_release_v1(handle);
    std::remove(path.c_str());
    return 0;
}
