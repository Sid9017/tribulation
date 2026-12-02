in vec2 uv;
in vec4 tint;
in vec2 ground;
in vec2 lanternLight;

uniform sampler2D texture0;
uniform vec3 eye;
uniform vec4 colDiffuse;

out vec4 finalColor;

void main() {
    vec3 stone = texture(texture0, uv).rgb;
    float slate = dot(stone, vec3(0.26, 0.57, 0.17));
    float slab = smoothstep(0.17, 0.43, slate);
    vec2 grain = vec2(dFdx(slate), dFdy(slate));
    float chip = clamp(dot(grain, vec2(-2.8, 4.0)), -0.3, 0.4);
    float damp = smoothstep(-0.12, 0.48,
        sin(ground.x * 0.61 + ground.y * 0.89) * cos(ground.y * 0.57 - ground.x * 0.72)
        + 0.31 * sin(ground.x * 2.4 + ground.y * 2.9));
    float polish = damp * slab;
    vec3 viewDir = normalize(vec3(eye.x - ground.x, eye.y, eye.z - ground.y));
    float fresnel = 1.0 - viewDir.y;
    fresnel *= fresnel;
    float grainMask = clamp(0.43 + 0.75 * slab + chip, 0.18, 1.3);
    float ripple = 0.76 + 0.24 * sin(ground.x * 12.0 + ground.y * 17.0 + slate * 9.0);
    vec3 base = stone * mix(vec3(0.96, 0.97, 0.99), vec3(0.67, 0.74, 0.80), damp);
    base *= 1.0 + chip * 0.50;
    vec3 sky = vec3(0.13, 0.19, 0.24) * polish * (0.32 + fresnel * 1.7) * grainMask;
    vec3 amber = vec3(1.0, 0.55, 0.25) * lanternLight.x * (0.05 + 0.20 * slab);
    vec3 glint = vec3(1.0, 0.71, 0.40) * lanternLight.y * slab * (0.26 + 0.48 * damp);
    finalColor = vec4(base * tint.rgb * colDiffuse.rgb + sky + (amber + glint * ripple) * grainMask, 1.0);
}
