# ORRERY Material and Physics Specification

- **Status:** Design contract for the articulated workspace and procedural environment.
- **Related design:** [Art Direction](ART_DIRECTION.md) · [UI/UX Specification](UI_UX_SPECIFICATION.md)
- **Related research:** [Computational Origami Algorithms](../research/COMPUTATIONAL_ORIGAMI_ALGORITHMS.md)
- **Scope:** Material authoring, texture semantics, physically based rendering, lighting response, and the boundary between constrained origami kinematics and general rigid-body simulation.

## 1. Purpose and governing principles

ORRERY's geometry must have a defined material identity wherever a surface's appearance contributes to spatial meaning. Colour alone is not a material description. A material specifies how a surface interacts with light, how its microstructure affects reflection, which texture channels modify its appearance, and how it behaves under transparency or emission.

The material system MUST:

1. Separate geometry, material identity, texture assets, lighting and renderer implementation.
2. Use physically meaningful parameters and linear-light calculations in the rendering pipeline.
3. Keep application content legible and semantically stable under every environment, lighting and material state.
4. Support procedural and image-based textures without baking lighting into albedo.
5. Provide deterministic material definitions that can be serialised, versioned and consumed by renderer adapters.
6. Scale quality by GPU capability without silently switching to software rendering.
7. Keep the canonical material description renderer-independent; backend-specific shaders are implementations, not the source of truth.

The material system is not a licence to decorate every surface. Material contrast should clarify the distinction between application content, structural geometry and the surrounding world.

## 2. Material data contract

A material definition SHOULD expose the following fields. Optional channels may be absent; missing data must have explicit neutral defaults rather than undefined shader behaviour.

| Property | Meaning | Contract |
|---|---|---|
| `base_color` | Diffuse/albedo colour | Linear RGB plus alpha; authored colours may be stored in sRGB and converted on import |
| `metallic` | Metal versus dielectric response | Scalar in [0, 1] |
| `roughness` | Microfacet roughness | Scalar in [0, 1]; zero is an idealised mirror limit, not a default |
| `normal_texture` | Tangent-space surface normals | Optional, linear/non-colour data; configurable normal strength |
| `height_texture` | Surface relief/displacement source | Optional; bounded amplitude and explicit physical or normalised units |
| `ambient_occlusion` | Local occlusion modulation | Optional scalar texture; must not be used as a substitute for direct shadows |
| `metallic_roughness_texture` | Packed metallic and roughness channels | Optional, linear/non-colour data with documented channel mapping |
| `emissive_color` | Self-illumination | Linear RGB; intensity expressed separately from display-referred colour |
| `opacity_mode` | Opaque, masked or blended | Explicit mode and cutoff where masked |
| `index_of_refraction` | Dielectric optical response | Optional; used only for materials with meaningful transmission/refraction |
| `transmission` | Light transmitted through a surface | Optional scalar; not a synonym for alpha transparency |
| `clearcoat` | Secondary dielectric coating lobe | Optional scalar with independent roughness |
| `thickness` | Optical or volumetric thickness | Optional, with explicit units |
| `uv_transform` | Texture scale, rotation and offset | Per-material transform; no implicit stretching from mesh bounds |
| `texture_scale` | World- or object-space texture density | Explicit units/reference space to avoid scale-dependent texture drift |

The exact serialisation shape may evolve, but these semantics MUST remain stable. A renderer adapter may pack channels or derive shader uniforms; it must not reinterpret the authored values.

### 2.1 Colour and texture-space rules

- Albedo/base-colour images are interpreted as sRGB and converted to linear light before shading.
- Normal, roughness, metallic, ambient-occlusion, height and mask textures are data, not colour; do not apply sRGB transfer functions to them.
- Lighting, BRDF evaluation, blending and accumulation occur in linear space.
- Tone mapping and display encoding occur once, at the final output boundary.
- Procedural noise is seeded and deterministic where it contributes to persistent world identity.
- Texture coordinates must be stable in the material's declared reference space. Camera movement must not make textures swim across stationary geometry.
- Tiling must avoid visible seams and abrupt scale changes. Use world-space or triplanar mapping for terrain/mineral surfaces where UV seams would be conspicuous.
- Mipmapping, anisotropic filtering and suitable minification must be used for distant surfaces; texture detail must not shimmer during camera motion.
- Height or displacement detail must not alter canonical crease topology or create accidental hinge gaps.

## 3. Surface and material roles

The following are initial authoring ranges and visual targets, not immutable physical constants. Calibrate them against the final renderer, reference lighting and GPU output. Roughness and metallic values are dimensionless.

### 3.1 Application content plane

