#version 330
// Something held close to the eye, by itself, with a lamp beside the eye.
in vec4 light;
in vec3 place;

uniform float height; // of the small picture, in pixels
uniform vec4 within;  // left, top, right and bottom of what it is seen in, in those pixels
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
    color = vec4(pow(light.rgb, vec3(0.85)) * bright * 1.25, 1.0);
}
