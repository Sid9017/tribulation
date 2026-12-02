in vec2 uv;
in vec4 tint;
in vec2 light;
in vec3 localPosition;

uniform vec4 colDiffuse;

out vec4 finalColor;

void main() {
    float weave = 0.96 + 0.04 * sin(uv.y * 180.0) * cos(uv.x * 210.0);
    float seam = weave * (0.93 + 0.07 * cos(uv.y * 48.0 + uv.x * 27.0));
    vec3 cloth = tint.rgb * colDiffuse.rgb * light.x * seam;
    float occlusion = 0.78 + 0.22 * smoothstep(0.18, 1.65, localPosition.y);
    finalColor = vec4(cloth * occlusion + vec3(0.09, 0.14, 0.13) * light.y, tint.a * colDiffuse.a);
}
