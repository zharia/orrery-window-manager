# Computational Origami: Algorithms, Representations and Implementation References

- **Status:** Research and implementation guidance for the approved ORRERY origami workspace direction.
- **Audience:** Development agents implementing M004 spatial contracts and, when authorised by the delivery gate, M006 presentation.
- **Normative intent:** Do not invent origami terminology, foldability tests, crease operations or kinematic functions. Reuse established definitions and algorithms, or document a precise ORRERY-specific adaptation with references and tests.
- **Scope:** Rigid, mostly planar application facets connected by constrained crease/hinge relationships. This is not a paper-physics simulator and does not make arbitrary window placement an origami operation.
- **Delivery constraint:** This document does not authorise implementation ahead of the M001 core-first gate or change M004/M006/M007 sequencing.

## 1. Executive decisions

1. Treat the application workspace as a **rigid-facet / revolute-hinge assembly** whose connectivity is represented explicitly as a crease graph and facet-adjacency graph.
2. Adopt the **FOLD file format** as the preferred interchange and research-fixture representation for crease patterns, folded states, edges, vertices, faces, fold assignments, fold angles and face-order data. It is not ORRERY's semantic ontology, application registry, or canonical OpenUSD scene.
3. Evaluate **Rabbit Ear** as the leading JavaScript/TypeScript-adjacent computational-origami library. It is directly relevant and exposes FOLD graph manipulation, origami calculations, math, SVG and WebGL facilities. However, its repository currently describes version 0.9.41 as alpha and is GPL-3.0. Do not add it as a production dependency until API/type quality, runtime compatibility, maintenance, security and licence compatibility have been reviewed. Prefer an isolated adapter or research harness during evaluation.
4. Use **ORIPA** as a reference implementation and algorithm source for crease-pattern construction, local flat-foldability, folded-state construction, overlap relations and layer-order enumeration. It is a desktop application, not a TypeScript runtime dependency.
5. Use the **Principle of Three Units (PTU)** and graph-rewrite approach as a research-backed option for generating and analysing rigid-foldable crease structures. Do not implement a generic graph-rewrite engine merely because it is described in a paper; first define a constrained set of ORRERY workspace patterns and demonstrate need.
6. For general rigid-facet assemblies with closed loops, use facet-hinge graphs, cycle bases, screw-theoretic hinge constraints and loop closure. The 2026 unified kinematic framework is directly relevant to validating whether a proposed articulated workspace can move without violating geometric closure.
7. Separate **rigid folding** from **flat folding**. ORRERY primarily needs controlled non-flat rigid articulation of application facets. Kawasaki/Maekawa and global layer-order algorithms concern flat-foldability and must not be misapplied as general rigid-folding tests.

## 2. ORRERY's precise origami abstraction

The word *origami* in ORRERY describes the geometric organisation and constrained articulation of the application workspace. The application surface itself is not folded, stretched, warped or physically simulated.

The intended abstraction is:

- **Facet / panel:** a rigid planar application-bearing surface. Its content remains in its own local Euclidean coordinates, with stable aspect ratio, text metrics, hit-testing and input mapping.
- **Crease / hinge:** a shared boundary about which two adjacent facets may rotate relative to one another.
- **Vertex:** an endpoint or intersection of crease/hinge edges.
- **Crease pattern:** the planar, pre-articulation arrangement of facets, edges and vertices.
- **Fold state:** the current set of hinge angles and resulting facet transforms.
- **Fold sequence / motion path:** a constrained, continuous path through valid fold states.
- **Facet adjacency graph:** nodes are facets; edges are shared hinges.
- **Crease graph:** nodes are crease vertices; edges are crease segments, with geometric and assignment data.
- **Workspace composition:** a higher-level arrangement of application facets. It may be user-authored and need not be a conventional origami tessellation.

A facet may be associated with a Wayland surface/application through stable ORRERY identity, but the origami model must not become the owner of application identity, process lifecycle, focus or semantic state. Smithay remains authoritative for native surfaces and input; the existing Workspace/scene architecture remains authoritative for placement and scene projection.

### Critical distinction: not every hinge graph is rigid-foldable

