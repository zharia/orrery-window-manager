#include "openvdb_c_api.h"
#include <openvdb/openvdb.h>
#include <openvdb/io/File.h>
#include <algorithm>
#include <cmath>
#include <cstring>
#include <cstdio>
#include <iomanip>
#include <limits>
#include <mutex>
#include <sstream>
#include <string>
namespace {
std::once_flag init_flag;
bool supported(const std::string& name,const openvdb::FloatGrid& grid,std::string& semantic,std::string& cls) {
 if(grid.valueType()!="float") return false;
 if(name=="density"||name=="smoke_density"||name=="fog_density"){semantic="density";cls="fog-volume";return grid.getGridClass()==openvdb::GRID_FOG_VOLUME;}
 if(name=="smoke_level_set"){semantic="level-set";cls="level-set";return grid.getGridClass()==openvdb::GRID_LEVEL_SET;}
 return false;
}
std::string make_record(const openvdb::FloatGrid& grid,std::size_t gridCount,const std::string& semantic,const std::string& cls,bool& valid) {
 const auto active=grid.evalActiveVoxelBoundingBox();
 if(active.empty()||grid.activeVoxelCount()==0||gridCount==0){valid=false;return {};}
 const auto& tr=grid.transform();
 const openvdb::Vec3d o=tr.indexToWorld(openvdb::Vec3d(0.0));
 const openvdb::Vec3d x=tr.indexToWorld(openvdb::Vec3d(1,0,0))-o;
 const openvdb::Vec3d y=tr.indexToWorld(openvdb::Vec3d(0,1,0))-o;
 const openvdb::Vec3d z=tr.indexToWorld(openvdb::Vec3d(0,0,1))-o;
 const double voxel=x.length();
 const auto dot=[](const openvdb::Vec3d&a,const openvdb::Vec3d&b){return a.x()*b.x()+a.y()*b.y()+a.z()*b.z();};
 const double scale=std::max(1.0,voxel),square=std::max(1.0,voxel*voxel);
 const bool basis=std::isfinite(voxel)&&voxel>0&&std::abs(y.length()-voxel)<=1e-8*scale&&std::abs(z.length()-voxel)<=1e-8*scale
  &&std::abs(dot(x,y))<=1e-8*square&&std::abs(dot(x,z))<=1e-8*square&&std::abs(dot(y,z))<=1e-8*square;
 openvdb::Vec3d lo(std::numeric_limits<double>::infinity()),hi(-std::numeric_limits<double>::infinity());
 bool affine=true;
 for(int c=0;c<8;++c){
  const openvdb::Vec3d p((c&1)?active.max().x()+.5:active.min().x()-.5,(c&2)?active.max().y()+.5:active.min().y()-.5,(c&4)?active.max().z()+.5:active.min().z()-.5);
  const auto world=tr.indexToWorld(p),predicted=o+x*p.x()+y*p.y()+z*p.z();
  affine=affine&&(world-predicted).length()<=1e-8*std::max(1.0,world.length());
  for(int a=0;a<3;++a){lo[a]=std::min(lo[a],world[a]);hi[a]=std::max(hi[a],world[a]);}
 }
 valid=basis&&affine&&std::isfinite(grid.tree().getValue(active.min()));
 if(!valid)return {};
 const auto vec=[](std::ostringstream& s,const openvdb::Vec3d& v){s<<"["<<v.x()<<","<<v.y()<<","<<v.z()<<"]";};
 std::ostringstream s;s<<std::setprecision(17)<<"{\"record\":\"openvdb_grid_metadata\",\"schemaVersion\":1"
  <<",\"gridName\":\""<<grid.getName()<<"\",\"fieldType\":\"float\",\"semantic\":\""<<semantic
  <<"\",\"gridClass\":\""<<cls<<"\",\"gridCount\":"<<gridCount<<",\"activeVoxelCount\":"<<grid.activeVoxelCount()
  <<",\"voxelSizeMeters\":"<<voxel<<",\"indexToWorld\":["<<x.x()<<","<<x.y()<<","<<x.z()<<",0,"
  <<y.x()<<","<<y.y()<<","<<y.z()<<",0,"<<z.x()<<","<<z.y()<<","<<z.z()<<",0,"<<o.x()<<","<<o.y()<<","<<o.z()<<",1]"
  <<",\"activeIndexBounds\":{\"min\":";
 vec(s,openvdb::Vec3d(active.min().x(),active.min().y(),active.min().z()));s<<",\"max\":";
 vec(s,openvdb::Vec3d(active.max().x(),active.max().y(),active.max().z()));s<<"},\"boundsWorldMeters\":{\"min\":";
 vec(s,lo);s<<",\"max\":";vec(s,hi);s<<"},\"valid\":true}";return s.str();
}
}
extern "C" uint32_t orrery_openvdb_abi_version(void){return 0x00010000U;}
extern "C" int32_t orrery_openvdb_inspect_grid_v1(const char* path,const char* name,char* out,size_t cap,size_t* required){
 std::fprintf(stderr,"abi entry\n"); if(required)*required=0;
 if(!path||!*path||!name||!*name||!required||(!out&&cap!=0))return 1;
 try{
  std::fprintf(stderr,"abi before init\n");std::call_once(init_flag,[]{openvdb::initialize();});std::fprintf(stderr,"abi after init\n");
  std::fprintf(stderr,"abi before open\n");openvdb::io::File file(path);file.open();std::fprintf(stderr,"abi after open\n");const size_t count=file.getGrids()->size();
  openvdb::GridBase::Ptr base;
  std::fprintf(stderr,"abi before read\n");try{base=file.readGrid(name);}catch(...){file.close();return 3;}std::fprintf(stderr,"abi after read %p\n",base.get());
  file.close();std::fprintf(stderr,"abi after close\n");auto grid=openvdb::gridPtrCast<openvdb::FloatGrid>(base);if(!grid)return 4;std::fprintf(stderr,"abi after cast\n");
  std::string semantic,cls;if(!supported(name,*grid,semantic,cls))return 4;
  std::fprintf(stderr,"abi before record\n");bool valid=false;const std::string record=make_record(*grid,count,semantic,cls,valid);std::fprintf(stderr,"abi after record\n");if(!valid||record.empty())return 5;
  *required=record.size()+1;if(!out||cap<*required)return 6;
  std::memcpy(out,record.c_str(),*required);return 0;
 }catch(const openvdb::IoError&){return 2;}catch(...){return 7;}
}
