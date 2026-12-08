#pragma once
#include <stddef.h>
#include <stdint.h>
#if defined(_WIN32)
# if defined(ORRERY_OPENVDB_BUILD)
#  define ORRERY_OPENVDB_API __declspec(dllexport)
# else
#  define ORRERY_OPENVDB_API __declspec(dllimport)
# endif
#else
# define ORRERY_OPENVDB_API __attribute__((visibility("default")))
#endif
#ifdef __cplusplus
extern "C" {
#endif
ORRERY_OPENVDB_API uint32_t orrery_openvdb_abi_version(void);
/** Inspect one supported FloatGrid from an already resolver-staged VDB file.
 * output_required includes NUL. A NULL/zero-capacity call is a size query.
 * Codes: 0 success, 1 invalid argument, 2 file error, 3 grid missing,
 * 4 unsupported grid/type/semantic, 5 invalid metadata/transform,
 * 6 insufficient buffer, 7 unexpected native exception. */
ORRERY_OPENVDB_API int32_t orrery_openvdb_inspect_grid_v1(
 const char* asset_path,const char* grid_name,char* output,
 size_t output_capacity,size_t* output_required);
/** Load a supported FloatGrid into an opaque library-owned handle. Tokens are
 * monotonically allocated and never reused during the process lifetime.
 * Codes 1-7 match inspect_grid; code 8 denotes an invalid/stale handle. */
ORRERY_OPENVDB_API int32_t orrery_openvdb_grid_load_v1(
 const char* asset_path,const char* grid_name,void** output_handle);
/** Emit schema-v1 metadata for a live opaque grid handle. */
ORRERY_OPENVDB_API int32_t orrery_openvdb_grid_metadata_v1(
 void* handle,char* output,size_t output_capacity,size_t* output_required);
/** Sample world-space metres. active=1 when the nearest voxel is active.
 * Code 9 denotes a non-finite sampled value. */
ORRERY_OPENVDB_API int32_t orrery_openvdb_grid_sample_world_v1(
 void* handle,double world_x,double world_y,double world_z,
 float* output_value,uint8_t* output_active);
/** Sample a bounded batch of world-space positions.
 * positions_xyz contains count consecutive XYZ triples; values and active each
 * contain count output elements. count must be in [1, 65536]. Code 10 denotes
 * an invalid batch count.
 */
ORRERY_OPENVDB_API int32_t orrery_openvdb_grid_sample_world_batch_v1(
 void* handle,const double* positions_xyz,size_t count,float* output_values,
 uint8_t* output_active);
/** Release a handle returned by grid_load. Null is accepted as a no-op. An
 * operation that acquired shared ownership before release may finish; later
 * lookups of the released token fail. */
ORRERY_OPENVDB_API void orrery_openvdb_grid_release_v1(void* handle);
#ifdef __cplusplus
}
#endif
