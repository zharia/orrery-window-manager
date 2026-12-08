import json
import tempfile
import unittest
from pathlib import Path

from pxr import Gf, Sdf, Usd, UsdGeom

from stage import OpenUsdStage


def translation_matrix(x: float, y: float, z: float) -> tuple[float, ...]:
    # OpenUSD Gf convention: row-major, row-vector, translation in row four.
    return (
        1, 0, 0, 0,
        0, 1, 0, 0,
        0, 0, 1, 0,
        x, y, z, 1,
    )


def default_workspace_view() -> dict:
    return {
        "transform": {
            "space": "parent-local",
            "matrix": list(translation_matrix(0, 0, 5)),
        },
        "projection": "perspective",
        "focalLengthMm": 50,
        "horizontalApertureMm": 36,
        "verticalApertureMm": 24,
        "clippingRangeMeters": [0.1, 10000],
    }


class OpenUsdStageTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp_dir = tempfile.TemporaryDirectory()
        self.root_path = Path(self.temp_dir.name) / "scene.usda"
        self.scene = OpenUsdStage.create(self.root_path, "scene-main")

    def tearDown(self) -> None:
        self.temp_dir.cleanup()

    def test_snapshot_matches_shared_typescript_contract_fixture(self) -> None:
        self.scene.define_workspace("workspace-1", "presentation-workspace-1")
        self.scene.define_window(
            "window-1", "workspace-1", "presentation-window-1",
            "surface-binding-1", "context-python",
        )
        fixture_path = (
            Path(__file__).resolve().parents[2]
            / "packages/contracts/test/fixtures/openusd-scene-v2.json"
        )
        expected = json.loads(fixture_path.read_text(encoding="utf-8"))
        actual = self.scene.snapshot()
        self.assertEqual(set(actual), set(expected))
        for key in expected:
            with self.subTest(snapshot_field=key):
                if key == "nodes":
                    self.assertEqual(len(actual[key]), len(expected[key]))
                    for index, (actual_node, expected_node) in enumerate(zip(actual[key], expected[key])):
                        for field in expected_node:
                            with self.subTest(node=index, field=field):
                                if field == "defaultView":
                                    for view_field in expected_node[field]:
                                        with self.subTest(node=index, view_field=view_field):
                                            self.assertEqual(
                                                actual_node[field].get(view_field),
                                                expected_node[field][view_field],
                                            )
                                else:
                                    self.assertEqual(actual_node.get(field), expected_node[field])
                else:
                    self.assertEqual(actual[key], expected[key])

    def test_each_workspace_has_a_durable_default_camera_in_its_local_frame(self) -> None:
        workspace = self.scene.define_workspace("workspace-camera", "presentation-workspace-camera")
        data = workspace.GetCustomDataByKey("orrery")
        camera_path = Sdf.Path(data["defaultViewPath"])
        camera_prim = self.scene.stage.GetPrimAtPath(camera_path)
        camera = UsdGeom.Camera(camera_prim)

        self.assertTrue(camera)
        self.assertEqual(camera_path.GetParentPath(), workspace.GetPath().AppendChild("Views"))
        self.assertEqual(camera.GetProjectionAttr().Get(), UsdGeom.Tokens.perspective)
        self.assertAlmostEqual(camera.GetFocalLengthAttr().Get(), 50.0)
        self.assertAlmostEqual(camera.GetHorizontalApertureAttr().Get(), 36.0)
        self.assertAlmostEqual(camera.GetVerticalApertureAttr().Get(), 24.0)
        clipping = camera.GetClippingRangeAttr().Get()
        self.assertAlmostEqual(clipping[0], 0.1)
        self.assertAlmostEqual(clipping[1], 10000.0)
        matrix = camera.GetPrim().GetAttribute("xformOp:transform").Get()
        self.assertAlmostEqual(matrix.ExtractTranslation()[2], 5.0)
        self.assertIsNotNone(self.scene.workspace_layer.GetPrimAtPath(camera_path))
        self.assertFalse(self.scene.runtime_layer.GetPrimAtPath(camera_path))

    def test_workspace_upsert_rejects_non_rigid_camera_pose(self) -> None:
        result = self.scene.apply_scene_mutation({
            "mutationId": "mutation-camera-scale",
            "expectedRevision": 0,
            "layerId": "layer-workspace",
            "operation": "upsert-workspace",
            "node": {
                "kind": "workspace",
                "workspaceId": "workspace-scaled-camera",
                "presentationId": "presentation-workspace-scaled-camera",
                "transform": {
                    "space": "parent-local",
                    "matrix": [
                        1, 0, 0, 0,
                        0, 1, 0, 0,
                        0, 0, 1, 0,
                        0, 0, 0, 1,
                    ],
                },
                "defaultView": {
                    "transform": {
                        "space": "parent-local",
                        "matrix": [
                            2, 0, 0, 0,
                            0, 1, 0, 0,
                            0, 0, 1, 0,
                            0, 0, 5, 1,
                        ],
                    },
                    "projection": "perspective",
                    "focalLengthMm": 50,
                    "horizontalApertureMm": 36,
                    "verticalApertureMm": 24,
                    "clippingRangeMeters": [0.1, 10000],
                },
                "visible": True,
            },
        })
        self.assertFalse(result["accepted"])
        self.assertEqual(result["reason"], "invalid-mutation")
        self.assertEqual(self.scene.revision, 0)

    def test_stage_metadata_and_default_prim_follow_canonical_convention(self) -> None:
        self.assertEqual(UsdGeom.GetStageUpAxis(self.scene.stage), UsdGeom.Tokens.y)
        self.assertEqual(UsdGeom.GetStageMetersPerUnit(self.scene.stage), 1.0)
        self.assertEqual(self.scene.stage.GetDefaultPrim().GetPath().pathString, "/ORRERY")
        self.assertEqual(self.scene.scene_id, "scene-main")

    def test_multiple_workspaces_and_contexts_use_stable_custom_identity(self) -> None:
        self.scene.define_workspace("workspace-a", "presentation-workspace-a")
        self.scene.define_workspace("workspace-b", "presentation-workspace-b")
        window_a = self.scene.define_window(
            "window-terminal", "workspace-a", "presentation-window-terminal",
            "surface-binding-a", "context-python",
        )
        window_b = self.scene.define_window(
            "window-editor", "workspace-b", "presentation-window-editor",
            "surface-binding-b", "context-rust",
        )
        resolved = self.scene.find_by_presentation_id("presentation-window-terminal")
        self.assertEqual(resolved.GetPath(), window_a.GetPath())
        self.assertEqual(resolved.GetCustomDataByKey("orrery")["windowId"], "window-terminal")
        self.assertEqual(
            self.scene.find_by_presentation_id("presentation-window-editor").GetPath(),
            window_b.GetPath(),
        )
        self.assertEqual(
            self.scene.find_workspace("workspace-a").GetCustomDataByKey("orrery")["workspaceId"],
            "workspace-a",
        )

    def test_stable_identity_survives_prim_reparenting(self) -> None:
        workspace_a = self.scene.define_workspace("workspace-a", "presentation-workspace-a")
        workspace_b = self.scene.define_workspace("workspace-b", "presentation-workspace-b")
        window = self.scene.define_window(
            "window-terminal", "workspace-a", "presentation-window-terminal",
            "surface-binding-a", "context-python",
        )
        old_path = window.GetPath()
        self.scene.stage.SetEditTarget(self.scene.runtime_layer)
        new_parent = workspace_b.GetPath().AppendChild("Windows")
        UsdGeom.Scope.Define(self.scene.stage, new_parent)
        new_path = new_parent.AppendChild(old_path.name)
        edits = Sdf.BatchNamespaceEdit()
        edits.Add(old_path, new_path)
        self.assertTrue(self.scene.runtime_layer.Apply(edits))
        self.scene.rebuild_identity_index()

        resolved = self.scene.find_by_presentation_id("presentation-window-terminal")
        self.assertEqual(resolved.GetPath(), new_path)
        # USD hierarchy is presentation structure, not canonical Workspace assignment.
        self.assertEqual(resolved.GetCustomDataByKey("orrery")["workspaceId"], "workspace-a")
        self.assertNotEqual(workspace_a.GetPath(), workspace_b.GetPath())

    def test_window_projection_is_authored_in_runtime_layer(self) -> None:
        self.scene.define_workspace("workspace-a", "presentation-workspace-a")
        window = self.scene.define_window(
            "window-terminal", "workspace-a", "presentation-window-terminal",
            "surface-binding-a", "context-python",
        )
        self.assertIsNotNone(self.scene.runtime_layer.GetPrimAtPath(window.GetPath()))
        self.assertFalse(self.scene.workspace_layer.GetPrimAtPath(window.GetPath()))

    def test_user_override_is_stronger_than_runtime_projection(self) -> None:
        self.scene.define_workspace("workspace-a", "presentation-workspace-a")
        self.scene.define_window(
            "window-terminal", "workspace-a", "presentation-window-terminal",
            "surface-binding-a", "context-python",
        )
        self.scene.set_transform("presentation-window-terminal", translation_matrix(1, 0, 0))
        self.scene.set_transform(
            "presentation-window-terminal", translation_matrix(2, 0, 0), layer="user"
        )
        prim = self.scene.find_by_presentation_id("presentation-window-terminal")
        composed = prim.GetAttribute("xformOp:transform").Get()
        self.assertEqual(composed.ExtractTranslation()[0], 2.0)

    def test_session_override_is_stronger_than_user_override(self) -> None:
        self.scene.define_workspace("workspace-a", "presentation-workspace-a")
        self.scene.define_window(
            "window-terminal", "workspace-a", "presentation-window-terminal",
            "surface-binding-a", "context-python",
        )
        self.scene.set_transform(
            "presentation-window-terminal", translation_matrix(2, 0, 0), layer="user"
        )
        self.scene.set_transform(
            "presentation-window-terminal", translation_matrix(3, 0, 0), layer="session"
        )
        prim = self.scene.find_by_presentation_id("presentation-window-terminal")
        composed = prim.GetAttribute("xformOp:transform").Get()
        self.assertEqual(composed.ExtractTranslation()[0], 3.0)

    def test_durable_workspace_layer_round_trips(self) -> None:
        self.scene.define_workspace("workspace-a", "presentation-workspace-a")
        self.scene.save()
        reopened = OpenUsdStage.open(self.root_path)
        self.assertIsNotNone(reopened.find_workspace("workspace-a"))
        self.assertEqual(UsdGeom.GetStageUpAxis(reopened.stage), UsdGeom.Tokens.y)
        self.assertEqual(reopened.scene_id, "scene-main")

    def test_revisioned_edit_advances_once_and_rejects_stale_revision(self) -> None:
        accepted = self.scene.apply_revisioned_edit(
            0,
            "workspace",
            lambda: self.scene.define_workspace("workspace-a", "presentation-workspace-a"),
        )
        self.assertEqual(accepted, {
            "accepted": True,
            "sceneId": "scene-main",
            "previousRevision": 0,
            "revision": 1,
        })
        self.assertEqual(self.scene.revision, 1)

        invoked = False

        def stale_edit() -> None:
            nonlocal invoked
            invoked = True

        rejected = self.scene.apply_revisioned_edit(0, "workspace", stale_edit)
        self.assertFalse(invoked)
        self.assertEqual(rejected["reason"], "revision-conflict")
        self.assertEqual(rejected["previousRevision"], 1)
        self.assertEqual(rejected["revision"], 1)
        self.assertEqual(self.scene.revision, 1)

    def test_authorised_workspace_move_updates_only_runtime_projection(self) -> None:
        workspace_a = self.scene.define_workspace("workspace-a", "presentation-workspace-a")
        workspace_b = self.scene.define_workspace("workspace-b", "presentation-workspace-b")
        window = self.scene.define_window(
            "window-terminal", "workspace-a", "presentation-window-terminal",
            "surface-binding-terminal", "context-python",
        )
        self.scene.set_transform(
            "presentation-workspace-b", translation_matrix(10, 0, 0), layer="workspace"
        )
        self.scene.set_transform(
            "presentation-window-terminal", translation_matrix(2, 0, 0)
        )
        original_world = (
            UsdGeom.XformCache().GetLocalToWorldTransform(window).ExtractTranslation()
        )
        original_window_path = window.GetPath()
        workspace_layer_before = self.scene.workspace_layer.ExportToString()

        result = self.scene.project_window_workspace_move(
            0, "presentation-window-terminal", "workspace-b"
        )

        self.assertEqual(result, {
            "accepted": True,
            "sceneId": "scene-main",
            "previousRevision": 0,
            "revision": 1,
        })
        moved = self.scene.find_by_presentation_id("presentation-window-terminal")
        self.assertEqual(
            moved.GetPath().GetParentPath(),
            workspace_b.GetPath().AppendChild("Windows"),
        )
        metadata = moved.GetCustomDataByKey("orrery")
        self.assertEqual(metadata["workspaceId"], "workspace-b")
        self.assertEqual(metadata["windowId"], "window-terminal")
        self.assertEqual(metadata["contextId"], "context-python")
        self.assertEqual(metadata["surfaceBindingId"], "surface-binding-terminal")
        self.assertNotEqual(moved.GetPath(), original_window_path)
        moved_world = (
            UsdGeom.XformCache().GetLocalToWorldTransform(moved).ExtractTranslation()
        )
        self.assertAlmostEqual(moved_world[0], original_world[0])
        self.assertAlmostEqual(moved_world[1], original_world[1])
        self.assertAlmostEqual(moved_world[2], original_world[2])
        local_translation = (
            moved.GetAttribute("xformOp:transform").Get().ExtractTranslation()
        )
        self.assertAlmostEqual(local_translation[0], -8.0)
        self.assertEqual(
            self.scene.workspace_layer.ExportToString(), workspace_layer_before
        )
        snapshot = self.scene.snapshot()
        projected = next(
            node for node in snapshot["nodes"]
            if node["presentationId"] == "presentation-window-terminal"
        )
        self.assertEqual(projected["workspaceId"], "workspace-b")
        self.assertEqual(projected["contextId"], "context-python")
        self.assertEqual(projected["surfaceBindingId"], "surface-binding-terminal")
        self.assertEqual(snapshot["revision"], 1)

    def test_typed_scene_mutation_dispatch_requires_runtime_layer(self) -> None:
        self.scene.define_workspace("workspace-a", "presentation-workspace-a")
        self.scene.define_workspace("workspace-b", "presentation-workspace-b")
        self.scene.define_window(
            "window-terminal", "workspace-a", "presentation-window-terminal",
            "surface-binding-terminal", "context-python",
        )
        mutation = {
            "mutationId": "mutation-move-window",
            "expectedRevision": 0,
            "layerId": "layer-runtime",
            "operation": "move-window-workspace",
            "presentationId": "presentation-window-terminal",
            "workspaceId": "workspace-b",
        }
        result = self.scene.apply_scene_mutation(mutation)
        self.assertTrue(result["accepted"])
        self.assertEqual(result["revision"], 1)
        self.assertEqual(
            self.scene.find_by_presentation_id("presentation-window-terminal")
            .GetCustomDataByKey("orrery")["workspaceId"],
            "workspace-b",
        )

        denied = self.scene.apply_scene_mutation({
            **mutation,
            "mutationId": "mutation-move-denied",
            "expectedRevision": 1,
            "layerId": "layer-workspace",
        })
        self.assertFalse(denied["accepted"])
        self.assertEqual(denied["reason"], "unauthorised-layer")
        self.assertEqual(self.scene.revision, 1)

        stale_unauthorised = self.scene.apply_scene_mutation({
            **mutation,
            "mutationId": "mutation-stale-unauthorised",
            "expectedRevision": 0,
            "layerId": "layer-workspace",
        })
        self.assertFalse(stale_unauthorised["accepted"])
        self.assertEqual(stale_unauthorised["reason"], "revision-conflict")
        self.assertEqual(self.scene.revision, 1)

        unsupported = self.scene.apply_scene_mutation({
            **mutation,
            "mutationId": "mutation-unsupported",
            "expectedRevision": 1,
            "operation": "unsupported-operation",
        })
        self.assertFalse(unsupported["accepted"])
        self.assertEqual(unsupported["reason"], "invalid-mutation")
        self.assertEqual(self.scene.revision, 1)

    def test_workspace_move_rejects_stale_revision_and_unknown_target(self) -> None:
        self.scene.define_workspace("workspace-a", "presentation-workspace-a")
        self.scene.define_workspace("workspace-b", "presentation-workspace-b")
        self.scene.define_window(
            "window-terminal", "workspace-a", "presentation-window-terminal",
            "surface-binding-terminal", "context-python",
        )

        stale = self.scene.project_window_workspace_move(
            1, "presentation-window-terminal", "workspace-b"
        )
        self.assertFalse(stale["accepted"])
        self.assertEqual(stale["reason"], "revision-conflict")
        self.assertEqual(
            self.scene.find_by_presentation_id("presentation-window-terminal")
            .GetCustomDataByKey("orrery")["workspaceId"],
            "workspace-a",
        )

        missing = self.scene.project_window_workspace_move(
            0, "presentation-window-terminal", "workspace-missing"
        )
        self.assertFalse(missing["accepted"])
        self.assertEqual(missing["reason"], "composition-failed")
        self.assertEqual(self.scene.revision, 0)
        self.assertEqual(
            self.scene.find_by_presentation_id("presentation-window-terminal")
            .GetCustomDataByKey("orrery")["workspaceId"],
            "workspace-a",
        )

    def test_failed_composition_rolls_back_layer_and_revision(self) -> None:
        self.scene.define_workspace("workspace-a", "presentation-workspace-a")
        initial_revision = self.scene.revision

        def invalid_edit() -> None:
            path = "/ORRERY/Windows/id_77696e646f772d626164"
            prim = UsdGeom.Xform.Define(self.scene.stage, path).GetPrim()
            prim.SetCustomDataByKey("orrery", {
                "kind": "window",
                "windowId": "window-bad",
                "workspaceId": "missing-workspace",
                "presentationId": "presentation-window-bad",
                "surfaceBindingId": "surface-binding-bad",
                "contextId": "context-bad",
            })

        result = self.scene.apply_revisioned_edit(initial_revision, "runtime", invalid_edit)
        self.assertFalse(result["accepted"])
        self.assertEqual(result["reason"], "composition-failed")
        self.assertEqual(self.scene.revision, initial_revision)
        self.assertIsNone(self.scene.find_by_presentation_id("presentation-window-bad"))

    def test_unknown_layer_is_rejected_without_revision_change(self) -> None:
        result = self.scene.apply_revisioned_edit(0, "unknown", lambda: None)
        self.assertFalse(result["accepted"])
        self.assertEqual(result["reason"], "unauthorised-layer")
        self.assertEqual(self.scene.revision, 0)

    def test_runtime_projection_and_surface_binding_are_not_persisted(self) -> None:
        self.scene.define_workspace("workspace-a", "presentation-workspace-a")
        self.scene.define_window(
            "window-terminal", "workspace-a", "presentation-window-terminal",
            "surface-binding-ephemeral", "context-python",
        )
        self.scene.save()
        runtime_path = self.root_path.with_name(self.root_path.stem + ".runtime.usda")
        runtime_contents = runtime_path.read_text(encoding="utf-8")
        self.assertNotIn("window-terminal", runtime_contents)
        self.assertNotIn("surface-binding-ephemeral", runtime_contents)

    def test_revisioned_edit_rejects_duplicate_window_identity(self) -> None:
        workspace = self.scene.define_workspace("workspace-a", "presentation-workspace-a")
        self.scene.define_window(
            "window-terminal", "workspace-a", "presentation-window-terminal",
            "surface-binding-terminal", "context-python",
        )

        def duplicate_window() -> None:
            path = workspace.GetPath().AppendChild("Windows").AppendChild(
                "id_77696e646f772d6475706c6963617465"
            )
            prim = UsdGeom.Xform.Define(self.scene.stage, path).GetPrim()
            prim.SetCustomDataByKey("orrery", {
                "kind": "window",
                "windowId": "window-terminal",
                "workspaceId": "workspace-a",
                "presentationId": "presentation-window-duplicate",
                "surfaceBindingId": "surface-binding-duplicate",
                "contextId": "context-python",
            })

        result = self.scene.apply_revisioned_edit(0, "runtime", duplicate_window)
        self.assertFalse(result["accepted"])
        self.assertEqual(result["reason"], "composition-failed")
        self.assertEqual(self.scene.revision, 0)
        self.assertIsNone(
            self.scene.find_by_presentation_id("presentation-window-duplicate")
        )

    def test_revisioned_edit_rejects_duplicate_surface_binding(self) -> None:
        workspace = self.scene.define_workspace("workspace-a", "presentation-workspace-a")
        self.scene.define_window(
            "window-terminal", "workspace-a", "presentation-window-terminal",
            "surface-binding-terminal", "context-python",
        )

        def duplicate_binding() -> None:
            path = workspace.GetPath().AppendChild("Windows").AppendChild(
                "id_77696e646f772d6f74686572"
            )
            prim = UsdGeom.Xform.Define(self.scene.stage, path).GetPrim()
            prim.SetCustomDataByKey("orrery", {
                "kind": "window",
                "windowId": "window-other",
                "workspaceId": "workspace-a",
                "presentationId": "presentation-window-other",
                "surfaceBindingId": "surface-binding-terminal",
                "contextId": "context-python",
            })

        result = self.scene.apply_revisioned_edit(0, "runtime", duplicate_binding)
        self.assertFalse(result["accepted"])
        self.assertEqual(result["reason"], "composition-failed")
        self.assertEqual(self.scene.revision, 0)
        self.assertIsNone(
            self.scene.find_by_presentation_id("presentation-window-other")
        )

    def test_shared_domain_projection_fixture_reconciles_in_openusd(self) -> None:
        fixture_path = (
            Path(__file__).resolve().parents[2]
            / "packages/contracts/test/fixtures/scene-domain-projection-v1.json"
        )
        projection = json.loads(fixture_path.read_text(encoding="utf-8"))
        snapshot = self.scene.reconcile_domain_projection(projection)
        self.assertEqual(snapshot["sceneId"], "scene-main")
        self.assertEqual(snapshot["revision"], 1)
        self.assertEqual(
            [(node["kind"], node.get("workspaceId"), node.get("windowId"))
             for node in snapshot["nodes"]],
            [
                ("workspace", "workspace-1", None),
                ("window", "workspace-1", "window-1"),
            ],
        )
        self.assertEqual(snapshot["nodes"][1]["contextId"], "context-python")
        self.assertEqual(snapshot["nodes"][1]["surfaceBindingId"], "surface-binding-1")

    def test_domain_reconciliation_preserves_existing_spatial_opinions(self) -> None:
        workspace_a = self.scene.define_workspace(
            "workspace-a", "presentation-workspace-a"
        )
        workspace_b = self.scene.define_workspace(
            "workspace-b", "presentation-workspace-b"
        )
        self.scene.set_transform(
            "presentation-workspace-a", translation_matrix(10, 0, 0), layer="workspace"
        )
        self.scene.set_transform(
            "presentation-workspace-b", translation_matrix(100, 0, 0), layer="workspace"
        )
        window = self.scene.define_window(
            "window-editor", "workspace-a", "presentation-window-editor",
            "surface-editor", "context-rust",
        )
        self.scene.set_transform(
            "presentation-window-editor", translation_matrix(2, 3, 4), layer="runtime"
        )
        self.scene.stage.SetEditTarget(self.scene.runtime_layer)
        UsdGeom.Imageable(window).CreateVisibilityAttr().Set(UsdGeom.Tokens.invisible)
        world_before = UsdGeom.XformCache().GetLocalToWorldTransform(window)
        workspace_a_before = UsdGeom.XformCache().GetLocalToWorldTransform(workspace_a)
        workspace_b_before = UsdGeom.XformCache().GetLocalToWorldTransform(workspace_b)

        snapshot = self.scene.reconcile_domain_projection({
            "contractVersion": 1,
            "sceneId": "scene-main",
            "domainRevision": 12,
            "workspaces": [
                {"workspaceId": "workspace-a", "presentationId": "presentation-workspace-a"},
                {"workspaceId": "workspace-b", "presentationId": "presentation-workspace-b"},
            ],
            "windows": [{
                "windowId": "window-editor",
                "workspaceId": "workspace-b",
                "contextId": "context-rust",
                "presentationId": "presentation-window-editor",
                "surfaceBindingId": "surface-editor",
            }],
        })

        projected = self.scene.find_by_presentation_id("presentation-window-editor")
        world_after = UsdGeom.XformCache().GetLocalToWorldTransform(projected)
        workspace_a_after = UsdGeom.XformCache().GetLocalToWorldTransform(
            self.scene.find_workspace("workspace-a")
        )
        workspace_b_after = UsdGeom.XformCache().GetLocalToWorldTransform(
            self.scene.find_workspace("workspace-b")
        )
        matrix_values = lambda matrix: tuple(
            float(matrix[row][column])
            for row in range(4)
            for column in range(4)
        )
        self.assertEqual(matrix_values(world_after), matrix_values(world_before))
        self.assertEqual(matrix_values(workspace_a_after), matrix_values(workspace_a_before))
        self.assertEqual(matrix_values(workspace_b_after), matrix_values(workspace_b_before))
        self.assertFalse(
            snapshot["nodes"][-1]["visible"]
        )
        self.assertEqual(snapshot["nodes"][-1]["workspaceId"], "workspace-b")
        self.assertEqual(snapshot["revision"], 1)

    def test_domain_reconciliation_creates_and_removes_managed_nodes(self) -> None:
        self.scene.define_workspace("workspace-stale", "presentation-workspace-stale")
        self.scene.define_window(
            "window-stale", "workspace-stale", "presentation-window-stale",
            "surface-stale", "context-old",
        )
        self.scene.reconcile_domain_projection({
            "contractVersion": 1,
            "sceneId": "scene-main",
            "domainRevision": 5,
            "workspaces": [{
                "workspaceId": "workspace-new",
                "presentationId": "presentation-workspace-new",
            }],
            "windows": [],
        })
        self.assertIsNone(self.scene.find_workspace("workspace-stale"))
        self.assertIsNone(self.scene.find_by_presentation_id("presentation-window-stale"))
        self.assertIsNotNone(self.scene.find_workspace("workspace-new"))
        self.assertEqual(self.scene.snapshot()["revision"], 1)

    def test_domain_reconciliation_rolls_back_when_stronger_layer_owns_window(self) -> None:
        self.scene.define_workspace("workspace-a", "presentation-workspace-a")
        self.scene.define_window(
            "window-protected", "workspace-a", "presentation-window-protected",
            "surface-protected", "context-rust",
        )
        self.scene.set_transform(
            "presentation-window-protected",
            translation_matrix(1, 0, 0),
            layer="user",
        )
        workspace_before = self.scene.workspace_layer.ExportToString()
        runtime_before = self.scene.runtime_layer.ExportToString()
        with self.assertRaisesRegex(RuntimeError, "stronger-layer opinions"):
            self.scene.reconcile_domain_projection({
                "contractVersion": 1,
                "sceneId": "scene-main",
                "domainRevision": 2,
                "workspaces": [{
                    "workspaceId": "workspace-a",
                    "presentationId": "presentation-workspace-a",
                }],
                "windows": [],
            })
        self.assertEqual(self.scene.revision, 0)
        self.assertIsNotNone(
            self.scene.find_by_presentation_id("presentation-window-protected")
        )
        self.assertEqual(self.scene.workspace_layer.ExportToString(), workspace_before)
        self.assertEqual(self.scene.runtime_layer.ExportToString(), runtime_before)

    def test_scene_mutations_upsert_workspace_and_window(self) -> None:
        workspace_node = {
            "kind": "workspace",
            "workspaceId": "workspace-mutable",
            "presentationId": "presentation-workspace-mutable",
            "defaultView": default_workspace_view(),
            "transform": {
                "space": "parent-local",
                "matrix": list(translation_matrix(1, 2, 3)),
            },
            "visible": True,
        }
        workspace_result = self.scene.apply_scene_mutation({
            "mutationId": "mutation-workspace-upsert",
            "expectedRevision": 0,
            "layerId": "layer-workspace",
            "operation": "upsert-workspace",
            "node": workspace_node,
        })
        self.assertTrue(workspace_result["accepted"])
        self.assertEqual(workspace_result["revision"], 1)

        window_node = {
            "kind": "window",
            "windowId": "window-mutable",
            "workspaceId": "workspace-mutable",
            "contextId": "context-python",
            "presentationId": "presentation-window-mutable",
            "surfaceBindingId": "surface-binding-mutable",
            "transform": {
                "space": "parent-local",
                "matrix": list(translation_matrix(4, 5, 6)),
            },
            "visible": False,
        }
        window_result = self.scene.apply_scene_mutation({
            "mutationId": "mutation-window-upsert",
            "expectedRevision": 1,
            "layerId": "layer-runtime",
            "operation": "upsert-window",
            "node": window_node,
        })
        self.assertTrue(window_result["accepted"])
        self.assertEqual(window_result["revision"], 2)
        projected = self.scene.snapshot()
        self.assertEqual(projected["revision"], 2)
        window = next(
            node for node in projected["nodes"]
            if node["presentationId"] == "presentation-window-mutable"
        )
        self.assertEqual(window["windowId"], "window-mutable")
        self.assertEqual(window["workspaceId"], "workspace-mutable")
        self.assertEqual(window["contextId"], "context-python")
        self.assertFalse(window["visible"])
        self.assertEqual(window["transform"]["matrix"], list(translation_matrix(4, 5, 6)))

        updated_window_node = {
            **window_node,
            "contextId": "context-rust",
            "surfaceBindingId": "surface-binding-mutable-v2",
            "visible": True,
            "transform": {
                "space": "parent-local",
                "matrix": list(translation_matrix(7, 8, 9)),
            },
        }
        updated = self.scene.apply_scene_mutation({
            "mutationId": "mutation-window-update",
            "expectedRevision": 2,
            "layerId": "layer-runtime",
            "operation": "upsert-window",
            "node": updated_window_node,
        })
        self.assertTrue(updated["accepted"])
        self.assertEqual(updated["revision"], 3)
        window = next(
            node for node in self.scene.snapshot()["nodes"]
            if node["presentationId"] == "presentation-window-mutable"
        )
        self.assertEqual(window["contextId"], "context-rust")
        self.assertEqual(window["surfaceBindingId"], "surface-binding-mutable-v2")
        self.assertTrue(window["visible"])
        self.assertEqual(window["transform"]["matrix"], list(translation_matrix(7, 8, 9)))

    def test_window_projection_allows_unknown_context_attribution(self) -> None:
        workspace = self.scene.apply_scene_mutation({
            "mutationId": "mutation-workspace-unattributed",
            "expectedRevision": 0,
            "layerId": "layer-workspace",
            "operation": "upsert-workspace",
            "node": {
                "kind": "workspace",
                "workspaceId": "workspace-unattributed",
                "presentationId": "presentation-workspace-unattributed",
                "defaultView": default_workspace_view(),
                "transform": {
                    "space": "parent-local",
                    "matrix": list(translation_matrix(0, 0, 0)),
                },
                "visible": True,
            },
        })
        self.assertTrue(workspace["accepted"])
        result = self.scene.apply_scene_mutation({
            "mutationId": "mutation-window-unattributed",
            "expectedRevision": 1,
            "layerId": "layer-runtime",
            "operation": "upsert-window",
            "node": {
                "kind": "window",
                "windowId": "window-unattributed",
                "workspaceId": "workspace-unattributed",
                "presentationId": "presentation-window-unattributed",
                "surfaceBindingId": "surface-binding-unattributed",
                "transform": {
                    "space": "parent-local",
                    "matrix": list(translation_matrix(0, 0, 0)),
                },
                "visible": True,
            },
        })
        self.assertTrue(result["accepted"])
        window = next(
            node for node in self.scene.snapshot()["nodes"]
            if node["presentationId"] == "presentation-window-unattributed"
        )
        self.assertNotIn("contextId", window)

    def test_scene_mutations_remove_window_then_empty_workspace(self) -> None:
        self.scene.define_workspace("workspace-removable", "presentation-workspace-removable")
        self.scene.define_window(
            "window-removable", "workspace-removable", "presentation-window-removable",
            "surface-binding-removable", "context-python",
        )
        remove_window = self.scene.apply_scene_mutation({
            "mutationId": "mutation-remove-window",
            "expectedRevision": 0,
            "layerId": "layer-runtime",
            "operation": "remove-presentation",
            "presentationId": "presentation-window-removable",
        })
        self.assertTrue(remove_window["accepted"])
        self.assertIsNone(
            self.scene.find_by_presentation_id("presentation-window-removable")
        )
        workspace_path = self.scene.find_workspace("workspace-removable").GetPath()
        self.assertFalse(
            self.scene.runtime_layer.GetPrimAtPath(workspace_path.AppendChild("Windows"))
        )

        remove_workspace = self.scene.apply_scene_mutation({
            "mutationId": "mutation-remove-workspace",
            "expectedRevision": 1,
            "layerId": "layer-workspace",
            "operation": "remove-presentation",
            "presentationId": "presentation-workspace-removable",
        })
        self.assertTrue(remove_workspace["accepted"])
        self.assertIsNone(self.scene.find_workspace("workspace-removable"))
        self.assertEqual(self.scene.revision, 2)

    def test_presentation_removal_rejects_stronger_layer_opinions(self) -> None:
        self.scene.define_workspace("workspace-protected", "presentation-workspace-protected")
        self.scene.define_window(
            "window-protected", "workspace-protected", "presentation-window-protected",
            "surface-binding-protected", "context-python",
        )
        self.scene.set_transform(
            "presentation-window-protected", translation_matrix(1, 0, 0), layer="user"
        )
        result = self.scene.apply_scene_mutation({
            "mutationId": "mutation-remove-overridden-window",
            "expectedRevision": 0,
            "layerId": "layer-runtime",
            "operation": "remove-presentation",
            "presentationId": "presentation-window-protected",
        })
        self.assertFalse(result["accepted"])
        self.assertEqual(result["reason"], "composition-failed")
        self.assertEqual(self.scene.revision, 0)
        self.assertIsNotNone(
            self.scene.find_by_presentation_id("presentation-window-protected")
        )

    def test_workspace_removal_rejects_stronger_layer_opinions(self) -> None:
        workspace = self.scene.define_workspace(
            "workspace-overridden", "presentation-workspace-overridden"
        )
        self.scene.set_transform(
            "presentation-workspace-overridden",
            translation_matrix(1, 0, 0),
            layer="user",
        )
        self.assertIsNotNone(self.scene.user_layer.GetPrimAtPath(workspace.GetPath()))
        result = self.scene.apply_scene_mutation({
            "mutationId": "mutation-remove-overridden-workspace",
            "expectedRevision": 0,
            "layerId": "layer-workspace",
            "operation": "remove-presentation",
            "presentationId": "presentation-workspace-overridden",
        })
        self.assertFalse(result["accepted"])
        self.assertEqual(result["reason"], "invalid-mutation")
        self.assertEqual(self.scene.revision, 0)
        self.assertIsNotNone(self.scene.find_workspace("workspace-overridden"))

    def test_cross_layer_workspace_removal_rolls_back_both_layers(self) -> None:
        workspace = self.scene.define_workspace(
            "workspace-rollback", "presentation-workspace-rollback"
        )
        self.scene.define_window(
            "window-rollback", "workspace-rollback", "presentation-window-rollback",
            "surface-binding-rollback", "context-python",
        )
        removed = self.scene.apply_scene_mutation({
            "mutationId": "mutation-remove-window-for-rollback",
            "expectedRevision": 0,
            "layerId": "layer-runtime",
            "operation": "remove-presentation",
            "presentationId": "presentation-window-rollback",
        })
        self.assertTrue(removed["accepted"])
        workspace_before = self.scene.workspace_layer.ExportToString()
        runtime_before = self.scene.runtime_layer.ExportToString()
        workspace_path = workspace.GetPath()

        def partially_remove_then_fail() -> None:
            self.scene.stage.SetEditTarget(self.scene.runtime_layer)
            self.scene.stage.RemovePrim(workspace_path)
            self.scene.stage.SetEditTarget(self.scene.workspace_layer)
            self.scene.stage.RemovePrim(workspace_path)
            raise RuntimeError("injected failure after cross-layer cleanup")

        result = self.scene.apply_revisioned_edit(
            1,
            "workspace",
            partially_remove_then_fail,
            additional_layers=("runtime",),
        )
        self.assertFalse(result["accepted"])
        self.assertEqual(result["revision"], 1)
        self.assertIsNotNone(self.scene.find_workspace("workspace-rollback"))
        self.assertEqual(self.scene.workspace_layer.ExportToString(), workspace_before)
        self.assertEqual(self.scene.runtime_layer.ExportToString(), runtime_before)

    def test_scene_mutation_cannot_remove_workspace_with_live_windows(self) -> None:
        self.scene.define_workspace("workspace-in-use", "presentation-workspace-in-use")
        self.scene.define_window(
            "window-in-use", "workspace-in-use", "presentation-window-in-use",
            "surface-binding-in-use", "context-python",
        )
        result = self.scene.apply_scene_mutation({
            "mutationId": "mutation-remove-live-workspace",
            "expectedRevision": 0,
            "layerId": "layer-workspace",
            "operation": "remove-presentation",
            "presentationId": "presentation-workspace-in-use",
        })
        self.assertFalse(result["accepted"])
        self.assertEqual(result["reason"], "invalid-mutation")
        self.assertEqual(self.scene.revision, 0)
        self.assertIsNotNone(self.scene.find_workspace("workspace-in-use"))

    def test_unknown_workspace_and_duplicate_presentation_are_rejected(self) -> None:
        with self.assertRaises(ValueError):
            self.scene.define_window(
                "window-terminal", "missing-workspace", "presentation-window-terminal",
                "surface-binding-a", "context-python",
            )
        self.scene.define_workspace("workspace-a", "presentation-workspace-a")
        with self.assertRaises(ValueError):
            self.scene.define_window(
                "window-terminal", "workspace-a", "presentation-workspace-a",
                "surface-binding-a", "context-python",
            )


