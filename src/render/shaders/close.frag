// Something held close to the eye, by itself, with a lamp beside the eye.
in vec4 light;
in vec3 place;

uniform float height; // of the small picture, in pixels
uniform vec4 within;  // left, top, right and bottom of what it is seen in, in those pixels
uniform float glass;  // how much of an old computer's green is on it; 0 is without one
uniform vec3 lamp;    // the way to the lamp

out vec4 color;

void main() {
    vec2 at = vec2(gl_FragCoord.x, height - gl_FragCoord.y);
    if (any(lessThan(at, within.xy)) || any(greaterThan(at, within.zw))) {
        discard;
    }
    vec3 side = normalize(cross(dFdx(place), dFdy(place)));
    float bright = 0.65 + 0.85 * max(dot(side, normalize(lamp)), 0.0);
    // Dark guns would be holes in a dark panel.
    vec3 full = pow(light.rgb, vec3(0.85)) * bright * 1.25;
    if (glass > 0.0) {
        // Any brighter, and light skin would lose its colour.
        full = dithered(glowing(full * 0.92, glass), ivec2(at));
    }
    color = vec4(full, 1.0);
}
