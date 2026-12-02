in vec2 uv;
in vec4 tint;
in vec2 light;

uniform vec4 colDiffuse;

out vec4 finalColor;

void main() {
    float seam = 0.94 + 0.06 * cos(uv.y * 40.0 + uv.x * 22.0);
    vec3 cloth = tint.rgb * colDiffuse.rgb * light.x * seam;
    finalColor = vec4(cloth + vec3(0.085, 0.11, 0.13) * light.y, tint.a * colDiffuse.a);
}
