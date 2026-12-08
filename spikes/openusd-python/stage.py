"""Evaluation-only OpenUSD stage adapter.

This module is deliberately isolated from the ORRERY runtime. It validates
OpenUSD stage/layer behaviour before a production language/process boundary
is selected.
"""
from __future__ import annotations

import math
import re
from pathlib import Path
from typing import Callable, Iterable

from pxr import Gf, Sdf, Usd, UsdGeom

_ID_PATTERN = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._:-]{0,127}$")
_LAYER_SUFFIXES = {
    "workspace": ".workspace.usda",
    "runtime": ".runtime.usda",
    "user": ".user.usda",
}
_DEFAULT_WORKSPACE_VIEW = {
    "transform": {
        "space": "parent-local",
        "matrix": [
            1, 0, 0, 0,
            0, 1, 0, 0,
            0, 0, 1, 0,
            0, 0, 5, 1,
        ],
    },
    "projection": "perspective",
    "focalLengthMm": 50.0,
    "horizontalApertureMm": 36.0,
    "verticalApertureMm": 24.0,
    "clippingRangeMeters": [0.1, 10000.0],
}


def _require_id(value: str, field: str) -> str:
    if not isinstance(value, str) or not _ID_PATTERN.fullmatch(value):
        raise ValueError(f"invalid {field}")
    return value


def _prim_token(stable_id: str) -> str:
    """Encode arbitrary contract IDs as valid, deterministic USD prim names."""
    return "id_" + stable_id.encode("utf-8").hex()


def _metadata(prim: Usd.Prim) -> dict:
    value = prim.GetCustomDataByKey("orrery")
    return dict(value) if value else {}


