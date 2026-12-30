#version 330
// What is flat already: its corners are where they are on the screen, from -1 to 1.
in vec3 vertexPosition;
in vec4 vertexColor;

out vec4 paint;

void main() {
    gl_Position = vec4(vertexPosition, 1.0);
    paint = vertexColor;
}
