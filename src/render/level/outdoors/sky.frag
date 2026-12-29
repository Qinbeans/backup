// Its colours are those of the corners. What it is seen with is in vision.glsl, which goes before this.
in vec3 color;

out vec4 painted;

void main() {
    vec3 light = min(color, vec3(1.0));
    if (thermal > 0.0) light = warm(AIR * 0.4);
    else if (gain > 0.0) light = amplified(light);
    painted = vec4(light, 1.0);
}
