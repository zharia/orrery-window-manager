import test from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtemp, readdir, rm, writeFile, readFile } from "node:fs/promises";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { loadVolumeSnapshot, VolumeLoadError } from "../dist/index.js";

const bytes=Buffer.from("VDB test fixture payload");
const digest=createHash("sha256").update(bytes).digest("hex");
const descriptor=()=>({contractVersion:1,sceneId:"scene-a",sceneRevision:4,volumeEntityId:"volume-a",assetUri:"cloud.vdb",assetSha256:digest,gridName:"density",fieldType:"float",semantic:"density",gridClass:"fog-volume",boundsWorldMeters:{min:[0,0,0],max:[1,1,1]},indexToWorld:[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1],voxelSizeMeters:1});
const metadata=()=>({assetSha256:digest,assetBytes:bytes.length,gridCount:1,gridName:"density",fieldType:"float",semantic:"density",gridClass:"fog-volume",activeVoxelCount:1,voxelSizeMeters:1,indexToWorld:descriptor().indexToWorld,boundsWorldMeters:descriptor().boundsWorldMeters});
async function fixture(t){
  const root=await mkdtemp(join(tmpdir(),"orrery-volume-service-"));
  await writeFile(join(root,"cloud.vdb"),bytes);
  const staging=join(root,"stage");
  t.after(()=>rm(root,{recursive:true,force:true}));
  return {resolver:{assetRoot:root,stagingRoot:staging,maxBytes:1024},staging};
}
function decoder(meta=metadata(),counters={decoded:0,disposed:0}){
  return {counters,async decode(path){counters.decoded++;assert.deepEqual(await readFile(path),bytes);return {metadata:meta,value:{mockGrid:true},dispose(){counters.disposed++;}};}};
}
test("publishes a revision-bound snapshot and disposes native grid idempotently",async t=>{
  const f=await fixture(t),d=decoder();
  const snapshot=await loadVolumeSnapshot({descriptor:descriptor(),resolver:f.resolver,decoder:d,currentSceneRevision:()=>4});
  assert.equal(snapshot.sceneRevision,4);assert.equal(d.counters.decoded,1);
  assert.equal(Object.isFrozen(snapshot.descriptor.indexToWorld),true);
  await snapshot.dispose();await snapshot.dispose();assert.equal(d.counters.disposed,1);
  assert.deepEqual(await readdir(f.staging),[]);
});
test("rejects stale revision before invoking decoder",async t=>{
  const f=await fixture(t),d=decoder();
  await assert.rejects(loadVolumeSnapshot({descriptor:descriptor(),resolver:f.resolver,decoder:d,currentSceneRevision:()=>5}),e=>e instanceof VolumeLoadError&&e.code==="stale-scene-revision");
  assert.equal(d.counters.decoded,0);
});
test("disposes decoded native resource when scene changes during decode",async t=>{
  const f=await fixture(t);let revision=4;const d=decoder();
  const wrapped={async decode(path,signal){const result=await d.decode(path,signal);revision=5;return result;}};
  await assert.rejects(loadVolumeSnapshot({descriptor:descriptor(),resolver:f.resolver,decoder:wrapped,currentSceneRevision:()=>revision}),e=>e instanceof VolumeLoadError&&e.code==="stale-scene-revision");
  assert.equal(d.counters.disposed,1);
});
test("rejects mismatched metadata and releases native grid",async t=>{
  const f=await fixture(t),bad=metadata();bad.gridName="wrong-grid";const d=decoder(bad);
  await assert.rejects(loadVolumeSnapshot({descriptor:descriptor(),resolver:f.resolver,decoder:d,currentSceneRevision:()=>4}),e=>e instanceof VolumeLoadError&&e.code==="grid-admission-rejected");
  assert.equal(d.counters.disposed,1);
});
