#version 330
// The sky: a dome around the eye, its stars, and the sun or the moon. See sky.rs, which makes them.
in vec3 vertexPosition;
in vec2 vertexTexCoord; // what a corner belongs to: 0 the dome, 1 a star, 2 the sun or the moon
in vec4 vertexColor;    // how bright a star is, or whether this is light or dark on the moon

uniform mat4 mvp;
uniform vec3 low;     // its colour at the horizon, which is that of the fog
uniform vec3 top;     // and straight up
uniform float stars;  // how much there is to see of them, from 0 to 1
uniform vec3 shines;  // the light of the sun or the moon
uniform vec3 towards; // the way to it, one long
uniform float isSun;

uniform vec3 eye;     // in metres

out vec3 color;
out vec3 place; // in the world, as if it were as far away as the dome

// Where the fog ends and where the sky has its own colour, as the sine of how high that is.
const vec2 HAZE = vec2(0.052, 0.669);

vec3 dome(vec3 way) {
    float part = smoothstep(HAZE.x, HAZE.y, way.y);
    float near = max(dot(towards, way), 0.0);
    float glow = pow(near, 24.0) * 0.18 + pow(near, 5.0) * 0.055;
    // Low in the sky it also colours the haze.
    float shown = mix(part, 1.0, isSun * 0.5 * smoothstep(0.0, HAZE.x, way.y));
    return mix(low, top, part) + shines * glow * shown;
}

void main() {
    vec3 at = vertexPosition;
    if (vertexTexCoord.x > 1.5) {
        // It was made straight ahead.
        vec3 side = normalize(cross(towards, vec3(0.0, 1.0, 0.0)));
        at = side * at.x + cross(side, towards) * at.y - towards * at.z;
    }
    gl_Position = mvp * vec4(at, 1.0);
    place = eye + at;
    color = dome(normalize(at));
    if (vertexTexCoord.x > 1.5) {
        float brightest = max(max(shines.r, shines.g), max(shines.b, 0.01));
        vec3 face = shines / brightest * mix(0.47, 0.36, isSun) + mix(0.43, 0.64, isSun);
        // The sun has no dark places.
        face -= 0.1 * (1.0 - vertexColor.r) * (1.0 - isSun);
        // It comes out of the haze.
        color = mix(color, min(face, vec3(1.0)), smoothstep(0.0, 0.15, towards.y));
    } else if (vertexTexCoord.x > 0.5) {
        color = min(color + vertexColor.r * stars, vec3(max(0.92, max(color.r, color.b))));
    }
}
