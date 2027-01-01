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

// How the world is seen, see vision.glsl. What is written over it is left alone.
uniform vec3 phosphor; // of what the world is drawn in; black if it has all its colours
uniform float bloom;   // how much shines around what is bright
uniform float veil;    // how much of it a light in the eyes takes
uniform float blur;    // from 0, sharp, to 1
uniform float bare;    // 1 if what is beside it is seen with the eye alone
uniform float coarse;  // how many lines the picture of the thermal scope has; 0 is without it
uniform float outlines; // 1 if only the edges of it are left, and those of what is warm shine
// The round part in which that is so is in tubes.glsl, which goes before this.

// Waves of blasts, which bend the world like hot air. Places are those of the light in a sight.
uniform float waves;    // how many there are, up to 4
uniform vec2 waveAt[4];
uniform vec3 waveIs[4]; // how large and how wide it is, and how far it shifts the picture

// The world seen a second time by whoever is dazed: how far aside and up, and how much of it.
uniform vec3 doubled;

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

ivec2 pixel(vec2 there, ivec2 size) {
    return clamp(ivec2(there * vec2(size)), ivec2(0), size - 1);
}

// How far waves shift the world here, and how much brighter it is where they press it together.
vec3 bent(vec2 size) {
    vec2 wide = vec2(size.x / size.y, 1.0);
    vec2 here = (fragTexCoord * 2.0 - 1.0) * wide;
    vec3 all = vec3(0.0);
    for (int i = 0; i < int(waves); i++) {
        vec2 from = here - waveAt[i];
        float far = max(length(from), 1e-4);
        float part = (far - waveIs[i].x) / waveIs[i].y;
        float much = exp(-part * part);
        all.xy -= from / far * much * waveIs[i].z;
        all.z += much * part * waveIs[i].z;
    }
    return vec3(all.xy / wide * 0.5, all.z);
}

// How much of a laser is in a colour. It is drawn in green, and nothing else is more green than red and blue.
float lasers(vec3 there) {
    return clamp(there.g - max(there.r, there.b), 0.0, 1.0);
}

// How much metal glows there, as vision.glsl marks it.
float glows(ivec2 at, ivec2 size) {
    vec3 there = texelFetch(fine, clamp(at, ivec2(0), size - 1), 0).rgb;
    return clamp(min(there.r, there.b) - there.g, 0.0, 1.0);
}

// How bright it is there, and whether that is warm, as vision.glsl marks it. A laser has no edges.
vec2 marks(ivec2 at, ivec2 size) {
    vec3 there = texelFetch(fine, clamp(at, ivec2(0), size - 1), 0).rgb;
    float laser = lasers(there);
    return vec2((there.g - laser) / max(1.0 - laser, 0.1), smoothstep(0.2, 0.5, there.b - there.r));
}

const vec3 GROUND = vec3(0.10, 0.17, 0.19); // what is between the edges, which are of copper, and white hot
const vec3 COPPER = vec3(0.86, 0.45, 0.26);
const vec3 HOT = vec3(1.0, 0.93, 0.76);
const vec3 EMBER = vec3(1.0, 0.36, 0.14); // metal that just begins to glow
const vec3 SHINE = vec3(1.0, 0.66, 0.30); // around a laser, which is white itself
const vec3 LASER = vec3(1.0, 0.97, 0.88);

// A laser and what shines around it, over what else is seen there.
vec3 shining(vec3 seen, ivec2 at, ivec2 size) {
    float line = float(size.y) / 240.0;
    float halo = 0.0;
    for (int i = 0; i < 28; i++) {
        float turn = float(i) * 2.39996;
        float far = (0.8 + 0.22 * float(i)) * line;
        ivec2 to = clamp(at + ivec2(round(vec2(cos(turn), sin(turn)) * far)), ivec2(0), size - 1);
        halo += lasers(texelFetch(fine, to, 0).rgb) * (1.0 - float(i) / 32.0);
    }
    seen = mix(seen, SHINE, 1.0 - exp(-halo * 0.4));
    return mix(seen, LASER, smoothstep(0.1, 0.6, lasers(texelFetch(fine, at, 0).rgb)));
}

// Only the edges of everything.
vec3 outlined(ivec2 at, ivec2 size) {
    int line = max(int(round(float(size.y) / 480.0)), 1);
    vec2 own = marks(at, size);
    vec2 across = vec2(0.0), down = vec2(0.0);
    for (int i = -1; i <= 1; i++) {
        float much = i == 0 ? 2.0 : 1.0;
        across += much * (marks(at + ivec2(1, i) * line, size) - marks(at + ivec2(-1, i) * line, size));
        down += much * (marks(at + ivec2(i, 1) * line, size) - marks(at + ivec2(i, -1) * line, size));
    }
    vec2 edge = sqrt(across * across + down * down);
    // How much of what is around it is warm says how near the edge of that is.
    float around = 0.0;
    for (int i = 0; i < 12; i++) {
        float turn = float(i) * 2.39996;
        float far = (i < 5 ? 2.5 : 5.5) * float(line);
        around += marks(at + ivec2(round(vec2(cos(turn), sin(turn)) * far)), size).y;
    }
    around /= 12.0;
    float glow = 4.0 * around * (1.0 - around);
    float lines = smoothstep(0.25, 1.1, edge.x) * mix(0.55, 1.0, own.y);
    vec3 seen = GROUND * (0.35 + 1.1 * own.x) * mix(1.0, 0.7, own.y);
    seen += COPPER * (lines + glow * 0.5);
    seen = mix(seen, HOT, clamp(edge.y * 0.4, 0.0, 1.0));
    // Metal that glows is bright all over, and a little around it.
    float shines = 0.0;
    for (int i = 0; i < 12; i++) {
        float turn = float(i) * 2.39996;
        float far = (i < 5 ? 2.0 : 5.0) * float(line);
        shines += glows(at + ivec2(round(vec2(cos(turn), sin(turn)) * far)), size) / 12.0;
    }
    float hot = glows(at, size);
    seen = mix(seen, SHINE, 0.6 * shines * (1.0 - hot));
    seen = mix(seen, mix(EMBER, HOT, hot), smoothstep(0.0, 0.5, hot));
    return shining(seen, at, size);
}

