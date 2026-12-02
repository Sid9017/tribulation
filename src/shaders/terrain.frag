in vec2 uv;
in vec4 tint;
in float mist;
in vec3 normal;

uniform sampler2D texture0;
uniform vec4 colDiffuse;

out vec4 finalColor;

void main() {
    vec4 surface = texture(texture0, uv) * tint * colDiffuse;
    float key = max(dot(normalize(normal), normalize(vec3(-0.5, 0.8, 0.4))), 0.0);
    float luminance = dot(surface.rgb, vec3(0.25, 0.60, 0.15));
    vec3 shaded = mix(vec3(luminance), surface.rgb, 0.70) * (0.69 + key * 0.26);
    finalColor = vec4(mix(shaded, vec3(0.055, 0.077, 0.088), mist), surface.a);
}
