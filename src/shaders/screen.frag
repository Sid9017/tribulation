in vec2 uv;
in vec4 tint;
uniform sampler2D texture0;
uniform vec4 colDiffuse;
uniform float time;
out vec4 finalColor;
void main() {
    vec3 color = texture(texture0, uv).rgb;
    vec2 position = (uv - 0.5) * 2.0;
    float radius = dot(position * vec2(0.84, 0.94), position * vec2(0.84, 0.94));
    float edge = smoothstep(0.27, 1.52, radius);
    float corners = smoothstep(0.14, 0.73, abs(position.x * position.y));
    float shadow = clamp(1.0 - edge * 0.46 - corners * 0.22, 0.30, 1.0);
    float luminance = dot(color, vec3(0.25, 0.62, 0.13));
    color = mix(vec3(luminance), color, 0.86) * vec3(0.97, 1.01, 1.04);
    color = color * shadow;
    float grain = fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233)) + floor(time * 9.0)) * 43758.5453);
    finalColor = vec4(max(color + (grain - 0.5) * 0.003, 0.0), 1.0) * tint * colDiffuse;
}
