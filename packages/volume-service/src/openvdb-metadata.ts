import type { VolumeGridMetadata } from "@orrery/contracts";
export interface VerifiedVolumeIdentity { readonly bytes: number; readonly sha256: string }
export class OpenVdbMetadataError extends Error { constructor(message: string) { super(message); this.name = "OpenVdbMetadataError"; } }
type Vec3 = readonly [number, number, number];
type Bounds = { readonly min: Vec3; readonly max: Vec3 };
type RecordValue = Record<string, unknown>;
const isRecord = (v: unknown): v is RecordValue => typeof v === "object" && v !== null && !Array.isArray(v);
const finite = (v: unknown): v is number => typeof v === "number" && Number.isFinite(v);
const vec3 = (v: unknown, integer = false): v is Vec3 => Array.isArray(v) && v.length === 3 && v.every((n) => finite(n) && (!integer || Number.isSafeInteger(n)));
const validBounds = (v: unknown): v is Bounds => isRecord(v) && vec3(v.min) && vec3(v.max) && v.min.every((n,i) => n < (v.max as Vec3)[i]!);
const close = (a: number,b: number) => Math.abs(a-b) <= 1e-8 * Math.max(1,Math.abs(a),Math.abs(b));

function geometry(n: RecordValue): { matrix: readonly number[]; voxelSize: number; bounds: Bounds } {
  const m=n.indexToWorld, ib=n.activeIndexBounds;
  if (!Array.isArray(m) || m.length!==16 || !m.every(finite)) throw new OpenVdbMetadataError("indexToWorld must contain sixteen finite numbers");
  if (!isRecord(ib) || !vec3(ib.min,true) || !vec3(ib.max,true) || !ib.min.every((v,i)=>v<=(ib.max as Vec3)[i]!)) throw new OpenVdbMetadataError("invalid activeIndexBounds");
  if (Math.abs(m[3]!)>1e-9 || Math.abs(m[7]!)>1e-9 || Math.abs(m[11]!)>1e-9 || Math.abs(m[15]!-1)>1e-9) throw new OpenVdbMetadataError("non-affine row-vector transform");
  const axes=[[m[0]!,m[1]!,m[2]!],[m[4]!,m[5]!,m[6]!],[m[8]!,m[9]!,m[10]!]] as const;
  const lengths=axes.map(a=>Math.hypot(...a)), voxelSize=lengths[0]!;
  if (!Number.isFinite(voxelSize)||voxelSize<=0||lengths.some(v=>!close(v,voxelSize))) throw new OpenVdbMetadataError("anisotropic voxel transform");
  const dot=(a:readonly number[],b:readonly number[])=>a[0]!*b[0]!+a[1]!*b[1]!+a[2]!*b[2]!;
  if (Math.abs(dot(axes[0],axes[1]))>1e-8*voxelSize**2||Math.abs(dot(axes[0],axes[2]))>1e-8*voxelSize**2||Math.abs(dot(axes[1],axes[2]))>1e-8*voxelSize**2) throw new OpenVdbMetadataError("sheared or non-orthogonal voxel transform");
  const det=dot(axes[0],[axes[1][1]*axes[2][2]-axes[1][2]*axes[2][1],axes[1][2]*axes[2][0]-axes[1][0]*axes[2][2],axes[1][0]*axes[2][1]-axes[1][1]*axes[2][0]]);
  if (!Number.isFinite(det)||Math.abs(det)<=Number.MIN_VALUE) throw new OpenVdbMetadataError("singular voxel transform");
  const corners: Vec3[]=[];
  for(let c=0;c<8;c++){const p=[0,1,2].map(a=>(c&(1<<a))?(ib.max as Vec3)[a]!+.5:(ib.min as Vec3)[a]!-.5);corners.push([0,1,2].map(col=>p.reduce((s,v,row)=>s+v*m[row*4+col]!,m[12+col]!) as number) as unknown as Vec3);}
  const min=[0,1,2].map(a=>Math.min(...corners.map(p=>p[a]!))) as unknown as Vec3;
  const max=[0,1,2].map(a=>Math.max(...corners.map(p=>p[a]!))) as unknown as Vec3;
  if(!validBounds(n.boundsWorldMeters)) throw new OpenVdbMetadataError("invalid world bounds");
  if(!n.boundsWorldMeters.min.every((v,i)=>close(v,min[i]!))||!n.boundsWorldMeters.max.every((v,i)=>close(v,max[i]!))) throw new OpenVdbMetadataError("world bounds disagree with transformed voxel-cell bounds");
  return {matrix:m,voxelSize,bounds:{min,max}};
}

