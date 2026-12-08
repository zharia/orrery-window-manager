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
 * 6 insufficient buffer, 7 unexpected native exception.
 * No OpenVDB object, native allocation or pointer crosses this ABI. */
ORRERY_OPENVDB_API int32_t orrery_openvdb_inspect_grid_v1(
 const char* asset_path,const char* grid_name,char* output,
 size_t output_capacity,size_t* output_required);
#ifdef __cplusplus
}
#endif
