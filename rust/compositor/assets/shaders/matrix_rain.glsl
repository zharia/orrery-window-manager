precision highp float;

varying vec2 v_coords;
uniform vec2 size;
uniform float alpha;
uniform vec4 u_transition; // elapsed seconds, progress, cover(1)/reveal(0), seed

float hash1(float n) {
    return fract(sin(n) * 43758.5453123);
}
float hash2(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
}
float lineMask(float value, float target, float width) {
    return 1.0 - smoothstep(width, width + 0.65, abs(value - target));
}

vec3 astraGradient(float position) {
    if (position < 0.25) {
        return mix(vec3(0.0, 82.0, 155.0), vec3(0.0, 119.0, 192.0), position / 0.25) / 255.0;
    }
    if (position < 0.65) {
        return mix(vec3(0.0, 119.0, 192.0), vec3(40.0, 185.0, 245.0), (position - 0.25) / 0.40) / 255.0;
    }
    return mix(vec3(40.0, 185.0, 245.0), vec3(106.0, 223.0, 255.0), (position - 0.65) / 0.35) / 255.0;
}

void main() {
    vec2 pixel = gl_FragCoord.xy;
    float time = u_transition.x;
    float progress = clamp(u_transition.y, 0.0, 1.0);
    float cover = u_transition.z;
    float seed = u_transition.w;

    float cell = 16.0;
    float column = floor(pixel.x / cell);
    float row = floor(pixel.y / cell);
    float columnSeed = column + seed * 17.0;
    float speed = mix(0.5, 1.5, hash1(columnSeed + 3.7));
    float phase = hash1(columnSeed + 91.1) * (size.y / cell + 10.0);

    // Correlated, low-velocity horizontal drift. The state changes slowly,
    // rather than independently jittering each glyph on every frame.
    float driftEpoch = floor(time * 0.3);
    float driftMix = smoothstep(0.0, 1.0, fract(time * 0.3));
    float driftA = hash1(columnSeed + driftEpoch * 13.0) < 0.5 ? -1.0 : 1.0;
    float driftB = hash1(columnSeed + (driftEpoch + 1.0) * 13.0) < 0.5 ? -1.0 : 1.0;
    float drift = mix(driftA, driftB, driftMix) * min(time * 9.0, 48.0);
    float shiftedColumn = floor((pixel.x - drift) / cell);

    float head = mod(time * 60.0 * speed + phase, size.y / cell + 10.0) - 5.0;
    float rowDistance = head - row;
    float leader = 1.0 - smoothstep(0.15, 0.55, abs(rowDistance));
    float trail = 0.0;
    for (int index = 1; index < 9; index++) {
        float distanceToTrail = abs(rowDistance - float(index));
        float glyphHit = 1.0 - smoothstep(0.15, 0.55, distanceToTrail);
        trail = max(trail, glyphHit * pow(0.72, float(index)));
    }

    vec2 local = mod(vec2(pixel.x - drift, pixel.y), cell);
    vec2 glyphPixel = floor(local / 2.0);
    float glyphSeed = hash2(vec2(shiftedColumn, row) + seed * 29.0) * 4096.0;
    float glyph = 0.0;

    // A compact 7x7 angular glyph made of GPU-side strokes. This avoids
    // software framebuffer rasterisation and per-glyph draw calls; the source
    // repertoire remains Katakana and decimal digits in the CPU model.
    float x1 = 1.0 + floor(hash1(glyphSeed + 1.0) * 5.0);
    float x2 = 1.0 + floor(hash1(glyphSeed + 2.0) * 5.0);
    float y1 = 1.0 + floor(hash1(glyphSeed + 3.0) * 5.0);
    float y2 = 1.0 + floor(hash1(glyphSeed + 4.0) * 5.0);
    glyph = max(glyph, lineMask(glyphPixel.x, x1, 0.0) * step(0.5, glyphPixel.y));
    glyph = max(glyph, lineMask(glyphPixel.x, x2, 0.0) * step(0.5, 6.0 - glyphPixel.y));
    glyph = max(glyph, lineMask(glyphPixel.y, y1, 0.0) * step(0.5, glyphPixel.x));
    glyph = max(glyph, lineMask(glyphPixel.y, y2, 0.0) * step(0.5, 6.0 - glyphPixel.x));
    glyph = max(glyph, lineMask(glyphPixel.x + glyphPixel.y, 6.0, 0.0));
    glyph = max(glyph, lineMask(glyphPixel.x - glyphPixel.y, 0.0, 0.0));
    glyph *= step(0.5, glyphPixel.x) * step(0.5, glyphPixel.y);

    float glyphAlpha = max(leader, trail) * glyph;
    vec3 color = astraGradient(abs(fract(time * 60.0 * 0.0005) * 2.0 - 1.0));
    color = mix(color, vec3(106.0, 223.0, 255.0) / 255.0, leader);
    glyphAlpha *= mix(0.55, 1.0, leader);

    float blackAlpha = cover > 0.5 ? progress : 1.0 - progress;
    float rainAlpha = cover > 0.5 ? 0.82 * (1.0 - progress * 0.45) : 0.92 * (1.0 - progress);
    glyphAlpha *= rainAlpha;

    // Premultiplied output: the transition's base is black, with rain
    // composited above it. At the endpoint cover is opaque black; reveal is
    // fully transparent and exposes the retained terminal/scene beneath.
    float outAlpha = glyphAlpha + blackAlpha * (1.0 - glyphAlpha);
    vec3 outColor = color * glyphAlpha;
    gl_FragColor = vec4(outColor, outAlpha) * alpha;
}
