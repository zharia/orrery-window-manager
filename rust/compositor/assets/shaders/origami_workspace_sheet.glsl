// fwidth() is supplied by this GLSL ES 1.00 extension, not the core language.
#extension GL_OES_standard_derivatives : enable

precision highp float;

varying vec2 v_coords;
uniform vec2 size;
uniform float alpha;
uniform vec4 u_workspace; // fold amplitude, phase, camera drift x/y

float gridLine(float value, float spacing, float width) {
    float d = abs(fract(value / spacing + 0.5) - 0.5) * spacing;
    return 1.0 - smoothstep(width, width + max(fwidth(value), 0.001), d);
}

void main() {
    vec2 uv = gl_FragCoord.xy / max(size, vec2(1.0));
    float aspect = size.x / max(size.y, 1.0);

    // A perspective projection of a plane extending to infinity. The
    // denominator approaches zero at the vanishing region; no outer edge,
    // platform silhouette, or finite tile count is ever introduced.
    float depth = max(0.035, 1.0 - uv.y * 0.88);
    vec2 world;
    world.x = ((uv.x - 0.5) * aspect + u_workspace.z) / depth;
    world.y = (uv.y - 0.34 + u_workspace.w) / depth;

    // Workspace facets and initial native surfaces share an 80% output
    // extent. Express that same cell size in the shader's height-normalised
    // world coordinates: width is aspect-scaled, height is not. This keeps
    // the continuous sheet's creases registered with application facets.
    float facetWidth = 0.80 * aspect;
    float facetHeight = 0.80;

    // Each cell is a rigid planar strip. Its height is a triangular wave;
    // slope changes only at alternating mountain/valley hinges.
    float fold = clamp(u_workspace.x, -0.56, 0.56);
    float cell = fract((world.x + u_workspace.y * 0.25) / facetWidth);
    float triangle = abs(cell - 0.5) * 2.0;
    float foldOffset = (triangle - 0.5) * facetWidth * tan(fold);
    vec2 folded = vec2(world.x, world.y + foldOffset);
    float fineX = gridLine(folded.x, facetWidth * 0.25, facetWidth * 0.0042);
    float fineY = gridLine(folded.y, facetHeight * 0.25, facetHeight * 0.015);
    float hingeX = gridLine(cell, 1.0, 0.028);
    float hingeMid = 1.0 - smoothstep(0.018, 0.035, abs(cell - 0.5));
    float creaseY = gridLine(folded.y, facetHeight, facetHeight * 0.01);
    float fine = max(fineX, fineY) * smoothstep(0.0, 0.28, uv.y);
    float crease = max(max(hingeX, hingeMid), creaseY) * smoothstep(0.0, 0.2, uv.y);
    float facetLight = (triangle < 0.5 ? 0.82 : 1.0) * (1.0 - abs(fold) * 0.35);

    vec3 base = mix(
        vec3(0.012, 0.025, 0.048),
        vec3(0.025, 0.064, 0.092),
        smoothstep(0.12, 0.95, uv.y)
    );
    vec3 color = base;
    color += vec3(0.025, 0.075, 0.092) * fine * 0.48;
    color += vec3(0.075, 0.20, 0.22) * crease * 0.68;
    color *= facetLight;
    color += vec3(0.025, 0.09, 0.10) * abs(fold) * smoothstep(0.1, 0.8, uv.y);
    gl_FragColor = vec4(color, 1.0) * alpha;
}