A collection of rectangles connected by arbitrary hinges is a linkage, not automatically a valid rigid-origami mechanism. Closed loops impose compatibility constraints. Some crease patterns have no continuous folding motion, have zero or multiple degrees of freedom, become singular, collide, or only fold if panels deform. The system must validate the selected motion model rather than assume that a visually plausible crease network can fold.

For ORRERY, begin with deliberately constrained patterns and articulation graphs. Do not promise arbitrary user-authored crease topology until the solver can establish feasibility, degrees of freedom, collision freedom and a continuous path.

## 3. Canonical representations and data contracts

### 3.1 FOLD format

FOLD is a JSON-based, indexed-array format for origami crease patterns and folded structures. Its standard fields include:

| Entity | Important fields | Meaning |
|---|---|---|
| Vertices | `vertices_coords`, `vertices_vertices`, `vertices_faces` | Coordinates and incidence |
| Edges | `edges_vertices`, `edges_faces`, `edges_assignment`, `edges_foldAngle`, `edges_length` | Endpoints, incident faces, boundary/mountain/valley/flat/unassigned assignment, fold angle and length |
| Faces | `faces_vertices`, `faces_edges`, `faces_faces` | Face boundary and adjacency |
| Layer order | `faceOrders` / `edgeOrders` | Relative ordering where relevant |
| Frames | `file_frames`, `frame_classes`, `frame_attributes` | Multiple frames such as crease pattern, folded form, graph or linkage |

FOLD uses zero-indexed parallel arrays. Edge orientation matters when interpreting the ordered incident faces and mountain/valley convention. Fold angles are expressed in degrees in the FOLD specification. Conversions into ORRERY's internal units and coordinate frames must be explicit.

**Use FOLD for:** import/export, test fixtures, interchange with Rabbit Ear and other computational-origami tools, reproducible crease/fold examples.

**Do not use FOLD as:** the OpenUSD scene graph, durable ORRERY identity system, app/window model, or runtime IPC protocol. Preserve ORRERY IDs through explicit mappings; never treat array indices as durable identity.

The published FOLD 1.1 document describes itself as a rough draft. Pin the specification revision used by the adapter, validate input, and preserve unknown extension properties when round-tripping where feasible. Do not silently discard unsupported data.

### 3.2 Internal model requirements

Any ORRERY-specific internal contract must explicitly represent at least:

- Stable IDs for facets, crease edges, crease vertices and workspace composition.
- Local facet geometry and coordinate frame.
- Hinge axis endpoints, adjacent facet IDs, fold-angle convention, allowed angle range and optional limits.
- Mountain/valley/boundary/unassigned classification only where that concept is meaningful.
- Current fold state, target fold state and transition revision.
- Facet adjacency and crease-vertex incidence.
- Topology/geometry validation status and diagnostic reasons.
- Motion degrees of freedom and constraints, if a solver is used.
- Explicit distinction between authored layout, valid fold configuration and rendered transforms.

Do not conflate crease-pattern coordinates, facet-local UI coordinates, world coordinates, camera coordinates or renderer coordinates. Define conversions at boundaries.

## 4. Relevant algorithms and mathematical functions

The following are established algorithmic operations. These names describe mathematical tasks, not a mandate to implement every item in ORRERY.

### 4.1 Crease graph construction and validation

**Operations**
- Construct a planar straight-line graph from vertices and crease segments.
- Detect duplicate vertices/edges, zero-length edges, invalid intersections and inconsistent incidence.
- Split intersecting segments where the model requires a shared vertex.
- Extract planar faces from a planar embedding / half-edge traversal.
- Build vertex-edge, edge-face and face-adjacency incidence.
- Compute vertex degree and cyclic ordering of incident creases.
- Classify boundary edges and interior creases.

**ORRERY relevance:** foundational. The graph is the authoritative topology for articulated facet relationships; it must not be inferred ad hoc from rendered rectangles every frame.

**Implementation note:** use robust computational-geometry predicates with a documented tolerance policy. Do not use arbitrary floating-point epsilon comparisons scattered through the code. Distinguish topological equality from approximate geometric proximity.

