// A ribbon from one place to another that always faces the eye.
in vec3 vertexPosition; // how far along it, and on which side

uniform mat4 mvp;
uniform vec3 eye;
uniform vec3 start; // where it starts and ends, in metres
uniform vec3 end;
uniform float wide; // for each metre away

out vec3 place; // in the world, in metres
out float depth;

void main() {
    place = mix(start, end, vertexPosition.x);
    depth = (mvp * vec4(place, 1.0)).w;
    vec3 side = normalize(cross(end - start, start - eye));
    place += side * vertexPosition.y * wide * 0.5 * max(depth, 0.0);
    gl_Position = mvp * vec4(place, 1.0);
}
