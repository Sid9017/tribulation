in vec3 vertexPosition;
in vec3 vertexNormal;
in vec2 vertexTexCoord;
in vec4 vertexColor;

uniform mat4 mvp;
uniform mat4 matModel;
uniform vec3 eye;
uniform float time;
uniform float motion;
uniform float phase;

out vec2 uv;
out vec4 tint;
out vec2 light;
out vec3 localPosition;

void main() {
    vec3 position = vertexPosition;
    float hem = 1.0 - smoothstep(0.18, 1.12, position.y);
    position.x += sin(position.z * 7.0 + position.y * 2.2 + phase + time * 1.2) * hem * (0.008 + motion * 0.026);
    position.z += cos(position.x * 8.0 + phase * 0.7 + time * 1.6) * hem * (0.007 + motion * 0.019);
    vec3 normal = normalize(mat3(matModel) * vertexNormal);
    vec3 at = (matModel * vec4(position, 1.0)).xyz;
    vec3 viewDir = normalize(eye - at);
    float key = max(0.0, dot(normal, vec3(-0.52, 0.75, 0.40)));
    float rim = 1.0 - max(0.0, dot(normal, viewDir));
    uv = vertexTexCoord;
    tint = vertexColor;
    light = vec2(0.55 + key * 0.55, rim * rim * (0.20 + key));
    localPosition = vertexPosition;
    gl_Position = mvp * vec4(position, 1.0);
}
