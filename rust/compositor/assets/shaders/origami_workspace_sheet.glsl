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

    // A shallow corrugation makes the sheet read as articulated material.
    // Crease lines remain continuous through the whole visible field.
    float fold = u_workspace.x;
    float ridge = sin(world.x * 1.35 + u_workspace.y) * fold;
    vec2 folded = vec2(world.x, world.y + ridge);
    float fineX = gridLine(folded.x, 0.72, 0.012);
    float fineY = gridLine(folded.y, 0.72, 0.012);
    float creaseX = gridLine(folded.x, 2.88, 0.028);
    float creaseY = gridLine(folded.y, 2.88, 0.028);
    float fine = max(fineX, fineY) * smoothstep(0.0, 0.28, uv.y);
    float crease = max(creaseX, creaseY) * smoothstep(0.0, 0.2, uv.y);
    float ridgeLight = exp(-abs(sin(world.x * 1.35 + u_workspace.y)) * 8.0) * fold;

    vec3 base = mix(
        vec3(0.012, 0.025, 0.048),
        vec3(0.025, 0.064, 0.092),
        smoothstep(0.12, 0.95, uv.y)
    );
    vec3 color = base;
    color += vec3(0.025, 0.075, 0.092) * fine * 0.48;
    color += vec3(0.075, 0.20, 0.22) * crease * 0.68;
    color += vec3(0.025, 0.09, 0.10) * ridgeLight * smoothstep(0.1, 0.8, uv.y);
    gl_FragColor = vec4(color, 1.0) * alpha;
}
