#version 330
in vec3 color;
in vec3 place;

uniform vec3 low; // the colour of the fog
uniform vec2 fogRange;

out vec4 painted;

// Here comes what is in clouds.glsl.

void main() {
    painted = vec4(behindClouds(min(color, vec3(1.0)), low, fogRange, 0.0), 1.0);
}