### 4.2 Local flat-foldability tests

These apply to a single crease vertex in a flat sheet, not to general 3D rigid articulation.

- **Kawasaki–Justin theorem:** for an even-degree single vertex, alternating sector-angle sums must match for local flat-foldability.
- **Maekawa–Justin theorem:** at a flat-foldable single vertex, the mountain and valley counts differ by two in absolute value.
- **Big-little-big lemma:** an additional local condition used in crease-pattern analysis; it is not a substitute for a complete test.
- **Two-colourability / checkerboard condition:** a necessary global condition for flat-foldability of the crease-pattern faces.
- **Demaine–O'Rourke local flat-foldability algorithm:** ORIPA documents use of the linear-time local algorithm and explicitly warns that Kawasaki, Maekawa and big-little-big together are not a complete test.

**ORRERY relevance:** useful only if a feature deliberately creates or imports flat-foldable crease patterns. Do not gate ordinary non-flat workspace articulation on these theorems.

### 4.3 Mountain/valley assignment

**Operations**
- Validate an existing M/V assignment against applicable local conditions.
- Solve or enumerate assignments subject to constraints.
- Use graph/cycle methods or mixed-integer linear programming for supported classes.
- Preserve the convention relating edge orientation, adjacent-face order and fold-angle sign.

**ORRERY relevance:** optional metadata for crease semantics, rendering and fold direction. A user-facing hinge can instead be described by signed fold angle and a canonical orientation; do not invent M/V labels with inconsistent signs.

**Caution:** an assignment satisfying local Maekawa conditions is not proof that the entire crease pattern has a valid global flat folding.

### 4.4 Rigid-fold kinematics

This is the principal mathematical family for ORRERY's articulated facets.

**Operations**
- Represent each facet as a rigid body transform.
- Represent each crease as a revolute joint whose axis is the shared crease line.
- Compute a neighbouring facet transform by rotation about the hinge axis.
- Propagate transforms through a spanning tree of the facet-adjacency graph.
- For every non-tree edge, enforce loop-closure consistency.
- Solve admissible hinge angles and motion paths subject to joint limits.
- Compute degrees of freedom from the rank/nullspace of the constraint system.
- Detect singular configurations and branch changes.

A rotation about a crease axis is a standard rigid-body operation. Its implementation must use a declared convention (axis direction, right-hand rule, signed angle, parent/child facet orientation and transform multiplication order). Do not invent a different formula for each feature.

**Closed-loop constraint methods**
- **Loop closure:** composed transforms around every independent cycle must return to the same pose within a declared tolerance.
- **Minimum cycle basis:** extract an independent set of graph cycles; do not test only a convenient visual loop.
- **Screw theory:** represent revolute joint motion using screw axes/twists.
- **Pfaffian velocity constraints:** assemble a configuration-dependent matrix (A(q)) such that (A(q)\dot q=0); its nullspace describes admissible instantaneous hinge velocities and its rank informs instantaneous mobility.
- **Nonlinear position-level closure:** use where velocity-level constraints alone are insufficient to integrate or verify a finite motion path.

The 2026 Kwak et al. framework constructs facet-hinge graphs, extracts a minimum cycle basis and assembles screw-theoretic Pfaffian constraints. It is a strong reference for future generalised rigid-fold validation. Do not claim the paper's solver has been adopted: the paper is an algorithmic reference, and its implementation/library availability must be checked separately.

**ORRERY relevance:** high for multi-facet articulation, especially once closed loops or nontrivial crease topology are permitted. For an initial tree-shaped hinge graph, forward kinematics can be propagated directly; closed loops require explicit closure constraints.

### 4.5 Fold-state construction and interpolation

**Operations**
- Given a valid fold state, compute all facet world transforms from hinge angles.
- Interpolate a valid motion parameter / independent degree of freedom, then solve dependent hinge angles.
- Produce a continuous, interruptible transition from current valid state to target valid state.
- Reject or replan a target if no continuous valid path is known.
- Maintain stable facet-local coordinates and content projection throughout.

