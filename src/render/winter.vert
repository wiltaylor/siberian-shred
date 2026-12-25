#version 100
attribute vec3 position;
attribute vec4 color0;
uniform mat4 Model;
uniform mat4 Projection;
uniform vec4 Fog;
uniform vec4 Light;
varying lowp vec4 color;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    vec4 base = color0 / 255.0;
    float depth = max(0.0, gl_Position.w - 6.0) * Fog.w;
    // Vermilion paint and amber lights remain bright at dusk.
    float warm = smoothstep(.05, .45, base.r - base.b);
    vec3 illumination = mix(Light.rgb, vec3(1.0), warm);
    vec3 lit = base.rgb * illumination + Light.w * vec3(.04, .13, .28);
    float haze = min(1.0, depth * (0.52 + 0.52 * depth));
    color = vec4(mix(lit, Fog.rgb, haze), base.a);
}
