// The round pictures of goggles or of a scope, beside each other. Places are in halves of the picture's
// height from its middle.
uniform vec4 tubes;   // how far to the right the middle of each is; fewer than four are at the same places
uniform float round1; // how large each is
uniform float raised; // how far above the middle they are
uniform vec2 pixels;  // how large the picture is that is drawn

// How far something is from the middle of the nearest one, as a part of how large they are.
float outwards(vec2 here) {
    vec4 across = tubes - here.x;
    float high = here.y - raised;
    vec4 away = sqrt(across * across + high * high);
    return min(min(away.x, away.y), min(away.z, away.w)) / round1;
}

// Whether this pixel of the world is in one of them.
bool inTubes() {
    return outwards((gl_FragCoord.xy * 2.0 - pixels) / pixels.y) < 1.0;
}