- **Source:** the ordinary rectangular Wayland surface and its subsurfaces.
- **Material:** unlit or carefully controlled display-referred content presentation, not a decorative PBR coating over glyphs.
- **Colour:** preserve the application's own colour management and alpha semantics.
- **Surface:** planar, rectangular, crisp and correctly proportioned; no normal, height, displacement, blur or specular treatment may distort content.
- **Lighting:** environment illumination MUST NOT wash out, recolour or reduce text/control contrast.
- **Input:** hit-testing and pointer coordinates remain in the application's local planar coordinate system.
- **Important distinction:** the Wayland buffer is content, not the albedo texture of a simulated paper sheet. Structural borders, bevels and supporting geometry are separate render elements.

### 3.2 Workspace substrate / facet body

The visible structural sheet surrounding or supporting application apertures may read as a refined mineral-composite, ceramic or dense technical substrate.

- **Base colour:** restrained neutral graphite, blue-black or mineral tone, generated from interface material tokens rather than hard-coded per shader.
- **Metallic:** 0.0–0.15 (predominantly dielectric).
- **Roughness:** 0.48–0.78 (matte to satin).
- **Normal detail:** subtle, low-amplitude microstructure; avoid noisy patterns that compete with content.
- **Height:** optional and shallow; it must not change the rigid facet silhouette or hinge geometry.
- **Ambient occlusion:** restrained contact definition at seams and attachments.
- **Emission:** normally zero; focus or interaction accents belong to a separate semantic overlay.
- **Texture scale:** stable in world space so adjacent facets do not visibly reset their grain at each crease.

### 3.3 Facet edge and crease treatment

Creases are structural features and must remain readable at multiple viewing distances.

- **Edge body:** anodised metal, ceramic edge band or dark mineral trim.
- **Metallic:** 0.65–0.95 for metallic edge treatments; use 0.0–0.15 for ceramic alternatives.
- **Roughness:** 0.22–0.42 for brushed/anodised metal; 0.4–0.7 for ceramic.
- **Normal detail:** directional brushed-metal anisotropy is desirable only where supported; otherwise use a restrained directional normal texture.
- **Crease groove:** a narrow geometric recess or explicit crease strip, not merely a bright line painted into the background shader.
- **Emission:** low-intensity and semantically controlled; no permanently glowing outline around every facet.
- **Hinge hardware:** optional dark titanium or satin metal, physically separate from the mathematical hinge axis. Hardware must not alter the shared-edge kinematic contract.

### 3.4 Environment material families

| Family | Base response | Detail and evolution |
|---|---|---|
| Bedrock / mineral | Dielectric, roughness about 0.72–0.95 | Layering, fractures, sediment and erosion; world-space/triplanar mapping |
| Soil / sand | Dielectric, roughness about 0.82–1.0 | Grain, moisture darkening, compaction and erosion; avoid repeating obvious tiles |
| Stone / architecture | Dielectric or selectively metallic, roughness about 0.45–0.85 | Weathering, wear, joints and age; material change follows environmental history |
| Vegetation | Dielectric with controlled foliage translucency | Seasonal state changes affect leaf density, hue, dryness and coverage coherently |
| Water | Dielectric, IOR near 1.333, low-to-variable roughness | Reflection/refraction and wave normals; environment state affects wind and surface response |
| Glass / atmospheric transition | Dielectric transmission, explicit IOR and thickness | Use sparingly; do not use alpha blending as a physically false substitute for transmission |
| Atmosphere / fog | Volumetric participating medium | Density, scattering and extinction vary with world/weather state; depth must remain legible |

Environmental colour and illumination may evolve, but interface and semantic colour domains remain protected. Seasonal change is not a global albedo hue shift: it must be driven by material-state parameters such as vegetation density, moisture, snow/frost coverage, weathering and illumination.

## 4. Lighting and physically based rendering

The target material workflow is metallic-roughness PBR using a documented microfacet BRDF (GGX/Trowbridge-Reitz is a suitable baseline), energy-conserving Fresnel response and physically coherent direct/indirect illumination.

The renderer MUST treat the environment as an illumination system, not merely as scenery behind the workspace. World lighting is an input to material response and must remain independent of material albedo, camera exposure and atmospheric appearance.

### 4.1 World-lighting model

The world-lighting state MUST represent these contributors independently:

- **Primary celestial light:** a directional sun with a world-space direction, photometric illuminance in lux, linear chromaticity and angular diameter. Angular diameter controls apparent source size and therefore directional-shadow softness.
- **Sky dome:** hemispherical sky radiance, with at least zenith and horizon samples or an equivalent environment map. The sky supplies broad diffuse illumination and specular reflections.
- **Ground bounce:** a separate lower-hemisphere irradiance contribution. It must not be approximated by indiscriminately raising ambient brightness.
- **Image-based illumination:** an HDR environment map or prefiltered equivalent for diffuse irradiance and roughness-dependent specular reflection. Environment rotation follows world orientation, not screen coordinates.
- **Atmosphere:** Rayleigh and Mie scattering, extinction, density/scale height and phase anisotropy. Atmospheric perspective must be depth-dependent and coherent with the sun and sky state.
- **Local emitters:** future point, spot and area lights must declare position, orientation, emitted intensity and physical extent. They must be spatially bounded and must not become arbitrary screen-space glow effects.

