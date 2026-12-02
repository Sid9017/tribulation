in vec3 vertexPosition;
in vec3 vertexNormal;
in vec2 vertexTexCoord;
in vec4 vertexColor;

uniform mat4 mvp;
uniform mat4 matModel;
uniform vec3 eye;

out vec2 uv;
out vec4 tint;
out vec2 light;

void main() {
    vec3 normal = normalize(mat3(matModel) * vertexNormal);
    vec3 at = (matModel * vec4(vertexPosition, 1.0)).xyz;
    vec3 viewDir = normalize(eye - at);
    float key = max(0.0, dot(normal, vec3(-0.52, 0.75, 0.40)));
    float rim = 1.0 - max(0.0, dot(normal, viewDir));
    uv = vertexTexCoord;
    tint = vertexColor;
    light = vec2(0.77 + key * 0.42, rim * rim * key);
    gl_Position = mvp * vec4(vertexPosition, 1.0);
}