**Important:** independently interpolating every hinge angle with linear easing is not generally valid for a closed-loop mechanism. It can violate loop closure or cause panel intersection. Interpolate independent coordinates and solve dependent constraints, or use a prevalidated motion path. For a tree mechanism, independent hinge interpolation may be acceptable subject to collision and joint limits.

**ORRERY relevance:** high. It directly supports controlled workspace folding while keeping application content rigid and readable.

### 4.6 Collision, overlap and layer-order analysis

Keep two different problems separate:

1. **3D rigid-facet collision:** determine whether non-adjacent rigid panels intersect during a non-flat folding path. Use robust polygon/triangle intersection and continuous or swept collision checks as needed. This is essential if folds can bring facets close together.
2. **Flat-fold layer ordering:** determine which faces lie above/below other faces in a fully flat-folded state. This is a distinct combinatorial problem involving overlap relations, subfaces and possible layer stacks.

ORIPA's documented flat-fold algorithm checks local flat-foldability, constructs folded face positions, derives overlap relations and enumerates remaining valid layer-order matrices by backtracking. Akitaya, Demaine and Ku (2024) provide a facewise global flat-foldability formulation and algorithms; their work also demonstrates that global flat-foldability is computationally hard in general.

**ORRERY relevance:** 3D collision detection is relevant to safe workspace articulation. Full flat-fold layer ordering is generally not needed for the first desktop and must not be substituted for 3D collision detection.

### 4.7 Pattern generation and tessellation operations

Research-backed operations include:
- **Expansion:** extend an existing crease/facet construction by a defined unit.
- **Quadrilateral closing:** complete a construction with a quadrilateral facet while satisfying geometric constraints.
- **Translation:** replicate a pattern by a defined displacement.
- **Mirroring:** reflect a pattern with consistent vertex, edge, face and M/V orientation updates.
- **Gluing:** join compatible boundaries while reconciling incidence and topology.
- **Layer addition / extrusion / tessellation:** higher-level procedures composed from the primitive operations above.
- **PTU-based vertex evaluation:** use the Principle of Three Units to determine unknown dihedral angles from a supported rigid-foldable vertex configuration, then propagate through a crease-pattern dependency DAG.

Walker and Stankovic (2022) formalise a graph-based construction approach using PTU and operations including expansion, quadrilateral-closing, translation, mirroring and gluing. Their method supports rigid-foldable crease patterns, generic panel-hinge assemblages and tessellations.

**ORRERY relevance:** medium. Useful for generating coherent workspace crease structures and reusable geometric motifs, but only after the project specifies which topologies are desired. Do not assume a Miura-ori tessellation is a universal solution for arbitrary application layouts.


### Transitional triangulation versus canonical origami topology

ORRERY has two related but separate geometric concerns:

1. **Canonical workspace geometry:** persistent rigid application facets, crease edges, hinges and validated topology. This is the subject of the origami algorithms in this document.
2. **Transient presentation geometry:** temporary subdivisions and facet arrangements used to animate a transition between valid workspace/application states. This may include a limited triangular decomposition and non-rectangular intermediate silhouette, but it is not automatically a new crease pattern or a new canonical workspace topology.

A settled application content region MUST be a regular rectangle in its local planar coordinates. The ordinary rectangular application/Wayland surface remains the content source throughout. ORRERY's compositor/presentation layer may temporarily articulate surrounding support facets and, where the mapping is mathematically and perceptually valid, use triangular facets in the transitional presentation. The transition MUST resolve to a stable rectangular application surface with correct proportions, hit-testing, accessibility bounds and input-coordinate mapping.

Do not use an unconstrained deforming mesh as a substitute for rigid-fold kinematics. A triangular render mesh is only a representation; it does not establish that its facets form a valid rigid-foldable mechanism. Define which triangles are rigid facets, which edges are hinges, which are merely render tessellation boundaries, and which transforms preserve the content plane. These categories MUST NOT be conflated.

Transient triangulation MUST NOT mutate canonical crease topology, application identity/state, or user-authored workspace arrangement. A persistent topology change requires an explicit, validated workspace operation. If a transition cannot preserve legibility and valid input mapping, keep the application content plane rectangular and articulate only the surrounding geometry or apply a non-geometric fade/occlusion treatment.

