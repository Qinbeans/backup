#version 330
// The small picture, brought down to 15-bit colour with the PS1's own dither pattern.
in vec2 fragTexCoord;

uniform sampler2D texture0;

out vec4 color;

const int DITHER[16] = int[16](
    -4,  0, -3,  1,
     2, -2,  3, -1,
    -3,  1, -4,  0,
     3, -1,  2, -2
);

void main() {
    ivec2 size = textureSize(texture0, 0);
    // By the small picture's pixels and not the window's, or the pattern is too fine.
    ivec2 at = clamp(ivec2(fragTexCoord * vec2(size)), ivec2(0), size - 1);
    ivec3 full = ivec3(texelFetch(texture0, at, 0).rgb * 255.0 + 0.5);
    ivec3 five = clamp(full + DITHER[(at.y & 3) * 4 + (at.x & 3)], 0, 255) >> 3;
    color = vec4(vec3(five) / 31.0, 1.0);
}
