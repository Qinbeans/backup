#version 330
// Something held close to the eye, by itself.
in vec3 vertexPosition;
in vec4 vertexColor;

uniform mat4 mvp;

out vec4 light;
out vec3 place; // on the model, in metres; it is never turned, the eye goes round it

void main() {
    gl_Position = mvp * vec4(vertexPosition, 1.0);
    light = vertexColor;
    place = vertexPosition;
}
