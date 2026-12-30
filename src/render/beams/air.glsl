// The air that beams are seen in: how thick it is, and the dust that drifts in it.
uniform vec3 eye;    // where it is seen from, in metres
uniform vec3 color;  // of the light
uniform vec3 beside; // the same where it is seen beside a tube of goggles, by the eye alone
uniform float bare;  // 1 if there is such a place
uniform float time;  // in seconds
uniform vec2 fogRange;
uniform float thick; // from 0, clear, to 1

const int MOST = 8;
uniform int places;    // how many there are where it is different
uniform vec4 low[MOST];  // their lowest corners, and how thick it is there
uniform vec3 high[MOST];

const vec3 DRIFT = vec3(0.10, -0.03, 0.06); // in metres a second

const float DITHER[16] = float[16](
     0.0,  8.0,  2.0, 10.0,
    12.0,  4.0, 14.0,  6.0,
     3.0, 11.0,  1.0,  9.0,
    15.0,  7.0, 13.0,  5.0
);

// Its colour here, which is black if it is not seen at all.
vec3 seenHere() {
    return bare > 0.0 && !inTubes() ? beside : color;
}

// Between 0 and 1, in a pattern over the small picture.
float dither() {
    ivec2 at = ivec2(gl_FragCoord.xy) & 3;
    return (DITHER[at.y * 4 + at.x] + 0.5) / 16.0;
}

// It changes over a metre around the edges of a place.
float thickAt(vec3 at) {
    float much = thick;
    for (int i = 0; i < places; i++) {
        vec3 inside = min(at - low[i].xyz, high[i] - at);
        float edge = min(inside.x, min(inside.y, inside.z));
        much = mix(much, low[i].w, clamp(edge + 1.0, 0.0, 1.0));
    }
    return much;
}

float random(vec3 cell) {
    cell = fract(cell * 0.1031);
    cell += dot(cell, cell.zyx + 31.32);
    return fract((cell.x + cell.y) * cell.z);
}

// Clouds of dust, from 0 to 1, as wide as this in metres.
float dust(vec3 at, float wide) {
    at = (at - DRIFT * time) / wide;
    vec3 cell = floor(at);
    vec3 part = at - cell;
    part = part * part * (3.0 - 2.0 * part);
    vec4 near, far;
    for (int i = 0; i < 4; i++) {
        vec3 corner = cell + vec3(i & 1, i >> 1, 0);
        near[i] = random(corner);
        far[i] = random(corner + vec3(0.0, 0.0, 1.0));
    }
    vec4 flat4 = mix(near, far, part.z);
    vec2 line = mix(flat4.xz, flat4.yw, part.x);
    return mix(line.x, line.y, part.y);
}

// How much is left of it so far from the eye.
float seen(float depth) {
    return 1.0 - clamp((depth - fogRange.x) / (fogRange.y - fogRange.x), 0.0, 1.0);
}
