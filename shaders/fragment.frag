#version 450

layout(location = 0) out vec4 fragColor;

void main() {
    float z = gl_FragCoord.z;
    if (z < 0)
        fragColor = vec4(0, 1, 1, 1);
    else if (z > 1)
        fragColor = vec4(1, 0, 1, 0);
    else
        fragColor = vec4(1, 1 - z, 1 - z, 1);
}
