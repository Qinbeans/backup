in vec4 light;
in vec2 uv;
noperspective in vec2 flatUv;
in float depth;
in vec3 glow;
in vec3 place;

uniform sampler2D texture0;
uniform vec4 colDiffuse;
uniform float swim; // from 0, textures lie still, to 1, as on a PS1
uniform vec3 fogColor;
uniform float flash; // how brightly the muzzle lights the room, from 0 to 1
uniform vec2 fogRange; // where it starts and where it hides everything, in metres
uniform vec3 mist; // up to which height it lies, over how many metres it fades, and how much it hides
uniform vec3 torchAt;    // where it is, in metres
uniform vec3 torchAhead; // where it points, one long
uniform vec3 torchColor; // and how strong it is; black is none
uniform vec3 otherAt;    // the same for that of somebody else
uniform vec3 otherAhead;
uniform vec3 otherColor;
uniform float otherReach; // how far it is to the wall that it shines on

out vec4 color;

// Here comes what is in clouds.glsl.

// A bright middle in a wider, fainter ring. Walls are too large to do this at their corners.
vec3 cone(vec3 at, vec3 points, vec3 bright) {
    vec3 way = place - at;
    float far = max(length(way), 0.01);
    float ahead = dot(way / far, points);
    float cone = smoothstep(0.86, 0.93, ahead) * 0.35 + smoothstep(0.94, 0.985, ahead) * 0.65;
    // Less on what it only grazes.
    vec3 side = cross(dFdx(place), dFdy(place));
    float straight = abs(dot(side, way)) / max(length(side) * far, 1e-9);
    return bright * cone * (0.35 + 0.65 * straight) / (1.0 + far * far * 0.02);
}

vec3 torches() {
    vec3 all = vec3(0.0);
    if (torchColor != vec3(0.0)) all += cone(torchAt, torchAhead, torchColor);
    if (otherColor != vec3(0.0)) {
        // One's own is where the eye is. This one would shine through walls.
        float ends = 1.0 - smoothstep(otherReach + 0.5, otherReach + 2.0, distance(place, otherAt));
        all += cone(otherAt, otherAhead, otherColor) * ends;
    }
    return all;
}

void main() {
    // Right before the eye the lines of a large tile would bend far too much.
    float swims = swim * smoothstep(0.4, 1.5, depth);
    vec4 painted = texture(texture0, mix(uv, flatUv, swims));
    if (painted.a < 0.5) discard; // a hole, as in a grating
    vec3 texel = painted.rgb;
    // Half is neutral, so that light can also brighten.
    vec3 fire = vec3(1.0, 0.72, 0.38) * flash / (1.0 + depth * depth * 0.12);
    // Things made of voxels have no texture, and their colours are in the light.
    vec3 paint = texel == vec3(1.0) ? light.rgb : texel;
    vec3 plain = texel;
    // In the dark their colours are dark as well, but not what a fire beside them shows.
    float bright = max(max(light.r, light.g), max(light.b, 0.3));
    vec3 own = texel == vec3(1.0) ? light.rgb / bright : texel;
    // Cars stand still, and are lit like the walls. Alpha says how much of that is in their colours.
    if (light.a > 0.4 && light.a < 0.97) {
        paint = min(light.rgb * colDiffuse.rgb * 2.0 / ((light.a - 0.5) / 0.22), vec3(1.0));
        plain = paint;
        own = paint;
    }
    vec3 lit = texel * light.rgb * colDiffuse.rgb * 2.0 + plain * fire + own * glow + paint * torches();
    if (colDiffuse.a < 0.99) lit = (0.6 + 0.4 * light.rgb) * colDiffuse.rgb * 2.0; // it shines by itself
    lit = min(lit * shaded(), vec3(1.0));
    float fog = clamp((depth - fogRange.x) / (fogRange.y - fogRange.x), 0.0, 1.0);
    // It lies low, and what is near by is seen through it.
    float low = clamp((mist.x - place.y) / max(mist.y, 0.01), 0.0, 1.0);
    fog = max(fog, low * mist.z * clamp((depth - 3.0) / 17.0, 0.0, 1.0));
    if (colDiffuse.a < 0.93) fog *= 0.45; // a tracer is so bright that it is seen through it
    else if (colDiffuse.a < 0.96) fog = 0.0; // it shines through all of it
    if (seesWarmth()) {
        // Everything is about as warm as the air, and only a little warmer where fire is.
        vec3 side = normalize(cross(dFdx(place), dFdy(place)));
        float much = AMBIENT * (0.15 + 1.4 * sqrt(grey(own))) * (0.65 + 0.35 * abs(side.y) + 0.1 * side.x);
        much += grey(glow + plain * fire) * 0.4;
        // What shines by itself is hot, and bodies are drawn as if they did.
        if (colDiffuse.a < 0.99) much = colDiffuse.r * (0.88 + 0.12 * abs(side.y));
        else if (colDiffuse.a < 0.998) much = (colDiffuse.a > 0.9942 ? 0.9 : 0.55) * (0.88 + 0.12 * abs(side.y));
        color = vec4(warm(mix(much, AIR, max(fog, hiddenByClouds()))), 1.0);
        return;
    }
    lit = mix(lit, fogColor * shaded(), fog);
    lit = behindHazes(lit, colDiffuse.a < 0.99 ? 1.0 : 0.0);
    lit = behindClouds(lit, fogColor, fogRange, colDiffuse.a < 0.99 ? 1.0 : 0.0);
    color = vec4(gain > 0.0 ? amplified(lit) : lit, 1.0);
    // Bodies are drawn as if they shone a little, as above.
    if (colDiffuse.a > 0.99 && colDiffuse.a < 0.998) {
        color.rgb = marked(color.rgb, (colDiffuse.a > 0.9942 ? 1.0 : 0.8) * (1.0 - fog));
    }
    // A silencer after many shots, see silencer.rs: the redder, the hotter.
    if (colDiffuse.a > 0.976 && colDiffuse.a < 0.985) {
        color.rgb = glowingHot(color.rgb, smoothstep(0.04, 0.6, colDiffuse.r - colDiffuse.b) * (1.0 - fog));
    }
}