class OpenUsdStage:
    """Small stage owner used only by the binding evaluation spike."""

    def __init__(
        self,
        root_path: Path,
        root_layer: Sdf.Layer,
        workspace_layer: Sdf.Layer,
        runtime_layer: Sdf.Layer,
        user_layer: Sdf.Layer,
        stage: Usd.Stage,
    ) -> None:
        self.root_path = root_path
        self.root_layer = root_layer
        self.workspace_layer = workspace_layer
        self.runtime_layer = runtime_layer
        self.user_layer = user_layer
        self.stage = stage
        self._presentation_paths: dict[str, Sdf.Path] = {}
        self._workspace_paths: dict[str, Sdf.Path] = {}
        self.rebuild_identity_index()

    @classmethod
    def create(cls, root_path: str | Path, scene_id: str) -> "OpenUsdStage":
        scene_id = _require_id(scene_id, "scene ID")
        root_path = Path(root_path).resolve()
        root_path.parent.mkdir(parents=True, exist_ok=True)
        paths = {
            kind: root_path.with_name(root_path.stem + suffix)
            for kind, suffix in _LAYER_SUFFIXES.items()
        }
        if root_path.exists() or any(path.exists() for path in paths.values()):
            raise FileExistsError("scene stage or one of its layer files already exists")

        root_layer = Sdf.Layer.CreateNew(str(root_path))
        workspace_layer = Sdf.Layer.CreateNew(str(paths["workspace"]))
        runtime_layer = Sdf.Layer.CreateNew(str(paths["runtime"]))
        user_layer = Sdf.Layer.CreateNew(str(paths["user"]))
        if not all((root_layer, workspace_layer, runtime_layer, user_layer)):
            raise RuntimeError("failed to create OpenUSD layers")

        # USD sublayers are ordered strongest-to-weakest. The session layer
        # remains stronger than this stack and is never persisted by save().
        root_layer.subLayerPaths = [
            user_layer.identifier,
            runtime_layer.identifier,
            workspace_layer.identifier,
        ]
        # Persist an empty runtime-layer file as a composition placeholder.
        # Runtime opinions are intentionally never saved into this layer.
        runtime_layer.Save()

        stage = Usd.Stage.Open(root_layer)
        if stage is None:
            raise RuntimeError("failed to open composed OpenUSD stage")
        UsdGeom.SetStageUpAxis(stage, UsdGeom.Tokens.y)
        UsdGeom.SetStageMetersPerUnit(stage, 1.0)

        stage.SetEditTarget(workspace_layer)
        root_prim = UsdGeom.Xform.Define(stage, "/ORRERY").GetPrim()
        UsdGeom.Scope.Define(stage, "/ORRERY/Workspaces")

        stage.SetEditTarget(root_layer)
        stage.SetDefaultPrim(root_prim)
        root_layer.customLayerData = {
            "orrery": {
                "contractVersion": 2,
                "sceneId": scene_id,
                "worldFrame": "orrery-world-v1",
                "linearUnit": "meters",
                "upAxis": "Y",
                "matrixConvention": "openusd-gf-row-major-row-vector",
                "revision": 0,
            }
        }
        stage.SetEditTarget(workspace_layer)
        return cls(root_path, root_layer, workspace_layer, runtime_layer, user_layer, stage)

    @classmethod
    def open(cls, root_path: str | Path) -> "OpenUsdStage":
        root_path = Path(root_path).resolve()
        paths = {
            kind: root_path.with_name(root_path.stem + suffix)
            for kind, suffix in _LAYER_SUFFIXES.items()
        }
        root_layer = Sdf.Layer.FindOrOpen(str(root_path))
        workspace_layer = Sdf.Layer.FindOrOpen(str(paths["workspace"]))
        runtime_layer = Sdf.Layer.FindOrOpen(str(paths["runtime"]))
        user_layer = Sdf.Layer.FindOrOpen(str(paths["user"]))
        if not all((root_layer, workspace_layer, runtime_layer, user_layer)):
            raise FileNotFoundError("scene stage is missing one or more required layers")
        stage = Usd.Stage.Open(root_layer)
        if stage is None:
            raise RuntimeError("failed to compose OpenUSD stage")
        metadata = root_layer.customLayerData.get("orrery", {})
        if metadata.get("contractVersion") != 2:
            raise ValueError("unsupported OpenUSD scene contract version")
        return cls(root_path, root_layer, workspace_layer, runtime_layer, user_layer, stage)

    @property
    def scene_id(self) -> str:
        return str(self.root_layer.customLayerData["orrery"]["sceneId"])

    @property
    def revision(self) -> int:
        return int(self.root_layer.customLayerData["orrery"].get("revision", 0))

    def rebuild_identity_index(self) -> None:
        """Rebuild stable-ID correspondence after composition or namespace edits."""
        presentation_paths: dict[str, Sdf.Path] = {}
        workspace_paths: dict[str, Sdf.Path] = {}
        for prim in self.stage.Traverse():
            data = _metadata(prim)
            presentation_id = data.get("presentationId")
            if presentation_id is not None:
                presentation_id = _require_id(presentation_id, "presentation ID")
                if presentation_id in presentation_paths:
                    raise ValueError(f"duplicate presentation ID: {presentation_id}")
                presentation_paths[presentation_id] = prim.GetPath()
            if data.get("kind") == "workspace":
                workspace_id = _require_id(data.get("workspaceId"), "Workspace ID")
                if workspace_id in workspace_paths:
                    raise ValueError(f"duplicate Workspace ID: {workspace_id}")
                workspace_paths[workspace_id] = prim.GetPath()
        self._presentation_paths = presentation_paths
        self._workspace_paths = workspace_paths

    def find_by_presentation_id(self, presentation_id: str) -> Usd.Prim | None:
        presentation_id = _require_id(presentation_id, "presentation ID")
        path = self._presentation_paths.get(presentation_id)
        return self.stage.GetPrimAtPath(path) if path is not None else None

    def find_workspace(self, workspace_id: str) -> Usd.Prim | None:
        workspace_id = _require_id(workspace_id, "Workspace ID")
        path = self._workspace_paths.get(workspace_id)
        return self.stage.GetPrimAtPath(path) if path is not None else None

    def define_workspace(self, workspace_id: str, presentation_id: str) -> Usd.Prim:
        workspace_id = _require_id(workspace_id, "Workspace ID")
        presentation_id = _require_id(presentation_id, "presentation ID")
        if self.find_workspace(workspace_id) or self.find_by_presentation_id(presentation_id):
            raise ValueError("Workspace or presentation identity already exists")
        self.stage.SetEditTarget(self.workspace_layer)
        path = f"/ORRERY/Workspaces/{_prim_token(workspace_id)}"
        prim = UsdGeom.Xform.Define(self.stage, path).GetPrim()
        prim.SetCustomDataByKey("orrery", {
            "kind": "workspace",
            "workspaceId": workspace_id,
            "presentationId": presentation_id,
        })
        views_path = prim.GetPath().AppendChild("Views")
        UsdGeom.Scope.Define(self.stage, views_path)
        default_view_path = views_path.AppendChild("Default")
        self._set_workspace_view(prim, _DEFAULT_WORKSPACE_VIEW)
        prim.SetCustomDataByKey("orrery", {
            **_metadata(prim),
            "defaultViewPath": str(default_view_path),
        })
        self._presentation_paths[presentation_id] = prim.GetPath()
        self._workspace_paths[workspace_id] = prim.GetPath()
        return prim

    def define_window(
        self,
        window_id: str,
        workspace_id: str,
        presentation_id: str,
        surface_binding_id: str,
        context_id: str | None,
    ) -> Usd.Prim:
        window_id = _require_id(window_id, "window ID")
        workspace_id = _require_id(workspace_id, "Workspace ID")
        presentation_id = _require_id(presentation_id, "presentation ID")
        surface_binding_id = _require_id(surface_binding_id, "surface binding ID")
        if context_id is not None:
            context_id = _require_id(context_id, "Context ID")
        workspace = self.find_workspace(workspace_id)
        if workspace is None:
            raise ValueError("window references an unknown Workspace")
        if self.find_by_presentation_id(presentation_id):
            raise ValueError("presentation identity already exists")

        self.stage.SetEditTarget(self.runtime_layer)
        parent_path = workspace.GetPath().AppendChild("Windows")
        UsdGeom.Scope.Define(self.stage, parent_path)
        path = parent_path.AppendChild(_prim_token(window_id))
        prim = UsdGeom.Xform.Define(self.stage, path).GetPrim()
        prim.SetCustomDataByKey("orrery", {
            "kind": "window",
            "windowId": window_id,
            "workspaceId": workspace_id,
            "presentationId": presentation_id,
            "surfaceBindingId": surface_binding_id,
            **({} if context_id is None else {"contextId": context_id}),
        })
        UsdGeom.Xformable(prim).AddTransformOp().Set(Gf.Matrix4d(1.0))
        self._presentation_paths[presentation_id] = prim.GetPath()
        return prim

    def set_transform(
        self,
        presentation_id: str,
        values: Iterable[float],
        layer: str = "runtime",
    ) -> None:
        if layer not in {"workspace", "runtime", "user", "session"}:
            raise ValueError("unknown edit layer")
        matrix_values = tuple(float(value) for value in values)
        if len(matrix_values) != 16:
            raise ValueError("a transform must contain exactly 16 values")
        if not all(value == value and abs(value) != float("inf") for value in matrix_values):
            raise ValueError("transform values must be finite")
        prim = self.find_by_presentation_id(presentation_id)
        if prim is None:
            raise KeyError(presentation_id)
        edit_layer = {
            "workspace": self.workspace_layer,
            "runtime": self.runtime_layer,
            "user": self.user_layer,
            "session": self.stage.GetSessionLayer(),
        }[layer]
        self.stage.SetEditTarget(edit_layer)
        attribute = prim.GetAttribute("xformOp:transform")
        if not attribute:
            attribute = UsdGeom.Xformable(prim).AddTransformOp().GetAttr()
        attribute.Set(Gf.Matrix4d(*matrix_values))


    def _validate_composed_scene(self) -> None:
        self.rebuild_identity_index()
        window_ids: set[str] = set()
        surface_binding_ids: set[str] = set()
        for prim in self.stage.Traverse():
            data = _metadata(prim)
            kind = data.get("kind")
            if kind == "workspace":
                _require_id(data.get("workspaceId"), "Workspace ID")
                _require_id(data.get("presentationId"), "presentation ID")
                view_path = data.get("defaultViewPath")
                if not isinstance(view_path, str) or not view_path:
                    raise ValueError("Workspace default view address is missing")
                view_prim = self.stage.GetPrimAtPath(view_path)
                if not view_prim or not UsdGeom.Camera(view_prim):
                    raise ValueError("Workspace default view camera is missing or invalid")
                if not self._valid_workspace_view(self._workspace_view_snapshot(prim)):
                    raise ValueError("Workspace default view has invalid composed camera properties")
            elif kind == "window":
                window_id = _require_id(data.get("windowId"), "window ID")
                workspace_id = _require_id(data.get("workspaceId"), "Workspace ID")
                if data.get("contextId") is not None:
                    _require_id(data.get("contextId"), "Context ID")
                presentation_id = _require_id(data.get("presentationId"), "presentation ID")
                surface_binding_id = _require_id(
                    data.get("surfaceBindingId"), "surface binding ID"
                )
                if window_id in window_ids:
                    raise ValueError(f"duplicate window ID: {window_id}")
                if surface_binding_id in surface_binding_ids:
                    raise ValueError(
                        f"duplicate surface binding ID: {surface_binding_id}"
                    )
                window_ids.add(window_id)
                surface_binding_ids.add(surface_binding_id)
                if presentation_id not in self._presentation_paths:
                    raise ValueError(f"window presentation index missing: {presentation_id}")
                if workspace_id not in self._workspace_paths:
                    raise ValueError(f"window references missing Workspace: {workspace_id}")

    def apply_scene_mutation(self, mutation: dict) -> dict:
        """Apply the transport-neutral scene mutation contract subset.

        Node must authorise domain operations before submitting them. Each
        operation is constrained to its owning layer and committed through one
        revisioned edit. Unsupported or malformed variants fail explicitly.
        """
        if not isinstance(mutation, dict):
            return self._rejected_mutation("invalid-mutation")
        mutation_id = mutation.get("mutationId")
        expected_revision = mutation.get("expectedRevision")
        layer_id = mutation.get("layerId")
        operation = mutation.get("operation")
        if (
            not isinstance(mutation_id, str)
            or not _ID_PATTERN.fullmatch(mutation_id)
            or isinstance(expected_revision, bool)
            or not isinstance(expected_revision, int)
            or expected_revision < 0
            or not isinstance(layer_id, str)
            or not isinstance(operation, str)
        ):
            return self._rejected_mutation("invalid-mutation")
        if expected_revision != self.revision:
            return self._rejected_mutation("revision-conflict")

        if operation == "upsert-workspace":
            if layer_id != "layer-workspace":
                return self._rejected_mutation("unauthorised-layer")
            node = mutation.get("node")
            if not self._valid_node(node, "workspace"):
                return self._rejected_mutation("invalid-mutation")
            return self.apply_revisioned_edit(
                expected_revision, "workspace", lambda: self._upsert_workspace(node)
            )

        if operation == "upsert-window":
            if layer_id != "layer-runtime":
                return self._rejected_mutation("unauthorised-layer")
            node = mutation.get("node")
            if not self._valid_node(node, "window"):
                return self._rejected_mutation("invalid-mutation")
            return self.apply_revisioned_edit(
                expected_revision, "runtime", lambda: self._upsert_window(node)
            )

        if operation == "move-window-workspace":
            if layer_id != "layer-runtime":
                return self._rejected_mutation("unauthorised-layer")
            try:
                presentation_id = _require_id(
                    mutation.get("presentationId"), "presentation ID"
                )
                workspace_id = _require_id(
                    mutation.get("workspaceId"), "Workspace ID"
                )
            except ValueError:
                return self._rejected_mutation("invalid-mutation")
            return self.project_window_workspace_move(
                expected_revision, presentation_id, workspace_id
            )

        if operation == "remove-presentation":
            try:
                presentation_id = _require_id(
                    mutation.get("presentationId"), "presentation ID"
                )
            except ValueError:
                return self._rejected_mutation("invalid-mutation")
            prim = self.find_by_presentation_id(presentation_id)
            if prim is None:
                return self._rejected_mutation("invalid-mutation")
            kind = _metadata(prim).get("kind")
            if kind == "window":
                if layer_id != "layer-runtime":
                    return self._rejected_mutation("unauthorised-layer")
                return self.apply_revisioned_edit(
                    expected_revision,
                    "runtime",
                    lambda: self._remove_window_projection(presentation_id),
                )
            if kind == "workspace":
                if layer_id != "layer-workspace":
                    return self._rejected_mutation("unauthorised-layer")
                workspace_path = prim.GetPath()
                runtime_scope_path = workspace_path.AppendChild("Windows")
                runtime_scope = self.stage.GetPrimAtPath(runtime_scope_path)
                if runtime_scope and runtime_scope.GetChildren():
                    return self._rejected_mutation("invalid-mutation")
                if (
                    self.user_layer.GetPrimAtPath(workspace_path)
                    or self.stage.GetSessionLayer().GetPrimAtPath(workspace_path)
                ):
                    return self._rejected_mutation("invalid-mutation")

                def remove_workspace() -> None:
                    # Defining a child scope in the runtime layer can leave an
                    # empty parent over after the final Window is removed.
                    # Retire that projection opinion and the durable Workspace
                    # prim in one multi-layer revision transaction.
                    self.stage.SetEditTarget(self.runtime_layer)
                    if self.runtime_layer.GetPrimAtPath(runtime_scope_path):
                        self.stage.RemovePrim(runtime_scope_path)
                    if self.runtime_layer.GetPrimAtPath(workspace_path):
                        self.stage.RemovePrim(workspace_path)
                    self.stage.SetEditTarget(self.workspace_layer)
                    self.stage.RemovePrim(workspace_path)

                return self.apply_revisioned_edit(
                    expected_revision,
                    "workspace",
                    remove_workspace,
                    additional_layers=("runtime",),
                )
            return self._rejected_mutation("invalid-mutation")

        return self._rejected_mutation("invalid-mutation")

    @staticmethod
    def _is_rigid_matrix(matrix: list) -> bool:
        epsilon = 1e-5
        values = [float(value) for value in matrix]
        if (
            abs(values[3]) > epsilon
            or abs(values[7]) > epsilon
            or abs(values[11]) > epsilon
            or abs(values[15] - 1.0) > epsilon
        ):
            return False
        axes = (
            (values[0], values[1], values[2]),
            (values[4], values[5], values[6]),
            (values[8], values[9], values[10]),
        )
        dot = lambda a, b: sum(x * y for x, y in zip(a, b))
        if any(abs(dot(axis, axis) - 1.0) > epsilon for axis in axes):
            return False
        if any(
            abs(dot(axes[left], axes[right])) > epsilon
            for left, right in ((0, 1), (0, 2), (1, 2))
        ):
            return False
        x, y, z = axes
        determinant = (
            x[0] * (y[1] * z[2] - y[2] * z[1])
            - x[1] * (y[0] * z[2] - y[2] * z[0])
            + x[2] * (y[0] * z[1] - y[1] * z[0])
        )
        return abs(determinant - 1.0) <= epsilon

    @staticmethod
    def _valid_workspace_view(view: object) -> bool:
        if not isinstance(view, dict):
            return False
        transform = view.get("transform")
        if not isinstance(transform, dict) or transform.get("space") != "parent-local":
            return False
        matrix = transform.get("matrix")
        if (
            not isinstance(matrix, list)
            or len(matrix) != 16
            or any(
                isinstance(value, bool)
                or not isinstance(value, (int, float))
                or not math.isfinite(value)
                for value in matrix
            )
            or not OpenUsdStage._is_rigid_matrix(matrix)
        ):
            return False
        if view.get("projection") not in {"perspective", "orthographic"}:
            return False
        for field in ("focalLengthMm", "horizontalApertureMm", "verticalApertureMm"):
            value = view.get(field)
            if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value) or value <= 0:
                return False
        clipping = view.get("clippingRangeMeters")
        return (
            isinstance(clipping, list)
            and len(clipping) == 2
            and all(
                not isinstance(value, bool)
                and isinstance(value, (int, float))
                and math.isfinite(value)
                for value in clipping
            )
            and clipping[0] > 0
            and clipping[1] > clipping[0]
        )

    @staticmethod
    def _valid_node(node: object, kind: str) -> bool:
        if not isinstance(node, dict) or node.get("kind") != kind:
            return False
        required_ids = (
            ("workspaceId", "presentationId")
            if kind == "workspace"
            else (
                "windowId",
                "workspaceId",
                "presentationId",
                "surfaceBindingId",
            )
        )
        try:
            for field in required_ids:
                _require_id(node.get(field), field)
            if node.get("contextId") is not None:
                _require_id(node.get("contextId"), "contextId")
            if kind == "workspace" and not OpenUsdStage._valid_workspace_view(node.get("defaultView")):
                return False
            transform = node.get("transform")
            if not isinstance(transform, dict) or transform.get("space") != "parent-local":
                return False
            matrix = transform.get("matrix")
            if (
                not isinstance(matrix, list)
                or len(matrix) != 16
                or any(
                    isinstance(value, bool)
                    or not isinstance(value, (int, float))
                    or not math.isfinite(value)
                    for value in matrix
                )
            ):
                return False
        except (TypeError, ValueError):
            return False
        return isinstance(node.get("visible"), bool)

    def _set_prim_presentation(self, prim: Usd.Prim, node: dict) -> None:
        matrix = Gf.Matrix4d(*(float(value) for value in node["transform"]["matrix"]))
        attribute = prim.GetAttribute("xformOp:transform")
        if not attribute:
            attribute = UsdGeom.Xformable(prim).AddTransformOp().GetAttr()
        attribute.Set(matrix)
        visibility = (
            UsdGeom.Tokens.inherited if node["visible"] else UsdGeom.Tokens.invisible
        )
        UsdGeom.Imageable(prim).CreateVisibilityAttr().Set(visibility)

    def _upsert_workspace(self, node: dict) -> None:
        workspace_id = node["workspaceId"]
        presentation_id = node["presentationId"]
        workspace = self.find_workspace(workspace_id)
        if workspace is not None:
            if _metadata(workspace).get("presentationId") != presentation_id:
                raise ValueError("Workspace presentation identity is immutable")
            prim = workspace
        else:
            if self.find_by_presentation_id(presentation_id):
                raise ValueError("presentation identity already exists")
            prim = self.define_workspace(workspace_id, presentation_id)
        self._set_prim_presentation(prim, node)
        self._set_workspace_view(prim, node["defaultView"])
        view_path = prim.GetPath().AppendChild("Views").AppendChild("Default")
        prim.SetCustomDataByKey("orrery", {
            **_metadata(prim),
            "defaultViewPath": str(view_path),
        })

    def _set_workspace_view(self, workspace: Usd.Prim, view: dict) -> None:
        self.stage.SetEditTarget(self.workspace_layer)
        view_path = workspace.GetPath().AppendChild("Views").AppendChild("Default")
        UsdGeom.Scope.Define(self.stage, workspace.GetPath().AppendChild("Views"))
        camera = UsdGeom.Camera.Define(self.stage, view_path)
        camera_prim = camera.GetPrim()
        matrix = Gf.Matrix4d(*(float(value) for value in view["transform"]["matrix"]))
        transform_attr = camera_prim.GetAttribute("xformOp:transform")
        if not transform_attr:
            transform_attr = UsdGeom.Xformable(camera_prim).AddTransformOp().GetAttr()
        transform_attr.Set(matrix)
        camera.CreateProjectionAttr(
            UsdGeom.Tokens.perspective
            if view["projection"] == "perspective"
            else UsdGeom.Tokens.orthographic
        )
        camera.CreateFocalLengthAttr(float(view["focalLengthMm"]))
        camera.CreateHorizontalApertureAttr(float(view["horizontalApertureMm"]))
        camera.CreateVerticalApertureAttr(float(view["verticalApertureMm"]))
        near, far = view["clippingRangeMeters"]
        camera.CreateClippingRangeAttr(Gf.Vec2f(float(near), float(far)))

    def _workspace_view_snapshot(self, workspace: Usd.Prim) -> dict:
        data = _metadata(workspace)
        view_path = data.get("defaultViewPath")
        camera = UsdGeom.Camera.Get(self.stage, Sdf.Path(view_path))
        if not camera:
            raise ValueError("Workspace default view camera is missing")
        prim = camera.GetPrim()
        transform_attr = prim.GetAttribute("xformOp:transform")
        matrix = transform_attr.Get() if transform_attr else Gf.Matrix4d(1.0)
        clipping = camera.GetClippingRangeAttr().Get()
        return {
            "transform": {
                "space": "parent-local",
                "matrix": [
                    float(matrix[row][column])
                    for row in range(4)
                    for column in range(4)
                ],
            },
            "projection": str(camera.GetProjectionAttr().Get()),
            "focalLengthMm": float(camera.GetFocalLengthAttr().Get()),
            "horizontalApertureMm": float(camera.GetHorizontalApertureAttr().Get()),
            "verticalApertureMm": float(camera.GetVerticalApertureAttr().Get()),
            "clippingRangeMeters": [round(float(clipping[0]), 6), round(float(clipping[1]), 6)],
        }

    def _upsert_window(self, node: dict) -> None:
        window_id = node["windowId"]
        workspace_id = node["workspaceId"]
        presentation_id = node["presentationId"]
        context_id = node.get("contextId")
        surface_binding_id = node["surfaceBindingId"]
        existing = self.find_by_presentation_id(presentation_id)
        if existing is None:
            prim = self.define_window(
                window_id,
                workspace_id,
                presentation_id,
                surface_binding_id,
                context_id,
            )
        else:
            metadata = _metadata(existing)
            if metadata.get("kind") != "window" or metadata.get("windowId") != window_id:
                raise ValueError("presentation identity belongs to another entity")
            target_workspace = self.find_workspace(workspace_id)
            if target_workspace is None:
                raise ValueError("window references an unknown Workspace")
            if metadata.get("workspaceId") != workspace_id:
                self._reparent_window_preserving_world(existing, target_workspace)
                existing = self.find_by_presentation_id(presentation_id)
            prim = existing
            prim.SetCustomDataByKey("orrery", {
                **metadata,
                "workspaceId": workspace_id,
                "surfaceBindingId": surface_binding_id,
                **({} if context_id is None else {"contextId": context_id}),
            })
            if context_id is None:
                updated_metadata = _metadata(prim)
                updated_metadata.pop("contextId", None)
                prim.SetCustomDataByKey("orrery", updated_metadata)
        self._set_prim_presentation(prim, node)

    def _remove_window_projection(self, presentation_id: str) -> None:
        prim = self.find_by_presentation_id(presentation_id)
        if prim is None or _metadata(prim).get("kind") != "window":
            raise ValueError("presentation does not identify a projected window")
        prim_path = prim.GetPath()
        if (
            self.user_layer.GetPrimAtPath(prim_path)
            or self.stage.GetSessionLayer().GetPrimAtPath(prim_path)
        ):
            raise ValueError("cannot remove a Window with stronger-layer opinions")
        parent_path = prim_path.GetParentPath()
        self.stage.RemovePrim(prim_path)
        parent = self.stage.GetPrimAtPath(parent_path)
        if parent and parent.IsValid() and not parent.GetChildren():
            self.stage.RemovePrim(parent_path)

    def reconcile_domain_projection(self, projection: dict) -> dict:
        """Merge Node-owned identities and assignments without replacing USD opinions."""
        if not isinstance(projection, dict):
            raise ValueError("domain projection must be an object")
        if projection.get("contractVersion") != 1:
            raise ValueError("unsupported domain projection contract version")
        if projection.get("sceneId") != self.scene_id:
            raise ValueError("domain projection targets another scene")
        domain_revision = projection.get("domainRevision")
        if (
            isinstance(domain_revision, bool)
            or not isinstance(domain_revision, int)
            or domain_revision < 0
            or domain_revision > 9_007_199_254_740_991
        ):
            raise ValueError("domain projection revision is invalid")

        workspaces = projection.get("workspaces")
        windows = projection.get("windows")
        if not isinstance(workspaces, list) or not isinstance(windows, list):
            raise ValueError("domain projection collections must be arrays")

        desired_workspaces: dict[str, dict] = {}
        desired_windows: dict[str, dict] = {}
        presentation_ids: set[str] = set()
        window_ids: set[str] = set()
        surface_binding_ids: set[str] = set()
        for workspace in workspaces:
            if not isinstance(workspace, dict):
                raise ValueError("Workspace projection must be an object")
            workspace_id = _require_id(workspace.get("workspaceId"), "Workspace ID")
            presentation_id = _require_id(
                workspace.get("presentationId"), "presentation ID"
            )
            if workspace_id in desired_workspaces or presentation_id in presentation_ids:
                raise ValueError("duplicate Workspace or presentation identity")
            desired_workspaces[workspace_id] = {
                "workspaceId": workspace_id,
                "presentationId": presentation_id,
            }
            presentation_ids.add(presentation_id)

        for window in windows:
            if not isinstance(window, dict):
                raise ValueError("Window projection must be an object")
            window_id = _require_id(window.get("windowId"), "Window ID")
            workspace_id = _require_id(window.get("workspaceId"), "Workspace ID")
            context_id = _require_id(window.get("contextId"), "Context ID")
            presentation_id = _require_id(
                window.get("presentationId"), "presentation ID"
            )
            surface_binding_id = _require_id(
                window.get("surfaceBindingId"), "surface binding ID"
            )
            if (
                window_id in window_ids
                or presentation_id in presentation_ids
                or surface_binding_id in surface_binding_ids
            ):
                raise ValueError("duplicate Window, presentation or surface-binding identity")
            if workspace_id not in desired_workspaces:
                raise ValueError("Window projection references an absent Workspace")
            desired_windows[presentation_id] = {
                "windowId": window_id,
                "workspaceId": workspace_id,
                "contextId": context_id,
                "presentationId": presentation_id,
                "surfaceBindingId": surface_binding_id,
            }
            window_ids.add(window_id)
            presentation_ids.add(presentation_id)
            surface_binding_ids.add(surface_binding_id)

        current_revision = self.revision

        def edit() -> None:
            # Establish target Workspaces before creating or reparenting Windows.
            for workspace_id, node in desired_workspaces.items():
                existing = self.find_workspace(workspace_id)
                if existing is None:
                    self.define_workspace(workspace_id, node["presentationId"])
                elif _metadata(existing).get("presentationId") != node["presentationId"]:
                    raise ValueError("Workspace presentation identity is immutable")

            # Remove stale runtime projections first so stale Workspaces can be
            # retired without leaving dangling child scopes.
            existing_windows = [
                prim for prim in self.stage.Traverse()
                if _metadata(prim).get("kind") == "window"
            ]
            for prim in existing_windows:
                presentation_id = _metadata(prim).get("presentationId")
                if presentation_id not in desired_windows:
                    self.stage.SetEditTarget(self.runtime_layer)
                    self._remove_window_projection(presentation_id)

            # Reconcile managed Window identity/assignment while preserving the
            # composed transform and visibility of existing prims.
            for presentation_id, node in desired_windows.items():
                existing = self.find_by_presentation_id(presentation_id)
                target_workspace = self.find_workspace(node["workspaceId"])
                if target_workspace is None:
                    raise ValueError("target Workspace disappeared during reconciliation")
                if existing is None:
                    self.define_window(
                        node["windowId"],
                        node["workspaceId"],
                        presentation_id,
                        node["surfaceBindingId"],
                        node["contextId"],
                    )
                    continue

                metadata = _metadata(existing)
                if (
                    metadata.get("kind") != "window"
                    or metadata.get("windowId") != node["windowId"]
                ):
                    raise ValueError("presentation identity belongs to another entity")
                if metadata.get("workspaceId") != node["workspaceId"]:
                    self.stage.SetEditTarget(self.runtime_layer)
                    existing = self._reparent_window_preserving_world(
                        existing, target_workspace
                    )
                    self.rebuild_identity_index()
                    metadata = _metadata(existing)

                self.stage.SetEditTarget(self.runtime_layer)
                existing.SetCustomDataByKey("orrery", {
                    **metadata,
                    "workspaceId": node["workspaceId"],
                    "contextId": node["contextId"],
                    "surfaceBindingId": node["surfaceBindingId"],
                })

            # Retire stale durable Workspaces and any empty runtime parent-over
            # in the same multi-layer transaction.
            existing_workspaces = [
                prim for prim in self.stage.Traverse()
                if _metadata(prim).get("kind") == "workspace"
            ]
            for prim in existing_workspaces:
                metadata = _metadata(prim)
                if metadata.get("workspaceId") in desired_workspaces:
                    continue
                workspace_path = prim.GetPath()
                runtime_scope_path = workspace_path.AppendChild("Windows")
                runtime_scope = self.stage.GetPrimAtPath(runtime_scope_path)
                if runtime_scope and runtime_scope.GetChildren():
                    raise ValueError("cannot remove a Workspace with remaining child projections")
                if (
                    self.user_layer.GetPrimAtPath(workspace_path)
                    or self.stage.GetSessionLayer().GetPrimAtPath(workspace_path)
                    or self.user_layer.GetPrimAtPath(runtime_scope_path)
                    or self.stage.GetSessionLayer().GetPrimAtPath(runtime_scope_path)
                    or self.workspace_layer.GetPrimAtPath(runtime_scope_path)
                ):
                    raise ValueError("cannot remove a Workspace with stronger-layer opinions")

                self.stage.SetEditTarget(self.runtime_layer)
                if self.runtime_layer.GetPrimAtPath(runtime_scope_path):
                    self.stage.RemovePrim(runtime_scope_path)
                if self.runtime_layer.GetPrimAtPath(workspace_path):
                    self.stage.RemovePrim(workspace_path)
                self.stage.SetEditTarget(self.workspace_layer)
                self.stage.RemovePrim(workspace_path)

        result = self.apply_revisioned_edit(
            current_revision,
            "workspace",
            edit,
            additional_layers=("runtime",),
        )
        if not result["accepted"]:
            raise RuntimeError(result.get("diagnostic", result["reason"]))
        return self.snapshot()

    def _rejected_mutation(self, reason: str) -> dict:
        revision = self.revision
        return {
            "accepted": False,
            "sceneId": self.scene_id,
            "previousRevision": revision,
            "revision": revision,
            "reason": reason,
        }

    def _reparent_window_preserving_world(
        self, window: Usd.Prim, target_workspace: Usd.Prim
    ) -> Usd.Prim:
        old_path = window.GetPath()
        old_world = UsdGeom.XformCache().GetLocalToWorldTransform(window)
        target_parent = target_workspace.GetPath().AppendChild("Windows")
        target_parent_prim = UsdGeom.Scope.Define(self.stage, target_parent).GetPrim()
        target_parent_world = (
            UsdGeom.XformCache().GetLocalToWorldTransform(target_parent_prim)
        )
        if abs(target_parent_world.GetDeterminant()) < 1e-12:
            raise ValueError("target Workspace transform is not invertible")
        new_local = old_world * target_parent_world.GetInverse()

        new_path = target_parent.AppendChild(old_path.name)
        if old_path != new_path:
            namespace_edit = Sdf.BatchNamespaceEdit()
            namespace_edit.Add(old_path, new_path)
            if not self.runtime_layer.Apply(namespace_edit):
                raise RuntimeError("failed to reparent runtime window projection")

        moved = self.stage.GetPrimAtPath(new_path)
        if not moved or not moved.IsValid():
            raise RuntimeError("reparented window projection is unavailable")
        transform_attribute = moved.GetAttribute("xformOp:transform")
        if not transform_attribute:
            transform_attribute = UsdGeom.Xformable(moved).AddTransformOp().GetAttr()
        transform_attribute.Set(new_local)
        metadata = _metadata(moved)
        metadata["workspaceId"] = str(target_workspace.GetCustomDataByKey("orrery")["workspaceId"])
        moved.SetCustomDataByKey("orrery", metadata)
        return moved

    def project_window_workspace_move(
        self,
        expected_revision: int,
        presentation_id: str,
        target_workspace_id: str,
    ) -> dict:
        """Project an already-authorised Node Workspace move into the USD stage.

        This method does not decide or authorise the domain move. Node remains
        canonical; this is the revisioned scene projection of its accepted event.
        """
        presentation_id = _require_id(presentation_id, "presentation ID")
        target_workspace_id = _require_id(target_workspace_id, "Workspace ID")

        def edit() -> None:
            window = self.find_by_presentation_id(presentation_id)
            if window is None or _metadata(window).get("kind") != "window":
                raise ValueError("presentation does not identify a projected window")
            target_workspace = self.find_workspace(target_workspace_id)
            if target_workspace is None:
                raise ValueError("target Workspace does not exist")
            self._reparent_window_preserving_world(window, target_workspace)

        return self.apply_revisioned_edit(expected_revision, "runtime", edit)

    def apply_revisioned_edit(
        self,
        expected_revision: int,
        layer: str,
        edit: Callable[[], None],
        additional_layers: tuple[str, ...] = (),
    ) -> dict:
        """Apply an atomic multi-layer edit and publish exactly one revision.

        The service is single-owner: callers must serialize stage access.
        Every edited layer is snapshotted before mutation and restored on
        failure, so cross-layer cleanup cannot publish a partial composition.
        """
        current_revision = self.revision
        if expected_revision != current_revision:
            return {
                "accepted": False,
                "sceneId": self.scene_id,
                "previousRevision": current_revision,
                "revision": current_revision,
                "reason": "revision-conflict",
            }

        targets = {
            "workspace": self.workspace_layer,
            "runtime": self.runtime_layer,
            "user": self.user_layer,
            "session": self.stage.GetSessionLayer(),
        }
        target = targets.get(layer)
        additional_targets = [targets.get(name) for name in additional_layers]
        if target is None or any(item is None for item in additional_targets):
            return {
                "accepted": False,
                "sceneId": self.scene_id,
                "previousRevision": current_revision,
                "revision": current_revision,
                "reason": "unauthorised-layer",
            }
        edit_targets = [target, *additional_targets]
        if len({item.identifier for item in edit_targets}) != len(edit_targets):
            return {
                "accepted": False,
                "sceneId": self.scene_id,
                "previousRevision": current_revision,
                "revision": current_revision,
                "reason": "invalid-mutation",
            }

        layers_before = {
            item.identifier: (item, item.ExportToString()) for item in edit_targets
        }
        metadata_before = dict(self.root_layer.customLayerData)
        try:
            # This evaluation adapter is single-owner. No snapshot is published
            # until this method returns, so readers cannot observe intermediate
            # layer opinions; rollback restores the target layer on failure.
            self.stage.SetEditTarget(target)
            edit()
            self._validate_composed_scene()
            scene_metadata = dict(metadata_before.get("orrery", {}))
            scene_metadata["revision"] = current_revision + 1
            self.root_layer.customLayerData = {
                **metadata_before,
                "orrery": scene_metadata,
            }
        except Exception as error:
            try:
                for edited_layer, serialized in reversed(list(layers_before.values())):
                    if not edited_layer.ImportFromString(serialized):
                        raise RuntimeError(
                            f"failed to roll back OpenUSD layer: {edited_layer.identifier}"
                        )
                self.root_layer.customLayerData = metadata_before
                self.rebuild_identity_index()
            except Exception as rollback_error:
                raise RuntimeError("OpenUSD transaction rollback failed") from rollback_error
            return {
                "accepted": False,
                "sceneId": self.scene_id,
                "previousRevision": current_revision,
                "revision": current_revision,
                "reason": "composition-failed",
                "diagnostic": f"{type(error).__name__}: {error}",
            }

        return {
            "accepted": True,
            "sceneId": self.scene_id,
            "previousRevision": current_revision,
            "revision": current_revision + 1,
        }


    def extract_spatial_bounds(
        self,
        time_code: float | None = None,
        included_purposes: Iterable[str] = ("default", "render", "proxy"),
    ) -> dict:
        """Extract stable-ID, composed world bounds for explicitly identified USD geometry.

        This is an evaluation adapter, not a runtime hot-path API. Bounds are
        returned in ORRERY world metres and are tied to this stage revision.
        Windows are deliberately omitted: their geometry comes from live
        Smithay surface dimensions plus an explicit frame mapping.
        """
        if time_code is not None and (
            not isinstance(time_code, (int, float))
            or not math.isfinite(float(time_code))
        ):
            raise ValueError("time_code must be finite or None")

        purposes = tuple(dict.fromkeys(str(purpose) for purpose in included_purposes))
        if not purposes or any(not purpose for purpose in purposes):
            raise ValueError("included_purposes must be a non-empty sequence")
        purpose_tokens = []
        for purpose in purposes:
            token = getattr(UsdGeom.Tokens, purpose, None)
            if token is None:
                raise ValueError(f"unsupported USD purpose: {purpose}")
            purpose_tokens.append(token)
        time = Usd.TimeCode.Default() if time_code is None else Usd.TimeCode(float(time_code))
        cache = UsdGeom.BBoxCache(time, purpose_tokens, True, False)
        meters_per_unit = float(UsdGeom.GetStageMetersPerUnit(self.stage))
        if not math.isfinite(meters_per_unit) or meters_per_unit <= 0:
            raise ValueError("stage meters-per-unit must be finite and positive")

        records: list[dict] = []
        omissions: list[dict] = []
        seen_ids: set[str] = set()
        for prim in self.stage.Traverse():
            data = _metadata(prim)
            entity_id = data.get("entityId")
            if entity_id is None:
                continue
            entity_id = _require_id(entity_id, "spatial entity ID")
            if entity_id in seen_ids:
                raise ValueError(f"duplicate spatial entity ID: {entity_id}")
            seen_ids.add(entity_id)

            if not prim.IsA(UsdGeom.Boundable):
                omissions.append({"entityId": entity_id, "reason": "not-boundable"})
                continue
            imageable = UsdGeom.Imageable(prim)
            if imageable.ComputeVisibility(time) == UsdGeom.Tokens.invisible:
                omissions.append({"entityId": entity_id, "reason": "invisible"})
                continue

            world_bound = cache.ComputeWorldBound(prim)
            aligned = world_bound.ComputeAlignedRange()
            minimum = aligned.GetMin()
            maximum = aligned.GetMax()
            values = [
                float(minimum[0]) * meters_per_unit,
                float(minimum[1]) * meters_per_unit,
                float(minimum[2]) * meters_per_unit,
                float(maximum[0]) * meters_per_unit,
                float(maximum[1]) * meters_per_unit,
                float(maximum[2]) * meters_per_unit,
            ]
            if not all(math.isfinite(value) for value in values):
                omissions.append({"entityId": entity_id, "reason": "non-finite-bound"})
                continue
            if any(values[axis] > values[axis + 3] for axis in range(3)):
                omissions.append({"entityId": entity_id, "reason": "empty-bound"})
                continue
            records.append({
                "entityId": entity_id,
                "presentationId": data.get("presentationId"),
                "primPath": str(prim.GetPath()),
                "min": values[:3],
                "max": values[3:],
            })

        records.sort(key=lambda record: record["entityId"])
        omissions.sort(key=lambda omission: omission["entityId"])
        return {
            "schemaVersion": 1,
            "sceneId": self.scene_id,
            "sceneRevision": self.revision,
            "timeCode": None if time_code is None else float(time_code),
            "worldFrame": "orrery-world-v1",
            "linearUnit": "meters",
            "bounds": records,
            "omissions": omissions,
        }

    def snapshot(self) -> dict:
        """Return a JSON-compatible projection matching SceneSnapshot v2."""
        self._validate_composed_scene()
        nodes = []
        for prim in self.stage.Traverse():
            data = _metadata(prim)
            kind = data.get("kind")
            if kind not in {"workspace", "window"}:
                continue

            transform_attribute = prim.GetAttribute("xformOp:transform")
            matrix = transform_attribute.Get() if transform_attribute else Gf.Matrix4d(1.0)
            visibility_attribute = prim.GetAttribute("visibility")
            visible = (
                visibility_attribute.Get() != UsdGeom.Tokens.invisible
                if visibility_attribute else True
            )
            transform = {
                "space": "parent-local",
                "matrix": [
                    float(matrix[row][column])
                    for row in range(4)
                    for column in range(4)
                ],
            }
            if kind == "workspace":
                nodes.append({
                    "kind": "workspace",
                    "workspaceId": data["workspaceId"],
                    "presentationId": data["presentationId"],
                    "transform": transform,
                    "defaultView": self._workspace_view_snapshot(prim),
                    "visible": visible,
                })
            else:
                nodes.append({
                    "kind": "window",
                    "windowId": data["windowId"],
                    "workspaceId": data["workspaceId"],
                    **({} if data.get("contextId") is None else {"contextId": data["contextId"]}),
                    "presentationId": data["presentationId"],
                    "surfaceBindingId": data["surfaceBindingId"],
                    "transform": transform,
                    "visible": visible,
                })

        return {
            "contractVersion": 2,
            "sceneId": self.scene_id,
            "revision": self.revision,
            "coordinateConvention": {
                "linearUnit": "meters",
                "upAxis": "Y",
                "matrixConvention": "openusd-gf-row-major-row-vector",
                "handedness": "right",
                "worldFrame": "orrery-world-v1",
                "surfaceFrame": "wayland-surface-local",
                "outputFrame": "wayland-output-logical",
                "viewportFrame": "presentation-viewport",
                "workspaceFrame": "workspace-local",
            },
            # No output topology/calibration is available in this isolated
            # stage spike. Empty means "not yet supplied", never "assume DPI".
            "frameMappings": [],
            "layers": [
                {
                    "layerId": "layer-workspace",
                    "kind": "workspace",
                    "ownerId": self.scene_id,
                    "writable": True,
                    "persistent": True,
                },
                {
                    "layerId": "layer-runtime",
                    "kind": "runtime-projection",
                    "ownerId": self.scene_id,
                    "writable": False,
                    "persistent": False,
                },
                {
                    "layerId": "layer-user",
                    "kind": "user-override",
                    "ownerId": "user-default",
                    "writable": True,
                    "persistent": True,
                },
                {
                    "layerId": "layer-session",
                    "kind": "session",
                    "ownerId": "session-current",
                    "writable": True,
                    "persistent": False,
                },
            ],
            "nodes": nodes,
        }

    def save(self) -> None:
        # Persist only durable authored layers and the composition root.
        # The generated runtime projection and session layer are transient.
        for layer in (self.workspace_layer, self.user_layer, self.root_layer):
            if not layer.Save():
                raise RuntimeError(f"failed to save USD layer: {layer.identifier}")
