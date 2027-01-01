// What everything is seen with: the eye alone, night vision, or a scope or goggles that show how warm things are.
uniform float gain;    // how many times brighter night vision makes it; 0 is without it
uniform vec3 phosphor; // the colour of its picture
uniform float thermal; // 1 if it is warmth that is seen
uniform float outlines; // 1 if only the edges of what is seen are left later
uniform float grain;   // another number for each picture
uniform float noisy;   // how much noise there is, 1 is usual
uniform float bare;    // 1 if what is beside the tubes is seen with the eye alone

const float NOISE = 0.13;  // of night vision, where there is hardly any light
const float FAINT = 0.05;  // and of warmth
const float AMBIENT = 0.32; // how warm whatever is not alive looks
const float AIR = 0.09;     // and what is too far away

float speck() {
    // As coarse as it would be in a picture of 240 lines, however fine this one is.
    vec2 at = floor(gl_FragCoord.xy / max(floor(pixels.y / 240.0), 1.0)) + vec2(grain * 61.7, grain * 113.3);
    return fract(sin(dot(at, vec2(12.9898, 78.233))) * 43758.5453) - 0.5;
}

float grey(vec3 light) {
    return dot(light, vec3(0.3, 0.59, 0.11));
}

// The picture of night vision for so much light. What is bright is all the same.
vec3 amplified(vec3 light) {
    if (bare > 0.0 && !inTubes()) return light;
    float much = 1.0 - exp(-1.3 * grey(light) * gain);
    much += speck() * NOISE * noisy * (1.0 - much);
    return phosphor * clamp(much, 0.02, 1.0);
}

// Whether it is warmth that is seen here.
bool seesWarmth() {
    return thermal > 0.0 && (bare <= 0.0 || inTubes());
}

// The picture of night vision with a mark on what is warm, from 0 to 1: more blue than red. The edges of that are
// found in screen.frag.
vec3 marked(vec3 seen, float much) {
    if (outlines <= 0.0 || much <= 0.0 || bare > 0.0 && !inTubes()) return seen;
    return vec3(seen.r * (1.0 - 0.5 * much), seen.g, mix(seen.b, 1.0, much));
}

// The same for metal that glows, from 0 to 1: red and blue without green, which nothing else has. It is filled.
vec3 glowingHot(vec3 seen, float much) {
    if (outlines <= 0.0 || much <= 0.0 || bare > 0.0 && !inTubes()) return seen;
    return mix(seen, vec3(1.0, 0.0, 1.0), much);
}

vec3 warm(float much) {
    return vec3(clamp(much + speck() * FAINT, 0.0, 1.0));
}
