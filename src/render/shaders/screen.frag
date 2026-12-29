#version 330
// The small picture over the finer one of the world, both brought down to 15-bit colour with the
// PS1's own dither pattern.
in vec2 fragTexCoord;

uniform sampler2D texture0;
uniform sampler2D fine;
uniform float fineDrawn; // 1 if there is a world in this frame

// The light in a sight. Places are in halves of the picture's height, from its middle to the right and up.
uniform float strength; // 0 is none
uniform vec2 at;
uniform vec2 glass;     // its middle
uniform vec2 halfGlass; // half of its size
uniform vec3 light;
uniform float minute;   // how large a minute of angle is
uniform float enlarged; // how many times something before the eye enlarges all of the light
uniform float dotWide;  // in minutes
uniform float ringWide; // the same, and 0 is none
uniform float lines;    // 1 if the ring has them on its sides
uniform float triangle; // 1 if it has one at its bottom
uniform float etched;   // 1 for black lines from the ring outwards

out vec4 color;

const int DITHER[16] = int[16](
    -4,  0, -3,  1,
     2, -2,  3, -1,
    -3,  1, -4,  0,
     3, -1,  2, -2
);

// How much of a pixel is within something, if its edge is this far away.
float within(float far, float pixel) {
    return clamp(far / pixel + 0.5, 0.0, 1.0);
}

float lit(vec2 size) {
    vec2 here = (fragTexCoord * 2.0 - 1.0) * vec2(size.x / size.y, 1.0);
    float pixel = 2.0 * max(abs(dFdy(fragTexCoord.y)), 1e-5); // of the window
    vec2 from = here - at;
    float away = length(from);
    // However fine a light is, the eye still sees it.
    float dot = length(vec2(dotWide * 0.5 * minute, max(0.9 * pixel, 0.0014) * enlarged));
    float much = max(within(dot - away, pixel), 0.3 * exp(-pow(away / (dot + pixel), 2.0)));
    if (ringWide > 0.0) {
        float ring = ringWide * 0.5 * minute;
        float thin = length(vec2(0.6 * minute, 0.45 * pixel * enlarged));
        much = max(much, within(thin - abs(away - ring), pixel));
        vec2 side = vec2(max(abs(from.x), abs(from.y)), min(abs(from.x), abs(from.y)));
        float line = min(thin - side.y, min(side.x - ring, ring + 9.0 * minute - side.x));
        much = max(much, lines * within(line, pixel));
        float up = from.y + ring; // from the bottom of the ring, and 12 minutes to its tip
        float slope = (12.0 * minute - up) * 0.5 - abs(from.x);
        much = max(much, triangle * within(min(slope * 0.9, up), pixel));
    }
    vec2 edge = halfGlass - abs(here - glass);
    return much * step(0.0, min(edge.x, edge.y)) * strength;
}

// The lines in the glass of a scope: thin near the ring, and thick further out.
float black(vec2 size) {
    vec2 here = (fragTexCoord * 2.0 - 1.0) * vec2(size.x / size.y, 1.0);
    float pixel = 2.0 * max(abs(dFdy(fragTexCoord.y)), 1e-5);
    vec2 from = here - at;
    float ring = (ringWide * 0.5 + 2.0) * minute;
    // To the sides and down, but not up.
    float along = abs(from.x) > abs(from.y) ? abs(from.x) : -from.y;
    float beside = min(abs(from.x), abs(from.y));
    float thick = along > ring * 4.0 ? 2.5 * minute : 0.5 * minute;
    float much = within(max(thick, 0.7 * pixel) - beside, pixel) * within(along - ring, pixel);
    return much * step(length(here - glass), halfGlass.x) * etched * min(strength * 4.0, 1.0);
}

ivec2 pixel(ivec2 size) {
    return clamp(ivec2(fragTexCoord * vec2(size)), ivec2(0), size - 1);
}

void main() {
    ivec2 size = textureSize(texture0, 0);
    // By the pixels of the pictures and not the window's, or the pattern is too fine.
    ivec2 at = pixel(size);
    vec4 near = texelFetch(texture0, at, 0);
    if (fineDrawn > 0.5 && near.a < 1.0) {
        // Its colours are multiplied by its alpha already.
        at = pixel(textureSize(fine, 0));
        near.rgb += texelFetch(fine, at, 0).rgb * (1.0 - near.a);
    }
    ivec3 full = ivec3(near.rgb * 255.0 + 0.5);
    ivec3 five = clamp(full + DITHER[(at.y & 3) * 4 + (at.x & 3)], 0, 255) >> 3;
    vec3 seen = vec3(five) / 31.0;
    if (strength > 0.0) {
        seen = mix(seen, vec3(0.02), black(vec2(size)));
        seen = mix(seen, light, lit(vec2(size)));
    }
    color = vec4(seen, 1.0);
}