/** Adapt probe NDJSON to admission metadata. Asset identity is exclusively resolver-owned. */
export function adaptOpenVdbMetadata(stdout:string, asset:VerifiedVolumeIdentity):readonly VolumeGridMetadata[]{
  if(!Number.isSafeInteger(asset.bytes)||asset.bytes<=0||!/^[a-f0-9]{64}$/.test(asset.sha256)) throw new OpenVdbMetadataError("invalid resolver identity");
  const records:RecordValue[]=[];
  for(const line of stdout.split(/\r?\n/)){const s=line.trim();if(!s.startsWith("{"))continue;let v:unknown;try{v=JSON.parse(s);}catch{if(s.includes("openvdb_grid_metadata"))throw new OpenVdbMetadataError("malformed metadata JSON");continue;}if(isRecord(v)&&v.record==="openvdb_grid_metadata")records.push(v);}
  if(!records.length)throw new OpenVdbMetadataError("no metadata records");
  const expected=new Map<string,readonly [string,string]>([["density",["density","fog-volume"]],["smoke_density",["density","fog-volume"]],["fog_density",["density","fog-volume"]],["smoke_level_set",["level-set","level-set"]]]);
  const seen=new Set<string>();let count:number|undefined;
  const result:VolumeGridMetadata[]=[];
  for(const n of records){
    if(n.schemaVersion!==1)throw new OpenVdbMetadataError("unsupported schema version");
    if(typeof n.gridName!=="string"||!expected.has(n.gridName)||seen.has(n.gridName))throw new OpenVdbMetadataError("unexpected or duplicate grid name");
    seen.add(n.gridName);const [semantic,gridClass]=expected.get(n.gridName)!;
    if(n.fieldType!=="float"||n.semantic!==semantic||n.gridClass!==gridClass||n.valid!==true)throw new OpenVdbMetadataError("invalid native field contract");
    if(!Number.isSafeInteger(n.gridCount)|| (n.gridCount as number)<=0 || !Number.isSafeInteger(n.activeVoxelCount)||(n.activeVoxelCount as number)<=0)throw new OpenVdbMetadataError("invalid grid or active voxel count");
    if(count===undefined)count=n.gridCount as number;if(n.gridCount!==count)throw new OpenVdbMetadataError("inconsistent file grid count");
    const g=geometry(n);if(!finite(n.voxelSizeMeters)||!close(n.voxelSizeMeters,g.voxelSize))throw new OpenVdbMetadataError("voxel size disagrees with transform");
    result.push(Object.freeze({assetSha256:asset.sha256,assetBytes:asset.bytes,gridCount:count!,gridName:n.gridName,fieldType:"float",semantic:semantic as VolumeGridMetadata["semantic"],gridClass:gridClass as VolumeGridMetadata["gridClass"],activeVoxelCount:n.activeVoxelCount as number,voxelSizeMeters:g.voxelSize,indexToWorld:Object.freeze([...g.matrix]),boundsWorldMeters:Object.freeze({min:Object.freeze([...g.bounds.min]) as unknown as Vec3,max:Object.freeze([...g.bounds.max]) as unknown as Vec3})}));
  }
  if(count!==records.length)throw new OpenVdbMetadataError("metadata record count does not match file grid count");
  return Object.freeze(result);
}
