in vec3 place;
in float depth;
flat in float slice;

uniform vec2 slices;
uniform vec3 start;  // where the torch is, in metres
uniform vec3 shines; // where it points, one long
uniform float ends;  // where nothing is left of it, in metres

out vec4 painted;

const float STEP = 0.04;  // how much one slice hides, where it is there at all
const float DENSE = 0.09; // how much a metre hides two metres from it, where the air is thick
// How much its clouds make of that.
const float LEAST_DUST = 0.4;
const float MOST_DUST = 1.6;

void main() {
    // Each pixel looks at another depth, or the slices would be rings.
    float pattern = fract(dither() + slice * 0.618);
    vec3 at = mix(eye, place, 1.0 + (slices.y - 1.0) * (pattern - 0.5));
    vec3 way = at - start;
    float far = max(length(way), 0.01);
    // As wide as the light on the walls, see world.frag.
    float ahead = dot(way / far, shines);
    float cone = smoothstep(0.86, 0.93, ahead) * 0.2 + smoothstep(0.94, 0.985, ahead) * 0.8;
    if (cone <= 0.0 || far >= ends) discard;
    float left = (1.0 - far / ends) / (0.08 + far * 0.55);
    float much = DENSE * left * cone * seen(depth) * depth * (slices.y - 1.0) / STEP;
    // Most of it is nothing, and that is known before the slow parts.
    float from = 1.0 - fract(pattern + 0.382);
    if (much * MOST_DUST < from) discard;
    much *= thickAt(at);
    if (much * MOST_DUST < from) discard;
    much *= mix(LEAST_DUST, MOST_DUST, dust(at, 0.7));
    float steps = floor(much + 1.0 - from);
    if (steps <= 0.0) discard;
    vec3 light = seenHere();
    if (light == vec3(0.0)) discard;
    painted = vec4(light, min(steps * STEP, 0.5));
}
