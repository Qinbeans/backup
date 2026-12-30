// The clouds that lie on a mountain. Their numbers come from the rules, in `level/clouds.rs`, which
// reckons in the same way, so that whoever is hidden here is hidden from enemies too.
uniform vec3 eye;        // in metres
uniform vec4 clouds;     // how high their middle is, how far each of the waves is, and 1 if there are any
uniform vec3 cloudColor;

float wave(float at) {
    float part = abs(fract(at) * 2.0 - 1.0);
    return part * part * (3.0 - 2.0 * part) * 2.0 - 1.0;
}

float waves(vec3 at) {
    return (wave(dot(at.xz, ALONG_ONE) + clouds.y) + wave(dot(at.xz, ALONG_TWO) + clouds.z)) * 0.5;
}

// How high their bottom and their top are.
vec2 ends(vec3 at) {
    return clouds.x + vec2(-HALF, HALF) + waves(at) * vec2(BOTTOM, TOP);
}

// Under them there is less light, and it is bluer.
vec3 shaded() {
    if (clouds.w == 0.0) return vec3(1.0);
    vec2 here = ends(place);
    return mix(vec3(0.72, 0.76, 0.82), vec3(1.0), clamp((place.y - here.x) / (here.y - here.x), 0.0, 1.0));
}

// How much of something they hide, and which part of the way to it is before them.
float hidden(out float enters) {
    enters = 0.0;
    if (clouds.w == 0.0) return 0.0;
    vec3 way = place - eye;
    float away = length(way);
    vec2 near = ends(eye), there = ends(place);
    // How far each end of the way is below the top and above the bottom.
    vec2 from = vec2(near.y - eye.y, eye.y - near.x);
    vec2 to = vec2(there.y - place.y, place.y - there.x);
    float leaves = 1.0;
    for (int i = 0; i < 2; i++) {
        if (from[i] <= 0.0 && to[i] <= 0.0) return 0.0;
        if (from[i] < 0.0) enters = max(enters, from[i] / (from[i] - to[i]));
        else if (to[i] < 0.0) leaves = min(leaves, from[i] / (from[i] - to[i]));
    }
    float open = 1.0 - clamp((leaves - enters) * away / HIDES, 0.0, 1.0);
    return 1.0 - open * open;
}

// The same alone. Drops of water also hide how warm something is.
float hiddenByClouds() {
    float enters;
    return hidden(enters);
}

// The colour that something has behind them. What shines by itself gets through a little.
vec3 behindClouds(vec3 lit, vec3 far, vec2 fog, float shines) {
    float enters;
    float hides = hidden(enters) * (1.0 - 0.35 * shines);
    if (hides <= 0.0) return lit;
    vec3 way = place - eye;
    float away = length(way);
    vec2 near = ends(eye);
    // Seen from outside they are a landscape of their own.
    vec3 at = eye + way * enters;
    float swells = waves(at) * 0.6 + wave(at.x * 0.037 + at.z * 0.021 + clouds.y) * wave(at.z * 0.043 - at.x * 0.017 + clouds.z) * 0.6;
    float outside = clamp(enters * away / 12.0, 0.0, 1.0);
    // Bright from above and dull from below.
    float above = clamp((eye.y - near.x) / (near.y - near.x), 0.0, 1.0);
    vec3 own = cloudColor * mix(0.74, 1.0, above) * (1.0 + 0.09 * swells * outside);
    own = mix(own, far, clamp((enters * away - fog.x) / (fog.y - fog.x), 0.0, 1.0));
    return mix(lit, own, hides);
}