### 4.8 Pattern families worth knowing

These are established families, not magic layout algorithms:

| Pattern | Known behaviour / relevance | ORRERY assessment |
|---|---|---|
| Miura-ori | Rigid-foldable, deployable, auxetic tessellation; often single-DOF | Candidate for regular expandable workspace regions, not a default for every layout |
| Waterbomb | Expand/contract behaviour; useful deployable unit | Candidate for compacting or radial/clustered regions after kinematic validation |
| Yoshimura | Cylindrical/deployable pattern with translational behaviour | More relevant to environmental structures than rectangular app facets |
| Diagonal pattern | Can provide rotary motion | Candidate for rotational transitions, subject to facet and collision constraints |
| Box-pleating | Grid/diagonal crease construction; useful for algorithmic pattern design | Possible discrete construction grammar, not a requirement |
| Kresling | Twist-coupled deployable cylindrical pattern | Likely environmental/structural motif, not primary application layout |
| Curved-crease origami | Requires bending/compliant panels or non-straight crease models | Excluded from initial rigid rectangular application-facet model |

Do not use the names as mere aesthetic labels. If a pattern is claimed to be Miura, Waterbomb, Yoshimura or Kresling, its actual geometric and kinematic constraints must be implemented and validated.

## 5. Libraries and software

### 5.1 Rabbit Ear — leading JavaScript candidate

- Repository: https://github.com/rabbit-ear/rabbit-ear
- Documentation: https://rabbitear.org/
- Package: `rabbit-ear`
- Format: JavaScript ES modules and UMD/CommonJS bundle; TypeScript project configuration is present in the repository.
- Stated capabilities: FOLD graph/model encoding and modification, origami calculations, mathematical utilities, SVG rendering and WebGL rendering.
- Current repository status observed during this review: version 0.9.41 alpha (2026-10-16).
- Licence observed: GNU GPL-3.0.

**Assessment:** directly relevant and the first library to evaluate. Its FOLD model, graph operations and origami calculations could avoid substantial reinvention. However, alpha status and GPL-3.0 are material adoption constraints. Do not install it into ORRERY's production dependency graph or copy source into ORRERY until:
1. The repository and exact package release are inspected.
2. Required APIs are verified against documented source and tests.
3. Type declarations and TypeScript ergonomics are checked.
4. Browser/Node/runtime compatibility and bundle footprint are measured.
5. Licence compatibility is reviewed for the intended ORRERY distribution.
6. A narrow adapter can isolate its types and conventions from ORRERY contracts.

Do not assume Rabbit Ear supplies a general closed-loop rigid-origami solver merely because it is a computational-origami library. Verify each required algorithm individually.

### 5.2 FOLD format and tools

- Specification: https://github.com/amkraft/fold-file-format
- FOLD validator/viewer: https://foldfile.com/

**Assessment:** adopt as an interchange and fixture format, subject to version pinning. It is not a runtime solver or TypeScript library.

### 5.3 ORIPA — algorithmic reference, not runtime library

- Repository: https://github.com/oripa/oripa
- Algorithm notes: https://github.com/oripa/oripa/blob/master/documents/algorithms.md

ORIPA is an origami crease-pattern editor that computes folded shapes from crease patterns. Its public algorithm notes describe a linear-time local flat-foldability algorithm, face transformation, overlap-relation propagation and backtracking enumeration of valid flat-fold layer orders.

**Assessment:** use as a reference implementation and test oracle for flat-fold-specific features. It is not a TypeScript library and its desktop application architecture should not be imported into ORRERY.

### 5.4 TreeMaker — specialised crease-pattern generator

- Research reference: Demaine and O'Rourke, *The Tree Method*.
- Overview: https://www.cambridge.org/core/books/abs/geometric-folding-algorithms/tree-method/D707B38D6059199B14D27EC3A48E2621

TreeMaker implements the tree method: represent a desired uniaxial base as a weighted tree, solve a geometric optimisation/disk-packing problem, then construct a crease pattern using standard molecules.

