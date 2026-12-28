#version 330
// Something held close to the eye, by itself.
in vec3 vertexPosition;
in vec4 vertexColor;

uniform mat4 mvp;
uniform mat4 matModel;

out vec4 light;
out vec3 place; // in metres

void main() {
    gl_Position = mvp * vec4(vertexPosition, 1.0);
    light = vertexColor;
    place = (matModel * vec4(vertexPosition, 1.0)).xyz;
}