if __name__ == "__main__":
    unittest.main()

    def test_spatial_extractor_returns_composed_world_bounds_in_metres(self) -> None:
        self.scene.stage.SetEditTarget(self.scene.workspace_layer)
        parent = UsdGeom.Xform.Define(self.scene.stage, "/ORRERY/Geometry").GetPrim()
        parent_xform = UsdGeom.Xformable(parent)
        parent_xform.AddTranslateOp().Set(Gf.Vec3d(2, 3, 4))
        cube = UsdGeom.Cube.Define(self.scene.stage, "/ORRERY/Geometry/Cube")
        cube.GetSizeAttr().Set(2.0)
        cube_prim = cube.GetPrim()
        cube_prim.SetCustomDataByKey("orrery", {"entityId": "entity-cube"})
        result = self.scene.extract_spatial_bounds()
        self.assertEqual(result["sceneRevision"], 0)
        self.assertEqual(result["worldFrame"], "orrery-world-v1")
        self.assertEqual(len(result["bounds"]), 1)
        bound = result["bounds"][0]
        self.assertEqual(bound["entityId"], "entity-cube")
        for actual, expected in zip(bound["min"], [1.0, 2.0, 3.0]):
            self.assertAlmostEqual(actual, expected, places=6)
        for actual, expected in zip(bound["max"], [3.0, 4.0, 5.0]):
            self.assertAlmostEqual(actual, expected, places=6)

    def test_spatial_extractor_respects_inherited_visibility_and_rotated_bounds(self) -> None:
        self.scene.stage.SetEditTarget(self.scene.workspace_layer)
        root = UsdGeom.Xform.Define(self.scene.stage, "/ORRERY/SpatialTest").GetPrim()
        root_xform = UsdGeom.Xformable(root)
        root_xform.AddRotateZOp().Set(45.0)
        cube = UsdGeom.Cube.Define(self.scene.stage, "/ORRERY/SpatialTest/VisibleCube")
        cube.GetSizeAttr().Set(2.0)
        cube.GetPrim().SetCustomDataByKey("orrery", {"entityId": "entity-visible"})
        hidden = UsdGeom.Cube.Define(self.scene.stage, "/ORRERY/SpatialTest/HiddenCube")
        hidden.GetPrim().SetCustomDataByKey("orrery", {"entityId": "entity-hidden"})
        UsdGeom.Imageable(hidden.GetPrim()).CreateVisibilityAttr().Set(UsdGeom.Tokens.invisible)

        result = self.scene.extract_spatial_bounds()
        self.assertEqual(len(result["bounds"]), 1)
        visible = result["bounds"][0]
        self.assertEqual(visible["entityId"], "entity-visible")
        expected_extent = 2.0 ** 0.5
        for actual, expected in zip(visible["min"], [-expected_extent, -expected_extent, -1.0]):
            self.assertAlmostEqual(actual, expected, places=5)
        for actual, expected in zip(visible["max"], [expected_extent, expected_extent, 1.0]):
            self.assertAlmostEqual(actual, expected, places=5)
        self.assertEqual(
            result["omissions"],
            [{"entityId": "entity-hidden", "reason": "invisible"}],
        )

    def test_spatial_extractor_rejects_duplicate_entity_ids(self) -> None:
        self.scene.stage.SetEditTarget(self.scene.workspace_layer)
        first = UsdGeom.Cube.Define(self.scene.stage, "/ORRERY/SpatialA").GetPrim()
        second = UsdGeom.Cube.Define(self.scene.stage, "/ORRERY/SpatialB").GetPrim()
        first.SetCustomDataByKey("orrery", {"entityId": "entity-duplicate"})
        second.SetCustomDataByKey("orrery", {"entityId": "entity-duplicate"})
        with self.assertRaisesRegex(ValueError, "duplicate spatial entity ID"):
            self.scene.extract_spatial_bounds()

    def test_spatial_extractor_rejects_non_finite_time_code(self) -> None:
        with self.assertRaisesRegex(ValueError, "time_code must be finite"):
            self.scene.extract_spatial_bounds(float("nan"))