**Assessment:** valuable academic reference for target-shape-to-crease-pattern synthesis, but its animal/base-design problem is not ORRERY's application-layout problem. Do not adapt it without a concrete use case.

### 5.5 Other tools from the literature

The engineering-origami review surveys Rigid Origami Simulator, Rigid Origami Folder, Freeform Origami, Tessellatica, Origamizer, ORI-REVO, ORI-REF, EOS, MERLIN2 and other specialist tools. Their capabilities differ substantially: some design crease patterns, some simulate rigid or elastic folding, some generate crease patterns from target geometry, and some perform structural analysis.

**Assessment:** these are research/desktop tools rather than established TypeScript runtime libraries. They may supply reference models, algorithms or validation cases, but no direct dependency is recommended without a specific technical requirement and licence/API audit.

### 5.6 No blanket library recommendation

There is no evidence from this review that one TypeScript package provides every operation ORRERY needs, especially general closed-loop rigid-fold kinematics plus robust collision detection. The correct approach is a narrow computational-origami adapter around verified algorithms, not a sprawling dependency or an invented in-house origami framework.

## 6. Explicit implementation rules — prevent invented origami

Development agents MUST follow these rules:

1. **No invented terminology.** Every function named `fold`, `crease`, `hinge`, `flatFold`, `rigidFold`, `tessellate`, `mountain`, `valley`, `foldability` or equivalent must link to a recognised definition, a cited algorithm, or an explicit ORRERY-specific contract.
2. **No generic magic operations.** A generic `fold()` function is prohibited unless its input model, fold semantics, constraints, units, output and failure modes are specified. Prefer narrow operations such as `rotateFacetAboutHinge`, `validateLocalFlatFoldability` or `solveRigidFacetLoopClosure` when those are the actual semantics.
3. **Do not confuse flat and rigid folding.** A local flat-foldability theorem does not prove a general 3D rigid-fold path. A rigid-foldable pattern need not be flat-foldable.
4. **No unconstrained hinge-angle interpolation** for closed-loop assemblies. Enforce loop closure and joint limits throughout the motion.
5. **No deformation of application content.** Facets are rigid. Keep text, menus, controls, pointer coordinates and accessibility geometry in the facet's local planar coordinate system.
6. **No arbitrary topology claims.** Every generated pattern must declare its supported class and validation level. A pleasing mesh is not proof of foldability.
7. **No implicit M/V convention.** Specify edge orientation, adjacent-face ordering, right-hand rule, angle sign and coordinate handedness.
8. **No numerical folklore.** Define tolerances, robust predicates, solver convergence criteria and failure diagnostics. Do not scatter unexplained epsilons through the implementation.
9. **No rendering-owned geometry truth.** The renderer consumes validated fold states; it does not invent crease topology or solve fold mechanics in the frame loop.
10. **No hidden source copying.** Before adapting an algorithm or library, record source, publication, licence, version, algorithm assumptions and deviations.
11. **No overengineering ahead of the gate.** This document is a research reference. It does not authorise implementation before M001 acceptance or reorder the roadmap.

### Required evidence for any new origami operation

A pull request introducing an origami operation must include:

- Formal definition and cited source.
- Supported input class and explicit non-goals.
- Coordinate, orientation, angle and unit conventions.
- Preconditions, postconditions and failure cases.
- Deterministic fixtures, including invalid/adversarial cases.
- Numerical tolerance and robustness strategy.
- A test proving the result satisfies the relevant geometric/kinematic constraints.
- A note explaining why an existing library or algorithm was not reused, if implementation is new.

## 7. Suggested staged adoption for ORRERY

This is a recommendation for future authorised work, not a change to milestone sequencing.

**Stage A — Research harness**
- Pin a FOLD specification revision.
- Create small reference fixtures: single hinge, tree of facets, four-facet cycle, Miura unit, invalid loop, and collision case.
- Evaluate Rabbit Ear in an isolated TypeScript harness.
- Compare graph construction and FOLD round-tripping against the published specification.

