in vec2 uv;
in vec4 tint;
in float mist;

uniform sampler2D texture0;
uniform vec4 colDiffuse;

out vec4 finalColor;

void main() {
    vec4 surface = texture(texture0, uv) * tint * colDiffuse;
    finalColor = vec4(mix(surface.rgb, vec3(0.26, 0.32, 0.35), mist), surface.a);
}
