#version 330
// Everything 3D: vertices that jump between pixels, and textures that swim.
in vec3 vertexPosition;
in vec2 vertexTexCoord;
in vec4 vertexColor;
in vec3 vertexNormal; // how much gets there of the light that goes by the time of the day

uniform mat4 mvp;
uniform vec2 screen;  // the small picture's size
uniform mat4 matModel;
uniform vec3 glowAt;    // a light that is not always there, in metres
uniform vec3 glowColor; // and how strong it is; black is none
uniform vec3 fireAt;    // the same for fire that somebody sprays
uniform vec3 fireColor;
uniform float time;    // in seconds, for what flows
uniform vec3 around; // what comes from everywhere outdoors, where 1.0 is as bright as things are painted
uniform vec3 inside; // and where no daylight gets to
uniform vec3 shines; // what comes from the sun or the moon
uniform float way;   // and how much of its way over the sky is done, from 0 to 1
uniform float wobble; // the grid vertices snap to, in its pixels; 0 is off

// Two tiles that share a corner have to put it in exactly the same place.
invariant gl_Position;

out vec4 light;
out vec2 uv;
noperspective out vec2 flatUv; // as the PS1 did it, without depth
out float depth;
out vec3 glow;
out vec3 place; // in the world, in metres

// The light of the sky on a corner. See baked.rs, which packs it.
vec3 sky() {
    ivec3 baked = ivec3(vertexNormal) - 1;
    vec3 all = around * float(baked.x & 4095) + inside * float(baked.x >> 12);
    float place = clamp(way * 8.0 - 0.5, 0.0, 7.0);
    int one = int(place);
    int two = min(one + 1, 7);
    ivec2 lit = ivec2(baked[1 + one / 4] >> (6 * (one % 4)), baked[1 + two / 4] >> (6 * (two % 4))) & 63;
    return all * (2.0 / 4095.0) + shines * mix(float(lit.x), float(lit.y), fract(place)) * (1.5 / 63.0);
}

void main() {
    vec4 at = mvp * vec4(vertexPosition, 1.0);
    // Behind the eye there is no pixel to snap to, and somebody far away would shrink to nothing.
    if (wobble > 0.0 && at.w > 0.01 && at.w < 40.0) {
        vec2 grid = screen / (2.0 * wobble);
        at.xy = floor(at.xy / at.w * grid + 0.5) / grid * at.w;
    }
    gl_Position = at;
    light = vertexColor;
    vec2 painted = vertexTexCoord;
    if (vertexColor.a > 0.4 && vertexColor.a < 0.97 && vertexTexCoord.x >= 1.0) {
        // Paint, with the light of lamps where its texture would be.
        ivec3 lamps = (ivec3(int(vertexTexCoord.x) - 1) >> ivec3(0, 8, 16)) & 255;
        vec3 all = min(vec3(lamps) / 127.5 + sky(), vec3(2.0));
        light.rgb *= all * 0.5;
        light.a = 0.5 + 0.22 * clamp((all.r + all.g + all.b) / 3.0, 0.1, 2.0);
        painted = vec2(0.0);
    } else {
        light.rgb = min(light.rgb + sky() * 0.5, vec3(1.0));
    }
    depth = at.w;
    place = (matModel * vec4(vertexPosition, 1.0)).xyz;
    uv = painted;
    // Water drifts, and sways a few texels to and fro. It has no alpha to tell it by.
    if (vertexColor.a < 0.5) {
        vec2 sway = sin(place.zx * 1.3 + time * vec2(0.9, 0.7));
        uv += time * vec2(0.012, 0.02) + sway * 0.045;
    }
    flatUv = uv;
    vec3 away = glowAt - place;
    glow = glowColor / (1.0 + dot(away, away) * 0.5);
    away = fireAt - place;
    glow += fireColor / (1.0 + dot(away, away) * 0.5);
}
