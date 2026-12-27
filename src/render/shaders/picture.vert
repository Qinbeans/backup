#version 330
// Models shown as flat pictures: without perspective, and almost without depth, so that
// they can turn right in front of a screen.
in vec3 vertexPosition;
in vec4 vertexColor;

uniform mat4 mvp;
uniform float lean; // how much further things are higher, as if seen from above
uniform float zoom; // of the camera: how much of the height a metre takes, a metre away

out vec4 light;

void main() {
    vec4 middle = mvp * vec4(0.0, 0.0, 0.0, 1.0);
    vec4 at = mvp * vec4(vertexPosition, 1.0);
    at.y += lean * zoom * (at.w - middle.w);
    gl_Position = vec4(at.xy, mix(middle.z, at.z, 0.05), middle.w);
    light = vertexColor;
}
