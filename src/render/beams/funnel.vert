// Slices of all that is seen, each at its own distance from the eye. The furthest comes first,
// and whatever is nearer than a slice hides it.
in vec3 vertexPosition; // where in the picture, from -1 to 1, and which slice

uniform mat4 mvp;
uniform vec3 eye;
uniform vec3 right; // from the middle of the picture to its edges, a metre away
uniform vec3 up;
uniform vec3 ahead;
uniform vec2 slices; // how far away the nearest is, and how many times that the next

out vec3 place; // in the world, in metres
out float depth;
flat out float slice;

void main() {
    depth = slices.x * pow(slices.y, vertexPosition.z);
    place = eye + (ahead + right * vertexPosition.x + up * vertexPosition.y) * depth;
    gl_Position = mvp * vec4(place, 1.0);
    slice = vertexPosition.z;
}