Sun, sky and ground contributions are not interchangeable. A cloudy sky may suppress direct sunlight while retaining broad diffuse illumination; sunset changes the sun's direction and chromaticity as well as sky radiance; night reduces solar illumination rather than merely applying a blue tint.

### 4.2 Time, weather and world state

The environment runtime SHOULD derive lighting from explicit world state:

- time, date and geographic/world orientation determine the sun path;
- weather controls direct-sun attenuation, sky radiance, cloud shadowing, precipitation and atmospheric extinction;
- haze and dust alter aerial perspective and sun visibility;
- wetness changes material roughness and reflectance, not base colour alone;
- snow/frost changes surface coverage and reflectance while preserving the underlying material;
- vegetation state changes foliage density, translucency and seasonal appearance;
- night conditions use the sky/environment and declared artificial emitters, not a global post-process tint.

The Highveld environment should have a recognisable high-altitude daylight character, strong but plausible direct illumination, expansive sky contribution and dry atmospheric clarity. This is an environment preset, not a hard-coded lighting mode: sun position, weather and season evolve through world state.

### 4.3 Exposure, shadows and compositing

- Perform lighting, BRDF evaluation, volumetric integration and blending in linear HDR space.
- Keep physical light intensity separate from exposure compensation. Exposure belongs to the camera/view pipeline and must not mutate world lights or material values.
- Use a documented photometric/radiometric convention throughout. Do not mix lux, radiance and arbitrary shader multipliers without explicit conversion.
- Directional shadows must account for source angular size; contact shadows supplement, rather than replace, geometric shadowing.
- Environment reflections must use roughness-aware prefiltering. A single constant ambient colour is not an acceptable substitute for image-based lighting.
- Atmospheric scattering and fog must be depth-aware, with stable integration and bounded cost.
- Apply tone mapping and display encoding once, after scene-light accumulation. Evaluate AgX and ACES-family transforms against the intended display.
- UI/application surfaces remain in a protected presentation layer: world illumination, fog, exposure adaptation, bloom, colour grading and environment reflections MUST NOT alter their pixels. Their structural frame/bevel may be lit independently.

### 4.4 Renderer acceptance

The renderer SHOULD support:
- linear HDR lighting with explicit units and a documented exposure model;
- directional sunlight, sky/ground illumination and HDR image-based lighting;
- physically coherent dielectric and metallic response;
- source-size-aware directional shadows and bounded contact shadows;
- depth-aware atmospheric scattering and fog;
- roughness-aware environment reflections;
- tone mapping and correct display encoding;
- quality tiers that reduce samples, texture resolution or volumetric steps without changing material semantics or silently disabling hardware rendering.

Do not claim physically based rendering merely because a shader has a metallic or roughness uniform. The BRDF, colour-space handling, light units, exposure, texture interpretation, shadowing and output transform must agree.

The current GLES workspace-sheet pixel shader is a stylised procedural pass. It does not yet implement this material contract, physically based lighting, a complete environment model or textured articulated facet meshes. Treat it as a temporary visual scaffold. Material descriptors should be introduced at the scene/design-system boundary and translated by the renderer when the geometry path can consume them. Do not add arbitrary PBR-looking uniforms to the existing shader and call the result a completed material system.

## 5. Physics and articulation boundaries

ORRERY has three different problems. They must not be collapsed into one general-purpose physics simulation.

### 5.1 Canonical workspace articulation

Application-bearing facets are rigid panels connected by explicit revolute hinges. Their transforms are governed by the crease/facet graph, joint limits, fold-state constraints and—where cycles exist—loop-closure constraints.

- The origami/kinematic model is authoritative for facet transforms.
- A renderer consumes validated transforms; it does not solve mechanics.
- A rigid-body engine MUST NOT independently integrate each application facet as a free body.
- Closed-loop hinge graphs require a constraint solver or validated motion path that enforces closure throughout the transition.
- Fold transitions must be deterministic, interruptible and retargetable without losing constraint validity.
- Collision detection must prevent non-adjacent facets from passing through one another where the selected fold path requires collision-free motion.
- Camera motion is not a physical force and must not alter workspace articulation.

### 5.2 General rigid-body interaction

