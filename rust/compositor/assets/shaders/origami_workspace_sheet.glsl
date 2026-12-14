// fwidth() is supplied by this GLSL ES 1.00 extension, not the core language.
#extension GL_OES_standard_derivatives : enable

precision highp float;

varying vec2 v_coords;
uniform vec2 size;
uniform float alpha;
uniform vec4 u_workspace; // fold radians, camera yaw, camera pitch, camera zoom

float gridLine(float value, float spacing, float width) {
    float d = abs(fract(value / spacing + 0.5) - 0.5) * spacing;
    return 1.0 - smoothstep(width, width + max(fwidth(value), 0.001), d);
}

void main() {
    vec2 outputSize = max(size, vec2(1.0));
    float aspect = outputSize.x / outputSize.y;
    float facetWidth = 0.80 * outputSize.x;
    float facetHeight = 0.80 * outputSize.y;
    float halfWidth = facetWidth * 0.5;
    float halfHeight = facetHeight * 0.5;

    // Match CameraProjection::project_point and unproject_point_on_plane.
    // gl_FragCoord has a bottom-left origin; the compositor camera uses top-left.
    vec2 screen = vec2(gl_FragCoord.x, outputSize.y - gl_FragCoord.y);
    float focalLength = max(outputSize.x, outputSize.y) * 1.35;
    float cameraDistance = max(outputSize.x, outputSize.y) * 2.5;
    float cameraScale = focalLength * max(u_workspace.w, 0.001);
    float rayX = (screen.x - outputSize.x * 0.5) / cameraScale;
    float rayY = -(screen.y - outputSize.y * 0.5) / cameraScale;

    float sinYaw = sin(u_workspace.y);
    float cosYaw = cos(u_workspace.y);
    float sinPitch = sin(u_workspace.z);
    float cosPitch = cos(u_workspace.z);
    vec3 cameraOrigin = vec3(
        cameraDistance * cosPitch * sinYaw,
        cameraDistance * sinPitch,
        cameraDistance * cosPitch * cosYaw
    );
    float yawDepth = -rayY * sinPitch - cosPitch;
    vec3 rayDirection = vec3(
        rayX * cosYaw + yawDepth * sinYaw,
        rayY * cosPitch - sinPitch,
        -rayX * sinYaw + yawDepth * cosYaw
    );

    // Intersect the same finite-width, vertically unbounded facet planes used
    // by OrigamiWorkspace::facet_pose_at. The bounded search covers the visible
    // neighbourhood without a fragment-dependent loop or procedural projection.
    float nearestDistance = 1.0e20;
    float selectedX = 0.0;
    float selectedY = 0.0;
    float selectedAngle = 0.0;
    float selectedOrientation = 0.0;
    bool foundFacet = false;

    for (int facetIndex = -4; facetIndex <= 4; ++facetIndex) {
        int steps = abs(facetIndex);
        float direction = facetIndex < 0 ? -1.0 : 1.0;
        float pairs = float(steps / 2);
        float remainder = float(steps - (steps / 2) * 2);
        float angle = u_workspace.x * direction;
        float cosine = cos(angle);
        float sine = sin(angle);

        float originX;
        float originZ;
        if (direction > 0.0) {
            originX = pairs * facetWidth * (1.0 + cosine) + remainder * facetWidth;
            originZ = pairs * facetWidth * sine;
        } else {
            originX = -(pairs * facetWidth * (1.0 + cosine) + remainder * facetWidth * cosine);
            originZ = -(pairs + remainder) * facetWidth * sine;
        }

        float orientation = remainder > 0.5 ? angle : 0.0;
        vec3 axisU = vec3(cos(orientation), 0.0, sin(orientation));
        vec3 planeNormal = vec3(-sin(orientation), 0.0, cos(orientation));
        vec3 planeOrigin = vec3(originX, 0.0, originZ) - vec3(halfWidth, halfHeight, 0.0);
        float denominator = dot(rayDirection, planeNormal);
        if (abs(denominator) > 0.000001) {
            float distance = dot(planeOrigin - cameraOrigin, planeNormal) / denominator;
            if (distance > 0.0 && distance < nearestDistance) {
                vec3 intersection = cameraOrigin + rayDirection * distance;
                vec3 relative = intersection - planeOrigin;
                float localX = dot(relative, axisU);
                float localY = relative.y;
                if (localX >= -0.01 && localX <= facetWidth + 0.01) {
                    nearestDistance = distance;
                    selectedX = clamp(localX, 0.0, facetWidth);
                    selectedY = localY;
                    selectedAngle = angle;
                    selectedOrientation = orientation;
                    foundFacet = true;
                }
            }
        }
    }

    vec2 uv = screen / outputSize;
    vec3 base = mix(
        vec3(0.012, 0.025, 0.048),
        vec3(0.025, 0.064, 0.092),
        smoothstep(0.12, 0.95, uv.y)
    );
    vec3 color = base;

    if (foundFacet) {
        float fineX = gridLine(selectedX, facetWidth * 0.25, facetWidth * 0.0034);
        float fineY = gridLine(selectedY, facetHeight * 0.25, facetHeight * 0.0034);
        float creaseX = 1.0 - smoothstep(0.8, 2.4, min(selectedX, facetWidth - selectedX));
        float creaseY = gridLine(selectedY, facetHeight, 1.5);
        float fine = max(fineX, fineY);
        float crease = max(creaseX, creaseY);
        float facetLight = 1.0 - abs(selectedOrientation) * 0.20;

        color += vec3(0.025, 0.075, 0.092) * fine * 0.48;
        color += vec3(0.075, 0.20, 0.22) * crease * 0.68;
        color *= facetLight;
        color += vec3(0.025, 0.09, 0.10) * abs(selectedAngle) * 0.22;
    }

    gl_FragColor = vec4(color, 1.0) * alpha;
}
