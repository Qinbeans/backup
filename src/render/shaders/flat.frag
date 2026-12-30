#version 330
in vec4 paint;

out vec4 color;

void main() {
    color = vec4(paint.rgb, 1.0);
}
