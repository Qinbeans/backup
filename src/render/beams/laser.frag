in vec3 place;
in float depth;

out vec4 painted;

uniform float clear; // how bright it is at least, before the fog takes some

const float STEPS = 5.0; // of brightness, between nothing and full

void main() {
    // Large clouds, and grains in them.
    float grains = dust(place, 0.4) * dust(place, 0.07);
    float bright = (0.02 + thickAt(place)) * (0.15 + 2.6 * grains) * seen(depth);
    bright = max(bright, clear * seen(depth));
    float stepped = floor(min(bright, 1.0) * STEPS + dither()) / STEPS;
    if (stepped <= 0.0) discard;
    vec3 light = seenHere();
    if (light == vec3(0.0)) discard;
    painted = vec4(light, stepped);
}
