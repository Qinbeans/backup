#version 330
in vec4 light;
in vec2 uv;
noperspective in vec2 flatUv;
in float depth;

uniform sampler2D texture0;
uniform vec4 colDiffuse;
uniform float swim; // from 0, textures lie still, to 1, as on a PS1
uniform vec3 fogColor;
uniform vec2 fogRange; // where it starts and where it hides everything, in metres

out vec4 color;

void main() {
    vec3 texel = texture(texture0, mix(uv, flatUv, swim)).rgb;
    // Half is neutral, so that light can also brighten.
    vec3 lit = min(texel * light.rgb * colDiffuse.rgb * 2.0, vec3(1.0));
    float fog = clamp((depth - fogRange.x) / (fogRange.y - fogRange.x), 0.0, 1.0);
    color = vec4(mix(lit, fogColor, fog), 1.0);
}
