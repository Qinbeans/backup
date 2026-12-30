// Its colours are those of the corners. What it is seen with is in vision.glsl, which goes before this.
in vec3 color;
in vec3 place;

uniform vec3 low; // the colour of the fog
uniform vec2 fogRange;

out vec4 painted;

// Here comes what is in clouds.glsl.

void main() {
    vec3 light = min(color, vec3(1.0));
    if (thermal > 0.0) {
        painted = vec4(warm(AIR * 0.4 + (AIR - AIR * 0.4) * hiddenByClouds()), 1.0);
        return;
    }
    light = behindHazes(light, 0.0);
    light = behindClouds(light, low, fogRange, 0.0);
    painted = vec4(gain > 0.0 ? amplified(light) : light, 1.0);
}
