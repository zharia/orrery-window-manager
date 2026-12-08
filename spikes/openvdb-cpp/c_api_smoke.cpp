#include "openvdb_c_api.h"
#include <openvdb/openvdb.h>
#include <openvdb/io/File.h>
#include <cstdlib>
#include <cstdio>
#include <string>
#include <vector>
static void check(bool ok,int line){if(!ok){std::fprintf(stderr,"check failed at line %d\n",line);std::abort();}}
#define CHECK(x) check((x),__LINE__)
int main(){
 std::fprintf(stderr,"stage 0\n");
 openvdb::initialize();auto grid=openvdb::FloatGrid::create(0.0f);grid->setName("density");grid->setGridClass(openvdb::GRID_FOG_VOLUME);
 grid->setTransform(openvdb::math::Transform::createLinearTransform(1.0));grid->tree().setValueOn(openvdb::Coord(0,0,0),.75f);
 const std::string path="/tmp/orrery-openvdb-c-api-smoke.vdb";{openvdb::io::File file(path);file.write({grid});file.close();}
 std::fprintf(stderr,"stage fixture\n");CHECK(orrery_openvdb_abi_version()==0x00010000U);size_t required=0;
 std::fprintf(stderr,"stage size\n");CHECK(orrery_openvdb_inspect_grid_v1(path.c_str(),"density",nullptr,0,&required)==6&&required>1);
 std::fprintf(stderr,"stage sized\n");std::vector<char> output(required);
 CHECK(orrery_openvdb_inspect_grid_v1(path.c_str(),"density",output.data(),output.size(),&required)==0);
 std::fprintf(stderr,"stage decoded\n");const std::string json(output.data());
 CHECK(json.find("\"schemaVersion\":1")!=std::string::npos);
 CHECK(json.find("\"gridName\":\"density\"")!=std::string::npos);CHECK(json.find("\"activeVoxelCount\":1")!=std::string::npos);
 std::fprintf(stderr,"stage tiny\n");char tiny[2]={'x','x'};
 CHECK(orrery_openvdb_inspect_grid_v1(path.c_str(),"density",tiny,sizeof(tiny),&required)==6&&tiny[0]=='x'&&tiny[1]=='x');
 std::fprintf(stderr,"stage missing\n");CHECK(orrery_openvdb_inspect_grid_v1(path.c_str(),"missing",output.data(),output.size(),&required)==3);
 std::fprintf(stderr,"stage null\n");CHECK(orrery_openvdb_inspect_grid_v1(nullptr,"density",output.data(),output.size(),&required)==1);
 std::remove(path.c_str());std::fprintf(stderr,"stage done\n");
}
