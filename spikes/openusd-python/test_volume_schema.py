import tempfile
import unittest
from pathlib import Path

from pxr import Gf, Sdf, Usd, UsdGeom, UsdVol


class UsdVolOpenVDBSchemaTests(unittest.TestCase):
    def test_volume_field_relationship_and_openvdb_asset_round_trip(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            stage_path = Path(directory) / "volume.usda"
            stage = Usd.Stage.CreateNew(str(stage_path))
            UsdGeom.SetStageUpAxis(stage, UsdGeom.Tokens.y)
            UsdGeom.SetStageMetersPerUnit(stage, 1.0)
            UsdGeom.Xform.Define(stage, "/ORRERY")
            volume = UsdVol.Volume.Define(stage, "/ORRERY/Smoke")
            volume.CreateExtentAttr([
                Gf.Vec3f(-4.0, -4.0, -4.0),
                Gf.Vec3f(4.0, 4.0, 4.0),
            ])
            volume.GetPrim().SetCustomDataByKey("orrery", {
                "entityId": "volume-smoke-001",
                "effectKind": "smoke",
            })
            field = UsdVol.OpenVDBAsset.Define(stage, "/ORRERY/Smoke/density")
            field.CreateFieldNameAttr("density")
            field.CreateFieldDataTypeAttr("float")
            field.CreateFilePathAttr(Sdf.AssetPath("./smoke.vdb"))
            self.assertTrue(volume.CreateFieldRelationship("density", field.GetPath()))
            stage.GetRootLayer().Save()

            reopened = Usd.Stage.Open(str(stage_path))
            reopened_volume = UsdVol.Volume.Get(reopened, "/ORRERY/Smoke")
            reopened_field = UsdVol.OpenVDBAsset.Get(reopened, "/ORRERY/Smoke/density")
            self.assertTrue(reopened_volume)
            self.assertTrue(reopened_field)
            self.assertEqual(
                reopened_volume.GetFieldPath("density"),
                reopened_field.GetPath(),
            )
            self.assertEqual(reopened_field.GetFieldNameAttr().Get(), "density")
            self.assertEqual(reopened_field.GetFieldDataTypeAttr().Get(), "float")
            self.assertEqual(
                reopened_field.GetFilePathAttr().Get().path,
                "./smoke.vdb",
            )
            self.assertEqual(
                reopened_volume.GetPrim().GetCustomDataByKey("orrery")["entityId"],
                "volume-smoke-001",
            )


if __name__ == "__main__":
    unittest.main()
