//_DEFINES_

#if defined(EXTERNAL)
#extension GL_OES_EGL_image_external : require
#endif

// Projective coordinates are expressed in output pixels. mediump is not
// sufficiently precise for 1080p/4K quads and can visibly quantise the
// inverse homography near edges; desktop GLES implementations support highp.
precision highp float;

#if defined(EXTERNAL)
uniform samplerExternalOES tex;
#else
uniform sampler2D tex;
#endif

uniform mat3 tex_matrix;
uniform mat3 u_inverse_homography;
uniform vec2 u_destination_size;
uniform float alpha;
varying vec2 v_coords;

#if defined(DEBUG_FLAGS)
uniform float tint;
#endif

void main() {
    // Smithay's vertex shader supplies texture coordinates after its normal
    // crop, buffer transform and Y-inversion matrix. Invert that affine map
    // to recover the fragment's destination-local pixel coordinate.
    vec2 delta = v_coords - tex_matrix[2].xy;
    float a = tex_matrix[0][0];
    float b = tex_matrix[1][0];
    float c = tex_matrix[0][1];
    float d = tex_matrix[1][1];
    float determinant = a * d - b * c;
    if (abs(determinant) < 0.000001) {
        discard;
    }
    vec2 local_position = vec2(
        d * delta.x - b * delta.y,
        -c * delta.x + a * delta.y
    ) / determinant;

    // Map the axis-aligned render quad back through the inverse projective
    // transform. Fragments outside the original app rectangle are transparent.
    vec3 source = u_inverse_homography * vec3(local_position, 1.0);
    if (abs(source.z) < 0.000001) {
        discard;
    }
    vec2 uv = source.xy / source.z;
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) {
        discard;
    }

    vec2 texture_coordinates = (tex_matrix * vec3(uv * u_destination_size, 1.0)).xy;
    vec4 color = texture2D(tex, texture_coordinates);

#if defined(NO_ALPHA)
    color = vec4(color.rgb, 1.0) * alpha;
#else
    color = color * alpha;
#endif

#if defined(DEBUG_FLAGS)
    if (tint == 1.0) {
        color = vec4(0.0, 0.2, 0.0, 0.2) + color * 0.8;
    }
#endif

    gl_FragColor = color;
}
