#version 450

layout(location = 0) in vec3 position;
layout(location = 1) in vec3 normal;
layout(location = 2) in vec3 model_position;
layout(location = 3) in vec3 model_scale;

layout(location = 0) out vec3 out_normal;

layout(set = 1, binding = 0) uniform Camera {
    mat4 view;
} camera;

void main() {
    mat4 model = mat4(
            vec4(model_scale.x, 0.0, 0.0, 0.0),
            vec4(0.0, model_scale.y, 0.0, 0.0),
            vec4(0.0, 0.0, model_scale.z, 0.0),
            vec4(model_position.x, model_position.y, model_position.z, 1.0)
        );
    vec4 pos = vec4(position, 1.0);
    pos = camera.view * model * pos;
    out_normal = normalize(mat3(model) * normal);
    gl_Position = pos;
}
