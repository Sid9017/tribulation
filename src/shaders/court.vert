in vec3 vertexPosition;
in vec2 vertexTexCoord;
in vec4 vertexColor;

uniform mat4 mvp;
uniform vec3 eye;
uniform vec2 lanterns[5];

out vec2 uv;
out vec4 tint;
out vec2 ground;
out vec2 lanternLight;

vec2 lampReflection(vec2 lamp, vec2 p) {
    // Project the lamp's virtual image below the floor towards the eye.
    vec2 sight = eye.xz - lamp;
    vec2 center = lamp + sight * (1.2 / (eye.y + 1.2));
    vec2 along = normalize(sight + vec2(0.0001));
    vec2 offset = p - center;
    vec2 local = vec2(dot(offset, along), dot(offset, vec2(-along.y, along.x)));
    vec2 wide = local * vec2(0.38, 1.52);
    vec2 narrow = (local - vec2(0.28, 0.0)) * vec2(0.63, 2.85);
    float halo = max(0.0, 1.0 - dot(wide, wide));
    float core = max(0.0, 1.0 - dot(narrow, narrow));
    return vec2(halo * halo, core * core);
}

void main() {
    uv = vertexTexCoord;
    tint = vertexColor;
    ground = vertexPosition.xz;
    lanternLight = vec2(0.0);
    for (int i = 0; i < 5; ++i) {
        lanternLight += lampReflection(lanterns[i], ground);
    }
    gl_Position = mvp * vec4(vertexPosition, 1.0);
}
