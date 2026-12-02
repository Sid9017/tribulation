in vec3 vertexPosition;
in vec3 vertexNormal;
in vec2 vertexTexCoord;
in vec4 vertexColor;

uniform mat4 mvp;
uniform vec3 eye;

out vec2 uv;
out vec4 tint;
out float mist;
out vec3 normal;

void main() {
    uv = vertexTexCoord;
    tint = vertexColor;
    normal = vertexNormal;
    float belowPath = 1.0 - smoothstep(-11.0, -1.0, vertexPosition.y);
    float distanceFog = smoothstep(13.0, 43.0, distance(eye.xz, vertexPosition.xz));
    mist = min(0.91, belowPath * 0.73 + distanceFog * 0.37);
    gl_Position = mvp * vec4(vertexPosition, 1.0);
}
