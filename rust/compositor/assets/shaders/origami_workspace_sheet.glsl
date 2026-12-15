// fwidth() is supplied by this GLSL ES 1.00 extension, not the core language.
#extension GL_OES_standard_derivatives : enable

precision highp float;

varying vec2 v_coords;
uniform vec2 size;
uniform float alpha;
uniform vec4 u_camera; // fold radians, yaw, pitch, zoom

float gridLine(float value, float spacing, float width) {
    float distanceToLine = abs(fract(value / spacing + 0.5) - 0.5) * spacing;
    return 1.0 - smoothstep(width, width + max(fwidth(value), 0.001), distanceToLine);
}

void main() {
    float facetWidth = max(size.x, 1.0) * 0.80;
    float facetHeight = max(size.y, 1.0) * 0.80;
    float halfWidth = facetWidth * 0.5;
    float halfHeight = facetHeight * 0.5;
    float fold = clamp(u_camera.x, -0.558505, 0.558505);
    float yaw = u_camera.y;
    float pitch = u_camera.z;
    float zoom = max(u_camera.w, 0.001);
    float extent = max(size.x, size.y);
    float focalLength = extent * 1.35;
    float cameraDistance = extent * 2.5;

    // Match CameraProjection::unproject_point_on_plane exactly. World Y is
    // vertical; the workspace itself lies in the horizontal X-Z desk plane.
    vec2 screen = vec2(gl_FragCoord.x, size.y - gl_FragCoord.y);
    vec2 rayScreen = (screen - size * 0.5) / (focalLength * zoom);
    float rayX = rayScreen.x;
    float rayY = -rayScreen.y;
    float sinYaw = sin(yaw);
    float cosYaw = cos(yaw);
    float sinPitch = sin(pitch);
    float cosPitch = cos(pitch);
    float yawDepth = -rayY * sinPitch - cosPitch;
    vec3 rayDirection = vec3(
        rayX * cosYaw + yawDepth * sinYaw,
        rayY * cosPitch - sinPitch,
        -rayX * sinYaw + yawDepth * cosYaw
    );
    vec3 cameraOrigin = vec3(
        cameraDistance * cosPitch * sinYaw,
        cameraDistance * sinPitch,
        cameraDistance * cosPitch * cosYaw
    );

    // Intersect each folded desk facet independently. Adjacent panels
    // hinge about their shared depth axis, so their planes differ in height
    // and pitch while their V axes remain aligned across workspace rows.
    float nearestDistance = 1.0e20;
    vec2 facetLocal = vec2(0.0);
    float selectedFacet = 0.0;
    bool hit = false;
    for (int candidate = -4; candidate <= 4; candidate++) {
        float facetIndex = float(candidate);
        float steps = abs(facetIndex);
        float direction = facetIndex < 0.0 ? -1.0 : 1.0;
        float angle = fold * direction;
        float pairs = floor(steps * 0.5);
        float remainder = mod(steps, 2.0);
        float cosine = cos(angle);
        float sine = sin(angle);
        float originX;
        float originY;
        if (direction > 0.0) {
            originX = pairs * facetWidth * (1.0 + cosine) + remainder * facetWidth;
            originY = pairs * facetWidth * sine;
        } else {
            originX = -(pairs * facetWidth * (1.0 + cosine) + remainder * facetWidth * cosine);
            originY = -(pairs + remainder) * facetWidth * sine;
        }
        float orientation = remainder > 0.5 ? angle : 0.0;
        vec3 axisU = vec3(cos(orientation), sin(orientation), 0.0);
        vec3 axisV = vec3(0.0, 0.0, -1.0);
        vec3 normal = vec3(-sin(orientation), cos(orientation), 0.0);
        vec3 facetOrigin = vec3(originX, originY, 0.0);
        float denominator = dot(rayDirection, normal);
        if (abs(denominator) > 0.000001) {
            float distanceAlongRay = dot(facetOrigin - cameraOrigin, normal) / denominator;
            if (distanceAlongRay > 0.0 && distanceAlongRay < nearestDistance) {
                vec3 intersection = cameraOrigin + rayDirection * distanceAlongRay;
                vec3 relative = intersection - facetOrigin;
                float localX = dot(relative, axisU);
                float localDepth = dot(relative, axisV);
                if (localX >= -halfWidth - 0.01 && localX <= halfWidth + 0.01) {
                    float row = floor(localDepth / facetHeight + 0.5);
                    float localY = localDepth - row * facetHeight + halfHeight;
                    nearestDistance = distanceAlongRay;
                    facetLocal = vec2(localX + halfWidth, localY);
                    selectedFacet = facetIndex;
                    hit = true;
                }
            }
        }
    }

    if (!hit) {
        vec3 fallback = mix(vec3(0.006, 0.012, 0.025), vec3(0.012, 0.030, 0.045),
                            smoothstep(0.0, size.y, gl_FragCoord.y));
        gl_FragColor = vec4(fallback, 1.0) * alpha;
        return;
    }

    vec2 local = facetLocal;
    float fine = max(
        gridLine(local.x, facetWidth * 0.25, 1.0),
        gridLine(local.y, facetHeight * 0.25, 1.0)
    );
    float edgeDistance = min(local.x, facetWidth - local.x);
    float verticalCrease = 1.0 - smoothstep(1.0, 2.8, edgeDistance);
    float horizontalCrease = 1.0 - smoothstep(1.0, 2.8, min(local.y, facetHeight - local.y));
    float crease = max(verticalCrease, horizontalCrease);
    float facetLight = mix(0.94, 1.0, mod(abs(selectedFacet), 2.0));
    float horizon = clamp(gl_FragCoord.y / max(size.y, 1.0), 0.0, 1.0);
    vec3 base = mix(vec3(0.009, 0.020, 0.036), vec3(0.018, 0.045, 0.060),
                    smoothstep(0.05, 0.95, horizon));
    vec3 color = base + vec3(0.020, 0.060, 0.074) * fine * 0.42;
    color += vec3(0.060, 0.16, 0.18) * crease * 0.72;
    color *= facetLight;
    gl_FragColor = vec4(color, 1.0) * alpha;
}
