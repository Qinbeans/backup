#version 330
in vec3 color;

out vec4 painted;

void main() {
    painted = vec4(min(color, vec3(1.0)), 1.0);
}
