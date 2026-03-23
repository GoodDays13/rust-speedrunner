#version 450

layout(location = 0) in vec3 normal;

layout(location = 0) out vec4 fragColor;

layout(set = 3, binding = 0) uniform Lighting {
    vec3 sun;
} sun;

void main() {
    float brightness = -dot(normal, sun.sun) * 0.5 + 0.5;
    fragColor = vec4(brightness, brightness, brightness, 1);
}
