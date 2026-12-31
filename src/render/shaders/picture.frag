// A picture on an old computer: few colours, dithered, and drawn from the top down.
in vec4 light;

uniform float height; // of the small picture, in pixels
uniform float drawn;  // how far down it has been drawn, in those pixels
uniform float green;  // how much is left of the screen's own colour, from 0 to 1
uniform float noise;  // from 0, clean, to 1, a very bad camera
// The corners of a window, in those pixels. Above and below it nothing is drawn. Without one they are 0.
uniform vec2 windowFrom;
uniform vec2 windowTo;

out vec4 color;

float random(vec2 at) {
    return fract(sin(dot(at, vec2(12.9898, 78.233))) * 43758.5453);
}

void main() {
    ivec2 at = ivec2(gl_FragCoord.x, height - gl_FragCoord.y);
    if (float(at.y) > drawn) {
        discard;
    }
    bool beside = at.x < windowFrom.x || at.x >= windowTo.x;
    if (!beside && (at.y < windowFrom.y || at.y >= windowTo.y)) {
        discard;
    }
    // Dark guns on a dark screen would be holes in it.
    vec3 bright = pow(light.rgb, vec3(0.8)) * mix(2.1, 1.15, noise);
    vec3 full = glowing(bright, green);
    // Frozen, so it does not depend on the time.
    full += (random(vec2(at)) - 0.5) * 0.5 * noise;
    full *= 1.0 - 0.6 * noise * step(0.8, random(vec2(float(at.y / 2), 3.0)));
    vec3 shown = dithered(full, at);
    // What is too bright gets no other colour by it: skin would turn yellow.
    color = vec4(shown / max(max(shown.r, shown.g), max(shown.b, 1.0)), 1.0);
}