**Stage B — Minimal rigid-facet contract**
- Define facet/hinge/vertex graph and stable ID mapping.
- Implement or adopt rigid transform about a hinge axis.
- Verify tree propagation and coordinate-frame invariants.
- Keep this separate from the renderer and application surface lifecycle.

**Stage C — Constrained articulation**
- Introduce cycle-basis and loop-closure validation only when the selected workspace topology needs closed loops.
- Add degrees-of-freedom analysis, singularity handling, joint limits and collision checks.
- Use PTU/graph rewriting only for explicitly supported pattern-generation classes.

**Stage D — User-facing origami workspace**
- Add curated, validated crease patterns and motion paths.
- Keep application arrangement user-controlled.
- Ensure camera navigation remains independent of folding.
- Preserve activity-responsive hierarchy and the environment's independent temporal evolution.

## 8. Research references

1. Meloni, M. et al. (2021). **Engineering Origami: A Comprehensive Review of Recent Applications, Design Methods, and Tools.** *Advanced Science*, 8(13), 2000636. https://doi.org/10.1002/advs.202000636. Broad survey of terminology, foldability, tools and engineering abstractions.
2. Walker, A. & Stankovic, T. (2022). **Algorithmic design of origami mechanisms and tessellations.** *Communications Materials*, 3, 4. https://doi.org/10.1038/s43246-022-00227-5. PTU, graph-based crease-pattern generation, rigid-foldable mechanisms and tessellation operations.
3. Kwak, D., Cho, G., Chung, J. & Yang, J. (2026). **A unified framework for kinematic simulation of rigid-foldable structures.** *Journal of Computational Design and Engineering*, 13(6), 139–158. https://doi.org/10.1093/jcde/qwag053. Facet-hinge graph, minimum cycle basis, screw theory and Pfaffian loop-closure constraints.
4. Akitaya, H. A., Demaine, E. D. & Ku, J. S. (2024). **Computing Flat-Folded States.** *Origami 8: Proceedings of the 8th International Meeting on Origami in Science, Mathematics and Education*. https://erikdemaine.org/papers/FlatFolder_OSME2024/. Global flat-foldability, facewise layer ordering and enumeration complexity.
5. Demaine, E. D. & O'Rourke, J. (2007). **Geometric Folding Algorithms: Linkages, Origami, Polyhedra.** Cambridge University Press. https://doi.org/10.1017/CBO9780511735172. Foundational algorithms, including local foldability and the tree method.
6. Chen, Y. et al. (2020). **Assigning mountain-valley fold lines of flat-foldable origami patterns based on graph theory and mixed-integer linear programming.** *Computers & Structures*. https://doi.org/10.1016/j.compstruc.2020.106328. Graph/cycle and MILP-based M/V assignment.
7. ORIPA project. **Algorithms.** https://github.com/oripa/oripa/blob/master/documents/algorithms.md. Implementation notes for local flat-foldability, face transforms, overlap propagation and layer-order enumeration.
8. FOLD community. **FOLD Specification 1.1.** https://github.com/amkraft/fold-file-format/blob/master/doc/spec.md. Interchange data model for crease patterns and folded structures.
9. Rabbit Ear project. **Rabbit Ear computational origami library.** https://github.com/rabbit-ear/rabbit-ear. JavaScript library, FOLD support, graph operations, mathematical utilities and rendering; GPL-3.0, alpha release at review time.
10. Demaine, E. D. & O'Rourke, J. **The Tree Method.** In *Geometric Folding Algorithms*. https://www.cambridge.org/core/books/abs/geometric-folding-algorithms/tree-method/D707B38D6059199B14D27EC3A48E2621. Tree-based target-base synthesis and disk packing.
11. Eppstein, D. (2023). **A Parameterized Algorithm for Flat Folding.** CCCG 2023. https://cglab.ca/~cccg/proceedings/2023/CCCG2023.pdf. Parameterized complexity in terms of ply and treewidth.

---

**Implementation doctrine:** ORRERY may create a new adapter, but it must not create new origami mathematics by naming ordinary transforms after folds. Use published definitions, explicit constraints and reproducible tests. Where the literature does not provide a suitable algorithm, state the gap honestly and design a separately specified mechanism rather than disguising invention as established origami.
