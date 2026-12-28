#version 330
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

const float DITHER[16] = float[16](
     0.0,  8.0,  2.0, 10.0,
    12.0,  4.0, 14.0,  6.0,
     3.0, 11.0,  1.0,  9.0,
    15.0,  7.0, 13.0,  5.0
);
const float STEPS = 7.0; // of brightness, between black and full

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
    float grey = dot(bright, vec3(0.3, 0.59, 0.11));
    vec3 glow = grey * vec3(0.55, 1.1, 0.65);
    vec3 full = mix(bright, glow, green);
    // Frozen, so it does not depend on the time.
    full += (random(vec2(at)) - 0.5) * 0.5 * noise;
    full *= 1.0 - 0.6 * noise * step(0.8, random(vec2(float(at.y / 2), 3.0)));
    float threshold = (DITHER[(at.y & 3) * 4 + (at.x & 3)] + 0.5) / 16.0;
    // Only in brightness, or grey metal would sparkle in all colours.
    float level = max(dot(full, vec3(0.3, 0.59, 0.11)), 0.001);
    float stepped = floor(clamp(level, 0.0, 1.0) * STEPS + 0.25 + threshold * 0.5) / STEPS;
    color = vec4(max(full, 0.0) / level * stepped, 1.0);
}
