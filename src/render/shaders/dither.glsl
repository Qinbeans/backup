// The colours of an old computer: only a few of them, dithered.
const float DITHER[16] = float[16](
     0.0,  8.0,  2.0, 10.0,
    12.0,  4.0, 14.0,  6.0,
     3.0, 11.0,  1.0,  9.0,
    15.0,  7.0, 13.0,  5.0
);
const float STEPS = 7.0; // of brightness, between black and full

// A colour with this much of the screen's own green in place of it.
vec3 glowing(vec3 bright, float green) {
    float grey = dot(bright, vec3(0.3, 0.59, 0.11));
    return mix(bright, grey * vec3(0.55, 1.1, 0.65), green);
}

vec3 dithered(vec3 full, ivec2 at) {
    float threshold = (DITHER[(at.y & 3) * 4 + (at.x & 3)] + 0.5) / 16.0;
    // Only in brightness, or grey metal would sparkle in all colours.
    float level = max(dot(full, vec3(0.3, 0.59, 0.11)), 0.001);
    float stepped = floor(clamp(level, 0.0, 1.0) * STEPS + 0.25 + threshold * 0.5) / STEPS;
    return max(full, 0.0) / level * stepped;
}