// The world in night vision or in a thermal scope: coarse, out of focus, or with halos around lights.
vec3 through(ivec2 at, ivec2 size) {
    vec3 seen = texelFetch(fine, at, 0).rgb;
    vec2 here = (vec2(at) + 0.5) / vec2(size) * 2.0 - 1.0;
    float inside = step(outwards(here * vec2(float(size.x) / float(size.y), 1.0)), 1.0);
    if (bare > 0.0 && inside <= 0.0) return seen;
    if (outlines > 0.0 && inside > 0.0) seen = outlined(at, size);
    if (coarse > 0.0 && inside > 0.0) {
        float cell = max(float(size.y) / coarse, 1.0);
        ivec2 there = ivec2((floor(vec2(at) / cell) + 0.5) * cell);
        seen = texelFetch(fine, clamp(there, ivec2(0), size - 1), 0).rgb;
    }
    if (bloom > 0.0 || blur > 0.0) {
        float line = float(size.y) / 240.0;
        float halo = 0.0, all = 0.0;
        for (int i = 0; i < 20; i++) {
            // Two rings, turned against each other.
            float turn = float(i) * 2.39996;
            float far = (i < 8 ? 3.5 : 9.0) * line;
            ivec2 to = clamp(at + ivec2(round(vec2(cos(turn), sin(turn)) * far)), ivec2(0), size - 1);
            vec3 there = texelFetch(fine, to, 0).rgb;
            float much = max(there.r, max(there.g, there.b));
            halo += smoothstep(0.86, 0.99, much) * (i < 8 ? 0.07 : 0.035);
            all += much;
        }
        float much = max(seen.r, max(seen.g, seen.b));
        much = mix(much, all / 20.0 * 0.55, blur * 0.92);
        much += halo * bloom * (1.0 - much);
        seen = phosphor * much;
    }
    // Too much light takes the picture, but not what is found by its warmth.
    if (outlines > 0.0) return mix(seen, max(seen, COPPER * 0.6), veil * inside * (1.0 - smoothstep(0.3, 0.9, seen.g)));
    return mix(seen, phosphor, veil * inside);
}

vec3 world(ivec2 at, ivec2 size) {
    return phosphor == vec3(0.0) ? texelFetch(fine, at, 0).rgb : through(at, size);
}

void main() {
    ivec2 size = textureSize(texture0, 0);
    // By the pixels of the pictures and not the window's, or the pattern is too fine.
    ivec2 at = pixel(fragTexCoord, size);
    vec4 near = texelFetch(texture0, at, 0);
    // From one pixel of the window to the next, in those of the small picture.
    vec2 finer = vec2(size) * vec2(abs(dFdx(fragTexCoord.x)), abs(dFdy(fragTexCoord.y)));
    int label = labels > 0.0 ? unmarked(texture0, at, size, near) : -1;
    if (fineDrawn > 0.5 && near.a < 1.0) {
        // Its colours are multiplied by its alpha already.
        ivec2 lines = textureSize(fine, 0);
        at = pixel(fragTexCoord, lines);
        vec3 bends = waves > 0.0 ? bent(vec2(lines)) : vec3(0.0);
        ivec2 there = waves > 0.0 ? pixel(fragTexCoord + bends.xy, lines) : at;
        vec3 far = world(there, lines);
        if (doubled.z > 0.0) {
            vec2 aside = doubled.xy * vec2(float(lines.y) / float(lines.x), 1.0) * 0.5;
            // Past an edge it goes on as in a mirror.
            vec2 second = 1.0 - abs(1.0 - abs(fragTexCoord + bends.xy + aside));
            far = mix(far, world(pixel(second, lines), lines), doubled.z);
        }
        far *= 1.0 + clamp(bends.z * 6.0, -0.25, 0.4);
        near.rgb += far * (1.0 - near.a);
    }
    ivec3 full = ivec3(near.rgb * 255.0 + 0.5);
    ivec3 five = clamp(full + DITHER[(at.y & 3) * 4 + (at.x & 3)], 0, 255) >> 3;
    vec3 seen = vec3(five) / 31.0;
    if (label >= 0) {
        vec2 there = vec2(fragTexCoord.x, 1.0 - fragTexCoord.y) * vec2(size);
        seen = written(label, there, finer, seen);
    }
    if (strength > 0.0) {
        seen = mix(seen, vec3(0.02), black(vec2(size)));
        seen = mix(seen, light, lit(vec2(size)));
    }
    color = vec4(seen, 1.0);
}