A solid-body physics library is appropriate for genuinely dynamic environmental objects and future physical interactions: debris, stones, movable architectural objects, dropped objects, or other entities that have mass, velocity, collision shapes and physical response.

**Rapier 3D (Rust) is the leading candidate for evaluation** because ORRERY's native compositor and future scene/runtime components are Rust-based and Rapier provides rigid-body dynamics, collision detection, joints and query facilities. It is not adopted as a dependency by this specification.

Before adoption, benchmark a narrow integration for:
1. deterministic fixed-step simulation and reproducibility;
2. broad-phase/narrow-phase performance at expected scene counts;
3. collision queries and continuous collision detection where tunnelling matters;
4. joint support and stability under the intended constraints;
5. memory use, CPU cost and compatibility with the project's Rust toolchain;
6. licence, version maintenance and API compatibility;
7. separation from the compositor's latency-sensitive input and frame scheduling.

The physics world should run in a bounded simulation domain with fixed or controlled timesteps. It must not block the Wayland event loop, input dispatch, GPU submission or presentation. Publish immutable/interpolated snapshots to the renderer. Low-effects mode may reduce environmental simulation frequency or detail, but it must not change the canonical workspace state.

### 5.3 Collision policy for articulated facets

Use geometric collision tests appropriate to the facet representation. Rapier may be evaluated as a collision-query backend, but the result must be compared against known origami fixtures and robust polygon/triangle intersection tests. Adjacent facets sharing a hinge are expected to touch along their common boundary and must not be treated as colliding bodies merely because of that shared edge.

The system must distinguish:
- expected shared-hinge contact;
- valid non-adjacent separation;
- invalid non-adjacent intersection;
- intentional contact between environmental rigid bodies;
- visual overlap caused by projection, which is not a physical collision.

A collision response must not silently deform facets, move application windows independently or rewrite the crease graph. If a proposed fold path collides, reject it, replan it or present a clear constrained transition—not a physically implausible bounce of the desktop.

## 6. Rendering and runtime responsibilities

| Concern | Authority |
|---|---|
| Facet topology, hinge axes and fold constraints | Origami/kinematic model |
| Application surface content and lifecycle | Wayland/Smithay |
| Material identity and parameters | Renderer-independent material/design-system data |
| Texture assets and channel semantics | Asset/material pipeline |
| Light, BRDF, shadow and tone mapping | Rendering backend |
| Dynamic environmental rigid bodies | Physics simulation |
| Facet collision validation | Origami geometry plus validated collision backend |
| Camera and projection | Presentation/camera system |
| Hit testing and pointer mapping | Presentation geometry mapped to Wayland local coordinates |

Physics and rendering must exchange stable entity/facet identifiers and snapshots, not mutable renderer objects. Materials must not own physics properties; physics colliders must not infer material identity from shader state. Where physical surface properties such as friction or restitution are needed, define them explicitly as simulation properties and keep them distinct from visual roughness.

## 7. Validation and acceptance criteria

A material/physics implementation is not complete until it demonstrates:

1. **Colour correctness:** albedo is interpreted in the correct colour space; data maps remain linear.
2. **Lighting correctness:** metallic and dielectric surfaces respond distinctly and plausibly to direct and environment lighting.
3. **Texture stability:** textures do not swim, shimmer excessively or reset at facet boundaries during camera/fold motion.
4. **Application integrity:** Wayland content remains crisp, rectangular, correctly coloured and interactive under all material and lighting conditions.
5. **Crease readability:** hinge and edge treatments communicate structure without relying on excessive glow.
6. **Environment coherence:** material changes follow environmental state rather than arbitrary global recolouring.
7. **Kinematic integrity:** a fold transition preserves hinge constraints and rigid facet shape.
8. **Collision integrity:** invalid non-adjacent facet intersections are detected without rejecting the expected shared hinge.
9. **Runtime isolation:** physics never blocks input, Wayland dispatch or frame presentation.
10. **Hardware rendering:** the production path remains hardware accelerated; software rasterisation is not an acceptable fallback.

## 8. Adoption sequence

1. Define and test renderer-independent material roles and serialisation.
2. Add material/texture fixtures with known colour-space and channel semantics.
3. Implement actual rigid facet meshes and attach application surface textures/content planes without distorting their local geometry.
4. Introduce a PBR renderer path with validated lighting, texture sampling and tone mapping.
5. Evaluate Rapier 3D in an isolated benchmark/harness for dynamic environmental bodies and collision queries.
6. Integrate physics only for entities that require physical simulation; keep workspace articulation in its constrained kinematic model.
7. Add environment material evolution and higher-cost effects behind quality controls.

No physics crate or material shader is mandated for the current compositor scaffold. Adoption follows measured need and demonstrated correctness, not dependency accumulation.
